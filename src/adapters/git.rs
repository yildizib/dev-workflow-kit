//! Reads and changes a repository through the `git` command.

mod cleanup;
mod fingerprint;
mod merge;

use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process::{ChildStdin, ChildStdout, Command, Output, Stdio};

pub use fingerprint::Fingerprint;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repository {
    /// The top folder of the working copy.
    pub root: PathBuf,
    /// `None` when no branch is checked out (a detached HEAD).
    pub branch: Option<String>,
}

/// One content of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blob {
    /// The commit that brings it; `None` when it is only staged.
    pub commit: Option<String>,
    /// From the root of the repository.
    pub file: PathBuf,
    id: String,
}

#[derive(Debug)]
pub enum GitError {
    NotStarted(io::Error),
    /// A file of git itself.
    Unreadable {
        file: PathBuf,
        error: io::Error,
    },
    /// `dir` has no working copy that git can use; `reason` is what git says.
    NoRepository {
        dir: PathBuf,
        reason: String,
    },
    /// git does not know who makes a commit.
    NoName,
    Failed {
        command: String,
        reason: String,
    },
}

impl fmt::Display for GitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotStarted(error) => {
                write!(f, "git could not be started: {error}. Is it installed?")
            }
            Self::Unreadable { file, error } => {
                write!(f, "{} could not be read: {error}", file.display())
            }
            Self::NoRepository { dir, reason } => write!(
                f,
                "no usable git repository in '{}' (git: {reason}). \
                 Run devflow inside the repository of your project.",
                dir.display()
            ),
            Self::NoName => write!(
                f,
                "git has no name or no email address for your commits. Set them with \
                 `git config --global user.name` and `git config --global user.email`."
            ),
            Self::Failed { command, reason } => write!(f, "`git {command}` failed: {reason}"),
        }
    }
}

impl std::error::Error for GitError {}

impl Repository {
    /// Like `find`, but `None` when `dir` lies in no repository at all.
    pub fn find_any(dir: &Path) -> Result<Option<Self>, GitError> {
        match Self::find(dir) {
            Err(GitError::NoRepository { reason, .. })
                // With a `.git` here, git means a broken repository by the same words.
                if reason.contains("not a git repository")
                    && dir.join(".git").symlink_metadata().is_err() =>
            {
                Ok(None)
            }
            found => found.map(Some),
        }
    }

    /// Makes an empty repository in `dir`.
    pub fn create(dir: &Path) -> Result<Self, GitError> {
        answer(dir, &["init", "--quiet"])?;
        Self::find(dir)
    }

    /// Finds the repository that `dir` belongs to; `dir` may be any folder inside it.
    pub fn find(dir: &Path) -> Result<Self, GitError> {
        let output = git(dir, &["rev-parse", "--show-toplevel"])?;
        if !output.status.success() {
            return Err(GitError::NoRepository {
                dir: dir.to_owned(),
                reason: reason(&output),
            });
        }
        Ok(Self {
            // `rev-parse` knows no `-z`: exactly one line end belongs to git, the rest to the path.
            root: OsString::from_vec(without_line_end(output.stdout)).into(),
            branch: branch(dir)?,
        })
    }

    /// The files in git that a `.gitignore` of the project names. The rules this user has for
    /// all projects do not count: the answer must be the same on every machine.
    pub fn tracked_but_ignored(&self) -> Result<Vec<PathBuf>, GitError> {
        let args = [
            "ls-files",
            "-z",
            "--cached",
            "--ignored",
            "--exclude-per-directory=.gitignore",
        ];
        Ok(names(&answer(&self.root, &args)?))
    }

    /// Every file that the next commit adds, changes or deletes. A renamed one counts twice.
    pub fn staged(&self) -> Result<Vec<PathBuf>, GitError> {
        let args = [
            "diff",
            "--cached",
            "--name-only",
            "-z",
            "--no-renames",
            "--no-relative",
            "--ignore-submodules=none",
        ];
        Ok(names(&answer(&self.root, &args)?))
    }

