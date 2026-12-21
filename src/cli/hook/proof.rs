//! A push of a task branch whose proof is green for exactly the pushed code.

use super::HookError;
use crate::adapters::git::Repository;
use crate::adapters::project_files;
use crate::cli::task::seal;
use crate::core::kit::PLAN;
use crate::core::{criteria, epic, tasks as rules};
use crate::formats::terms::Status;
use crate::formats::{plan, proof, tasks};

/// The task, such as `E05-T11`, whose proof holds for the commit that is pushed to `name`; `None`
/// when there is none, and the checks must run. Nothing is trusted but what devflow wrote: the
/// proof must be in the commit itself, for its code, as written on this computer, with every
/// criterion and every check green. A criterion that was dropped by `epic update` has no row, so
/// the fingerprint alone would not be enough.
pub fn of_a_push(
    repository: &Repository,
    name: &str,
    commit: &str,
) -> Result<Option<String>, HookError> {
    let Some((epic_id, task_id)) = name.strip_prefix("refs/heads/").and_then(rules::of_branch)
    else {
        return Ok(None);
    };
    // A plan or a task file that cannot be read proves nothing; the checks run.
    let Some(text) = repository.file_in(commit, PLAN)? else {
        return Ok(None);
    };
    let Ok(plan) = plan::read(PLAN, &text) else {
        return Ok(None);
    };
    let Some(epic) = epic::find(&plan, epic_id) else {
        return Ok(None);
    };
    let file = project_files::tasks_file(epic);
    let Some(text) = repository.file_in(commit, &file)? else {
        return Ok(None);
    };
    let Ok(all) = tasks::read(&file, epic_id, &text) else {
        return Ok(None);
    };
    let Some(task) = all.iter().find(|task| task.id == task_id) else {
        return Ok(None);
    };
    if task.status != Status::Verified {
        return Ok(None);
    }
    let proof_file = project_files::proof_file(epic, task_id);
    let (Some(text), Some(blob)) = (
        repository.file_in(commit, &proof_file)?,
        repository.blob_in(commit, &proof_file)?,
    ) else {
        return Ok(None);
    };
    let task_name = format!("{epic_id}-{task_id}");
    let code = repository.fingerprint(commit)?.to_string();
    let is_green = proof::fingerprint(&text) == Some(&code)
        && proof::checks_passed(&text)
        && task.criteria.iter().all(|criterion| {
            let label = criteria::label(epic_id, task_id, criterion);
            let expected = match criterion.proof {
                tasks::ProofKind::Task => "green",
                tasks::ProofKind::Epic | tasks::ProofKind::Manual => "open",
            };
            proof::result(&text, &label) == Some(expected)
        });
    Ok((is_green && seal::holds_for(repository, &task_name, &blob)?).then_some(task_name))
}
