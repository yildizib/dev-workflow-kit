//! OpenCode. A plugin file that devflow writes hands the events before and after a tool to
//! `devflow hook <event> opencode`; the plugin can only block, so OpenCode cannot ask for devflow
//! (`docs/agent-adapters.md`). What is specific to the tool lies here: its tool names, its files
//! and the plugin.

use crate::adapters::agents::json_hooks;
use crate::core::adapter::{Adapter, Change, Incoming, Kind, Protected, Replacement, Request, Who};
use crate::core::agent::{Decision, Event};
use crate::formats::json::Json;

pub struct OpenCode;

/// The plugin, as devflow writes it. It is the same text for every project.
const PLUGIN: &str = include_str!("opencode/devflow.js");

/// The first line of the plugin: what makes a file one of devflow.
const MARK_OF_THE_FILE: &str = "// devflow:plugin";

const HOOKS_FILE: &str = ".opencode/plugins/devflow.js";

/// The events of OpenCode that the plugin hooks, in the order of the plugin.
const EVENTS: [&str; 2] = ["tool.execute.before", "tool.execute.after"];

const PROTECTED: [Protected; 5] = [
    Protected {
        path: HOOKS_FILE,
        what: "where the hooks of the agent are",
        from_anywhere: true,
    },
    Protected {
        path: "opencode.json",
        what: "where the hooks of the agent are",
        from_anywhere: true,
    },
    Protected {
        path: "opencode.jsonc",
        what: "where the hooks of the agent are",
        from_anywhere: true,
    },
    Protected {
        path: ".opencode/opencode.json",
        what: "where the hooks of the agent are",
        from_anywhere: true,
    },
    Protected {
        path: ".opencode/opencode.jsonc",
        what: "where the hooks of the agent are",
        from_anywhere: true,
    },
];

/// What the developer has to know about the hooks of OpenCode.
const NOTE: &str = "OpenCode 2 has no event for a stop or for the start and end of a session, so the proof of a task is not asked at a stop and `session stop` is not run; the plugin only blocks, so what OpenCode asks or allows stays with the `permissions` rules of the developer";

/// The answer of `opencode --version`, when OpenCode is installed.
fn version() -> Option<String> {
    let output = std::process::Command::new("opencode")
        .arg("--version")
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    let said = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (output.status.success() && !said.is_empty()).then_some(said)
}

impl OpenCode {
    /// What the tool named `tool` asks for, with its input.
    fn request(&self, tool: &str, input: Option<&Json>) -> Request {
        let text = |name: &str| {
            input
                .and_then(|input| input.get(name))
                .and_then(Json::as_str)
                .map(str::to_owned)
        };
        match self.kind_of(tool) {
            Kind::SubAgent => Request::SubAgent,
            Kind::Harmless => Request::Harmless,
            Kind::Unknown => Request::Other(tool.to_owned()),
            Kind::Shell => Request::Shell(text("command")),
            Kind::Edit => Request::Edit {
                path: text("path"),
                change: input.map_or(Err("no input"), |input| change_of(tool, input)),
            },
        }
    }
}

/// How the tool `tool` changes a file, out of its input.
fn change_of(tool: &str, input: &Json) -> Result<Change, &'static str> {
    let text = |name: &str| input.get(name).and_then(Json::as_str);
    match tool {
        "write" => text("content")
            .map(|content| Change::Content(content.to_owned()))
            .ok_or("no content"),
        _ => Ok(Change::Replacements(vec![Replacement {
            from: text("oldString").ok_or("no oldString")?.to_owned(),
            to: text("newString").ok_or("no newString")?.to_owned(),
            all: matches!(input.get("replaceAll"), Some(Json::Bool(true))),
        }])),
    }
}

/// Tools that only look, or only organize the work of the agent.
const READING: [&str; 11] = [
    "read",
    "glob",
    "grep",
    "list",
    "webfetch",
    "websearch",
    "question",
    "skill",
    "todowrite",
    "todoread",
    "lsp",
];

