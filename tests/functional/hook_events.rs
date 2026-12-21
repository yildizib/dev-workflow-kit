//! The other events of Claude Code: the start and the end of a session, what follows a command,
//! and the moment the agent wants to stop. The events are given as text.

use std::fs;
use std::io::{self, Write};
use std::process::Stdio;

use crate::hook_tool::quoted;
use crate::repository::TempDir;
use crate::task_verify::{GREEN, started, tests};

const FILE: &str = "docs/session.md";

fn project(name: &str) -> io::Result<TempDir> {
    let dir = started(name, &tests(&GREEN))?;
    fs::write(
        dir.path().join(".gitignore"),
        "/.devflow/bin/\n/reports/\ndocs/session.md\n",
    )?;
    dir.commit_all()?;
    Ok(dir)
}

/// What the hook `name` says to this event, and how it ended.
fn call(dir: &TempDir, name: &str, input: &str) -> io::Result<(Option<i32>, String)> {
    let mut child = dir
        .devflow_command(&["hook", name])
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

fn event(dir: &TempDir, name: &str, more: &str) -> String {
    let cwd = quoted(&dir.path().display().to_string());
    format!("{{\"session_id\":\"s-1\",\"cwd\":{cwd},\"hook_event_name\":\"{name}\"{more}}}")
}

fn shell(dir: &TempDir, command: &str) -> String {
    let more = format!(
        ",\"tool_name\":\"Bash\",\"tool_input\":{{\"command\":{}}}",
        quoted(command)
    );
    event(dir, "PostToolUse", &more)
}

fn run(dir: &TempDir, args: &[&str]) -> io::Result<String> {
    let output = dir.devflow_with_name(dir.path(), args)?;
    Ok(String::from_utf8_lossy(&[&output.stdout[..], &output.stderr[..]].concat()).into_owned())
}

#[test]
fn e07_t06_c1_a_session_starts_with_the_file_and_ends_with_a_stop_that_was_missing() {
    let dir = project("events-session").unwrap();
    run(&dir, &["session", "stop", "a trap in the check script"]).unwrap();
    let (code, text) = call(
        &dir,
        "session-start",
        &event(&dir, "SessionStart", ",\"source\":\"startup\""),
    )
    .unwrap();
    assert_eq!(code, Some(0), "{text}");
    let format =
        "{\"hookSpecificOutput\":{\"hookEventName\":\"SessionStart\",\"additionalContext\":\"";
    assert!(text.starts_with(format), "{text}");
    for part in [
        "The session file is as the state is now.",
        "Notes of the agent:\\n  a trap in the check script",
        "Branch: feature/E02-T01-card",
        "Next step: ",
    ] {
        assert!(text.contains(part), "{part}\n{text}");
    }
    assert_eq!(
        fs::read_to_string(dir.path().join(".git/devflow/session"))
            .unwrap()
            .lines()
            .next(),
        Some("1")
    );

    // The session ends and the agent has not stopped: the end does it, with the state of now.
    fs::write(dir.path().join("late.rs"), "x").unwrap();
    let (code, text) = call(
        &dir,
        "session-end",
        &event(&dir, "SessionEnd", ",\"reason\":\"exit\""),
    )
    .unwrap();
    assert_eq!((code, text.as_str()), (Some(0), ""));
    let file = fs::read_to_string(dir.path().join(FILE)).unwrap();
    assert!(
        file.contains("Session: 1\n") && file.contains("- late.rs\n"),
        "{file}"
    );
    assert!(file.ends_with("(none)\n"), "{file}");

    // The agent stopped with a note: the end does not write it again, and the note stays.
    fs::remove_file(dir.path().join("late.rs")).unwrap();
    run(&dir, &["session", "stop", "ruled out the bank"]).unwrap();
    let before = fs::read_to_string(dir.path().join(FILE)).unwrap();
    fs::write(dir.path().join("later.rs"), "x").unwrap();
    call(&dir, "session-end", &event(&dir, "SessionEnd", "")).unwrap();
    assert_eq!(fs::read_to_string(dir.path().join(FILE)).unwrap(), before);
    assert!(before.contains("- ruled out the bank\n"));
}

#[test]
fn e07_t06_c1_an_event_that_cannot_be_read_or_has_no_project_says_nothing() {
    let dir = project("events-quiet").unwrap();
    let elsewhere = TempDir::new("events-elsewhere").unwrap();
    for (name, input) in [
        ("session-start", "not json".to_owned()),
        ("session-end", String::new()),
        ("post-tool-use", "{".to_owned()),
        ("stop", "nothing".to_owned()),
        ("session-start", event(&elsewhere, "SessionStart", "")),
        ("stop", event(&elsewhere, "Stop", "")),
    ] {
        let (code, text) = call(&dir, name, &input).unwrap();
        assert_eq!((code, text.as_str()), (Some(0), ""), "{name}: {input}");
    }
    assert!(!elsewhere.path().join(FILE).exists());
}

#[test]
fn e07_t06_c2_after_a_pull_request_a_merge_or_a_finish_the_cleanup_and_the_next_step_are_named() {
    let dir = project("events-after").unwrap();
    let (code, text) = run(&dir, &["task", "verify"])
        .map(|text| (Some(0), text))
        .unwrap();
    assert_eq!(code, Some(0), "{text}");
    dir.commit_all().unwrap();
    let text = run(&dir, &["task", "finish"]).unwrap();
    assert!(text.contains("is completed"), "{text}");

    for command in [
        "devflow task finish",
        "gh pr merge 4 --squash",
        "gh pr create --title x",
        "rtk .devflow/bin/devflow sync push",
    ] {
        let (code, text) = call(&dir, "post-tool-use", &shell(&dir, command)).unwrap();
        assert_eq!(code, Some(0), "{command}: {text}");
        let format =
            "{\"hookSpecificOutput\":{\"hookEventName\":\"PostToolUse\",\"additionalContext\":\"";
        assert!(text.starts_with(format), "{command}: {text}");
        assert!(
            text.contains("`devflow task clean` removes what the finished tasks left"),
            "{command}: {text}"
        );
        assert!(
            text.contains("no new task starts before"),
            "{command}: {text}"
        );
    }
    // After the cleanup it names the next task.
    run(&dir, &["task", "clean"]).unwrap();
    let (_, text) = call(&dir, "post-tool-use", &shell(&dir, "devflow task finish")).unwrap();
    assert!(text.contains("`devflow task start E02-T02`"), "{text}");
    // Other commands, and other tools, are left alone.
    for command in ["git status", "cargo test", "devflow task verify"] {
        let (_, text) = call(&dir, "post-tool-use", &shell(&dir, command)).unwrap();
        assert_eq!(text, "", "{command}");
    }
    let other = event(
        &dir,
        "PostToolUse",
        ",\"tool_name\":\"Read\",\"tool_input\":{\"file_path\":\"x\"}",
    );
    assert_eq!(call(&dir, "post-tool-use", &other).unwrap().1, "");
}

#[test]
fn e07_t06_c3_a_task_with_work_and_without_its_proof_is_not_done() {
    let dir = project("events-stop").unwrap();
    // The task has work and no proof: the agent is told what is missing, once.
    let (code, text) = call(
        &dir,
        "stop",
        &event(&dir, "Stop", ",\"stop_hook_active\":false"),
    )
    .unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.starts_with("{\"decision\":\"block\",\"reason\":\"devflow: task E02-T01 has "),
        "{text}"
    );
    assert!(
        text.contains("no proof that is valid for the code of HEAD, so it is not done"),
        "{text}"
    );
    assert!(text.contains("Run `devflow task verify`"), "{text}");
    // It was told already: it may stop, and no loop begins.
    let again = event(&dir, "Stop", ",\"stop_hook_active\":true");
    assert_eq!(call(&dir, "stop", &again).unwrap().1, "");

    // With the proof for the code that it has, nothing is missing.
    let text = run(&dir, &["task", "verify"]).unwrap();
    assert!(text.contains("is verified"), "{text}");
    dir.commit_all().unwrap();
    assert_eq!(call(&dir, "stop", &event(&dir, "Stop", "")).unwrap().1, "");
    // New code makes the proof old: it is missing again.
    fs::write(dir.path().join("more.rs"), "x").unwrap();
    dir.commit_all().unwrap();
    assert!(
        call(&dir, "stop", &event(&dir, "Stop", ""))
            .unwrap()
            .1
            .contains("\"decision\":\"block\"")
    );
    // A branch that is no task branch has nothing to prove.
    dir.git(&["switch", "--quiet", "epic/E02-payment"]).unwrap();
    assert_eq!(call(&dir, "stop", &event(&dir, "Stop", "")).unwrap().1, "");
}
