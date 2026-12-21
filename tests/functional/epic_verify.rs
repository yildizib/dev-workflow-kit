//! `devflow epic verify`: the medium QA on a frozen copy and the proof of the epic.

use std::io;

use crate::repository::TempDir;
use crate::task_finish::{finish, verify};
use crate::task_start::{TASKS, run};
use crate::task_verify::{CONFIG, change, read, started_with, tests};

const PROOF: &str = "docs/plan/E02-payment/proofs/epic.md";
const GREEN: [(&str, &str); 2] = [
    ("a::e02_t01_c1_refuses", "ok"),
    ("a::e02_t01_c2_shows", "ok"),
];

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

fn epic_verify(dir: &TempDir) -> io::Result<(Option<i32>, String)> {
    run(dir, &["epic", "verify"])
}

#[test]
fn e08_t02_c1_every_check_runs_on_a_frozen_copy_and_a_failure_is_named() {
    let dir = finished("epic-verify-copy").unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains(".git/devflow/epic"), "{text}");
    for check in [
        "format",
        "lint",
        "build",
        "tests",
        "architecture",
        "functional",
        "end_to_end",
    ] {
        assert!(text.contains(check), "{check}: {text}");
    }
    assert!(text.contains("Epic E02 payment is verified"), "{text}");
    let proof = read(&dir, PROOF).unwrap();
    assert!(
        proof.contains("Written by `devflow epic verify`"),
        "{proof}"
    );
    // What a check writes in the copy stays out of the project.
    assert_eq!(
        dir.git_answer(&["status", "--porcelain"])
            .unwrap()
            .lines()
            .count(),
        1
    );

    // A check that fails is named, and nothing is called verified.
    let broken = CONFIG.replace("lint: sh check.sh lint", "lint: false");
    change(&dir, ".devflow/config.yml", &broken).unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not verified: lint failed"), "{text}");
    assert!(read(&dir, PROOF).unwrap().contains("| lint | failed |"));
}

#[test]
fn e08_t02_c1_the_tests_of_every_criterion_run_again_on_the_final_code() {
    let dir = finished("epic-verify-again").unwrap();
    let proof = |dir: &TempDir| read(dir, PROOF).unwrap();
    epic_verify(&dir).unwrap();
    let text = proof(&dir);
    assert!(text.contains("| E02-T01-C1 |"), "{text}");
    assert!(text.contains("a::e02_t01_c1_refuses"), "{text}");

    // The code of the task was green once; now a test of it is red.
    let red = tests(&[
        ("a::e02_t01_c1_refuses", "FAILED"),
        ("a::e02_t01_c2_shows", "ok"),
    ]);
    change(&dir, "tests.sh", &red).unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("failed: a::e02_t01_c1_refuses"), "{text}");
    assert!(text.contains("E02-T01-C1 is red"), "{text}");
}

#[test]
fn e08_t02_c2_an_epic_criterion_must_turn_green() {
    let dir = finished("epic-verify-epic").unwrap();
    let none = tests(&[("a::e02_t01_c1_refuses", "ok"), ("other", "ok")]);
    change(&dir, "tests.sh", &none).unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("E02-T01-C2 [epic] is empty"), "{text}");
    change(&dir, "tests.sh", &tests(&GREEN)).unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(read(&dir, PROOF).unwrap().contains("| E02-T01-C2 [epic] |"));
}

#[test]
fn e08_t02_c2_the_coverage_of_the_changed_code_must_reach_the_threshold() {
    let dir = finished("epic-verify-coverage").unwrap();
    let config = CONFIG.replace("coverage: sh check.sh coverage", "coverage: sh cov.sh");
    let config = format!("{config}results:\n  coverage: lcov.info\n");
    change(&dir, ".devflow/config.yml", &config).unwrap();
    let report = |reached: u32| {
        format!(
            "printf 'SF:%s/check.sh\\nLF:10\\nLH:{reached}\\nend_of_record\\n' \"$PWD\" > lcov.info\n"
        )
    };
    change(&dir, "cov.sh", &report(5)).unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("the tests reach 50.0% of the code the epic changed"),
        "{text}"
    );
    change(&dir, "cov.sh", &report(9)).unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let proof = read(&dir, PROOF).unwrap();
    assert!(proof.contains("the tests reach 9 of 10 lines"), "{proof}");
}

#[test]
fn e08_t02_c3_the_proof_has_the_fingerprint_and_a_demo_to_follow() {
    let dir = finished("epic-verify-demo").unwrap();
    epic_verify(&dir).unwrap();
    let proof = read(&dir, PROOF).unwrap();
    let code = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    assert!(!code.is_empty());
    for line in [
        "# E02 payment: proof",
        "Fingerprint: ",
        "| E02-T01-C1 | A wrong card is refused. |",
        "| E02-T01-C2 [epic] | The card is shown. | a::e02_t01_c2_shows | green |",
        "## Demo",
        "1. `git switch epic/E02-payment`",
        "2. Build it: `sh check.sh build`",
        "- E02-T01-C2 [epic]: The card is shown.: green",
        "- build: passed",
        "The review of the epic is not complete: the epic has no review",
    ] {
        assert!(proof.contains(line), "{line}\n{proof}");
    }
    // After the review, the demo says so.
    run(&dir, &["epic", "review", "clean"]).unwrap();
    dir.commit_all().unwrap();
    epic_verify(&dir).unwrap();
    let proof = read(&dir, PROOF).unwrap();
    assert!(
        proof.contains("The review of the epic is complete for this code."),
        "{proof}"
    );
}

#[test]
fn e08_t02_c4_only_committed_code_of_a_finished_epic_is_verified() {
    let dir = finished("epic-verify-gate").unwrap();
    std::fs::write(dir.path().join("more.sh"), "echo\n").unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not committed"), "{text}");
    let open = started_with("epic-verify-open", &tests(&GREEN), TASKS).unwrap();
    let (code, text) = epic_verify(&open).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not the branch of the open epic"), "{text}");
}
