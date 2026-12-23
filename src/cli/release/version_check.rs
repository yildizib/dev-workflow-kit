//! Asks the project for its version, in a clean copy of the commit that is meant.

use super::{DocumentError, Repository};
use crate::adapters::{project_files, shell};
use crate::core::version;

/// What the comparison found.
#[derive(Debug, PartialEq, Eq)]
pub enum Found {
    /// The project reports the number that is asked for.
    Same,
    /// The project names no command for its version, so nothing was compared.
    NotChecked,
}

/// Compares the version that the project reports at `commit` with `expected`. `place` names the
/// commit in words for the message. `Err` says why the command cannot go on.
pub(crate) fn check(
    repository: &Repository,
    commit: &str,
    expected: &str,
    place: &str,
) -> Result<Result<Found, String>, DocumentError> {
    let (folder, _) = repository.copy_in("version", &repository.content(commit)?)?;
    let Some(command) = project_files::config(&folder)?.and_then(|config| config.version) else {
        return Ok(Ok(Found::NotChecked));
    };
    let finished = match shell::run(&folder, &command, &[]) {
        Ok(finished) => finished,
        Err(error) => return Ok(Err(version::unreadable(&command, &error.to_string()))),
    };
    let said = String::from_utf8_lossy(&finished.output).into_owned();
    let reported = said.trim();
    if !finished.status.success() || reported.is_empty() {
        return Ok(Err(version::unreadable(&command, &said)));
    }
    match reported == expected {
        true => Ok(Ok(Found::Same)),
        false => Ok(Err(version::differs(place, &command, expected, reported))),
    }
}
