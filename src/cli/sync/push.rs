//! `devflow sync push`: carries to the host what waited for it, and writes the numbers back.

use std::path::Path;

use super::ahead;
use crate::adapters::git::{GitError, Repository};
use crate::adapters::{agent, forges, project_files};
use crate::cli::documents::{Answer, DocumentError};
use crate::cli::task::OnEpic;
use crate::core::forge::{self, Forge};
use crate::core::message;
use crate::core::sync::{Issue, pending};
use crate::formats::epic as epic_file;
use crate::formats::status_line::with_value;
use crate::formats::tasks::{self, Task};
use crate::formats::terms::Status;

/// What the steps did, and the files as they are now.
struct Work {
    epic: String,
    tasks: String,
    /// What was done on the host, for the message.
    done: Vec<String>,
}

pub fn push(dir: &Path, tag: Option<&str>) -> Answer {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    let config = project_files::config(root)?.unwrap_or_default();
    let (forge, connection) = forges::connect(&repository, &config)?;
    if !connection.is_connected() {
        return Ok(Err(format!("nothing was carried: {connection}")));
    }
    let Some(branch) = OnEpic::open(&repository)? else {
        return Ok(Err("no epic is open, so nothing waits.".to_owned()));
    };
    let on = match OnEpic::find(&repository, &branch)? {
        Ok(on) => on,
        Err(reason) => return Ok(Err(reason)),
    };
    if repository.branch.as_deref() != Some(&*on.branch) {
        return Ok(Err(format!(
            "the numbers are written on the branch of the epic. Switch to it with `git switch {}`.",
            on.branch
        )));
    }
    let folder = project_files::epic_folder(&on.epic);
    let others = repository.uncommitted()?.into_iter();
    let others: Vec<_> = others.filter(|path| !path.starts_with(&folder)).collect();
    if !others.is_empty() {
        let names: Vec<_> = others
            .iter()
            .map(|path| path.display().to_string())
            .collect();
        return Ok(Err(format!(
            "only {folder} may have changes that are not committed. Put these away first: {}",
            names.join(", ")
        )));
    }
    if agent::is_running() && !tag.is_some_and(message::is_tag) {
        return Ok(Err(format!("{}", message::Refused::Tag)
            + " Give it at the end: `devflow sync push AI-<vendor>-<model>`."));
    }
    let Some(remote) = repository.remote()? else {
        return Ok(Err("the project has no remote.".to_owned()));
    };

    let wanted = to_push(&repository, &on)?;
    // The numbers are committed on the branch of the epic, so it counts always.
    let mut watched = wanted.clone();
    if !watched.contains(&on.branch) {
        watched.push(on.branch.clone());
    }
    let moved = moved(&repository, &remote, &on.branch, &watched)?;
    if !moved.is_empty() {
        return Ok(Err(format!(
            "the remote moved, so nothing was carried: {}. Take what it has in (`git fetch {remote}`, \
             then a merge or a rebase), or decide otherwise; then run `devflow sync push` again.",
            moved.join("; ")
        )));
    }

    // The files as they lie there, so that a run that was stopped is not repeated.
    let epic_file_name = format!("{folder}/epic.md");
    let work = Work {
        epic: project_files::text(root, &epic_file_name)?.unwrap_or_default(),
        tasks: project_files::text(root, &on.file)?.unwrap_or_default(),
        done: Vec::new(),
    };
    let mut work = work;
    let failure = carry(forge, &repository, &on, &remote, &wanted, &mut work)?;

    let changed = work.epic != project_files::text(root, &epic_file_name)?.unwrap_or_default()
        || work.tasks != project_files::text(root, &on.file)?.unwrap_or_default();
    if changed {
        project_files::change(root, &epic_file_name, &work.epic)?;
        project_files::change(root, &on.file, &work.tasks)?;
    }
    let mut is_committed = false;
    if !repository.uncommitted()?.is_empty() {
        let mut message = format!(
            "{}: Record what {} numbered",
            on.epic.id,
            forges::pending_host(forge)
        );
        if let Some(tag) = tag {
            message += &format!("\n\n{tag}");
        }
        match repository.commit(&[&epic_file_name, &on.file], &message) {
            Ok(()) => {
                work.done.push("the numbers are committed".to_owned());
                is_committed = true;
            }
            Err(GitError::Failed { reason, .. }) => {
                return Ok(Err(format!(
                    "the numbers are written in {folder}, but the commit was stopped:\n\n{reason}\n\n\
                     Do what it says, then run `devflow sync push` again."
                )));
            }
            Err(error) => return Err(DocumentError::Git(error)),
        }
    }
    // The commit of the numbers is the one that the remote does not have yet.
    if failure.is_none() && is_committed {
        if let Err(error) = repository.push_branch(&remote, &on.branch) {
            return Ok(Err(stopped(&work.done, &error.to_string())));
        }
        work.done
            .push(format!("branch {} is pushed with the numbers", on.branch));
    }
    Ok(match failure {
        Some(reason) => Err(stopped(&work.done, &reason)),
        None => Ok(done(&work.done)),
    })
}

