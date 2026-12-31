//! `devflow epic start`: opens an epic, and records that the developer approved its tasks.

use std::path::Path;

use super::issue;
use super::{check_open, newest};
use crate::adapters::agent;
use crate::adapters::git::{GitError, Repository};
use crate::adapters::project_files::{self, FileError};
use crate::adapters::written_files::WrittenFiles;
use crate::cli::documents::{Answer, DocumentError, today};
use crate::cli::release::{Before, before_raising, raise};
use crate::core::kit::{PLAN, WORK};
use crate::core::{cycle, epic, message, plan as plan_rules, release, version};
use crate::formats::plan::{self, Epic, Fix};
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
    let base = match newest(&repository, WORK)? {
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

/// A file that is there already stays as it is.
pub(crate) fn write(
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
    let of_branch = plan.as_ref().and_then(|plan| {
        let epic = epic::open(plan).find(|epic| on == Some(&*epic::branch(epic)))?;
        Some((epic, epic::base(plan, epic)))
    });
    let Some((epic, base)) = of_branch else {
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
    if !repository.is_in(&head, &base)? {
        return Ok(Err(format!(
            "the branch has commits already, but the approved plan is its first one. Take them \
             back with `git reset --soft {base}`, which keeps the files, and run this again."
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
    if !check_open(&repository, &mut shown)? {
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
    let text = match approval::read(&text) {
        Ok(Some(_)) => text,
        Ok(None) => approval::accept(&text, &today(root)?),
        Err((line, mistake)) => return Ok(Err(format!("{file}:{line}: {mistake}"))),
    };
    // The issue is opened when the criteria are final, and it is part of the first commit.
    let (text, said) = issue::open(&repository, epic, &text)?;
    project_files::change(root, &file, &text)?;
    let mut message = format!("{}: Plan the epic", epic.id);
    if let Some(tag) = tag {
        message += &format!("\n\n{tag}");
    }
    match repository.commit(&[PLAN, &folder], &message) {
        Ok(()) => {
            let raised = match raise_hotfix(&repository, epic, tag) {
                Ok(raised) => raised,
                // The issue is open already, so its line must not get lost.
                Err(refusal) => {
                    let said = said
                        .map(|said| format!("\n\nThe epic is approved. {said}"))
                        .unwrap_or_default();
                    return Ok(Err(refusal + &said));
                }
            };
            Ok(Ok(format!(
                "The approved plan of {} is the first commit on {}.\n\n{}{}Next step: {}\n",
                epic.id,
                epic::branch(epic),
                said.map(|said| format!("{said}\n\n")).unwrap_or_default(),
                raised
                    .map(|raised| format!("{raised}\n\n"))
                    .unwrap_or_default(),
                first_step(epic)
            )))
        }
        Err(GitError::Failed { reason, .. }) => Ok(Err(format!(
            "the approval is recorded in {file}, but the commit was stopped:\n\n{reason}\n\n\
             Do what it says, then run the same command again."
        ))),
        Err(error) => Err(DocumentError::Git(error)),
    }
}

/// Gives a hotfix its number before its first line of code, when the project names the command
/// that raises it. `Ok(None)`: nothing was to be raised. `Ok(Some(text))` says what was done.
/// `Err` is the refusal: the approval is committed already, so no error leaves without saying
/// that it stays and how to go on.
fn raise_hotfix(
    repository: &Repository,
    epic: &Epic,
    tag: Option<&str>,
) -> Result<Option<String>, String> {
    if epic.fix != Some(Fix::Hotfix) {
        return Ok(None);
    }
    let next = repository
        .tags()
        .ok()
        .and_then(|tags| release::next_patch(&tags));
    let number = next.as_deref().unwrap_or("the next patch number");
    run_raise(repository, epic, tag)
        .map_err(|why| version::hotfix_not_raised(&why, &epic.id.to_string(), number))
}

fn run_raise(
    repository: &Repository,
    epic: &Epic,
    tag: Option<&str>,
) -> Result<Option<String>, String> {
    // Before the command of the project ran.
    let not_yet = |why: &dyn std::fmt::Display| format!("the version was not raised: {why}");
    let config = project_files::config(&repository.root)
        .map_err(|error| not_yet(&error))?
        .unwrap_or_default();
    if config.raise_version.is_none() {
        return Ok(None);
    }
    let tags = repository.tags().map_err(|error| not_yet(&error))?;
    let Some(number) = release::next_patch(&tags) else {
        return Ok(None);
    };
    let command = match before_raising(repository, "HEAD", &number, "this branch") {
        Ok(Ok(Before::ToRaise { command, .. })) => command,
        Ok(Ok(Before::Stays(_))) => return Ok(None),
        Ok(Err(why)) => return Err(not_yet(&why)),
        Err(error) => return Err(not_yet(&error)),
    };
    let mut message = version::raise_subject(&epic.id.to_string(), &number);
    if let Some(tag) = tag {
        message += &format!("\n\n{tag}");
    }
    let branch = epic::branch(epic);
    match raise(repository, &branch, &command, &number, &message) {
        Ok(Ok(said)) => Ok(Some(said)),
        Ok(Err(why)) => Err(why),
        Err(error) => Err(not_yet(&error)),
    }
}

/// What comes after the approval. A fix epic has no task branches: its work is done on its own
/// branch.
fn first_step(epic: &Epic) -> String {
    match epic.fix {
        Some(_) => format!(
            "on this branch, write a test that fails because of the fault and carries the ID of \
             its criterion, such as {}-T01-C1, in its name. Then correct the fault, commit it, and \
             prove it with `devflow fix verify`.",
            epic.id
        ),
        None => format!(
            "`devflow task start {}-T01` starts the first task.",
            epic.id
        ),
    }
}
