//! `devflow epic cancel`: shows what an epic has made, and records its cancellation when the
//! developer approved it.

use std::path::Path;

use crate::adapters::git::{GitError, Repository};
use crate::adapters::written_files::WrittenFiles;
use crate::adapters::{forges, project_files};
use crate::cli::documents::{Answer, DocumentError, today};
use crate::core::forge;
use crate::core::kit::{PLAN, WORK};
use crate::core::{cycle, epic as rules};
use crate::formats::config::Config;
use crate::formats::document;
use crate::formats::epic as epic_file;
use crate::formats::plan::{self, Epic};
use crate::formats::status_line::with_value;
use crate::formats::tasks::{self, Task};
use crate::formats::terms::Status;

const LOG: &str = "Change log";

/// A task that is still to do, or under way.
fn is_open(task: &Task) -> bool {
    !matches!(task.status, Status::Completed | Status::Cancelled)
}

/// Shows what exists; with the `reason` of the developer, cancels the open tasks and the epic.
pub fn cancel(dir: &Path, reason: Option<&str>) -> Answer {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    let plan = project_files::plan(root)?;
    let Some(epic) = plan.as_ref().and_then(|plan| rules::open(plan).next()) else {
        return Ok(Err(format!("no epic is open in {PLAN}.")));
    };
    let file = project_files::tasks_file(epic);
    let text = project_files::text(root, &file)?.unwrap_or_default();
    let all = tasks::read(&file, epic.id, &text).map_err(project_files::FileError::Refused)?;
    let about = format!("{}/epic.md", project_files::epic_folder(epic));
    let about_text = project_files::text(root, &about)?.unwrap_or_default();
    let shown = shown(&repository, epic, &all, &about_text)?;
    let Some(reason) = reason else {
        return Ok(Ok(format!(
            "{shown}\nNext step: show this to the developer. When they approve the cancellation, \
             record it with `devflow epic cancel --approved <reason>`.\n"
        )));
    };

    let branch = rules::branch(epic);
    if repository.branch.as_ref() != Some(&branch) {
        return Ok(Err(format!(
            "an epic is cancelled on its own branch. Go there with `git switch {branch}`."
        )));
    }
    let open: Vec<&Task> = all.iter().filter(|task| is_open(task)).collect();
    let mut changed = text.clone();
    for task in &open {
        let now =
            tasks::read(&file, epic.id, &changed).map_err(project_files::FileError::Refused)?;
        changed = match cycle::move_task(&changed, &now, task.id, Status::Cancelled) {
            Ok(changed) => changed,
            Err(refused) => return Ok(Err(format!("{refused}."))),
        };
    }
    if !repository.is_clean()? {
        return Ok(Err(
            "there are changes that are not committed. Commit or put them away, then cancel the \
             epic."
                .to_owned(),
        ));
    }
    let Some(develop) = repository.commit_of(&format!("refs/heads/{WORK}"))? else {
        return Ok(Err(format!(
            "there is no branch {WORK} to carry the record of the cancellation to."
        )));
    };
    let Some(tip) = repository.commit_of("HEAD")? else {
        return Ok(Err("there is no commit yet.".to_owned()));
    };
    let docs = format!("docs/{}-cancelled", epic.id);
    if repository
        .commit_of(&format!("refs/heads/{docs}"))?
        .is_some()
    {
        return Ok(Err(format!(
            "the branch {docs} exists already. Look at it; delete it when nobody needs it, then \
             run the same command again."
        )));
    }
    // The record goes into the plan of `develop`, which knows the epic as planned.
    let on_develop = repository.file_in(&develop, PLAN)?.unwrap_or_default();
    let plan_on_develop =
        plan::read(PLAN, &on_develop).map_err(project_files::FileError::Refused)?;
    let Some(plan_text) = rules::find(&plan_on_develop, epic.id)
        .and_then(|known| with_value(&on_develop, known.line + 1, "status", "cancelled"))
    else {
        return Ok(Err(format!(
            "{PLAN} on {WORK} does not say where the status of {} is.",
            epic.id
        )));
    };
    let leftovers = leftovers(&repository, epic, &branch, &tip)?;
    // Read here: the configuration may be a file of the epic branch only.
    let config = project_files::config(root)?.unwrap_or_default();
    let date = today(root)?;
    let mut about_text = about_text;
    if !open.is_empty() {
        let names: Vec<String> = open.iter().map(|task| task.id.to_string()).collect();
        let point = format!("{date}: {}: {reason}", names.join(", "));
        about_text = document::with_point(&about_text, LOG, &point);
    }
    let point = format!("{date}: the epic {} is cancelled: {reason}", epic.id);
    about_text = document::with_point(&about_text, LOG, &point);

    let plan_file = PLAN.to_owned();
    let record = Record {
        docs: &docs,
        develop: &develop,
        message: format!("{}: Cancel the epic", epic.id),
        files: [
            (&file, &changed),
            (&about, &about_text),
            (&plan_file, &plan_text),
        ],
    };
    if let Err(reason) = carry(&repository, &branch, &record)? {
        return Ok(Err(reason));
    }
    let closed = close_issues(&repository, &config, epic, &all, &about_text, reason)?;
    // The record goes to the remote first: the epic branch is the only copy of the code besides
    // that one, and nothing may be deleted before the record is safe.
    let cleaned = match repository.remote()? {
        None => clean_up(&repository, &branch, &tip, &leftovers),
        Some(remote) => match repository.push_branch(&remote, &docs) {
            Ok(()) => {
                let said = format!("The branch {docs} is pushed to {remote}.\n");
                said + &clean_up(&repository, &branch, &tip, &leftovers)
            }
            Err(error) => not_pushed(&docs, &remote, &error.to_string(), &branch, &leftovers),
        },
    };
    Ok(Ok(format!(
        "{shown}\nThe epic {} is cancelled. The record is the commit on the branch {docs}, which \
         starts at {WORK}: {PLAN}, {file} and {about}, with the reason in the change log.\n\
         {closed}{cleaned}\nNext step: push {docs} and open a pull request into {WORK}, so that \
         the record of why stays.\n",
        epic.id,
    )))
}

