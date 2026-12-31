//! `devflow task start`, `block` and `unblock`.

use std::path::Path;

use super::clean::leftovers;
use super::issue;
use super::{OnEpic, Own};
use crate::adapters::git::Repository;
use crate::adapters::project_files;
use crate::cli::documents::Answer;
use crate::core::kit::CONFIG;
use crate::core::{cycle, tasks as rules};
use crate::formats::epic as epic_file;
use crate::formats::status_line::with_value;
use crate::formats::tasks::{self, TaskId};
use crate::formats::terms::{EpicId, Status};

/// Makes the branch of the task from the one of its epic.
pub fn start(dir: &Path, epic_id: EpicId, id: TaskId) -> Answer {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    if !repository.is_clean()? {
        return Ok(Err(
            "there are changes that are not committed. Commit them or put them away with \
             `git stash --include-untracked`, then start the task again."
                .to_owned(),
        ));
    }
    if let Err(error) = project_files::config(root) {
        return Ok(Err(format!(
            "{error}\nNo task can start while the configuration cannot be read. A branch for \
             documents may repair it: `git switch --create docs/<topic> develop`, correct {CONFIG}, \
             commit it and open a pull request into develop."
        )));
    }
    let epics = repository.branches("epic/")?;
    let mut of_epic = epics.iter();
    let Some(branch) = of_epic.find(|name| name.starts_with(&format!("epic/{epic_id}-"))) else {
        return Ok(Err(format!(
            "epic {epic_id} has no branch. `devflow epic start {epic_id}` opens it."
        )));
    };
    let on = match OnEpic::find(&repository, branch)? {
        Ok(on) => on,
        Err(reason) => return Ok(Err(reason)),
    };
    let branches = repository.branches("feature/")?;
    if let Err(reason) = rules::can_start(epic_id, &on.tasks, id, &branches) {
        return Ok(Err(reason));
    }
    let left = leftovers(&repository, &on)?.items;
    if !left.is_empty() {
        let left: Vec<_> = left.iter().map(ToString::to_string).collect();
        return Ok(Err(format!(
            "the finished tasks left something: {}. `devflow task clean` removes it, then start \
             the task again.",
            left.join(", ")
        )));
    }
    let OnEpic {
        epic,
        base,
        file,
        text,
        tasks,
        ..
    } = on;
    let Some(task) = tasks.iter().find(|task| task.id == id) else {
        return Ok(Err(format!("task {id} is not in epic {epic_id}.")));
    };
    let own = rules::branch(epic_id, task);
    let moved = cycle::move_task(&text, &tasks, id, Status::InProgress);
    let text = match moved {
        Ok(text) => with_value(&text, task.line + 1, "branch", &own).unwrap_or(text),
        Err(reason) => return Ok(Err(reason)),
    };
    let before = match &repository.branch {
        Some(branch) => branch.clone(),
        None => repository.commit_of("HEAD")?.unwrap_or_default(),
    };
    repository.start_branch(&own, &base)?;
    let folder = project_files::epic_folder(&epic);
    let of_epic = repository.file_in(&base, &format!("{folder}/epic.md"))?;
    let epic_issue = of_epic.and_then(|text| epic_file::issue(&text));
    let issued = match issue::open(&repository, epic_id, epic_issue, task, text) {
        Ok(issued) => issued,
        Err(error) => {
            let _ = repository.go_back(&before, &[own]);
            return Err(error);
        }
    };
    let (text, said) = (issued.text, issued.said);
    if let Err(error) = project_files::change(root, &file, &text) {
        // The first error is the one to report.
        let _ = repository.go_back(&before, &[own]);
        return Err(error.into());
    }
    let criteria = task.criteria.iter();
    let criteria = criteria.map(|c| format!("  C{}: {}\n", c.number, c.text));
    Ok(Ok(format!(
        "Task {epic_id}-{id} {name} is open on the branch {own}. Its criteria are locked:\n{list}\n\
         {said}Next step: write the code, and for each criterion a test that carries its ID in its name, \
         for example {example}_... . Commit with a message that starts with `{epic_id}-{id}: `. \
         The status in {file} goes into the first commit.\n",
        name = task.name,
        list = criteria.collect::<String>(),
        said = said.map(|said| format!("{said}\n")).unwrap_or_default(),
        example = format!("{epic_id}_{id}_c1").to_lowercase(),
    )))
}

/// Sets the task of this branch to `blocked` and writes down what it waits for.
pub fn block(dir: &Path, reason: &str) -> Answer {
    move_own(dir, Status::Blocked, Some(reason))
}

/// Brings the task of this branch back to `in_progress`.
pub fn unblock(dir: &Path) -> Answer {
    move_own(dir, Status::InProgress, None)
}

fn move_own(dir: &Path, to: Status, reason: Option<&str>) -> Answer {
    let repository = Repository::find(dir)?;
    let own = match Own::find(&repository)? {
        Ok(own) => own,
        Err(refused) => return Ok(Err(refused)),
    };
    let (epic_id, id, task) = (own.epic.id, own.task.id, &own.task);
    // Only `blocked` goes back this way; a verified task falls back by itself.
    if to == Status::InProgress && task.status != Status::Blocked {
        return Ok(Err(format!(
            "task {epic_id}-{id} is {} and not blocked.",
            task.status
        )));
    }
    let text = match cycle::move_task(&own.text, &own.tasks, id, to) {
        Ok(text) => tasks::with_reason(&text, task.line, reason),
        Err(refused) => return Ok(Err(refused)),
    };
    project_files::change(&repository.root, &own.file, &text)?;
    Ok(Ok(match reason {
        Some(reason) => format!(
            "Task {epic_id}-{id} is blocked: {reason}\n\nNext step: `devflow task unblock` when it \
             can go on. Until then no other task starts.\n"
        ),
        None => format!("Task {epic_id}-{id} is in_progress again.\n"),
    }))
}