impl Adapter for OpenCode {
    fn name(&self) -> &'static str {
        "opencode"
    }

    fn display_name(&self) -> &'static str {
        "OpenCode"
    }

    fn missing_hooks(&self, file: Option<&str>) -> Result<Vec<&'static str>, String> {
        match file {
            None => Ok(EVENTS.to_vec()),
            Some(text) if text == PLUGIN => Ok(Vec::new()),
            Some(text) if text.starts_with(MARK_OF_THE_FILE) => Ok(EVENTS.to_vec()),
            Some(_) => Err("it is no plugin that devflow wrote".to_owned()),
        }
    }

    fn hook_events(&self) -> Vec<&'static str> {
        EVENTS.to_vec()
    }

    fn version_line(&self) -> Option<(&'static str, String)> {
        let found = version().unwrap_or_else(|| "its version is not known".to_owned());
        Some(("opencode", format!("{found}; {NOTE}")))
    }

    fn hooks_note(&self) -> Option<&'static str> {
        Some(NOTE)
    }

    fn can_ask(&self) -> bool {
        false
    }

    fn terminal_proof(&self) -> Option<&'static str> {
        Some(
            "shown in a real session of OpenCode 2.6.6 (`opencode run`) on 2026-12-22: `tty` there says \"not a tty\", and the steps of the developer were refused to the agent",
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

    /// A deny is the answer that the plugin turns into a block; an allow is no answer.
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
            "shell" => Kind::Shell,
            "edit" | "write" => Kind::Edit,
            "subagent" => Kind::SubAgent,
            _ if READING.contains(&tool) => Kind::Harmless,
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
        &[".opencode/node_modules/", ".opencode/*.lock"]
    }

    fn hooks_file(&self) -> &'static str {
        HOOKS_FILE
    }

    fn add_hooks(&self, file: Option<&str>) -> Result<String, String> {
        match file {
            Some(text) if !text.starts_with(MARK_OF_THE_FILE) => {
                Err("it is no plugin that devflow wrote".to_owned())
            }
            _ => Ok(PLUGIN.to_owned()),
        }
    }

    fn remove_hooks(&self, file: &str) -> Result<String, String> {
        if file.starts_with(MARK_OF_THE_FILE) {
            Ok(String::new())
        } else {
            Err("it is no plugin that devflow wrote".to_owned())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn incoming(text: &str) -> Incoming {
        OpenCode.read(text).unwrap()
    }

    #[test]
    fn e17_t02_c2_opencode_fills_the_contract() {
        assert_eq!(OpenCode.name(), "opencode");
        assert!(!OpenCode.can_ask());
        assert_eq!(OpenCode.mark(), None);
        assert_eq!(OpenCode.hooks_file(), ".opencode/plugins/devflow.js");
        assert_eq!(OpenCode.kind_of("shell"), Kind::Shell);
        assert_eq!(OpenCode.kind_of("edit"), Kind::Edit);
        assert_eq!(OpenCode.kind_of("write"), Kind::Edit);
        assert_eq!(OpenCode.kind_of("subagent"), Kind::SubAgent);
        assert_eq!(OpenCode.kind_of("read"), Kind::Harmless);
        assert_eq!(OpenCode.kind_of("serena_find_symbol"), Kind::Unknown);
    }

    #[test]
    fn e17_t02_c2_opencode_reads_the_session_the_model_and_the_tool_of_its_event() {
        let shell = incoming(
            r#"{"session_id":"ses_1","model":"claude-sonnet-5-5","cwd":"/p","tool_name":"shell","tool_input":{"command":"ls"}}"#,
        );
        assert_eq!(shell.request, Some(Request::Shell(Some("ls".to_owned()))));
        assert_eq!(
            shell.who,
            Some(Who {
                session: "ses_1".to_owned(),
                model: "claude-sonnet-5-5".to_owned()
            })
        );
        let write =
            incoming(r#"{"tool_name":"write","tool_input":{"path":"a.txt","content":"x"}}"#);
        assert_eq!(
            write.request,
            Some(Request::Edit {
                path: Some("a.txt".to_owned()),
                change: Ok(Change::Content("x".to_owned())),
            })
        );
        let edit = incoming(
            r#"{"tool_name":"edit","tool_input":{"path":"a","oldString":"o","newString":"n","replaceAll":true}}"#,
        );
        assert_eq!(
            edit.request,
            Some(Request::Edit {
                path: Some("a".to_owned()),
                change: Ok(Change::Replacements(vec![Replacement {
                    from: "o".to_owned(),
                    to: "n".to_owned(),
                    all: true
                }])),
            })
        );
    }

    #[test]
    fn e17_t02_c1_the_plugin_is_written_whole_and_a_second_run_changes_nothing() {
        let written = OpenCode.add_hooks(None).unwrap();
        assert!(written.starts_with(MARK_OF_THE_FILE), "{written}");
        assert!(written.contains("devflow.js") || written.contains("hook ${name} opencode"));
        assert_eq!(OpenCode.add_hooks(Some(&written)), Ok(written.clone()));
        assert_eq!(OpenCode.missing_hooks(Some(&written)), Ok(vec![]));
        assert_eq!(OpenCode.missing_hooks(None).map(|list| list.len()), Ok(2));
        assert_eq!(OpenCode.remove_hooks(&written), Ok(String::new()));
    }

    #[test]
    fn e17_t02_c1_a_file_that_devflow_did_not_write_is_refused_and_never_overwritten() {
        let other = "export default { id: \"mine\" }\n";
        assert!(OpenCode.add_hooks(Some(other)).is_err());
        assert!(OpenCode.remove_hooks(other).is_err());
        assert!(OpenCode.missing_hooks(Some(other)).is_err());
    }

    #[test]
    fn e17_t02_c2_a_block_is_a_deny_with_the_reason_and_an_allow_is_no_answer() {
        assert_eq!(OpenCode.decision_text(&Decision::Allow), "");
        let said = OpenCode.decision_text(&Decision::Block("why".to_owned()));
        assert!(said.contains("\"permissionDecision\":\"deny\""), "{said}");
        assert!(
            said.contains("\"permissionDecisionReason\":\"why\""),
            "{said}"
        );
    }

    #[test]
    fn e17_t02_c3_the_files_that_could_switch_the_plugin_off_are_protected() {
        let paths: Vec<&str> = OpenCode
            .protected_files()
            .iter()
            .map(|file| file.path)
            .collect();
        for path in [
            ".opencode/plugins/devflow.js",
            "opencode.json",
            "opencode.jsonc",
        ] {
            assert!(paths.contains(&path), "{path}");
        }
    }
}
