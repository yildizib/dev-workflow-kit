//! `devflow epic cancel`: what an epic made, and its cancellation.

use std::fs;
use std::io;

use crate::repository::TempDir;
use crate::task_pull_request::{calls, devflow, project};
use crate::task_start::{EPIC, FILE, TASKS, project_with, run};
use crate::task_verify::read;

const PLAN: &str = "docs/plan/plan.md";
const ABOUT: &str = "docs/plan/E02-payment/epic.md";

/// T01 is merged and T02 waits.
fn merged_tasks() -> String {
    let done = "status: completed | issue: github#9 | branch: feature/E02-T01-card | \
                pr: local (abc1234) | depends: none";
    TASKS.replacen(
        "status: planned | issue: | branch: | pr: | depends: none",
        done,
        1,
    )
}

fn epic(name: &str, tasks: &str) -> io::Result<TempDir> {
    let dir = project_with(name, EPIC, tasks)?;
    dir.git(&["branch", "feature/E02-T01-card"])?;
    Ok(dir)
}

#[test]
fn e08_t05_c1_the_cancel_shows_what_exists_and_changes_nothing() {
    let dir = epic("cancel-show", &merged_tasks()).unwrap();
    let before = dir.git_answer(&["status", "--porcelain"]).unwrap();
    let (code, text) = run(&dir, &["epic", "cancel"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    for part in [
        "Merged tasks:\n  T01 card  completed\n",
        "Open tasks:\n  T02 bank  planned\n",
        "  epic/E02-payment\n  feature/E02-T01-card\n",
        "Issues:\n  T01: github#9\n",
        "devflow epic cancel --approved <reason>",
    ] {
        assert!(text.contains(part), "{part}\n{text}");
    }
    assert_eq!(dir.git_answer(&["status", "--porcelain"]).unwrap(), before);
    assert!(read(&dir, PLAN).unwrap().contains("status: in_progress"));
}

#[test]
fn e08_t05_c2_merged_work_that_should_stay_points_to_the_smaller_scope() {
    let dir = epic("cancel-advice", &merged_tasks()).unwrap();
    let (_, text) = run(&dir, &["epic", "cancel"]).unwrap();
    assert!(text.contains("Some work is merged already"), "{text}");
    assert!(
        text.contains("`devflow epic update --cancel <task ID>`"),
        "{text}"
    );
    let nothing = epic("cancel-nothing", TASKS).unwrap();
    let (_, text) = run(&nothing, &["epic", "cancel"]).unwrap();
    assert!(text.contains("Nothing is merged yet."), "{text}");
    assert!(!text.contains("devflow epic update --cancel"), "{text}");
}

#[test]
fn e08_t05_c3_the_cancellation_is_recorded_in_the_plan_the_tasks_and_the_change_log() {
    let dir = epic("cancel-record", &merged_tasks()).unwrap();
    let (code, text) = run(&dir, &["epic", "cancel", "--approved"]).unwrap();
    assert_eq!(code, Some(2), "a reason is needed: {text}");
    let (code, text) = run_named(
        &dir,
        &["epic", "cancel", "--approved", "the bank", "refuses", "us"],
    )
    .unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        read(&dir, PLAN)
            .unwrap()
            .contains("status: cancelled | depends: none")
    );
    let tasks = read(&dir, FILE).unwrap();
    assert!(tasks.contains("status: cancelled"), "{tasks}");
    assert!(
        tasks.contains("status: completed"),
        "the merged task stays: {tasks}"
    );
    let about = read(&dir, ABOUT).unwrap();
    assert!(about.contains(": T02: the bank refuses us\n"), "{about}");
    assert!(
        about.contains(": the epic E02 is cancelled: the bank refuses us\n"),
        "{about}"
    );
    // Only the plan folder and the plan changed, and the epic is no longer open.
    let changed = dir.git_answer(&["status", "--porcelain"]).unwrap();
    assert!(
        changed.lines().all(|line| line.contains("docs/plan/")),
        "{changed}"
    );
    let (_, text) = run(&dir, &["epic", "check"]).unwrap();
    assert!(text.contains("No epic is open"), "{text}");
}

#[test]
fn e08_t05_c3_an_epic_is_cancelled_on_its_own_branch() {
    let dir = epic("cancel-branch", TASKS).unwrap();
    dir.git(&["checkout", "--quiet", "-b", "docs/other"])
        .unwrap();
    let (code, text) = run(&dir, &["epic", "cancel", "--approved", "no money"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("on its own branch"), "{text}");
    assert!(
        !fs::read_to_string(dir.path().join(PLAN))
            .unwrap()
            .contains("cancelled")
    );
}

#[test]
fn e08_t05_c3_with_github_the_open_issues_are_closed_as_not_planned() {
    let dir = project("cancel-github", "trackers: github\n", true, "github#9").unwrap();
    let (code, text) = devflow(&dir, "up", &["epic", "cancel", "--approved", "no money"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("Issue github#9 is closed as not planned."),
        "{text}"
    );
    let log = calls(&dir);
    assert!(
        log.ends_with(
            "issue|close|9|--reason|not planned|--comment|Cancelled with the epic E02: no money|\n"
        ),
        "{log}"
    );
}

/// `run`, with a name for the commit that the cancellation makes: git guesses one on macOS, not
/// everywhere.
fn run_named(dir: &TempDir, args: &[&str]) -> io::Result<(Option<i32>, String)> {
    let output = dir.devflow_command(args).output()?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    ))
}

const REASON: &[&str] = &["epic", "cancel", "--approved", "no", "money"];
const DOCS: &str = "docs/E02-cancelled";

/// A bare repository next to the project, which the project pushes to as `origin`.
fn with_remote(dir: &TempDir) -> io::Result<String> {
    let remote = format!("{}-remote.git", dir.path().display());
    dir.git(&["init", "--quiet", "--bare", &remote])?;
    dir.git(&["remote", "add", "origin", &remote])?;
    dir.git(&["push", "--quiet", "origin", "epic/E02-payment"])?;
    dir.git(&["push", "--quiet", "origin", "feature/E02-T01-card"])?;
    Ok(remote)
}

fn remote_has(remote: &str, branch: &str) -> io::Result<bool> {
    let name = format!("refs/heads/{branch}");
    let output = std::process::Command::new("git")
        .args(["-C", remote, "rev-parse", "--verify", "--quiet", &name])
        .output()?;
    Ok(output.status.success())
}

#[test]
fn e11_t02_c1_the_cancel_carries_the_plan_folder_to_a_docs_branch_made_from_develop() {
    let dir = epic("cancel-docs", &merged_tasks()).unwrap();
    let develop = dir.git_answer(&["rev-parse", "develop"]).unwrap();
    let (code, text) = run_named(&dir, REASON).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains(&format!("the branch {DOCS}")), "{text}");
    assert_eq!(dir.git_answer(&["branch", "--show-current"]).unwrap(), DOCS);
    assert_eq!(
        dir.git_answer(&["rev-parse", &format!("{DOCS}~1")])
            .unwrap(),
        develop,
        "the branch starts at develop and holds one commit"
    );
    let show = |file: &str| {
        dir.git_answer(&["show", &format!("{DOCS}:{file}")])
            .unwrap()
    };
    assert!(show(PLAN).contains("status: cancelled | depends: none"));
    assert!(show(ABOUT).contains(": the epic E02 is cancelled: no money"));
    let tasks = show(FILE);
    assert!(tasks.contains("status: cancelled"), "{tasks}");
    assert!(tasks.contains("status: completed"), "{tasks}");
    assert_eq!(dir.git_answer(&["status", "--porcelain"]).unwrap(), "");
}

