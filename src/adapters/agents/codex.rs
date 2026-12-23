//! Codex. What is specific to it lies here: its tool names, the files it protects and the hooks
//! that it reads. Its events and answers are those of Claude Code (`json_hooks`); what differs is
//! that it cannot ask, sets no mark, edits files by a patch, and runs the hooks of a project only
//! after the developer reviewed and trusted them (`docs/agent-adapters.md`).

use crate::adapters::agents::json_hooks::{self, Spec};
use crate::core::adapter::{Adapter, Incoming, Kind, Protected, Request, Who};
use crate::core::agent::{Decision, Event};
use crate::formats::json::Json;
mod patch;

pub struct Codex;

/// The event of Codex, the tools it is about (all when none), and the hook of devflow.
const EVENTS: [(&str, Option<&str>, &str); 5] = [
    ("PreToolUse", None, "pre-tool-use"),
    ("PostToolUse", Some("Bash"), "post-tool-use"),
    ("Stop", None, "stop"),
    ("SessionStart", None, "session-start"),
    ("SessionEnd", None, "session-end"),
];

/// Codex names no folder of the project for a hook, so the program is found from where git is.
const SPEC: Spec = Spec {
    events: &EVENTS,
    program: "\"$(git rev-parse --show-toplevel)\"/.devflow/bin/devflow hook ",
    suffix: " codex",
};

const HOOKS_FILE: &str = ".codex/hooks.json";

const PROTECTED: [Protected; 2] = [
    Protected {
        path: HOOKS_FILE,
        what: "where the hooks of the agent are",
        from_anywhere: true,
    },
    Protected {
        path: ".codex/config.toml",
        what: "where the hooks of the agent are",
        from_anywhere: true,
    },
];

/// What the developer has to know about the hooks of Codex.
const NOTE: &str = "the hooks of a project run only after the developer reviewed and trusted them in `/hooks`, and a changed hook needs a new review; the hook at the end of a session has a short timeout";

/// The answer of `codex --version`, when Codex is installed and says one.
fn version() -> Option<String> {
    let output = std::process::Command::new("codex")
        .arg("--version")
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    let said = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (output.status.success() && !said.is_empty()).then_some(said)
}

impl Codex {
    /// What the tool named `tool` asks for, with its `tool_input`.
    fn request(&self, tool: &str, input: Option<&Json>) -> Request {
        match self.kind_of(tool) {
            Kind::SubAgent => Request::SubAgent,
            Kind::Harmless => Request::Harmless,
            Kind::Unknown => Request::Other(tool.to_owned()),
            Kind::Shell => Request::Shell(command_of(input).map(str::to_owned)),
            Kind::Edit => match command_of(input) {
                Some(text) => Request::Edits(patch::files_of(text)),
                None => Request::Edit {
                    path: None,
                    change: Err("no patch"),
                },
            },
        }
    }
}

/// `tool_input.command`: the shell command, or the text of the patch.
fn command_of(input: Option<&Json>) -> Option<&str> {
    input
        .and_then(|input| input.get("command"))
        .and_then(Json::as_str)
}

