//! `devflow epic start`: opens an epic, and records that the developer approved its tasks.

use std::path::Path;

use super::check_open;
use crate::adapters::agent;
use crate::adapters::git::{GitError, Repository};
use crate::adapters::project_files::{self, FileError};
use crate::adapters::written_files::WrittenFiles;
use crate::cli::documents::{Answer, DocumentError, today};
use crate::core::kit::{PLAN, WORK};
use crate::core::{cycle, epic, message, plan as plan_rules};
use crate::formats::plan::{self, Epic};
use crate::formats::terms::{EpicId, Status};
use crate::formats::{approval, epic as epic_file, tasks as tasks_file};

/// Makes the branch of the epic from `develop`, with the frames of its two files.
pub fn start(dir: &Path, id: EpicId) -> Answer {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    if !repository.is_clean()? {
        return Ok(Err(
            "there are changes that are not committed. Commit them or put them away with \
             `git stash --include-untracked`, then start the epic again."
                .to_owned(),
        ));
    }
    let base = match newest(&repository)? {
        Ok(base) => base,
        Err(reason) => return Ok(Err(reason)),
    };
    let Some(text) = repository.file_in(&base, PLAN)? else {
        return Ok(Err(format!(
            "{WORK} has no plan ({PLAN}). `devflow plan new` starts one."
        )));
    };
    if let Some((line, mistake)) = plan_rules::mistakes(&text).first() {
        return Ok(Err(format!(
            "the plan on {WORK} has a mistake: {PLAN}:{line}: {mistake}. `devflow plan check` \
             shows all of them; correct them on a docs/ branch."
        )));
    }
    if !matches!(approval::read(&text), Ok(Some(_))) {
        return Ok(Err(format!(
            "the plan on {WORK} is not approved. Show {PLAN} to the developer, and record the \
             approval on a docs/ branch with `devflow plan check --approved`."
        )));
    }
    let plan = plan::read(PLAN, &text).map_err(FileError::Refused)?;
    if let Err(reason) = epic::can_start(&plan, id, &repository.branches("epic/")?) {
        return Ok(Err(reason));
    }
    let moved = cycle::move_epic(&text, &plan, id, Status::InProgress);
    let (text, epic) = match (moved, epic::find(&plan, id)) {
        (Ok(text), Some(epic)) => (text, epic),
        (Err(reason), _) => return Ok(Err(reason)),
        (_, None) => return Ok(Err(format!("epic {id} is not in the plan"))),
    };

    let branch = epic::branch(epic);
    let before = match &repository.branch {
        Some(branch) => branch.clone(),
        None => repository.commit_of("HEAD")?.unwrap_or_default(),
    };
    repository.start_branch(&branch, &base)?;
    let mut written = WrittenFiles::default();
    if let Err(error) = write(root, &mut written, epic, &text) {
        // The first error is the one to report.
        written.undo();
        let _ = repository.go_back(&before, &[branch]);
        return Err(error.into());
    }
    let folder = project_files::epic_folder(epic);
    Ok(Ok(format!(
        "Epic {id} {name} is open on the branch {branch}.\n\n\
         Next step: write {folder}/epic.md and {folder}/tasks.md, and check them with \
         `devflow epic check`. Then show the tasks and their criteria to the developer. When they \
         approve them, record it with `devflow epic start --approved`.\n",
        name = epic.name
    )))
}

/// The newest state of `develop`, here or as the last fetch saw it.
fn newest(repository: &Repository) -> Result<Result<String, String>, GitError> {
    let here = repository.commit_of(&format!("refs/heads/{WORK}"))?;
    let remote = match repository.remote()? {
        Some(remote) => repository.commit_of(&format!("refs/remotes/{remote}/{WORK}"))?,
        None => None,
    };
    Ok(match (here, remote) {
        (None, None) => Err(format!(
            "there is no branch {WORK}, from which an epic starts."
        )),
        (Some(only), None) | (None, Some(only)) => Ok(only),
        (Some(here), Some(remote)) => {
            if repository.is_before(&here, &remote)? {
                Ok(remote)
            } else if repository.is_before(&remote, &here)? {
                Ok(here)
            } else {
                Err(format!(
                    "{WORK} here and on the remote have both changed. Bring them together first."
                ))
            }
        }
    })
}

