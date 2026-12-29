//! `devflow task`: the steps of one task.

mod clean;
mod finish;
mod issue;
mod next;
mod on_epic;
mod review;
pub mod seal;
mod start;
mod verify;

use super::documents::DocumentError;
use crate::adapters::git::Repository;
use crate::adapters::project_files::{self, FileError};
use crate::core::kit::PLAN;
use crate::core::{epic, tasks as rules};
use crate::formats::plan::Epic;
use crate::formats::tasks::{self, Task};

pub use on_epic::OnEpic;

pub use clean::{clean, leftovers};
pub use finish::{finish, trailers};
pub use next::{next, next_step};
pub use review::{Reading, add_debt, record as record_review, show as show_review};
pub use start::{block, start, unblock};
pub use verify::{Outcome, add_setup_row, changed_code, run_checks, run_prepared, set_up, verify};

/// The task whose branch is checked out.
struct Own {
    epic: Epic,
    task: Task,
    /// Where the tasks of the epic are, their text, and what it says.
    file: String,
    text: String,
    tasks: Vec<Task>,
}

impl Own {
    /// For example `E03-T02`.
    fn name(&self) -> String {
        format!("{}-{}", self.epic.id, self.task.id)
    }

    fn find(repository: &Repository) -> Result<Result<Self, String>, DocumentError> {
        let root = &repository.root;
        let on = repository.branch.as_deref().unwrap_or_default();
        let Some((epic_id, id)) = rules::of_branch(on) else {
            let message =
                "this is not the branch of a task. `devflow status` shows which task is open.";
            return Ok(Err(message.to_owned()));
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
        Ok(Ok(Self {
            epic: epic.clone(),
            task: task.clone(),
            file,
            text,
            tasks,
        }))
    }
}
