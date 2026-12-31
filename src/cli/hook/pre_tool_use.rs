//! `devflow hook pre-tool-use`: what the tool of the agent asks before every tool it uses. The
//! adapter of the tool reads the event and writes the answer; this decides as the commands do,
//! with the functions of the core. Whatever it cannot read or does not know is asked, never
//! allowed.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Component, Path, PathBuf};

use crate::adapters::git::Repository;
use crate::adapters::{agents, approvals, forges, project_files};
use crate::cli::rights;
use crate::core::adapter::{self, Adapter, Change, Protected, Request};
use crate::core::agent::{self, Decision, Edit, Shell, Tool};
use crate::core::edits;
use crate::core::forge::PullEnds;
use crate::core::steps::{self, Context, Proof};
use crate::core::tasks as task_rules;

/// The answer for the event in `input`. An empty text means that devflow has no opinion, and
/// the tool of the agent goes its own way.
pub fn pre_tool_use(adapter: &dyn Adapter, dir: &Path, input: &str) -> String {
    match decide(adapter, dir, input) {
        Some(decision) => adapter.decision_text(&adapter::without_ask(decision, adapter.can_ask())),
        None => String::new(),
    }
}

fn ask(why: &str) -> Option<Decision> {
    Some(Decision::Ask(why.to_owned()))
}

fn decide(adapter: &dyn Adapter, dir: &Path, input: &str) -> Option<Decision> {
    let event = match adapter.read(input) {
        Ok(event) => event,
        Err(why) => {
            return ask(&format!(
                "devflow could not read the event ({why}), so nothing is allowed."
            ));
        }
    };
    let Some(request) = event.request else {
        return ask("the event names no tool, so nothing is allowed.");
    };
    if request == Request::SubAgent {
        return agent::decide_without_shell_or_edit(&Tool::SubAgent);
    }
    let Some(who) = event.who else {
        return ask(
            "the event names no session or no model, so the commits of the agent cannot be \
             tagged. `devflow setup check` says whether the hooks of devflow are set up.",
        );
    };
    let can_ask = adapter.can_ask();
    let folder = event.folder.as_deref().map_or(dir, Path::new);
    let repository = match Repository::find(folder) {
        Ok(repository) => repository,
        Err(why) => {
            return ask(&format!(
                "the project could not be found ({why}), so nothing is allowed."
            ));
        }
    };
    if let Err(why) = agents::remember_model(&repository, &who) {
        return ask(&format!(
            "the model could not be written down ({why}), so nothing is allowed."
        ));
    }
    match request {
        Request::Edit { path, change } => {
            decide_edit(&repository, can_ask, path.as_deref(), change)
        }
        Request::Edits(list) => strictest(
            list.into_iter()
                .map(|(path, change)| decide_edit(&repository, can_ask, path.as_deref(), change)),
        ),
        Request::Harmless | Request::SubAgent => None,
        Request::Other(name) => judge(&repository, can_ask, &Tool::Other(&name), None),
        Request::Shell(None) => ask("the command is missing in the event, so it is asked."),
        Request::Shell(Some(command)) => judge(
            &repository,
            can_ask,
            &Tool::Shell(Shell { command: &command }),
            None,
        ),
    }
}

/// What the core decides for one file that the hand of the agent changes.
fn decide_edit(
    repository: &Repository,
    can_ask: bool,
    path: Option<&str>,
    change: Result<Change, &'static str>,
) -> Option<Decision> {
    let (file, old, new) = match read_edit(repository, path, change) {
        Ok(Some(edit)) => edit,
        Ok(None) => return None,
        Err(decision) => return Some(decision),
    };
    let edit = Edit {
        file: &file,
        new_content: &new,
    };
    judge(repository, can_ask, &Tool::Edit(edit), old.as_deref())
}

/// The strictest of several answers: a block, then an ask, then no opinion. A change that names
/// no file is asked.
fn strictest(decisions: impl Iterator<Item = Option<Decision>>) -> Option<Decision> {
    let mut found: Option<Option<Decision>> = None;
    for decision in decisions {
        let weight = |one: &Option<Decision>| match one {
            Some(Decision::Block(_)) => 2,
            Some(_) => 1,
            None => 0,
        };
        found = Some(match found {
            Some(before) if weight(&before) >= weight(&decision) => before,
            _ => decision,
        });
    }
    found.unwrap_or_else(|| ask("the change names no file, so it is asked."))
}

/// What the core decides for the kind of tool; `old` is the file as it is now, for an edit.
/// `None` means that devflow has no opinion and the tool of the agent goes its own way.
fn judge(
    repository: &Repository,
    can_ask: bool,
    tool: &Tool<'_>,
    old: Option<&str>,
) -> Option<Decision> {
    let protected = agents::protected_files();
    match tool {
        Tool::Shell(shell) => Some(for_command(repository, can_ask, shell, &protected)),
        Tool::Edit(edit) => match edits::decide(edit, old, &protected) {
            Decision::Allow => None,
            other => Some(other),
        },
        Tool::SubAgent | Tool::Other(_) => agent::decide_without_shell_or_edit(tool),
    }
}