/// What goes on the branch that carries the cancellation to `develop`. A file is given with its
/// whole text.
struct Record<'a> {
    docs: &'a str,
    develop: &'a str,
    message: String,
    files: [(&'a String, &'a String); 3],
}

/// Makes the `docs/` branch from `develop` and commits the record there. When a step fails, the
/// branches, the checked out branch and the files are as before; the inner error says why.
fn carry(
    repository: &Repository,
    before: &str,
    record: &Record,
) -> Result<Result<(), String>, DocumentError> {
    let root = &repository.root;
    repository.start_branch(record.docs, record.develop)?;
    let mut written = WrittenFiles::default();
    let mut write = || -> Result<(), project_files::FileError> {
        for (file, text) in record.files {
            let result = match project_files::exists(root, file)? {
                true => written.change(root, file, text),
                false => written.write(root, file, text),
            };
            result.map_err(|error| project_files::FileError::NotWritten {
                file: file.clone(),
                error,
            })?;
        }
        Ok(())
    };
    let files: Vec<&str> = record.files.iter().map(|(file, _)| file.as_str()).collect();
    let made = match write() {
        Ok(()) => repository
            .commit(&files, &record.message)
            .map_err(Into::into),
        Err(error) => Err(DocumentError::from(error)),
    };
    let Err(error) = made else {
        return Ok(Ok(()));
    };
    // The first error is the one to report.
    written.undo();
    let _ = repository.go_back(before, &[record.docs.to_owned()]);
    match error {
        DocumentError::Git(GitError::Failed { reason, .. }) => Ok(Err(format!(
            "the commit on {} was stopped:\n\n{reason}\n\nNothing was changed. Do what it says, \
             then run the same command again.",
            record.docs
        ))),
        other => Err(other),
    }
}

/// The branches of the epic that nobody needs now, and the ones that are kept.
#[derive(Default)]
struct Leftovers {
    local: Vec<String>,
    /// The remote, the branch and the commit that was looked at.
    remote: Vec<(String, String, String)>,
    kept: Vec<String>,
}

/// The branches of the tasks of `epic` that the epic branch `tip` holds. A branch with commits
/// that are not in it is kept, whatever the task came to.
fn leftovers(
    repository: &Repository,
    epic: &Epic,
    branch: &str,
    tip: &str,
) -> Result<Leftovers, DocumentError> {
    let mut found = Leftovers::default();
    let remote = repository.remote()?;
    let not_merged = "it has commits that the epic branch does not have. Look at them; when \
                      nobody needs them, delete the branch yourself";
    for name in repository.branches(&format!("feature/{}-", epic.id))? {
        if let Some(commit) = repository.commit_of(&format!("refs/heads/{name}"))? {
            match repository.is_merged(&commit, branch, tip)? {
                true => found.local.push(name.clone()),
                false => found.kept.push(format!("{name}: {not_merged}")),
            }
        }
        let Some(remote) = &remote else { continue };
        if let Some(commit) = repository.commit_of(&format!("refs/remotes/{remote}/{name}"))? {
            match repository.is_merged(&commit, branch, tip)? {
                true => found.remote.push((remote.clone(), name.clone(), commit)),
                false => found.kept.push(format!("{name} on {remote}: {not_merged}")),
            }
        }
    }
    Ok(found)
}

/// What to say when the record could not be pushed: nothing was deleted, and what to do by hand.
fn not_pushed(
    docs: &str,
    remote: &str,
    reason: &str,
    branch: &str,
    leftovers: &Leftovers,
) -> String {
    let mut names = vec![branch.to_owned()];
    names.extend(leftovers.local.iter().cloned());
    format!(
        "The branch {docs} could not be pushed to {remote} ({reason}). Nothing was deleted, here \
         or on {remote}: the epic branch is the only copy of its code besides {remote}.\n\
         By hand: `git push {remote} {docs}`, then delete the branches that nobody needs: {}.\n",
        names.join(", ")
    )
}

