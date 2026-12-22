//! `devflow sync push`: what waited for GitHub is carried there. A stand-in `gh` answers, and the
//! bare repository `remote.git` plays the remote.

use std::fs;
use std::io;

use crate::repository::TempDir;
use crate::task_start::{EPIC, FILE, TASKS, project_with};
use crate::task_verify::{CONFIG, GREEN, tests};

const EPIC_BRANCH: &str = "epic/E02-payment";
const EPIC_FILE: &str = "docs/plan/E02-payment/epic.md";

/// `down` gives no answer; `GH_FAIL_AT` is the number of the call of `issue create` that fails.
/// Every call is written down with its arguments one by one.
const GH: &str = r#"#!/bin/sh
printf '%s|' "$@" >> "$GH_LOG"; echo >> "$GH_LOG"
S="$GH_STATE"; mkdir -p "$S"
case "$1 $2" in
  "repo view")
    if [ "$GH_MODE" = down ]; then echo "error connecting to api.github.com" >&2; exit 1; fi
    echo me/shop ;;
  "issue create")
    a=$(( $(cat "$S/attempts" 2>/dev/null || echo 0) + 1 )); echo $a > "$S/attempts"
    if [ "$a" = "$GH_FAIL_AT" ]; then echo "boom: no issue" >&2; exit 1; fi
    n=$(( $(cat "$S/issues" 2>/dev/null || echo 0) + 1 )); echo $n > "$S/issues"
    echo "https://github.com/me/shop/issues/$n" ;;
  "issue close") touch "$S/closed-$3" ;;
  "issue view") if [ -e "$S/closed-$3" ]; then echo CLOSED; else echo OPEN; fi ;;
esac
"#;

const CHECK: &str = r#"#!/bin/sh
echo "$1" >> .git/checks.log
if [ "$1" = tests ]; then . ./tests.sh; fi
"#;

const WAITING: &str = "\
# E02 payment: tasks

## T01 card
status: completed | issue: pending | branch: feature/E02-T01-card | pr: pending (local abc1234) | depends: none
Goal: A card is saved.
- [x] E02-T01-C1: A wrong card is refused.
Out of scope: deleting it
Documents: none

## T02 bank
status: in_progress | issue: pending | branch: feature/E02-T02-bank | pr: | depends: none
Goal: The bank is asked.
- [ ] E02-T02-C1: A payment is made.
Out of scope: refunds
Documents: none
";

const TRACKED: &str = "trackers: github\n";

/// An epic whose issue and two tasks wait for GitHub, with a remote that has nothing yet.
fn waiting(name: &str) -> io::Result<TempDir> {
    let epic = EPIC.replace("Goal: It pays.", "Issue: pending\n\nGoal: It pays.");
    let dir = project_with(name, &epic, WAITING)?;
    setup(&dir, true)?;
    dir.git(&["branch", "feature/E02-T02-bank"])?;
    Ok(dir)
}

/// The stand-in `gh`, the configuration and the remote.
fn setup(dir: &TempDir, with_checks: bool) -> io::Result<()> {
    dir.script("bin/gh", GH)?;
    fs::create_dir_all(dir.path().join(".devflow"))?;
    fs::write(
        dir.path().join(".devflow/config.yml"),
        format!("{CONFIG}{TRACKED}"),
    )?;
    let version = concat!(env!("CARGO_PKG_VERSION"), "\n");
    fs::write(dir.path().join(".devflow/version"), version)?;
    fs::write(
        dir.path().join(".gitignore"),
        "/.devflow/bin/\n/reports/\n/bin/\n/remote.git/\n",
    )?;
    if with_checks {
        fs::write(dir.path().join("check.sh"), CHECK)?;
        fs::write(dir.path().join("tests.sh"), tests(&GREEN))?;
    }
    let address = dir.path().join("remote.git").display().to_string();
    dir.git(&["init", "--quiet", "--bare", &address])?;
    dir.git(&["remote", "add", "origin", &address])?;
    dir.commit_all()
}

fn devflow(
    dir: &TempDir,
    mode: &str,
    fail_at: &str,
    args: &[&str],
) -> io::Result<(Option<i32>, String)> {
    let bin = dir.path().join("bin");
    let mut command = dir.command(env!("CARGO_BIN_EXE_devflow"), dir.path());
    for who in ["AUTHOR", "COMMITTER"] {
        command
            .env(format!("GIT_{who}_NAME"), "Test")
            .env(format!("GIT_{who}_EMAIL"), "test@example.com");
    }
    let output = command
        .args(args)
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("GH_LOG", dir.path().join(".git/gh.log"))
        .env("GH_STATE", dir.path().join(".git/gh-state"))
        .env("GH_MODE", mode)
        .env("GH_FAIL_AT", fail_at)
        .output()?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    ))
}

