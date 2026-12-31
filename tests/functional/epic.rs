use std::fs;
use std::io;
use std::path::Path;

use crate::repository::TempDir;

/// Runs `epic check` in a repository with these files.
fn check(name: &str, files: &[(&str, &str)]) -> io::Result<(Option<i32>, String)> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet"])?;
    for (file, text) in files {
        let path = dir.path().join("docs/plan").join(file);
        fs::create_dir_all(path.parent().unwrap_or(&path))?;
        fs::write(path, text)?;
    }
    let output = dir.devflow(dir.path(), &["epic", "check"])?;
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
status: in_progress | depends: E01
Goal: It pays.
Out of scope: refunds
";

const EPIC: &str = "\
# E02 payment

Goal: It pays.

Out of scope: refunds

## Epic criteria

- A card is accepted.
";

const TASKS: &str = "\
# E02 payment: tasks

## T01 card
status: planned | issue: | branch: | pr: | depends: none
Goal: A card is saved.
- [ ] E02-T01-C1: A card is saved.
Out of scope: more
Documents: none
";

#[test]
fn e04_t03_c1_and_c2_the_mistakes_in_the_tasks_are_shown() {
    let files = |tasks| {
        [
            ("plan.md", PLAN),
            ("E02-payment/epic.md", EPIC),
            ("E02-payment/tasks.md", tasks),
        ]
    };
    let (code, text) = check("epic-good", &files(TASKS)).unwrap();
    let expected = "  E02 epic.md      passed\n  E02 tasks.md     passed\n";
    assert_eq!((code, text.as_str()), (Some(0), expected));
    let broken = TASKS
        .replace("Documents: none\n", "")
        .replace("E02-T01-C1", "E02-T03-C1")
        .replace("depends: none", "depends: T01, T05");
    let (code, text) = check("epic-bad", &files(&broken)).unwrap();
    assert_eq!(code, Some(1), "{text}");
    for expected in [
        "docs/plan/E02-payment/tasks.md:3: task T01 has no documents",
        "tasks.md:4: task T01 depends on T05, which is not in this epic",
        "tasks.md:4: tasks wait for each other: T01 -> T01",
        "tasks.md:6: criterion E02-T03-C1 does not belong to E02-T01",
        "run `devflow epic check` again",
    ] {
        assert!(text.contains(expected), "{text}");
    }
}

#[test]
fn e04_t03_c3_epic_md_has_its_parts_and_the_name_of_the_plan() {
    let broken = EPIC
        .replace("payment", "paying")
        .replace("- A card is accepted.\n", "");
    let files = [
        ("plan.md", PLAN),
        ("E02-payment/epic.md", broken.as_str()),
        ("E02-paying/tasks.md", TASKS),
    ];
    let (code, text) = check("epic-name", &files).unwrap();
    assert_eq!(code, Some(1), "{text}");
    for expected in [
        "docs/plan/E02-payment/epic.md:1: the heading is '# E02 paying', but plan.md names this epic 'E02 payment'",
        "epic.md:1: the epic has no criteria",
        "docs/plan/E02-paying: docs/plan/plan.md names this epic 'E02 payment'; expected docs/plan/E02-payment",
        "not written yet: docs/plan/E02-payment/tasks.md does not exist",
    ] {
        assert!(text.contains(expected), "{text}");
    }
}

const DRAFT: &str = "\
# E02 payment

Status: draft

Goal: It pays.

Out of scope: refunds

## Epic criteria

- E02-C1: A card is accepted.
- E02-C2 [manual]: The developer likes it.
";

/// `epic check` of this epic text, with the right plan and tasks.
fn check_epic(name: &str, epic: &str) -> io::Result<(Option<i32>, String)> {
    let files = [
        ("plan.md", PLAN),
        ("E02-payment/epic.md", epic),
        ("E02-payment/tasks.md", TASKS),
    ];
    check(name, &files)
}

#[test]
fn e28_t01_c2_a_draft_epic_with_wrong_criteria_is_refused_with_their_lines() {
    let (code, text) = check_epic("epic-ids-good", DRAFT).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let broken = DRAFT
        .replace("- E02-C1: A card is accepted.", "- A card is accepted.")
        .replace(
            "- E02-C2 [manual]: The developer likes it.",
            "- E01-C1: One.\n- E02-T01-C1: Two.\n- E02-C3 [epic]: Three.\n- E02-C4: Four.\n- E02-C4: Five.",
        );
    let (code, text) = check_epic("epic-ids-bad", &broken).unwrap();
    assert_eq!(code, Some(1), "{text}");
    for expected in [
        "epic.md:11: the criterion 'A card is accepted.' has no ID; expected '- E02-C1: what is true'",
        "epic.md:12: the criterion E01-C1 does not belong to E02",
        "epic.md:13: E02-T01-C1 is the ID of a task criterion",
        "epic.md:14: the criterion 'E02-C3 [epic]: Three.' is marked [epic]",
        "epic.md:16: the criterion E02-C4 stands twice (line 15)",
    ] {
        assert!(text.contains(expected), "{expected}\n{text}");
    }
}

