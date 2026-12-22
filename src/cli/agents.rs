//! The hooks of devflow in the file of an agent tool, and what is said about them. What is
//! specific to a tool is asked of its adapter.

use std::path::Path;

use super::documents::{Answer, DocumentError};
use crate::adapters::agents;
use crate::adapters::git::Repository;
use crate::adapters::project_files;
use crate::core::adapter::Adapter;

/// Writes the hooks of the tool `name`, or with `remove` takes only its own away. Whatever else
/// the file holds stays, and a file that is not understood is left as it is.
pub fn install(dir: &Path, name: &str, remove: bool) -> Answer {
    let adapter = match agents::find(name) {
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
    if remove && new.is_empty() {
        project_files::remove(root, file)?;
    } else {
        project_files::put(root, file, &new)?;
    }
    Ok(Ok(match remove {
        true => format!("The hooks of devflow are taken out of {file}; the rest stays.\n"),
        false => format!(
            "The hooks of devflow are in {file}: {}.\n\nNext step: start a new session of {}, \
             because a running one does not read new hooks; `devflow setup check` shows whether they \
             are in place.\n",
            adapter.hook_events().join(", "),
            adapter.display_name()
        ),
    }))
}

/// The hooks of the tool that are in place, or what is missing and what to do.
pub fn state(repository: &Repository, adapter: &dyn Adapter) -> Result<String, DocumentError> {
    let path = adapter.hooks_file();
    let text = project_files::text(&repository.root, path)?;
    Ok(match adapter.missing_hooks(text.as_deref()) {
        Ok(gone) if gone.is_empty() => "in place".to_owned(),
        Ok(gone) => format!(
            "not set up for {}. `devflow setup {}` writes them; without them the rights of the agent are not enforced.",
            gone.join(", "),
            adapter.name()
        ),
        Err(why) => format!(
            "{path} is not understood ({why}), so the hooks cannot be told. Correct it by hand."
        ),
    })
}

/// The adapters whose hooks are in place in this project, and those whose are not.
type Split = (Vec<&'static dyn Adapter>, Vec<&'static dyn Adapter>);

fn by_hooks(repository: &Repository) -> Result<Split, project_files::FileError> {
    let (mut set_up, mut not) = (Vec::new(), Vec::new());
    for adapter in agents::all() {
        let text = project_files::text(&repository.root, adapter.hooks_file())?;
        match adapter.missing_hooks(text.as_deref()) {
            Ok(gone) if gone.is_empty() => set_up.push(adapter),
            _ => not.push(adapter),
        }
    }
    Ok((set_up, not))
}

/// `A`, `A and B`, `A, B and C`; with `or` for the word between the last two.
fn listed(names: &[&str], word: &str) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [first @ .., last] => format!("{} {word} {last}", first.join(", ")),
    }
}

/// What `devflow status` says of the enforcement of the rights.
pub fn enforcement(repository: &Repository) -> Result<String, project_files::FileError> {
    let (set_up, not) = by_hooks(repository)?;
    let names = |list: &[&dyn Adapter]| -> Vec<&'static str> {
        list.iter().map(|adapter| adapter.display_name()).collect()
    };
    let (set_up_names, not_names) = (names(&set_up), names(&not));
    let setups: Vec<String> = not
        .iter()
        .map(|adapter| format!("`devflow setup {}`", adapter.name()))
        .collect();
    let setups: Vec<&str> = setups.iter().map(String::as_str).collect();
    let notes: String = set_up
        .iter()
        .filter_map(|adapter| Some((adapter.display_name(), adapter.hooks_note()?)))
        .map(|(name, note)| format!("\n  {name}: {note}."))
        .collect();
    let gates = "only the quality gates of the git hooks and of the devflow commands hold.";
    let text = match (set_up.is_empty(), not.is_empty()) {
        (true, _) => format!(
            "Agent: the hooks of {} are not set up, so the rights are enforced in no tool ({} sets them up). Only the quality gates of the git hooks and of the devflow commands hold.",
            listed(&not_names, "and"),
            listed(&setups, "or")
        ),
        (false, true) => format!(
            "Agent: the hooks of {} are in place, so the rights are enforced there. In a tool without an adapter they are not: {gates}",
            listed(&set_up_names, "and")
        ),
        (false, false) => format!(
            "Agent: the hooks of {} are in place, so the rights are enforced there; those of {} are not set up ({} sets them up), and in a tool without an adapter the rights are not enforced either: {gates}",
            listed(&set_up_names, "and"),
            listed(&not_names, "and"),
            listed(&setups, "or")
        ),
    };
    Ok(format!("{text}{notes}"))
}
