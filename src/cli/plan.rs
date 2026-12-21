//! `devflow plan`: the releases and epics of the project.

use std::fmt;
use std::io::{self, Write};
use std::path::Path;

use super::Exit;
use super::show::{report, start};
use crate::adapters::git::{GitError, Repository};
use crate::adapters::project_files::{self, FileError};
use crate::core::kit::{GUIDE, PLAN, SESSION, STANDARDS};
use crate::core::{plan, standards};
use crate::formats::guide::{self, Reference};
use crate::formats::plan::Mistake;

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

/// Reports every mistake in one run: in the plan and in the documents it stands on.
pub fn check(dir: &Path, out: &mut dyn Write) -> Result<Exit, PlanError> {
    let root = Repository::find(dir)?.root;
    let mut passed = document(&root, out, "plan", PLAN, |text| {
        Ok(with_place(PLAN, plan::mistakes(text)))
    })?;
    passed &= document(&root, out, "standards", STANDARDS, |text| {
        let records = project_files::records(&root)?;
        Ok(with_place(STANDARDS, standards::mistakes(text, &records)))
    })?;
    passed &= document(&root, out, "references", GUIDE, |_| {
        broken_references(&root)
    })?;
    if !passed {
        writeln!(
            out,
            "\nNext step: correct what is failed, and run `devflow plan check` again."
        )?;
    }
    out.flush()?;
    Ok(if passed { Exit::Passed } else { Exit::Refused })
}

/// Reports what `mistakes` finds in the text of `file`. Gives whether nothing is wrong.
/// A document that is not written yet is no mistake, but it is never shown as passed.
fn document(
    root: &Path,
    out: &mut dyn Write,
    name: &str,
    file: &str,
    mistakes: impl FnOnce(&str) -> Result<Vec<String>, FileError>,
) -> Result<bool, PlanError> {
    let Some(text) = project_files::text(root, file)? else {
        start(out, name)?;
        writeln!(out, "not written yet: {file} does not exist")?;
        return Ok(true);
    };
    Ok(report(out, name, &mistakes(&text)?)?)
}

fn with_place(file: &str, mistakes: Vec<Mistake>) -> Vec<String> {
    let mistakes = mistakes.into_iter();
    mistakes
        .map(|(line, message)| format!("{file}:{line}: {message}"))
        .collect()
}

/// What the agent guide points to and what does not exist.
pub fn broken_references(root: &Path) -> Result<Vec<String>, FileError> {
    let text = project_files::text(root, GUIDE)?.unwrap_or_default();
    let mut problems = Vec::new();
    for Reference { line, path } in guide::references(&text) {
        if path != SESSION && !project_files::exists(root, &path)? {
            problems.push(format!("{GUIDE}:{line}: {path} does not exist"));
        }
    }
    Ok(problems)
}