fn for_command(
    repository: &Repository,
    can_ask: bool,
    shell: &Shell<'_>,
    protected: &[Protected],
) -> Decision {
    let rights = match rights::granted(repository) {
        Ok(rights) => rights,
        Err(error) => {
            return Decision::Ask(format!(
                "the rights could not be read ({error}), so it is asked."
            ));
        }
    };
    let proof = || proof_of(repository);
    let ends = ends_of_merge(repository, shell.command);
    let hosts = forges::programs();
    let (checks, run, unreadable) = lifted_by_the_configuration(repository);
    let context = Context {
        rights: &rights,
        branch: repository.branch.as_deref(),
        pull_request_base: ends.as_ref().map(|ends| ends.base.as_str()),
        pull_request_head: ends.as_ref().map(|ends| ends.head.as_str()),
        proof: &proof,
        protected,
        hosts: &hosts,
        checks: &checks,
        run: &run,
        unreadable: unreadable.as_deref(),
    };
    let decision = steps::decide(shell, &context);
    mark_the_approval(repository, can_ask, shell, decision)
}

/// A command that records an approval of the developer works for the agent only with a mark that
/// this hook leaves when it asks. A tool that cannot ask leaves none. A command that stopped half
/// way (the review of the secrets of its commit) is not asked again while its documents stay.
fn mark_the_approval(
    repository: &Repository,
    can_ask: bool,
    shell: &Shell<'_>,
    decision: Decision,
) -> Decision {
    let Decision::Ask(why) = &decision else {
        return decision;
    };
    let (commands, alone) = steps::approval_commands(shell.command);
    let Some(first) = commands.first() else {
        return decision;
    };
    if !can_ask {
        return Decision::Block(format!(
            "`devflow {}` records an approval that only the developer gives, and this tool cannot \
             ask them. The developer runs the command in a terminal of their own.",
            first.join(" ")
        ));
    }
    let marked = || -> io::Result<bool> {
        for words in &commands {
            let key = approvals::key(repository, words)?;
            if alone && approvals::is_started(repository, &key)? {
                return Ok(true);
            }
            approvals::leave_pending(repository, &key)?;
        }
        Ok(false)
    };
    match marked() {
        Ok(true) => Decision::Allow,
        Ok(false) => decision,
        Err(error) => Decision::Ask(format!(
            "{why} The mark of the question could not be written ({error}), so the command will \
             be refused; the developer runs it in a terminal of their own."
        )),
    }
}

/// The check commands and the entries of `run:` of the project that the command runs in, and
/// the error of a configuration that cannot be read. Such a configuration lifts nothing, so the
/// lists are empty.
fn lifted_by_the_configuration(
    repository: &Repository,
) -> (Vec<String>, Vec<String>, Option<String>) {
    match project_files::config(&repository.root) {
        Ok(Some(config)) => (config.commands.into_values().collect(), config.run, None),
        Ok(None) => (Vec::new(), Vec::new(), None),
        Err(error) => (Vec::new(), Vec::new(), Some(error.to_string())),
    }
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

/// The branches that a command to merge a pull request merges into and comes from, asked of the
/// host only for that command.
fn ends_of_merge(repository: &Repository, command: &str) -> Option<PullEnds> {
    // Parts of the line end at `;`, `&`, `|`, a new line and brackets. Only one merge, with one
    // number behind it, has ends that can be told; with more, they are unknown, so it is asked.
    let parts: Vec<Vec<&str>> = command
        .split([';', '&', '|', '\n', '(', ')', '`'])
        .map(|part| part.split_whitespace().collect())
        .collect();
    let mut merges = parts
        .iter()
        .flat_map(|words| {
            words
                .windows(2)
                .enumerate()
                .map(move |(at, pair)| (words, at, pair))
        })
        .filter(|(_, _, pair)| *pair == ["pr", "merge"]);
    let (words, at, _) = merges.next()?;
    if merges.next().is_some() {
        return None;
    }
    let mut numbers = words[at + 2..]
        .iter()
        .filter_map(|word| word.parse::<u64>().ok());
    let number = numbers.next()?;
    if numbers.next().is_some() {
        return None;
    }
    let config = project_files::config(&repository.root)
        .ok()
        .flatten()
        .unwrap_or_default();
    forges::of(&config.trackers)
        .pull_request_ends(&repository.root, number)
        .ok()
}

/// The file that a tool of the agent changes, as the file is now and as it would be: the path
/// from the root of the project, the old text (`None` for a file that is not there yet) and the
/// new text. `Ok(None)` for a file outside the project, which is no business of devflow; `Err` is
/// the answer for a change that cannot be seen.
fn read_edit(
    repository: &Repository,
    path: Option<&str>,
    change: Result<Change, &'static str>,
) -> Result<Option<(String, Option<String>, String)>, Decision> {
    let ask = |why: String| Decision::Ask(why);
    let Some(file) = path else {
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
    match change {
        Ok(change) => {
            let new = change.apply(old.as_deref());
            Ok(Some((relative, old, new)))
        }
        Err(why) => Err(ask(format!(
            "the change of {relative} cannot be seen ({why}), so it is asked."
        ))),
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
