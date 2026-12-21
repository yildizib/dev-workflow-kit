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
Status: draft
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
        "docs/plan/plan.md:2: the release has no must-have list",
        "docs/plan/plan.md:9: epic E02 has no limits",
        "docs/plan/plan.md:10: epic E02 depends on E03, which is not in the plan",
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
        text.contains("plan.md:6: epics wait for each other: E01 -> E02 -> E01"),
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

/// Runs `devflow plan ...` and gives the exit code and all output.
fn run(dir: &TempDir, args: &[&str]) -> io::Result<(Option<i32>, String)> {
    let args: Vec<_> = ["plan"].iter().chain(args).copied().collect();
    let output = dir.devflow(dir.path(), &args)?;
    let text = [output.stdout, output.stderr].concat();
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    ))
}

fn assert_run(dir: &TempDir, args: &[&str], code: i32, expected: &str) -> io::Result<()> {
    let (found, text) = run(dir, args)?;
    assert_eq!(found, Some(code), "{text}");
    assert!(text.contains(expected), "{text}");
    Ok(())
}

#[test]
fn e04_t07_c1_the_plan_starts_after_the_product_with_the_skeleton() {
    let dir = TempDir::new("plan-new").unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    let product = dir.path().join("docs/product.md");
    let plan = dir.path().join("docs/plan/plan.md");
    let refused = || {
        assert_run(
            &dir,
            &["new"],
            1,
            "has not approved a complete docs/product.md",
        )
        .unwrap();
        assert!(!plan.exists());
    };
    refused();
    dir.devflow(dir.path(), &["product", "start"]).unwrap();
    refused();
    let frame = fs::read_to_string(&product).unwrap();
    // Typed by hand, but empty.
    fs::write(&product, frame.replace("draft", "accepted (2026-12-21)")).unwrap();
    refused();
    fs::write(&product, frame.replace("-->\n", "-->\nAn answer.\n")).unwrap();
    refused();
    let args = ["product", "check", "--approved"];
    let output = dir.devflow(dir.path(), &args).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");

    assert_run(&dir, &["new"], 0, "Written: docs/plan/plan.md").unwrap();
    let text = fs::read_to_string(&plan).unwrap();
    assert!(text.contains("### E01 skeleton\n"), "{text}");
    assert_run(&dir, &["check"], 1, "plan.md:10: epic E01 has no goal").unwrap();
    fs::write(&plan, "mine").unwrap();
    assert_run(&dir, &["new"], 1, "exists already and stays").unwrap();
    assert_eq!(fs::read_to_string(&plan).unwrap(), "mine");
}

#[test]
fn e04_t07_c2_only_a_plan_without_mistakes_is_recorded_as_approved() {
    let dir = TempDir::new("plan-approve").unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    assert_run(&dir, &["check", "--approved"], 1, "`devflow plan new`").unwrap();
    let file = dir.path().join("docs/plan/plan.md");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    for (from, to, expected) in [
        ("Goal: It pays.", "Goal:", "epic E02 has no goal"),
        (
            "Status: draft\n",
            "",
            "plan.md:1: the document has no status",
        ),
        ("draft", "good", "plan.md:1: unknown status 'good'"),
    ] {
        let broken = PLAN.replace(from, to);
        fs::write(&file, &broken).unwrap();
        assert_run(&dir, &["check", "--approved"], 1, expected).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), broken);
    }
    // The documents the plan stands on count too.
    fs::write(&file, PLAN).unwrap();
    let guide = dir.path().join("AGENTS.md");
    fs::write(&guide, "Read `docs/none.md`.\n").unwrap();
    assert_run(
        &dir,
        &["check", "--approved"],
        1,
        "docs/none.md does not exist",
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), PLAN);
    fs::remove_file(guide).unwrap();

    assert_run(&dir, &["check"], 0, "`devflow plan check --approved`").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), PLAN);
    assert_run(
        &dir,
        &["check", "--approved"],
        0,
        "open a pull request into develop",
    )
    .unwrap();
    let text = fs::read_to_string(&file).unwrap();
    assert!(text.starts_with("Status: accepted (20"), "{text}");
    assert_run(
        &dir,
        &["check"],
        0,
        "The developer approved docs/plan/plan.md on 20",
    )
    .unwrap();
}

