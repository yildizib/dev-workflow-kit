//! The hooks of devflow in `.claude/settings.json`, and what is said about them.

use std::path::Path;

use super::documents::{Answer, DocumentError};
use crate::adapters::agent;
use crate::adapters::git::Repository;
use crate::adapters::project_files;
use crate::core::agent_hooks::{self, EVENTS, OLDEST};

/// Where Claude Code reads the settings of a project that all share.
const FILE: &str = ".claude/settings.json";

/// Writes the hooks, or with `remove` takes only its own away. Whatever else the file holds
/// stays, and a file that is not understood is left as it is.
pub fn install(dir: &Path, remove: bool) -> Answer {
    let repository = Repository::find(dir)?;
    let root = &repository.root;
    let old = project_files::text(root, FILE)?;
    let new = match (&old, remove) {
        (None, true) => {
            return Ok(Ok(format!(
                "{FILE} does not exist; nothing to take away.\n"
            )));
        }
        (Some(old), true) => agent_hooks::remove(old),
        (old, false) => agent_hooks::install(old.as_deref()),
    };
    let new = match new {
        Ok(new) => new,
        Err(why) => {
            return Ok(Err(format!(
                "{FILE} is not understood ({why}). Nothing was changed; correct it by hand, or move it away."
            )));
        }
    };
    if old.as_deref() == Some(&new) {
        let done = if remove {
            "has none of the hooks of devflow"
        } else {
            "has the hooks of devflow"
        };
        return Ok(Ok(format!("{FILE} {done} already; nothing was changed.\n")));
    }
    project_files::put(root, FILE, &new)?;
    Ok(Ok(match remove {
        true => format!("The hooks of devflow are taken out of {FILE}; the rest stays.\n"),
        false => format!(
            "The hooks of devflow are in {FILE}: {}.\n\nNext step: start a new session of Claude Code, \
             because a running one does not read new hooks; `devflow setup check` shows whether they \
             are in place.\n",
            EVENTS.map(|(event, _, _)| event).join(", ")
        ),
    }))
}

/// The hooks that are in place, or what is missing and what to do.
pub fn state(repository: &Repository) -> Result<String, DocumentError> {
    let file = project_files::text(&repository.root, FILE)?;
    Ok(match agent_hooks::missing(file.as_deref()) {
        Ok(gone) if gone.is_empty() => "in place".to_owned(),
        Ok(gone) => format!(
            "not set up for {}. `devflow setup claude` writes them; without them the rights of the agent are not enforced.",
            gone.join(", ")
        ),
        Err(why) => format!(
            "{FILE} is not understood ({why}), so the hooks cannot be told. Correct it by hand."
        ),
    })
}

/// Whether the Claude Code on this machine gives the hook the model of the agent.
pub fn version_line() -> String {
    let [a, b, c] = OLDEST;
    let Some(said) = agent::claude_version() else {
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
    let file = project_files::text(&repository.root, FILE)?;
    let in_place = matches!(agent_hooks::missing(file.as_deref()), Ok(gone) if gone.is_empty());
    Ok(match in_place {
        true => "Agent: the hooks of Claude Code are in place, so the rights are enforced there. In a tool without an adapter they are not: only the quality gates of the git hooks and of the devflow commands hold.".to_owned(),
        false => "Agent: the hooks of Claude Code are not set up, so the rights are enforced in no tool (`devflow setup claude` sets them up). Only the quality gates of the git hooks and of the devflow commands hold.".to_owned(),
    })
}
