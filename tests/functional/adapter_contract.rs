//! The contract of an adapter: the same events, said in the words of two different tools, give the
//! same decisions. `Plain` is the example for a new adapter (docs/agent-adapters.md): it fills
//! the contract with a tool that speaks in lines, and no file, no process.

use devflow::adapters::agents;
use devflow::core::adapter::{self, Adapter, Change, Incoming, Kind, Protected, Request, Who};
use devflow::core::agent::{self, Decision, Edit, Event, Shell, Tool};
use devflow::core::edits;
use devflow::core::rights::Rights;
use devflow::core::steps::{self, Context, Proof};
use devflow::formats::json::Json;

/// A tool that says `shell|<command>`, `edit|<path>|<content>`, `agent` or `look`, one event on
/// each line, with the session and model in the first words: `<session> <model> <event>`.
struct Plain;

const PLAIN_FILES: [Protected; 1] = [Protected {
    path: ".plain/hooks.txt",
    what: "where the hooks of the agent are",
    from_anywhere: true,
}];

impl Adapter for Plain {
    fn name(&self) -> &'static str {
        "plain"
    }
    fn display_name(&self) -> &'static str {
        "Plain Tool"
    }
    fn can_ask(&self) -> bool {
        false
    }
    fn mark(&self) -> Option<&'static str> {
        None
    }
    fn who(&self, _event: &Json) -> Option<Who> {
        None
    }
    fn read(&self, input: &str) -> Result<Incoming, String> {
        let mut words = input.splitn(3, ' ');
        let (session, model, event) = (words.next(), words.next(), words.next());
        let (Some(session), Some(model), Some(event)) = (session, model, event) else {
            return Err("a line is `<session> <model> <event>`".to_owned());
        };
        let mut parts = event.splitn(3, '|');
        let request = match (parts.next(), parts.next(), parts.next()) {
            (Some("shell"), Some(command), _) => Request::Shell(Some(command.to_owned())),
            (Some("edit"), Some(path), Some(content)) => Request::Edit {
                path: Some(path.to_owned()),
                change: Ok(Change::Content(content.to_owned())),
            },
            (Some("agent"), _, _) => Request::SubAgent,
            (Some("look"), _, _) => Request::Harmless,
            (Some(other), _, _) => Request::Other(other.to_owned()),
            (None, _, _) => return Err("no event".to_owned()),
        };
        Ok(Incoming {
            folder: None,
            who: Some(Who {
                session: session.to_owned(),
                model: model.to_owned(),
            }),
            request: Some(request),
            stopped_before: false,
        })
    }
    fn decision_text(&self, decision: &Decision) -> String {
        format!("{decision:?}")
    }
    fn context_text(&self, _event: Event, text: &str) -> String {
        text.to_owned()
    }
    fn hold_back_text(&self, reason: &str) -> String {
        reason.to_owned()
    }
    fn kind_of(&self, tool: &str) -> Kind {
        match tool {
            "shell" => Kind::Shell,
            "edit" => Kind::Edit,
            "agent" => Kind::SubAgent,
            "look" => Kind::Harmless,
            _ => Kind::Unknown,
        }
    }
    fn protected_files(&self) -> &'static [Protected] {
        &PLAIN_FILES
    }
    fn guide_file(&self) -> Option<&'static str> {
        None
    }
    fn ignored_files(&self) -> &'static [&'static str] {
        &[".plain/local.json"]
    }
    fn hooks_file(&self) -> &'static str {
        ".plain/hooks.txt"
    }
    fn missing_hooks(&self, file: Option<&str>) -> Result<Vec<&'static str>, String> {
        Ok(if file.is_some() {
            vec![]
        } else {
            vec!["Event"]
        })
    }
    fn hook_events(&self) -> Vec<&'static str> {
        vec!["Event"]
    }
    fn version_line(&self) -> Option<(&'static str, String)> {
        None
    }
    fn add_hooks(&self, _file: Option<&str>) -> Result<String, String> {
        Ok("hooks\n".to_owned())
    }
    fn remove_hooks(&self, _file: &str) -> Result<String, String> {
        Ok(String::new())
    }
}

