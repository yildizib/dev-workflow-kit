//! `devflow status`: where the project stands. Changes nothing.

use std::fmt::{self, Write};
use std::path::Path;

use super::show::table;
use super::task;
use crate::adapters::git::{GitError, Repository};
use crate::adapters::project_files::{self, FileError};
use crate::core::kit::{PLAN, PRODUCT, WORK};
use crate::core::{cycle, epic};
use crate::formats::plan::{Epic, Fix, Plan};
use crate::formats::proof;
use crate::formats::tasks::Task;
use crate::formats::terms::Status;

/// How many uncommitted files are named.
const SHOWN: usize = 5;

#[derive(Debug)]
pub enum StatusError {
    Git(GitError),
    Plan(FileError),
    Text(fmt::Error),
}

impl fmt::Display for StatusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Git(error) => error.fmt(f),
            Self::Plan(error) => error.fmt(f),
            Self::Text(error) => error.fmt(f),
        }
    }
}

impl From<GitError> for StatusError {
    fn from(error: GitError) -> Self {
        Self::Git(error)
    }
}

impl From<FileError> for StatusError {
    fn from(error: FileError) -> Self {
        Self::Plan(error)
    }
}

impl From<fmt::Error> for StatusError {
    fn from(error: fmt::Error) -> Self {
        Self::Text(error)
    }
}

/// The epics that say `completed` while their branch is not in `develop`: the status counts only
/// together with the merge that git shows.
fn unmerged(repository: &Repository, plan: &Plan) -> Result<String, StatusError> {
    let mut out = String::new();
    let epics = plan.releases.iter().flat_map(|release| &release.epics);
    for epic in epics.filter(|epic| epic.status == Status::Completed) {
        let branch = epic::branch(epic);
        let Some(tip) = repository.commit_of(&format!("refs/heads/{branch}"))? else {
            continue;
        };
        if !repository.is_in(&tip, WORK)? {
            writeln!(
                out,
                "\n{} {} says completed, but {branch} is not merged into {WORK}. Next step: \
                 `devflow epic close` goes on from there.",
                epic.id, epic.name
            )?;
        }
    }
    Ok(out)
}

/// The fix epics that are open: each has a branch `hotfix/...`, beside the open epic, and the plan
/// of the branch that is checked out may not know it.
fn fix_epics(repository: &Repository, plan: &Plan) -> Result<String, StatusError> {
    let mut out = String::new();
    let epics: Vec<&Epic> = plan
        .releases
        .iter()
        .flat_map(|release| &release.epics)
        .collect();
    for branch in repository.branches("hotfix/")? {
        let epic = epics.iter().find(|epic| epic::branch(epic) == branch);
        let next = match epic.and_then(|epic| epic.fix) {
            Some(Fix::Release) => {
                "`devflow fix verify`, `devflow epic review`, then the developer runs `devflow fix ship`"
            }
            _ => {
                "`devflow fix verify`, `devflow epic review`, then the developer runs \
                 `devflow fix ship <version>` and `devflow fix finish`"
            }
        };
        match epic {
            Some(epic) => writeln!(
                out,
                "\nFix epic {} {} is open on {branch}, beside the open epic. Next step: {next}.",
                epic.id, epic.name
            )?,
            None => writeln!(
                out,
                "\nA fix epic is open on {branch}, beside the open epic. `git switch {branch}` goes to it."
            )?,
        }
    }
    Ok(out)
}

