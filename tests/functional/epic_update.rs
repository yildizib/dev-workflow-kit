//! `devflow epic update`: a change of the open epic is shown and recorded.

use std::fs;
use std::io;

use crate::repository::TempDir;
use crate::task_finish::{finish, verify};
use crate::task_start::{EPIC, FILE, TASKS, project, run};
use crate::task_verify::{GREEN, PROOF, change, read, started, started_with, tests};

const ABOUT: &str = "docs/plan/E02-payment/epic.md";
const EPIC_BRANCH: &str = "epic/E02-payment";

/// The line of the change log that ends with `end`.
fn record(epic: &str, end: &str) -> Option<String> {
    let mut lines = epic.lines().filter(|line| line.starts_with("- 20"));
    let line = lines.find(|line| line.ends_with(end))?;
    Some(line.to_owned())
}

fn assert_checked(dir: &TempDir) -> io::Result<()> {
    let (code, text) = run(dir, &["epic", "check"])?;
    assert_eq!(code, Some(0), "{text}");
    Ok(())
}

#[test]
fn e05_t10_c1_a_change_is_shown_and_recorded_only_with_the_approval() {
    let dir = started("update-show", &tests(&GREEN)).unwrap();
    let (code, text) = run(&dir, &["epic", "update"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.starts_with("Nothing differs"), "{text}");
    verify(&dir).unwrap();
    let tasks = read(&dir, FILE).unwrap();
    let less = tasks.replace("A wrong card", "A card");
    change(&dir, FILE, &less).unwrap();
    let before = (read(&dir, PROOF).unwrap(), read(&dir, ABOUT).unwrap());

    let (code, text) = run(&dir, &["epic", "update"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let shown = "\nT01\n  criterion E02-T01-C1 said 'A wrong card is refused.' and says 'A card is \
                 refused.'\n  proof drops: E02-T01-C1\n  waiting for it: T02\n";
    assert!(text.contains(shown), "{text}");
    assert!(text.contains("show this to the developer"), "{text}");
    for args in [&["--approved"][..], &["--approved", "-"], &["yes"]] {
        let (code, text) = run(&dir, &[&["epic", "update"], args].concat()).unwrap();
        assert_eq!(code, Some(2), "{text}");
    }
    let after = (read(&dir, PROOF).unwrap(), read(&dir, ABOUT).unwrap());
    assert_eq!(after, before);
    let (code, text) = run(&dir, &["epic", "check"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("`devflow epic update` shows"), "{text}");

    let args = ["epic", "update", "--approved", "every", "card\nis wrong"];
    let (code, text) = run(&dir, &args).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let epic = read(&dir, ABOUT).unwrap();
    assert!(
        record(&epic, ": T01: every card is wrong").is_some(),
        "{epic}"
    );
    // It counts before and after the commit.
    let (_, text) = run(&dir, &["epic", "update"]).unwrap();
    assert!(text.contains("Next step: commit it"), "{text}");
    assert_checked(&dir).unwrap();
    dir.commit_all().unwrap();
    assert_checked(&dir).unwrap();
    let (_, text) = run(&dir, &["epic", "update"]).unwrap();
    assert!(text.starts_with("Nothing differs"), "{text}");
    // The next change needs its own record.
    let none = less.replace("A card", "No card");
    change(&dir, FILE, &none).unwrap();
    let (code, text) = run(&dir, &["epic", "check"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
}

#[test]
fn e05_t10_c1_without_an_approved_epic_there_is_nothing_to_record() {
    let epic = EPIC.replace("Status: accepted (2026-12-21)", "Status: draft");
    let dir = project("update-draft", &epic).unwrap();
    let (code, text) = run(&dir, &["epic", "update"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not approved yet"), "{text}");
    change(&dir, FILE, &TASKS.replace("Goal: The bank is asked.\n", "")).unwrap();
    change(&dir, ABOUT, EPIC).unwrap();
    let (code, text) = run(&dir, &["epic", "update"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("have mistakes"), "{text}");
    dir.git(&["checkout", "--quiet", "develop"]).unwrap();
    let (code, text) = run(&dir, &["epic", "update"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("no epic is open"), "{text}");
}

#[test]
fn e05_t10_c2_only_the_changed_criterion_loses_its_proof() {
    let third = "- [ ] E02-T01-C3: A card is saved.\nOut of scope: deleting it";
    let three = TASKS.replace("Out of scope: deleting it", third);
    let results = [GREEN[0], ("e02_t01_c3_saved", "ok")];
    let dir = started_with("update-proof", &tests(&results), &three).unwrap();
    verify(&dir).unwrap();
    run(&dir, &["task", "review", "clean"]).unwrap();
    dir.commit_all().unwrap();
    let tasks = read(&dir, FILE).unwrap();
    assert!(tasks.contains("status: verified"), "{tasks}");
    assert_eq!(tasks.matches("[x]").count(), 2, "{tasks}");
    change(&dir, FILE, &tasks.replace("A wrong card", "A lost card")).unwrap();
    let proof = read(&dir, PROOF).unwrap();
    let (code, text) = run(&dir, &["epic", "update", "--approved", "lost"]).unwrap();
    assert_eq!(code, Some(0), "{text}");

    let kept = proof
        .lines()
        .filter(|line| !line.starts_with("| E02-T01-C1 "));
    let kept: String = kept.map(|line| format!("{line}\n")).collect();
    assert_eq!(read(&dir, PROOF).unwrap(), kept);
    let tasks = read(&dir, FILE).unwrap();
    assert!(tasks.contains("status: in_progress"), "{tasks}");
    assert!(tasks.contains("- [ ] E02-T01-C1: A lost card"), "{tasks}");
    assert!(tasks.contains("- [x] E02-T01-C3: "), "{tasks}");
    // The rest of the proof is still known as written by devflow.
    dir.commit_all().unwrap();
    let (code, text) = finish(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("E02-T01-C1 is missing"), "{text}");
    verify(&dir).unwrap();
    let (code, text) = finish(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
}

#[test]
fn e05_t10_c2_a_proof_changed_by_hand_stays_a_bad_one() {
    let dir = started("update-hand", &tests(&GREEN)).unwrap();
    verify(&dir).unwrap();
    let proof = read(&dir, PROOF).unwrap() + "\n";
    change(&dir, PROOF, &proof).unwrap();
    let tasks = read(&dir, FILE).unwrap();
    change(&dir, FILE, &tasks.replace("A wrong card", "A lost card")).unwrap();
    run(&dir, &["epic", "update", "--approved", "lost"]).unwrap();
    dir.commit_all().unwrap();
    let (code, text) = finish(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not as devflow wrote it"), "{text}");
}

#[test]
fn e05_t10_c3_a_completed_task_does_not_change() {
    let dir = started("update-closed", &tests(&GREEN)).unwrap();
    verify(&dir).unwrap();
    let (code, text) = finish(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let tasks = read(&dir, FILE).unwrap();
    for (from, to) in [
        ("A wrong card", "A card"),
        ("status: completed", "status: planned"),
    ] {
        let about = read(&dir, ABOUT).unwrap();
        fs::write(dir.path().join(FILE), tasks.replacen(from, to, 1)).unwrap();
        for args in [
            &["epic", "update"][..],
            &["epic", "update", "--approved", "a"],
        ] {
            let (code, text) = run(&dir, args).unwrap();
            assert_eq!(code, Some(1), "{text}");
            assert!(text.contains("does not change any more: T01"), "{text}");
            assert_eq!(read(&dir, ABOUT).unwrap(), about);
        }
    }
}

#[test]
fn e05_t10_c3_a_task_is_cancelled_only_with_a_reason() {
    let dir = started("update-cancel", &tests(&GREEN)).unwrap();
    let cancel = ["epic", "update", "--cancel", "E02-T01"];
    let approved = [&cancel[..], &["--approved", "nobody", "pays"]].concat();
    let (code, text) = run(&dir, &approved).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains(&format!("git switch {EPIC_BRANCH}")),
        "{text}"
    );
    dir.git(&["checkout", "--quiet", EPIC_BRANCH]).unwrap();
    let before = read(&dir, FILE).unwrap();
    let (code, text) = run(&dir, &cancel).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("status: planned -> cancelled"), "{text}");
    assert!(text.contains("waiting for it: T02"), "{text}");
    let next = "devflow epic update --cancel E02-T01 --approved <reason>";
    assert!(text.contains(next), "{text}");
    assert_eq!(read(&dir, FILE).unwrap(), before);
    for (id, code) in [("T01", 2), ("E03-T01", 1), ("E02-T07", 1)] {
        let args = ["epic", "update", "--cancel", id, "--approved", "a"];
        let (found, text) = run(&dir, &args).unwrap();
        assert_eq!(found, Some(code), "{text}");
    }
    // Typed by hand it has no reason.
    let typed = before.replacen("status: planned", "status: cancelled", 1);
    change(&dir, FILE, &typed).unwrap();
    let (code, text) = run(&dir, &["epic", "check"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("no reason is recorded"), "{text}");
    change(&dir, FILE, &before).unwrap();

    let (code, text) = run(&dir, &approved).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(read(&dir, FILE).unwrap(), typed);
    let epic = read(&dir, ABOUT).unwrap();
    assert!(record(&epic, ": T01: nobody pays").is_some(), "{epic}");
    assert_checked(&dir).unwrap();
    dir.commit_all().unwrap();
    assert_checked(&dir).unwrap();
    let (code, text) = run(&dir, &approved).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("T01 is cancelled, and that is final"),
        "{text}"
    );
}
