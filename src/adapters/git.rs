//! Reads a repository through the `git` command. Nothing here changes a repository.

use std::ffi::OsString;
use std::fmt;
use std::io;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repository {
    /// The top folder of the working copy.
    pub root: PathBuf,
    /// `None` when no branch is checked out (a detached HEAD).
    pub branch: Option<String>,
}

#[derive(Debug)]
pub enum GitError {
    NotStarted(io::Error),
    /// `dir` has no working copy that git can use; `reason` is what git says.
    NoRepository {
        dir: PathBuf,
        reason: String,
    },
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
            Self::NoRepository { dir, reason } => write!(
                f,
                "no usable git repository in '{}' (git: {reason}). \
                 Run devflow inside the repository of your project.",
                dir.display()
            ),
            Self::Failed { command, reason } => write!(f, "`git {command}` failed: {reason}"),
        }
    }
}

impl std::error::Error for GitError {}

impl Repository {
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
        let output = answer(&self.root, &args)?;
        let names = output.split(|byte| *byte == 0);
        Ok(names
            .filter(|name| !name.is_empty())
            .map(|name| OsString::from_vec(name.to_vec()).into())
            .collect())
    }

    /// The folder in which git looks for hooks.
    pub fn hooks(&self) -> Result<PathBuf, GitError> {
        let output = answer(&self.root, &["rev-parse", "--git-path", "hooks"])?;
        // The answer can be relative to the folder git ran in.
        Ok(self.root.join(OsString::from_vec(without_line_end(output))))
    }

    /// Whether the last commit holds `file`. Without any commit it does not.
    pub fn is_committed(&self, file: &str) -> Result<bool, GitError> {
        let output = git(&self.root, &["cat-file", "-e", &format!("HEAD:{file}")])?;
        Ok(output.status.success())
    }
}

/// What a command that has to work writes to stdout.
fn answer(dir: &Path, args: &[&str]) -> Result<Vec<u8>, GitError> {
    let output = git(dir, args)?;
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
    Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(GitError::NotStarted)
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
