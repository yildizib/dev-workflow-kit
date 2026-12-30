//! The open epic as its own branch has it, whatever is checked out.

use crate::adapters::git::Repository;
use crate::adapters::project_files::{self, FileError};
use crate::cli::documents::DocumentError;
use crate::cli::epic::newest;
use crate::core::kit::PLAN;
use crate::core::{epic, tasks as rules};
use crate::formats::plan::Epic;
use crate::formats::tasks::{self, Task};
use crate::formats::{approval, plan};

pub struct OnEpic {
    pub epic: Epic,
    pub branch: String,
    /// The branch it was cut from.
    pub cut_from: String,
    /// The newest commit of the branch.
    pub base: String,
    /// Where the tasks are, their text, and what it says.
    pub file: String,
    pub text: String,
    pub tasks: Vec<Task>,
    /// The text of `epic.md` as the branch has it.
    pub epic_text: String,
}

impl OnEpic {
    /// The branch of the epic that is open; `None` when no epic is.
    pub fn open(repository: &Repository) -> Result<Option<String>, DocumentError> {
        for branch in repository.branches("epic/")? {
            let Ok(base) = newest(repository, &branch)? else {
                // Finding the epic says what is wrong with it.
                return Ok(Some(branch));
            };
            let Some(text) = repository.file_in(&base, PLAN)? else {
                continue;
            };
            let plan = plan::read(PLAN, &text).map_err(FileError::Refused)?;
            if epic::open(&plan).any(|epic| epic::branch(epic) == branch) {
                return Ok(Some(branch));
            }
        }
        Ok(None)
    }

    /// The epic with the approved tasks on `branch`.
    pub fn find(
        repository: &Repository,
        branch: &str,
    ) -> Result<Result<Self, String>, DocumentError> {
        let base = match newest(repository, branch)? {
            Ok(base) => base,
            Err(reason) => return Ok(Err(reason)),
        };
        let text = repository.file_in(&base, PLAN)?.unwrap_or_default();
        let plan = plan::read(PLAN, &text).map_err(FileError::Refused)?;
        let Some(epic) = epic::open(&plan).find(|epic| epic::branch(epic) == branch) else {
            return Ok(Err(format!("{branch} is not the branch of an open epic.")));
        };
        let folder = project_files::epic_folder(epic);
        let of_epic = repository.file_in(&base, &format!("{folder}/epic.md"))?;
        let epic_text = of_epic.unwrap_or_default();
        let approved = matches!(approval::read(&epic_text), Ok(Some(_)));
        if !approved {
            return Ok(Err(format!(
                "the tasks of {} are not approved on {branch}. Show them to the developer, and \
                 record the approval with `devflow epic start --approved`.",
                epic.id
            )));
        }
        let file = project_files::tasks_file(epic);
        let text = repository.file_in(&base, &file)?.unwrap_or_default();
        if let Some((line, mistake)) = rules::mistakes(epic.id, &text).first() {
            return Ok(Err(format!(
                "the tasks have a mistake: {file}:{line}: {mistake}. `devflow epic check` shows \
                 all."
            )));
        }
        let tasks = tasks::read(&file, epic.id, &text).map_err(FileError::Refused)?;
        Ok(Ok(Self {
            epic: epic.clone(),
            branch: branch.to_owned(),
            cut_from: epic::base(&plan, epic),
            base,
            file,
            text,
            tasks,
            epic_text,
        }))
    }
}
