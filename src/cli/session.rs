//! `devflow session`: a new session, or a new agent, continues from one file (product document,
//! section 6.12). The facts are written by this script; the agent adds only notes.

use std::fmt::Write;
use std::path::Path;

use super::documents::{Answer, DocumentError, today};
use super::status;
use super::sync::{ahead, pending_of};
use super::task::{self, OnEpic};
use crate::adapters::git::Repository;
use crate::adapters::project_files;
use crate::formats::proof;
use crate::formats::tasks::{self, ProofKind, Task};
use crate::formats::terms::Status;

/// What is read back from the file; the same words are written.
const FILE: &str = "docs/session.md";

/// In the git folder: the number of the session and where it started.
const STATE: &str = "devflow/session";

/// How many commits of the log are named when the session has no start.
const LAST: usize = 5;

/// The facts that are compared at the start.
#[derive(Debug, Default, PartialEq, Eq)]
struct Where {
    branch: String,
    head: String,
    epic: String,
    task: String,
}

/// The number of the session, and the commit it started at.
struct Started {
    number: u64,
    commit: Option<String>,
}

fn read_state(repository: &Repository) -> Result<Started, DocumentError> {
    let folder = repository.common_folder()?;
    let text = project_files::text(&folder, STATE)?.unwrap_or_default();
    let mut lines = text.lines();
    let number = lines
        .next()
        .and_then(|line| line.trim().parse().ok())
        .unwrap_or(0);
    let commit = lines
        .next()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned);
    Ok(Started { number, commit })
}

/// The facts of the real state now.
fn facts_now(repository: &Repository) -> Result<(Where, Option<OnEpic>), DocumentError> {
    let head = repository.commit_of("HEAD")?.unwrap_or_default();
    let mut found = Where {
        branch: repository
            .branch
            .clone()
            .unwrap_or_else(|| "none (detached HEAD)".to_owned()),
        head: head.chars().take(12).collect(),
        epic: "none".to_owned(),
        task: "none".to_owned(),
    };
    let Some(branch) = OnEpic::open(repository)? else {
        return Ok((found, None));
    };
    let Ok(mut on) = OnEpic::find(repository, &branch)? else {
        return Ok((found, None));
    };
    // The status of the task that is open stands on its own branch, as the files lie now.
    if let Some(text) = project_files::text(&repository.root, &on.file)?
        && let Ok(tasks) = tasks::read(&on.file, on.epic.id, &text)
    {
        on.tasks = tasks;
    }
    found.epic = format!("{} {}", on.epic.id, on.epic.name);
    let open = on.tasks.iter().find(|task| {
        task.branch == found.branch
            && matches!(
                task.status,
                Status::InProgress | Status::Verified | Status::Blocked
            )
    });
    if let Some(task) = open {
        found.task = format!("{}-{} {} ({})", on.epic.id, task.id, task.name, task.status);
    }
    Ok((found, Some(on)))
}

/// Whether `session stop` was run in this session: the file is there and carries its number.
pub fn was_stopped(repository: &Repository) -> Result<bool, DocumentError> {
    let state = read_state(repository)?;
    let file = project_files::text(&repository.root, FILE)?;
    Ok(file.is_some_and(|text| number_of(&text) == Some(state.number)))
}

/// Writes `docs/session.md` from git and the plan. `notes` is what the agent adds.
pub fn stop(dir: &Path, notes: &str) -> Answer {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    let state = read_state(&repository)?;
    let old = project_files::text(root, FILE)?.unwrap_or_default();
    // The notes of this session stay; those of an older one are gone.
    let mut kept = match number_of(&old) == Some(state.number) {
        true => notes_of(&old),
        false => Vec::new(),
    };
    if !notes.is_empty() {
        kept.push(notes.to_owned());
    }

    let (here, on) = facts_now(&repository)?;
    let mut text = format!(
        "# Session\n\nWritten by `devflow session stop` on {}. It is overwritten at every stop, and git \
         ignores it.\n\nSession: {}\n\n## Where\n\nBranch: {}\nHead: {}\nOpen epic: {}\nOpen task: {}\n",
        today(root)?,
        state.number,
        here.branch,
        here.head,
        here.epic,
        here.task
    );
    let next = match task::next_step(&repository)? {
        Some(Ok(step)) => step,
        Some(Err(reason)) => reason,
        None => "No epic is open. `devflow epic start <ID>` opens the next one.".to_owned(),
    };
    text += &done(&repository, &state)?;
    text += &left(&repository, on.as_ref())?;
    text += &stopped(&repository, on.as_ref())?;
    text += &checks(&repository, on.as_ref())?;
    text += &waits(on.as_ref());
    let command = command_of(
        &next,
        on.as_ref(),
        &repository.branch.clone().unwrap_or_default(),
    );
    text += &format!("\n## Next step\n\n{command}\n");
    text += "\n## Notes of the agent\n\n";
    match kept.is_empty() {
        true => text += "(none)\n",
        false => kept.iter().for_each(|note| text += &format!("- {note}\n")),
    }
    project_files::put(root, FILE, &text)?;
    Ok(Ok(format!(
        "{FILE} is written; git ignores it.\n\nNext step: {command}\n"
    )))
}