#[test]
fn e11_t02_c1_a_cancel_with_changes_that_are_not_committed_is_refused() {
    let dir = epic("cancel-dirty", TASKS).unwrap();
    fs::write(dir.path().join("note.txt"), "mine").unwrap();
    let (code, text) = run_named(&dir, REASON).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not committed"), "{text}");
    let branches = dir.git_answer(&["branch", "--list", DOCS]).unwrap();
    assert_eq!(branches, "");
}

#[test]
fn e11_t02_c2_the_epic_branch_and_the_merged_task_branches_are_deleted_here_and_on_the_remote() {
    let dir = epic("cancel-delete", &merged_tasks()).unwrap();
    let remote = with_remote(&dir).unwrap();
    let (code, text) = run_named(&dir, REASON).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let list = dir.git_answer(&["branch", "--list"]).unwrap();
    assert!(!list.contains("epic/E02-payment"), "{list}");
    assert!(!list.contains("feature/E02-T01-card"), "{list}");
    assert!(list.contains(DOCS) && list.contains("develop"), "{list}");
    assert!(!remote_has(&remote, "epic/E02-payment").unwrap(), "{text}");
    assert!(
        !remote_has(&remote, "feature/E02-T01-card").unwrap(),
        "{text}"
    );
    assert!(text.contains("brings it back"), "{text}");
    let _ = fs::remove_dir_all(&remote);
}

