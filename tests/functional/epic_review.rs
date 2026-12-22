//! `devflow epic review`: the note of the reviewer on the whole epic.

use std::fs;
use std::io;

use crate::repository::TempDir;
use crate::task_finish::{finish, verify};
use crate::task_start::{TASKS, run};
use crate::task_verify::{GREEN, change, read, started_with, tests};

const FILE: &str = "docs/plan/E02-payment/proofs/epic-review.md";
const DEBTS: &str = "docs/plan/debts.md";

/// An epic with one task, which is finished and cleaned. The checkout is on the epic branch.
fn finished(name: &str) -> io::Result<TempDir> {
    let one = TASKS.split("## T02").next().unwrap_or(TASKS);
    let dir = started_with(name, &tests(&GREEN), one)?;
    verify(&dir)?;
    let (code, text) = finish(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = run(&dir, &["task", "clean"])?;
    assert_eq!(code, Some(0), "{text}");
    Ok(dir)
}

fn review(dir: &TempDir, words: &[&str]) -> io::Result<(Option<i32>, String)> {
    let mut args = vec!["epic", "review"];
    args.extend(words);
    run(dir, &args)
}

#[test]
fn e08_t01_c1_the_review_shows_what_to_read() {
    let dir = finished("epic-review-show").unwrap();
    let (code, text) = review(&dir, &[]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("git diff develop...HEAD"), "{text}");
    assert!(text.contains("- A card is accepted."), "{text}");
    assert!(text.contains("out of scope"), "{text}");
    assert!(text.contains("docs/coding-standards.md"), "{text}");
    assert!(text.contains("There is no review yet."), "{text}");
}

#[test]
fn e08_t01_c2_a_clean_review_and_the_findings_are_recorded_for_the_code() {
    let dir = finished("epic-review-record").unwrap();
    let (code, text) = review(&dir, &["clean"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("complete"), "{text}");
    let note = read(&dir, FILE).unwrap();
    assert!(note.contains("Recorded by `devflow epic review`"), "{note}");
    assert!(note.contains("Nothing was found."), "{note}");

    let (code, text) = review(&dir, &["finding", "open", "no test for it"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("open findings"), "{text}");
    let (code, text) = review(&dir, &["clean"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("no test for it"), "{text}");
    review(&dir, &["finding", "debt", "no test for it"]).unwrap();
    let debts = read(&dir, DEBTS).unwrap();
    assert!(debts.contains("E02: no test for it"), "{debts}");
    let (_, text) = review(&dir, &[]).unwrap();
    assert!(
        text.contains("The review of this code is complete."),
        "{text}"
    );
}

#[test]
fn e08_t01_c2_a_review_that_was_changed_by_hand_is_not_extended() {
    let dir = finished("epic-review-hand").unwrap();
    review(&dir, &["clean"]).unwrap();
    let note = read(&dir, FILE).unwrap();
    change(&dir, FILE, &note.replace("Nothing was found.", "Fine.")).unwrap();
    let (code, text) = review(&dir, &["clean"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not as devflow wrote it"), "{text}");
}

#[test]
fn e08_t01_c3_a_review_of_older_code_is_out_of_date() {
    let dir = finished("epic-review-old").unwrap();
    review(&dir, &["clean"]).unwrap();
    dir.commit_all().unwrap();
    let (_, text) = review(&dir, &[]).unwrap();
    assert!(
        text.contains("The review of this code is complete."),
        "{text}"
    );
    change(&dir, "more.sh", "echo more\n").unwrap();
    let (code, text) = review(&dir, &[]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("the review is for other code"), "{text}");
    // The code that is not committed was not read.
    fs::write(dir.path().join("more.sh"), "").unwrap();
    let (code, text) = review(&dir, &["clean"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not committed"), "{text}");
}

#[test]
fn e08_t01_c4_the_review_waits_for_the_last_task_and_the_cleanup() {
    let dir = started_with("epic-review-gate", &tests(&GREEN), TASKS).unwrap();
    // A task of the epic is open: the branch of the task is no place for it, and the epic is not
    // ready on its own branch.
    let (code, text) = review(&dir, &[]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not the branch of the open epic"), "{text}");
    dir.git(&["checkout", "--quiet", "epic/E02-payment"])
        .unwrap();
    let (code, text) = review(&dir, &["clean"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("tasks are not closed: T01 card, T02 bank"),
        "{text}"
    );

    // The task is finished, and its branch is still there.
    let one = TASKS.split("## T02").next().unwrap_or(TASKS);
    let dir = started_with("epic-review-left", &tests(&GREEN), one).unwrap();
    verify(&dir).unwrap();
    finish(&dir).unwrap();
    let (code, text) = review(&dir, &["clean"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("`devflow task clean`"), "{text}");
}
