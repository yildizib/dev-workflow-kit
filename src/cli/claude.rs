//! The hooks of devflow in `.claude/settings.json`, and what is said about them.

use std::path::Path;

use super::documents::{Answer, DocumentError};
use crate::adapters::agents;
use crate::adapters::agents::claude::hooks::{self as agent_hooks, EVENTS, OLDEST};
use crate::adapters::git::Repository;
use crate::adapters::project_files;

/// The name of the adapter in the registry.
const NAME: &str = "claude";

/// Where the adapter keeps the hooks, or why it cannot be found.
fn hooks_file() -> Result<&'static str, String> {
    agents::find(NAME).map(|adapter| adapter.hooks_file())
}

/// Writes the hooks, or with `remove` takes only its own away. Whatever else the file holds
/// stays, and a file that is not understood is left as it is.
pub fn install(dir: &Path, remove: bool) -> Answer {
    let adapter = match agents::find(NAME) {
        Ok(adapter) => adapter,
        Err(why) => return Ok(Err(why)),
    };
    let file = adapter.hooks_file();
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    let old = project_files::text(root, file)?;
    let new = match (&old, remove) {
        (None, true) => {
            return Ok(Ok(format!(
                "{file} does not exist; nothing to take away.\n"
            )));
        }
        (Some(old), true) => adapter.remove_hooks(old),
        (old, false) => adapter.add_hooks(old.as_deref()),
    };
    let new = match new {
        Ok(new) => new,
        Err(why) => {
            return Ok(Err(format!(
                "{file} is not understood ({why}). Nothing was changed; correct it by hand, or move it away."
            )));
        }
    };
    if old.as_deref() == Some(&new) {
        let done = if remove {
            "has none of the hooks of devflow"
        } else {
            "has the hooks of devflow"
        };
        return Ok(Ok(format!("{file} {done} already; nothing was changed.\n")));
    }
    project_files::put(root, file, &new)?;
    Ok(Ok(match remove {
        true => format!("The hooks of devflow are taken out of {file}; the rest stays.\n"),
        false => format!(
            "The hooks of devflow are in {file}: {}.\n\nNext step: start a new session of Claude Code, \
             because a running one does not read new hooks; `devflow setup check` shows whether they \
             are in place.\n",
            EVENTS.map(|(event, _, _)| event).join(", ")
        ),
    }))
}

/// The hooks that are in place, or what is missing and what to do.
pub fn state(repository: &Repository) -> Result<String, DocumentError> {
    let path = match hooks_file() {
        Ok(path) => path,
        Err(why) => return Ok(why),
    };
    let text = project_files::text(&repository.root, path)?;
    Ok(match agent_hooks::missing(text.as_deref()) {
        Ok(gone) if gone.is_empty() => "in place".to_owned(),
        Ok(gone) => format!(
            "not set up for {}. `devflow setup claude` writes them; without them the rights of the agent are not enforced.",
            gone.join(", ")
        ),
        Err(why) => format!(
            "{path} is not understood ({why}), so the hooks cannot be told. Correct it by hand."
        ),
    })
}

/// Whether the Claude Code on this machine gives the hook the model of the agent.
pub fn version_line() -> String {
    let [a, b, c] = OLDEST;
    let Some(said) = agents::claude::version() else {
        return format!(
            "not found, so its version is not checked; the hooks need {a}.{b}.{c} or later"
        );
    };
    match agent_hooks::version_of(&said) {
        Some(found) if found >= OLDEST => {
            format!(
                "{}.{}.{} is {a}.{b}.{c} or later",
                found[0], found[1], found[2]
            )
        }
        Some(found) => format!(
            "{}.{}.{} is older than {a}.{b}.{c}: the hook does not get the model of the agent. Update Claude Code.",
            found[0], found[1], found[2]
        ),
        None => format!("it answered '{}', which is no version", said.trim()),
    }
}

/// What `devflow status` says of the enforcement of the rights.
pub fn enforcement(repository: &Repository) -> Result<String, project_files::FileError> {
    let text = match hooks_file() {
        Ok(path) => project_files::text(&repository.root, path)?,
        Err(_) => None,
    };
    let in_place = matches!(agent_hooks::missing(text.as_deref()), Ok(gone) if gone.is_empty());
    Ok(match in_place {
        true => "Agent: the hooks of Claude Code are in place, so the rights are enforced there. In a tool without an adapter they are not: only the quality gates of the git hooks and of the devflow commands hold.".to_owned(),
        false => "Agent: the hooks of Claude Code are not set up, so the rights are enforced in no tool (`devflow setup claude` sets them up). Only the quality gates of the git hooks and of the devflow commands hold.".to_owned(),
    })
}