#[test]
fn e11_t02_c2_a_task_branch_with_commits_that_are_not_merged_is_kept_and_named() {
    let dir = epic("cancel-keep", &merged_tasks()).unwrap();
    dir.git(&["checkout", "--quiet", "-b", "feature/E02-T02-bank"])
        .unwrap();
    fs::write(dir.path().join("bank.txt"), "work").unwrap();
    dir.commit_all().unwrap();
    dir.git(&["checkout", "--quiet", "epic/E02-payment"])
        .unwrap();
    let (code, text) = run_named(&dir, REASON).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let list = dir.git_answer(&["branch", "--list"]).unwrap();
    assert!(list.contains("feature/E02-T02-bank"), "{list}");
    assert!(!list.contains("feature/E02-T01-card"), "{list}");
    assert!(
        text.contains("Kept: feature/E02-T02-bank: it has commits"),
        "{text}"
    );
}

#[test]
fn e11_t02_c2_nothing_is_deleted_before_the_docs_branch_is_made() {
    let dir = epic("cancel-order", &merged_tasks()).unwrap();
    dir.git(&["branch", DOCS]).unwrap();
    let (code, text) = run_named(&dir, REASON).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("exists already"), "{text}");
    let list = dir.git_answer(&["branch", "--list"]).unwrap();
    assert!(list.contains("epic/E02-payment"), "{list}");
    assert!(list.contains("feature/E02-T01-card"), "{list}");
}

#[test]
fn e11_t02_c3_a_stopped_commit_changes_nothing_and_the_same_command_goes_on() {
    let dir = epic("cancel-stopped", &merged_tasks()).unwrap();
    let hook = dir.path().join(".git/hooks/pre-commit");
    dir.script(
        ".git/hooks/pre-commit",
        "#!/bin/sh\necho 'stopped by the hook' >&2\nexit 1\n",
    )
    .unwrap();
    let before = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let (code, text) = run_named(&dir, REASON).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("Nothing was changed"), "{text}");
    assert_eq!(
        dir.git_answer(&["branch", "--show-current"]).unwrap(),
        "epic/E02-payment"
    );
    assert_eq!(dir.git_answer(&["rev-parse", "HEAD"]).unwrap(), before);
    assert_eq!(dir.git_answer(&["branch", "--list", DOCS]).unwrap(), "");
    assert_eq!(dir.git_answer(&["status", "--porcelain"]).unwrap(), "");
    fs::remove_file(hook).unwrap();
    let (code, text) = run_named(&dir, REASON).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(dir.git_answer(&["branch", "--show-current"]).unwrap(), DOCS);
}
