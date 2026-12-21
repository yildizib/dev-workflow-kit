//! `devflow rights`: what the developer lets the agent do without asking.

use std::path::Path;

use super::documents::Answer;
use crate::adapters::git::Repository;
use crate::adapters::{agent, project_files, terminal};
use crate::core::rights::{ALWAYS_BLOCKED, ALWAYS_THE_DEVELOPER, Group, Named, Right, Rights};

/// Inside the git folder of the clone: not committed, no dirty working tree, and no travel to
/// another machine by accident.
const FILE: &str = "devflow/rights";

/// The rights that are granted in this clone. A file that is not there grants nothing.
pub fn granted(repository: &Repository) -> Result<Rights, super::documents::DocumentError> {
    let folder = repository.common_folder()?;
    Ok(
        project_files::text(&folder, FILE)?
            .map_or_else(Rights::default, |text| Rights::read(&text)),
    )
}

/// Shows every right and what no right opens. Anybody may look.
pub fn show(dir: &Path) -> Answer {
    let repository = Repository::find(dir)?;
    let rights = granted(&repository)?;
    let mut text = "Rights of the agent in this clone:\n".to_owned();
    for group in Group::ALL {
        text += &format!("\n  {}\n", group.name());
        for right in Right::ALL
            .into_iter()
            .filter(|right| right.group() == group)
        {
            let state = if rights.has(right) {
                "granted"
            } else {
                "not granted"
            };
            text += &format!("    {:<8} {state}\n", right.action());
        }
    }
    text += "\nAlways the developer's, whatever is granted:\n";
    for item in ALWAYS_THE_DEVELOPER {
        text += &format!("  {item}\n");
    }
    text += "\nAlways blocked, also for the developer's grant:\n";
    for item in ALWAYS_BLOCKED {
        text += &format!("  {item}\n");
    }
    text += "\nNext step: `devflow rights grant <group>` or `devflow rights grant <group>:<right>` \
             in a terminal of your own; `devflow rights revoke` takes it back.\n";
    Ok(Ok(text))
}

/// Grants or revokes. Only the developer does it: in a terminal that asks, never by a command
/// of the agent.
pub fn change(dir: &Path, is_grant: bool, word: &str) -> Answer {
    let named: Named = match word.parse() {
        Ok(named) => named,
        Err(message) => return Ok(Err(message)),
    };
    let verb = if is_grant { "grant" } else { "revoke" };
    if agent::is_running() || !terminal::is_interactive() {
        return Ok(Err(format!(
            "only the developer can {verb} a right, and asks it in a terminal of their own: run \
             `devflow rights {verb} {word}` there. Nothing was changed."
        )));
    }
    let repository = Repository::find(dir)?;
    let mut rights = granted(&repository)?;
    let names: Vec<_> = named.rights().iter().map(ToString::to_string).collect();
    let question = format!("{} {}? Type yes or no: ", capital(verb), names.join(", "));
    if terminal::ask(&question)? != "yes" {
        return Ok(Err(
            "it was not answered with yes. Nothing was changed.".to_owned()
        ));
    }
    match is_grant {
        true => rights.grant(named),
        false => rights.revoke(named),
    }
    let folder = repository.common_folder()?;
    project_files::put(&folder, FILE, &rights.write())?;
    let word = if is_grant { "granted" } else { "revoked" };
    Ok(Ok(format!(
        "{} {word}.\n\nNext step: `devflow rights show` shows all of them.\n",
        names.join(", ")
    )))
}

fn capital(word: &str) -> String {
    let mut letters = word.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().collect::<String>() + letters.as_str())
        .unwrap_or_default()
}
