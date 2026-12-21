//! `devflow status`: where the project stands. Changes nothing.

use std::fmt::{self, Write};
use std::path::Path;

use super::show::table;
use crate::adapters::git::{GitError, Repository};
use crate::adapters::project_files::{self, FileError};
use crate::core::epic;
use crate::core::kit::{PLAN, PRODUCT};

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

/// The text for the project that `dir` belongs to.
pub fn text(dir: &Path) -> Result<String, StatusError> {
    let repository = Repository::find(dir)?;
    let Repository { root, branch } = &repository;
    let branch = branch.as_deref().unwrap_or("none (detached HEAD)");
    let mut out = format!("Repository: {}\nBranch: {branch}\n", root.display());
    out += &code(&repository)?;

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

    for epic in epic::open(&plan) {
        writeln!(out, "\nTasks of {} {}", epic.id, epic.name)?;
        match project_files::tasks(root, epic)? {
            Some(tasks) => {
                let rows = tasks.iter().map(|task| {
                    let name = format!("{} {}", task.id, task.name);
                    [name, task.status.to_string()]
                });
                out += &table(&rows.collect::<Vec<_>>());
            }
            None => writeln!(
                out,
                "  none yet: {} does not exist",
                project_files::tasks_file(epic)
            )?,
        }
    }
    Ok(out)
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
