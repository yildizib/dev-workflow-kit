//! `devflow hook <event>`: what the git hooks of a project call.

mod checks;
mod events;
mod pre_push;
mod pre_tool_use;
mod proof;

use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::documents::DocumentError;
use super::secrets::{self, SecretsError};
use crate::adapters::agent;
use crate::adapters::git::{GitError, Repository};
use crate::adapters::project_files::FileError;
use crate::core::commit::{self, Content};
use crate::core::kit::{CONFIG, WORK};
use crate::core::message;

pub use events::{post_tool_use, session_end, session_start, stop};
pub use pre_push::pre_push;
pub use pre_tool_use::pre_tool_use;

/// `pre-commit`: gives the reasons why the staged files must not be committed.
pub fn pre_commit(dir: &Path, out: &mut dyn Write) -> Result<Vec<String>, HookError> {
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
    reasons.extend(secrets::staged(&repository)?);
    // devflow writes its own commits from what is committed already or with a command that the
    // developer approved, and the scan above has read it.
    let is_of_agent = agent::is_running() && !is_by_devflow();
    if reasons.is_empty() && is_of_agent && !staged.is_empty() {
        reasons.extend(secrets::not_reviewed(&repository)?);
    }
    // What is refused anyway needs no slow check.
    if reasons.is_empty() {
        reasons = checks::of_a_commit(&repository, &staged, out)?;
    }
    Ok(reasons)
}

/// `commit-msg`. For a merge without a conflict git calls this hook and not `pre-commit`.
/// `file` holds the message.
pub fn commit_msg(dir: &Path, file: &Path) -> Result<Vec<String>, HookError> {
    let repository = Repository::find(dir)?;
    let mut reasons = place(&repository, &repository.staged()?)?;
    let text = fs::read(dir.join(file)).map_err(|error| HookError::Message {
        file: file.to_owned(),
        error,
    })?;
    let refused = message::refused(
        &String::from_utf8_lossy(&text),
        repository.branch.as_deref(),
        !repository.merged()?.is_empty(),
        agent::is_running(),
    );
    reasons.extend(refused.iter().map(ToString::to_string));
    if agent::is_running() {
        let recorded = crate::adapters::agents::recorded_model(&repository);
        let text = String::from_utf8_lossy(&text);
        reasons.extend(
            message::refused_for_model(&text, recorded.as_deref()).map(|why| why.to_string()),
        );
    }
    Ok(reasons)
}

/// Whether devflow itself makes the commit. The hook of an agent tool blocks a command that sets
/// the variable.
fn is_by_devflow() -> bool {
    std::env::var_os("DEVFLOW_COMMIT").is_some_and(|value| value == "1")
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
    let config_open = branch.starts_with("docs/") && is_config_open(repository)?;
    let reason = commit::misplaced(branch, content, is_by_devflow(), config_open);
    Ok(reason.iter().map(ToString::to_string).collect())
}

/// Whether a documents branch may change the configuration: `develop` holds no code of the project,
/// or its configuration cannot be read, so that no task could start to set it right.
pub fn is_config_open(repository: &Repository) -> Result<bool, HookError> {
    let Some(develop) = repository.commit_of(WORK)? else {
        return Ok(true);
    };
    let text = repository.file_in(&develop, CONFIG)?;
    if !text.is_some_and(|text| crate::formats::config::read(CONFIG, &text).is_ok()) {
        return Ok(true);
    }
    let guides = crate::adapters::agents::guide_files();
    let is_code = |file: &String| crate::core::checks::is_code_of_project(Path::new(file), &guides);
    Ok(!repository.files_in(&develop)?.iter().any(is_code))
}

#[derive(Debug)]
pub enum HookError {
    Git(GitError),
    File(FileError),
    Secrets(SecretsError),
    NoConfiguration,
    /// A command of the configuration.
    NotRun {
        command: String,
        error: io::Error,
    },
    Output(io::Error),
    /// The file with the message of the commit.
    Message {
        file: PathBuf,
        error: io::Error,
    },
    Text(fmt::Error),
    /// What git says about a push.
    Push(String),
}

impl fmt::Display for HookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Git(error) => error.fmt(f),
            Self::File(error) => error.fmt(f),
            Self::Secrets(error) => error.fmt(f),
            Self::NoConfiguration => write!(
                f,
                "{CONFIG} is not in what is checked, so nobody knows how to check the code. `git checkout HEAD -- {CONFIG}` brings it back; without one, \
                 run `devflow init`."
            ),
            Self::NotRun { command, error } => write!(f, "`{command}` could not be run: {error}"),
            Self::Output(error) => write!(f, "the result could not be written: {error}"),
            Self::Message { file, error } => {
                write!(f, "{} could not be read: {error}", file.display())
            }
            Self::Text(error) => error.fmt(f),
            Self::Push(line) => write!(f, "git described the push in an unknown way: '{line}'"),
        }
    }
}

impl From<GitError> for HookError {
    fn from(error: GitError) -> Self {
        Self::Git(error)
    }
}

impl From<DocumentError> for HookError {
    fn from(error: DocumentError) -> Self {
        match error {
            DocumentError::Git(error) => Self::Git(error),
            DocumentError::File(error) => Self::File(error),
            DocumentError::Secrets(error) => Self::Secrets(error),
            DocumentError::Output(error) => Self::Output(error),
            DocumentError::NotRun { command, error } => Self::NotRun { command, error },
        }
    }
}

impl From<SecretsError> for HookError {
    fn from(error: SecretsError) -> Self {
        Self::Secrets(error)
    }
}

impl From<FileError> for HookError {
    fn from(error: FileError) -> Self {
        Self::File(error)
    }
}

impl From<io::Error> for HookError {
    fn from(error: io::Error) -> Self {
        Self::Output(error)
    }
}

impl From<fmt::Error> for HookError {
    fn from(error: fmt::Error) -> Self {
        Self::Text(error)
    }
}