    /// Every staged file with its content.
    pub fn staged_blobs(&self) -> Result<Vec<Blob>, GitError> {
        let args = [
            "diff",
            "--cached",
            "--raw",
            "-z",
            "--no-abbrev",
            "--no-renames",
            "--no-relative",
        ];
        Ok(blobs(&answer(&self.root, &args)?))
    }

    /// Every file that the commits up to `commit` bring and that `remote` does not have yet, as
    /// the last fetch saw it. Without a name it is every remote. `known` is a commit that the
    /// remote has for sure. A merge brings only what none of its parents had.
    pub fn new_blobs(
        &self,
        commit: &str,
        remote: Option<&str>,
        known: Option<&str>,
    ) -> Result<Vec<Blob>, GitError> {
        let remotes = match remote {
            Some(name) => format!("--remotes={name}"),
            None => "--remotes".to_owned(),
        };
        let mut without = vec![&*remotes];
        without.extend(known);
        self.brought(commit, &without)
    }

    /// Every file that any commit up to `commit` brought: the whole history.
    pub fn history_blobs(&self, commit: &str) -> Result<Vec<Blob>, GitError> {
        self.brought(commit, &[])
    }

    /// Every file that the commits after `from` up to `commit` bring, whatever a remote has.
    pub fn blobs_since(&self, commit: &str, from: &str) -> Result<Vec<Blob>, GitError> {
        self.brought(commit, &[from])
    }

    fn brought(&self, commit: &str, without: &[&str]) -> Result<Vec<Blob>, GitError> {
        let mut args = vec![
            "-c",
            "log.showRoot=true",
            "-c",
            "log.showSignature=false",
            "log",
            "--format=%H",
            "--raw",
            "-z",
            "-c",
            "--no-abbrev",
            "--no-renames",
            "--no-relative",
            commit,
            "--not",
        ];
        args.extend(without);
        args.push("--");
        Ok(blobs(&answer(&self.root, &args)?))
    }

    /// Whether the commit is here; a remote can name one that was never fetched.
    pub fn has(&self, commit: &str) -> Result<bool, GitError> {
        self.holds(commit, "")
    }

    /// Every file that differs between two commits.
    pub fn changed(&self, from: &str, to: &str) -> Result<Vec<PathBuf>, GitError> {
        let args = [
            "diff-tree",
            "-r",
            "-z",
            "--name-only",
            "--no-renames",
            from,
            to,
        ];
        Ok(names(&answer(&self.root, &args)?))
    }

