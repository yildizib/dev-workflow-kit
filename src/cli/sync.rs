//! `devflow sync`: what is carried to the trackers, and what waits.

mod push;

use std::path::Path;

use super::documents::{Answer, DocumentError};
use super::task::OnEpic;
use crate::adapters::git::Repository;
use crate::adapters::{forges, project_files};
use crate::core::connection::Connection;
use crate::core::forge::{self, Forge, State};
use crate::core::sync::{self, Difference, Pull, Seen};
use crate::formats::epic as epic_file;
use crate::formats::terms::Status;

/// Says whether the host is connected, what waits for it, and where the plan and the host differ.
/// It changes nothing, here or there: a difference is shown and never taken over.
pub fn status(dir: &Path) -> Answer {
    let repository = Repository::find(dir)?;
    let config = project_files::config(&repository.root)?.unwrap_or_default();
    let (forge, connection) = forges::connect(&repository, &config)?;
    let host = forges::pending_host(forge);
    let mut text = format!("{connection}\n");
    let fixes = repository.branches("hotfix/")?;
    for branch in &fixes {
        text += &format!(
            "\nA fix epic is open on {branch}. What waits for it is not listed here: \
             `devflow fix ship` pushes it and opens its pull request.\n"
        );
    }
    if config.trackers.is_empty() {
        text += "\nNothing is carried to a tracker, so nothing waits.\n";
        return Ok(Ok(text));
    }
    let Some(branch) = OnEpic::open(&repository)? else {
        text += match fixes.is_empty() {
            true => "\nNo epic is open, so nothing waits.\n",
            false => "\nNo other epic is open.\n",
        };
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
        text += &format!("\nThe plan cannot be compared with {host} while it is not connected.\n");
        return Ok(Ok(text));
    }
    let (seen, failed) = look(forge, &repository, &on, epic_issue);
    let found = sync::differences(
        (forge.name(), host),
        on.epic.id,
        on.epic.status,
        epic_issue,
        &on.tasks,
        &seen,
    );
    text += &differences(&found, host);
    if !failed.is_empty() {
        text += &format!("\nNot looked up on {host}:\n");
        for reason in failed {
            text += &format!("  {reason}\n");
        }
    }
    Ok(Ok(text))
}

fn differences(found: &[Difference], host: &str) -> String {
    if found.is_empty() {
        return format!("\nThe plan and {host} agree.\n");
    }
    let mut text =
        "\nDifferences: shown here, never taken over. The plan files are the source.\n".to_owned();
    for item in found {
        text += &format!("  {item}\n");
    }
    text
}

pub use push::push;

/// What waits for the host in the open epic; nothing for a project that names no tracker.
pub(super) fn pending_of(
    repository: &Repository,
    on: &OnEpic,
) -> Result<Vec<sync::Pending>, DocumentError> {
    let config = project_files::config(&repository.root)?.unwrap_or_default();
    if config.trackers.is_empty() {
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

/// What the host says about the issues and the pull requests that the plan names, and the pull
/// requests of the tasks that are still open. What could not be asked is told apart.
fn look(
    forge: &dyn Forge,
    repository: &Repository,
    on: &OnEpic,
    epic_issue: &str,
) -> (Seen, Vec<String>) {
    let host = forge.name();
    let number_of = |value: &str| forge::issue_number(host, value);
    let root = &repository.root;
    let mut seen = Seen::default();
    let mut failed = Vec::new();
    if let Some(number) = number_of(epic_issue) {
        match forge.issue_state(root, number) {
            Ok(state) => seen.epic_issue = Some(state),
            Err(reason) => failed.push(format!(
                "issue {}: {reason}",
                forge::reference(host, number)
            )),
        }
    }
    for task in &on.tasks {
        if let Some(number) = number_of(&task.issue) {
            match forge.issue_state(root, number) {
                Ok(state) => {
                    seen.issues.insert(task.id, state);
                }
                Err(reason) => failed.push(format!(
                    "issue {}: {reason}",
                    forge::reference(host, number)
                )),
            }
        }
        if let Some(number) = sync::pull_number(&task.pr) {
            match forge.pull_state(root, number) {
                Ok(state) => {
                    seen.pulls.insert(task.id, (number, state));
                }
                Err(reason) => failed.push(format!("pull request #{number}: {reason}")),
            }
        } else if task.status != Status::Completed && !task.branch.is_empty() {
            match forge.find_pull_request(root, &task.branch, None) {
                Ok(Some(found)) => {
                    let state = match found.state {
                        State::Open => Pull::Open,
                        State::Merged => Pull::Merged,
                        State::Closed => Pull::Closed,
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
