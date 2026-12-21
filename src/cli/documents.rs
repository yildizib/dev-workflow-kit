//! How the documents of a project are checked, and how the result is shown.

use std::fmt;
use std::io::{self, Write};
use std::path::Path;

use super::Exit;
use super::secrets::SecretsError;
use super::show::{report, start};
use crate::adapters::git::{self, GitError};
use crate::adapters::project_files::{self, FileError};
use crate::formats::terms::Mistake;
use crate::formats::{approval, date};

/// What a command says, or why it is refused.
pub type Answer = Result<Result<String, String>, DocumentError>;

#[derive(Debug)]
pub enum DocumentError {
    Git(GitError),
    File(FileError),
    Secrets(SecretsError),
    Output(io::Error),
    /// A check command that could not be started.
    NotRun {
        command: String,
        error: io::Error,
    },
}

impl fmt::Display for DocumentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Git(error) => error.fmt(f),
            Self::File(error) => error.fmt(f),
            Self::Secrets(error) => error.fmt(f),
            Self::NotRun { command, error } => write!(f, "`{command}` could not be run: {error}"),
            Self::Output(error) => write!(f, "the result could not be written: {error}"),
        }
    }
}

impl From<GitError> for DocumentError {
    fn from(error: GitError) -> Self {
        Self::Git(error)
    }
}

impl From<SecretsError> for DocumentError {
    fn from(error: SecretsError) -> Self {
        Self::Secrets(error)
    }
}

impl From<FileError> for DocumentError {
    fn from(error: FileError) -> Self {
        Self::File(error)
    }
}

impl From<io::Error> for DocumentError {
    fn from(error: io::Error) -> Self {
        Self::Output(error)
    }
}

/// Reports what `mistakes` finds in the text of `file`. Gives whether nothing is wrong.
/// A document that is not written yet is no mistake, but it is never shown as passed.
pub fn document(
    root: &Path,
    out: &mut dyn Write,
    name: &str,
    file: &str,
    mistakes: impl FnOnce(&str) -> Result<Vec<String>, FileError>,
) -> Result<bool, DocumentError> {
    let Some(text) = project_files::text(root, file)? else {
        start(out, name)?;
        writeln!(out, "not written yet: {file} does not exist")?;
        return Ok(true);
    };
    Ok(report(out, name, &mistakes(&text)?)?)
}

/// The mistakes as they are shown.
pub fn with_place(file: &str, mistakes: Vec<Mistake>) -> Vec<String> {
    let mistakes = mistakes.into_iter();
    mistakes
        .map(|(line, message)| format!("{file}:{line}: {message}"))
        .collect()
}

/// A document that the developer approves, and the commands around it.
pub struct Approved {
    pub file: &'static str,
    /// Writes the file.
    pub start: &'static str,
    /// Checks it, and records the approval with `--approved`.
    pub check: &'static str,
    /// What comes after the approval.
    pub next: &'static str,
}

impl Approved {
    /// Goes on after a check that found nothing wrong: records the approval, or says what is
    /// next.
    pub fn go_on(
        &self,
        root: &Path,
        out: &mut dyn Write,
        is_approved: bool,
    ) -> Result<Exit, DocumentError> {
        let Self {
            file,
            start,
            check,
            next,
        } = self;
        let Some(text) = project_files::text(root, file)? else {
            writeln!(out, "\nNext step: `{start}` writes {file}.")?;
            out.flush()?;
            // What is not there cannot be approved.
            return Ok(if is_approved {
                Exit::Refused
            } else {
                Exit::Passed
            });
        };
        if is_approved {
            let today = today(root)?;
            project_files::change(root, file, &approval::accept(&text, &today))?;
            writeln!(
                out,
                "\nRecorded in {file}: approved by the developer on {today}.\n\nNext step: {next}"
            )?;
        } else if let Ok(Some(date)) = approval::read(&text) {
            writeln!(out, "\nThe developer approved {file} on {date}.")?;
        } else {
            writeln!(
                out,
                "\nNext step: show {file} to the developer. When they approve it, record that with \
                 `{check} --approved`."
            )?;
        }
        out.flush()?;
        Ok(Exit::Passed)
    }
}

/// The date that is written into a document.
pub fn today(root: &Path) -> Result<String, DocumentError> {
    Ok(date::day(git::local_time(root)?))
}

/// Ends a check. `command` runs it again.
pub fn finish(out: &mut dyn Write, passed: bool, command: &str) -> Result<Exit, DocumentError> {
    if !passed {
        writeln!(
            out,
            "\nNext step: correct what is failed, and run `{command}` again."
        )?;
    }
    out.flush()?;
    Ok(if passed { Exit::Passed } else { Exit::Refused })
}
