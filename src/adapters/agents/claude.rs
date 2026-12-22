//! Claude Code, the first adapter. What is specific to it and does not need a file lies here:
//! its tool names, the files it protects and the hooks that it reads.

use crate::core::adapter::{Adapter, Change, Incoming, Kind, Protected, Replacement, Request, Who};
use crate::core::agent::{Decision, Event};
pub mod hooks;
use crate::formats::json::{self, Json};

pub struct Claude;

/// The answer of `claude --version`, when Claude Code is installed.
pub fn version() -> Option<String> {
    let output = std::process::Command::new("claude")
        .arg("--version")
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    let said = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (output.status.success() && !said.is_empty()).then_some(said)
}

/// Whether the Claude Code on this machine gives the hook the model of the agent.
fn version_line() -> String {
    let [a, b, c] = hooks::OLDEST;
    let Some(said) = version() else {
        return format!(
            "not found, so its version is not checked; the hooks need {a}.{b}.{c} or later"
        );
    };
    match hooks::version_of(&said) {
        Some(found) if found >= hooks::OLDEST => {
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

impl Claude {
    /// What the tool named `tool` asks for, with its `tool_input`.
    fn request(&self, tool: &str, input: Option<&Json>) -> Request {
        match self.kind_of(tool) {
            Kind::SubAgent => Request::SubAgent,
            Kind::Harmless => Request::Harmless,
            Kind::Unknown => Request::Other(tool.to_owned()),
            Kind::Shell => Request::Shell(
                input
                    .and_then(|input| input.get("command"))
                    .and_then(Json::as_str)
                    .map(str::to_owned),
            ),
            Kind::Edit => {
                let key = if tool == "NotebookEdit" {
                    "notebook_path"
                } else {
                    "file_path"
                };
                let path = input
                    .and_then(|input| input.get(key))
                    .and_then(Json::as_str)
                    .map(str::to_owned);
                let change = input.map_or(Err("no input"), |input| change_of(tool, input));
                Request::Edit { path, change }
            }
        }
    }
}

/// How the tool `tool` changes a file, out of its input.
fn change_of(tool: &str, input: &Json) -> Result<Change, &'static str> {
    let text = |name: &str| input.get(name).and_then(Json::as_str);
    let replacement = |from: Option<&str>, to: Option<&str>, all: &Json| {
        Ok(Replacement {
            from: from.ok_or("no old_string")?.to_owned(),
            to: to.ok_or("no new_string")?.to_owned(),
            all: matches!(all, Json::Bool(true)),
        })
    };
    match tool {
        "Write" => text("content")
            .map(|content| Change::Content(content.to_owned()))
            .ok_or("no content"),
        "Edit" => {
            let all = input.get("replace_all").unwrap_or(&Json::Null);
            Ok(Change::Replacements(vec![replacement(
                text("old_string"),
                text("new_string"),
                all,
            )?]))
        }
        "MultiEdit" => {
            let Some(Json::Array(edits)) = input.get("edits") else {
                return Err("no edits");
            };
            let mut list = Vec::new();
            for edit in edits {
                let part = |name: &str| edit.get(name).and_then(Json::as_str);
                let all = edit.get("replace_all").unwrap_or(&Json::Null);
                list.push(replacement(part("old_string"), part("new_string"), all)?);
            }
            Ok(Change::Replacements(list))
        }
        // A notebook is no file that devflow protects; it is not read.
        _ => Ok(Change::Untouched),
    }
}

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

/// Claude Code sets it for every command it starts, also for one typed with `!`
/// (decision record 0007). `CLAUDECODE` is no mark: IDE extensions set it in the terminal of
/// the developer too.
const MARK: &str = "CLAUDE_CODE_CHILD_SESSION";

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

    fn display_name(&self) -> &'static str {
        "Claude Code"
    }

    fn missing_hooks(&self, file: Option<&str>) -> Result<Vec<&'static str>, String> {
        hooks::missing(file)
    }

    fn hook_events(&self) -> Vec<&'static str> {
        hooks::EVENTS.map(|(event, _, _)| event).to_vec()
    }

    fn version_line(&self) -> Option<(&'static str, String)> {
        Some(("claude code", version_line()))
    }

    fn can_ask(&self) -> bool {
        true
    }

    fn mark(&self) -> Option<&'static str> {
        Some(MARK)
    }

    fn who(&self, event: &Json) -> Option<Who> {
        let text = |name: &str| {
            let found = event.get(name).and_then(Json::as_str);
            found.map(str::trim).filter(|text| !text.is_empty())
        };
        Some(Who {
            session: text("session_id")?.to_owned(),
            model: text("model")?.to_owned(),
        })
    }

    fn read(&self, input: &str) -> Result<Incoming, String> {
        let event = json::read(input)?;
        let text = |name: &str| {
            let found = event.get(name).and_then(Json::as_str);
            found.map(str::trim).filter(|text| !text.is_empty())
        };
        Ok(Incoming {
            folder: text("cwd").map(str::to_owned),
            who: self.who(&event),
            request: text("tool_name").map(|tool| self.request(tool, event.get("tool_input"))),
            stopped_before: matches!(event.get("stop_hook_active"), Some(Json::Bool(true))),
        })
    }

    fn decision_text(&self, decision: &Decision) -> String {
        let (word, why) = match decision {
            Decision::Allow => (
                "allow",
                "devflow: the step is within the rights that were granted.",
            ),
            Decision::Ask(why) => ("ask", why.as_str()),
            Decision::Block(why) => ("deny", why.as_str()),
        };
        format!(
            "{{\"hookSpecificOutput\":{{\"hookEventName\":\"PreToolUse\",\"permissionDecision\":\"{word}\",\"permissionDecisionReason\":\"{}\"}}}}\n",
            json::escape(why)
        )
    }

    fn context_text(&self, event: Event, text: &str) -> String {
        let name = match event {
            Event::SessionStart => "SessionStart",
            Event::SessionEnd => "SessionEnd",
            Event::BeforeTool => "PreToolUse",
            Event::AfterTool => "PostToolUse",
            Event::Stop => "Stop",
        };
        format!(
            "{{\"hookSpecificOutput\":{{\"hookEventName\":\"{name}\",\"additionalContext\":\"{}\"}}}}\n",
            json::escape(text)
        )
    }

    fn hold_back_text(&self, reason: &str) -> String {
        format!(
            "{{\"decision\":\"block\",\"reason\":\"{}\"}}\n",
            json::escape(reason)
        )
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
        hooks::install(file)
    }

    fn remove_hooks(&self, file: &str) -> Result<String, String> {
        hooks::remove(file)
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

    #[test]
    fn e16_t03_c2_claude_code_names_its_mark() {
        assert_eq!(Claude.mark(), Some("CLAUDE_CODE_CHILD_SESSION"));
    }

    #[test]
    fn e16_t03_c4_claude_code_reads_the_session_and_the_model_out_of_its_event() {
        let event = crate::formats::json::read(
            r#"{"session_id":" s-1 ","model":"claude-opus-5-5[1m]","tool_name":"Bash"}"#,
        );
        let who = event.ok().and_then(|event| Claude.who(&event));
        assert_eq!(
            who,
            Some(Who {
                session: "s-1".to_owned(),
                model: "claude-opus-5-5[1m]".to_owned()
            })
        );
    }

    #[test]
    fn e16_t03_c4_an_event_without_a_session_or_a_model_names_nobody() {
        for text in [
            r#"{"model":"m"}"#,
            r#"{"session_id":"s"}"#,
            r#"{"session_id":"","model":"m"}"#,
            r#"{"session_id":"s","model":"  "}"#,
        ] {
            let event = crate::formats::json::read(text);
            assert_eq!(
                event.ok().and_then(|event| Claude.who(&event)),
                None,
                "{text}"
            );
        }
    }

    fn incoming(text: &str) -> Incoming {
        Claude.read(text).unwrap()
    }

    #[test]
    fn e16_t04_c1_claude_code_reads_the_tool_of_its_event_in_the_words_of_devflow() {
        let shell = incoming(
            r#"{"session_id":"s","model":"m","cwd":"/p","tool_name":"Bash","tool_input":{"command":"ls"}}"#,
        );
        assert_eq!(shell.request, Some(Request::Shell(Some("ls".to_owned()))));
        assert_eq!(shell.folder.as_deref(), Some("/p"));
        assert!(shell.who.is_some());
        assert!(!shell.stopped_before);

        let write =
            incoming(r#"{"tool_name":"Write","tool_input":{"file_path":"a.txt","content":"x"}}"#);
        assert_eq!(
            write.request,
            Some(Request::Edit {
                path: Some("a.txt".to_owned()),
                change: Ok(Change::Content("x".to_owned())),
            })
        );
        let notebook =
            incoming(r#"{"tool_name":"NotebookEdit","tool_input":{"notebook_path":"n"}}"#);
        assert_eq!(
            notebook.request,
            Some(Request::Edit {
                path: Some("n".to_owned()),
                change: Ok(Change::Untouched),
            })
        );
        let lacking = incoming(r#"{"tool_name":"Edit","tool_input":{"file_path":"a"}}"#);
        assert_eq!(
            lacking.request,
            Some(Request::Edit {
                path: Some("a".to_owned()),
                change: Err("no old_string"),
            })
        );
        for (tool, expected) in [
            ("Task", Request::SubAgent),
            ("Agent", Request::SubAgent),
            ("Read", Request::Harmless),
            ("Mystery", Request::Other("Mystery".to_owned())),
        ] {
            let text = format!(r#"{{"tool_name":"{tool}","tool_input":{{}}}}"#);
            assert_eq!(incoming(&text).request, Some(expected), "{tool}");
        }
        assert_eq!(incoming(r#"{"cwd":"/p"}"#).request, None);
        assert!(incoming(r#"{"stop_hook_active":true}"#).stopped_before);
        assert!(Claude.read("not json").is_err());
    }

    #[test]
    fn e16_t04_c1_a_multi_edit_is_the_replacements_one_after_the_other() {
        let event = incoming(
            r#"{"tool_name":"MultiEdit","tool_input":{"file_path":"a","edits":[
                {"old_string":"a","new_string":"b"},
                {"old_string":"b","new_string":"c","replace_all":true}]}}"#,
        );
        let Some(Request::Edit {
            change: Ok(change), ..
        }) = event.request
        else {
            panic!("{event:?}");
        };
        assert_eq!(change.apply(Some("a b")), "c c");
    }

    #[test]
    fn e16_t04_c1_claude_code_writes_its_answers_in_its_own_format() {
        let ask = Claude.decision_text(&Decision::Ask("why \"x\"".to_owned()));
        assert_eq!(
            ask,
            "{\"hookSpecificOutput\":{\"hookEventName\":\"PreToolUse\",\"permissionDecision\":\"ask\",\"permissionDecisionReason\":\"why \\\"x\\\"\"}}\n"
        );
        assert!(
            Claude
                .decision_text(&Decision::Block("no".to_owned()))
                .contains("\"permissionDecision\":\"deny\"")
        );
        assert!(
            Claude
                .context_text(Event::AfterTool, "hi")
                .contains("\"hookEventName\":\"PostToolUse\",\"additionalContext\":\"hi\"")
        );
        assert_eq!(
            Claude.hold_back_text("not yet"),
            "{\"decision\":\"block\",\"reason\":\"not yet\"}\n"
        );
    }

    #[test]
    fn e16_t04_c2_the_files_of_claude_code_are_named_by_its_adapter_and_by_no_rule_of_the_core() {
        let files: Vec<&str> = Claude
            .protected_files()
            .iter()
            .map(|file| file.path)
            .collect();
        assert_eq!(
            files,
            [
                ".claude/settings.json",
                ".claude/settings.local.json",
                "CLAUDE.md"
            ]
        );
        let with = Claude.add_hooks(None).unwrap_or_default();
        assert!(with.contains("$CLAUDE_PROJECT_DIR"), "{with}");
        assert_eq!(
            hooks::version_of("2.1.352 (Claude Code)\n"),
            Some([2, 1, 352])
        );
        let rules = [
            include_str!("../../core/edits.rs"),
            include_str!("../../core/kit.rs"),
            include_str!("../../core/checks.rs"),
            include_str!("../../core/steps.rs"),
            include_str!("../../core/adapter.rs"),
        ];
        for rule in rules {
            let lower = rule.to_lowercase();
            assert!(!lower.contains("claude"), "a rule of the core names Claude");
        }
    }

    #[test]
    fn e16_t04_c4_the_hooks_are_written_and_taken_away_as_before() {
        let with = Claude.add_hooks(None).unwrap_or_default();
        for (event, name) in [
            ("PreToolUse", "pre-tool-use"),
            ("PostToolUse", "post-tool-use"),
            ("Stop", "stop"),
            ("SessionStart", "session-start"),
            ("SessionEnd", "session-end"),
        ] {
            assert!(with.contains(&format!("\"{event}\"")), "{event}");
            assert!(with.contains(&format!("devflow hook {name}")), "{name}");
        }
        assert_eq!(hooks::missing(Some(&with)), Ok(vec![]));
        let kept = r#"{"model":"x","hooks":{"Notification":[{"hooks":[{"type":"command","command":"n"}]}]}}"#;
        let both = Claude.add_hooks(Some(kept)).unwrap_or_default();
        let back = Claude.remove_hooks(&both).unwrap_or_default();
        assert!(
            back.contains("Notification") && back.contains("\"model\""),
            "{back}"
        );
        assert!(!back.contains("devflow hook"), "{back}");
        assert_eq!(
            Claude
                .remove_hooks(&with)
                .map(|text| text.trim().to_owned()),
            Ok("{}".to_owned())
        );
    }
}
