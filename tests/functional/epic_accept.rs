//! `devflow epic accept`: only the developer accepts an epic, for the code that was verified.

use std::fs;
use std::io;
use std::process::Output;

use crate::repository::TempDir;
use crate::task_finish::{finish, verify};
use crate::task_start::{TASKS, run};
use crate::task_verify::{change, read, started_with, tests};

const GREEN: [(&str, &str); 2] = [
    ("a::e02_t01_c1_refuses", "ok"),
    ("a::e02_t01_c2_shows", "ok"),
];

const PROOF: &str = "docs/plan/E02-payment/proofs/epic.md";

fn said(output: &Output) -> (Option<i32>, String) {
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    (
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    )
}

fn accept(dir: &TempDir, typed: &str) -> io::Result<(Option<i32>, String)> {
    Ok(said(&dir.devflow_in_terminal(&["epic", "accept"], typed)?))
}

/// An epic with one task, finished and cleaned; `manual` makes its second criterion one that only
/// the developer answers.
fn finished(name: &str, manual: bool) -> io::Result<TempDir> {
    let one = TASKS.split("## T02").next().unwrap_or(TASKS);
    let one = if manual {
        one.replace("C2 [epic]: The card", "C2 [manual]: The card")
    } else {
        one.to_owned()
    };
    let dir = started_with(name, &tests(&GREEN), &one)?;
    verify(&dir)?;
    if manual {
        let output = dir.devflow_in_terminal(&["task", "finish"], "yes\n")?;
        assert_eq!(said(&output).0, Some(0), "{output:?}");
    } else {
        assert_eq!(finish(&dir)?.0, Some(0));
    }
    assert_eq!(run(&dir, &["task", "clean"])?.0, Some(0));
    Ok(dir)
}

/// The epic is verified and reviewed, and both are committed.
pub fn ready(name: &str, manual: bool) -> io::Result<TempDir> {
    let dir = finished(name, manual)?;
    let (code, text) = crate::epic_verify::verified(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = run(&dir, &["epic", "review", "clean"])?;
    assert_eq!(code, Some(0), "{text}");
    dir.commit_all()?;
    Ok(dir)
}

#[test]
fn e08_t03_c2_only_the_developer_in_a_terminal_accepts() {
    let dir = ready("accept-who", false).unwrap();
    let before = read(&dir, PROOF).unwrap();
    let (code, text) = run(&dir, &["epic", "accept"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("in a terminal of their own"), "{text}");
    let output = dir
        .devflow_in_terminal_as_agent(&["epic", "accept"], "yes\n")
        .unwrap();
    let (code, text) = said(&output);
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("only the developer accepts"), "{text}");
    for typed in ["no\n", "y\n", "\n"] {
        let (code, text) = accept(&dir, typed).unwrap();
        assert_eq!(code, Some(1), "{text}");
        assert!(text.contains("was not accepted"), "{text}");
        assert_eq!(read(&dir, PROOF).unwrap(), before);
    }
    let (code, text) = accept(&dir, "yes\n").unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("## Demo"), "the demo is shown: {text}");
    assert!(text.contains("is accepted for the code"), "{text}");
    let proof = read(&dir, PROOF).unwrap();
    let code = proof
        .lines()
        .find_map(|line| line.strip_prefix("Fingerprint: "));
    let accepted = proof
        .lines()
        .find_map(|line| line.strip_prefix("Accepted code: "));
    assert!(code.is_some() && code == accepted, "{proof}");
}

