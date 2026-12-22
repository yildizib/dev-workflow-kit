//! `devflow hook pre-tool-use`: what Claude Code asks before a tool of the agent. The events are
//! given as text; Claude Code itself is never started.

use std::fs;
use std::io::{self, Write};
use std::process::Stdio;

use crate::repository::TempDir;
use crate::task_verify::{GREEN, started, tests};

/// The text of `value` as a JSON string, with its quotes.
pub fn quoted(value: &str) -> String {
    let escaped = value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    format!("\"{escaped}\"")
}

/// An event as Claude Code gives it before a shell command.
pub fn shell(dir: &TempDir, command: &str) -> String {
    event(
        dir,
        "Bash",
        &format!("{{\"command\":{}}}", quoted(command)),
        Some("claude-opus-5-5[1m]"),
    )
}

pub fn event(dir: &TempDir, tool: &str, input: &str, model: Option<&str>) -> String {
    let model = model.map_or(String::new(), |model| {
        format!(",\"model\":{}", quoted(model))
    });
    format!(
        "{{\"session_id\":\"s-1\",\"cwd\":{},\"hook_event_name\":\"PreToolUse\",\"tool_name\":{},\"tool_input\":{input}{model}}}",
        quoted(&dir.path().display().to_string()),
        quoted(tool)
    )
}

/// What the hook said to this event, and how it ended.
fn ask_hook(dir: &TempDir, input: &str) -> io::Result<(Option<i32>, String)> {
    let mut child = dir
        .command(env!("CARGO_BIN_EXE_devflow"), dir.path())
        .args(["hook", "pre-tool-use"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(stdin) = child.stdin.as_mut() {
        stdin.write_all(input.as_bytes())?;
    }
    let output = child.wait_with_output()?;
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
    ))
}

/// `allow`, `ask`, `deny`, or `none` when the hook has no opinion; and the reason.
pub fn try_answer(dir: &TempDir, input: &str) -> io::Result<(String, String)> {
    let (code, text) = ask_hook(dir, input)?;
    // A decision is no failure.
    assert_eq!(code, Some(0), "{text}");
    if text.is_empty() {
        return Ok(("none".to_owned(), String::new()));
    }
    let format =
        "{\"hookSpecificOutput\":{\"hookEventName\":\"PreToolUse\",\"permissionDecision\":\"";
    let wrong = || io::Error::other(format!("not an answer of the hook: {text}"));
    let rest = text.strip_prefix(format).ok_or_else(wrong)?;
    let (word, rest) = rest
        .split_once("\",\"permissionDecisionReason\":\"")
        .ok_or_else(wrong)?;
    Ok((
        word.to_owned(),
        rest.trim_end().trim_end_matches("\"}}").to_owned(),
    ))
}

fn project(name: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet", "--initial-branch=work"])?;
    fs::write(dir.path().join("README"), "x")?;
    dir.commit_all()?;
    Ok(dir)
}

fn grant(dir: &TempDir, rights: &str) -> io::Result<()> {
    let folder = dir.path().join(".git/devflow");
    fs::create_dir_all(&folder)?;
    fs::write(folder.join("rights"), rights)
}

#[test]
fn e07_t03_c1_the_model_is_written_down_and_the_answer_has_the_format_of_claude_code() {
    let dir = project("tool-format").unwrap();
    let (word, why) = try_answer(&dir, &shell(&dir, "git status")).unwrap();
    assert_eq!(
        (word.as_str(), why.as_str()),
        (
            "allow",
            "devflow: the step is within the rights that were granted."
        )
    );
    // The name of the model, without the suffix, under the session.
    let model = fs::read_to_string(dir.path().join(".git/devflow/agent/s-1")).unwrap();
    assert_eq!(model, "claude-opus-5-5\n");

    let (word, why) = try_answer(&dir, &shell(&dir, "git push origin work")).unwrap();
    assert_eq!(word, "ask", "{why}");
    assert!(why.contains("devflow rights grant git:push"), "{why}");
    let (word, why) = try_answer(&dir, &shell(&dir, "git push --force origin feature/x")).unwrap();
    assert_eq!(word, "deny", "{why}");
    assert!(why.contains("force push"), "{why}");
    // A command with quotes and new lines comes back as one valid JSON string.
    let (word, why) = try_answer(&dir, &shell(&dir, "git commit -m \"a\nb\"")).unwrap();
    assert_eq!(word, "ask", "{why}");
    // The model of a later command counts: it is followed.
    let input = event(
        &dir,
        "Bash",
        "{\"command\":\"git status\"}",
        Some("claude-fable-5-2"),
    );
    try_answer(&dir, &input).unwrap();
    assert_eq!(
        fs::read_to_string(dir.path().join(".git/devflow/agent/s-1")).unwrap(),
        "claude-fable-5-2\n"
    );
}

#[test]
fn e16_t04_c3_the_hook_reads_and_answers_through_the_adapter_of_claude_code() {
    let dir = project("tool-adapter").unwrap();
    let edit = event(
        &dir,
        "Write",
        "{\"file_path\":\".claude/settings.json\",\"content\":\"{}\"}",
        Some("claude-opus-5-5"),
    );
    let (word, why) = try_answer(&dir, &edit).unwrap();
    assert_eq!(word, "deny", "{why}");
    let task = event(&dir, "Task", "{}", Some("claude-opus-5-5"));
    let (word, why) = try_answer(&dir, &task).unwrap();
    assert_eq!(word, "deny", "{why}");
    let (word, why) = try_answer(&dir, &shell(&dir, "git status")).unwrap();
    assert_eq!(word, "allow", "{why}");
}