/// The next step as one command: the first one in backticks, or the one that follows from the
/// state of the open task; the sentence when there is none.
fn command_of(step: &str, on: Option<&OnEpic>, branch: &str) -> String {
    let mut parts = step.split('`');
    if let (Some(_), Some(command)) = (parts.next(), parts.next())
        && !command.is_empty()
    {
        return format!("`{command}`");
    }
    let open = on.and_then(|on| on.tasks.iter().find(|task| task.branch == branch));
    match open.map(|task| task.status) {
        Some(Status::InProgress) => {
            "`devflow task verify` once the code and its tests are committed".to_owned()
        }
        Some(Status::Verified) => "`devflow task finish`".to_owned(),
        Some(Status::Blocked) => "`devflow task unblock`".to_owned(),
        _ => step.to_owned(),
    }
}

fn number_of(text: &str) -> Option<u64> {
    text.lines()
        .find_map(|line| line.strip_prefix("Session: "))?
        .trim()
        .parse()
        .ok()
}

fn notes_of(text: &str) -> Vec<String> {
    let after = text
        .split("## Notes of the agent\n")
        .nth(1)
        .unwrap_or_default();
    after
        .lines()
        .filter_map(|line| line.strip_prefix("- "))
        .map(str::to_owned)
        .collect()
}

fn done(repository: &Repository, state: &Started) -> Result<String, DocumentError> {
    let mut text = "\n## Done in this session\n\n".to_owned();
    let commits = match &state.commit {
        Some(start) if repository.has(start)? => repository.log("%h %s", start, "HEAD")?,
        _ => {
            let all = repository.recent(LAST).unwrap_or_default();
            text += &format!("(the session has no start; the last {LAST} commits)\n");
            all
        }
    };
    if commits.is_empty() {
        text += "No commit yet.\n";
    }
    for commit in commits.iter().rev() {
        text += &format!("- {}\n", commit.lines().next().unwrap_or_default());
    }
    Ok(text)
}

fn left(repository: &Repository, on: Option<&OnEpic>) -> Result<String, DocumentError> {
    let mut text = "\n## Left\n\n".to_owned();
    let Some(on) = on else {
        return Ok(text + "No epic is open.\n");
    };
    let open: Vec<&Task> = on
        .tasks
        .iter()
        .filter(|task| !matches!(task.status, Status::Completed | Status::Cancelled))
        .collect();
    if open.is_empty() {
        text += "Every task of the epic is closed.\n";
    }
    for task in open {
        text += &format!(
            "- {}-{} {} ({})\n",
            on.epic.id, task.id, task.name, task.status
        );
    }
    let pending = pending_of(repository, on)?;
    for item in pending {
        text += &format!("- waits for sync: {item}\n");
    }
    Ok(text)
}

fn stopped(repository: &Repository, on: Option<&OnEpic>) -> Result<String, DocumentError> {
    let mut text = "\n## Where the work stopped\n\n".to_owned();
    let files = repository.uncommitted()?;
    match files.is_empty() {
        true => text += "Nothing is uncommitted.\n",
        false => {
            text += "Uncommitted:\n";
            for file in files.iter().take(20) {
                text += &format!("- {}\n", file.display());
            }
        }
    }
    if let Some(on) = on {
        for (branch, commits) in ahead(repository, on)? {
            match commits {
                None => text += &format!("- {branch}: not pushed yet\n"),
                Some(0) => {}
                Some(count) => text += &format!("- {branch}: {count} commit(s) not pushed\n"),
            }
        }
    }
    Ok(text)
}

