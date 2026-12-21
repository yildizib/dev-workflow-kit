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
    let (code, text) = run(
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
