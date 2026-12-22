//! `devflow hook pre-tool-use`: what Claude Code asks before every tool of the agent. It answers
//! in the format of Claude Code and decides as the commands do: with the functions of the core.
//! Whatever it cannot read or does not know is asked, never allowed.

use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use crate::adapters::git::Repository;
use crate::adapters::{github, project_files};
use crate::cli::rights;
use crate::core::agent::{self, Decision, Edit, Shell, Tool};
use crate::core::edits;
use crate::core::steps::{self, Context, Proof};
use crate::core::tasks as task_rules;
use crate::formats::json::{self, Json};

/// Tools that only look, or only organize the work of the agent.
const READING: [&str; 19] = [
    "Read",
    "Glob",
    "Grep",
    "LS",
    "NotebookRead",
    "TodoWrite",
    "TodoRead",
    "WebSearch",
    "WebFetch",
    "BashOutput",
    "KillShell",
    "KillBash",
    "ExitPlanMode",
    "AskUserQuestion",
    "Skill",
    "SlashCommand",
    "TaskOutput",
    "ToolSearch",
    "EnterPlanMode",
];

/// Tools that change a file; `hook-edit` decides them.
const EDITING: [&str; 4] = ["Edit", "Write", "MultiEdit", "NotebookEdit"];

/// Tools that start another agent: there is one agent.
const SUB_AGENTS: [&str; 2] = ["Task", "Agent"];

/// The answer for the event in `input`. An empty text means that devflow has no opinion, and
/// Claude Code goes its own way.
pub fn pre_tool_use(dir: &Path, input: &str) -> String {
    match decide(dir, input) {
        Some(decision) => answer(&decision),
        None => String::new(),
    }
}

fn ask(why: &str) -> Option<Decision> {
    Some(Decision::Ask(why.to_owned()))
}

fn decide(dir: &Path, input: &str) -> Option<Decision> {
    let event = match json::read(input) {
        Ok(event) => event,
        Err(why) => {
            return ask(&format!(
                "devflow could not read the event ({why}), so nothing is allowed."
            ));
        }
    };
    let text = |name: &str| {
        let found = event.get(name).and_then(Json::as_str);
        found.map(str::trim).filter(|text| !text.is_empty())
    };
    let Some(tool) = text("tool_name") else {
        return ask("the event names no tool, so nothing is allowed.");
    };
    if SUB_AGENTS.contains(&tool) {
        return agent::decide_without_shell_or_edit(&Tool::SubAgent);
    }
    let (Some(session), Some(model)) = (text("session_id"), text("model")) else {
        return ask(
            "the event names no session or no model, so the commits of the agent cannot be \
             tagged. `devflow setup check` says whether the hooks of devflow are set up.",
        );
    };
    let folder = text("cwd").map_or(dir, Path::new);
    let repository = match Repository::find(folder) {
        Ok(repository) => repository,
        Err(why) => {
            return ask(&format!(
                "the project could not be found ({why}), so nothing is allowed."
            ));
        }
    };
    if let Err(why) = remember_model(&repository, session, model) {
        return ask(&format!(
            "the model could not be written down ({why}), so nothing is allowed."
        ));
    }
    if EDITING.contains(&tool) {
        let (file, old, new) = match read_edit(&repository, tool, event.get("tool_input")) {
            Ok(Some(edit)) => edit,
            Ok(None) => return None,
            Err(decision) => return Some(decision),
        };
        let edit = Edit {
            file: &file,
            new_content: &new,
        };
        return judge(&repository, &Tool::Edit(edit), old.as_deref());
    }
    if READING.contains(&tool) {
        return None;
    }
    if tool != "Bash" {
        return judge(&repository, &Tool::Other(tool), None);
    }
    let command = event
        .get("tool_input")
        .and_then(|input| input.get("command"))
        .and_then(Json::as_str);
    let Some(command) = command else {
        return ask("the command is missing in the event, so it is asked.");
    };
    judge(&repository, &Tool::Shell(Shell { command }), None)
}

