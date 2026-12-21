//! `devflow task start`, `block` and `unblock`.

use std::path::Path;

use crate::adapters::git::Repository;
use crate::adapters::project_files::{self, FileError};
use crate::cli::documents::Answer;
use crate::cli::epic::newest;
use crate::core::kit::PLAN;
use crate::core::{cycle, epic, tasks as rules};
use crate::formats::status_line::with_value;
use crate::formats::tasks::{self, TaskId};
use crate::formats::terms::{EpicId, Status};
use crate::formats::{approval, plan};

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
    let epics = repository.branches("epic/")?;
    let mut of_epic = epics.iter();
    let Some(branch) = of_epic.find(|name| name.starts_with(&format!("epic/{epic_id}-"))) else {
        return Ok(Err(format!(
            "epic {epic_id} has no branch. `devflow epic start {epic_id}` opens it."
        )));
    };
    let base = match newest(&repository, branch)? {
        Ok(base) => base,
        Err(reason) => return Ok(Err(reason)),
    };
    let text = repository.file_in(&base, PLAN)?.unwrap_or_default();
    let plan = plan::read(PLAN, &text).map_err(FileError::Refused)?;
    let Some(epic) = epic::open(&plan).find(|epic| epic::branch(epic) == *branch) else {
        return Ok(Err(format!("epic {epic_id} is not open on {branch}.")));
    };
    let folder = project_files::epic_folder(epic);
    let of_epic = repository.file_in(&base, &format!("{folder}/epic.md"))?;
    let approved = of_epic.is_some_and(|text| matches!(approval::read(&text), Ok(Some(_))));
    if !approved {
        return Ok(Err(format!(
            "the tasks of {epic_id} are not approved on {branch}. Show them to the developer, and \
             record the approval with `devflow epic start --approved`."
        )));
    }
    let file = project_files::tasks_file(epic);
    let text = repository.file_in(&base, &file)?.unwrap_or_default();
    if let Some((line, mistake)) = rules::mistakes(epic_id, &text).first() {
        return Ok(Err(format!(
            "the tasks have a mistake: {file}:{line}: {mistake}. `devflow epic check` shows all."
        )));
    }
    let tasks = tasks::read(&file, epic_id, &text).map_err(FileError::Refused)?;
    let branches = repository.branches("feature/")?;
    if let Err(reason) = rules::can_start(epic_id, &tasks, id, &branches) {
        return Ok(Err(reason));
    }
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
    if let Err(error) = project_files::change(root, &file, &text) {
        // The first error is the one to report.
        let _ = repository.go_back(&before, &[own]);
        return Err(error.into());
    }
    let criteria = task.criteria.iter();
    let criteria = criteria.map(|c| format!("  C{}: {}\n", c.number, c.text));
    Ok(Ok(format!(
        "Task {epic_id}-{id} {name} is open on the branch {own}. Its criteria are locked:\n{list}\n\
         Next step: write the code, and for each criterion a test that carries its ID in its name, \
         for example {example}_... . Commit with a message that starts with `{epic_id}-{id}: `. \
         The status in {file} goes into the first commit.\n",
        name = task.name,
        list = criteria.collect::<String>(),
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
    let root = &repository.root;
    let on = repository.branch.as_deref().unwrap_or_default();
    let Some((epic_id, id)) = rules::of_branch(on) else {
        return Ok(Err(
            "this is not the branch of a task. `devflow status` shows which task is open."
                .to_owned(),
        ));
    };
    let plan = project_files::plan(root)?;
    let Some(epic) = plan.as_ref().and_then(|plan| epic::find(plan, epic_id)) else {
        return Ok(Err(format!("epic {epic_id} is not in {PLAN}.")));
    };
    let file = project_files::tasks_file(epic);
    let text = project_files::text(root, &file)?.unwrap_or_default();
    let tasks = tasks::read(&file, epic_id, &text).map_err(FileError::Refused)?;
    let Some(task) = tasks.iter().find(|task| task.id == id) else {
        return Ok(Err(format!("task {id} is not in {file}.")));
    };
    // Only `blocked` goes back this way; a verified task falls back by itself.
    if to == Status::InProgress && task.status != Status::Blocked {
        return Ok(Err(format!(
            "task {epic_id}-{id} is {} and not blocked.",
            task.status
        )));
    }
    let text = match cycle::move_task(&text, &tasks, id, to) {
        Ok(text) => tasks::with_reason(&text, task.line, reason),
        Err(refused) => return Ok(Err(refused)),
    };
    project_files::change(root, &file, &text)?;
    Ok(Ok(match reason {
        Some(reason) => format!(
            "Task {epic_id}-{id} is blocked: {reason}\n\nNext step: `devflow task unblock` when it \
             can go on. Until then no other task starts.\n"
        ),
        None => format!("Task {epic_id}-{id} is in_progress again.\n"),
    }))
}