/// A file that is there already stays as it is.
fn write(
    root: &Path,
    written: &mut WrittenFiles,
    epic: &Epic,
    plan: &str,
) -> Result<(), FileError> {
    let title = format!("{} {}", epic.id, epic.name);
    let folder = project_files::epic_folder(epic);
    let failed = |file: &str, error| FileError::NotWritten {
        file: file.to_owned(),
        error,
    };
    for (file, text) in [
        (
            format!("{folder}/epic.md"),
            epic_file::frame(&title, &epic.goal, &epic.scope),
        ),
        (
            project_files::tasks_file(epic),
            tasks_file::frame(epic.id, &title),
        ),
    ] {
        if !project_files::exists(root, &file)? {
            let result = written.write(root, &file, &text);
            result.map_err(|error| failed(&file, error))?;
        }
    }
    let result = written.change(root, PLAN, plan);
    result.map_err(|error| failed(PLAN, error))
}

/// Records the approval in `epic.md` and makes the plan of the epic the first commit of its
/// branch. `tag` names the model of the agent. It can be run again when the commit was stopped.
pub fn approve(dir: &Path, tag: Option<&str>) -> Answer {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    let plan = project_files::plan(root)?;
    let on = repository.branch.as_deref();
    let mut open = plan.iter().flat_map(epic::open);
    let Some(epic) = open.find(|epic| on == Some(&*epic::branch(epic))) else {
        return Ok(Err(format!(
            "this is not the branch of the open epic. `devflow epic start <ID>` opens one; \
             `devflow status` shows which is open in {PLAN}."
        )));
    };
    let folder = project_files::epic_folder(epic);
    let file = format!("{folder}/epic.md");
    let committed = repository.file_in("HEAD", &file)?;
    if committed.is_some_and(|text| matches!(approval::read(&text), Ok(Some(_)))) {
        return Ok(Err(format!("{file} is approved and committed already.")));
    }
    let Some(head) = repository.commit_of("HEAD")? else {
        return Ok(Err("there is no commit yet.".to_owned()));
    };
    if !repository.is_in(&head, WORK)? {
        return Ok(Err(format!(
            "the branch has commits already, but the approved plan is its first one. Take them \
             back with `git reset --soft {WORK}`, which keeps the files, and run this again."
        )));
    }
    let others = repository.uncommitted()?.into_iter();
    let others = others.filter(|path| path != Path::new(PLAN) && !path.starts_with(&folder));
    let others: Vec<_> = others.map(|path| path.display().to_string()).collect();
    if !others.is_empty() {
        return Ok(Err(format!(
            "only {PLAN} and {folder} belong to this commit. Put these away first: {}",
            others.join(", ")
        )));
    }
    if agent::is_running() && !tag.is_some_and(message::is_tag) {
        return Ok(Err(format!("{}", message::Refused::Tag)
            + " Give it at the end: `devflow epic start --approved AI-<vendor>-<model>`."));
    }
    let mut shown = Vec::new();
    if !check_open(root, &mut shown)? {
        return Ok(Err(format!(
            "the documents of the epic have mistakes:\n\n{}\nCorrect them and show them to the \
             developer again.",
            String::from_utf8_lossy(&shown)
        )));
    }
    let Some(text) = project_files::text(root, &file)? else {
        return Ok(Err(format!("{file} does not exist.")));
    };
    let tasks = project_files::tasks_file(epic);
    if !project_files::exists(root, &tasks)? {
        return Ok(Err(format!("{tasks} does not exist.")));
    }
    match approval::read(&text) {
        Ok(Some(_)) => {}
        Ok(None) => {
            let text = approval::accept(&text, &today(root)?);
            project_files::change(root, &file, &text)?;
        }
        Err((line, mistake)) => return Ok(Err(format!("{file}:{line}: {mistake}"))),
    }
    let mut message = format!("{}: Plan the epic", epic.id);
    if let Some(tag) = tag {
        message += &format!("\n\n{tag}");
    }
    match repository.commit(&[PLAN, &folder], &message) {
        Ok(()) => Ok(Ok(format!(
            "The approved plan of {} is the first commit on {}.\n\nNext step: `devflow task \
             start {}-T01` starts the first task.\n",
            epic.id,
            epic::branch(epic),
            epic.id
        ))),
        Err(GitError::Failed { reason, .. }) => Ok(Err(format!(
            "the approval is recorded in {file}, but the commit was stopped:\n\n{reason}\n\n\
             Do what it says, then run the same command again."
        ))),
        Err(error) => Err(DocumentError::Git(error)),
    }
}