#[test]
fn e04_t07_c3_show_lists_the_releases_with_their_epics() {
    let dir = TempDir::new("plan-show").unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    assert_run(&dir, &["show"], 1, "`devflow plan new` writes it").unwrap();
    let file = dir.path().join("docs/plan/plan.md");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let more = "## Release 0.2.0: more\nMust have:\n- b\n### E03 refund\nstatus: planned | \
                depends: E01, E02\nGoal: a\nOut of scope: b\n";
    fs::write(&file, format!("{PLAN}{more}")).unwrap();
    let expected = "\
This plan is a draft: the developer has not approved it yet. `devflow plan check` shows what is missing.

Release 0.1.0: first sale
  E01 skeleton  completed
  E02 payment   planned    after E01

Release 0.2.0: more
  E03 refund  planned  after E01, E02
";
    let (code, text) = run(&dir, &["show"]).unwrap();
    assert_eq!((code, text.as_str()), (Some(0), expected));
    let accepted = PLAN.replace("draft", "accepted (2026-12-21)");
    fs::write(&file, accepted).unwrap();
    assert_run(&dir, &["show"], 0, "approved this plan on 2026-12-21").unwrap();
}

/// A project whose approved plan is on `develop`. The work goes on in `docs/more`.
fn with_approved_plan(name: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet", "--initial-branch=develop"])?;
    fs::create_dir_all(dir.path().join("docs/plan"))?;
    let accepted = PLAN.replace("draft", "accepted (2026-12-01)");
    let more = "### E03 refund\nstatus: planned | depends: E02\nGoal: a\nOut of scope: b\n";
    fs::write(dir.path().join("docs/plan/plan.md"), accepted + more)?;
    dir.commit_all()?;
    dir.git(&["checkout", "--quiet", "-b", "docs/more"])?;
    Ok(dir)
}

#[test]
fn e04_t08_c1_a_change_is_shown_and_recorded_with_its_reason() {
    let dir = with_approved_plan("change-record").unwrap();
    assert_run(&dir, &["change"], 0, "Nothing differs").unwrap();
    let file = dir.path().join("docs/plan/plan.md");
    let text = fs::read_to_string(&file).unwrap();
    let changed = text.replace("It pays.", "It pays by card.");
    fs::write(&file, &changed).unwrap();
    let expected = "\nE02\n  goal: 'It pays.' -> 'It pays by card.'\n  needed by: E03\n";
    assert_run(&dir, &["change"], 0, expected).unwrap();
    for wrong in [
        &["change", "--approved"][..],
        &["change", "--approved", " "],
        &["change", "now"],
    ] {
        assert_run(&dir, wrong, 2, "--approved <reason>").unwrap();
    }
    assert_eq!(fs::read_to_string(&file).unwrap(), changed);

    // Also when the change is committed already.
    dir.commit_all().unwrap();
    let approved = ["change", "--approved", "cash is", "too slow"];
    assert_run(&dir, &approved, 0, "Recorded in the change log").unwrap();
    let recorded = fs::read_to_string(&file).unwrap();
    let log = recorded.strip_prefix(&changed).unwrap();
    assert!(log.starts_with("\n## Change log\n\n- 20"), "{log}");
    assert!(log.ends_with(": E02: cash is too slow\n"), "{log}");
    assert_run(&dir, &["change"], 0, "Nothing is left to record").unwrap();
    assert_run(&dir, &approved, 1, "nothing is left to record").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), recorded);
    fs::write(&file, changed.replace("Goal: a\n", "")).unwrap();
    assert_run(&dir, &approved, 1, "has mistakes").unwrap();
}

#[test]
fn e04_t08_c2_a_completed_epic_cannot_be_changed() {
    let dir = with_approved_plan("change-closed").unwrap();
    let file = dir.path().join("docs/plan/plan.md");
    let text = fs::read_to_string(&file).unwrap();
    let changed = text.replace("It starts.", "It starts fast.");
    fs::write(&file, &changed).unwrap();
    let expected = "does not change any more: E01.";
    assert_run(&dir, &["change"], 1, expected).unwrap();
    assert_run(&dir, &["change", "--approved", "x"], 1, expected).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), changed);
    // Nor with a record written by hand.
    fs::write(&file, changed + "## Change log\n- E01: x\n").unwrap();
    assert_run(&dir, &["check"], 1, "plan.md:5: E01 is completed").unwrap();
}

#[test]
fn e04_t08_c3_the_check_refuses_a_change_without_a_record() {
    let dir = with_approved_plan("change-check").unwrap();
    assert_run(&dir, &["check"], 0, "passed").unwrap();
    let file = dir.path().join("docs/plan/plan.md");
    let text = fs::read_to_string(&file).unwrap();
    let changed = text.replace("It pays.", "It pays by card.");
    let expected = "plan.md:9: E02 differs from the approved plan";
    fs::write(&file, &changed).unwrap();
    assert_run(&dir, &["check"], 1, expected).unwrap();
    assert_run(&dir, &["check", "--approved"], 1, expected).unwrap();
    // To make it a draft again is no way around it.
    fs::write(&file, changed.replace("accepted (2026-12-01)", "draft")).unwrap();
    assert_run(&dir, &["check"], 1, expected).unwrap();
    fs::write(&file, &changed).unwrap();
    assert_run(&dir, &["change", "--approved", "x"], 0, "Recorded").unwrap();
    assert_run(&dir, &["check"], 0, "passed").unwrap();

    // What others changed on develop in the meantime is not a change of this branch.
    dir.git(&["checkout", "--quiet", "--force", "develop"])
        .unwrap();
    fs::write(&file, text.replace("refund\n", "back\n")).unwrap();
    dir.commit_all().unwrap();
    dir.git(&["checkout", "--quiet", "docs/more"]).unwrap();
    assert_run(&dir, &["change"], 0, "Nothing differs").unwrap();
}