#[test]
fn e07_t03_c2_what_devflow_cannot_read_or_does_not_know_is_never_allowed() {
    let dir = project("tool-closed").unwrap();
    for (what, input) in [
        ("garbage", "not json".to_owned()),
        ("empty", String::new()),
        (
            "no tool",
            format!(
                "{{\"session_id\":\"s-1\",\"model\":\"m\",\"cwd\":{}}}",
                quoted(&dir.path().display().to_string())
            ),
        ),
        (
            "unknown tool",
            event(&dir, "Teleport", "{}", Some("claude-opus-5-5")),
        ),
        (
            "mcp tool",
            event(&dir, "mcp__x__write", "{}", Some("claude-opus-5-5")),
        ),
        (
            "no model",
            event(&dir, "Bash", "{\"command\":\"git status\"}", None),
        ),
        (
            "no command",
            event(&dir, "Bash", "{}", Some("claude-opus-5-5")),
        ),
        (
            "unsafe session",
            shell(&dir, "git status").replace("\"s-1\"", "\"../x\""),
        ),
        ("substitution", shell(&dir, "git push $(echo origin)")),
    ] {
        let (word, why) = try_answer(&dir, &input).unwrap();
        assert_eq!(word, "ask", "{what}: {why}");
        assert!(!why.is_empty(), "{what}");
    }
    // Nothing was written for what was not understood, and nothing outside the git folder.
    assert!(
        !dir.path().join(".git/devflow/agent/s-1").exists()
            || fs::read_to_string(dir.path().join(".git/devflow/agent/s-1"))
                .unwrap()
                .starts_with("claude-opus-5-5")
    );
    assert!(!dir.path().join(".git/x").exists() && !dir.path().join(".git/devflow/x").exists());
    assert_eq!(dir.git_answer(&["status", "--porcelain"]).unwrap(), "");
    // The tools that only look are no business of the hook.
    for tool in ["Read", "Grep", "Glob"] {
        let (word, _) =
            try_answer(&dir, &event(&dir, tool, "{}", Some("claude-opus-5-5"))).unwrap();
        assert_eq!(word, "none", "{tool}");
    }
}

#[test]
fn e07_t03_c3_a_tool_that_starts_another_agent_is_denied() {
    let dir = project("tool-agents").unwrap();
    for tool in ["Task", "Agent"] {
        let input = event(&dir, tool, "{\"prompt\":\"x\"}", Some("claude-opus-5-5"));
        let (word, why) = try_answer(&dir, &input).unwrap();
        assert_eq!(word, "deny", "{tool}");
        assert!(why.contains("one agent works here"), "{why}");
    }
    // Also when the rest of the event is not usable: there is nothing to think about.
    let (word, _) = try_answer(&dir, "{\"tool_name\":\"Task\"}").unwrap();
    assert_eq!(word, "deny");
}

#[test]
fn e07_t03_c4_a_session_is_walked_through_the_hook_from_the_start_to_the_finish() {
    let dir = started("tool-walk", &tests(&GREEN)).unwrap();
    let branch = "feature/E02-T01-card";
    let say = |command: &str| try_answer(&dir, &shell(&dir, command)).unwrap();

    // Without a right the steps of the loop are asked; looking and verifying are not.
    assert_eq!(say("devflow task verify").0, "allow");
    assert_eq!(say("devflow status").0, "allow");
    assert_eq!(say("devflow task start E02-T02").0, "ask");
    assert_eq!(say("git commit -m 'E02-T01: x'").0, "ask");

    // With the rights granted, a push still stops while the proof is missing.
    grant(&dir, "git:commit\ngit:push\ngit:pull\n").unwrap();
    assert_eq!(say("git commit -m 'E02-T01: x'").0, "allow");
    let (word, why) = say(&format!("git push origin {branch}"));
    assert_eq!(word, "deny", "{why}");
    assert!(
        why.contains("the proof of E02-T01 is missing") && why.contains("devflow task verify"),
        "{why}"
    );

    // The task is verified and the proof is committed: the push passes, with its right only.
    let output = dir.devflow(dir.path(), &["task", "verify"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    dir.commit_all().unwrap();
    assert_eq!(say(&format!("git push origin {branch}")).0, "allow");
    grant(&dir, "git:commit\ngit:pull\n").unwrap();
    assert_eq!(say(&format!("git push origin {branch}")).0, "ask");

    // Finishing needs three rights, and the next task one more, on the way.
    grant(&dir, "git:push\npull-request:open\npull-request:merge\n").unwrap();
    let (word, why) = say("devflow task finish");
    assert_eq!(word, "ask", "{why}");
    assert!(why.contains("issue:close"), "{why}");
    grant(
        &dir,
        "git:push\npull-request:open\npull-request:merge\nissue:close\n",
    )
    .unwrap();
    assert_eq!(say("devflow task finish").0, "allow");
    assert_eq!(say("devflow task clean").0, "ask");
    grant(
        &dir,
        "git:push\npull-request:open\npull-request:merge\nissue:close\ncleanup:delete\nissue:open\n",
    ).unwrap();
    assert_eq!(say("devflow task clean").0, "allow");
    assert_eq!(say("devflow task start E02-T02").0, "allow");
    // What no right opens stays closed.
    assert_eq!(say("git push --force").0, "deny");
    assert_eq!(say("devflow rights grant git").0, "ask");
}
