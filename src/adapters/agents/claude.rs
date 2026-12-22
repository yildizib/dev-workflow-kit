//! Claude Code, the first adapter. What is specific to it and does not need a file lies here:
//! its tool names, the files it protects and the hooks that it reads.

use crate::core::adapter::{Adapter, Kind, Protected};
use crate::core::agent_hooks;

pub struct Claude;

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

/// Tools that change a file.
const EDITING: [&str; 4] = ["Edit", "Write", "MultiEdit", "NotebookEdit"];

/// Tools that start another agent.
const SUB_AGENTS: [&str; 2] = ["Task", "Agent"];

const HOOKS_FILE: &str = ".claude/settings.json";

const PROTECTED: [Protected; 3] = [
    Protected {
        path: HOOKS_FILE,
        what: "where the hooks of the agent are",
        from_anywhere: true,
    },
    Protected {
        path: ".claude/settings.local.json",
        what: "where the hooks of the agent are",
        from_anywhere: true,
    },
    Protected {
        path: "CLAUDE.md",
        what: "part of the kit",
        from_anywhere: false,
    },
];

impl Adapter for Claude {
    fn name(&self) -> &'static str {
        "claude"
    }

    fn can_ask(&self) -> bool {
        true
    }

    fn kind_of(&self, tool: &str) -> Kind {
        match tool {
            "Bash" => Kind::Shell,
            _ if EDITING.contains(&tool) => Kind::Edit,
            _ if SUB_AGENTS.contains(&tool) => Kind::SubAgent,
            _ if READING.contains(&tool) => Kind::Harmless,
            _ => Kind::Unknown,
        }
    }

    fn protected_files(&self) -> &'static [Protected] {
        &PROTECTED
    }

    fn guide_file(&self) -> Option<&'static str> {
        Some("CLAUDE.md")
    }

    fn hooks_file(&self) -> &'static str {
        HOOKS_FILE
    }

    fn add_hooks(&self, file: Option<&str>) -> Result<String, String> {
        agent_hooks::install(file)
    }

    fn remove_hooks(&self, file: &str) -> Result<String, String> {
        agent_hooks::remove(file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e16_t02_c1_claude_code_fills_the_contract() {
        let tool = Claude;
        assert_eq!(tool.name(), "claude");
        assert!(tool.can_ask());
        assert_eq!(tool.kind_of("Bash"), Kind::Shell);
        assert_eq!(tool.kind_of("MultiEdit"), Kind::Edit);
        assert_eq!(tool.kind_of("Task"), Kind::SubAgent);
        assert_eq!(tool.kind_of("Read"), Kind::Harmless);
        assert_eq!(tool.kind_of("SomethingNew"), Kind::Unknown);
        assert_eq!(tool.hooks_file(), ".claude/settings.json");
        assert_eq!(tool.guide_file(), Some("CLAUDE.md"));
    }

    #[test]
    fn e16_t02_c1_claude_code_sets_up_and_takes_away_its_hooks_through_the_contract() {
        let tool = Claude;
        let with = tool.add_hooks(None).unwrap_or_default();
        assert!(with.contains("devflow hook pre-tool-use"), "{with}");
        assert_eq!(tool.add_hooks(Some(&with)), Ok(with.clone()));
        let without = tool.remove_hooks(&with).unwrap_or_default();
        assert!(!without.contains("devflow hook"), "{without}");
    }
}
