//! What the developer is told about the git hooks.

use std::io;

use crate::adapters::git::{GitError, Repository};
use crate::adapters::hooks::Hooks;
use crate::core::kit;

/// Switches the hooks on and says how it went. The project works without them too, so nothing
/// here is an error.
pub fn switch_on(repository: &Repository) -> Result<String, GitError> {
    let hooks = Hooks::of(repository)?;
    Ok(match hooks.switch_on() {
        Ok(()) => describe(repository, &hooks),
        Err(error) => not_written(&error),
    })
}

/// Writes what is missing and is silent about hooks that belong to the project.
pub fn keep_on(repository: &Repository) -> Result<Option<String>, GitError> {
    let result = Hooks::of(repository)?.switch_on();
    Ok(result.err().map(|error| not_written(&error)))
}

pub fn state(repository: &Repository) -> Result<String, GitError> {
    Ok(describe(repository, &Hooks::of(repository)?))
}

fn not_written(error: &io::Error) -> String {
    format!(
        "switched off: they could not be written: {error}. No commit and no push is checked. \
         The next devflow command tries again."
    )
}

fn describe(repository: &Repository, hooks: &Hooks) -> String {
    let missing = match hooks.missing() {
        Ok(missing) if missing.is_empty() => return "switched on".to_owned(),
        Ok(missing) => missing,
        Err(error) => return format!("switched off: they could not be read: {error}"),
    };
    let used = hooks.used.strip_prefix(&repository.root);
    let used = used.unwrap_or(&hooks.used).display();
    let mut text = format!("switched off for {}. ", missing.join(", "));
    if hooks.is_elsewhere() {
        text += &format!(
            "The setting core.hooksPath sends git to {used}, so it does not see the hooks of \
             devflow. Take the setting away, or call devflow from the hooks there."
        );
    } else {
        text += &format!("devflow does not change hooks in {used} that it did not write.");
    }
    text += " A shell script calls devflow with these lines at its top:";
    for name in missing {
        text += &format!("\n    # {name}");
        for line in kit::call(name).lines() {
            text += &format!("\n    {line}");
        }
    }
    text
}
