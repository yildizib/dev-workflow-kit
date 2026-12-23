//! Opens the files devflow keeps in a project and hands their text to the readers.

use std::fmt;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;
use std::time::SystemTime;

use super::written_files::WrittenFiles;
use crate::core::kit::{BRAINSTORMS, CONFIG, DECISIONS, EPICS, PLAN};
use crate::core::standards::Record;
use crate::formats::brainstorm;
use crate::formats::config::{self, Config};
use crate::formats::decision;
use crate::formats::plan::{self, Epic, Plan};
use crate::formats::tasks::{self, Task, TaskId};
use crate::formats::terms::ReadError;

#[derive(Debug)]
pub enum FileError {
    /// The file is there, but its text could not be read.
    Unreadable {
        file: String,
        error: io::Error,
    },
    NotWritten {
        file: String,
        error: io::Error,
    },
    NotDeleted {
        file: String,
        error: io::Error,
    },
    Refused(ReadError),
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { file, error } => write!(f, "{file} could not be read: {error}"),
            Self::NotWritten { file, error } => write!(f, "{file} could not be written: {error}"),
            Self::NotDeleted { file, error } => write!(f, "{file} could not be deleted: {error}"),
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

/// Whether there is a file or folder at `path`, seen from the root of the repository.
pub fn exists(root: &Path, path: &str) -> Result<bool, FileError> {
    match fs::metadata(root.join(path)) {
        Ok(_) => Ok(true),
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            Ok(false)
        }
        Err(error) => Err(FileError::Unreadable {
            file: path.to_owned(),
            error,
        }),
    }
}

/// Every decision record, in the order of the names; none when the folder does not exist.
pub fn records(root: &Path) -> Result<Vec<Record>, FileError> {
    let mut records = Vec::new();
    for file in names(root, DECISIONS)? {
        if decision::number(&file).is_some() {
            let path = format!("{DECISIONS}/{file}");
            records.extend(text(root, &path)?.map(|text| Record { file, text }));
        }
    }
    Ok(records)
}

/// A file of a brainstorm.
pub struct Topic {
    /// Without its ending, for example `2026-12-21-payment`.
    pub name: String,
    pub text: String,
}

/// From the root of the repository.
pub fn topic_file(name: &str) -> String {
    format!("{BRAINSTORMS}/{name}.md")
}

/// Every topic, the oldest first; none when the folder does not exist.
pub fn topics(root: &Path) -> Result<Vec<Topic>, FileError> {
    let mut topics = Vec::new();
    for file in names(root, BRAINSTORMS)? {
        let name = file.strip_suffix(".md").unwrap_or_default();
        if brainstorm::topic(name).is_some() {
            let name = name.to_owned();
            let text = text(root, &topic_file(&name))?;
            topics.extend(text.map(|text| Topic { name, text }));
        }
    }
    Ok(topics)
}

/// What lies in a folder, sorted; nothing when the folder does not exist.
fn names(root: &Path, folder: &str) -> Result<Vec<String>, FileError> {
    let unreadable = |error| FileError::Unreadable {
        file: folder.to_owned(),
        error,
    };
    let entries = match fs::read_dir(root.join(folder)) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(unreadable(error)),
    };
    let name = |entry: io::Result<fs::DirEntry>| {
        Ok(entry
            .map_err(unreadable)?
            .file_name()
            .to_string_lossy()
            .into_owned())
    };
    let mut names = entries.map(name).collect::<Result<Vec<_>, _>>()?;
    names.sort();
    Ok(names)
}

/// When a file was last written and how long it is, so that a new report is not mistaken for an
/// old one. `None` when it does not exist.
pub fn written(root: &Path, file: &str) -> Result<Option<(SystemTime, u64)>, FileError> {
    let unreadable = |error| FileError::Unreadable {
        file: file.to_owned(),
        error,
    };
    match fs::metadata(root.join(file)) {
        Ok(data) => Ok(Some((data.modified().map_err(unreadable)?, data.len()))),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(unreadable(error)),
    }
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
    format!("{}/tasks.md", epic_folder(epic))
}

/// From the root of the repository.
pub fn proof_file(epic: &Epic, task: TaskId) -> String {
    format!("{}/proofs/{task}.md", epic_folder(epic))
}

pub fn epic_proof_file(epic: &Epic) -> String {
    format!("{}/proofs/epic.md", epic_folder(epic))
}

pub fn epic_folder(epic: &Epic) -> String {
    format!("{EPICS}/{}-{}", epic.id, epic.name)
}

/// The folders that carry the ID of the epic with another name than the plan gives it.
pub fn misnamed_folders(root: &Path, epic: &Epic) -> Result<Vec<String>, FileError> {
    let start = format!("{}-", epic.id);
    let folders = names(root, EPICS)?.into_iter();
    let folders = folders.filter(|name| name.starts_with(&start));
    let folders = folders.map(|name| format!("{EPICS}/{name}"));
    Ok(folders
        .filter(|folder| *folder != epic_folder(epic))
        .collect())
}

/// Writes a new file with its folders. Gives `false`, and changes nothing, when it exists.
pub fn create(root: &Path, file: &str, text: &str) -> Result<bool, FileError> {
    let mut written = WrittenFiles::default();
    match written.write(root, file, text) {
        Ok(()) => Ok(true),
        Err(error) => {
            written.undo();
            if error.kind() == ErrorKind::AlreadyExists {
                return Ok(false);
            }
            Err(not_written(file, error))
        }
    }
}

/// Gives a file that exists another text.
pub fn change(root: &Path, file: &str, text: &str) -> Result<(), FileError> {
    let mut written = WrittenFiles::default();
    let result = written.change(root, file, text);
    result.map_err(|error| not_written(file, error))
}

/// Writes a file, whether it exists or not.
pub fn put(root: &Path, file: &str, text: &str) -> Result<(), FileError> {
    if create(root, file, text)? {
        return Ok(());
    }
    change(root, file, text)
}

/// Takes a file away. A file that is not there is no mistake: `false`.
pub fn remove(root: &Path, file: &str) -> Result<bool, FileError> {
    match fs::remove_file(root.join(file)) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(not_written(file, error)),
    }
}

fn not_written(file: &str, error: io::Error) -> FileError {
    FileError::NotWritten {
        file: file.to_owned(),
        error,
    }
}

/// The text of any file, from the root of the repository; `None` when it does not exist.
pub fn text(root: &Path, file: &str) -> Result<Option<String>, FileError> {
    match fs::read_to_string(root.join(file)) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(FileError::Unreadable {
            file: file.to_owned(),
            error,
        }),
    }
}
