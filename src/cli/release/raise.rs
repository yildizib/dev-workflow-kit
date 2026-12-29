//! Raises the version of the project with the project's own command, in a commit of its own.

use super::version_check::ask;
use super::{DocumentError, Repository};
use crate::adapters::git::GitError;
use crate::adapters::shell;
use crate::core::version;
use crate::formats::config::NUMBER;

/// Runs `command` for the number `version` on `branch`, which is checked out with nothing
/// changed, and commits what it changed with `message`. Gives the sentence that says what
/// happened. `Err` says why the version was not raised; then the branch and the files are as they
/// were.
pub(crate) fn raise(
    repository: &Repository,
    branch: &str,
    command: &str,
    version: &str,
    message: &str,
) -> Result<Result<String, String>, DocumentError> {
    let before = repository.commit_of("HEAD")?.unwrap_or_default();
    let why = match run(repository, &before, command, version, message) {
        Ok(Ok(said)) => return Ok(Ok(said)),
        Ok(Err(why)) => why,
        Err(error) => error.to_string(),
    };
    let mut why = version::not_raised(command, version, &why);
    // The first reason is the one that helps; it must not be lost behind the second.
    why += &match repository.take_back(branch, &before) {
        Ok(()) => "\n\nWhat it changed in the files is taken back.".to_owned(),
        Err(error) => format!("\n\nIts changes could not be taken back: {error}"),
    };
    Ok(Err(why))
}

fn run(
    repository: &Repository,
    before: &str,
    command: &str,
    version: &str,
    message: &str,
) -> Result<Result<String, String>, DocumentError> {
    let finished = shell::run(&repository.root, &command.replace(NUMBER, version), &[]);
    let finished = finished.map_err(|error| DocumentError::NotRun {
        command: command.to_owned(),
        error,
    })?;
    if !finished.status.success() {
        let said = String::from_utf8_lossy(&finished.output);
        return Ok(Err(format!("the command failed: {}", said.trim())));
    }
    if repository.commit_of("HEAD")?.as_deref() != Some(before) {
        let why = "the command made a commit or left the branch. It must only change files; \
                   devflow commits them. A branch or a tag that it made is still there.";
        return Ok(Err(why.to_owned()));
    }
    let has_changed = !repository.is_clean()?;
    if has_changed {
        match repository.commit_all_as_devflow(message) {
            Ok(()) => {}
            Err(GitError::Failed { reason, .. }) => {
                return Ok(Err(format!("the commit was stopped:\n\n{reason}")));
            }
            Err(error) => return Err(error.into()),
        }
    }
    let project = ask(repository, "HEAD")?;
    Ok(project.and_then(|project| match project.reported {
        None => Ok(format!(
            "{} {}",
            version::was_run(command, version, has_changed),
            version::not_checked()
        )),
        Some((_, reported)) if reported == version => {
            Ok(version::was_run(command, version, has_changed))
        }
        Some((reader, reported)) => Err(format!(
            "after it the project reports version {reported} (read by `{reader}`)."
        )),
    }))
}
