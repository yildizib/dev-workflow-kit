//! Every project runs its own devflow: the installed program goes on as the copy in the project.

use std::ffi::OsString;
use std::fmt;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::hooks;
use crate::adapters::git::{GitError, Repository};
use crate::adapters::program::{Copy, VERSION};
use crate::adapters::project_files::{self, FileError};
use crate::core::kit;

/// With the value `off` the program that was called runs, for the development of devflow.
pub const SWITCH: &str = "DEVFLOW_HANDOVER";

#[derive(Debug)]
pub enum HandoverError {
    Git(GitError),
    File(FileError),
    /// The file that names the version is empty.
    NoVersion,
    OtherVersion {
        wanted: String,
    },
    Copy {
        path: PathBuf,
        error: io::Error,
    },
}

impl fmt::Display for HandoverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Git(error) => error.fmt(f),
            Self::File(error) => error.fmt(f),
            Self::NoVersion => write!(
                f,
                "{0} is empty, so nobody knows which devflow this project runs. \
                 `git checkout HEAD -- {0}` restores it.",
                kit::VERSION
            ),
            Self::OtherVersion { wanted } => write!(
                f,
                "this project runs devflow {wanted} ({}), devflow has put no copy of it here, \
                 and the installed devflow is {VERSION}. Install devflow {wanted} and run the \
                 command again.",
                kit::VERSION
            ),
            Self::Copy { path, error } => write!(
                f,
                "the devflow of this project, {}, cannot be used: {error}. Delete the folder \
                 it is in and run the command again.",
                path.display()
            ),
        }
    }
}

impl From<GitError> for HandoverError {
    fn from(error: GitError) -> Self {
        Self::Git(error)
    }
}

impl From<FileError> for HandoverError {
    fn from(error: FileError) -> Self {
        Self::File(error)
    }
}

/// Goes on as the copy of the project that `dir` belongs to, and does not return then.
/// Returns when this program is the right one: outside of a project, when it is the copy,
/// or when it has just put the copy back that was missing, old or not from devflow.
pub fn run(dir: &Path, args: &[OsString], err: &mut dyn Write) -> Result<(), HandoverError> {
    // Without a usable repository the command itself says what is wrong.
    let Ok(repository) = Repository::find(dir) else {
        return Ok(());
    };
    let Some(wanted) = project_files::text(&repository.root, kit::VERSION)? else {
        return Ok(());
    };
    let wanted = wanted.trim();
    if wanted.is_empty() {
        return Err(HandoverError::NoVersion);
    }
    let copy = Copy::of(&repository)?;
    let unusable = |error| HandoverError::Copy {
        path: copy.path(),
        error,
    };
    if copy.is_running().map_err(unusable)? {
        if let Some(problem) = hooks::keep_on(&repository)? {
            let _ = writeln!(err, "devflow: git hooks: {problem}");
        }
        return Ok(());
    }
    if copy.version().map_err(unusable)?.as_deref() == Some(wanted) {
        return Err(unusable(copy.run(args)));
    }
    if wanted != VERSION {
        let wanted = wanted.to_owned();
        return Err(HandoverError::OtherVersion { wanted });
    }
    copy.put().map_err(unusable)?;
    // A note that cannot be written is no reason to stop.
    let _ = writeln!(
        err,
        "devflow: put devflow {VERSION} back into this project ({})\ndevflow: git hooks: {}",
        copy.path().display(),
        hooks::switch_on(&repository)?
    );
    Ok(())
}
