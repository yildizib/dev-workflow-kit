use std::fs;
use std::io;
use std::process::Output;

use crate::hook_branches::{assert_stopped, git, project};
use crate::repository::TempDir;

#[test]
fn e03_t02_c1_a_commit_without_the_id_of_its_branch_is_stopped() {
    let dir = project("message-id").unwrap();
    for (branch, id) in [
        ("feature/E03-T02-card", "E03-T02"),
        ("epic/E03-payment", "E03"),
        ("hotfix/E09-crash", "E09"),
    ] {
        dir.git(&["checkout", "--quiet", "-b", branch, "develop"])
            .unwrap();
        let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
        let commit = |message: &str| {
            let args = ["commit", "--quiet", "--allow-empty", "--message", message];
            git(&dir, &args)
        };
        let output = commit("Add a card").unwrap();
        assert_stopped(&dir, &output, &format!("`{id}: <what"), &head).unwrap();
        let output = commit(&format!("{id}: Add a card")).unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
    }
}

#[test]
fn e03_t02_c1_a_merge_and_a_document_branch_need_no_id() {
    let dir = project("message-merge").unwrap();
    let empty = ["commit", "--quiet", "--allow-empty", "--message"];
    dir.git(&["checkout", "--quiet", "-b", "docs/idea"])
        .unwrap();
    let output = git(&dir, &[&empty[..], &["Write an idea down"]].concat()).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let feature = "feature/E03-T02-card";
    dir.git(&["checkout", "--quiet", "-b", feature, "develop"])
        .unwrap();
    let output = git(&dir, &["merge", "--no-ff", "--no-edit", "docs/idea"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}

#[test]
fn e03_t02_c2_a_commit_of_the_agent_without_its_tag_is_stopped() {
    let dir = project("message-tag").unwrap();
    dir.git(&["checkout", "--quiet", "-b", "feature/E03-T02-card"])
        .unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let commit = |end: &str, is_agent: bool| {
        let mut command = dir.command("git", dir.path());
        command
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(["commit", "--quiet", "--allow-empty"])
            .args(["--message=E03-T02: Add a card", "--message", end]);
        if is_agent {
            command.env("CLAUDE_CODE_CHILD_SESSION", "1");
        }
        command.output()
    };
    let output = commit("done", true).unwrap();
    assert_stopped(&dir, &output, "AI-<vendor>-<model>", &head).unwrap();
    for (end, is_agent) in [("AI-Anthropic-claude-opus-5-5", true), ("done", false)] {
        let output = commit(end, is_agent).unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
    }
}

/// A project on a task branch, with `model` recorded for the session `s-1`.
fn recorded(name: &str, model: Option<&str>) -> io::Result<TempDir> {
    let dir = project(name)?;
    dir.git(&["checkout", "--quiet", "-b", "feature/E24-T03-card"])?;
    if let Some(model) = model {
        record(&dir, model)?;
    }
    Ok(dir)
}

fn record(dir: &TempDir, model: &str) -> io::Result<()> {
    let folder = dir.path().join(".git/devflow/agent");
    fs::create_dir_all(&folder)?;
    fs::write(folder.join("s-1"), format!("{model}\n"))
}

/// Commits with the tag `end`, as the agent of the session `s-1` or as the developer.
fn tagged_commit(dir: &TempDir, end: &str, is_agent: bool) -> io::Result<Output> {
    let mut command = dir.command("git", dir.path());
    command
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .args(["commit", "--quiet", "--allow-empty"])
        .args(["--message=E24-T03: Add a card", "--message", end])
        .env("CLAUDE_CODE_SESSION_ID", "s-1");
    if is_agent {
        command.env("CLAUDE_CODE_CHILD_SESSION", "1");
    }
    command.output()
}

#[test]
fn e24_t03_c1_a_tag_that_is_not_the_recorded_model_is_refused_and_names_both() -> io::Result<()> {
    let dir = recorded("model-tag", Some("claude-sonnet-5-5"))?;
    let head = dir.git_answer(&["rev-parse", "HEAD"])?;
    let output = tagged_commit(&dir, "AI-Anthropic-claude-opus-5-5", true)?;
    assert_stopped(&dir, &output, "AI-Anthropic-claude-opus-5-5", &head)?;
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains("claude-sonnet-5-5"), "{said}");
    let output = tagged_commit(&dir, "AI-Anthropic-claude-sonnet-5-5", true)?;
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    Ok(())
}

#[test]
fn e24_t03_c2_after_the_model_changed_the_old_tag_is_refused() -> io::Result<()> {
    let dir = recorded("model-change", Some("claude-sonnet-5-5"))?;
    let output = tagged_commit(&dir, "AI-Anthropic-claude-sonnet-5-5", true)?;
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    record(&dir, "claude-opus-5-5")?;
    let head = dir.git_answer(&["rev-parse", "HEAD"])?;
    let output = tagged_commit(&dir, "AI-Anthropic-claude-sonnet-5-5", true)?;
    assert_stopped(&dir, &output, "claude-opus-5-5", &head)?;
    let output = tagged_commit(&dir, "AI-Anthropic-claude-opus-5-5", true)?;
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    Ok(())
}

#[test]
fn e24_t03_c3_without_a_record_or_for_the_developer_the_tag_is_not_compared() -> io::Result<()> {
    let dir = recorded("model-none", None)?;
    let output = tagged_commit(&dir, "AI-Anthropic-claude-opus-5-5", true)?;
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    record(&dir, "claude-sonnet-5-5")?;
    let output = tagged_commit(&dir, "done", false)?;
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    Ok(())
}
