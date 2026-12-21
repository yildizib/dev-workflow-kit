//! `devflow hook pre-tool-use`: what Claude Code asks before every tool of the agent. It answers
//! in the format of Claude Code and decides as the commands do: with the functions of the core.
//! Whatever it cannot read or does not know is asked, never allowed.

use std::path::Path;

use crate::adapters::git::Repository;
use crate::adapters::{github, project_files};
use crate::cli::rights;
use crate::core::steps::{self, Context, Decision, Proof};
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
        return Some(Decision::Deny(
            "one agent works here: sub-agents and parallel agents are not used. Do the work \
             yourself, one step after the other."
                .to_owned(),
        ));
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
    if READING.contains(&tool) || EDITING.contains(&tool) {
        return None;
    }
    if tool != "Bash" {
        return ask(&format!(
            "the tool '{tool}' is not known to devflow, so it is asked."
        ));
    }
    let command = event
        .get("tool_input")
        .and_then(|input| input.get("command"))
        .and_then(Json::as_str);
    let Some(command) = command else {
        return ask("the command is missing in the event, so it is asked.");
    };
    Some(for_command(&repository, command))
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

fn for_command(repository: &Repository, command: &str) -> Decision {
    let rights = match rights::granted(repository) {
        Ok(rights) => rights,
        Err(error) => {
            return Decision::Ask(format!(
                "the rights could not be read ({error}), so it is asked."
            ));
        }
    };
    let proof = || proof_of(repository);
    let base = base_of_merge(repository, command);
    let context = Context {
        rights: &rights,
        branch: repository.branch.as_deref(),
        pull_request_base: base.as_deref(),
        proof: &proof,
    };
    steps::decide(command, &context)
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
        Decision::Deny(why) => ("deny", why.as_str()),
    };
    format!(
        "{{\"hookSpecificOutput\":{{\"hookEventName\":\"PreToolUse\",\"permissionDecision\":\"{word}\",\"permissionDecisionReason\":\"{}\"}}}}\n",
        json::escape(why)
    )
}
