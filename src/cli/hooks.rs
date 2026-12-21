//! What the developer is told about the git hooks.

use std::io;

use crate::adapters::git::{GitError, Repository};
use crate::adapters::hooks::{Gap, Hooks};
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
    let gaps = match hooks.gaps() {
        Ok(gaps) if gaps.is_empty() => return "switched on".to_owned(),
        Ok(gaps) => gaps,
        Err(error) => return format!("switched off: they could not be read: {error}"),
    };
    let named = |kind: Gap| -> Vec<&'static str> {
        let of_kind = gaps.iter().filter(|(_, gap)| *gap == kind);
        of_kind.map(|(name, _)| *name).collect()
    };
    let used = hooks.used.strip_prefix(&repository.root);
    let used = used.unwrap_or(&hooks.used).display();
    let all: Vec<_> = gaps.iter().map(|(name, _)| *name).collect();
    let mut text = format!("switched off for {}.", all.join(", "));
    // The hooks that the developer has to call devflow from.
    let mut to_call = all;
    if hooks.is_elsewhere() {
        text += &format!(
            " The setting core.hooksPath sends git to {used}, so it does not see the hooks of \
             devflow. Take the setting away, or call devflow from the hooks there."
        );
    } else {
        to_call = named(Gap::Own);
        let (absent, loose) = (named(Gap::Absent), named(Gap::NotExecutable));
        if !absent.is_empty() && hooks.is_linked() {
            text += &format!(
                " {used} is a link, and devflow writes nothing through it ({}).",
                absent.join(", ")
            );
            to_call.extend(absent);
        } else if !absent.is_empty() {
            text += &format!(
                " {} not there yet. Run `devflow status`, which tries to write {}.",
                are(&absent),
                if absent.len() == 1 { "it" } else { "them" }
            );
        }
        let own = named(Gap::Own);
        if !own.is_empty() {
            text += &format!(
                " devflow does not change hooks in {used} that it did not write ({}).",
                own.join(", ")
            );
        }
        if !loose.is_empty() {
            let paths: Vec<_> = loose.iter().map(|name| format!("{used}/{name}")).collect();
            text += &format!(
                " {} not executable, so git skips {}. Run `chmod +x {}`.",
                are(&loose),
                if loose.len() == 1 { "it" } else { "them" },
                paths.join(" ")
            );
        }
    }
    if to_call.is_empty() {
        return text;
    }
    text += " A shell script calls devflow with these lines at its top:";
    for name in to_call {
        text += &format!("\n    # {name}");
        for line in kit::call(name).lines() {
            text += &format!("\n    {line}");
        }
    }
    text
}

/// `pre-commit is` or `pre-commit, pre-push are`.
fn are(names: &[&str]) -> String {
    let verb = if names.len() == 1 { "is" } else { "are" };
    format!("{} {verb}", names.join(", "))
}
