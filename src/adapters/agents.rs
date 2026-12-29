//! The agent tools that devflow knows: one adapter for each, found by name (decision record 0009).
//! A tool that fills the contract of `core::adapter` is added here with one line.

pub mod claude;
pub mod codex;
pub mod json_hooks;
pub mod opencode;

use crate::adapters::git::Repository;
use crate::adapters::project_files;
use crate::core::adapter::{self, Adapter, Protected, Who};

/// Every adapter, in the order in which they are named in a message.
fn all_adapters() -> [&'static dyn Adapter; 3] {
    [&claude::Claude, &codex::Codex, &opencode::OpenCode]
}

/// Every adapter, in the order in which they are named in a message.
pub fn all() -> Vec<&'static dyn Adapter> {
    all_adapters().to_vec()
}

/// The names of the adapters, as `devflow setup <name>` takes them.
pub fn names() -> Vec<&'static str> {
    all_adapters()
        .iter()
        .map(|adapter| adapter.name())
        .collect()
}

/// The adapter whose events `devflow hook` reads: the one that the hook of the tool names as its
/// last word, and Claude Code when it names none (the hooks of before).
pub fn of_hook(name: Option<&std::ffi::OsString>) -> Result<&'static dyn Adapter, String> {
    match name {
        Some(name) => find(&name.to_string_lossy()),
        None => find("claude"),
    }
}

/// The adapter with this name. A name that is not known is refused with the names that are.
pub fn find(name: &str) -> Result<&'static dyn Adapter, String> {
    let adapters = all_adapters();
    adapters
        .into_iter()
        .find(|adapter| adapter.name() == name)
        .ok_or_else(|| {
            let names: Vec<&str> = all_adapters()
                .iter()
                .map(|adapter| adapter.name())
                .collect();
            format!(
                "'{name}' is not an agent that devflow knows; the agents are: {}.",
                names.join(", ")
            )
        })
}

/// Whether the mark of any adapter is on this command, in the environment of devflow.
pub fn is_marked() -> bool {
    adapter::is_marked(&all_adapters(), &|name| {
        std::env::var_os(name).is_some_and(|value| !value.is_empty())
    })
}

/// The model, as decision record 0007 says: in the git folder, under the session, without a
/// suffix such as `[1m]`. The git hook finds it through the variable of the session of the tool.
pub fn remember_model(repository: &Repository, who: &Who) -> Result<(), String> {
    let Who { session, model } = who;
    if !is_safe_session(session) {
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

/// The model that the hook of the tool recorded for the session of the commit that is made, or
/// `None` when no tool names a session, or nothing was recorded for it.
pub fn recorded_model(repository: &Repository) -> Option<String> {
    let session = all_adapters().iter().find_map(|adapter| {
        let name = adapter.session_variable()?;
        std::env::var(name).ok().filter(|value| !value.is_empty())
    })?;
    if !is_safe_session(&session) {
        return None;
    }
    let folder = repository.common_folder().ok()?;
    let text = std::fs::read_to_string(folder.join(format!("devflow/agent/{session}"))).ok()?;
    let model = text.trim();
    (!model.is_empty()).then(|| model.to_owned())
}

fn is_safe_session(session: &str) -> bool {
    let is_name = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
    session.len() <= 128 && session.chars().all(is_name) && !session.starts_with('.')
}

/// The files of one machine that every tool names, each once, in the order of the adapters.
pub fn ignored_files() -> Vec<&'static str> {
    let mut all: Vec<&'static str> = Vec::new();
    for file in all_adapters()
        .iter()
        .flat_map(|adapter| adapter.ignored_files())
    {
        if !all.contains(file) {
            all.push(file);
        }
    }
    all
}

/// The guide files of the tools that have one of their own, each once.
pub fn guide_files() -> Vec<&'static str> {
    let mut all: Vec<&'static str> = Vec::new();
    for file in all_adapters()
        .iter()
        .filter_map(|adapter| adapter.guide_file())
    {
        if !all.contains(&file) {
            all.push(file);
        }
    }
    all
}

/// The protected files of every adapter together: the hooks of one tool cannot be switched off
/// from another.
pub fn protected_files() -> Vec<Protected> {
    adapter::protected_files(&all_adapters())
}

#[cfg(test)]
mod tests {
    #[test]
    fn e24_t02_c1_every_adapter_names_the_files_of_its_tool_and_the_kit_names_none() {
        let kit = crate::core::kit::gitignore(&[]);
        for adapter in super::all() {
            assert!(!adapter.ignored_files().is_empty(), "{}", adapter.name());
            for file in adapter.ignored_files() {
                assert!(!kit.contains(file), "{file} stands in the kit");
            }
        }
    }

    #[test]
    fn e24_t02_c2_the_block_of_the_adapters_is_the_one_that_the_kit_had() {
        let block = crate::core::kit::gitignore(&super::ignored_files());
        let section = "# Agent tools: the files of one machine\n.claude/settings.local.json\n.claude/worktrees/\nCLAUDE.local.md\n.codex/log/\n.codex/auth.json\n.opencode/node_modules/\n.opencode/*.lock\n\n# Build output\n";
        assert!(block.contains(section), "{block}");
        assert!(block.starts_with("# devflow:start"), "{block}");
        assert!(block.trim_end().ends_with("# devflow:end"), "{block}");
        assert_eq!(block.matches("# Agent tools").count(), 1);
    }

    #[test]
    fn e16_t05_c4_the_guides_of_a_new_project_come_from_the_registry() {
        let guides = super::guide_files();
        assert_eq!(guides, ["CLAUDE.md"]);
        let written = crate::core::kit::new_project(&guides, &[], None);
        let paths: Vec<&str> = written.iter().map(|file| file.path).collect();
        assert!(paths.contains(&"CLAUDE.md"), "{paths:?}");
        // With no tool in the registry, no guide of a tool is written.
        let none = crate::core::kit::new_project(&[], &[], None);
        assert!(none.iter().all(|file| file.path != "CLAUDE.md"));
    }

    #[test]
    fn e16_t05_c2_every_adapter_of_the_registry_can_be_checked() {
        for adapter in super::all() {
            assert!(!adapter.display_name().is_empty());
            assert!(adapter.missing_hooks(None).is_ok());
            assert!(!adapter.hook_events().is_empty());
        }
        assert_eq!(super::names(), ["claude", "codex", "opencode"]);
    }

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
        assert!(
            why.contains("the agents are: claude, codex, opencode."),
            "{why}"
        );
    }

    #[test]
    fn e16_t02_c4_the_protected_files_that_the_core_uses_come_from_the_registry() {
        let paths: Vec<&str> = protected_files().iter().map(|file| file.path).collect();
        assert!(paths.contains(&".claude/settings.json"), "{paths:?}");
    }
}
