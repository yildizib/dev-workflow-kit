//! `devflow release`: a release is checked, cut from `develop`, verified and shipped.

use std::io::Write;
use std::path::Path;

use super::Exit;
use super::documents::{Answer, DocumentError, finish};
use super::epic::newest;
use crate::adapters::git::Repository;
use crate::adapters::project_files::FileError;
use crate::core::kit::{PLAN, WORK};
use crate::core::release::{self, Readiness};
use crate::formats::plan::{self, Plan};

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
    finish(
        out,
        ready.is_ready(),
        &format!("devflow release check {version}"),
    )
}

/// Cuts `release/<version>` from `develop` when the release is ready.
pub fn start(dir: &Path, version: &str) -> Answer {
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
    let base = match newest(&repository, WORK)? {
        Ok(base) => base,
        Err(reason) => return Ok(Err(reason)),
    };
    repository.start_branch(&branch, &base)?;
    Ok(Ok(format!(
        "Release {version} is cut from {WORK} on the branch {branch}. {WORK} is free for the next \
         epic; nothing new enters the release.\n"
    )))
}
