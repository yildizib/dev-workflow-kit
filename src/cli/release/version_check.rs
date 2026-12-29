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

/// What the project says about its version before devflow could raise it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Before {
    /// Nothing is to be raised: the comparison found this.
    Stays(Found),
    /// `command` raises it. `reported` is the version now, when the project names it.
    ToRaise {
        command: String,
        reported: Option<String>,
    },
}

/// What the project itself says about its version.
pub(super) struct Project {
    raise: Option<String>,
    /// The command that prints the version, and what it printed.
    pub(super) reported: Option<(String, String)>,
}

/// Asks the project at `commit`, in a clean copy.
pub(super) fn ask(
    repository: &Repository,
    commit: &str,
) -> Result<Result<Project, String>, DocumentError> {
    let (folder, _) = repository.copy_in("version", &repository.content(commit)?)?;
    let config = project_files::config(&folder)?.unwrap_or_default();
    let raise = config.raise_version;
    let Some(command) = config.version else {
        let reported = None;
        return Ok(Ok(Project { raise, reported }));
    };
    let finished = match shell::run(&folder, &command, &[]) {
        Ok(finished) => finished,
        Err(error) => return Ok(Err(version::unreadable(&command, &error.to_string()))),
    };
    let said = String::from_utf8_lossy(&finished.output).into_owned();
    let version = said.trim();
    if !finished.status.success() || version.is_empty() {
        return Ok(Err(version::unreadable(&command, &said)));
    }
    let reported = Some((command, version.to_owned()));
    Ok(Ok(Project { raise, reported }))
}

fn compare(project: Project, expected: &str, place: &str) -> Result<Found, String> {
    match project.reported {
        None => Ok(Found::NotChecked),
        Some((_, reported)) if reported == expected => Ok(Found::Same),
        Some((command, reported)) => Err(version::differs(place, &command, expected, &reported)),
    }
}

/// As `check`, but a version that `raise_version` will raise is no reason to stop.
pub(crate) fn before_raising(
    repository: &Repository,
    commit: &str,
    expected: &str,
    place: &str,
) -> Result<Result<Before, String>, DocumentError> {
    let project = match ask(repository, commit)? {
        Ok(project) => project,
        Err(reason) => return Ok(Err(reason)),
    };
    let reported = project
        .reported
        .as_ref()
        .map(|(_, version)| version.clone());
    Ok(match &project.raise {
        Some(command) if reported.as_deref() != Some(expected) => Ok(Before::ToRaise {
            command: command.clone(),
            reported,
        }),
        _ => compare(project, expected, place).map(Before::Stays),
    })
}

/// Compares the version that the project reports at `commit` with `expected`. `place` names the
/// commit in words for the message. `Err` says why the command cannot go on.
pub(crate) fn check(
    repository: &Repository,
    commit: &str,
    expected: &str,
    place: &str,
) -> Result<Result<Found, String>, DocumentError> {
    Ok(ask(repository, commit)?.and_then(|project| compare(project, expected, place)))
}
