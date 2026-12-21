//! `devflow epic`: the epic that is open.

mod start;

use std::io::Write;
use std::path::Path;

use super::Exit;
use super::documents::{DocumentError, document, finish, with_place};
use super::show::report;
use crate::adapters::git::{GitError, Repository};
use crate::adapters::project_files::{self, FileError};
use crate::core::kit::{PLAN, WORK};
use crate::core::{epic, tasks};
use crate::formats::plan::Epic;
use crate::formats::tasks::Task;
use crate::formats::{self, approval};

pub use start::{approve, start};

/// Reports every mistake in the documents of the open epic in one run.
pub fn check(dir: &Path, out: &mut dyn Write) -> Result<Exit, DocumentError> {
    let passed = check_open(&Repository::find(dir)?, out)?;
    finish(out, passed, "devflow epic check")
}

/// The same with the repository at hand. Gives whether nothing is wrong.
pub fn check_open(repository: &Repository, out: &mut dyn Write) -> Result<bool, DocumentError> {
    let root = &repository.root;
    let plan = project_files::plan(root)?;
    let open: Vec<_> = plan.iter().flat_map(epic::open).collect();
    if open.is_empty() {
        writeln!(out, "No epic is open in {PLAN}: there is nothing to check.")?;
    }
    let mut passed = true;
    for epic in open {
        let (id, title) = (epic.id, format!("{} {}", epic.id, epic.name));
        let folder = project_files::epic_folder(epic);
        let misnamed = project_files::misnamed_folders(root, epic)?;
        if !misnamed.is_empty() {
            let wrong = misnamed.iter().map(|other| {
                format!("{other}: {PLAN} names this epic '{title}'; expected {folder}")
            });
            passed &= report(out, &format!("{id} folder"), &wrong.collect::<Vec<_>>())?;
        }
        let file = format!("{folder}/epic.md");
        passed &= document(root, out, &format!("{id} epic.md"), &file, |text| {
            Ok(with_place(&file, formats::epic::mistakes(&title, text)))
        })?;
        let file = project_files::tasks_file(epic);
        let approved = approved_tasks(repository, epic)?;
        passed &= document(root, out, &format!("{id} tasks.md"), &file, |text| {
            let mut mistakes = tasks::mistakes(id, text);
            // A line that is not understood would look like a change.
            if mistakes.is_empty()
                && let Some(approved) = &approved
            {
                let now = formats::tasks::read(&file, id, text).map_err(FileError::Refused)?;
                mistakes = tasks::unlocked(id, approved, &now);
            }
            Ok(with_place(&file, mistakes))
        })?;
    }
    Ok(passed)
}

/// The tasks as the developer approved them: those in the first commit of the epic in which
/// `epic.md` says so. `None` before that.
fn approved_tasks(
    repository: &Repository,
    epic: &Epic,
) -> Result<Option<Vec<Task>>, DocumentError> {
    let file = format!("{}/epic.md", project_files::epic_folder(epic));
    for commit in repository.commits_since(WORK, &file)? {
        let text = repository.file_in(&commit, &file)?.unwrap_or_default();
        if matches!(approval::read(&text), Ok(Some(_))) {
            let file = project_files::tasks_file(epic);
            let text = repository.file_in(&commit, &file)?.unwrap_or_default();
            let tasks = formats::tasks::read(&file, epic.id, &text);
            return Ok(Some(tasks.map_err(FileError::Refused)?));
        }
    }
    Ok(None)
}

/// The newest state of a branch, here or as the last fetch saw it.
pub fn newest(repository: &Repository, branch: &str) -> Result<Result<String, String>, GitError> {
    let here = repository.commit_of(&format!("refs/heads/{branch}"))?;
    let remote = match repository.remote()? {
        Some(remote) => repository.commit_of(&format!("refs/remotes/{remote}/{branch}"))?,
        None => None,
    };
    Ok(match (here, remote) {
        (None, None) => Err(format!("there is no branch {branch} to start from.")),
        (Some(only), None) | (None, Some(only)) => Ok(only),
        (Some(here), Some(remote)) => {
            if repository.is_before(&here, &remote)? {
                Ok(remote)
            } else if repository.is_before(&remote, &here)? {
                Ok(here)
            } else {
                Err(format!(
                    "{branch} here and on the remote have both changed. Bring them together first."
                ))
            }
        }
    })
}
