//! `devflow epic update`: shows what differs from the approved tasks of the open epic, and records
//! that the developer approved it.

use std::path::Path;

use super::{committed_states, state};
use crate::adapters::git::Repository;
use crate::adapters::project_files::{self, FileError};
use crate::cli::documents::{Answer, DocumentError, today};
use crate::cli::task::seal;
use crate::core::kit::PLAN;
use crate::core::task_changes::{self as changes, Change};
use crate::core::{criteria, cycle, epic, tasks as rules};
use crate::formats;
use crate::formats::plan::Epic;
use crate::formats::tasks::{self, TaskId};
use crate::formats::terms::{EpicId, Status};
use crate::formats::{approval, proof};

/// With the `reason` for which the developer approved it, the change is recorded. `cancel` is a
/// task that is cancelled with it.
pub fn update(dir: &Path, cancel: Option<(EpicId, TaskId)>, reason: Option<&str>) -> Answer {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    let plan = project_files::plan(root)?;
    let Some(epic) = plan.as_ref().and_then(|plan| epic::open(plan).next()) else {
        return Ok(Err(format!("no epic is open in {PLAN}.")));
    };
    let states = committed_states(&repository, epic)?;
    let approved_epic = changes::approved_criteria(epic.id, &states);
    let committed = states.last().map(|state| state.tasks.clone());
    let Some(approved) = changes::approved(states) else {
        return Ok(Err(format!(
            "the tasks of {} are not approved yet, so a change needs no record. `devflow epic \
             start --approved` records the approval of all of them.",
            epic.id
        )));
    };
    // The status of the tasks is that of the last commit, also when it left epic.md alone.
    let committed = match repository.commit_of("HEAD")? {
        Some(head) => state(&repository, epic, &head)?.tasks,
        None => committed.unwrap_or_default(),
    };

    let folder = project_files::epic_folder(epic);
    let about = format!("{folder}/epic.md");
    let file = project_files::tasks_file(epic);
    let about_text = project_files::text(root, &about)?.unwrap_or_default();
    let mut text = project_files::text(root, &file)?.unwrap_or_default();
    if !rules::mistakes(epic.id, &text).is_empty() || approval::read(&about_text).is_err() {
        return Ok(Err(format!(
            "the documents of {} have mistakes. `devflow epic check` names them; correct them \
             first.",
            epic.id
        )));
    }
    if let Some((of, id)) = cancel {
        let branch = epic::branch(epic);
        if of != epic.id {
            return Ok(Err(format!(
                "epic {of} is not the open one, which is {}.",
                epic.id
            )));
        }
        if repository.branch.as_ref() != Some(&branch) {
            return Ok(Err(format!(
                "a task is cancelled on the branch of its epic. Go there with `git switch \
                 {branch}`."
            )));
        }
        let now = tasks::read(&file, epic.id, &text).map_err(FileError::Refused)?;
        text = match cycle::move_task(&text, &now, id, Status::Cancelled) {
            Ok(text) => text,
            Err(refused) => return Ok(Err(format!("{refused}."))),
        };
    }

    let now = tasks::read(&file, epic.id, &text).map_err(FileError::Refused)?;
    let found = changes::between(epic.id, &approved, &committed, &now);
    // What the approval of the epic recorded last counts, and so does what is typed since.
    let of_epic = approved_epic.map_or(Vec::new(), |approved| {
        let now = formats::epic::read(epic.id, &about_text).0;
        changes::epic_differences(epic.id, &approved, &now)
    });
    if found.is_empty() && of_epic.is_empty() {
        return Ok(Ok(format!(
            "Nothing differs from the approved tasks. Change {file} first, and run this command \
             again.\n"
        )));
    }
    let proofs = dropped(root, epic, &found)?;
    let shown = shown(epic.id, &of_epic, &found, &proofs);
    let closed = found.iter().filter(|change| change.closed.is_some());
    let closed: Vec<_> = closed.map(|change| change.id.to_string()).collect();
    if !closed.is_empty() {
        return Ok(Err(format!(
            "a completed or cancelled task does not change any more: {}. Take the change back; \
             more work is a new task.\n\n{shown}",
            closed.join(", ")
        )));
    }

    let Some(reason) = reason else {
        let last = repository.file_in("HEAD", &about)?.unwrap_or_default();
        let recorded = changes::recorded(&last, &about_text);
        let epic_recorded =
            of_epic.is_empty() || changes::recorded_epic(epic.id, &last, &about_text);
        let next = if epic_recorded && found.iter().all(|change| recorded.contains(&change.id)) {
            format!("Recorded in the change log of {about}. Next step: commit it.")
        } else {
            let cancel = cancel.map_or(String::new(), |(of, id)| format!("--cancel {of}-{id} "));
            format!(
                "Nothing is recorded yet. Next step: show this to the developer. When they \
                 approve it, record it with `devflow epic update {cancel}--approved <reason>`."
            )
        };
        return Ok(Ok(format!("{shown}\n{next}\n")));
    };

    for change in &found {
        text = tasks::with_ticks(&text, &change.unproven, false);
        let is_verified = now
            .iter()
            .any(|task| task.id == change.id && task.status == Status::Verified);
        if is_verified && !change.unproven.is_empty() {
            text = match cycle::move_task(&text, &now, change.id, Status::InProgress) {
                Ok(text) => text,
                Err(refused) => return Ok(Err(refused)),
            };
        }
    }
    let named = (!of_epic.is_empty()).then_some(epic.id);
    let about_text = changes::record(&about_text, &today(root)?, named, &found, reason);
    for proof in &proofs {
        // A proof that was changed by hand must not become a good one by this.
        let name = format!("{}-{}", epic.id, proof.task);
        let was_whole = seal::holds(&repository, &name, &proof.file)?;
        project_files::change(root, &proof.file, &proof.text)?;
        if was_whole {
            seal::set(&repository, &name, &proof.file)?;
        }
    }
    project_files::change(root, &file, &text)?;
    project_files::change(root, &about, &about_text)?;
    Ok(Ok(format!(
        "{shown}\nRecorded in the change log of {about}.\n\nNext step: commit {folder}.\n"
    )))
}

