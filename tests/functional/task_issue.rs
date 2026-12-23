//! `devflow task start` and the issue of the task. A stand-in `gh` answers.

use std::fs;
use std::io;
use std::process::Output;

use crate::repository::TempDir;
use crate::task_start::{EPIC, FILE, TASKS, project_with};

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

/// An open epic with the tasks, a remote and the stand-in `gh`.
fn project(name: &str, config: &str, epic: &str, tasks: &str) -> io::Result<TempDir> {
    let dir = project_with(name, epic, tasks)?;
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
    Ok(dir)
}

fn start(dir: &TempDir, mode: &str) -> io::Result<(Output, String)> {
    let bin = dir.path().join("bin");
    let mut command = dir.command(env!("CARGO_BIN_EXE_devflow"), dir.path());
    let output = command
        .args(["task", "start", "E02-T01"])
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("GH_LOG", dir.path().join(".git/gh.log"))
        .env("GH_COUNT", dir.path().join(".git/gh.count"))
        .env("GH_MODE", mode)
        .output()?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok((output, String::from_utf8_lossy(&text).into_owned()))
}

fn calls(dir: &TempDir) -> String {
    fs::read_to_string(dir.path().join(".git/gh.log")).unwrap_or_default()
}

fn status_line(dir: &TempDir) -> io::Result<String> {
    let text = fs::read_to_string(dir.path().join(FILE))?;
    let mut lines = text.lines().skip_while(|line| !line.starts_with("## T01"));
    Ok(lines.nth(1).unwrap_or_default().to_owned())
}

#[test]
fn e06_t02_c1_a_connected_start_opens_the_issue_and_writes_its_number() {
    let epic = EPIC.replace("Goal: It pays.", "Issue: github#7\n\nGoal: It pays.");
    let dir = project("task-issue-open", TRACKED, &epic, TASKS).unwrap();
    let (output, text) = start(&dir, "up").unwrap();
    assert_eq!(output.status.code(), Some(0), "{text}");
    assert!(text.contains("Its issue is github#1."), "{text}");
    assert_eq!(
        status_line(&dir).unwrap(),
        "status: in_progress | issue: github#1 | branch: feature/E02-T01-card | pr: | depends: none"
    );
    let log = calls(&dir);
    let create = "issue|create|--title|E02-T01 card|--body|Part of #7.\n\nGoal: A card is saved.\n- [ ] E02-T01-C1: A wrong card is refused.\n- [ ] E02-T01-C2 [epic]: The card is shown.\nOut of scope: deleting it\nDocuments: none\n|\n";
    assert!(log.ends_with(create), "{log}");
    // The number is part of the file that the first commit takes.
    let changed = dir.git_answer(&["status", "--porcelain"]).unwrap();
    assert!(changed.contains("tasks.md"), "{changed}");
}

#[test]
fn e06_t02_c2_without_a_connection_the_task_starts_and_its_issue_is_pending() {
    let cases = [
        ("task-issue-local", "checks:\n", "up"),
        ("task-issue-offline", TRACKED, "down"),
        ("task-issue-refused", TRACKED, "nocreate"),
    ];
    for (name, config, mode) in cases {
        let dir = project(name, config, EPIC, TASKS).unwrap();
        let (output, text) = start(&dir, mode).unwrap();
        assert_eq!(output.status.code(), Some(0), "{name}: {text}");
        assert!(
            text.contains("is open on the branch feature/E02-T01-card"),
            "{name}: {text}"
        );
        assert!(
            text.contains("It is pending;") || text.contains("It has no issue yet. It is pending"),
            "{name}: {text}"
        );
        assert!(
            status_line(&dir)
                .unwrap()
                .contains("| issue: pending | branch: feature/E02-T01-card |"),
            "{name}"
        );
    }
    let dir = project("task-issue-reason", TRACKED, EPIC, TASKS).unwrap();
    let (_, text) = start(&dir, "nocreate").unwrap();
    assert!(text.contains("could not be opened (boom)"), "{text}");
}

#[test]
fn e06_t02_c3_a_task_that_has_an_issue_is_not_given_a_second_one() {
    for (name, issue) in [
        ("task-issue-has", "github#9"),
        ("task-issue-waits", "pending"),
    ] {
        let tasks = TASKS.replacen("issue: |", &format!("issue: {issue} |"), 1);
        let dir = project(name, TRACKED, EPIC, &tasks).unwrap();
        let (output, text) = start(&dir, "up").unwrap();
        assert_eq!(output.status.code(), Some(0), "{text}");
        assert!(
            status_line(&dir)
                .unwrap()
                .contains(&format!("| issue: {issue} | branch:")),
            "{name}"
        );
        assert!(
            !calls(&dir).contains("issue|create"),
            "{name}: {}",
            calls(&dir)
        );
    }
}

#[test]
fn e22_t04_c2_a_pending_issue_names_the_host_it_waits_for_with_or_without_a_tracker() {
    for (name, config, mode) in [
        ("task-issue-pending-local", "checks:\n", "up"),
        ("task-issue-pending-offline", TRACKED, "down"),
    ] {
        let dir = project(name, config, EPIC, TASKS).unwrap();
        let (_, text) = start(&dir, mode).unwrap();
        assert!(
            text.contains(
                "It has no issue yet. It is pending; `devflow sync push` opens it when GitHub \
                 is connected."
            ),
            "{name}: {text}"
        );
    }
}