#[test]
fn e08_t03_c3_an_epic_without_a_current_review_or_a_green_proof_is_not_accepted() {
    let dir = finished("accept-gate", false).unwrap();
    let (code, text) = accept(&dir, "yes\n").unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("has no proof"), "{text}");
    crate::epic_verify::verified(&dir).unwrap();
    dir.commit_all().unwrap();
    let (code, text) = accept(&dir, "yes\n").unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("the epic has no review"), "{text}");

    // The proof is for other code.
    run(&dir, &["epic", "review", "clean"]).unwrap();
    change(&dir, "more.sh", "echo\n").unwrap();
    let (code, text) = accept(&dir, "yes\n").unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("is for other code"), "{text}");

    // A red proof is not accepted.
    let red = tests(&[
        ("a::e02_t01_c1_refuses", "FAILED"),
        ("a::e02_t01_c2_shows", "ok"),
    ]);
    change(&dir, "tests.sh", &red).unwrap();
    crate::epic_verify::verified(&dir).unwrap();
    dir.commit_all().unwrap();
    run(&dir, &["epic", "review", "clean"]).unwrap();
    let (code, text) = accept(&dir, "yes\n").unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("is not green"), "{text}");
}

#[test]
fn e08_t03_c3_new_code_takes_the_acceptance_away() {
    let dir = ready("accept-new-code", false).unwrap();
    assert_eq!(accept(&dir, "yes\n").unwrap().0, Some(0));
    dir.commit_all().unwrap();
    change(&dir, "more.sh", "echo\n").unwrap();
    crate::epic_verify::verified(&dir).unwrap();
    assert!(!read(&dir, PROOF).unwrap().contains("Accepted code"));
    dir.commit_all().unwrap();
    let (code, text) = accept(&dir, "yes\n").unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("the review is for other code"), "{text}");
}

#[test]
fn e08_t03_c1_a_manual_criterion_that_the_developer_answered_is_not_asked_again() {
    let dir = ready("accept-manual", true).unwrap();
    let proof = read(&dir, PROOF).unwrap();
    assert!(
        proof.contains("| E02-T01-C2 [manual] | The card is shown. |  | yes |"),
        "{proof}"
    );
    let (code, text) = accept(&dir, "yes\n").unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(!text.contains("Is this so?"), "{text}");
}

#[test]
fn e08_t03_c1_a_manual_criterion_that_is_still_open_is_asked() {
    let dir = ready("accept-open", true).unwrap();
    // As if the answer were missing: the proof is as devflow wrote it, with the row open.
    let file = dir.path().join(PROOF);
    let proof = fs::read_to_string(&file).unwrap();
    fs::write(&file, proof.replace("|  | yes |", "|  | open |")).unwrap();
    let hash = dir.git_answer(&["hash-object", PROOF]).unwrap();
    let seal = dir.path().join(".git/devflow/proofs/E02-epic");
    fs::write(&seal, hash.trim()).unwrap();
    dir.commit_all().unwrap();
    for typed in ["no\n", "yes\nno\n"] {
        let (code, text) = accept(&dir, typed).unwrap();
        assert_eq!(code, Some(1), "{text}");
        assert!(
            text.contains("E02-T01-C2 [manual]: The card is shown."),
            "{text}"
        );
    }
    let (code, text) = accept(&dir, "yes\nyes\n").unwrap();
    assert_eq!(code, Some(0), "{text}");
    let proof = read(&dir, PROOF).unwrap();
    let row = "| E02-T01-C2 [manual] | The card is shown. | answer of the developer on ";
    assert!(
        proof
            .lines()
            .any(|line| line.starts_with(row) && line.ends_with(" | yes |")),
        "{proof}"
    );
}

