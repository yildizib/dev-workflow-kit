//! `devflow plan`: the releases and epics of the project.

use std::fmt;
use std::io::{self, Write};
use std::path::Path;

use super::Exit;
use super::show::{report, start};
use crate::adapters::git::{GitError, Repository};
use crate::adapters::project_files::{self, FileError};
use crate::core::kit::PLAN;
use crate::core::plan;

#[derive(Debug)]
pub enum PlanError {
    Git(GitError),
    File(FileError),
    Output(io::Error),
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Git(error) => error.fmt(f),
            Self::File(error) => error.fmt(f),
            Self::Output(error) => write!(f, "the result could not be written: {error}"),
        }
    }
}

impl From<GitError> for PlanError {
    fn from(error: GitError) -> Self {
        Self::Git(error)
    }
}

impl From<FileError> for PlanError {
    fn from(error: FileError) -> Self {
        Self::File(error)
    }
}

impl From<io::Error> for PlanError {
    fn from(error: io::Error) -> Self {
        Self::Output(error)
    }
}

/// Reports every mistake in one run. A document that is not written yet is no mistake.
pub fn check(dir: &Path, out: &mut dyn Write) -> Result<Exit, PlanError> {
    let root = Repository::find(dir)?.root;
    let Some(text) = project_files::text(&root, PLAN)? else {
        start(out, "plan")?;
        writeln!(out, "not written yet: {PLAN} does not exist")?;
        out.flush()?;
        return Ok(Exit::Passed);
    };
    let mistakes: Vec<_> = plan::mistakes(&text)
        .into_iter()
        .map(|(line, message)| format!("{PLAN}:{line}: {message}"))
        .collect();
    let passed = report(out, "plan", &mistakes)?;
    if !passed {
        writeln!(
            out,
            "\nNext step: correct what is failed, and run `devflow plan check` again."
        )?;
    }
    out.flush()?;
    Ok(if passed { Exit::Passed } else { Exit::Refused })
}
