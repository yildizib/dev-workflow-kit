//! Opens the files of the plan folder and hands their text to the readers.

use std::fmt;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use crate::formats::plan::{self, Epic, Plan};
use crate::formats::tasks::{self, Task};
use crate::formats::terms::ReadError;

/// From the root of the repository.
pub const PLAN: &str = "docs/plan/plan.md";

#[derive(Debug)]
pub enum PlanFileError {
    /// The file is there, but its text could not be read.
    Unreadable {
        file: String,
        error: io::Error,
    },
    Refused(ReadError),
}

impl fmt::Display for PlanFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { file, error } => write!(f, "{file} could not be read: {error}"),
            Self::Refused(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for PlanFileError {}

/// `None` when the repository has no plan yet.
pub fn plan(root: &Path) -> Result<Option<Plan>, PlanFileError> {
    text(root, PLAN)?
        .map(|text| plan::read(PLAN, &text).map_err(PlanFileError::Refused))
        .transpose()
}

/// `None` when the epic has no tasks yet.
pub fn tasks(root: &Path, epic: &Epic) -> Result<Option<Vec<Task>>, PlanFileError> {
    let file = tasks_file(epic);
    text(root, &file)?
        .map(|text| tasks::read(&file, epic.id, &text).map_err(PlanFileError::Refused))
        .transpose()
}

/// From the root of the repository.
pub fn tasks_file(epic: &Epic) -> String {
    format!("docs/plan/{}-{}/tasks.md", epic.id, epic.name)
}

fn text(root: &Path, file: &str) -> Result<Option<String>, PlanFileError> {
    match fs::read_to_string(root.join(file)) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(PlanFileError::Unreadable {
            file: file.to_owned(),
            error,
        }),
    }
}