/// Deletes the epic branch and the branches in `leftovers`, here and on the remote. Says what
/// came of it; the record is committed, so nothing here is a refusal.
fn clean_up(repository: &Repository, branch: &str, tip: &str, leftovers: &Leftovers) -> String {
    let mut report = String::new();
    let mut local = vec![branch];
    local.extend(leftovers.local.iter().map(String::as_str));
    for name in local {
        match repository.delete_branch(name) {
            Ok(()) => report += &format!("The branch {name} is deleted.\n"),
            Err(error) => report += &format!("The branch {name} was kept ({error}).\n"),
        }
    }
    let mut remote = leftovers.remote.clone();
    if let Ok(Some(name)) = repository.remote()
        && let Ok(Some(commit)) = repository.remote_commit(&name, branch)
    {
        remote.push((name, branch.to_owned(), commit));
    }
    for (name, branch, commit) in remote {
        let result = match repository.remote_commit(&name, &branch) {
            Ok(None) => repository.forget_remote_branch(&name, &branch),
            Ok(Some(now)) if now == commit => {
                repository.delete_remote_branch(&name, &branch, &commit)
            }
            Ok(Some(_)) => {
                report += &format!("The branch {branch} on {name} changed and was kept.\n");
                continue;
            }
            Err(error) => Err(error),
        };
        match result {
            Ok(()) => report += &format!("The branch {branch} on {name} is deleted.\n"),
            Err(error) => report += &format!("The branch {branch} on {name} was kept ({error}).\n"),
        }
    }
    for kept in &leftovers.kept {
        report += &format!("Kept: {kept}.\n");
    }
    report += &format!(
        "The last commit of the epic branch was {tip:.7}; `git branch {branch} {tip:.7}` brings \
         it back.\n"
    );
    report
}

/// What exists: merged tasks, open tasks, branches and issues.
fn shown(
    repository: &Repository,
    epic: &Epic,
    all: &[Task],
    about_text: &str,
) -> Result<String, DocumentError> {
    let line = |task: &Task| format!("  {} {}  {}\n", task.id, task.name, task.status);
    let merged: String = all
        .iter()
        .filter(|t| t.status == Status::Completed)
        .map(line)
        .collect();
    let open: String = all.iter().filter(|task| is_open(task)).map(line).collect();
    let none = |text: String| {
        if text.is_empty() {
            "  none\n".to_owned()
        } else {
            text
        }
    };
    let kind = format!("feature/{}-", epic.id);
    let mut branches = vec![rules::branch(epic)];
    branches.extend(repository.branches(&kind)?);
    branches.dedup();
    let branches: String = branches.iter().map(|name| format!("  {name}\n")).collect();
    let config = project_files::config(&repository.root)?.unwrap_or_default();
    let host = forges::named_host(forges::of(&config.trackers)).name();
    let mut issues = Vec::new();
    if let Some(number) = epic_file::issue(about_text) {
        issues.push(format!(
            "  {}: {}\n",
            epic.id,
            forge::reference(host, number)
        ));
    }
    for task in all {
        if let Some(number) = forge::issue_number(host, &task.issue) {
            issues.push(format!(
                "  {}: {}\n",
                task.id,
                forge::reference(host, number)
            ));
        }
    }
    let advice = match all.iter().any(|task| task.status == Status::Completed) {
        true => {
            "\nSome work is merged already. When it should stay, the epic is not cancelled: \
                 cancel its remaining tasks with `devflow epic update --cancel <task ID>`, and \
                 close the epic the normal way with the smaller scope. A cancellation drops the \
                 code of the epic.\n"
        }
        false => "\nNothing is merged yet.\n",
    };
    Ok(format!(
        "Epic {} {}\n\nMerged tasks:\n{}Open tasks:\n{}Branches:\n{branches}Issues:\n{}{advice}",
        epic.id,
        epic.name,
        none(merged),
        none(open),
        none(issues.concat()),
    ))
}

/// Closes the issues of the epic and of its open tasks as not planned, when the host is connected.
/// Says what came of it; the cancellation is written, so nothing here is a refusal.
fn close_issues(
    repository: &Repository,
    config: &Config,
    epic: &Epic,
    all: &[Task],
    about_text: &str,
    reason: &str,
) -> Result<String, DocumentError> {
    let (forge, connection) = forges::connect(repository, config)?;
    if !connection.is_connected() {
        return Ok(format!(
            "Its issues stay open here; `devflow sync push` does not close them, so close \
             them on {} yourself.\n",
            forges::pending_host(forge)
        ));
    }
    let mut numbers: Vec<u64> = epic_file::issue(about_text).into_iter().collect();
    let open = all.iter().filter(|task| is_open(task));
    let tasks = open.filter_map(|task| forge::issue_number(forge.name(), &task.issue));
    numbers.extend(tasks);
    let mut report = String::new();
    for number in numbers {
        let comment = format!("Cancelled with the epic {}: {reason}", epic.id);
        let reference = forge::reference(forge.name(), number);
        report += &match forge.close_issue_not_planned(&repository.root, number, &comment) {
            Ok(()) => format!("Issue {reference} is closed as not planned.\n"),
            Err(why) => {
                format!("Issue {reference} could not be closed ({why}). Close it yourself.\n")
            }
        };
    }
    Ok(report)
}
