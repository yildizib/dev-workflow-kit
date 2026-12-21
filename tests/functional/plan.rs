use std::fs;
use std::io;

use crate::repository::TempDir;

/// Runs `plan check` in a repository with this plan. Gives the exit code and the output.
fn check(name: &str, plan: Option<&str>) -> io::Result<(Option<i32>, String)> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet"])?;
    let below = dir.path().join("docs/plan");
    fs::create_dir_all(&below)?;
    if let Some(plan) = plan {
        fs::write(below.join("plan.md"), plan)?;
    }
    let output = dir.devflow(&below, &["plan", "check"])?;
    assert!(output.stderr.is_empty(), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok((output.status.code(), text))
}

const PLAN: &str = "\
## Release 0.1.0: first sale
Must have:
- a card can be saved
### E01 skeleton
status: completed | depends: none
Goal: It starts.
Out of scope: the rest
### E02 payment
status: planned | depends: E01
Goal: It pays.
Out of scope: refunds
";

#[test]
fn e04_t01_c1_and_c3_every_mistake_is_shown_in_one_run() {
    let (code, text) = check("plan-good", Some(PLAN)).unwrap();
    assert_eq!(
        (code, text.as_str()),
        (Some(0), "  plan             passed\n")
    );
    let broken = PLAN
        .replace("- a card can be saved\n", "\n")
        .replace("Out of scope: refunds\n", "")
        .replace("depends: E01", "depends: E01, E03");
    let (code, text) = check("plan-bad", Some(&broken)).unwrap();
    assert_eq!(code, Some(1), "{text}");
    for expected in [
        "docs/plan/plan.md:1: the release has no must-have list",
        "docs/plan/plan.md:8: epic E02 has no limits",
        "docs/plan/plan.md:9: epic E02 depends on E03, which is not in the plan",
        "run `devflow plan check` again",
    ] {
        assert!(text.contains(expected), "{text}");
    }
}

#[test]
fn e04_t01_c2_a_cycle_is_shown() {
    let plan = PLAN.replace("depends: none", "depends: E02");
    let (code, text) = check("plan-cycle", Some(&plan)).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("plan.md:5: epics wait for each other: E01 -> E02 -> E01"),
        "{text}"
    );
}

#[test]
fn e04_t01_c3_a_project_without_a_plan_passes_and_hears_it() {
    let (code, text) = check("plan-none", None).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("not written yet: docs/plan/plan.md does not exist"),
        "{text}"
    );
}
