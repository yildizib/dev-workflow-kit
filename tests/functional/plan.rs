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
    assert_eq!(code, Some(0), "{text}");
    assert!(text.starts_with("  plan             passed\n"), "{text}");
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

/// Runs `plan check` in a repository with these files.
fn check_files(name: &str, files: &[(&str, &str)]) -> io::Result<(Option<i32>, String)> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet"])?;
    for (file, text) in files {
        let path = dir.path().join(file);
        fs::create_dir_all(path.parent().unwrap_or(&path))?;
        fs::write(path, text)?;
    }
    let output = dir.devflow(dir.path(), &["plan", "check"])?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok((output.status.code(), text))
}

#[test]
fn e04_t02_c1_standards_stand_on_decisions_in_force() {
    let standards = "# Coding standards\n\nBased on the decision records 0001, 0002 and 0003.\n";
    let accepted = "# 0001: A\n\nStatus: accepted (2026-12-21)\n";
    let files = |second| {
        [
            ("docs/coding-standards.md", standards),
            ("docs/architecture/adr/0001-a.md", accepted),
            ("docs/architecture/adr/0002-b.md", second),
            ("docs/architecture/adr/0003-c.md", accepted),
        ]
    };
    let (code, text) = check_files("standards-good", &files(accepted)).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("  standards        passed\n"), "{text}");
    let replaced = files("# 0002: B\n\nStatus: replaced by 0003\n");
    let (code, text) = check_files("standards-bad", &replaced[..3]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    for expected in [
        "docs/coding-standards.md:3: decision record 0002 is not in force; its status is 'replaced by 0003'",
        "docs/coding-standards.md:3: decision record 0003 is not in docs/architecture/adr",
    ] {
        assert!(text.contains(expected), "{text}");
    }
}

#[test]
fn e04_t02_c2_a_reference_of_the_guide_leads_somewhere() {
    let guide = "Read `docs/product.md`.\nWhere it stopped: `docs/session.md`\n";
    let (code, text) = check_files("references-bad", &[("AGENTS.md", guide)]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("AGENTS.md:1: docs/product.md does not exist"),
        "{text}"
    );
    assert!(!text.contains("session.md"), "{text}");
    let files = [("AGENTS.md", guide), ("docs/product.md", "A shop\n")];
    let (code, text) = check_files("references-good", &files).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("  references       passed\n"), "{text}");
}

#[test]
fn the_documents_of_this_repository_are_in_order() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut names = vec![
        "docs/plan/plan.md".to_owned(),
        "docs/coding-standards.md".to_owned(),
    ];
    for entry in fs::read_dir(root.join("docs/architecture/adr")).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        names.push(format!("docs/architecture/adr/{name}"));
    }
    let read = |name: &String| fs::read_to_string(root.join(name)).unwrap();
    let texts: Vec<String> = names.iter().map(read).collect();
    let files = names.iter().map(String::as_str);
    let files: Vec<_> = files.zip(texts.iter().map(String::as_str)).collect();
    let (code, text) = check_files("plan-own", &files).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(text.matches(" passed\n").count(), 2, "{text}");
}
