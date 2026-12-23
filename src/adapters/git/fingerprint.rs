//! The identity of the code that a proof is bound to (decision record 0005).

use std::fmt;
use std::io::Write;
use std::path::PathBuf;
use std::process::Stdio;

use super::{GitError, Repository, answer, command, names, reason, succeed};
use crate::adapters::agents;
use crate::core::checks::is_code;

/// Equal for equal code, whatever the branch, the machine and the documents beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fingerprint(String);

impl fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Repository {
    /// The fingerprint of a commit. git lists the files in one fixed order.
    pub fn fingerprint(&self, commit: &str) -> Result<Fingerprint, GitError> {
        let args = ["ls-tree", "-r", "-z", "--full-tree", commit];
        let listed = answer(&self.root, &args)?;
        let guides = agents::guide_files();
        let mut counted = Vec::with_capacity(listed.len());
        for entry in listed.split_inclusive(|byte| *byte == 0) {
            // `<mode> <type> <id>`, a tab, the path and a zero byte.
            let tab = entry.iter().position(|byte| *byte == b'\t');
            let path = tab.map_or(entry, |tab| &entry[tab + 1..]);
            if names(path).iter().any(|path| is_code(path, &guides)) {
                counted.extend_from_slice(entry);
            }
        }
        self.fed(&["hash-object", "--stdin"], &counted)
            .map(Fingerprint)
    }

    /// The files that count for the fingerprint and are not committed, so that the working copy is
    /// not the code of the last commit.
    pub fn uncommitted_code(&self) -> Result<Vec<PathBuf>, GitError> {
        let mut files = self.uncommitted()?;
        let guides = agents::guide_files();
        files.retain(|path| is_code(path, &guides));
        Ok(files)
    }

    /// The files that are changed, staged, deleted or new. Ignored files are not among them.
    pub fn uncommitted(&self) -> Result<Vec<PathBuf>, GitError> {
        let args = [
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
            "--ignore-submodules=none",
            // Then every entry is one name.
            "--no-renames",
        ];
        let mut command = command(&self.root, &args);
        // Otherwise `git status` writes what it learned about the files into the index.
        command.env("GIT_OPTIONAL_LOCKS", "0");
        let listed = succeed(command, &args)?;
        // Two letters and a blank stand before each name.
        let changed = listed.split(|byte| *byte == 0).filter_map(|e| e.get(3..));
        Ok(changed.flat_map(names).collect())
    }

    /// Runs git with `text` as its input and gives its answer, which is one line.
    pub(super) fn fed(&self, args: &[&str], text: &[u8]) -> Result<String, GitError> {
        let mut child = command(&self.root, args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(GitError::NotStarted)?;
        // git answers only after it has read everything, so neither waits for the other.
        let written = child.stdin.take().map(|mut input| input.write_all(text));
        let output = child.wait_with_output().map_err(GitError::NotStarted)?;
        let failed = |reason| GitError::Failed {
            command: args.join(" "),
            reason,
        };
        if !output.status.success() {
            return Err(failed(reason(&output)));
        }
        if let Some(Err(error)) = written {
            return Err(failed(error.to_string()));
        }
        Ok(String::from_utf8_lossy(&output.stdout)
            .trim_end()
            .to_owned())
    }
}