    /// Calls `each` with every blob and its content.
    pub fn read(&self, blobs: &[Blob], mut each: impl FnMut(&Blob, &[u8])) -> Result<(), GitError> {
        if blobs.is_empty() {
            return Ok(());
        }
        let args = ["cat-file", "--batch"];
        let mut child = command(&self.root, &args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(GitError::NotStarted)?;
        let mut result = Ok(());
        if let (Some(mut ask), Some(answers)) = (child.stdin.take(), child.stdout.take()) {
            let mut answers = BufReader::new(answers);
            for blob in blobs {
                match object(&mut ask, &mut answers, &blob.id) {
                    Ok(content) => each(blob, &content),
                    Err(error) => {
                        let file = blob.file.clone();
                        result = Err(GitError::Unreadable { file, error });
                        break;
                    }
                }
            }
        }
        // Its pipes are closed now, so it ends.
        child.wait().map_err(GitError::NotStarted)?;
        result
    }

    /// The ID of the whole staged content; every other content has another one.
    pub fn staged_content(&self) -> Result<String, GitError> {
        let tree = answer(&self.root, &["write-tree"])?;
        Ok(String::from_utf8_lossy(&without_line_end(tree)).into_owned())
    }

    /// The staged changes as text for a reader, without the settings of this user.
    pub fn staged_changes(&self) -> Result<Vec<u8>, GitError> {
        let args = [
            "diff",
            "--cached",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            "--no-relative",
        ];
        answer(&self.root, &args)
    }

    /// The text of one file in a commit, or among the staged files when `commit` is empty.
    pub fn file_in(&self, commit: &str, path: &str) -> Result<Option<String>, GitError> {
        if !self.holds(commit, path)? {
            return Ok(None);
        }
        let name = format!("{commit}:{path}");
        let text = answer(&self.root, &["cat-file", "blob", &name])?;
        Ok(Some(String::from_utf8_lossy(&text).into_owned()))
    }

    /// The ID of the content of one file in a commit; `None` when the commit has no such file.
    pub fn blob_in(&self, commit: &str, path: &str) -> Result<Option<String>, GitError> {
        if !self.holds(commit, path)? {
            return Ok(None);
        }
        let name = format!("{commit}:{path}");
        let id = answer(&self.root, &["rev-parse", "--verify", &name])?;
        Ok(Some(String::from_utf8_lossy(&id).trim().to_owned()))
    }

    /// Stages one file, from the root of the repository.
    pub fn stage(&self, path: &str) -> Result<(), GitError> {
        answer(&self.root, &["add", "--", path]).map(drop)
    }

    /// Whether the working copy is what is staged: no change and no new file beside it.
    pub fn is_as_staged(&self) -> Result<bool, GitError> {
        let args = ["diff", "--quiet", "--no-ext-diff"];
        let output = git(&self.root, &args)?;
        match output.status.code() {
            Some(0) => {}
            Some(1) => return Ok(false),
            _ => {
                return Err(GitError::Failed {
                    command: args.join(" "),
                    reason: reason(&output),
                });
            }
        }
        let args = ["ls-files", "--others", "--exclude-standard"];
        Ok(answer(&self.root, &args)?.is_empty())
    }

    /// The ID of the whole content of a commit, comparable with `staged_content`.
    pub fn content(&self, commit: &str) -> Result<String, GitError> {
        let name = format!("{commit}^{{tree}}");
        let tree = answer(&self.root, &["rev-parse", "--verify", &name])?;
        Ok(String::from_utf8_lossy(&without_line_end(tree)).into_owned())
    }

    /// Brings a whole content into a working copy of its own, and gives its folder and
    /// whether it is new. It stays in the git folder, so the next time only the changed files
    /// are written, and what the commands of the project left there is used again.
    pub fn copy_of(&self, content: &str) -> Result<(PathBuf, bool), GitError> {
        self.copy_in("staged", content)
    }

    /// The same in the folder `devflow/<name>`: each use has a copy of its own.
    pub fn copy_in(&self, name: &str, content: &str) -> Result<(PathBuf, bool), GitError> {
        let folder = self.own_folder()?.join("devflow").join(name);
        let is_new = !folder.join(".git").exists();
        if is_new {
            match fs::remove_dir_all(&folder) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => {
                    let file = folder;
                    return Err(GitError::Unreadable { file, error });
                }
                _ => {}
            }
            let args = [
                // The hooks of the project have nothing to do with it.
                "-c",
                "core.hooksPath=/dev/null",
                "worktree",
                "add",
                "--quiet",
                "--force",
                "--detach",
                "--no-checkout",
            ];
            let mut command = command(&self.root, &args);
            command.arg(&folder).env_remove("GIT_INDEX_FILE");
            succeed(command, &["worktree", "add"])?;
        }
        let args = ["read-tree", "--reset", "-u", content];
        let mut command = command(&folder, &args);
        for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX"] {
            command.env_remove(name);
        }
        succeed(command, &args)?;
        Ok((folder, is_new))
    }

    /// The commits that are being merged; empty when no merge is going on.
    pub fn merged(&self) -> Result<Vec<String>, GitError> {
        let output = answer(&self.root, &["rev-parse", "--git-path", "MERGE_HEAD"])?;
        let file = OsString::from_vec(without_line_end(output));
        let file = self.root.join(file);
        match fs::read_to_string(&file) {
            Ok(text) => Ok(text.lines().map(ToOwned::to_owned).collect()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(GitError::Unreadable { file, error }),
        }
    }

    /// Whether `branch` has the commit already, here or as the last fetch saw it on a remote.
    pub fn is_in(&self, commit: &str, branch: &str) -> Result<bool, GitError> {
        let contains = format!("--contains={commit}");
        let here = format!("refs/heads/{branch}");
        let remote = format!("refs/remotes/*/{branch}");
        let args = ["for-each-ref", &contains, &here, &remote];
        Ok(!answer(&self.root, &args)?.is_empty())
    }

    /// Whether `commit` is `later` or comes before it.
    pub fn is_before(&self, commit: &str, later: &str) -> Result<bool, GitError> {
        let args = ["merge-base", "--is-ancestor", commit, later];
        let output = git(&self.root, &args)?;
        match output.status.code() {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            _ => Err(GitError::Failed {
                command: args.join(" "),
                reason: reason(&output),
            }),
        }
    }

    /// The commits of this branch that are not on `branch` and change `file`, the oldest first.
    pub fn commits_since(&self, branch: &str, file: &str) -> Result<Vec<String>, GitError> {
        let Some(start) = self.common_commit("HEAD", branch)? else {
            return Ok(Vec::new());
        };
        let range = format!("{start}..HEAD");
        let args = ["rev-list", "--reverse", &range, "--", file];
        let found = answer(&self.root, &args)?;
        let found = String::from_utf8_lossy(&found);
        Ok(found.lines().map(ToOwned::to_owned).collect())
    }

    /// The names of the tags that start with `v`, as `v1.2.0`.
    pub fn tags(&self) -> Result<Vec<String>, GitError> {
        let found = answer(&self.root, &["tag", "--list", "v*"])?;
        let found = String::from_utf8_lossy(&found);
        Ok(found.lines().map(ToOwned::to_owned).collect())
    }

    /// Every file that `commit` holds, from the root of the repository.
    pub fn files_in(&self, commit: &str) -> Result<Vec<String>, GitError> {
        let args = ["ls-tree", "-r", "--name-only", "-z", commit];
        let found = answer(&self.root, &args)?;
        let found = String::from_utf8_lossy(&found);
        Ok(found
            .split('\0')
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect())
    }

    /// The branches whose names start with `kind`, such as `epic/`, here and as the last fetch
    /// saw them.
    pub fn branches(&self, kind: &str) -> Result<Vec<String>, GitError> {
        let here = format!("refs/heads/{kind}**");
        let remote = format!("refs/remotes/*/{kind}**");
        let args = ["for-each-ref", "--format=%(refname)", &here, &remote];
        let found = answer(&self.root, &args)?;
        let found = String::from_utf8_lossy(&found);
        let names = found.lines().filter_map(|name| {
            let name = name.strip_prefix("refs/")?.split_once('/')?;
            match name {
                ("heads", name) => Some(name),
                (_, name) => Some(name.split_once('/')?.1),
            }
        });
        let mut names: Vec<_> = names.map(ToOwned::to_owned).collect();
        names.sort();
        names.dedup();
        Ok(names)
    }

    /// The last commit that `commit` and `branch` have in common; `branch` counts here and as the
    /// last fetch saw it. `None` when there is no such branch.
    pub fn common_commit(&self, commit: &str, branch: &str) -> Result<Option<String>, GitError> {
        let here = format!("refs/heads/{branch}");
        let remote = format!("refs/remotes/*/{branch}");
        let format = "--format=%(objectname)";
        let found = answer(&self.root, &["for-each-ref", format, &here, &remote])?;
        let found = String::from_utf8_lossy(&found).into_owned();
        if found.is_empty() || self.commit_of(commit)?.is_none() {
            return Ok(None);
        }
        let mut args = vec!["merge-base", commit];
        args.extend(found.lines());
        let output = git(&self.root, &args)?;
        match output.status.code() {
            Some(0) => {
                let id = without_line_end(output.stdout);
                Ok(Some(String::from_utf8_lossy(&id).into_owned()))
            }
            // Their histories have nothing in common.
            Some(1) => Ok(None),
            _ => Err(GitError::Failed {
                command: args.join(" "),
                reason: reason(&output),
            }),
        }
    }

    /// The folder in which git looks for hooks.
    pub fn hooks(&self) -> Result<PathBuf, GitError> {
        let output = answer(&self.root, &["rev-parse", "--git-path", "hooks"])?;
        // The answer can be relative to the folder git ran in.
        Ok(self.root.join(OsString::from_vec(without_line_end(output))))
    }

    /// The git folder that all worktrees share. A clone or a pull brings nothing into it.
    pub fn common_folder(&self) -> Result<PathBuf, GitError> {
        self.git_folder("--git-common-dir")
    }

    /// The git folder of this working copy; a worktree has its own.
    pub fn own_folder(&self) -> Result<PathBuf, GitError> {
        self.git_folder("--git-dir")
    }

    fn git_folder(&self, kind: &str) -> Result<PathBuf, GitError> {
        let output = answer(&self.root, &["rev-parse", "--path-format=absolute", kind])?;
        Ok(PathBuf::from(OsString::from_vec(without_line_end(output))))
    }

    /// The top folder of the main working copy; for a worktree it is another one than `root`.
    pub fn main_root(&self) -> Result<PathBuf, GitError> {
        let common = self.common_folder()?;
        // A submodule keeps its git folder elsewhere, but it is no worktree.
        Ok(match common.parent() {
            Some(main) if self.git_folder("--git-dir")? != common => main.to_owned(),
            _ => self.root.clone(),
        })
    }

    /// Whether any branch or tag has a commit, not only the one that is checked out.
    pub fn has_commits(&self) -> Result<bool, GitError> {
        let output = answer(&self.root, &["rev-list", "--max-count=1", "--all"])?;
        Ok(!output.is_empty())
    }

    /// `origin`, or the first remote when none has this name.
    pub fn remote(&self) -> Result<Option<String>, GitError> {
        let output = answer(&self.root, &["remote"])?;
        let names = String::from_utf8_lossy(&output);
        let origin = names.lines().find(|name| *name == "origin");
        Ok(origin.or(names.lines().next()).map(str::to_owned))
    }

    /// Whether nothing is changed, staged or new. Ignored files do not count.
    pub fn is_clean(&self) -> Result<bool, GitError> {
        let args = ["status", "--porcelain", "--untracked-files=normal"];
        Ok(answer(&self.root, &args)?.is_empty())
    }

    /// The commit that `name` stands for, when there is one.
    pub fn commit_of(&self, name: &str) -> Result<Option<String>, GitError> {
        let name = format!("{name}^{{commit}}");
        let output = git(&self.root, &["rev-parse", "--verify", "--quiet", &name])?;
        let commit = String::from_utf8_lossy(&output.stdout)
            .trim_end()
            .to_owned();
        Ok(output.status.success().then_some(commit))
    }

    /// Makes `branch` without checking it out. It follows `start` when that is a remote branch.
    pub fn add_branch(&self, branch: &str, start: &str) -> Result<(), GitError> {
        answer(&self.root, &["branch", "--quiet", branch, start]).map(drop)
    }

    /// Makes `branch` and checks it out. No file is overwritten, not even an ignored one.
    pub fn start_branch(&self, branch: &str, start: &str) -> Result<(), GitError> {
        let args = [
            "checkout",
            "--quiet",
            "--no-overwrite-ignore",
            "--no-track",
            "-b",
            branch,
            start,
        ];
        answer(&self.root, &args).map(drop)
    }

    /// Commits `files`, which hold every change of the working copy.
    pub fn commit(&self, files: &[&str], message: &str) -> Result<(), GitError> {
        answer(&self.root, &[&["add", "--force", "--"], files].concat())?;
        answer(&self.root, &["commit", "--quiet", "--message", message]).map(drop)
    }

    /// Commits `files` as devflow itself: the hooks see `DEVFLOW_COMMIT`, which a release branch
    /// takes as the one kind of direct commit it accepts.
    pub fn commit_as_devflow(&self, files: &[&str], message: &str) -> Result<(), GitError> {
        answer(&self.root, &[&["add", "--force", "--"], files].concat())?;
        let args = ["commit", "--quiet", "--message", message];
        let mut commit = command(&self.root, &args);
        commit.env("DEVFLOW_COMMIT", "1");
        succeed(commit, &args).map(drop)
    }

    /// Moves a tracked file, with its history, to a place whose folder is made when it is missing.
    pub fn move_file(&self, from: &str, to: &str) -> Result<(), GitError> {
        if let Some(folder) = Path::new(to).parent() {
            let made = std::fs::create_dir_all(self.root.join(folder));
            made.map_err(|error| GitError::Unreadable {
                file: folder.to_path_buf(),
                error,
            })?;
        }
        answer(&self.root, &["mv", "--", from, to]).map(drop)
    }

    /// Brings the index and the files back to the last commit.
    pub fn discard_changes(&self) -> Result<(), GitError> {
        answer(&self.root, &["reset", "--quiet", "--hard"]).map(drop)
    }

    /// Goes back to `before`, a branch or a commit, and deletes the branches in `made`.
    /// The files must be as they were in the last commit; the index is brought back here.
    pub fn go_back(&self, before: &str, made: &[String]) -> Result<(), GitError> {
        answer(&self.root, &["reset", "--quiet"])?;
        answer(&self.root, &["checkout", "--quiet", before, "--"])?;
        for branch in made {
            answer(&self.root, &["branch", "--quiet", "-D", branch])?;
        }
        Ok(())
    }

    /// Makes a branch with a history of its own, which starts with an empty commit.
    pub fn add_empty_branch(&self, branch: &str) -> Result<(), GitError> {
        let id = |output| String::from_utf8_lossy(&without_line_end(output)).into_owned();
        // Its input is empty, and so is the tree.
        let tree = id(answer(&self.root, &["mktree"])?);
        let message = format!("Start {branch}");
        let args = ["commit-tree", "-m", &message, &tree];
        let commit = id(answer(&self.root, &args)?);
        self.add_branch(branch, &commit)
    }

    /// Commits exactly `files` as the first commit of `work` and `main`, makes the empty branch
    /// `pages` and checks out `work`. What was staged before stays staged and is not committed.
    /// When a step fails, the branches and the checked out branch are as before.
    pub fn first_commit(
        &self,
        files: &[&str],
        message: &str,
        [main, work, pages]: [&str; 3],
    ) -> Result<(), GitError> {
        let before = answer(&self.root, &["symbolic-ref", "HEAD"])?;
        let before = String::from_utf8_lossy(&without_line_end(before)).into_owned();
        let result = self.commit_and_branch(files, message, [main, work, pages]);
        if result.is_err() {
            // The first error is the one to report. A branch that was not made yet is no error.
            for branch in [main, work, pages] {
                let name = format!("refs/heads/{branch}");
                let _ = git(&self.root, &["update-ref", "-d", &name]);
            }
            let _ = git(&self.root, &["symbolic-ref", "HEAD", &before]);
        }
        result
    }

    fn commit_and_branch(
        &self,
        files: &[&str],
        message: &str,
        [main, work, pages]: [&str; 3],
    ) -> Result<(), GitError> {
        let add = [&["add", "--force", "--"], files].concat();
        let head = format!("refs/heads/{work}");
        answer(&self.root, &["symbolic-ref", "HEAD", &head])?;

        // An index of its own keeps what the developer has staged out of the commit.
        let folder = answer(&self.root, &["rev-parse", "--absolute-git-dir"])?;
        let folder = PathBuf::from(OsString::from_vec(without_line_end(folder)));
        let index = folder.join("devflow-index");
        let commit = ["commit", "--quiet", "--message", message];
        let committed = [&add[..], &commit].into_iter().try_for_each(|args| {
            let mut command = command(&self.root, args);
            command.env("GIT_INDEX_FILE", &index);
            succeed(command, args).map(drop)
        });
        // It can be missing when the first step failed.
        let _ = std::fs::remove_file(&index);
        committed?;

        self.add_branch(main, work)?;
        self.add_empty_branch(pages)?;
        answer(&self.root, &add).map(drop)
    }

    /// Whether `commit` holds a file or folder at `path`. Without such a commit it does not.
    pub fn holds(&self, commit: &str, path: &str) -> Result<bool, GitError> {
        let output = git(&self.root, &["cat-file", "-e", &format!("{commit}:{path}")])?;
        Ok(output.status.success())
    }
}