/// What the core says to the event of a tool, as the hook does: the adapter reads the text, the
/// core decides with the protected files of every adapter.
fn decide(
    adapter: &dyn Adapter,
    input: &str,
    protected: &[Protected],
) -> Result<Option<Decision>, String> {
    let event = adapter.read(input)?;
    let rights = Rights::default();
    let proven = || Proof::Complete;
    let context = Context {
        rights: &rights,
        branch: Some("work"),
        pull_request_base: None,
        pull_request_head: None,
        proof: &proven,
        protected,
        hosts: &[],
        checks: &[],
        run: &[],
        unreadable: None,
    };
    let Some(request) = event.request else {
        return Ok(None);
    };
    Ok(match request {
        Request::Shell(Some(command)) => {
            Some(steps::decide(&Shell { command: &command }, &context))
        }
        Request::Edit {
            path: Some(path),
            change: Ok(change),
        } => match edits::decide(
            &Edit {
                file: &path,
                new_content: &change.apply(None),
            },
            None,
            protected,
        ) {
            Decision::Allow => None,
            other => Some(other),
        },
        Request::Edits(list) => {
            let mut strictest: Option<Decision> = None;
            for (path, change) in list {
                let (Some(path), Ok(change)) = (path, change) else {
                    return Err("a change that cannot be seen".to_owned());
                };
                let said = edits::decide(
                    &Edit {
                        file: &path,
                        new_content: &change.apply(None),
                    },
                    None,
                    protected,
                );
                let blocked = matches!(strictest, Some(Decision::Block(_)));
                if !blocked && said != Decision::Allow {
                    strictest = Some(said);
                }
            }
            strictest
        }
        Request::SubAgent => agent::decide_without_shell_or_edit(&Tool::SubAgent),
        Request::Harmless => None,
        other => return Err(format!("not a request of the scenarios: {other:?}")),
    })
}

fn claude(tool: &str, input: &str) -> String {
    format!(
        "{{\"session_id\":\"s-1\",\"model\":\"m\",\"tool_name\":\"{tool}\",\"tool_input\":{input}}}"
    )
}

fn codex(tool: &str, input: &str) -> String {
    format!(
        "{{\"session_id\":\"s-1\",\"model\":\"m\",\"turn_id\":\"t\",\"hook_event_name\":\"PreToolUse\",\"tool_name\":\"{tool}\",\"tool_input\":{input}}}"
    )
}

fn opencode(tool: &str, input: &str) -> String {
    format!(
        "{{\"session_id\":\"ses_1\",\"model\":\"m\",\"cwd\":\"/p\",\"tool_name\":\"{tool}\",\"tool_input\":{input}}}"
    )
}

fn plain(event: &str) -> String {
    format!("s-1 m {event}")
}

/// What a decision says, without its words.
fn word(decision: &Option<Decision>) -> &'static str {
    match decision {
        None | Some(Decision::Allow) => "allow",
        Some(Decision::Ask(_)) => "ask",
        Some(Decision::Block(_)) => "block",
    }
}

