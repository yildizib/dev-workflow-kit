//! Opens the files devflow keeps in a project and hands their text to the readers.

use std::fmt;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use crate::formats::config::{self, Config};
use crate::formats::plan::{self, Epic, Plan};
use crate::formats::tasks::{self, Task};
use crate::formats::terms::ReadError;

/// From the root of the repository.
pub const CONFIG: &str = ".devflow/config.yml";
/// From the root of the repository.
pub const PLAN: &str = "docs/plan/plan.md";

#[derive(Debug)]
pub enum FileError {
    /// The file is there, but its text could not be read.
    Unreadable {
        file: String,
        error: io::Error,
    },
    Refused(ReadError),
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { file, error } => write!(f, "{file} could not be read: {error}"),
            Self::Refused(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for FileError {}

/// `None` when devflow is not set up in the repository.
pub fn config(root: &Path) -> Result<Option<Config>, FileError> {
    text(root, CONFIG)?
        .map(|text| config::read(CONFIG, &text).map_err(FileError::Refused))
        .transpose()
}

/// `None` when the repository has no plan yet.
pub fn plan(root: &Path) -> Result<Option<Plan>, FileError> {
    text(root, PLAN)?
        .map(|text| plan::read(PLAN, &text).map_err(FileError::Refused))
        .transpose()
}

/// `None` when the epic has no tasks yet.
pub fn tasks(root: &Path, epic: &Epic) -> Result<Option<Vec<Task>>, FileError> {
    let file = tasks_file(epic);
    text(root, &file)?
        .map(|text| tasks::read(&file, epic.id, &text).map_err(FileError::Refused))
        .transpose()
}

/// From the root of the repository.
pub fn tasks_file(epic: &Epic) -> String {
    format!("docs/plan/{}-{}/tasks.md", epic.id, epic.name)
}

fn text(root: &Path, file: &str) -> Result<Option<String>, FileError> {
    match fs::read_to_string(root.join(file)) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(FileError::Unreadable {
            file: file.to_owned(),
            error,
        }),
    }
}
