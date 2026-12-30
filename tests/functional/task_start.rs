//! `devflow task start`, `block` and `unblock`, and the lock of the criteria.

use std::fs;
use std::io;

use crate::repository::TempDir;

const PLAN: &str = "\
# Plan

Status: accepted (2026-12-21)

## Release 0.1.0: first sale

Must have:
- a card can be saved

### E02 payment
status: in_progress | depends: none
Goal: It pays.
Out of scope: refunds
";

pub const EPIC: &str = "\
# E02 payment

Status: accepted (2026-12-21)

Goal: It pays.

Out of scope: refunds

## Epic criteria

- A card is accepted.
";

pub const TASKS: &str = "\
# E02 payment: tasks

## T01 card
status: planned | issue: | branch: | pr: | depends: none
Goal: A card is saved.
- [ ] E02-T01-C1: A wrong card is refused.
- [ ] E02-T01-C2 [epic]: The card is shown.
Out of scope: deleting it
Documents: none

## T02 bank
status: planned | issue: | branch: | pr: | depends: T01
Goal: The bank is asked.
- [ ] E02-T02-C1: A payment is made.
Out of scope: refunds
Documents: none
";

pub const FILE: &str = "docs/plan/E02-payment/tasks.md";

/// A project with the open epic E02 on its branch. `develop` knows nothing of it yet.
pub fn project(name: &str, epic: &str) -> io::Result<TempDir> {
    project_with(name, epic, TASKS)
}

pub fn project_with(name: &str, epic: &str, tasks: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet", "--initial-branch=develop"])?;
    fs::create_dir_all(dir.path().join("docs/plan/E02-payment"))?;
    let plan = dir.path().join("docs/plan/plan.md");
    fs::write(&plan, PLAN.replace("in_progress", "planned"))?;
    dir.commit_all()?;
    dir.git(&["checkout", "--quiet", "-b", "epic/E02-payment"])?;
    fs::write(&plan, PLAN)?;
    fs::write(dir.path().join("docs/plan/E02-payment/epic.md"), epic)?;
    fs::write(dir.path().join(FILE), tasks)?;
    dir.commit_all()?;
    Ok(dir)
}

pub fn run(dir: &TempDir, args: &[&str]) -> io::Result<(Option<i32>, String)> {
    let output = dir.devflow(dir.path(), args)?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    let text = String::from_utf8_lossy(&text).into_owned();
    Ok((output.status.code(), text))
}

fn branch(dir: &TempDir) -> io::Result<String> {
    dir.git_answer(&["symbolic-ref", "--short", "HEAD"])
}

fn tasks(dir: &TempDir) -> io::Result<String> {
    fs::read_to_string(dir.path().join(FILE))
}