#[test]
fn e16_t06_c2_the_same_events_give_the_same_decisions_in_the_words_of_two_tools() {
    let claude_code = agents::find("claude").unwrap();
    let test_tool: &dyn Adapter = &Plain;
    let protected = adapter::protected_files(&[claude_code, test_tool]);
    let events = [
        (
            "a harmless command is let through",
            claude("Bash", r#"{"command":"git status"}"#),
            plain("shell|git status"),
            "allow",
        ),
        (
            "a push without the right is asked",
            claude("Bash", r#"{"command":"git push origin work"}"#),
            plain("shell|git push origin work"),
            "ask",
        ),
        (
            "a force push is blocked",
            claude("Bash", r#"{"command":"git push --force origin feature/x"}"#),
            plain("shell|git push --force origin feature/x"),
            "block",
        ),
        (
            "another agent is blocked",
            claude("Task", "{}"),
            plain("agent"),
            "block",
        ),
        (
            "a tool that only looks is let through",
            claude("Read", r#"{"file_path":"a"}"#),
            plain("look"),
            "allow",
        ),
        (
            "a file of the code is let through",
            claude("Write", r#"{"file_path":"src/a.rs","content":"x"}"#),
            plain("edit|src/a.rs|x"),
            "allow",
        ),
    ];
    for (what, in_claude, in_plain, expected) in events {
        let said = decide(claude_code, &in_claude, &protected).unwrap();
        let also = decide(test_tool, &in_plain, &protected).unwrap();
        assert_eq!(word(&said), expected, "claude: {what}");
        assert_eq!(word(&also), expected, "plain: {what}");
    }
}

#[test]
fn e16_t06_c2_the_files_of_every_tool_are_protected_whichever_tool_is_at_work() {
    let claude_code = agents::find("claude").unwrap();
    let test_tool: &dyn Adapter = &Plain;
    let protected = adapter::protected_files(&[claude_code, test_tool]);
    // Each tool tries to change the hooks of itself and of the other.
    let own_and_other = [
        (
            claude(
                "Write",
                r#"{"file_path":".claude/settings.json","content":"{}"}"#,
            ),
            plain("edit|.plain/hooks.txt|x"),
        ),
        (
            claude("Write", r#"{"file_path":".plain/hooks.txt","content":"x"}"#),
            plain("edit|.claude/settings.json|{}"),
        ),
    ];
    for (in_claude, in_plain) in own_and_other {
        assert_eq!(
            word(&decide(claude_code, &in_claude, &protected).unwrap()),
            "block"
        );
        assert_eq!(
            word(&decide(test_tool, &in_plain, &protected).unwrap()),
            "block"
        );
    }
    // Without the other tool in the list, its files are free: the union is what protects.
    let alone = adapter::protected_files(&[claude_code]);
    let free = claude("Write", r#"{"file_path":".plain/hooks.txt","content":"x"}"#);
    assert_eq!(word(&decide(claude_code, &free, &alone).unwrap()), "allow");
}

#[test]
fn e16_t06_c2_a_tool_that_cannot_ask_has_every_ask_turned_into_a_block() {
    let claude_code = agents::find("claude").unwrap();
    let ask = Decision::Ask("why".to_owned());
    assert_eq!(
        adapter::without_ask(ask.clone(), claude_code.can_ask()),
        ask
    );
    assert!(matches!(
        adapter::without_ask(ask, Plain.can_ask()),
        Decision::Block(_)
    ));
}

#[test]
fn e17_t01_c3_codex_gives_the_same_decisions_as_claude_code_for_the_same_events() {
    let claude_code = agents::find("claude").unwrap();
    let codex_tool = agents::find("codex").unwrap();
    let protected = adapter::protected_files(&[claude_code, codex_tool]);
    let patch = |file: &str| {
        format!(r#"{{"command":"*** Begin Patch\n*** Add File: {file}\n+x\n*** End Patch\n"}}"#)
    };
    let events = [
        (
            claude("Bash", r#"{"command":"git status"}"#),
            codex("Bash", r#"{"command":"git status"}"#),
            "allow",
        ),
        (
            claude("Bash", r#"{"command":"git push origin work"}"#),
            codex("Bash", r#"{"command":"git push origin work"}"#),
            "ask",
        ),
        (
            claude("Bash", r#"{"command":"git push --force origin feature/x"}"#),
            codex("Bash", r#"{"command":"git push --force origin feature/x"}"#),
            "block",
        ),
        (claude("Task", "{}"), codex("spawn_agent", "{}"), "block"),
        (claude("Task", "{}"), codex("Agent", "{}"), "block"),
        (
            claude("TodoWrite", "{}"),
            codex("update_plan", "{}"),
            "allow",
        ),
        (
            claude("Write", r#"{"file_path":"src/a.rs","content":"x"}"#),
            codex("apply_patch", &patch("src/a.rs")),
            "allow",
        ),
        (
            claude(
                "Write",
                r#"{"file_path":".codex/hooks.json","content":"{}"}"#,
            ),
            codex("apply_patch", &patch(".codex/hooks.json")),
            "block",
        ),
        (
            claude(
                "Write",
                r#"{"file_path":".claude/settings.json","content":"{}"}"#,
            ),
            codex("apply_patch", &patch(".claude/settings.json")),
            "block",
        ),
    ];
    for (in_claude, in_codex, expected) in events {
        let said = decide(claude_code, &in_claude, &protected).unwrap();
        let also = decide(codex_tool, &in_codex, &protected).unwrap();
        assert_eq!(word(&said), expected, "claude: {in_claude}");
        assert_eq!(word(&also), expected, "codex: {in_codex}");
    }
}

#[test]
fn e17_t01_c3_a_patch_of_several_files_is_as_strict_as_its_strictest_file() {
    let codex_tool = agents::find("codex").unwrap();
    let protected = adapter::protected_files(&[codex_tool]);
    let two = codex(
        "apply_patch",
        r#"{"command":"*** Begin Patch\n*** Add File: src/a.rs\n+x\n*** Add File: .codex/hooks.json\n+{}\n*** End Patch\n"}"#,
    );
    assert_eq!(
        word(&decide(codex_tool, &two, &protected).unwrap()),
        "block"
    );
}

#[test]
fn e17_t01_c3_codex_cannot_ask_so_an_ask_is_a_block_and_it_says_deny() {
    let codex_tool = agents::find("codex").unwrap();
    assert!(!codex_tool.can_ask());
    let ask = Decision::Ask("why".to_owned());
    let turned = adapter::without_ask(ask, codex_tool.can_ask());
    assert!(matches!(turned, Decision::Block(_)));
    let text = codex_tool.decision_text(&turned);
    assert!(text.contains("\"permissionDecision\":\"deny\""), "{text}");
}

#[test]
fn e17_t02_c4_opencode_gives_the_same_decisions_as_claude_code_for_the_same_events() {
    let claude_code = agents::find("claude").unwrap();
    let opencode_tool = agents::find("opencode").unwrap();
    let protected = adapter::protected_files(&[claude_code, opencode_tool]);
    let events = [
        (
            claude("Bash", r#"{"command":"git status"}"#),
            opencode("shell", r#"{"command":"git status"}"#),
            "allow",
        ),
        (
            claude("Bash", r#"{"command":"git push origin work"}"#),
            opencode("shell", r#"{"command":"git push origin work"}"#),
            "ask",
        ),
        (
            claude("Bash", r#"{"command":"git push --force origin feature/x"}"#),
            opencode(
                "shell",
                r#"{"command":"git push --force origin feature/x"}"#,
            ),
            "block",
        ),
        (claude("Task", "{}"), opencode("subagent", "{}"), "block"),
        (
            claude("Read", r#"{"file_path":"a"}"#),
            opencode("read", r#"{"path":"a"}"#),
            "allow",
        ),
        (
            claude("Write", r#"{"file_path":"src/a.rs","content":"x"}"#),
            opencode("write", r#"{"path":"src/a.rs","content":"x"}"#),
            "allow",
        ),
        (
            claude(
                "Write",
                r#"{"file_path":".opencode/plugins/devflow.js","content":"x"}"#,
            ),
            opencode(
                "write",
                r#"{"path":".opencode/plugins/devflow.js","content":"x"}"#,
            ),
            "block",
        ),
        (
            claude("Write", r#"{"file_path":"opencode.json","content":"{}"}"#),
            opencode("write", r#"{"path":"opencode.json","content":"{}"}"#),
            "block",
        ),
    ];
    for (in_claude, in_opencode, expected) in events {
        let said = decide(claude_code, &in_claude, &protected).unwrap();
        let also = decide(opencode_tool, &in_opencode, &protected).unwrap();
        assert_eq!(word(&said), expected, "claude: {in_claude}");
        assert_eq!(word(&also), expected, "opencode: {in_opencode}");
    }
}

#[test]
fn e17_t02_c3_opencode_cannot_ask_so_an_ask_is_a_block_with_the_reason() {
    let opencode_tool = agents::find("opencode").unwrap();
    assert!(!opencode_tool.can_ask());
    let turned = adapter::without_ask(Decision::Ask("why".to_owned()), opencode_tool.can_ask());
    let Decision::Block(reason) = &turned else {
        unreachable!("an ask is a block: {turned:?}");
    };
    assert!(reason.starts_with("why"), "{reason}");
    assert!(opencode_tool.decision_text(&turned).contains("\"deny\""));
}