fn push(dir: &TempDir) -> io::Result<(Option<i32>, String)> {
    devflow(dir, "up", "", &["sync", "push"])
}

fn calls(dir: &TempDir) -> String {
    fs::read_to_string(dir.path().join(".git/gh.log")).unwrap_or_default()
}

fn remote(dir: &TempDir, args: &[&str]) -> io::Result<String> {
    let address = dir.path().join("remote.git").display().to_string();
    dir.git_answer(&[&["--git-dir", &address][..], args].concat())
}

fn tasks(dir: &TempDir) -> io::Result<String> {
    fs::read_to_string(dir.path().join(FILE))
}

#[test]
fn e06_t06_c1_a_remote_that_moved_stops_everything_and_shows_what_moved() {
    let dir = waiting("push-moved").unwrap();
    dir.git(&["push", "--quiet", "origin", EPIC_BRANCH])
        .unwrap();
    // Somebody else adds a commit to the branch of the epic on the remote.
    let other = TempDir::new("push-moved-other").unwrap();
    let address = dir.path().join("remote.git").display().to_string();
    other.git(&["clone", "--quiet", &address, "."]).unwrap();
    other.git(&["switch", "--quiet", EPIC_BRANCH]).unwrap();
    fs::write(other.path().join("theirs"), "x").unwrap();
    other.commit_all().unwrap();
    other
        .git(&["push", "--quiet", "origin", EPIC_BRANCH])
        .unwrap();
    let theirs = remote(&dir, &["rev-parse", &format!("refs/heads/{EPIC_BRANCH}")]).unwrap();

    let refs = dir.git_answer(&["for-each-ref", "refs/heads"]).unwrap();
    let before = tasks(&dir).unwrap();
    let (code, text) = push(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("the remote moved, so nothing was carried:"),
        "{text}"
    );
    assert!(
        text.contains(&format!(
            "the branch of the epic {EPIC_BRANCH} is at {theirs:.7} on origin"
        )),
        "{text}"
    );
    assert!(text.contains("then a merge or a rebase"), "{text}");
    // Nothing was asked of GitHub but whether it is there, and nothing changed here or there.
    assert!(!calls(&dir).contains("issue|create"), "{}", calls(&dir));
    assert_eq!(
        dir.git_answer(&["for-each-ref", "refs/heads"]).unwrap(),
        refs
    );
    assert_eq!(tasks(&dir).unwrap(), before);
    assert_eq!(
        remote(&dir, &["rev-parse", &format!("refs/heads/{EPIC_BRANCH}")]).unwrap(),
        theirs
    );
}

