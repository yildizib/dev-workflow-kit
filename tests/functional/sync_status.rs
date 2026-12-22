//! `devflow sync status`: whether GitHub is connected. A stand-in `gh` answers; nothing here
//! touches the network.

use std::fs;
use std::io;
use std::process::Output;

use crate::repository::TempDir;

/// Answers as `GH_MODE` says, and writes down every call with its arguments one by one.
const GH: &str = r#"#!/bin/sh
printf '%s|' "$@" >> "$GH_LOG"; echo >> "$GH_LOG"
case "$GH_MODE" in
  up) echo me/shop ;;
  login) echo "To get started with GitHub CLI, please run:  gh auth login" >&2; exit 4 ;;
  *) echo "error connecting to api.github.com" >&2; exit 1 ;;
esac
"#;

const CALL: &str = "repo|view|--json|nameWithOwner|--jq|.nameWithOwner|\n";

/// A repository with the stand-in `gh` in `bin`, and the log of its calls in `.git`.
fn project(name: &str, config: &str, remote: bool) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet"])?;
    dir.script("bin/gh", GH)?;
    fs::create_dir_all(dir.path().join(".devflow"))?;
    fs::write(dir.path().join(".devflow/config.yml"), config)?;
    if remote {
        dir.git(&[
            "remote",
            "add",
            "origin",
            "https://example.invalid/me/shop.git",
        ])?;
    }
    Ok(dir)
}

/// Runs `devflow sync status` with `gh` in the state `mode`; `None` leaves no `gh` in the path.
fn status(dir: &TempDir, mode: Option<&str>) -> io::Result<(Output, String)> {
    let log = dir.path().join(".git/gh.log");
    let bin = dir.path().join("bin");
    // Without the stand-in, a folder that has no `gh` leads, and the tools of the system follow.
    let nothing = dir.path().join("nothing");
    fs::create_dir_all(&nothing)?;
    let path = match mode {
        Some(_) => format!("{}:/usr/bin:/bin", bin.display()),
        None => format!("{}:/usr/bin:/bin", nothing.display()),
    };
    let mut command = dir.command(env!("CARGO_BIN_EXE_devflow"), dir.path());
    let output = command
        .args(["sync", "status"])
        .env("PATH", path)
        .env("GH_LOG", &log)
        .env("GH_MODE", mode.unwrap_or(""))
        .output()?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok((output, text))
}

fn calls(dir: &TempDir) -> String {
    fs::read_to_string(dir.path().join(".git/gh.log")).unwrap_or_default()
}

const TRACKED: &str = "trackers: github\n";

#[test]
fn e06_t01_c1_each_state_is_named_with_its_next_step() {
    let cases = [
        (
            "",
            true,
            Some("up"),
            "local only: .devflow/config.yml names no tracker. Add `trackers: github`",
        ),
        (
            TRACKED,
            false,
            Some("up"),
            "local only: the project has no remote. `git remote add origin",
        ),
        (TRACKED, true, Some("up"), "connected: GitHub, me/shop.\n"),
        (
            TRACKED,
            true,
            Some("down"),
            "offline: GitHub did not answer (error connecting to api.github.com). Check the connection",
        ),
        (
            TRACKED,
            true,
            Some("login"),
            "offline: `gh` is not logged in. Run `gh auth login`",
        ),
        (
            TRACKED,
            true,
            None,
            "offline: the program `gh` was not found. Install it",
        ),
    ];
    for (number, (config, remote, mode, expected)) in cases.into_iter().enumerate() {
        let dir = project(&format!("sync-status-{number}"), config, remote).unwrap();
        let (output, text) = status(&dir, mode).unwrap();
        // Not being connected is a state, not a failure.
        assert_eq!(output.status.code(), Some(0), "{number}: {output:?}");
        assert!(text.starts_with(expected), "{number}: {text}");
    }
}

#[test]
fn e06_t01_c2_gh_gets_its_arguments_one_by_one_and_only_a_tracked_project_asks() {
    let dir = project("sync-status-args", TRACKED, true).unwrap();
    status(&dir, Some("up")).unwrap();
    assert_eq!(calls(&dir), CALL);

    // A remote alone is no reason to ask GitHub anything.
    let dir = project("sync-status-untracked", "checks:\n", true).unwrap();
    let (_, text) = status(&dir, Some("up")).unwrap();
    assert!(text.starts_with("local only"), "{text}");
    assert_eq!(calls(&dir), "");

    // The configuration knows one tracker only.
    let dir = project("sync-status-unknown", "trackers: gitlab\n", true).unwrap();
    let (output, _) = status(&dir, Some("up")).unwrap();
    let said = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{said}");
    assert!(said.contains("unknown tracker 'gitlab'"), "{said}");
    assert_eq!(calls(&dir), "");
}

#[test]
fn e06_t01_c3_nothing_changes_but_what_is_said() {
    let dir = project("sync-status-nothing", TRACKED, true).unwrap();
    dir.git(&["add", "--all"]).unwrap();
    dir.commit_all().unwrap();
    let state = |dir: &TempDir| {
        let refs = dir.git_answer(&["for-each-ref"]).unwrap();
        let files = dir
            .git_answer(&["status", "--porcelain", "--ignored"])
            .unwrap();
        let config = fs::read_to_string(dir.path().join(".devflow/config.yml")).unwrap();
        (refs, files, config)
    };
    let before = state(&dir);
    for mode in [Some("up"), Some("down"), None] {
        status(&dir, mode).unwrap();
    }
    let after = state(&dir);
    assert_eq!(before.0, after.0);
    assert_eq!(before.2, after.2);
    assert_eq!(before.1, after.1);
    assert_eq!(calls(&dir), CALL.repeat(2));
}
