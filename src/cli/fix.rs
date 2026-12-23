//! `devflow fix`: a fix epic is a small epic on its own branch, open beside the open epic.

use std::path::Path;

use super::epic::{newest, write_frames};
use crate::adapters::git::Repository;
use crate::adapters::project_files::FileError;
use crate::adapters::written_files::WrittenFiles;
use crate::cli::documents::Answer;
use crate::core::kit::{PLAN, WORK};
use crate::core::{epic, fix, release};
use crate::formats::plan;
use crate::formats::terms::is_name;

const MAIN: &str = "main";

/// Opens a hotfix: the branch `hotfix/E<ID>-<topic>` from `main`, the frames of its two files,
/// and the epic in a release of its own in the plan of that branch.
pub fn start(dir: &Path, topic: &str) -> Answer {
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