/// What the core decides for the kind of tool; `old` is the file as it is now, for an edit.
/// `None` means that devflow has no opinion and the tool of the agent goes its own way.
fn judge(repository: &Repository, tool: &Tool<'_>, old: Option<&str>) -> Option<Decision> {
    match tool {
        Tool::Shell(shell) => Some(for_command(repository, shell)),
        Tool::Edit(edit) => match edits::decide(edit, old) {
            Decision::Allow => None,
            other => Some(other),
        },
        Tool::SubAgent | Tool::Other(_) => agent::decide_without_shell_or_edit(tool),
    }
}

/// The model, as decision record 0007 says: in the git folder, under the session, without a
/// suffix such as `[1m]`. The git hook finds it through `CLAUDE_CODE_SESSION_ID`.
fn remember_model(repository: &Repository, session: &str, model: &str) -> Result<(), String> {
    let is_name = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
    if session.len() > 128 || !session.chars().all(is_name) || session.starts_with('.') {
        return Err("the session has no name that is safe to write".to_owned());
    }
    let model = model.split('[').next().unwrap_or(model).trim();
    if model.is_empty() {
        return Err("the model has no name".to_owned());
    }
    let folder = repository
        .common_folder()
        .map_err(|error| error.to_string())?;
    let file = format!("devflow/agent/{session}");
    project_files::put(&folder, &file, &format!("{model}\n")).map_err(|error| error.to_string())
}

fn for_command(repository: &Repository, shell: &Shell<'_>) -> Decision {
    let rights = match rights::granted(repository) {
        Ok(rights) => rights,
        Err(error) => {
            return Decision::Ask(format!(
                "the rights could not be read ({error}), so it is asked."
            ));
        }
    };
    let proof = || proof_of(repository);
    let base = base_of_merge(repository, shell.command);
    let context = Context {
        rights: &rights,
        branch: repository.branch.as_deref(),
        pull_request_base: base.as_deref(),
        proof: &proof,
    };
    steps::decide(shell, &context)
}

/// The proof that a step on a task branch needs: the one that devflow wrote for exactly this
/// code. A branch that is no task branch has no such proof to ask for.
fn proof_of(repository: &Repository) -> Proof {
    let Some(branch) = repository.branch.as_deref() else {
        return Proof::Complete;
    };
    let Some((epic, task)) = task_rules::of_branch(branch) else {
        return Proof::Complete;
    };
    let missing = |why: &str| Proof::Missing(format!("the proof of {epic}-{task} {why}"));
    let head = match repository.commit_of("HEAD") {
        Ok(Some(head)) => head,
        _ => return missing("cannot be looked at: there is no commit"),
    };
    match super::proof::of_a_push(repository, &format!("refs/heads/{branch}"), &head) {
        Ok(Some(_)) => Proof::Complete,
        Ok(None) => missing(
            "is missing, is for other code, or is not committed. Run `devflow task verify` and \
             commit the proof",
        ),
        Err(error) => missing(&format!("could not be looked at ({error})")),
    }
}

/// The branch that `gh pr merge <number>` merges into, asked of GitHub only for that command.
fn base_of_merge(repository: &Repository, command: &str) -> Option<String> {
    let words: Vec<&str> = command.split_whitespace().collect();
    let at = words.windows(2).position(|pair| pair == ["pr", "merge"])?;
    let number = words[at + 2..]
        .iter()
        .find_map(|word| word.parse::<u64>().ok())?;
    github::pull_request_base(&repository.root, number).ok()
}

fn answer(decision: &Decision) -> String {
    let (word, why) = match decision {
        Decision::Allow => (
            "allow",
            "devflow: the step is within the rights that were granted.",
        ),
        Decision::Ask(why) => ("ask", why.as_str()),
        Decision::Block(why) => ("deny", why.as_str()),
    };
    format!(
        "{{\"hookSpecificOutput\":{{\"hookEventName\":\"PreToolUse\",\"permissionDecision\":\"{word}\",\"permissionDecisionReason\":\"{}\"}}}}\n",
        json::escape(why)
    )
}

