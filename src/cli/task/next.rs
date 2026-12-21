//! `devflow task next`: what comes after a task.

use std::path::Path;

use super::OnEpic;
use super::clean::leftovers;
use crate::adapters::git::Repository;
use crate::cli::documents::{Answer, DocumentError};
use crate::core::tasks::{self as rules, Next};

pub fn next(dir: &Path) -> Answer {
    let repository = Repository::find(dir)?;
    Ok(Ok(match next_step(&repository)? {
        Some(Ok(step)) => format!("Next step: {step}\n"),
        Some(Err(reason)) => return Ok(Err(reason)),
        None => "No epic is open. `devflow epic start <ID>` opens the next one.\n".to_owned(),
    }))
}

/// The next step in the open epic; the inner error says what is wrong with it. `None` when no
/// epic is open.
pub fn next_step(repository: &Repository) -> Result<Option<Result<String, String>>, DocumentError> {
    let Some(branch) = OnEpic::open(repository)? else {
        return Ok(None);
    };
    let on = match OnEpic::find(repository, &branch)? {
        Ok(on) => on,
        Err(reason) => return Ok(Some(Err(reason))),
    };
    let id = on.epic.id;
    let next = rules::next(id, &on.tasks, &repository.branches("feature/")?);
    if !matches!(next, Next::GoOn(_)) && !leftovers(repository, &on)?.items.is_empty() {
        let step = "`devflow task clean` removes what the finished tasks left.";
        return Ok(Some(Ok(step.to_owned())));
    }
    Ok(Some(match next {
        Next::GoOn(branch) => Ok(format!("go on with the open task on the branch {branch}.")),
        Next::Start(task) => Ok(format!(
            "`devflow task start {id}-{}` opens the task {}.",
            task.id, task.name
        )),
        Next::Close => Ok(format!(
            "every task of {id} {} is closed; the epic is ready to close.",
            on.epic.name
        )),
        Next::Stuck(reason) => Err(reason),
    }))
}