/// A proof file that loses the rows of changed criteria.
struct Dropped {
    task: TaskId,
    file: String,
    text: String,
    /// The criteria whose rows are gone.
    criteria: Vec<String>,
}

fn dropped(root: &Path, epic: &Epic, found: &[Change]) -> Result<Vec<Dropped>, DocumentError> {
    let mut proofs = Vec::new();
    for change in found {
        let file = project_files::proof_file(epic, change.id);
        let Some(mut text) = project_files::text(root, &file)? else {
            continue;
        };
        let mut criteria = Vec::new();
        for criterion in &change.lost {
            let label = criteria::label(epic.id, change.id, criterion);
            if let Some(without) = proof::without(&text, &label) {
                text = without;
                criteria.push(label);
            }
        }
        if !criteria.is_empty() {
            proofs.push(Dropped {
                task: change.id,
                file,
                text,
                criteria,
            });
        }
    }
    Ok(proofs)
}

fn shown(id: EpicId, of_epic: &[(usize, String)], found: &[Change], proofs: &[Dropped]) -> String {
    let mut text = "Different from the approved tasks:\n".to_owned();
    if !of_epic.is_empty() {
        text += &format!("\n{id}\n");
        for (_, detail) in of_epic {
            text += &format!("  {detail}\n");
        }
    }
    for change in found {
        text += &format!("\n{}\n", change.id);
        for detail in &change.details {
            text += &format!("  {detail}\n");
        }
        if let Some(proof) = proofs.iter().find(|proof| proof.task == change.id) {
            text += &format!("  proof drops: {}\n", proof.criteria.join(", "));
        }
        if !change.waiting.is_empty() {
            let waiting: Vec<_> = change.waiting.iter().map(ToString::to_string).collect();
            text += &format!("  waiting for it: {}\n", waiting.join(", "));
        }
    }
    text
}
