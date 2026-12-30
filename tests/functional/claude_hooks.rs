//! `devflow setup claude`, and what `setup check` and `status` say of the hooks of Claude Code.

use std::fs;
use std::io;

use crate::repository::TempDir;

const SETTINGS: &str = ".claude/settings.json";

const MINE: &str = r#"{
  "model": "x",
  "permissions": {"allow": ["Bash(ls)"]},
  "hooks": {
    "PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "my-lint"}]}]
  }
}
"#;

/// A project with a configuration, so that `setup check` can run.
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

fn settings(dir: &TempDir) -> io::Result<String> {
    fs::read_to_string(dir.path().join(SETTINGS))
}

#[test]
fn e07_t07_c1_the_hooks_are_written_beside_what_is_there_and_a_second_run_changes_nothing() {
    let dir = project("claude-install").unwrap();
    let (code, text) = run(&dir, &["setup", "claude"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("PreToolUse, PostToolUse, Stop, SessionStart, SessionEnd"),
        "{text}"
    );
    assert!(
        text.contains("start a new session of Claude Code"),
        "{text}"
    );
    let first = settings(&dir).unwrap();
    for hook in [
        "pre-tool-use",
        "post-tool-use",
        "stop",
        "session-start",
        "session-end",
    ] {
        assert!(
            first.contains(&format!("devflow hook {hook}")),
            "{hook}\n{first}"
        );
    }
    let (code, text) = run(&dir, &["setup", "claude"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("has the hooks of devflow already; nothing was changed."),
        "{text}"
    );
    assert_eq!(settings(&dir).unwrap(), first);

    // What the project has stays, also the hook of the same event.
    fs::write(dir.path().join(SETTINGS), MINE).unwrap();
    run(&dir, &["setup", "claude"]).unwrap();
    let with = settings(&dir).unwrap();
    for kept in ["\"model\": \"x\"", "Bash(ls)", "\"my-lint\""] {
        assert!(with.contains(kept), "{kept}\n{with}");
    }
    run(&dir, &["setup", "claude"]).unwrap();
    assert_eq!(settings(&dir).unwrap(), with);

    // Taking away only its own.
    let (code, text) = run(&dir, &["setup", "claude", "--remove"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let without = settings(&dir).unwrap();
    assert!(
        !without.contains("devflow hook")
            && without.contains("\"my-lint\"")
            && without.contains("Bash(ls)"),
        "{without}"
    );
    let (_, text) = run(&dir, &["setup", "claude", "--remove"]).unwrap();
    assert!(
        text.contains("has none of the hooks of devflow already"),
        "{text}"
    );
}

#[test]
fn e07_t07_c1_a_file_that_is_not_understood_is_never_overwritten() {
    let dir = project("claude-broken").unwrap();
    for broken in ["not json", "[1]", "{\"hooks\":[]}"] {
        fs::create_dir_all(dir.path().join(".claude")).unwrap();
        fs::write(dir.path().join(SETTINGS), broken).unwrap();
        for args in [&["setup", "claude"][..], &["setup", "claude", "--remove"]] {
            let (code, text) = run(&dir, args).unwrap();
            assert_eq!(code, Some(1), "{broken}: {text}");
            assert!(
                text.contains("is not understood") && text.contains("Nothing was changed"),
                "{text}"
            );
            assert_eq!(settings(&dir).unwrap(), broken);
        }
    }
    let (code, text) = run(&dir, &["setup", "claude", "--other"]).unwrap();
    assert_eq!(code, Some(2), "{text}");
}

/// Runs `devflow setup check` with a stand-in `claude` in the path that answers `said`; none when
/// `said` is `None`.
fn check(dir: &TempDir, said: Option<&str>) -> io::Result<String> {
    let bin = dir.path().join("bin");
    let nothing = dir.path().join("nothing");
    fs::create_dir_all(&nothing)?;
    let first = match said {
        Some(said) => {
            dir.script("bin/claude", &format!("#!/bin/sh\necho '{said}'\n"))?;
            bin
        }
        None => nothing,
    };
    let output = dir
        .command(env!("CARGO_BIN_EXE_devflow"), dir.path())
        .args(["setup", "check"])
        .env("PATH", format!("{}:/usr/bin:/bin", first.display()))
        .output()?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn line(text: &str, name: &str) -> String {
    let found = text
        .lines()
        .find_map(|line| line.trim_start().strip_prefix(name));
    found.map(|rest| rest.trim().to_owned()).unwrap_or_default()
}

#[test]
fn e07_t07_c2_setup_check_says_whether_the_hooks_and_claude_code_are_in_place() {
    let dir = project("claude-check").unwrap();
    let text = check(&dir, Some("2.1.352 (Claude Code)")).unwrap();
    let hooks = line(&text, "agent hooks");
    assert!(
        hooks
            .starts_with("not set up for PreToolUse, PostToolUse, Stop, SessionStart, SessionEnd."),
        "{text}"
    );
    assert!(
        hooks.contains("`devflow setup claude` writes them"),
        "{text}"
    );
    assert_eq!(line(&text, "claude code"), "2.1.352 is 2.1.345 or later");

    run(&dir, &["setup", "claude"]).unwrap();
    let text = check(&dir, Some("2.1.345")).unwrap();
    assert_eq!(line(&text, "agent hooks"), "in place", "{text}");
    assert_eq!(line(&text, "claude code"), "2.1.345 is 2.1.345 or later");
    // One hook gone: the others are not enough.
    let current = settings(&dir).unwrap();
    fs::write(
        dir.path().join(SETTINGS),
        current.replace("devflow hook stop", "devflow hook stopped"),
    )
    .unwrap();
    let text = check(&dir, Some("2.1.352")).unwrap();
    assert!(
        line(&text, "agent hooks").starts_with("not set up for Stop."),
        "{text}"
    );

    let old = check(&dir, Some("2.1.344 (Claude Code)")).unwrap();
    assert!(
        line(&old, "claude code").contains("2.1.344 is older than 2.1.345"),
        "{old}"
    );
    assert!(
        line(&old, "claude code").contains("Update Claude Code."),
        "{old}"
    );
    let none = check(&dir, None).unwrap();
    assert!(
        line(&none, "claude code").starts_with("not found, so its version is not checked"),
        "{none}"
    );
    let odd = check(&dir, Some("hello")).unwrap();
    assert!(
        line(&odd, "claude code").contains("which is no version"),
        "{odd}"
    );
}

#[test]
fn e07_t07_c2_status_says_that_rights_are_not_enforced_without_an_adapter() {
    let dir = project("claude-status").unwrap();
    let (code, text) = run(&dir, &["status"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("Agent: the hooks of Claude Code, Codex and OpenCode are not set up, so the rights are enforced in no tool (`devflow setup claude`, `devflow setup codex` or `devflow setup opencode` sets them up)."), "{text}");
    run(&dir, &["setup", "claude"]).unwrap();
    let (_, text) = run(&dir, &["status"]).unwrap();
    assert!(text.contains("Agent: the hooks of Claude Code are in place, so the rights are enforced there; those of Codex and OpenCode are not set up (`devflow setup codex` or `devflow setup opencode` sets them up), and in a tool without an adapter the rights are not enforced either:"), "{text}");
    assert!(
        text.contains("only the quality gates of the git hooks and of the devflow commands hold."),
        "{text}"
    );
}

#[test]
fn e16_t05_c2_setup_check_reports_each_adapter_in_a_part_of_its_own() {
    let dir = project("adapter-check").unwrap();
    let text = check(&dir, Some("2.1.352 (Claude Code)")).unwrap();
    let part = text.find("Agent Claude Code").expect(&text);
    let hooks = text.find("agent hooks").expect(&text);
    let version = text.find("claude code").expect(&text);
    assert!(part < hooks && hooks < version, "{text}");
    assert_eq!(line(&text, "claude code"), "2.1.352 is 2.1.345 or later");
}

#[test]
fn e16_t05_c3_status_names_the_adapters_whose_hooks_are_set_up_or_not() {
    let dir = project("adapter-status").unwrap();
    let (_, text) = run(&dir, &["status"]).unwrap();
    assert!(
        text.contains("rights are enforced in no tool (`devflow setup claude`, `devflow setup codex` or `devflow setup opencode` sets them up)"),
        "{text}"
    );
    run(&dir, &["setup", "claude"]).unwrap();
    let (_, text) = run(&dir, &["status"]).unwrap();
    assert!(
        text.contains("the hooks of Claude Code are in place, so the rights are enforced there"),
        "{text}"
    );
}

#[test]
fn e16_t05_c1_setup_runs_the_adapter_with_that_name_and_refuses_others() {
    let dir = project("adapter-setup").unwrap();
    let (code, text) = run(&dir, &["setup", "claude"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("The hooks of devflow are in .claude/settings.json"),
        "{text}"
    );
    let (code, text) = run(&dir, &["setup", "mystery"]).unwrap();
    assert_ne!(code, Some(0), "{text}");
    assert!(
        text.contains("the agents are: claude, codex, opencode"),
        "{text}"
    );
}