#[test]
fn e28_t01_c3_an_epic_from_before_the_rule_passes_and_a_half_done_one_does_not() {
    let old = EPIC.replace(
        "# E02 payment\n",
        "# E02 payment\n\nStatus: accepted (2026-12-21)\n",
    );
    for (name, epic) in [("epic-ids-none", EPIC), ("epic-ids-old", old.as_str())] {
        let (code, text) = check_epic(name, epic).unwrap();
        assert_eq!(code, Some(0), "{text}");
    }
    let half = old.replace(
        "- A card is accepted.",
        "- E02-C1: A card is accepted.\n- A card is paid.",
    );
    let (code, text) = check_epic("epic-ids-half", &half).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("epic.md:12: the criterion 'A card is paid.' has no ID"),
        "{text}"
    );
}

#[test]
fn without_an_open_epic_there_is_nothing_to_check() {
    let closed = PLAN.replace("in_progress", "planned");
    for (name, files) in [
        ("epic-none", &[("plan.md", closed.as_str())][..]),
        ("epic-no-plan", &[]),
    ] {
        let (code, text) = check(name, files).unwrap();
        assert_eq!(code, Some(0), "{text}");
        assert!(text.contains("No epic is open"), "{text}");
    }
}

/// Every epic of this repository, as if it were the open one.
#[test]
fn the_epics_of_this_repository_are_in_order() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/plan");
    let read = |file: String| fs::read_to_string(root.join(file)).unwrap();
    let mut checked = 0;
    for entry in fs::read_dir(&root).unwrap() {
        let folder = entry.unwrap().file_name().into_string().unwrap();
        let Some((id, name)) = folder.split_once('-') else {
            continue;
        };
        let plan = PLAN.replace("E02 payment", &format!("{id} {name}"));
        let plan = plan.replace(
            "### E01 skeleton\nstatus: completed",
            "### E99 a\nstatus: completed",
        );
        let plan = plan.replace("depends: E01", "depends: E99");
        let (epic, tasks) = (format!("{folder}/epic.md"), format!("{folder}/tasks.md"));
        let (epic_text, tasks_text) = (read(epic.clone()), read(tasks.clone()));
        let files = [
            ("plan.md", plan.as_str()),
            (epic.as_str(), epic_text.as_str()),
            (tasks.as_str(), tasks_text.as_str()),
        ];
        let (code, text) = check(&format!("epic-own-{id}"), &files).unwrap();
        assert_eq!(code, Some(0), "{folder}: {text}");
        checked += text.matches(" passed\n").count();
    }
    assert!(checked >= 8, "{checked}");
}

#[test]
fn e26_t01_c2_a_name_that_gives_no_branch_is_refused() -> io::Result<()> {
    let long = "card ".repeat(60);
    for (folder, name, why) in [
        ("signs", "!!!", "the name has no letter and no digit"),
        ("long", long.trim(), "the name is too long for a branch"),
    ] {
        let tasks = TASKS.replace("## T01 card", &format!("## T01 {name}"));
        let files = [
            ("plan.md", PLAN),
            ("E02-payment/epic.md", EPIC),
            ("E02-payment/tasks.md", tasks.as_str()),
        ];
        let (code, text) = check(&format!("epic-task-name-{folder}"), &files)?;
        assert_eq!(code, Some(1), "{text}");
        let line = format!("tasks.md:3: broken task heading '## T01 {name}': {why}");
        assert!(text.contains(&line), "{text}");
    }
    Ok(())
}

#[test]
fn e28_c1_e28_t09_c1_epic_check_names_every_wrong_criterion_and_an_old_epic_still_passes() {
    let broken = DRAFT
        .replace("- E02-C1: A card is accepted.", "- A card is accepted.")
        .replace(
            "- E02-C2 [manual]: The developer likes it.",
            "- E01-C1: One.\n- E02-C4: Four.\n- E02-C4: Five.",
        );
    let (code, text) = check_epic("e28-c1-draft", &broken).unwrap();
    assert_eq!(code, Some(1), "{text}");
    for expected in [
        "epic.md:11: the criterion 'A card is accepted.' has no ID",
        "epic.md:12: the criterion E01-C1 does not belong to E02",
        "epic.md:14: the criterion E02-C4 stands twice (line 13)",
    ] {
        assert!(text.contains(expected), "{expected}\n{text}");
    }
    let old = EPIC.replace(
        "# E02 payment\n",
        "# E02 payment\n\nStatus: accepted (2026-12-21)\n",
    );
    let (code, text) = check_epic("e28-c1-old", &old).unwrap();
    assert_eq!(code, Some(0), "{text}");
}
