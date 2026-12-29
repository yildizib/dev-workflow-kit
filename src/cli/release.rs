//! `devflow release`: a release is checked, cut from `develop`, verified and shipped.

mod finished;
mod package;
mod raise;
mod ship;
mod verify;
mod version_check;

use std::io::Write;
use std::path::Path;

use super::Exit;
use super::documents::{Answer, DocumentError, finish};
use super::epic::newest;
use crate::adapters::agent;
use crate::adapters::git::Repository;
use crate::adapters::project_files::{self, FileError};
use crate::adapters::written_files::WrittenFiles;
use crate::core::kit::{PLAN, WORK};
use crate::core::message;
use crate::core::release::{self, Part, Readiness};
use crate::core::version;
use crate::formats::epic as epic_file;
use crate::formats::plan::{self, Plan, Release};
use crate::formats::terms::Status;

pub use finished::finish as back;
pub use package::package;
pub(crate) use package::preflight;
pub(crate) use raise::raise;
pub use ship::ship;
pub(crate) use ship::{Built, Publication, ask_where_built, connection, publish};
pub(crate) use verify::{Next, Standing, full_qa, standing};
pub use verify::{proof_file, verify};
pub(crate) use version_check::{Before, Found, before_raising, check as check_version};

/// The plan as `develop` holds it, or why there is none.
fn plan_on_develop(repository: &Repository) -> Result<Result<Plan, String>, DocumentError> {
    let base = match newest(repository, WORK)? {
        Ok(base) => base,
        Err(reason) => return Ok(Err(reason)),
    };
    let Some(text) = repository.file_in(&base, PLAN)? else {
        return Ok(Err(format!("{WORK} has no plan ({PLAN}).")));
    };
    let plan = plan::read(PLAN, &text).map_err(FileError::Refused)?;
    Ok(Ok(plan))
}

/// The version that is meant: the one given, or the first release that has no tag yet.
fn meant_version(plan: &Plan, tags: &[String], given: Option<&str>) -> Result<String, String> {
    match given {
        Some(version) => Ok(version.to_owned()),
        None => release::next(plan, tags)
            .map(|release| release.version.clone())
            .ok_or_else(|| "every release of the plan has a tag already.".to_owned()),
    }
}

fn report(out: &mut dyn Write, version: &str, ready: &Readiness) -> std::io::Result<()> {
    writeln!(out, "Release {version}")?;
    if ready.open.is_empty() {
        writeln!(out, "  Every epic is completed and merged into {WORK}.")?;
    } else {
        writeln!(out, "  Not ready: {}", ready.open.join(", "))?;
    }
    if ready.must_have.is_empty() {
        writeln!(
            out,
            "  The must-have list is empty: there is nothing to release."
        )?;
    } else {
        writeln!(out, "  Must have (you decide whether they are met):")?;
        for point in ready.must_have {
            writeln!(out, "    - {point}")?;
        }
    }
    Ok(())
}

/// Says whether the release can start, and why not.
pub fn check(
    dir: &Path,
    version: Option<&str>,
    out: &mut dyn Write,
) -> Result<Exit, DocumentError> {
    let repository = Repository::find(dir)?;
    let plan = match plan_on_develop(&repository)? {
        Ok(plan) => plan,
        Err(reason) => {
            writeln!(out, "{reason}")?;
            return finish(out, false, "devflow release check");
        }
    };
    let tags = repository.tags()?;
    let version = match meant_version(&plan, &tags, version) {
        Ok(version) => version,
        Err(reason) => {
            writeln!(out, "{reason}")?;
            return finish(out, false, "devflow release check");
        }
    };
    let Some(release) = release::find(&plan, &version) else {
        writeln!(out, "{PLAN} on {WORK} has no release {version}.")?;
        return finish(out, false, "devflow release check");
    };
    let ready = release::readiness(release);
    report(out, &version, &ready)?;
    let matches = match newest(&repository, WORK)? {
        Ok(base) => match before_raising(&repository, &base, &version, WORK)? {
            Ok(Before::Stays(Found::Same)) => true,
            Ok(Before::Stays(Found::NotChecked)) => {
                writeln!(out, "{}", version::not_checked())?;
                true
            }
            Ok(Before::ToRaise { command, reported }) => {
                let line = version::is_raised_later(&command, &version, reported.as_deref());
                writeln!(out, "{line}")?;
                true
            }
            Err(reason) => {
                writeln!(out, "Version of the project: {reason}")?;
                false
            }
        },
        Err(reason) => {
            writeln!(out, "{reason}")?;
            false
        }
    };
    finish(
        out,
        ready.is_ready() && matches,
        &format!("devflow release check {version}"),
    )
}

/// What each completed epic of the release brings to the notes, as `develop` holds it.
fn parts(
    repository: &Repository,
    base: &str,
    release: &Release,
) -> Result<Vec<Part>, DocumentError> {
    let mut parts = Vec::new();
    for epic in release
        .epics
        .iter()
        .filter(|epic| epic.status == Status::Completed)
    {
        let file = format!("{}/epic.md", project_files::epic_folder(epic));
        let text = repository.file_in(base, &file)?.unwrap_or_default();
        parts.push(Part {
            title: format!("{} {}", epic.id, epic.name),
            goal: epic.goal.clone(),
            criteria: epic_file::criteria(&text)
                .into_iter()
                .map(|line| line.trim_start_matches("- ").to_owned())
                .collect(),
        });
    }
    Ok(parts)
}