impl Adapter for Codex {
    fn name(&self) -> &'static str {
        "codex"
    }

    fn display_name(&self) -> &'static str {
        "Codex"
    }

    fn missing_hooks(&self, file: Option<&str>) -> Result<Vec<&'static str>, String> {
        json_hooks::missing(&SPEC, file)
    }

    fn hook_events(&self) -> Vec<&'static str> {
        EVENTS.map(|(event, _, _)| event).to_vec()
    }

    fn version_line(&self) -> Option<(&'static str, String)> {
        let found = version().unwrap_or_else(|| "its version is not known".to_owned());
        Some(("codex", format!("{found}; {NOTE}")))
    }

    fn hooks_note(&self) -> Option<&'static str> {
        Some(NOTE)
    }

    fn can_ask(&self) -> bool {
        false
    }

    fn terminal_proof(&self) -> Option<&'static str> {
        Some(
            "shown in a real session of Codex 0.177.4 (`codex exec`) on 2026-12-22: `test -t 0` and `test -t 1` both fail there, and the steps of the developer were refused to the agent",
        )
    }

    fn mark(&self) -> Option<&'static str> {
        None
    }

    fn who(&self, event: &Json) -> Option<Who> {
        json_hooks::who(event)
    }

    fn read(&self, input: &str) -> Result<Incoming, String> {
        json_hooks::read(input, |tool, input| self.request(tool, input))
    }

    /// An allow is no answer: Codex documents `allow` only with a rewritten input, and what it
    /// does not document may fail. Without an answer the call goes its own way, which is what a
    /// right that was granted means.
    fn decision_text(&self, decision: &Decision) -> String {
        match decision {
            Decision::Allow => String::new(),
            other => json_hooks::decision_text(other),
        }
    }

    fn context_text(&self, event: Event, text: &str) -> String {
        json_hooks::context_text(event, text)
    }

    fn hold_back_text(&self, reason: &str) -> String {
        json_hooks::hold_back_text(reason)
    }

    fn kind_of(&self, tool: &str) -> Kind {
        match tool {
            "Bash" => Kind::Shell,
            "apply_patch" => Kind::Edit,
            "Agent" | "spawn_agent" => Kind::SubAgent,
            "update_plan" => Kind::Harmless,
            _ => Kind::Unknown,
        }
    }

    fn protected_files(&self) -> &'static [Protected] {
        &PROTECTED
    }

    fn guide_file(&self) -> Option<&'static str> {
        None
    }

    fn ignored_files(&self) -> &'static [&'static str] {
        &[".codex/log/", ".codex/auth.json"]
    }

    fn hooks_file(&self) -> &'static str {
        HOOKS_FILE
    }

    fn add_hooks(&self, file: Option<&str>) -> Result<String, String> {
        json_hooks::install(&SPEC, file)
    }

    fn remove_hooks(&self, file: &str) -> Result<String, String> {
        json_hooks::remove(&SPEC, file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::adapter::Change;

    fn incoming(text: &str) -> Incoming {
        Codex.read(text).unwrap()
    }

    #[test]
    fn e17_t01_c1_codex_fills_the_contract() {
        assert_eq!(Codex.name(), "codex");
        assert!(!Codex.can_ask());
        assert_eq!(Codex.mark(), None);
        assert_eq!(Codex.guide_file(), None);
        assert_eq!(Codex.hooks_file(), ".codex/hooks.json");
        assert_eq!(Codex.kind_of("Bash"), Kind::Shell);
        assert_eq!(Codex.kind_of("apply_patch"), Kind::Edit);
        assert_eq!(Codex.kind_of("spawn_agent"), Kind::SubAgent);
        assert_eq!(Codex.kind_of("update_plan"), Kind::Harmless);
        assert_eq!(Codex.kind_of("mcp__fs__read"), Kind::Unknown);
    }

    #[test]
    fn e17_t01_c1_codex_reads_the_session_the_model_and_the_tool_of_its_event() {
        let shell = incoming(
            r#"{"session_id":"s","model":"gpt-x","cwd":"/p","turn_id":"t","hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"ls"}}"#,
        );
        assert_eq!(shell.request, Some(Request::Shell(Some("ls".to_owned()))));
        assert_eq!(shell.folder.as_deref(), Some("/p"));
        assert_eq!(
            shell.who,
            Some(Who {
                session: "s".to_owned(),
                model: "gpt-x".to_owned()
            })
        );
        let edit = incoming(
            r#"{"tool_name":"apply_patch","tool_input":{"command":"*** Begin Patch\n*** Add File: a\n+x\n*** End Patch\n"}}"#,
        );
        assert_eq!(
            edit.request,
            Some(Request::Edits(vec![(
                Some("a".to_owned()),
                Ok(Change::Content("x\n".to_owned()))
            )]))
        );
    }

    #[test]
    fn e17_t01_c1_codex_sets_up_and_takes_away_its_hooks() {
        let with = Codex.add_hooks(None).unwrap_or_default();
        assert!(with.contains("git rev-parse --show-toplevel"), "{with}");
        assert!(with.contains("devflow hook pre-tool-use codex"), "{with}");
        assert_eq!(Codex.add_hooks(Some(&with)), Ok(with.clone()));
        assert_eq!(Codex.missing_hooks(Some(&with)), Ok(vec![]));
        assert_eq!(Codex.missing_hooks(None).map(|list| list.len()), Ok(5));
        let without = Codex.remove_hooks(&with).unwrap_or_default();
        assert!(!without.contains("devflow hook"), "{without}");
    }

    #[test]
    fn e17_t01_c1_an_allow_is_no_answer_and_a_block_is_a_deny() {
        assert_eq!(Codex.decision_text(&Decision::Allow), "");
        let said = Codex.decision_text(&Decision::Block("why".to_owned()));
        assert!(said.contains("\"permissionDecision\":\"deny\""), "{said}");
    }

    #[test]
    fn e17_t01_c4_the_version_line_says_that_the_hooks_need_review_and_trust() {
        let line = Codex
            .version_line()
            .map(|(_, text)| text)
            .unwrap_or_default();
        assert!(line.contains("/hooks"), "{line}");
        assert!(line.contains("timeout"), "{line}");
    }
}
