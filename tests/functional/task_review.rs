//! `devflow task review`: the note of the reviewer in the proof of a task.

use std::fs;

use crate::task_start::run;
use crate::task_verify::{GREEN, PROOF, change, read, started, tests};

const DEBTS: &str = "docs/plan/debts.md";

#[test]
fn e05_t07_c1_a_review_belongs_to_the_code_that_was_read() {
    let dir = started("review-code", &tests(&GREEN)).unwrap();
    let (code, text) = run(&dir, &["task", "review"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("git diff epic/E02-payment...HEAD"), "{text}");
    assert!(text.contains("E02-T01-C1: A wrong card"), "{text}");
    let (code, text) = run(&dir, &["task", "review", "clean"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("no proof for this code"), "{text}");

    run(&dir, &["task", "verify"]).unwrap();
    dir.commit_all().unwrap();
    let (code, text) = run(&dir, &["task", "review", "clean"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("complete"), "{text}");
    let proof = read(&dir, PROOF).unwrap();
    let line = |proof: &str, name: &str| {
        let mut lines = proof.lines();
        let found = lines.find_map(|line| line.strip_prefix(name));
        found.map(ToOwned::to_owned)
    };
    let of_proof = line(&proof, "Fingerprint: ");
    assert!(of_proof.is_some());
    assert_eq!(line(&proof, "Reviewed code: "), of_proof);
    assert!(!proof.contains("Outdated"), "{proof}");

    // The same code: the note stays as it is.
    dir.commit_all().unwrap();
    run(&dir, &["task", "verify"]).unwrap();
    assert_eq!(read(&dir, PROOF).unwrap(), proof);
    // New code: the note stays and says that it is old.
    change(&dir, "code.sh", "echo\n").unwrap();
    let (code, text) = run(&dir, &["task", "review", "clean"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    run(&dir, &["task", "verify"]).unwrap();
    let outdated = read(&dir, PROOF).unwrap();
    assert!(outdated.contains("\nOutdated: "), "{outdated}");
    assert_eq!(line(&outdated, "Reviewed code: "), of_proof);
    // It is read again.
    dir.commit_all().unwrap();
    let (code, text) = run(&dir, &["task", "review", "clean"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(!read(&dir, PROOF).unwrap().contains("Outdated"));

    // The code that is not committed was not verified.
    fs::write(dir.path().join("code.sh"), "").unwrap();
    let (code, text) = run(&dir, &["task", "review", "clean"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not committed"), "{text}");
}

#[test]
fn e05_t07_c1_a_proof_changed_by_hand_gets_no_review() {
    let dir = started("review-hand", &tests(&GREEN)).unwrap();
    run(&dir, &["task", "verify"]).unwrap();
    let proof = read(&dir, PROOF).unwrap();
    change(&dir, PROOF, &proof.replace("A wrong card", "A card")).unwrap();
    let (code, text) = run(&dir, &["task", "review", "clean"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not as devflow wrote it"), "{text}");
    run(&dir, &["task", "verify"]).unwrap();
    assert_eq!(read(&dir, PROOF).unwrap(), proof);
}

#[test]
fn e05_t07_c2_a_finding_is_open_fixed_or_a_debt() {
    let dir = started("review-findings", &tests(&GREEN)).unwrap();
    run(&dir, &["task", "verify"]).unwrap();
    let finding = |state: &str, what: &str| {
        let output = run(&dir, &["task", "review", "finding", state, what]);
        output.unwrap()
    };
    for args in [
        &["finding"][..],
        &["finding", "open"],
        &["finding", "bad", "a"],
        &["good"],
    ] {
        let (code, text) = run(&dir, &[&["task", "review"], args].concat()).unwrap();
        assert_eq!(code, Some(2), "{text}");
    }
    let (code, text) = finding("open", "the name\nis wrong");
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("open findings: the name is wrong"), "{text}");
    finding("open", "it is slow");
    let (code, text) = run(&dir, &["task", "review", "clean"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("the name is wrong; it is slow"), "{text}");
    assert!(!dir.path().join(DEBTS).exists());

    finding("fixed", "the name is wrong");
    for _ in 0..2 {
        let (code, text) = finding("debt", "it is slow");
        assert_eq!(code, Some(0), "{text}");
        assert!(text.contains("complete"), "{text}");
    }
    finding("debt", "it is big");
    let proof = read(&dir, PROOF).unwrap();
    let list = "\n- fixed: the name is wrong\n- debt: it is slow\n- debt: it is big\n";
    assert!(proof.ends_with(list), "{proof}");
    let debts = read(&dir, DEBTS).unwrap();
    assert!(debts.starts_with("# Debts\n"), "{debts}");
    let lines: Vec<_> = debts
        .lines()
        .filter(|line| line.starts_with("- "))
        .collect();
    assert_eq!(lines.len(), 2, "{debts}");
    assert!(lines[0].ends_with(", E02-T01: it is slow"), "{debts}");
    assert!(lines[1].ends_with(", E02-T01: it is big"), "{debts}");
}
