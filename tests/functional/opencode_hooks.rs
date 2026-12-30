//! `devflow setup opencode`, what `setup check` and `status` say of the plugin of OpenCode, and the
//! hook as the plugin calls it.

use std::fs;
use std::io::{self, Write};
use std::process::Stdio;

use crate::repository::TempDir;

const PLUGIN: &str = ".opencode/plugins/devflow.js";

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

fn plugin(dir: &TempDir) -> io::Result<String> {
    fs::read_to_string(dir.path().join(PLUGIN))
}

/// What `devflow hook <event> opencode` answers to an event that the plugin gives it.
fn hook(dir: &TempDir, event: &str, input: &str) -> io::Result<String> {
    let mut child = dir
        .command(env!("CARGO_BIN_EXE_devflow"), dir.path())
        .args(["hook", event, "opencode"])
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
        "{{\"session_id\":\"ses_1\",\"model\":\"claude-sonnet-5-5\",\"cwd\":{:?},\"tool_name\":\"{tool}\",\"tool_input\":{input}}}",
        dir.path().display().to_string()
    )
}

#[test]
fn e17_t02_c1_the_plugin_is_written_a_second_run_changes_nothing_and_remove_takes_it_away() {
    let dir = project("opencode-install").unwrap();
    let (code, text) = run(&dir, &["setup", "opencode"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains(PLUGIN), "{text}");
    let first = plugin(&dir).unwrap();
    assert!(first.starts_with("// devflow:plugin"), "{first}");
    assert!(first.contains("devflow hook ${name} opencode"), "{first}");
    assert!(first.contains("execute.before"), "{first}");
    let (_, text) = run(&dir, &["setup", "opencode"]).unwrap();
    assert!(
        text.contains("has the hooks of devflow already; nothing was changed."),
        "{text}"
    );
    assert_eq!(plugin(&dir).unwrap(), first);

    let (code, text) = run(&dir, &["setup", "opencode", "--remove"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(!dir.path().join(PLUGIN).exists());
    let (_, text) = run(&dir, &["setup", "opencode", "--remove"]).unwrap();
    assert!(text.contains("nothing to take away"), "{text}");
}

#[test]
fn e17_t02_c1_a_file_that_devflow_did_not_write_is_never_overwritten_or_removed() {
    let dir = project("opencode-foreign").unwrap();
    fs::create_dir_all(dir.path().join(".opencode/plugins")).unwrap();
    let mine = "export default { id: \"mine\" }\n";
    fs::write(dir.path().join(PLUGIN), mine).unwrap();
    for args in [
        &["setup", "opencode"][..],
        &["setup", "opencode", "--remove"],
    ] {
        let (code, text) = run(&dir, args).unwrap();
        assert_eq!(code, Some(1), "{text}");
        assert!(text.contains("Nothing was changed"), "{text}");
        assert_eq!(plugin(&dir).unwrap(), mine);
    }
}

#[test]
fn e17_t02_c4_status_and_setup_check_report_the_plugin_and_what_is_not_held() {
    let dir = project("opencode-status").unwrap();
    let (_, text) = run(&dir, &["status"]).unwrap();
    assert!(text.contains("`devflow setup opencode`"), "{text}");
    run(&dir, &["setup", "opencode"]).unwrap();
    let (_, text) = run(&dir, &["status"]).unwrap();
    assert!(text.contains("OpenCode"), "{text}");
    assert!(text.contains("no event for a stop"), "{text}");
    let (_, text) = run(&dir, &["setup", "check"]).unwrap();
    let part = text.find("Agent OpenCode").expect(&text);
    assert!(text[part..].contains("in place"), "{text}");
    let note = text
        .lines()
        .find(|line| line.trim_start().starts_with("opencode"))
        .expect(&text);
    assert!(note.contains("only blocks"), "{note}");
}

#[test]
fn e17_t02_c2_the_hook_answers_a_block_for_the_plugin_to_throw() {
    let dir = project("opencode-hook").unwrap();
    let said = hook(
        &dir,
        "pre-tool-use",
        &event(&dir, "shell", r#"{"command":"git push origin work"}"#),
    )
    .unwrap();
    assert!(said.contains("\"permissionDecision\":\"deny\""), "{said}");
    assert!(said.contains("permissionDecisionReason"), "{said}");
    let said = hook(
        &dir,
        "pre-tool-use",
        &event(&dir, "shell", r#"{"command":"git status"}"#),
    )
    .unwrap();
    assert_eq!(said, "");
    let said = hook(
        &dir,
        "pre-tool-use",
        &event(&dir, "write", r#"{"path":"opencode.json","content":"{}"}"#),
    )
    .unwrap();
    assert!(said.contains("\"permissionDecision\":\"deny\""), "{said}");
    let said = hook(
        &dir,
        "pre-tool-use",
        &event(&dir, "write", r#"{"path":"src/a.rs","content":"x"}"#),
    )
    .unwrap();
    assert_eq!(said, "");
    let model = dir.path().join(".git/devflow/agent/ses_1");
    assert_eq!(
        fs::read_to_string(model).unwrap().trim(),
        "claude-sonnet-5-5"
    );
}