/// The time now in seconds since 1970, moved to the time zone of the computer. The standard
/// library does not know the zone; git does.
pub fn local_time(dir: &Path) -> Result<i64, GitError> {
    let args = [
        // git wants to know who asks, but the answer does not depend on it.
        "-c",
        "user.name=devflow",
        "-c",
        "user.email=devflow",
        "var",
        "GIT_COMMITTER_IDENT",
    ];
    let mut command = command(dir, &args);
    for name in [
        "GIT_COMMITTER_DATE",
        "GIT_COMMITTER_NAME",
        "GIT_COMMITTER_EMAIL",
    ] {
        command.env_remove(name);
    }
    let output = String::from_utf8_lossy(&succeed(command, &args)?).into_owned();
    // `<name> <<address>> 1797811200 +0300`
    let mut words = output.trim_end().rsplitn(3, ' ');
    let zone = words.next().and_then(|zone| zone.parse::<i64>().ok());
    let seconds = words.next().and_then(|seconds| seconds.parse::<i64>().ok());
    match (seconds, zone) {
        (Some(seconds), Some(zone)) => Ok(seconds + (zone / 100 * 60 + zone % 100) * 60),
        _ => Err(GitError::Failed {
            command: args.join(" "),
            reason: format!("no time in '{}'", output.trim_end()),
        }),
    }
}

