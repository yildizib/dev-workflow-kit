//! `devflow fix`: a fix epic is a small epic on its own branch, open beside the open epic.

use std::path::Path;

use super::epic::{newest, write_frames};
use crate::adapters::git::Repository;
use crate::adapters::project_files::{self, FileError};
use crate::adapters::written_files::WrittenFiles;
use crate::cli::documents::Answer;
use crate::cli::release::proof_file;
use crate::core::kit::{MAIN, PLAN, WORK};
use crate::core::{epic, fix, release};
use crate::formats::plan;
use crate::formats::terms::is_name;

mod finish;
mod ship;

pub use finish::finish;
pub use ship::ship;

/// Opens a hotfix: the branch `hotfix/E<ID>-<topic>` from `main`, the frames of its two files,
/// and the epic in a release of its own in the plan of that branch.
pub fn start(dir: &Path, topic: &str, release: Option<&str>) -> Answer {
    if let Some(version) = release {
        return start_release_fix(dir, topic, version);
    }
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    if !is_name(topic) {
        return Ok(Err(format!(
            "'{topic}' is not a topic: use ASCII letters, digits and '-', without spaces."
        )));
    }
    if !repository.is_clean()? {
        return Ok(Err(
            "there are changes that are not committed. Commit them or put them away with \
             `git stash --include-untracked`, then start the fix again."
                .to_owned(),
        ));
    }
    if let Err(reason) = epic::can_start_fix(&repository.branches("hotfix/")?) {
        return Ok(Err(reason));
    }
    let Some(version) = release::next_patch(&repository.tags()?) else {
        return Ok(Err(
            "there is no tag yet, so there is no released version to fix.".to_owned(),
        ));
    };
    let main = match newest(&repository, MAIN)? {
        Ok(main) => main,
        Err(reason) => return Ok(Err(reason)),
    };
    let develop = match newest(&repository, WORK)? {
        Ok(develop) => develop,
        Err(reason) => return Ok(Err(reason)),
    };
    let (Some(on_develop), Some(on_main)) = (
        repository.file_in(&develop, PLAN)?,
        repository.file_in(&main, PLAN)?,
    ) else {
        return Ok(Err(format!("{WORK} and {MAIN} both need a plan ({PLAN}).")));
    };
    let on_develop = plan::read(PLAN, &on_develop).map_err(FileError::Refused)?;
    let id = epic::next_id(&on_develop);
    let text = fix::plan_with_hotfix(&on_main, &version, id, topic);
    let plan = plan::read(PLAN, &text).map_err(FileError::Refused)?;
    let Some(epic) = epic::find(&plan, id) else {
        return Ok(Err(format!("epic {id} is not in the plan")));
    };
    let branch = epic::branch(epic);
    let before = match &repository.branch {
        Some(branch) => branch.clone(),
        None => repository.commit_of("HEAD")?.unwrap_or_default(),
    };
    repository.start_branch(&branch, &main)?;
    let mut written = WrittenFiles::default();
    if let Err(error) = write_frames(root, &mut written, epic, &text) {
        // The first error is the one to report.
        written.undo();
        let _ = repository.go_back(&before, &[branch]);
        return Err(error.into());
    }
    let folder = crate::adapters::project_files::epic_folder(epic);
    Ok(Ok(format!(
        "Fix epic {id} {topic} is open on the branch {branch}, cut from {MAIN}. It goes into the \
         release {version}.\n\nNext step: write the goal of the fault in {PLAN}, and {folder}/epic.md \
         and {folder}/tasks.md, and check them with `devflow epic check`. Then show the criteria \
         to the developer. When they approve them, record it with `devflow epic start --approved`.\n",
    )))
}

/// Opens a release fix: the branch `hotfix/E<ID>-<topic>` from `release/<version>`, and one task
/// with every failure that the proof of `devflow release verify` names.
fn start_release_fix(dir: &Path, topic: &str, version: &str) -> Answer {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    if !is_name(topic) {
        return Ok(Err(format!(
            "'{topic}' is not a topic: use ASCII letters, digits and '-', without spaces."
        )));
    }
    if !repository.is_clean()? {
        return Ok(Err(
            "there are changes that are not committed. Commit them or put them away with \
             `git stash --include-untracked`, then start the fix again."
                .to_owned(),
        ));
    }
    if let Err(reason) = epic::can_start_fix(&repository.branches("hotfix/")?) {
        return Ok(Err(reason));
    }
    let release_branch = release::branch(version);
    let base = match newest(&repository, &release_branch)? {
        Ok(base) => base,
        Err(_) => {
            return Ok(Err(format!(
                "there is no release branch {release_branch}: `devflow release start {version}` cuts it."
            )));
        }
    };
    let proof = project_files::text(&repository.common_folder()?, &proof_file(version))?;
    let Some(proof) = proof else {
        return Ok(Err(format!(
            "there is no proof of the full QA of {version}: run `devflow release verify` on \
             {release_branch} first."
        )));
    };
    let failed = fix::failures(&proof);
    if failed.is_empty() {
        return Ok(Err(format!(
            "the full QA of {version} has no failure, so there is nothing to fix."
        )));
    }
    let develop = match newest(&repository, WORK)? {
        Ok(develop) => develop,
        Err(reason) => return Ok(Err(reason)),
    };
    let (Some(on_develop), Some(on_release)) = (
        repository.file_in(&develop, PLAN)?,
        repository.file_in(&base, PLAN)?,
    ) else {
        return Ok(Err(format!(
            "{WORK} and {release_branch} both need a plan ({PLAN})."
        )));
    };
    let on_develop = plan::read(PLAN, &on_develop).map_err(FileError::Refused)?;
    let id = epic::next_id(&on_develop);
    let Some(text) = fix::plan_with_release_fix(&on_release, version, id, topic) else {
        return Ok(Err(format!("the plan has no release {version}.")));
    };
    let plan = plan::read(PLAN, &text).map_err(FileError::Refused)?;
    let Some(epic) = epic::find(&plan, id) else {
        return Ok(Err(format!("epic {id} is not in the plan")));
    };
    let branch = epic::branch(epic);
    let before = match &repository.branch {
        Some(branch) => branch.clone(),
        None => repository.commit_of("HEAD")?.unwrap_or_default(),
    };
    repository.start_branch(&branch, &base)?;
    let mut written = WrittenFiles::default();
    let tasks = project_files::tasks_file(epic);
    let result = write_frames(root, &mut written, epic, &text).and_then(|()| {
        let frame = project_files::text(root, &tasks)?.unwrap_or_default();
        written
            .change(root, &tasks, &(frame + &fix::task_for(version, &failed)))
            .map_err(|error| FileError::NotWritten {
                file: tasks.clone(),
                error,
            })
    });
    if let Err(error) = result {
        written.undo();
        let _ = repository.go_back(&before, &[branch]);
        return Err(error.into());
    }
    Ok(Ok(format!(
        "Fix epic {id} {topic} is open on the branch {branch}, cut from {release_branch}, with \
         one task that lists what the full QA reported ({} in all).\n\nNext step: find the cause \
         and write the criteria of the task into {tasks}. A criterion must name the cause, not \
         the check that is red, and needs a test that carries its ID, or `[manual]` when no test \
         can prove it. When the failures have more than one cause, split the task: one for each \
         cause. Write the goal in {PLAN} and the criteria of the epic too, and check them with \
         `devflow epic check`. Then show them to the developer, and record the approval with \
         `devflow epic start --approved`.\n",
        failed.len()
    )))
}