#[test]
fn a_plan_that_was_never_approved_needs_no_record() {
    let dir = TempDir::new("change-draft").unwrap();
    dir.git(&["init", "--quiet", "--initial-branch=develop"])
        .unwrap();
    assert_run(&dir, &["change"], 1, "no approved plan on develop").unwrap();
    fs::create_dir_all(dir.path().join("docs/plan")).unwrap();
    let file = dir.path().join("docs/plan/plan.md");
    fs::write(&file, PLAN).unwrap();
    dir.commit_all().unwrap();
    fs::write(&file, PLAN.replace("It pays.", "It pays by card.")).unwrap();
    assert_run(&dir, &["check"], 0, "passed").unwrap();
    assert_run(&dir, &["change"], 1, "no approved plan on develop").unwrap();
}

#[test]
fn e04_t09_c2_an_approved_plan_that_is_gone_is_refused() {
    let dir = with_approved_plan("change-gone").unwrap();
    fs::remove_file(dir.path().join("docs/plan/plan.md")).unwrap();
    let expected = "docs/plan/plan.md is gone";
    assert_run(&dir, &["check"], 1, expected).unwrap();
    assert_run(&dir, &["check", "--approved"], 1, expected).unwrap();
    assert_run(&dir, &["change"], 1, expected).unwrap();
}

/// Runs one step of the way and demands the exit code and what the step names as next.
fn step(dir: &TempDir, command: &str, code: i32, next: &str) -> io::Result<()> {
    let args: Vec<_> = command.split(' ').collect();
    let output = dir.devflow(dir.path(), &args)?;
    let text = [output.stdout, output.stderr].concat();
    let text = String::from_utf8_lossy(&text);
    assert_eq!(output.status.code(), Some(code), "{command}: {text}");
    assert!(text.contains(next), "{command}: {text}");
    Ok(())
}

#[test]
fn e04_t09_c1_every_step_to_an_accepted_plan_names_the_next_one() {
    let dir = TempDir::new("the-way").unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    let write = |file: &str, change: &dyn Fn(String) -> String| {
        let file = dir.path().join(file);
        let text = fs::read_to_string(&file).unwrap();
        fs::write(&file, change(text)).unwrap();
    };
    step(&dir, "status", 0, "`devflow product start`").unwrap();
    step(&dir, "plan new", 1, "`devflow product check`").unwrap();
    step(&dir, "product start", 0, "`devflow product check`").unwrap();
    step(&dir, "product check", 1, "`devflow product check`").unwrap();
    write("docs/product.md", &|text| text.replace("-->", "-->\nyes"));
    step(
        &dir,
        "product check",
        0,
        "`devflow product check --approved`",
    )
    .unwrap();
    step(&dir, "product check --approved", 0, "`devflow plan new`").unwrap();
    step(
        &dir,
        "brainstorm new card",
        0,
        "`devflow brainstorm close card",
    )
    .unwrap();
    step(
        &dir,
        "brainstorm new bank",
        0,
        "`devflow brainstorm close bank",
    )
    .unwrap();
    step(
        &dir,
        "brainstorm close card planned E02",
        1,
        "`devflow plan new`",
    )
    .unwrap();
    step(
        &dir,
        "brainstorm close bank dropped no",
        0,
        "`devflow plan new`",
    )
    .unwrap();
    step(&dir, "plan new", 0, "`devflow plan check`").unwrap();
    step(&dir, "plan show", 0, "`devflow plan check`").unwrap();
    step(&dir, "plan check", 1, "`devflow plan check`").unwrap();
    write("docs/plan/plan.md", &|text| {
        let text = text.replace("Must have:", "Must have:\n- a");
        let text = text.replace("Goal:", "Goal: a");
        let text = text.replace("Out of scope:", "Out of scope: b");
        let epic = "### E02 card\nstatus: planned | depends: E01\nGoal: a\nOut of scope: b\n";
        text.replace("## Change log", &format!("{epic}\n## Change log"))
    });
    step(
        &dir,
        "brainstorm close card planned E02",
        0,
        "`devflow plan check`",
    )
    .unwrap();
    step(&dir, "plan check", 0, "`devflow plan check --approved`").unwrap();
    step(&dir, "plan check --approved", 0, "a docs/ branch").unwrap();
    step(&dir, "plan show", 0, "The developer approved this plan").unwrap();
}