/// What is said beside the result when nothing could be compared.
fn note_of(found: &Found) -> String {
    match found {
        Found::Same => String::new(),
        Found::NotChecked => format!(" {}", version::not_checked()),
    }
}

/// Cuts `release/<version>` from `develop` when the release is ready, and commits the notes of
/// the release on it. `tag` names the model of the agent.
pub fn start(dir: &Path, version: &str, tag: Option<&str>) -> Answer {
    let repository = Repository::find(dir)?;
    if !repository.is_clean()? {
        return Ok(Err(
            "there are changes that are not committed. Commit them or put them away with \
             `git stash --include-untracked`, then start the release again."
                .to_owned(),
        ));
    }
    let tags = repository.tags()?;
    if let Some(reason) = release::refuse_version(version, &tags) {
        return Ok(Err(reason));
    }
    let plan = match plan_on_develop(&repository)? {
        Ok(plan) => plan,
        Err(reason) => return Ok(Err(reason)),
    };
    let Some(found) = release::find(&plan, version) else {
        return Ok(Err(format!("{PLAN} on {WORK} has no release {version}.")));
    };
    let ready = release::readiness(found);
    if !ready.is_ready() {
        let mut said = Vec::new();
        report(&mut said, version, &ready)?;
        return Ok(Err(format!(
            "the release is not ready:\n\n{}\nRun `devflow release check {version}` again when it \
             is.",
            String::from_utf8_lossy(&said)
        )));
    }
    let branch = release::branch(version);
    if repository.branches("release/")?.contains(&branch) {
        return Ok(Err(format!(
            "{branch} exists already. Go on there: `git switch {branch}`."
        )));
    }
    if agent::is_running() && !tag.is_some_and(message::is_tag) {
        return Ok(Err(format!("{}", message::Refused::Tag)
            + " Give it at the end: `devflow release start <version> AI-<vendor>-<model>`."));
    }
    let base = match newest(&repository, WORK)? {
        Ok(base) => base,
        Err(reason) => return Ok(Err(reason)),
    };
    let (mut note, raises) = match before_raising(&repository, &base, version, WORK)? {
        Ok(Before::Stays(found)) => (note_of(&found), None),
        Ok(Before::ToRaise { command, .. }) => (String::new(), Some(command)),
        Err(reason) => return Ok(Err(reason)),
    };
    let file = release::notes_file(version);
    if repository.file_in(&base, &file)?.is_some() {
        return Ok(Err(format!(
            "{file} is in {WORK} already, but devflow writes this file from the closed epics. Take \
             it out of {WORK} on a docs/ branch, with `git rm {file}` or, to keep its text, \
             `git mv {file} <other name>`. Then start the release again."
        )));
    }
    let before = match &repository.branch {
        Some(branch) => branch.clone(),
        None => repository.commit_of("HEAD")?.unwrap_or_default(),
    };
    repository.start_branch(&branch, &base)?;
    let notes = release::notes(found, &parts(&repository, &base, found)?);
    let mut written = WrittenFiles::default();
    let message = |what: &str| {
        let tag = tag.map(|tag| format!("\n\n{tag}")).unwrap_or_default();
        format!("Release {version}: {what}{tag}")
    };
    let result = written
        .write(&repository.root, &file, &notes)
        .map_err(|error| FileError::NotWritten {
            file: file.clone(),
            error,
        })
        .map_err(DocumentError::from)
        .and_then(|()| {
            repository
                .commit_as_devflow(&[&file], &message("Write the release notes"))
                .map_err(DocumentError::from)
        });
    if let Err(error) = result {
        // The files that were written are taken back, and the branch with them.
        written.undo();
        let _ = repository.go_back(&before, &[branch]);
        return Err(error);
    }
    if let Some(command) = raises {
        let message = message("Raise the version");
        match raise(&repository, &branch, &command, version, &message) {
            Ok(Ok(said)) => note = format!(" {said}"),
            Ok(Err(reason)) => {
                let gone = match repository.go_back(&before, std::slice::from_ref(&branch)) {
                    Ok(()) => format!("The branch {branch} is gone again."),
                    Err(error) => format!("The branch {branch} could not be taken back: {error}"),
                };
                return Ok(Err(format!(
                    "{reason}\n\n{gone} Put the command right on {WORK}, then \
                     start the release again."
                )));
            }
            Err(error) => {
                let _ = repository.go_back(&before, &[branch]);
                return Err(error);
            }
        }
    }
    Ok(Ok(format!(
        "Release {version} is cut from {WORK} on the branch {branch}, with its notes in {file}. \
         {WORK} is free for the next epic; nothing new enters the release.{note}\n\n\
         Next step: `devflow release verify` runs the full QA of the release.\n"
    )))
}
