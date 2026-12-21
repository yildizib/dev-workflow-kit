//! Reads and changes a repository through the `git` command.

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

    /// Whether any branch or tag has a commit, not only the one that is checked out.
    pub fn has_commits(&self) -> Result<bool, GitError> {
        let output = answer(&self.root, &["rev-list", "--max-count=1", "--all"])?;
        Ok(!output.is_empty())
    }

    pub fn remotes(&self) -> Result<Vec<String>, GitError> {
        let output = answer(&self.root, &["remote"])?;
        let names = String::from_utf8_lossy(&output);
        Ok(names.lines().map(str::to_owned).collect())
    }

    /// Commits exactly `files` as the first commit, makes `branches` from it and checks out
    /// `work`, one of them. What was staged before stays staged and is not committed.
    /// When a step fails, the branches and the checked out branch are as before.
    pub fn first_commit(
        &self,
        files: &[&str],
        message: &str,
        branches: &[&str],
        work: &str,
    ) -> Result<(), GitError> {
        let before = answer(&self.root, &["symbolic-ref", "HEAD"])?;
        let before = String::from_utf8_lossy(&without_line_end(before)).into_owned();
        let result = self.commit_and_branch(files, message, branches, work);
        if result.is_err() {
            // The first error is the one to report. A branch that was not made yet is no error.
            for branch in branches {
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
        branches: &[&str],
        work: &str,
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

        for branch in branches.iter().filter(|branch| **branch != work) {
            answer(&self.root, &["branch", "--no-track", branch, work])?;
        }
        answer(&self.root, &add).map(drop)
    }

    /// Whether the last commit holds `file`. Without any commit it does not.
    pub fn is_committed(&self, file: &str) -> Result<bool, GitError> {
        let output = git(&self.root, &["cat-file", "-e", &format!("HEAD:{file}")])?;
        Ok(output.status.success())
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
