//! `devflow hook <event>`: what the git hooks of a project call.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::adapters::git::{GitError, Repository};
use crate::core::commit::{self, Content};
use crate::core::kit::WORK;

/// `pre-commit`: gives the reasons why the staged files must not be committed.
pub fn pre_commit(dir: &Path) -> Result<Vec<String>, HookError> {
    let repository = Repository::find(dir)?;
    let staged = repository.staged()?;
    let mut reasons = place(&repository, &staged)?;
    let mut ignored = repository.tracked_but_ignored()?;
    ignored.retain(|file| staged.contains(file));
    if !ignored.is_empty() {
        let mut text = "a .gitignore names these staged files. Take them out with \
             `git rm --cached <file>`, which keeps them on the disk, or correct the .gitignore:"
            .to_owned();
        commit::list(&mut text, &ignored)?;
        reasons.push(text);
    }
    Ok(reasons)
}

/// `commit-msg`. For a merge without a conflict git calls this hook and not `pre-commit`.
pub fn commit_msg(dir: &Path) -> Result<Vec<String>, HookError> {
    let repository = Repository::find(dir)?;
    let staged = repository.staged()?;
    place(&repository, &staged)
}

/// Whether the commit belongs on its branch.
fn place(repository: &Repository, staged: &[PathBuf]) -> Result<Vec<String>, HookError> {
    // Without a branch, as in a rebase, no branch changes yet.
    let Some(branch) = &repository.branch else {
        return Ok(Vec::new());
    };
    let merged = repository.merged()?;
    let content = if merged.is_empty() {
        Content::Files(staged)
    } else {
        let mut is_from_work = true;
        for commit in &merged {
            is_from_work &= repository.is_in(commit, WORK)?;
        }
        Content::Merge { is_from_work }
    };
    let reason = commit::misplaced(branch, content);
    Ok(reason.iter().map(ToString::to_string).collect())
}

#[derive(Debug)]
pub enum HookError {
    Git(GitError),
    Text(fmt::Error),
}

impl fmt::Display for HookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Git(error) => error.fmt(f),
            Self::Text(error) => error.fmt(f),
        }
    }
}

impl From<GitError> for HookError {
    fn from(error: GitError) -> Self {
        Self::Git(error)
    }
}

impl From<fmt::Error> for HookError {
    fn from(error: fmt::Error) -> Self {
        Self::Text(error)
    }
}