#[test]
fn e06_t06_c2_the_branches_the_issues_and_the_numbers_are_carried() {
    let dir = waiting("push-carry").unwrap();
    let (code, text) = push(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    for line in [
        "the issue of the epic is opened: github#1",
        "task T01: the issue is opened: github#2",
        "task T02: the issue is opened: github#3",
        &format!("branch {EPIC_BRANCH} is pushed"),
        "branch feature/E02-T02-bank is pushed",
        "task T01: the issue github#2 is closed",
        "the numbers are committed",
    ] {
        assert!(text.contains(line), "{line}\n{text}");
    }
    let epic = fs::read_to_string(dir.path().join(EPIC_FILE)).unwrap();
    assert!(
        epic.contains("\n\nIssue: github#1\n\nGoal: It pays."),
        "{epic}"
    );
    let text = tasks(&dir).unwrap();
    assert!(text.contains("status: completed | issue: github#2 | branch: feature/E02-T01-card | pr: local (abc1234) |"), "{text}");
    assert!(
        text.contains(
            "status: in_progress | issue: github#3 | branch: feature/E02-T02-bank | pr: |"
        ),
        "{text}"
    );

    // The merge is a task that was merged here: its issue closes; the open task keeps its own.
    let log = calls(&dir);
    assert!(
        log.contains("issue|close|2|--comment|Done: merged into epic/E02-payment (abc1234).|"),
        "{log}"
    );
    assert!(!log.contains("issue|close|3|"), "{log}");
    assert!(
        log.contains(
            "--body|Part of #1.\n\nGoal: The bank is asked.\n- [ ] E02-T02-C1: A payment is made.\n"
        ),
        "{log}"
    );

    // The numbers are one commit that touches only the plan folder, and the remote has it.
    let files = dir
        .git_answer(&["diff", "--name-only", "HEAD~1", "HEAD"])
        .unwrap();
    assert_eq!(files, format!("{EPIC_FILE}\n{FILE}"));
    let last = dir.git_answer(&["log", "-1", "--format=%s"]).unwrap();
    assert_eq!(last, "E02: Record what GitHub numbered");
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    assert_eq!(
        remote(&dir, &["rev-parse", &format!("refs/heads/{EPIC_BRANCH}")]).unwrap(),
        head
    );
    assert_eq!(
        remote(&dir, &["rev-parse", "refs/heads/feature/E02-T02-bank"])
            .unwrap()
            .len(),
        40
    );

    // Nothing waits any more, and a second run does nothing.
    let (_, status) = devflow(&dir, "up", "", &["sync", "status"]).unwrap();
    assert!(status.contains("Nothing waits."), "{status}");
    let before = calls(&dir).matches("issue|create").count();
    let (code, again) = push(&dir).unwrap();
    assert_eq!(code, Some(0), "{again}");
    assert_eq!(again, "Nothing waited.\n");
    assert_eq!(calls(&dir).matches("issue|create").count(), before);
}

#[test]
fn e06_t06_c3_a_step_that_fails_leaves_the_rest_and_nothing_is_opened_twice() {
    let dir = waiting("push-fails").unwrap();
    // The second issue to open fails: the one of the first task.
    let (code, text) = devflow(&dir, "up", "2", &["sync", "push"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("the issue of task T01 could not be opened (boom: no issue)"),
        "{text}"
    );
    assert!(
        text.contains("the issue of the epic is opened: github#1"),
        "{text}"
    );
    assert!(text.contains("What is left stays pending."), "{text}");
    // What was done is written and committed; the rest still says pending; nothing was pushed.
    let epic = fs::read_to_string(dir.path().join(EPIC_FILE)).unwrap();
    assert!(epic.contains("Issue: github#1"), "{epic}");
    assert!(
        tasks(&dir)
            .unwrap()
            .contains("issue: pending | branch: feature/E02-T01-card")
    );
    assert_eq!(dir.git_answer(&["status", "--porcelain"]).unwrap(), "");
    assert_eq!(
        dir.git_answer(&["log", "-1", "--format=%s"]).unwrap(),
        "E02: Record what GitHub numbered"
    );
    assert!(remote(&dir, &["branch"]).unwrap().is_empty());

    let (code, text) = push(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let log = calls(&dir);
    // The epic was asked for once; the three issues exist once each.
    assert_eq!(
        log.matches("issue|create|--title|E02 payment|").count(),
        1,
        "{log}"
    );
    let created = fs::read_to_string(dir.path().join(".git/gh-state/issues")).unwrap();
    assert_eq!(created.trim(), "3");
    assert!(
        tasks(&dir)
            .unwrap()
            .contains("issue: github#2 | branch: feature/E02-T01-card")
    );
}

#[test]
fn e06_t06_c3_without_a_connection_nothing_is_carried() {
    let dir = waiting("push-offline").unwrap();
    let (code, text) = devflow(&dir, "down", "", &["sync", "push"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("nothing was carried: offline: GitHub did not answer"),
        "{text}"
    );
    assert!(!calls(&dir).contains("issue|create"), "{}", calls(&dir));
}

#[test]
fn e06_t06_c4_a_whole_task_that_was_made_offline_is_caught_up_by_one_push() {
    let dir = project_with("push-walk", EPIC, TASKS).unwrap();
    setup(&dir, true).unwrap();
    let (code, text) = devflow(&dir, "down", "", &["task", "start", "E02-T01"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    dir.commit_all().unwrap();
    fs::write(dir.path().join("code.sh"), "echo card\n").unwrap();
    dir.commit_all().unwrap();
    let (code, text) = devflow(&dir, "down", "", &["task", "verify"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    dir.commit_all().unwrap();
    let (code, text) = devflow(&dir, "down", "", &["task", "finish"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let line = tasks(&dir).unwrap();
    assert!(
        line.contains("issue: pending | branch: feature/E02-T01-card | pr: pending (local "),
        "{line}"
    );
    assert_eq!(calls(&dir).matches("issue|create").count(), 0);

    // The connection is back: one command carries all of it.
    let (code, text) = push(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let line = tasks(&dir).unwrap();
    assert!(
        line.contains("issue: github#1 | branch: feature/E02-T01-card | pr: local ("),
        "{line}"
    );
    let log = calls(&dir);
    assert!(log.contains("issue|create|--title|E02-T01 card|"), "{log}");
    assert!(
        log.contains("issue|close|1|--comment|Done: merged into epic/E02-payment ("),
        "{log}"
    );
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    assert_eq!(
        remote(&dir, &["rev-parse", &format!("refs/heads/{EPIC_BRANCH}")]).unwrap(),
        head
    );
    let (_, status) = devflow(&dir, "up", "", &["sync", "status"]).unwrap();
    assert!(status.contains("Nothing waits."), "{status}");
}

/// `gh` that remembers which issues were closed: `issue view` answers from that, `issue close`
/// writes it. A pull request is merged always.
const GH_CLOSING: &str = r#"#!/bin/sh
printf '%s|' "$@" >> "$GH_LOG"; echo >> "$GH_LOG"
S="$GH_STATE"; mkdir -p "$S"
case "$1 $2" in
  "repo view") echo me/shop ;;
  "issue view") if [ -e "$S/closed-$3" ]; then echo CLOSED; else echo OPEN; fi ;;
  "issue close") touch "$S/closed-$3" ;;
  "pr view") echo MERGED ;;
esac
"#;

/// Four completed tasks, each merged another way, and one that is under way; all have issues.
const MERGED: &str = "\
# E02 payment: tasks

## T01 card
status: completed | issue: github#11 | branch: feature/E02-T01-card | pr: pending (local abc1234) | depends: none
Goal: A card is saved.
- [x] E02-T01-C1: A wrong card is refused.
Out of scope: deleting it
Documents: none

## T02 bank
status: completed | issue: github#12 | branch: feature/E02-T02-bank | pr: local (def5678) | depends: none
Goal: The bank is asked.
- [x] E02-T02-C1: A payment is made.
Out of scope: refunds
Documents: none

## T03 receipt
status: completed | issue: github#13 | branch: feature/E02-T03-receipt | pr: #9 (aaa1111) | depends: none
Goal: A receipt is sent.
- [x] E02-T03-C1: A receipt is sent.
Out of scope: printing
Documents: none

## T04 refund
status: completed | issue: github#14 | branch: feature/E02-T04-refund | pr: local (bbb2222) | depends: none
Goal: A payment is refunded.
- [x] E02-T04-C1: A refund is made.
Out of scope: partial refunds
Documents: none

## T05 report
status: in_progress | issue: github#15 | branch: feature/E02-T05-report | pr: | depends: none
Goal: A report is made.
- [ ] E02-T05-C1: A report is shown.
Out of scope: charts
Documents: none
";

/// The epic with its issue and the five tasks above, GitHub that remembers, and the issue of
/// the fourth task closed there already.
fn merged(name: &str) -> io::Result<TempDir> {
    let epic = EPIC.replace("Goal: It pays.", "Issue: github#10\n\nGoal: It pays.");
    let dir = project_with(name, &epic, MERGED)?;
    setup(&dir, true)?;
    dir.script("bin/gh", GH_CLOSING)?;
    dir.git(&["branch", "feature/E02-T05-report"])?;
    fs::create_dir_all(dir.path().join(".git/gh-state"))?;
    fs::write(dir.path().join(".git/gh-state/closed-14"), "")?;
    Ok(dir)
}

#[test]
fn e12_t01_c1_the_issue_of_a_completed_task_is_closed_whatever_its_pr_says() {
    let dir = merged("push-close-done").unwrap();
    let (code, text) = push(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let log = calls(&dir);
    for closed in [
        "issue|close|11|--comment|Done: merged into epic/E02-payment (abc1234).|",
        "issue|close|12|--comment|Done: merged into epic/E02-payment (def5678).|",
        "issue|close|13|--comment|Done: merged into epic/E02-payment (aaa1111).|",
    ] {
        assert!(log.contains(closed), "{closed} missing in:\n{log}\n{text}");
    }
    // A merge that waited is recorded as made here; the other forms stay as they are.
    let tasks = tasks(&dir).unwrap();
    assert!(tasks.contains("pr: local (abc1234)"), "{tasks}");
    assert!(tasks.contains("pr: #9 (aaa1111)"), "{tasks}");
}

#[test]
fn e12_t01_c2_a_closed_issue_and_a_task_under_way_are_left_alone() {
    let dir = merged("push-close-left").unwrap();
    let (code, text) = push(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let log = calls(&dir);
    assert!(!log.contains("issue|close|14|"), "{log}");
    assert!(!log.contains("issue|close|15|"), "{log}");
    assert!(
        !log.contains("issue|view|15|"),
        "a task under way is not asked about: {log}"
    );
}

#[test]
fn e12_t01_c3_after_the_push_the_plan_and_github_agree() {
    let dir = merged("push-close-agree").unwrap();
    let (_, before) = devflow(&dir, "up", "", &["sync", "status"]).unwrap();
    assert!(
        before.contains("task E02-T02, issue github#12: the plan says the task is completed"),
        "{before}"
    );
    let (code, text) = push(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let (code, after) = devflow(&dir, "up", "", &["sync", "status"]).unwrap();
    assert_eq!(code, Some(0), "{after}");
    assert!(after.contains("The plan and GitHub agree."), "{after}");
    // The same push once more has nothing left to close.
    let (_, again) = push(&dir).unwrap();
    assert!(again.contains("Nothing waited."), "{again}");
}
