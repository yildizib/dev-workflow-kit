//! `devflow setup codex`, what `setup check` and `status` say of the hooks of Codex, and the hook
//! as Codex calls it.

use std::fs;
use std::io::{self, Write};
use std::process::Stdio;

use crate::repository::TempDir;

const HOOKS: &str = ".codex/hooks.json";

const MINE: &str = r#"{
  "hooks": {
    "PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "my-lint"}]}]
  }
}
"#;

fn project(name: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet"])?;
    fs::create_dir_all(dir.path().join(".devflow"))?;
    fs::write(
        dir.path().join(".devflow/config.yml"),
        "checks:\n  format: test -d .\n",
    )?;
    fs::write(dir.path().join("README"), "x")?;
    dir.commit_all()?;
    Ok(dir)
}

fn run(dir: &TempDir, args: &[&str]) -> io::Result<(Option<i32>, String)> {
    let output = dir.devflow(dir.path(), args)?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    ))
}

fn hooks(dir: &TempDir) -> io::Result<String> {
    fs::read_to_string(dir.path().join(HOOKS))
}

/// What `devflow hook <event> codex` answers to an event that Codex gives on its standard input.
fn hook(dir: &TempDir, event: &str, input: &str) -> io::Result<String> {
    let mut child = dir
        .command(env!("CARGO_BIN_EXE_devflow"), dir.path())
        .args(["hook", event, "codex"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(input.as_bytes())?;
    }
    let output = child.wait_with_output()?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn event(dir: &TempDir, tool: &str, input: &str) -> String {
    format!(
        "{{\"session_id\":\"s-1\",\"model\":\"gpt\",\"cwd\":{:?},\"hook_event_name\":\"PreToolUse\",\"tool_name\":\"{tool}\",\"tool_input\":{input}}}",
        dir.path().display().to_string()
    )
}

/// What the hook answers to Codex before this command line.
pub fn before_a_command(dir: &TempDir, command: &str) -> io::Result<String> {
    let input = format!("{{\"command\":{command:?}}}");
    hook(dir, "pre-tool-use", &event(dir, "Bash", &input))
}

#[test]
fn e17_t01_c2_the_hooks_are_written_beside_what_is_there_and_a_second_run_changes_nothing() {
    let dir = project("codex-install").unwrap();
    let (code, text) = run(&dir, &["setup", "codex"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("PreToolUse, PostToolUse, Stop, SessionStart, SessionEnd"),
        "{text}"
    );
    let first = hooks(&dir).unwrap();
    for name in [
        "pre-tool-use",
        "post-tool-use",
        "stop",
        "session-start",
        "session-end",
    ] {
        assert!(
            first.contains(&format!("devflow hook {name} codex")),
            "{name}\n{first}"
        );
    }
    assert!(first.contains("git rev-parse --show-toplevel"), "{first}");
    let (_, text) = run(&dir, &["setup", "codex"]).unwrap();
    assert!(
        text.contains("has the hooks of devflow already; nothing was changed."),
        "{text}"
    );
    assert_eq!(hooks(&dir).unwrap(), first);

    fs::write(dir.path().join(HOOKS), MINE).unwrap();
    run(&dir, &["setup", "codex"]).unwrap();
    let with = hooks(&dir).unwrap();
    assert!(
        with.contains("\"my-lint\"") && with.contains("devflow hook"),
        "{with}"
    );
    run(&dir, &["setup", "codex"]).unwrap();
    assert_eq!(hooks(&dir).unwrap(), with);

    let (code, text) = run(&dir, &["setup", "codex", "--remove"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let without = hooks(&dir).unwrap();
    assert!(
        !without.contains("devflow hook") && without.contains("\"my-lint\""),
        "{without}"
    );
}

#[test]
fn e17_t01_c2_a_file_that_is_not_understood_is_never_overwritten() {
    let dir = project("codex-broken").unwrap();
    fs::create_dir_all(dir.path().join(".codex")).unwrap();
    for broken in ["not json", "[1]", "{\"hooks\":[]}"] {
        fs::write(dir.path().join(HOOKS), broken).unwrap();
        for args in [&["setup", "codex"][..], &["setup", "codex", "--remove"]] {
            let (code, text) = run(&dir, args).unwrap();
            assert_eq!(code, Some(1), "{broken}: {text}");
            assert!(text.contains("Nothing was changed"), "{text}");
            assert_eq!(hooks(&dir).unwrap(), broken);
        }
    }
}

#[test]
fn e17_t01_c4_status_and_setup_check_report_the_hooks_and_say_that_trust_is_needed() {
    let dir = project("codex-status").unwrap();
    let (_, text) = run(&dir, &["status"]).unwrap();
    assert!(
        text.contains("Codex") && text.contains("`devflow setup codex`"),
        "{text}"
    );
    run(&dir, &["setup", "codex"]).unwrap();
    let (_, text) = run(&dir, &["status"]).unwrap();
    assert!(text.contains("the hooks of Codex are in place"), "{text}");
    assert!(
        text.contains("reviewed and trusted them in `/hooks`"),
        "{text}"
    );
    assert!(text.contains("short timeout"), "{text}");

    let (_, text) = run(&dir, &["setup", "check"]).unwrap();
    let part = text.find("Agent Codex").expect(&text);
    let state = text[part..].find("agent hooks").expect(&text);
    assert!(text[part + state..].contains("in place"), "{text}");
    let note = text
        .lines()
        .find(|line| line.trim_start().starts_with("codex"))
        .expect(&text);
    assert!(
        note.contains("/hooks") && note.contains("short timeout"),
        "{note}"
    );
}

#[test]
fn e17_t01_c1_the_hook_answers_in_the_format_of_codex_and_an_ask_is_a_deny() {
    let dir = project("codex-hook").unwrap();
    // A push without the right is asked; Codex cannot ask, so it is denied.
    let said = hook(
        &dir,
        "pre-tool-use",
        &event(&dir, "Bash", r#"{"command":"git push origin work"}"#),
    )
    .unwrap();
    assert!(said.contains("\"permissionDecision\":\"deny\""), "{said}");
    assert!(!said.contains("\"ask\""), "{said}");
    // A harmless command has no answer.
    let said = hook(
        &dir,
        "pre-tool-use",
        &event(&dir, "Bash", r#"{"command":"git status"}"#),
    )
    .unwrap();
    assert_eq!(said, "");
    // The hooks file of Codex is not changed by a patch.
    let patch =
        r#"{"command":"*** Begin Patch\n*** Add File: .codex/hooks.json\n+{}\n*** End Patch\n"}"#;
    let said = hook(&dir, "pre-tool-use", &event(&dir, "apply_patch", patch)).unwrap();
    assert!(said.contains("\"permissionDecision\":\"deny\""), "{said}");
    let patch = r#"{"command":"*** Begin Patch\n*** Add File: src/a.rs\n+x\n*** End Patch\n"}"#;
    let said = hook(&dir, "pre-tool-use", &event(&dir, "apply_patch", patch)).unwrap();
    assert_eq!(said, "");
    // The event names the model; it is written down under the session.
    let model = dir.path().join(".git/devflow/agent/s-1");
    assert_eq!(fs::read_to_string(model).unwrap().trim(), "gpt");
}

#[test]
fn e17_t01_c1_a_hook_that_names_no_known_tool_is_refused() {
    let dir = project("codex-unknown").unwrap();
    let (code, text) = run(&dir, &["hook", "pre-tool-use", "nothing"]).unwrap();
    assert_ne!(code, Some(0), "{text}");
    assert!(
        text.contains("the agents are: claude, codex, opencode"),
        "{text}"
    );
}

#[test]
fn e17_t04_c4_setup_check_shows_the_proof_of_a_tool_with_no_mark_and_warns_when_there_is_none() {
    let dir = project("terminal-proof").unwrap();
    let (_, text) = run(&dir, &["setup", "check"]).unwrap();
    let after = |name: &str| {
        let at = text.find(name).expect(&text);
        let rest = &text[at..];
        let end = rest[1..].find("  Agent ").map_or(rest.len(), |at| at + 1);
        rest[..end].to_owned()
    };
    // Both tools were shown in a real session: the evidence stands in place of a warning.
    for (agent, tool) in [("Agent Codex", "Codex"), ("Agent OpenCode", "OpenCode")] {
        let part = after(agent);
        assert!(
            part.contains(&format!("shown in a real session of {tool}"))
                && !part.contains("warning:"),
            "{part}"
        );
    }
    // Claude Code sets a mark and needs neither.
    assert!(
        !after("Agent Claude Code").contains("agent terminal"),
        "{text}"
    );
}