/// Refuses when git has no name or address for commits, instead of letting it guess them.
pub fn can_commit(dir: &Path) -> Result<(), GitError> {
    for who in ["GIT_AUTHOR_IDENT", "GIT_COMMITTER_IDENT"] {
        let output = git(dir, &["-c", "user.useConfigOnly=true", "var", who])?;
        if !output.status.success() {
            return Err(GitError::NoName);
        }
    }
    Ok(())
}

/// The hash of a file as it lies there. `dir` is in the repository whose kind of hash is used.
pub fn hash_of(dir: &Path, file: &Path) -> Result<String, GitError> {
    let mut command = command(dir, &["hash-object", "--no-filters", "--"]);
    command.arg(file);
    let output = succeed(command, &["hash-object"])?;
    Ok(String::from_utf8_lossy(&without_line_end(output)).into_owned())
}

/// Reads the raw output of `git diff` or `git log`. Deleted files have no content, and the
/// content of a submodule lies in another repository.
fn blobs(raw: &[u8]) -> Vec<Blob> {
    let mut blobs = Vec::new();
    let mut commit = None;
    let mut fields = raw.split(|byte| *byte == 0);
    while let Some(field) = fields.next() {
        let field = String::from_utf8_lossy(field);
        let field = field.trim_start_matches('\n');
        if !field.starts_with(':') {
            if !field.is_empty() {
                commit = Some(field.to_owned());
            }
            continue;
        }
        // One colon, mode and ID for each version before, then the mode and the ID of the new
        // one, and the status. The modes come first. The name is the next field.
        let Some(name) = fields.next() else { break };
        let before = field.chars().take_while(|char| *char == ':').count();
        let parts: Vec<_> = field.split(' ').collect();
        let (Some(mode), Some(id)) = (parts.get(before), parts.get(2 * before + 1)) else {
            continue;
        };
        if *mode != "160000" && id.contains(|digit| digit != '0') {
            blobs.push(Blob {
                commit: commit.clone(),
                file: PathBuf::from(OsString::from_vec(name.to_vec())),
                id: (*id).to_owned(),
            });
        }
    }
    blobs
}

