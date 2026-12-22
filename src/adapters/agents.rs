//! The agent tools that devflow knows: one adapter for each, found by name (decision record 0009).
//! A tool that fills the contract of `core::adapter` is added here with one line.

mod claude;

use crate::core::adapter::{self, Adapter, Protected};

/// Every adapter, in the order in which they are named in a message.
fn all() -> [&'static dyn Adapter; 1] {
    [&claude::Claude]
}

/// The adapter with this name. A name that is not known is refused with the names that are.
pub fn find(name: &str) -> Result<&'static dyn Adapter, String> {
    let adapters = all();
    adapters
        .into_iter()
        .find(|adapter| adapter.name() == name)
        .ok_or_else(|| {
            let names: Vec<&str> = all().iter().map(|adapter| adapter.name()).collect();
            format!(
                "'{name}' is not an agent that devflow knows; the agents are: {}.",
                names.join(", ")
            )
        })
}

/// Whether the mark of any adapter is on this command, in the environment of devflow.
pub fn is_marked() -> bool {
    adapter::is_marked(&all(), &|name| {
        std::env::var_os(name).is_some_and(|value| !value.is_empty())
    })
}

/// The protected files of every adapter together: the hooks of one tool cannot be switched off
/// from another.
pub fn protected_files() -> Vec<Protected> {
    adapter::protected_files(&all())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e16_t02_c2_the_registry_lists_the_adapters_by_name() {
        let adapter = find("claude").map(|adapter| adapter.name());
        assert_eq!(adapter, Ok("claude"));
    }

    #[test]
    fn e16_t02_c2_a_name_that_is_not_in_the_registry_is_refused_with_the_names_that_exist() {
        let Err(why) = find("nothing").map(|adapter| adapter.name()) else {
            unreachable!("an unknown agent is refused");
        };
        assert!(why.contains("'nothing'"), "{why}");
        assert!(why.contains("the agents are: claude."), "{why}");
    }

    #[test]
    fn e16_t02_c4_the_protected_files_that_the_core_uses_come_from_the_registry() {
        let paths: Vec<&str> = protected_files().iter().map(|file| file.path).collect();
        assert!(paths.contains(&".claude/settings.json"), "{paths:?}");
    }
}
