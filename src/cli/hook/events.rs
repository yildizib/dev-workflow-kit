//! The other events of the tool of the agent: the start and the end of a session, what follows a
//! command of the agent, and the moment the agent wants to stop. The adapter of the tool reads each
//! and writes its answer, and none of them fails a session: what cannot be done is left unsaid.

use std::path::Path;

use super::HookError;
use crate::adapters::git::Repository;
use crate::cli::session;
use crate::cli::task;
use crate::core::adapter::{Adapter, Incoming, Request};
use crate::core::agent::Event;
use crate::core::tasks as task_rules;
use crate::formats::terms::Status;

/// The event, and the folder it belongs to.
fn read(adapter: &dyn Adapter, dir: &Path, input: &str) -> Option<(Incoming, std::path::PathBuf)> {
    let event = adapter.read(input).ok()?;
    let folder = event
        .folder
        .as_deref()
        .map_or_else(|| dir.to_path_buf(), std::path::PathBuf::from);
    Some((event, folder))
}

/// Text that the tool adds to what the agent knows.
fn context(adapter: &dyn Adapter, event: Event, text: &str) -> String {
    adapter.context_text(event, text)
}

/// SessionStart: where the work stopped, and the next step.
pub fn session_start(adapter: &dyn Adapter, dir: &Path, input: &str) -> String {
    let Some((_, folder)) = read(adapter, dir, input) else {
        return String::new();
    };
    match session::start(&folder) {
        Ok(Ok(text)) => context(adapter, Event::SessionStart, &text),
        // The text of a refusal is still worth reading; an error is not.
        Ok(Err(reason)) => context(adapter, Event::SessionStart, &reason),
        Err(_) => String::new(),
    }
}

/// SessionEnd: `session stop`, when the agent did not run it. It says nothing; nobody reads it.
pub fn session_end(adapter: &dyn Adapter, dir: &Path, input: &str) -> String {
    let Some((_, folder)) = read(adapter, dir, input) else {
        return String::new();
    };
    let Ok(repository) = Repository::find(&folder) else {
        return String::new();
    };
    if !matches!(session::was_stopped(&repository), Ok(true)) {
        let _ = session::stop(&folder, "");
    }
    String::new()
}

/// What ends a task, or opens or merges a pull request: it leaves something behind.
fn is_end_of_a_step(command: &str) -> bool {
    let words: Vec<&str> = command.split_whitespace().collect();
    let has = |pair: [&str; 2]| words.windows(2).any(|found| found == pair);
    has(["pr", "create"])
        || has(["pr", "merge"])
        || has(["task", "finish"])
        || has(["sync", "push"])
}

/// PostToolUse: after a pull request, a merge or `task finish`, the cleanup and the next step.
pub fn post_tool_use(adapter: &dyn Adapter, dir: &Path, input: &str) -> String {
    let Some((event, folder)) = read(adapter, dir, input) else {
        return String::new();
    };
    let Some(Request::Shell(Some(command))) = event.request else {
        return String::new();
    };
    if !is_end_of_a_step(&command) {
        return String::new();
    }
    let Ok(repository) = Repository::find(&folder) else {
        return String::new();
    };
    let step = match task::next_step(&repository) {
        Ok(Some(Ok(step))) | Ok(Some(Err(step))) => step,
        _ => return String::new(),
    };
    context(
        adapter,
        Event::AfterTool,
        &format!(
            "devflow: a step is done. What it left is removed by `devflow task clean`, and no new task starts before. Next step: {step}"
        ),
    )
}

/// Stop: a task with work and without a proof for it is not done. The agent is told once what
/// is missing; when it was told already (`stop_hook_active`), it may stop.
pub fn stop(adapter: &dyn Adapter, dir: &Path, input: &str) -> String {
    let Some((event, folder)) = read(adapter, dir, input) else {
        return String::new();
    };
    if event.stopped_before {
        return String::new();
    }
    let Ok(repository) = Repository::find(&folder) else {
        return String::new();
    };
    match missing_proof(&repository) {
        Ok(Some(reason)) => adapter.hold_back_text(&reason),
        _ => String::new(),
    }
}

/// What a task on this branch lacks to be called done: the proof for the code it has now.
fn missing_proof(repository: &Repository) -> Result<Option<String>, HookError> {
    let Some(branch) = repository.branch.as_deref() else {
        return Ok(None);
    };
    let Some((epic, id)) = task_rules::of_branch(branch) else {
        return Ok(None);
    };
    let Some(open) = task::OnEpic::open(repository)? else {
        return Ok(None);
    };
    let Ok(on) = task::OnEpic::find(repository, &open)? else {
        return Ok(None);
    };
    let text = crate::adapters::project_files::text(&repository.root, &on.file)?;
    let own = text
        .and_then(|text| crate::formats::tasks::read(&on.file, epic, &text).ok())
        .and_then(|tasks| tasks.into_iter().find(|task| task.id == id));
    let Some(own) = own else {
        return Ok(None);
    };
    if matches!(own.status, Status::Completed | Status::Cancelled) {
        return Ok(None);
    }
    // A task that was only started has no work to prove.
    let Some(head) = repository.commit_of("HEAD")? else {
        return Ok(None);
    };
    let work = repository.log("%h", &on.base, &head)?;
    if work.is_empty() {
        return Ok(None);
    }
    if super::proof::of_a_push(repository, &format!("refs/heads/{branch}"), &head)?.is_some() {
        return Ok(None);
    }
    Ok(Some(format!(
        "devflow: task {epic}-{id} has {} commit(s) of work, but no proof that is valid for the code of HEAD, so it is not done. \
         Run `devflow task verify`, commit the proof, and say what is red if it is.",
        work.len()
    )))
}
