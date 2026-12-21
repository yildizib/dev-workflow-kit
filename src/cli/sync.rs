//! `devflow sync`: what is carried to the trackers, and what waits.

mod push;

use std::path::Path;

use super::documents::{Answer, DocumentError};
use super::task::OnEpic;
use crate::adapters::git::Repository;
use crate::adapters::{github, project_files};
use crate::core::connection::Connection;
use crate::core::sync::{self, Difference, Pull, Seen};
use crate::formats::config::Tracker;
use crate::formats::epic as epic_file;
use crate::formats::terms::Status;

/// Says whether GitHub is connected, what waits for it, and where the plan and GitHub differ.
/// It changes nothing, here or there: a difference is shown and never taken over.
pub fn status(dir: &Path) -> Answer {
    let repository = Repository::find(dir)?;
    let config = project_files::config(&repository.root)?.unwrap_or_default();
    let connection = github::connection(&repository, &config)?;
    let mut text = format!("{connection}\n");
    if !config.trackers.contains(&Tracker::Github) {
        text += "\nNothing is carried to a tracker, so nothing waits.\n";
        return Ok(Ok(text));
    }
    let Some(branch) = OnEpic::open(&repository)? else {
        text += "\nNo epic is open, so nothing waits.\n";
        return Ok(Ok(text));
    };
    let on = match OnEpic::find(&repository, &branch)? {
        Ok(on) => on,
        Err(reason) => return Ok(Err(reason)),
    };
    let file = format!("{}/epic.md", project_files::epic_folder(&on.epic));
    let epic_text = repository.file_in(&on.base, &file)?.unwrap_or_default();
    let epic_issue = epic_file::issue_value(&epic_text);

    let ahead = ahead(&repository, &on)?;
    let pending = sync::pending(epic_issue, &on.tasks, &ahead);
    if pending.is_empty() {
        text += "\nNothing waits.\n";
    } else {
        text += "\nPending: `devflow sync push` carries it.\n";
        for item in &pending {
            text += &format!("  {item}\n");
        }
    }

    if !matches!(connection, Connection::Connected(_)) {
        text += "\nThe plan cannot be compared with GitHub while it is not connected.\n";
        return Ok(Ok(text));
    }
    let (seen, failed) = look(&repository, &on, epic_issue);
    let found = sync::differences(on.epic.id, on.epic.status, epic_issue, &on.tasks, &seen);
    text += &differences(&found);
    if !failed.is_empty() {
        text += "\nNot looked up on GitHub:\n";
        for reason in failed {
            text += &format!("  {reason}\n");
        }
    }
    Ok(Ok(text))
}

fn differences(found: &[Difference]) -> String {
    if found.is_empty() {
        return "\nThe plan and GitHub agree.\n".to_owned();
    }
    let mut text =
        "\nDifferences: shown here, never taken over. The plan files are the source.\n".to_owned();
    for item in found {
        text += &format!("  {item}\n");
    }
    text
}

pub use push::push;

/// What waits for GitHub in the open epic; nothing for a project that names no tracker.
pub(super) fn pending_of(
    repository: &Repository,
    on: &OnEpic,
) -> Result<Vec<sync::Pending>, DocumentError> {
    let config = project_files::config(&repository.root)?.unwrap_or_default();
    if !config.trackers.contains(&Tracker::Github) {
        return Ok(Vec::new());
    }
    let file = format!("{}/epic.md", project_files::epic_folder(&on.epic));
    let epic_text = repository.file_in(&on.base, &file)?.unwrap_or_default();
    let ahead = ahead(repository, on)?;
    Ok(sync::pending(
        epic_file::issue_value(&epic_text),
        &on.tasks,
        &ahead,
    ))
}

/// The branches of the open epic that the remote does not have in full.
pub(super) fn ahead(
    repository: &Repository,
    on: &OnEpic,
) -> Result<Vec<(String, Option<usize>)>, DocumentError> {
    let Some(remote) = repository.remote()? else {
        return Ok(Vec::new());
    };
    let prefix = format!("feature/{}-", on.epic.id);
    let mut names = vec![on.branch.clone()];
    for name in repository.branches("feature/")? {
        if name.starts_with(&prefix) && !names.contains(&name) {
            names.push(name);
        }
    }
    let mut found = Vec::new();
    for name in names {
        // A branch that only the remote has is not ours to push.
        if repository
            .commit_of(&format!("refs/heads/{name}"))?
            .is_none()
        {
            continue;
        }
        let commits = repository.commits_ahead(&remote, &name)?;
        found.push((name, commits));
    }
    Ok(found)
}

/// What GitHub says about the issues and the pull requests that the plan names, and the pull
/// requests of the tasks that are still open. What could not be asked is told apart.
fn look(repository: &Repository, on: &OnEpic, epic_issue: &str) -> (Seen, Vec<String>) {
    let root = &repository.root;
    let mut seen = Seen::default();
    let mut failed = Vec::new();
    if let Some(number) = sync::issue_number(epic_issue) {
        match github::issue_state(root, number) {
            Ok(state) => seen.epic_issue = Some(state),
            Err(reason) => failed.push(format!("issue github#{number}: {reason}")),
        }
    }
    for task in &on.tasks {
        if let Some(number) = sync::issue_number(&task.issue) {
            match github::issue_state(root, number) {
                Ok(state) => {
                    seen.issues.insert(task.id, state);
                }
                Err(reason) => failed.push(format!("issue github#{number}: {reason}")),
            }
        }
        if let Some(number) = sync::pull_number(&task.pr) {
            match github::pull_state(root, number) {
                Ok(state) => {
                    seen.pulls.insert(task.id, (number, state));
                }
                Err(reason) => failed.push(format!("pull request #{number}: {reason}")),
            }
        } else if task.status != Status::Completed && !task.branch.is_empty() {
            match github::pull_request(root, &task.branch) {
                Ok(Some(found)) => {
                    let state = match found.state {
                        github::State::Open => Pull::Open,
                        github::State::Merged => Pull::Merged,
                        github::State::Closed => Pull::Closed,
                    };
                    seen.pulls.insert(task.id, (found.number, state));
                }
                Ok(None) => {}
                Err(reason) => failed.push(format!("pull request of {}: {reason}", task.branch)),
            }
        }
    }
    (seen, failed)
}