fn done(steps: &[String]) -> String {
    if steps.is_empty() {
        return "Nothing waited.\n".to_owned();
    }
    let list: String = steps.iter().map(|step| format!("  {step}\n")).collect();
    format!("Carried:\n{list}\nNext step: `devflow sync status` shows that nothing waits.\n")
}

fn stopped(steps: &[String], reason: &str) -> String {
    let list: String = steps.iter().map(|step| format!("\n  {step}")).collect();
    let before = match steps.is_empty() {
        true => "Nothing was done.".to_owned(),
        false => format!("Done before it:{list}"),
    };
    format!(
        "it stopped: {reason}. {before}\nWhat is left stays pending. Correct it and run \
         `devflow sync push` again; what is done is not repeated."
    )
}

/// The branches that the remote does not have in full, the one of the epic first.
fn to_push(repository: &Repository, on: &OnEpic) -> Result<Vec<String>, DocumentError> {
    let mut names = Vec::new();
    for (name, commits) in ahead(repository, on)? {
        if commits != Some(0) {
            names.push(name);
        }
    }
    Ok(names)
}

/// The branches whose commits on the remote are not all here, and where they stand there.
fn moved(
    repository: &Repository,
    remote: &str,
    epic_branch: &str,
    wanted: &[String],
) -> Result<Vec<String>, DocumentError> {
    let mut moved = Vec::new();
    for name in wanted {
        let Some(tip) = repository.remote_commit(remote, name)? else {
            continue;
        };
        let Some(own) = repository.commit_of(&format!("refs/heads/{name}"))? else {
            continue;
        };
        let known = repository.has(&tip)?;
        if !known || !repository.is_before(&tip, &own)? {
            let which = if name == epic_branch {
                "the branch of the epic"
            } else {
                "the branch"
            };
            moved.push(format!(
                "{which} {name} is at {tip:.7} on {remote}, which is not in it here"
            ));
        }
    }
    Ok(moved)
}

