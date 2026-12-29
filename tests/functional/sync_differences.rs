//! `devflow sync status`: what waits and where the plan and GitHub differ. A stand-in `gh`
//! answers from files; nothing here touches the network.

use std::fs;
use std::io;

use crate::repository::TempDir;
use crate::task_start::{EPIC, FILE, project_with};

/// Answers from `GH_STATE`: `issue-N` and `pull-N` hold OPEN, CLOSED or MERGED; `down` in
/// `GH_MODE` gives no answer at all. Every call is written down.
const GH: &str = r#"#!/bin/sh
printf '%s|' "$@" >> "$GH_LOG"; echo >> "$GH_LOG"
if [ "$GH_MODE" = down ]; then echo "error connecting to api.github.com" >&2; exit 1; fi
S="$GH_STATE"
case "$1 $2" in
  "repo view") echo me/shop ;;
  "issue view") cat "$S/issue-$3" ;;
  "pr view") cat "$S/pull-$3" ;;
  "pr list") exit 0 ;;
esac
"#;

/// An epic with an issue that waits, a task that was merged here, a task that is open and one
/// that the plan calls completed.
const TASKS: &str = "\
# E02 payment: tasks

## T01 card
status: in_progress | issue: github#1 | branch: feature/E02-T01-card | pr: | depends: none
Goal: A card is saved.
- [ ] E02-T01-C1: A wrong card is refused.
Out of scope: deleting it
Documents: none

## T02 bank
status: completed | issue: github#2 | branch: feature/E02-T02-bank | pr: #5 (abc1234) | depends: none
Goal: The bank is asked.
- [x] E02-T02-C1: A payment is made.
Out of scope: refunds
Documents: none

## T03 refund
status: completed | issue: github#3 | branch: feature/E02-T03-refund | pr: pending (local abc1234) | depends: none
Goal: Money goes back.
- [x] E02-T03-C1: A refund is made.
Out of scope: disputes
Documents: none

## T04 report
status: planned | issue: pending | branch: | pr: | depends: none
Goal: A report is shown.
- [ ] E02-T04-C1: The report is shown.
Out of scope: export
Documents: none
";

const TRACKED: &str = "trackers: github\n";

fn project(name: &str, config: &str, remote: bool) -> io::Result<TempDir> {
    let epic = EPIC.replace("Goal: It pays.", "Issue: pending\n\nGoal: It pays.");
    let dir = project_with(name, &epic, TASKS)?;
    dir.script("bin/gh", GH)?;
    fs::create_dir_all(dir.path().join(".devflow"))?;
    fs::write(dir.path().join(".devflow/config.yml"), config)?;
    fs::write(dir.path().join(".gitignore"), "/bin/\n/remote.git/\n")?;
    if remote {
        let address = dir.path().join("remote.git").display().to_string();
        dir.git(&["init", "--quiet", "--bare", &address])?;
        dir.git(&["remote", "add", "origin", &address])?;
    }
    dir.commit_all()?;
    Ok(dir)
}

/// GitHub says that these issues and pull requests are in these states.
fn github_says(dir: &TempDir, states: &[(&str, &str)]) -> io::Result<()> {
    let folder = dir.path().join(".git/gh-state");
    fs::create_dir_all(&folder)?;
    for (name, state) in states {
        fs::write(folder.join(name), format!("{state}\n"))?;
    }
    Ok(())
}

