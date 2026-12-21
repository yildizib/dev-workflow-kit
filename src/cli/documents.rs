//! How the documents of a project are checked, and how the result is shown.

use std::fmt;
use std::io::{self, Write};
use std::path::Path;

use super::Exit;
use super::show::{report, start};
use crate::adapters::git::{self, GitError};
use crate::adapters::project_files::{self, FileError};
use crate::formats::date;
use crate::formats::terms::Mistake;

#[derive(Debug)]
pub enum DocumentError {
    Git(GitError),
    File(FileError),
    Output(io::Error),
}

impl fmt::Display for DocumentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Git(error) => error.fmt(f),
            Self::File(error) => error.fmt(f),
            Self::Output(error) => write!(f, "the result could not be written: {error}"),
        }
    }
}

impl From<GitError> for DocumentError {
    fn from(error: GitError) -> Self {
        Self::Git(error)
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