/// The file that a tool of the agent changes, as the file is now and as it would be: the path
/// from the root of the project, the old text (`None` for a file that is not there yet) and the
/// new text. `Ok(None)` for a file outside the project, which is no business of devflow; `Err` is
/// the answer for a change that cannot be seen.
fn read_edit(
    repository: &Repository,
    tool: &str,
    input: Option<&Json>,
) -> Result<Option<(String, Option<String>, String)>, Decision> {
    let ask = |why: String| Decision::Ask(why);
    let key = if tool == "NotebookEdit" {
        "notebook_path"
    } else {
        "file_path"
    };
    let found = input.and_then(|input| Some((input, input.get(key)?.as_str()?)));
    let Some((input, file)) = found else {
        return Err(ask(
            "the file to change is missing in the event, so it is asked.".to_owned(),
        ));
    };
    let path = Path::new(file);
    let absolute = match path.is_absolute() {
        true => path.to_path_buf(),
        false => repository.root.join(path),
    };
    let Some(relative) = relative_to_project(repository, &absolute) else {
        return Ok(None);
    };
    let old = match fs::read_to_string(&absolute) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => {
            return Err(ask(format!(
                "{relative} could not be read ({error}), so a change of it is asked."
            )));
        }
    };
    match new_text(tool, input, old.as_deref()) {
        Ok(new) => Ok(Some((relative, old, new))),
        Err(why) => Err(ask(format!(
            "the change of {relative} cannot be seen ({why}), so it is asked."
        ))),
    }
}

/// The text of the file after the change.
fn new_text(tool: &str, input: &Json, old: Option<&str>) -> Result<String, &'static str> {
    let text = |name: &str| input.get(name).and_then(Json::as_str);
    match tool {
        "Write" => text("content").map(str::to_owned).ok_or("no content"),
        "Edit" => {
            let (from, to) = (
                text("old_string").ok_or("no old_string")?,
                text("new_string").ok_or("no new_string")?,
            );
            let all = matches!(input.get("replace_all"), Some(Json::Bool(true)));
            Ok(replace(old.unwrap_or_default(), from, to, all))
        }
        "MultiEdit" => {
            let Some(Json::Array(edits)) = input.get("edits") else {
                return Err("no edits");
            };
            let mut now = old.unwrap_or_default().to_owned();
            for edit in edits {
                let from = edit
                    .get("old_string")
                    .and_then(Json::as_str)
                    .ok_or("no old_string")?;
                let to = edit
                    .get("new_string")
                    .and_then(Json::as_str)
                    .ok_or("no new_string")?;
                let all = matches!(edit.get("replace_all"), Some(Json::Bool(true)));
                now = replace(&now, from, to, all);
            }
            Ok(now)
        }
        // A notebook is no file that devflow protects; it is not read.
        _ => Ok(old.unwrap_or_default().to_owned()),
    }
}

fn replace(text: &str, from: &str, to: &str, all: bool) -> String {
    match (from.is_empty(), all) {
        (true, _) => text.to_owned(),
        (false, true) => text.replace(from, to),
        (false, false) => text.replacen(from, to, 1),
    }
}

/// The path from the root of the project, with `/` between the folders. A path in the git folder
/// of a clone that lies elsewhere (a worktree) is written as `.git/...`.
fn relative_to_project(repository: &Repository, path: &Path) -> Option<String> {
    let resolved = resolve(path);
    let root = resolve(&repository.root);
    let inside = |base: &Path, prefix: &str| -> Option<String> {
        let rest = resolved.strip_prefix(base).ok()?;
        let names: Vec<_> = rest
            .components()
            .filter_map(|part| part.as_os_str().to_str())
            .collect();
        Some(format!("{prefix}{}", names.join("/")))
    };
    if let Some(relative) = inside(&root, "") {
        return Some(relative);
    }
    let common = repository
        .common_folder()
        .ok()
        .map(|folder| resolve(&folder))?;
    inside(&common, ".git/")
}

/// The path with `.` and `..` taken out, and the links of the part that exists followed, so that
/// two names of one file are one.
fn resolve(path: &Path) -> PathBuf {
    let mut clean = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => {
                clean.pop();
            }
            Component::CurDir => {}
            other => clean.push(other),
        }
    }
    let mut rest = Vec::new();
    let mut base = clean.as_path();
    loop {
        if let Ok(found) = fs::canonicalize(base) {
            return rest.iter().rev().fold(found, |path, name| path.join(name));
        }
        match (base.parent(), base.file_name()) {
            (Some(parent), Some(name)) => {
                rest.push(name.to_owned());
                base = parent;
            }
            _ => return clean,
        }
    }
}
