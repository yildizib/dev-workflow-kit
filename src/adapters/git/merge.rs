//! Makes commits without touching the working copy, so that a step that fails changes nothing.

use super::{GitError, Repository, answer, command, git, succeed, without_line_end};

impl Repository {
    /// The text behind `format` for each commit after `from` up to `to`, the oldest first.
    pub fn log(&self, format: &str, from: &str, to: &str) -> Result<Vec<String>, GitError> {
        let format = format!("--format={format}%x00");
        let range = format!("{from}..{to}");
        let args = ["log", "--reverse", "--no-show-signature", &format, &range];
        let found = answer(&self.root, &args)?;
        let found = String::from_utf8_lossy(&found).into_owned();
        let texts = found.split('\0').map(|text| text.trim().to_owned());
        Ok(texts.filter(|text| !text.is_empty()).collect())
    }

    /// The last `count` commits of the branch that is checked out, the oldest first, each as its
    /// short ID and its subject.
    pub fn recent(&self, count: usize) -> Result<Vec<String>, GitError> {
        let limit = format!("--max-count={count}");
        let args = ["log", &limit, "--no-show-signature", "--format=%h %s"];
        let found = answer(&self.root, &args)?;
        let found = String::from_utf8_lossy(&found).into_owned();
        let mut lines: Vec<String> = found.lines().map(str::to_owned).collect();
        lines.reverse();
        Ok(lines)
    }

    /// A commit with the whole content of `of` that follows `parent`. No branch has it yet. It is
    /// the merge commit with one parent: a merge on this machine is made in one place.
    pub fn commit_content(
        &self,
        of: &str,
        parent: &str,
        message: &str,
    ) -> Result<String, GitError> {
        self.merge_commit(of, &[parent], message)
    }

    /// A commit with the whole content of `of` and these parents, the first one being the branch
    /// that it is merged into. No branch has it yet.
    pub fn merge_commit(
        &self,
        of: &str,
        parents: &[&str],
        message: &str,
    ) -> Result<String, GitError> {
        let tree = self.content(of)?;
        let mut args = vec!["commit-tree", &tree];
        for parent in parents {
            args.extend(["-p", parent]);
        }
        self.fed(&args, message.as_bytes())
    }

    /// The tree that a merge of `other` into `commit` would make, or `None` when the merge has a
    /// conflict. Nothing is changed.
    pub fn merged_tree(&self, commit: &str, other: &str) -> Result<Option<String>, GitError> {
        let args = ["merge-tree", "--write-tree", commit, other];
        let output = git(&self.root, &args)?;
        match output.status.code() {
            Some(0) => {
                let text = String::from_utf8_lossy(&output.stdout);
                Ok(text.lines().next().map(str::to_owned))
            }
            Some(1) => Ok(None),
            _ => Err(GitError::Failed {
                command: args.join(" "),
                reason: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            }),
        }
    }

    /// Merges `branch` into the branch that is checked out, with a merge commit and without a
    /// hook. A merge that has a conflict is taken back, and nothing is changed.
    pub fn merge_in(&self, branch: &str, message: &str) -> Result<(), GitError> {
        let args = [
            "-c",
            "core.hooksPath=/dev/null",
            "merge",
            "--quiet",
            "--no-ff",
            "--message",
            message,
            branch,
        ];
        let merged = answer(&self.root, &args).map(drop);
        if merged.is_err() {
            let _ = git(&self.root, &["merge", "--abort"]);
        }
        merged
    }

    /// Merges `commit` into the branch that is checked out, with a merge commit and without a
    /// hook, and when `file` is the only one with a conflict, takes `text` as its content. Any
    /// other conflict is taken back and named, and nothing is changed.
    pub fn merge_in_resolving(
        &self,
        commit: &str,
        message: &str,
        file: &str,
        text: &str,
    ) -> Result<Result<(), Vec<String>>, GitError> {
        let hooks = ["-c", "core.hooksPath=/dev/null"];
        let merge = [
            &hooks[..],
            &["merge", "--quiet", "--no-ff", "--no-commit", commit],
        ]
        .concat();
        let merged = git(&self.root, &merge)?;
        if !merged.status.success() {
            let listed = answer(&self.root, &["diff", "--name-only", "--diff-filter=U"])?;
            let names: Vec<String> = String::from_utf8_lossy(&listed)
                .lines()
                .map(str::to_owned)
                .collect();
            if names != [file] {
                let _ = git(&self.root, &["merge", "--abort"]);
                return Ok(Err(names));
            }
            if let Err(error) = std::fs::write(self.root.join(file), text) {
                let _ = git(&self.root, &["merge", "--abort"]);
                return Err(GitError::Failed {
                    command: "write the resolved file".to_owned(),
                    reason: error.to_string(),
                });
            }
            answer(&self.root, &["add", "--", file])?;
        }
        let commit = [&hooks[..], &["commit", "--quiet", "--message", message]].concat();
        if let Err(error) = answer(&self.root, &commit) {
            let _ = git(&self.root, &["merge", "--abort"]);
            return Err(error);
        }
        Ok(Ok(()))
    }

    /// The ID of the content of `commit` with other texts in some of its files.
    pub fn content_with(&self, commit: &str, files: &[(&str, &str)]) -> Result<String, GitError> {
        let index = self.own_folder()?.join("devflow-index");
        let with_index = |args: &[&str]| {
            let mut command = command(&self.root, args);
            command.env("GIT_INDEX_FILE", &index);
            succeed(command, args)
        };
        let write = || {
            with_index(&["read-tree", commit])?;
            for (file, text) in files {
                let args = ["hash-object", "-w", "--stdin"];
                let entry = format!("100644,{},{file}", self.fed(&args, text.as_bytes())?);
                with_index(&["update-index", "--add", "--cacheinfo", &entry])?;
            }
            with_index(&["write-tree"])
        };
        let tree = write();
        // It can be missing when the first step failed.
        let _ = std::fs::remove_file(&index);
        Ok(String::from_utf8_lossy(&without_line_end(tree?)).into_owned())
    }

    /// Moves `branch` to `commit`, but only when it is still where it was. `None` means that it
    /// does not exist here.
    pub fn move_branch(
        &self,
        branch: &str,
        commit: &str,
        before: Option<&str>,
    ) -> Result<(), GitError> {
        let name = format!("refs/heads/{branch}");
        // Forty zeros say that there must be no such branch.
        let none = "0".repeat(commit.len());
        let args = ["update-ref", &name, commit, before.unwrap_or(&none)];
        answer(&self.root, &args).map(drop)
    }

    /// Takes a branch back to where it was. The first error is the one to report, so this one
    /// has none.
    pub fn move_back(&self, branch: &str, before: Option<&str>) {
        let name = format!("refs/heads/{branch}");
        let _ = match before {
            Some(commit) => git(&self.root, &["update-ref", &name, commit]),
            None => git(&self.root, &["update-ref", "-d", &name]),
        };
    }

    /// Checks out a branch. No file is overwritten, not even an ignored one.
    pub fn switch(&self, branch: &str) -> Result<(), GitError> {
        let args = ["checkout", "--quiet", "--no-overwrite-ignore", branch, "--"];
        answer(&self.root, &args).map(drop)
    }
}