fn status(dir: &TempDir, mode: &str) -> io::Result<(Option<i32>, String)> {
    let bin = dir.path().join("bin");
    let output = dir
        .command(env!("CARGO_BIN_EXE_devflow"), dir.path())
        .args(["sync", "status"])
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("GH_LOG", dir.path().join(".git/gh.log"))
        .env("GH_STATE", dir.path().join(".git/gh-state"))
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

#[test]
fn e06_t05_c1_every_pending_issue_pull_request_and_branch_is_listed() {
    let dir = project("sync-pending", TRACKED, true).unwrap();
    github_says(&dir, &[]).unwrap();
    let (code, text) = status(&dir, "down").unwrap();
    assert_eq!(code, Some(0), "{text}");
    let expected = "\nPending: `devflow sync push` carries it.\n  \
        the issue of the epic is not opened\n  \
        task T03: merged here, its issue is not closed and no pull request shows it\n  \
        task T04: the issue is not opened\n  \
        branch epic/E02-payment: the remote does not have it yet\n";
    assert!(text.contains(expected), "{text}");
    assert!(
        text.contains("cannot be compared with GitHub while it is not connected"),
        "{text}"
    );

    // What the remote has is not pending any more.
    dir.git(&["push", "--quiet", "origin", EPIC_BRANCH])
        .unwrap();
    let (_, text) = status(&dir, "down").unwrap();
    assert!(!text.contains("branch epic/E02-payment"), "{text}");
    assert!(
        text.contains("the issue of the epic is not opened"),
        "{text}"
    );
}

const EPIC_BRANCH: &str = "epic/E02-payment";

#[test]
fn e06_t05_c1_a_project_without_a_remote_or_a_tracker_has_nothing_to_catch_up_with() {
    let dir = project("sync-none", "checks:\n", true).unwrap();
    let (_, text) = status(&dir, "up").unwrap();
    assert!(
        text.contains("Nothing is carried to a tracker, so nothing waits."),
        "{text}"
    );
    assert!(!text.contains("Pending"), "{text}");
    let dir = project("sync-no-remote", TRACKED, false).unwrap();
    let (_, text) = status(&dir, "up").unwrap();
    assert!(text.contains("task T04: the issue is not opened"), "{text}");
    assert!(!text.contains("branch "), "{text}");
}

#[test]
fn e06_t05_c2_a_difference_shows_both_sides_and_is_never_taken_over() {
    let dir = project("sync-differences", TRACKED, true).unwrap();
    dir.git(&["push", "--quiet", "origin", EPIC_BRANCH])
        .unwrap();
    github_says(
        &dir,
        &[
            // Closed by hand, and the plan says the task is open.
            ("issue-1", "CLOSED"),
            // The plan says completed with pull request 5, which GitHub closed without a merge.
            ("issue-2", "CLOSED"),
            ("pull-5", "CLOSED"),
            // Merged here and waiting for its push: open on purpose.
            ("issue-3", "OPEN"),
        ],
    )
    .unwrap();
    let before = fs::read_to_string(dir.path().join(FILE)).unwrap();
    let (code, text) = status(&dir, "up").unwrap();
    assert_eq!(code, Some(0), "{text}");
    let header = "Differences: shown here, never taken over. The plan files are the source.\n";
    assert!(text.contains(header), "{text}");
    for line in [
        "  task E02-T01, issue github#1: the plan says the task is in_progress, GitHub says the issue is closed\n",
        "  task E02-T02, pull request #5: the plan says the task is merged, GitHub says the pull request is closed\n",
    ] {
        assert!(text.contains(line), "{line}\n{text}");
    }
    assert!(!text.contains("E02-T03, issue"), "{text}");
    assert_eq!(fs::read_to_string(dir.path().join(FILE)).unwrap(), before);

    // Where they agree, it says so.
    github_says(
        &dir,
        &[
            ("issue-1", "OPEN"),
            ("issue-2", "CLOSED"),
            ("pull-5", "MERGED"),
        ],
    )
    .unwrap();
    let (_, text) = status(&dir, "up").unwrap();
    assert!(text.contains("The plan and GitHub agree."), "{text}");
}

#[test]
fn e06_t05_c3_nothing_is_changed_here_or_on_github() {
    let dir = project("sync-readonly", TRACKED, true).unwrap();
    github_says(
        &dir,
        &[
            ("issue-1", "CLOSED"),
            ("issue-2", "OPEN"),
            ("pull-5", "OPEN"),
        ],
    )
    .unwrap();
    let state = |dir: &TempDir| {
        let refs = dir.git_answer(&["for-each-ref"]).unwrap();
        let files = dir
            .git_answer(&["status", "--porcelain", "--ignored"])
            .unwrap();
        (
            refs,
            files,
            fs::read_to_string(dir.path().join(FILE)).unwrap(),
        )
    };
    let before = state(&dir);
    for mode in ["up", "down"] {
        let (code, text) = status(&dir, mode).unwrap();
        assert_eq!(code, Some(0), "{text}");
    }
    assert_eq!(state(&dir), before);
    // GitHub is only asked, never told.
    for told in ["create", "merge", "close", "edit", "comment"] {
        assert!(
            !calls(&dir).contains(&format!("|{told}|")),
            "{told}: {}",
            calls(&dir)
        );
    }
    assert!(calls(&dir).contains("issue|view|1|"), "{}", calls(&dir));
}

#[test]
fn e25_t06_c5_an_open_fix_epic_is_named_beside_an_open_epic_and_without_one() -> io::Result<()> {
    let line = "A fix epic is open on hotfix/E09-crash.";
    let dir = project("sync-fix-epic", TRACKED, true)?;
    let (_, before) = status(&dir, "up")?;
    assert!(!before.contains("fix epic"), "{before}");
    dir.git(&["branch", "hotfix/E09-crash"])?;
    let (code, text) = status(&dir, "up")?;
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains(line), "{text}");
    assert!(text.contains("Pending"), "{text}");
    // No other epic is open.
    dir.git(&["checkout", "--quiet", "hotfix/E09-crash"])?;
    dir.git(&["branch", "-D", "epic/E02-payment"])?;
    let (code, text) = status(&dir, "up")?;
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains(line), "{text}");
    assert!(!text.contains("nothing waits"), "{text}");
    Ok(())
}