/// Opens the issues, pushes the branches and closes what is done. Gives the reason of the first
/// step that fails; the steps after it are left.
fn carry(
    forge: &dyn Forge,
    repository: &Repository,
    on: &OnEpic,
    remote: &str,
    wanted: &[String],
    work: &mut Work,
) -> Result<Option<String>, DocumentError> {
    let root = &repository.root;
    let host = forge.name();
    let number_of = |value: &str| forge::issue_number(host, value);
    let epic_issue = epic_file::issue_value(&work.epic).to_owned();
    let tasks_now = read(on, &work.tasks)?;
    let found = pending(&epic_issue, &tasks_now, &[]);
    // A completed task with an issue number can have an issue that is still open on the host.
    let has_done_issue = tasks_now
        .iter()
        .any(|task| task.status == Status::Completed && number_of(&task.issue).is_some());
    if found.is_empty() && wanted.is_empty() && !has_done_issue {
        return Ok(None);
    }

    if epic_issue == "pending" {
        let title = format!("{} {}", on.epic.id, on.epic.name);
        let body = format!(
            "Goal: {}\n\nOut of scope: {}\n\n## Epic criteria\n\n{}\n",
            on.epic.goal,
            on.epic.scope,
            epic_file::criteria(&work.epic).join("\n")
        );
        match forge.create_issue(root, &title, &body) {
            Ok(number) => {
                let reference = forge::reference(host, number);
                work.epic = epic_file::with_issue(&work.epic, &reference);
                work.done
                    .push(format!("the issue of the epic is opened: {reference}"));
            }
            Err(reason) => {
                return Ok(Some(format!(
                    "the issue of the epic could not be opened ({reason})"
                )));
            }
        }
    }
    let epic_number = number_of(epic_file::issue_value(&work.epic));
    for task in &tasks_now {
        if task.issue != "pending" {
            continue;
        }
        let title = format!("{}-{} {}", on.epic.id, task.id, task.name);
        match forge.create_issue(root, &title, &issue_body(on, epic_number, task)) {
            Ok(number) => {
                let value = forge::reference(host, number);
                let text = with_value(&work.tasks, task.line + 1, "issue", &value);
                work.tasks = text.unwrap_or_else(|| work.tasks.clone());
                work.done
                    .push(format!("task {}: the issue is opened: {value}", task.id));
            }
            Err(reason) => {
                let what = format!(
                    "the issue of task {} could not be opened ({reason})",
                    task.id
                );
                return Ok(Some(what));
            }
        }
    }

    for name in wanted {
        if let Err(error) = repository.push_branch(remote, name) {
            return Ok(Some(error.to_string()));
        }
        work.done.push(format!("branch {name} is pushed"));
    }

    // A task that the plan says is completed is done, whatever way it was merged: its issue closes
    // when the host still has it open. A merge that waited needs no pull request any more.
    for task in read(on, &work.tasks)? {
        if task.status != Status::Completed {
            continue;
        }
        let Some(number) = number_of(&task.issue) else {
            continue;
        };
        match forge.issue_state(root, number) {
            Ok(Issue::Closed) => {}
            Ok(Issue::Open) => {
                let comment = match done_commit(&task.pr) {
                    Some(commit) => format!("Done: merged into {} ({commit}).", on.branch),
                    None => format!("Done: merged into {}.", on.branch),
                };
                let reference = forge::reference(host, number);
                if let Err(reason) = forge.close_issue(root, number, &comment) {
                    let what = format!(
                        "the issue {reference} of task {} could not be closed ({reason})",
                        task.id
                    );
                    return Ok(Some(what));
                }
                work.done
                    .push(format!("task {}: the issue {reference} is closed", task.id));
            }
            Err(reason) => {
                let what = format!(
                    "the issue {} of task {} could not be read ({reason})",
                    forge::reference(host, number),
                    task.id
                );
                return Ok(Some(what));
            }
        }
        if let Some(commit) = merged_here(&task) {
            let place = format!("local ({commit})");
            let text = with_value(&work.tasks, task.line + 1, "pr", &place);
            work.tasks = text.unwrap_or_else(|| work.tasks.clone());
            work.done
                .push(format!("task {}: its merge is recorded", task.id));
        }
    }
    Ok(None)
}

fn read(on: &OnEpic, text: &str) -> Result<Vec<Task>, DocumentError> {
    let read = tasks::read(&on.file, on.epic.id, text);
    Ok(read.map_err(project_files::FileError::Refused)?)
}

/// The short commit of a completed task that was merged here and waits: `pending (local a1b2c3d)`.
fn merged_here(task: &Task) -> Option<String> {
    if task.status != Status::Completed {
        return None;
    }
    let inner = task.pr.strip_prefix("pending (local ")?.strip_suffix(')')?;
    Some(inner.trim().to_owned())
}

/// The short commit that a merged task names in its `pr:`: `local (a1b2c3d)`, `#12 (a1b2c3d)` or
/// `pending (local a1b2c3d)`.
fn done_commit(pr: &str) -> Option<String> {
    let inner = pr.rsplit_once('(')?.1.strip_suffix(')')?;
    let inner = inner.strip_prefix("local ").unwrap_or(inner).trim();
    (!inner.is_empty()).then(|| inner.to_owned())
}

/// What the issue says: the epic it belongs to, the goal and the criteria.
fn issue_body(on: &OnEpic, epic_number: Option<u64>, task: &Task) -> String {
    let mut body = String::new();
    if let Some(number) = epic_number {
        body += &format!("Part of #{number}.\n\n");
    }
    body += &format!("Goal: {}\n", task.goal);
    for criterion in &task.criteria {
        let tick = if criterion.ticked { "x" } else { " " };
        let id = format!("{}-{}-C{}", on.epic.id, task.id, criterion.number);
        body += &format!("- [{tick}] {id}: {}\n", criterion.text);
    }
    body + &format!(
        "Out of scope: {}\nDocuments: {}\n",
        task.scope, task.documents
    )
}

#[cfg(test)]
mod tests {
    use super::done_commit;

    #[test]
    fn e12_t01_c1_the_commit_of_each_form_of_pr_is_found() {
        for (pr, commit) in [
            ("pending (local abc1234)", Some("abc1234")),
            ("local (def5678)", Some("def5678")),
            ("#209 (8c56ae8)", Some("8c56ae8")),
            ("#209", None),
            ("", None),
            ("local ()", None),
        ] {
            assert_eq!(done_commit(pr).as_deref(), commit, "{pr:?}");
        }
    }
}
