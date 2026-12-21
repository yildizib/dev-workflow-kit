use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::repository::TempDir;

/// Gives the exit code and all output.
fn run(dir: &TempDir, args: &[&str]) -> io::Result<(Option<i32>, String)> {
    let args: Vec<_> = ["brainstorm"].iter().chain(args).copied().collect();
    let output = dir.devflow(dir.path(), &args)?;
    let text = [output.stdout, output.stderr].concat();
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    ))
}

fn project(name: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet"])?;
    Ok(dir)
}

/// The only file in the folder of the topics.
fn only_file(dir: &TempDir) -> io::Result<PathBuf> {
    let mut files = fs::read_dir(dir.path().join("docs/brainstorm"))?;
    let file = files.next().ok_or(io::ErrorKind::NotFound)??;
    assert!(files.next().is_none());
    Ok(file.path())
}

fn replace(file: &Path, from: &str, to: &str) -> io::Result<()> {
    let text = fs::read_to_string(file)?;
    assert!(text.contains(from), "{text}");
    fs::write(file, text.replacen(from, to, 1))
}

const QUESTIONS: &str = "leaves the list. -->\n";

#[test]
fn e04_t06_c1_new_writes_a_topic_and_list_shows_all() {
    let dir = project("topic-new").unwrap();
    let (code, text) = run(&dir, &["list"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("`devflow brainstorm new <topic>`"), "{text}");

    let (code, text) = run(&dir, &["new", "card-payment"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let file = only_file(&dir).unwrap();
    let name = file.file_stem().unwrap().to_str().unwrap().to_owned();
    assert!(name.starts_with("20") && name.ends_with("-card-payment"));
    assert_eq!(name.len(), "2026-12-21-card-payment".len());
    let frame = fs::read_to_string(&file).unwrap();
    for part in [
        "Question",
        "What we know",
        "Options",
        "Open questions",
        "Direction",
        "Rough tasks",
    ] {
        assert!(frame.contains(&format!("\n## {part}\n")), "{frame}");
    }

    // Neither again on this day, nor as long as it is open.
    let (code, text) = run(&dir, &["new", "card-payment"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("and it is open"), "{text}");
    let list = format!("{QUESTIONS}\n- [ ] Which bank?\n- [ ] When?\n");
    replace(&file, QUESTIONS, &list).unwrap();
    let folder = file.parent().unwrap();
    fs::write(
        folder.join("2026-01-02-old.md"),
        "Status: planned as E01 to E04.\n",
    )
    .unwrap();
    fs::write(folder.join("notes.md"), "Not a topic\n").unwrap();
    let (code, text) = run(&dir, &["list"]).unwrap();
    let expected = format!(
        "Open:\n  {name}  2 open questions\n\nClosed:\n  2026-01-02-old           \
         planned as E01 to E04.\n"
    );
    assert_eq!((code, text), (Some(0), expected));

    let (code, text) = run(&dir, &["new", "../card"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("only ASCII letters"), "{text}");
}

#[test]
fn e04_t06_c2_a_topic_ends_with_epics_of_the_plan_or_a_reason() {
    let dir = project("topic-close").unwrap();
    run(&dir, &["new", "card"]).unwrap();
    let file = only_file(&dir).unwrap();
    let before = format!("{QUESTIONS}\n- [ ] Which bank?\n");
    replace(&file, QUESTIONS, &before).unwrap();
    let refused = |args: &[&str], code: i32, expected: &str| {
        let before = fs::read_to_string(&file).unwrap();
        let (found, text) = run(&dir, args).unwrap();
        assert_eq!(found, Some(code), "{text}");
        assert!(text.contains(expected), "{text}");
        assert_eq!(fs::read_to_string(&file).unwrap(), before);
    };
    for end in [
        &["close", "card"][..],
        &["close", "card", "planned"],
        &["close", "card", "planned", "soon"],
        &["close", "card", "dropped"],
        &["close", "card", "dropped", " - "],
    ] {
        refused(end, 2, "planned <epic IDs>");
    }
    refused(&["close", "card", "dropped", "no bank"], 1, "Which bank?");
    replace(&file, "- [ ] Which bank?", "- [x] Which bank? Ours.").unwrap();
    refused(
        &["close", "cards", "dropped", "x"],
        1,
        "there is no topic 'cards'",
    );
    refused(
        &["close", "card", "planned", "E02"],
        1,
        "plan.md does not exist",
    );

    let plan = "## Release 0.1.0: first\nMust have:\n- a\n### E01 start\nstatus: planned | \
                depends: none\nGoal: a\nOut of scope: b\n### E02 card\nstatus: planned | \
                depends: E01\nGoal: a\nOut of scope: b\n";
    fs::create_dir_all(dir.path().join("docs/plan")).unwrap();
    fs::write(dir.path().join("docs/plan/plan.md"), plan).unwrap();
    let ids = ["close", "card", "planned", "E02,", "E07"];
    refused(&ids, 1, "not in docs/plan/plan.md: E07.");

    let (code, text) = run(&dir, &["close", "card", "planned", "E02,E01"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let text = fs::read_to_string(&file).unwrap();
    assert!(text.contains("\nStatus: planned as E01, E02 (20"), "{text}");
    refused(&["close", "card", "dropped", "x"], 1, "'card' is not open");
    // The record of this day stays.
    refused(&["new", "card"], 1, "exists already and stays");
}

#[test]
fn e04_t06_c2_a_topic_can_be_dropped_without_a_plan() {
    let dir = project("topic-drop").unwrap();
    run(&dir, &["new", "card"]).unwrap();
    let file = only_file(&dir).unwrap();
    let name = file.file_stem().unwrap().to_str().unwrap().to_owned();
    let folder = file.parent().unwrap();
    fs::write(folder.join("2026-01-02-card.md"), "Status: open\n").unwrap();
    let (code, text) = run(&dir, &["close", "card", "dropped", "no bank"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("Name it with its date"), "{text}");
    let (code, text) = run(&dir, &["close", "2026-01-02-card", "dropped", "x"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("has no part '## Open questions'"), "{text}");
    let (code, text) = run(&dir, &["close", &name, "dropped", "no bank"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let text = fs::read_to_string(&file).unwrap();
    assert!(text.contains("): no bank\n\n## Question\n"), "{text}");
}