fn checks(repository: &Repository, on: Option<&OnEpic>) -> Result<String, DocumentError> {
    let mut text = "\n## Checks and tests\n\n".to_owned();
    let Some(on) = on else {
        return Ok(text + "No epic is open.\n");
    };
    let branch = repository.branch.clone().unwrap_or_default();
    let Some(task) = on
        .tasks
        .iter()
        .find(|task| task.branch == branch && task.status != Status::Completed)
    else {
        return Ok(text + "No task is open on this branch.\n");
    };
    let file = project_files::proof_file(&on.epic, task.id);
    let Some(proof_text) = project_files::text(&repository.root, &file)? else {
        return Ok(text
            + &format!(
                "{}-{} has no proof yet. `devflow task verify` writes it.\n",
                on.epic.id, task.id
            ));
    };
    let code = repository.fingerprint("HEAD")?.to_string();
    let is_valid = proof::fingerprint(&proof_text) == Some(&code);
    let word = if is_valid {
        "valid for the code of HEAD"
    } else {
        "for other code: `devflow task verify` again"
    };
    text += &format!("The proof of {}-{} is {word}.\n", on.epic.id, task.id);
    for line in proof_text
        .split("## Checks")
        .nth(1)
        .unwrap_or_default()
        .lines()
    {
        if line.starts_with("| ") && !line.starts_with("| Check ") {
            text += &format!(
                "- {}\n",
                line.trim_matches(|c| c == '|' || c == ' ')
                    .replace(" | ", ": ")
            );
        }
    }
    Ok(text)
}

fn waits(on: Option<&OnEpic>) -> String {
    let mut text = "\n## Waits for the developer\n\n".to_owned();
    let Some(on) = on else {
        return text + "Nothing.\n";
    };
    let mut any = false;
    for task in &on.tasks {
        let is_open = !matches!(task.status, Status::Completed | Status::Cancelled);
        for criterion in task
            .criteria
            .iter()
            .filter(|c| c.proof == ProofKind::Manual)
        {
            if is_open && !criterion.ticked {
                text += &format!(
                    "- manual criterion {}-{}-C{}: {}\n",
                    on.epic.id, task.id, criterion.number, criterion.text
                );
                any = true;
            }
        }
        if task.status == Status::Blocked {
            text += &format!(
                "- {}-{} is blocked: {}\n",
                on.epic.id,
                task.id,
                task.blocked.as_deref().unwrap_or("no reason")
            );
            any = true;
        }
    }
    if on
        .tasks
        .iter()
        .all(|task| matches!(task.status, Status::Completed | Status::Cancelled))
    {
        text += &format!(
            "- the acceptance of {} and its merge into `develop`\n",
            on.epic.id
        );
        any = true;
    }
    if !any {
        text += "Nothing.\n";
    }
    text
}

/// Reads the file, compares it with the real state, trusts the real state, and shows the status
/// and the next step. Without a file the facts are rebuilt.
pub fn start(dir: &Path) -> Answer {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    let old = project_files::text(root, FILE)?;
    let (now, _) = facts_now(&repository)?;
    let mut out = String::new();
    match &old {
        None => {
            out += "There is no session file; the facts below are rebuilt from git and the plan.\n"
        }
        Some(text) => {
            let said = Where {
                branch: value(text, "Branch: "),
                head: value(text, "Head: "),
                epic: value(text, "Open epic: "),
                task: value(text, "Open task: "),
            };
            let differences = differences(&said, &now);
            match differences.is_empty() {
                true => out += "The session file is as the state is now.\n",
                false => {
                    out += "The session file differs from the real state; the real state counts:\n";
                    for line in differences {
                        let _ = writeln!(out, "  {line}");
                    }
                }
            }
            let notes = notes_of(text);
            if !notes.is_empty() {
                out += "\nNotes of the agent:\n";
                for note in notes {
                    let _ = writeln!(out, "  {note}");
                }
            }
        }
    }

    // A new session: its number, and the commit that the work of this session starts from.
    let number = read_state(&repository)?.number + 1;
    let head = repository.commit_of("HEAD")?.unwrap_or_default();
    let folder = repository.common_folder()?;
    project_files::put(&folder, STATE, &format!("{number}\n{head}\n"))?;

    out += &format!(
        "\n{}\n",
        status::text(dir)
            .map_err(|error| DocumentError::Output(std::io::Error::other(error.to_string())))?
    );
    let next = match task::next_step(&repository)? {
        Some(Ok(step)) | Some(Err(step)) => step,
        None => "No epic is open. `devflow epic start <ID>` opens the next one.".to_owned(),
    };
    out += &format!("Next step: {next}\n");
    Ok(Ok(out))
}

fn value(text: &str, label: &str) -> String {
    text.lines()
        .find_map(|line| line.strip_prefix(label))
        .unwrap_or_default()
        .trim()
        .to_owned()
}

fn differences(said: &Where, now: &Where) -> Vec<String> {
    let mut lines = Vec::new();
    for (name, before, after) in [
        ("branch", &said.branch, &now.branch),
        ("head", &said.head, &now.head),
        ("open epic", &said.epic, &now.epic),
        ("open task", &said.task, &now.task),
    ] {
        if before != after {
            lines.push(format!(
                "{name}: the file says '{before}', the state is '{after}'"
            ));
        }
    }
    lines
}