/// Asks a running `git cat-file --batch` for one object.
fn object(
    ask: &mut ChildStdin,
    answers: &mut BufReader<ChildStdout>,
    id: &str,
) -> io::Result<Vec<u8>> {
    writeln!(ask, "{id}")?;
    // `<id> <type> <size>`, the content and a line end.
    let mut head = String::new();
    answers.read_line(&mut head)?;
    let size = head.trim_end().rsplit(' ').next().map(str::parse::<u64>);
    let Some(Ok(size)) = size else {
        return Err(io::Error::other(format!(
            "git answered '{}'",
            head.trim_end()
        )));
    };
    let mut content = Vec::new();
    answers.take(size + 1).read_to_end(&mut content)?;
    if content.pop() != Some(b'\n') || content.len() as u64 != size {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(content)
}

/// What a command that has to work writes to stdout.
fn answer(dir: &Path, args: &[&str]) -> Result<Vec<u8>, GitError> {
    succeed(command(dir, args), args)
}

fn succeed(mut command: Command, args: &[&str]) -> Result<Vec<u8>, GitError> {
    let output = command.output().map_err(GitError::NotStarted)?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    Err(GitError::Failed {
        command: args.join(" "),
        reason: reason(&output),
    })
}

/// Asks for the name behind HEAD, so a branch without a commit is found too.
fn branch(dir: &Path) -> Result<Option<String>, GitError> {
    let args = ["symbolic-ref", "--quiet", "HEAD"];
    let output = git(dir, &args)?;
    match output.status.code() {
        Some(0) => {
            let name = String::from_utf8_lossy(&without_line_end(output.stdout)).into_owned();
            Ok(Some(match name.strip_prefix("refs/heads/") {
                Some(branch) => branch.to_owned(),
                None => name,
            }))
        }
        // With `--quiet` this is the answer "HEAD is not a branch", not a failure.
        Some(1) => Ok(None),
        _ => Err(GitError::Failed {
            command: args.join(" "),
            reason: reason(&output),
        }),
    }
}

fn git(dir: &Path, args: &[&str]) -> Result<Output, GitError> {
    command(dir, args).output().map_err(GitError::NotStarted)
}

fn command(dir: &Path, args: &[&str]) -> Command {
    let mut command = Command::new("git");
    // Messages in one language, because `find_any` reads one.
    command.env("LC_ALL", "C").arg("-C").arg(dir).args(args);
    command
}

/// Reads names that end with a zero byte.
fn names(output: &[u8]) -> Vec<PathBuf> {
    output
        .split(|byte| *byte == 0)
        .filter(|name| !name.is_empty())
        .map(|name| OsString::from_vec(name.to_vec()).into())
        .collect()
}

fn reason(output: &Output) -> String {
    let text = String::from_utf8_lossy(&output.stderr);
    match text.trim() {
        "" => output.status.to_string(),
        text => text.to_owned(),
    }
}

fn without_line_end(mut bytes: Vec<u8>) -> Vec<u8> {
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
    }
    bytes
}
