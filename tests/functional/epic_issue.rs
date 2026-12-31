//! `devflow epic start --approved` and the issue of the epic. A stand-in `gh` answers.

use std::fs;
use std::io;

use crate::epic_start::{FOLDER, PLAN, TAG, fill, project, start};
use crate::repository::TempDir;

/// Answers as `GH_MODE` says: `down` does not answer, `nocreate` cannot open an issue, anything
/// else works. Every call is written down with its arguments one by one.
const GH: &str = r#"#!/bin/sh
printf '%s|' "$@" >> "$GH_LOG"; echo >> "$GH_LOG"
case "$1 $2" in
  "repo view")
    if [ "$GH_MODE" = down ]; then echo "error connecting to api.github.com" >&2; exit 1; fi
    echo me/shop ;;
  "issue create")
    if [ "$GH_MODE" = nocreate ]; then echo "boom" >&2; exit 1; fi
    n=$(cat "$GH_COUNT" 2>/dev/null || echo 0); n=$((n+1)); echo $n > "$GH_COUNT"
    echo "https://github.com/me/shop/issues/$n" ;;
esac
"#;

const TRACKED: &str = "trackers: github\n";

/// A plan on `develop` with a remote and the stand-in `gh`, and the epic E02 opened and filled in.
fn filled(name: &str, config: &str) -> io::Result<TempDir> {
    let dir = project(name, PLAN)?;
    dir.script("bin/gh", GH)?;
    fs::create_dir_all(dir.path().join(".devflow"))?;
    fs::write(dir.path().join(".devflow/config.yml"), config)?;
    dir.git(&[
        "remote",
        "add",
        "origin",
        "https://example.invalid/me/shop.git",
    ])?;
    dir.commit_all()?;
    let (code, text) = start(&dir, &["E02"])?;
    assert_eq!(code, Some(0), "{text}");
    fill(&dir)?;
    Ok(dir)
}

/// `devflow epic start --approved` with `gh` in the state `mode`.
fn approve(dir: &TempDir, mode: &str) -> io::Result<(Option<i32>, String)> {
    let bin = dir.path().join("bin");
    dir.ask_for(&["epic", "start", "--approved", TAG])?;
    let mut command = dir.command(env!("CARGO_BIN_EXE_devflow"), dir.path());
    for who in ["AUTHOR", "COMMITTER"] {
        command
            .env(format!("GIT_{who}_NAME"), "Test")
            .env(format!("GIT_{who}_EMAIL"), "test@example.com");
    }
    let output = command
        .args(["epic", "start", "--approved", TAG])
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("GH_LOG", dir.path().join(".git/gh.log"))
        .env("GH_COUNT", dir.path().join(".git/gh.count"))
        .env("GH_MODE", mode)
        .output()?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    ))
}

fn calls(dir: &TempDir) -> String {
    fs::read_to_string(dir.path().join(".git/gh.log")).unwrap_or_default()
}

/// The `epic.md` that the first commit holds.
fn committed(dir: &TempDir) -> io::Result<String> {
    dir.git_answer(&["show", &format!("HEAD:{FOLDER}/epic.md")])
}

#[test]
fn e06_t03_c1_a_connected_approval_opens_the_issue_of_the_epic() {
    let dir = filled("epic-issue-open", TRACKED).unwrap();
    let (code, text) = approve(&dir, "up").unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("Its issue is github#1."), "{text}");
    let epic = committed(&dir).unwrap();
    assert!(epic.contains("Status: accepted ("), "{epic}");
    assert!(
        epic.contains(")\n\nIssue: github#1\n\nGoal: It pays."),
        "{epic}"
    );
    let create = "issue|create|--title|E02 payment|--body|Goal: It pays.\n\nOut of scope: refunds\n\n## Epic criteria\n\n- E02-C1: A card is saved.\n|\n";
    assert!(calls(&dir).ends_with(create), "{}", calls(&dir));
    // The issue is part of the first commit and of nothing else.
    let files = dir
        .git_answer(&["show", "--name-only", "--format="])
        .unwrap();
    assert_eq!(
        files,
        format!("{FOLDER}/epic.md\n{FOLDER}/tasks.md\ndocs/plan/plan.md")
    );
}

#[test]
fn e06_t03_c2_without_a_connection_the_epic_starts_and_its_issue_is_pending() {
    let cases = [
        ("epic-issue-local", "checks:\n", "up"),
        ("epic-issue-offline", TRACKED, "down"),
        ("epic-issue-refused", TRACKED, "nocreate"),
    ];
    for (name, config, mode) in cases {
        let dir = filled(name, config).unwrap();
        let (code, text) = approve(&dir, mode).unwrap();
        assert_eq!(code, Some(0), "{name}: {text}");
        assert!(text.contains("It is pending;"), "{name}: {text}");
        let epic = committed(&dir).unwrap();
        assert!(
            epic.contains("\n\nIssue: pending\n\nGoal: It pays."),
            "{name}: {epic}"
        );
        // Only a refused call is made at all; without a connection nothing is asked.
        let asked = calls(&dir).contains("issue|create");
        assert_eq!(asked, mode == "nocreate", "{name}: {}", calls(&dir));
        if mode == "nocreate" {
            assert!(text.contains("could not be opened (boom)"), "{text}");
        }
    }
}

#[test]
fn e06_t03_c1_an_epic_that_has_an_issue_is_not_given_a_second_one() {
    let dir = filled("epic-issue-has", TRACKED).unwrap();
    let file = dir.path().join(FOLDER).join("epic.md");
    let text = fs::read_to_string(&file).unwrap();
    fs::write(&file, text.replacen("Goal:", "Issue: github#5\n\nGoal:", 1)).unwrap();
    let (code, text) = approve(&dir, "up").unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(!calls(&dir).contains("issue|create"), "{}", calls(&dir));
    assert!(committed(&dir).unwrap().contains("Issue: github#5\n"));
}

#[test]
fn e28_t01_c5_the_issue_of_the_epic_shows_the_criterion_with_its_id() {
    let dir = filled("epic-issue-ids", TRACKED).unwrap();
    let (code, text) = approve(&dir, "up").unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        calls(&dir).contains("\n- E02-C1: A card is saved.\n"),
        "{}",
        calls(&dir)
    );
}
