//! `devflow epic`: the epic that is open.

mod accept;
mod cancel;
mod close;
mod issue;
mod review;
mod start;
mod update;
mod verify;

use std::io::Write;
use std::path::Path;

use super::Exit;
use super::documents::{DocumentError, document, finish, with_place};
use super::show::report;
use crate::adapters::git::{GitError, Repository};
use crate::adapters::project_files::{self, FileError};
use crate::core::kit::{PLAN, WORK};
use crate::core::task_changes::{self, State};
use crate::core::{epic, tasks};
use crate::formats;
use crate::formats::plan::Epic;

pub use accept::accept;
pub(crate) use accept::proved_and_reviewed;
pub use cancel::cancel;
pub(crate) use close::cleanup;
pub use close::close;
pub(crate) use review::ready;
pub use review::{Reading, record as record_review, show as show_review};
pub(crate) use start::write as write_frames;
pub use start::{approve, start};
pub use update::update;
pub use verify::{standing, verify, verify_fix};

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
        let mut states = committed_states(repository, epic)?;
        passed &= document(root, out, &format!("{id} epic.md"), &file, |text| {
            let mut mistakes = formats::epic::mistakes(&title, text);
            // What is recorded and not committed yet counts too.
            let mut seen = states.clone();
            seen.push(State {
                epic: text.to_owned(),
                tasks: Vec::new(),
            });
            if let Some(approved) = task_changes::approved_criteria(id, &seen) {
                let now = formats::epic::read(id, text).0;
                mistakes.extend(task_changes::epic_mistakes(id, &approved, &now));
            }
            Ok(with_place(&file, mistakes))
        })?;
        let about = project_files::text(root, &file)?;
        let file = project_files::tasks_file(epic);
        passed &= document(root, out, &format!("{id} tasks.md"), &file, |text| {
            let mut mistakes = tasks::mistakes(id, text);
            // A line that is not understood would look like a change.
            if mistakes.is_empty() {
                let now = formats::tasks::read(&file, id, text).map_err(FileError::Refused)?;
                // What is recorded and not committed yet counts too.
                if let Some(about) = about {
                    states.push(State {
                        epic: about,
                        tasks: now.clone(),
                    });
                }
                if let Some(approved) = task_changes::approved(states) {
                    mistakes = task_changes::mistakes(id, &approved, &now);
                }
            }
            Ok(with_place(&file, mistakes))
        })?;
    }
    Ok(passed)
}

/// The epic in each commit of its branch that changed `epic.md`, the oldest first.
fn committed_states(repository: &Repository, epic: &Epic) -> Result<Vec<State>, GitError> {
    let file = format!("{}/epic.md", project_files::epic_folder(epic));
    let commits = repository.commits_since(WORK, &file)?;
    let states = commits.iter();
    states
        .map(|commit| state(repository, epic, commit))
        .collect()
}

fn state(repository: &Repository, epic: &Epic, commit: &str) -> Result<State, GitError> {
    let file = format!("{}/epic.md", project_files::epic_folder(epic));
    let tasks = repository.file_in(commit, &project_files::tasks_file(epic))?;
    let tasks = tasks.unwrap_or_default();
    Ok(State {
        epic: repository.file_in(commit, &file)?.unwrap_or_default(),
        tasks: formats::tasks::read_all(epic.id, &tasks).0,
    })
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
