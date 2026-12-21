//! `devflow status`: where the project stands. Changes nothing.

use std::fmt::{self, Write};
use std::path::Path;

use crate::adapters::git::{GitError, Repository};
use crate::adapters::project_files::{self, FileError};
use crate::core::epic;
use crate::core::kit::PLAN;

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
    let Repository { root, branch } = Repository::find(dir)?;
    let branch = branch.as_deref().unwrap_or("none (detached HEAD)");
    let mut out = format!("Repository: {}\nBranch: {branch}\n", root.display());

    let Some(plan) = project_files::plan(&root)? else {
        let file = PLAN;
        write!(
            out,
            "\nNo plan yet: {file} does not exist.\n\
             Next step: write the releases and epics of the project into {file}.\n"
        )?;
        return Ok(out);
    };

    for release in &plan.releases {
        writeln!(out, "\nRelease {}: {}", release.version, release.title)?;
        let rows = release.epics.iter().map(|epic| {
            let name = format!("{} {}", epic.id, epic.name);
            (name, epic.status.name())
        });
        out += &table(rows.collect());
    }

    for epic in epic::open(&plan) {
        writeln!(out, "\nTasks of {} {}", epic.id, epic.name)?;
        match project_files::tasks(&root, epic)? {
            Some(tasks) => {
                let rows = tasks.iter().map(|task| {
                    let name = format!("{} {}", task.id, task.name);
                    (name, task.status.name())
                });
                out += &table(rows.collect());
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

/// One indented line for each row, with the second column aligned.
fn table(rows: Vec<(String, &str)>) -> String {
    let width = rows.iter().map(|(name, _)| name.chars().count()).max();
    let width = width.unwrap_or_default();
    rows.iter()
        .map(|(name, status)| format!("  {name:width$}  {status}\n"))
        .collect()
}