#[test]
fn e27_t06_c4_the_demo_that_accept_shows_has_the_setup_before_the_build() {
    let dir = finished("accept-demo-setup", false).unwrap();
    let config = read(&dir, ".devflow/config.yml").unwrap();
    change(
        &dir,
        ".devflow/config.yml",
        &format!("setup: true\n{config}"),
    )
    .unwrap();
    let (code, text) = crate::epic_verify::verified(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    run(&dir, &["epic", "review", "clean"]).unwrap();
    dir.commit_all().unwrap();
    let (code, text) = accept(&dir, "yes\n").unwrap();
    assert_eq!(code, Some(0), "{text}");
    let setup = text.find("2. Set it up: `true`").unwrap_or(usize::MAX);
    let build = text.find("3. Build it: `sh check.sh build`").unwrap_or(0);
    assert!(setup < build, "{text}");
}

/// The epic is verified, reviewed and committed, and has criteria of its own: two with a test and
/// one that only the developer answers.
fn ready_with_own_criteria(name: &str) -> io::Result<TempDir> {
    let dir = finished(name, false)?;
    crate::epic_verify::with_own_criteria(&dir, crate::epic_verify::EPIC_WITH_IDS)?;
    let script =
        "passed e02_t01_c1_refuses\npassed e02_t01_c2_shows\npassed e02_c1_a\npassed e02_c2_b";
    change(&dir, "tests.sh", &crate::task_verify::says(script, 0))?;
    let (code, text) = crate::epic_verify::verified(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = run(&dir, &["epic", "review", "clean"])?;
    assert_eq!(code, Some(0), "{text}");
    dir.commit_all()?;
    Ok(dir)
}

#[test]
fn e28_t02_c5_an_open_criterion_of_the_epic_is_asked_and_answered_in_the_proof() -> io::Result<()> {
    let dir = ready_with_own_criteria("accept-own")?;
    let before = read(&dir, PROOF)?;
    assert!(before.contains("| E02-C3 [manual] | The payment looks right. |  | open |"));
    // Anything but yes refuses, and the proof stays as it was.
    for typed in ["no\n", "y\n", "\n"] {
        let (code, text) = accept(&dir, typed)?;
        assert_eq!(code, Some(1), "{text}");
        assert!(
            text.contains("E02-C3 [manual]: The payment looks right."),
            "{text}"
        );
        assert!(text.contains("E02-C3 [manual] was not answered with yes."));
        assert_eq!(read(&dir, PROOF)?, before);
    }
    let (code, text) = accept(&dir, "yes\nyes\n")?;
    assert_eq!(code, Some(0), "{text}");
    let proof = read(&dir, PROOF)?;
    let row = "| E02-C3 [manual] | The payment looks right. | answer of the developer on ";
    assert!(
        proof
            .lines()
            .any(|line| line.starts_with(row) && line.ends_with(" | yes |")),
        "{proof}"
    );
    Ok(())
}

#[test]
fn e28_t02_c6_an_epic_without_ids_is_accepted_as_before() -> io::Result<()> {
    let dir = ready("accept-no-ids", false)?;
    let (code, text) = accept(&dir, "yes\n")?;
    assert_eq!(code, Some(0), "{text}");
    assert!(!text.contains("Is this so?"), "{text}");
    assert!(!read(&dir, PROOF)?.contains("| E02-C"));
    Ok(())
}

#[test]
fn e28_c3_e28_t09_c1_epic_accept_asks_for_the_open_criterion_and_the_demo_lists_the_criteria()
-> io::Result<()> {
    let dir = ready_with_own_criteria("e28-c3")?;
    let proof = read(&dir, PROOF)?;
    let demo = proof.split("## Demo").nth(1).unwrap_or_default();
    for line in [
        "- E02-C1 [epic]: A card is accepted.: green",
        "- E02-C3 [manual]: The payment looks right.: open",
    ] {
        assert!(demo.lines().any(|other| other == line), "{line}\n{demo}");
    }
    let (code, text) = accept(&dir, "no\n")?;
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("E02-C3 [manual]: The payment looks right."),
        "{text}"
    );
    let (code, text) = accept(&dir, "yes\nyes\n")?;
    assert_eq!(code, Some(0), "{text}");
    let row = "| E02-C3 [manual] | The payment looks right. | answer of the developer on ";
    let proof = read(&dir, PROOF)?;
    assert!(
        proof
            .lines()
            .any(|line| line.starts_with(row) && line.ends_with(" | yes |")),
        "{proof}"
    );
    Ok(())
}