/// The text for the project that `dir` belongs to.
pub fn text(dir: &Path) -> Result<String, StatusError> {
    let repository = Repository::find(dir)?;
    let Repository { root, branch } = &repository;
    let branch = branch.as_deref().unwrap_or("none (detached HEAD)");
    let mut out = format!("Repository: {}\nBranch: {branch}\n", root.display());
    out += &code(&repository)?;
    out += &format!("{}\n", super::agents::enforcement(&repository)?);

    let Some(plan) = project_files::plan(root)? else {
        let next = match project_files::exists(root, PRODUCT)? {
            true => {
                "`devflow product check` shows whether the product is approved; then \
                     `devflow plan new` starts the plan"
            }
            false => "`devflow product start` begins with what the product is",
        };
        write!(
            out,
            "\nNo plan yet: {PLAN} does not exist.\nNext step: {next}.\n"
        )?;
        return Ok(out);
    };

    for release in &plan.releases {
        writeln!(out, "\nRelease {}: {}", release.version, release.title)?;
        let rows = release.epics.iter().map(|epic| {
            let name = format!("{} {}", epic.id, epic.name);
            [name, epic.status.to_string()]
        });
        out += &table(&rows.collect::<Vec<_>>());
    }

    out += &unmerged(&repository, &plan)?;
    out += &fix_epics(&repository, &plan)?;
    for epic in epic::open(&plan) {
        let kind = epic.fix.map_or("", |fix| match fix {
            Fix::Hotfix => " (hotfix)",
            Fix::Release => " (release fix)",
        });
        writeln!(out, "\nTasks of {} {}{kind}", epic.id, epic.name)?;
        match project_files::tasks(root, epic)? {
            Some(tasks) => {
                let mut rows = Vec::new();
                for task in &tasks {
                    let name = format!("{} {}", task.id, task.name);
                    rows.push([name, standing(&repository, epic, task)?]);
                }
                out += &table(&rows);
            }
            None => writeln!(
                out,
                "  none yet: {} does not exist",
                project_files::tasks_file(epic)
            )?,
        }
    }
    if epic::open(&plan).next().is_some() {
        match super::epic::standing(&repository) {
            Ok(text) if text.is_empty() => {}
            Ok(text) => write!(out, "\n{text}")?,
            Err(error) => writeln!(out, "\nEpic verify: {error}")?,
        }
    }
    // Something that is wrong on the branch of the epic must not hide the rest.
    match task::next_step(&repository) {
        Ok(Some(Ok(text) | Err(text))) => writeln!(out, "\nNext step: {text}")?,
        Err(error) => writeln!(out, "\nNext step: {error}")?,
        Ok(None) => {}
    }
    Ok(out)
}

/// The status of a task, which falls back when its proof is not for the code of its branch.
fn standing(repository: &Repository, epic: &Epic, task: &Task) -> Result<String, StatusError> {
    if let (Status::Blocked, Some(reason)) = (task.status, &task.blocked) {
        return Ok(format!("{} ({reason})", task.status));
    }
    if task.status != Status::Verified {
        return Ok(task.status.to_string());
    }
    let proof = project_files::text(&repository.root, &project_files::proof_file(epic, task.id))?;
    let proven = proof.as_deref().and_then(proof::fingerprint);
    let code = match repository.commit_of(&format!("refs/heads/{}", task.branch))? {
        Some(commit) => Some(repository.fingerprint(&commit)?.to_string()),
        None => None,
    };
    let status = cycle::holding(task.status, proven, code.as_deref());
    let why = match (proven, status == task.status) {
        (_, true) => "",
        (None, _) => " (verified, but without a proof)",
        _ if code.is_none() => " (verified, but its branch is missing)",
        _ => " (verified before the code changed)",
    };
    Ok(format!("{status}{why}"))
}

/// Which code is committed, and what is not committed yet.
fn code(repository: &Repository) -> Result<String, StatusError> {
    let mut out = String::new();
    if let Some(commit) = repository.commit_of("HEAD")? {
        let fingerprint = repository.fingerprint(&commit)?.to_string();
        writeln!(out, "Code: {:.12}", fingerprint)?;
    }
    let changed = repository.uncommitted_code()?;
    if !changed.is_empty() {
        let shown = changed
            .iter()
            .take(SHOWN)
            .map(|file| file.display().to_string());
        write!(
            out,
            "Not committed: {}",
            shown.collect::<Vec<_>>().join(", ")
        )?;
        match changed.len().saturating_sub(SHOWN) {
            0 => writeln!(out)?,
            more => writeln!(out, " and {more} more")?,
        }
    }
    Ok(out)
}