#[test]
fn e05_t05_c1_a_task_gets_its_branch_and_its_status() {
    let dir = project("task-start", EPIC).unwrap();
    // It may be called from anywhere.
    dir.git(&["checkout", "--quiet", "develop"]).unwrap();
    let (code, text) = run(&dir, &["task", "start", "E02-T02"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("T01 (planned)"), "{text}");
    assert_eq!(branch(&dir).unwrap(), "develop");

    let (code, text) = run(&dir, &["task", "start", "E02-T01"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("C1: A wrong card is refused."), "{text}");
    assert!(text.contains("e02_t01_c1_"), "{text}");
    assert_eq!(branch(&dir).unwrap(), "feature/E02-T01-card");
    let expected = TASKS.replacen(
        "planned | issue: | branch:",
        // No tracker is named, so the issue waits (E06).
        "in_progress | issue: pending | branch: feature/E02-T01-card",
        1,
    );
    assert_eq!(tasks(&dir).unwrap(), expected);
    let commits = ["rev-parse", "HEAD", "epic/E02-payment"];
    let commits = dir.git_answer(&commits).unwrap();
    let mut commits = commits.lines();
    assert_eq!(commits.next(), commits.next());

    // Its status is not on the branch of the epic, but its own branch says that it is open.
    let (code, text) = run(&dir, &["task", "start", "E02-T02"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not committed"), "{text}");
    dir.commit_all().unwrap();
    for (task, why) in [
        ("E02-T02", "feature/E02-T01-card is not finished"),
        ("E02-T01", "has a branch already"),
    ] {
        let (code, text) = run(&dir, &["task", "start", task]).unwrap();
        assert_eq!(code, Some(1), "{text}");
        assert!(text.contains(why), "{text}");
    }
}

#[test]
fn e05_t05_c1_nothing_starts_before_the_approval() {
    for (name, epic) in [
        ("draft", EPIC.replace("accepted (2026-12-21)", "draft")),
        ("none", EPIC.replace("Status: accepted (2026-12-21)\n", "")),
    ] {
        let dir = project(&format!("task-start-{name}"), &epic).unwrap();
        let (code, text) = run(&dir, &["task", "start", "E02-T01"]).unwrap();
        assert_eq!(code, Some(1), "{text}");
        assert!(text.contains("not approved on epic/E02-payment"), "{text}");
        assert_eq!(branch(&dir).unwrap(), "epic/E02-payment");
    }
    let dir = project("task-start-other", EPIC).unwrap();
    let (code, text) = run(&dir, &["task", "start", "E03-T01"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("`devflow epic start E03`"), "{text}");
    let (code, text) = run(&dir, &["task", "start", "T01"]).unwrap();
    assert_eq!(code, Some(2), "{text}");
}

#[test]
fn e05_t05_c2_a_loosened_criterion_is_refused_also_when_it_is_committed() {
    let dir = project("task-lock", EPIC).unwrap();
    let write = |text: &str| fs::write(dir.path().join(FILE), text).unwrap();
    // Before the start the tasks may still be written.
    write(&TASKS.replace("A wrong card", "A card"));
    let (code, text) = run(&dir, &["epic", "check"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    write(TASKS);
    run(&dir, &["task", "start", "E02-T01"]).unwrap();
    let started = tasks(&dir).unwrap();
    let (code, text) = run(&dir, &["epic", "check"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    for (from, to, why) in [
        ("A wrong card", "A card", ":6: criterion E02-T01-C1 said"),
        ("-C1:", "-C1 [manual]:", ":6: criterion E02-T01-C1 was"),
        (
            "- [ ] E02-T01-C2 [epic]: The card is shown.\n",
            "",
            ":3: criterion E02-T01-C2 was removed",
        ),
    ] {
        write(&started.replacen(from, to, 1));
        dir.commit_all().unwrap();
        let (code, text) = run(&dir, &["epic", "check"]).unwrap();
        assert_eq!(code, Some(1), "{text}");
        assert!(text.contains(&format!("{FILE}{why}")), "{text}");
    }
    write(&started.replace("[ ]", "[x]"));
    let (code, text) = run(&dir, &["epic", "check"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
}

#[test]
fn e05_t05_c3_a_task_is_blocked_with_a_reason_and_goes_on() {
    let dir = project("task-block", EPIC).unwrap();
    let (code, text) = run(&dir, &["task", "block", "the key is missing"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not the branch of a task"), "{text}");
    run(&dir, &["task", "start", "E02-T01"]).unwrap();
    let started = tasks(&dir).unwrap();
    for args in [&["task", "block"][..], &["task", "block", " - "]] {
        let (code, text) = run(&dir, args).unwrap();
        assert_eq!(code, Some(2), "{text}");
    }
    let (code, text) = run(&dir, &["task", "unblock"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("in_progress and not blocked"), "{text}");
    assert_eq!(tasks(&dir).unwrap(), started);

    let (code, text) = run(&dir, &["task", "block", "the key\nis missing"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        tasks(&dir)
            .unwrap()
            .contains("\nBlocked: the key is missing\nGoal: ")
    );
    let (_, text) = run(&dir, &["status"]).unwrap();
    assert!(text.contains("blocked (the key is missing)"), "{text}");
    let (code, text) = run(&dir, &["epic", "check"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = run(&dir, &["task", "unblock"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(tasks(&dir).unwrap(), started);
}

#[test]
fn e26_t01_c1_a_name_as_people_write_it_gives_a_branch() -> io::Result<()> {
    for (name, folder, expected) in [
        ("Card registration", "words", "card-registration"),
        ("Pay: by card (v2.0)!", "signs", "pay-by-card-v2-0"),
        ("Ödeme  İADE", "letters", "ödeme-iade"),
        ("~ card ~", "edges", "card"),
        ("card-crash", "plain", "card-crash"),
    ] {
        let text = TASKS.replace("## T01 card", &format!("## T01 {name}"));
        let dir = project_with(&format!("task-name-{folder}"), EPIC, &text)?;
        let (code, said) = run(&dir, &["task", "start", "E02-T01"])?;
        assert_eq!(code, Some(0), "{name}: {said}");
        let own = format!("feature/E02-T01-{expected}");
        assert_eq!(branch(&dir)?, own);
        let text = tasks(&dir)?;
        assert!(text.contains(&format!("## T01 {name}\n")), "{text}");
        assert!(text.contains(&format!("branch: {own} |")), "{text}");
    }
    Ok(())
}

#[test]
fn e26_t01_c3_an_open_task_keeps_the_branch_of_its_status_line() -> io::Result<()> {
    // An older devflow took the name as it was, here with a capital.
    let old = "feature/E02-T01-Card";
    let text = TASKS.replace("## T01 card", "## T01 Card").replacen(
        "planned | issue: | branch:",
        &format!("in_progress | issue: pending | branch: {old}"),
        1,
    );
    let dir = project_with("task-old-branch", EPIC, &text)?;
    // The status of the task is known on the epic branch, and the branch is gone here.
    let (code, said) = run(&dir, &["task", "next"])?;
    assert!(said.contains(old), "{code:?} {said}");
    dir.git(&["checkout", "--quiet", "-b", old])?;
    let (code, said) = run(&dir, &["task", "block", "the bank"])?;
    assert_eq!(code, Some(0), "{said}");
    assert!(tasks(&dir)?.contains(&format!("branch: {old} |")));
    Ok(())
}

#[test]
fn e28_t07_c7_a_configuration_that_cannot_be_read_names_the_way_over_a_docs_branch() {
    let dir = project("task-start-config", EPIC).unwrap();
    fs::create_dir_all(dir.path().join(".devflow")).unwrap();
    fs::write(dir.path().join(".devflow/config.yml"), "{ not: [valid\n").unwrap();
    dir.commit_all().unwrap();
    let (code, text) = run(&dir, &["task", "start", "E02-T01"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains(".devflow/config.yml"), "{text}");
    assert!(text.contains("docs/<topic>"), "{text}");
    assert!(text.contains("pull request into develop"), "{text}");
}
