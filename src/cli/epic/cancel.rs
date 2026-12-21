//! `devflow epic cancel`: shows what an epic has made, and records its cancellation when the
//! developer approved it.

use std::path::Path;

use crate::adapters::git::Repository;
use crate::adapters::{github, project_files};
use crate::cli::documents::{Answer, DocumentError, today};
use crate::core::kit::PLAN;
use crate::core::{cycle, epic as rules};
use crate::formats::document;
use crate::formats::epic as epic_file;
use crate::formats::plan::Epic;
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
    let plan_text = project_files::text(root, PLAN)?.unwrap_or_default();
    let Some(plan_text) = with_value(&plan_text, epic.line + 1, "status", "cancelled") else {
        return Ok(Err(format!(
            "the status of {} is not where {PLAN} says it is.",
            epic.id
        )));
    };
    let date = today(root)?;
    let mut about_text = about_text;
    if !open.is_empty() {
        let names: Vec<String> = open.iter().map(|task| task.id.to_string()).collect();
        let point = format!("{date}: {}: {reason}", names.join(", "));
        about_text = document::with_point(&about_text, LOG, &point);
    }
    let point = format!("{date}: the epic {} is cancelled: {reason}", epic.id);
    about_text = document::with_point(&about_text, LOG, &point);

    project_files::change(root, &file, &changed)?;
    project_files::change(root, PLAN, &plan_text)?;
    project_files::change(root, &about, &about_text)?;
    let closed = close_issues(&repository, epic, &all, &about_text, reason)?;
    Ok(Ok(format!(
        "{shown}\nThe epic {} is cancelled in {PLAN} and its open tasks in {file}, with the \
         reason in the change log of {about}.\n{closed}\nNext step: commit {} and {PLAN}. The epic \
         branch is never merged: the plan folder with the reason reaches `develop` by a `docs/` \
         branch, so that the record of why stays. Delete the branches that nobody needs.\n",
        epic.id,
        project_files::epic_folder(epic),
    )))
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
    let mut issues = Vec::new();
    if let Some(number) = epic_file::issue(about_text) {
        issues.push(format!("  {}: github#{number}\n", epic.id));
    }
    for task in all {
        if let Some(number) = task.issue.strip_prefix("github#") {
            issues.push(format!("  {}: github#{number}\n", task.id));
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

/// Closes the issues of the epic and of its open tasks as not planned, when GitHub is connected.
/// Says what came of it; the cancellation is written, so nothing here is a refusal.
fn close_issues(
    repository: &Repository,
    epic: &Epic,
    all: &[Task],
    about_text: &str,
    reason: &str,
) -> Result<String, DocumentError> {
    let config = project_files::config(&repository.root)?.unwrap_or_default();
    if !github::connection(repository, &config)?.is_connected() {
        return Ok(
            "Its issues stay open here; `devflow sync push` does not close them, so close \
                   them on GitHub yourself.\n"
                .to_owned(),
        );
    }
    let mut numbers: Vec<u64> = epic_file::issue(about_text).into_iter().collect();
    let open = all.iter().filter(|task| is_open(task));
    let tasks = open.filter_map(|task| {
        task.issue
            .strip_prefix("github#")?
            .trim()
            .parse::<u64>()
            .ok()
    });
    numbers.extend(tasks);
    let mut report = String::new();
    for number in numbers {
        let comment = format!("Cancelled with the epic {}: {reason}", epic.id);
        report += &match github::close_issue_not_planned(&repository.root, number, &comment) {
            Ok(()) => format!("Issue github#{number} is closed as not planned.\n"),
            Err(why) => {
                format!("Issue github#{number} could not be closed ({why}). Close it yourself.\n")
            }
        };
    }
    Ok(report)
}
