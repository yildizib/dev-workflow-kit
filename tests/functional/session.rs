//! `devflow session`: a new session continues from one file.

use std::fs;
use std::io;

use crate::repository::TempDir;
use crate::task_verify::{GREEN, started, tests};

const FILE: &str = "docs/session.md";

fn project(name: &str) -> io::Result<TempDir> {
    let dir = started(name, &tests(&GREEN))?;
    // The kit writes this line into the .gitignore of every project.
    fs::write(
        dir.path().join(".gitignore"),
        "/.devflow/bin/\n/reports/\ndocs/session.md\n",
    )?;
    dir.commit_all()?;
    Ok(dir)
}

fn run(dir: &TempDir, args: &[&str]) -> io::Result<(Option<i32>, String)> {
    let output = dir.devflow_with_name(dir.path(), args)?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    ))
}

fn file(dir: &TempDir) -> io::Result<String> {
    fs::read_to_string(dir.path().join(FILE))
}

#[test]
fn e07_t05_c1_stop_writes_the_facts_that_a_script_knows_and_git_ignores_the_file() {
    let dir = project("session-stop").unwrap();
    fs::write(dir.path().join("unfinished.rs"), "fn main() {}").unwrap();
    let (code, text) = run(&dir, &["session", "stop"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("docs/session.md is written"), "{text}");
    let session = file(&dir).unwrap();
    for part in [
        "# Session\n",
        "Session: 0\n",
        "## Where\n\nBranch: feature/E02-T01-card\n",
        "Open epic: E02 payment\n",
        "Open task: E02-T01 card (in_progress)\n",
        "## Done in this session\n",
        "## Left\n\n- E02-T01 card (in_progress)\n- E02-T02 bank (planned)\n",
        "## Where the work stopped\n\nUncommitted:\n- unfinished.rs\n",
        "## Checks and tests\n\nE02-T01 has no proof yet.",
        "## Waits for the developer\n\nNothing.\n",
        "## Next step\n\n`devflow ",
        "## Notes of the agent\n\n(none)\n",
    ] {
        assert!(session.contains(part), "{part}\n{session}");
    }
    // Overwritten at every stop: the state of now, not of before.
    fs::remove_file(dir.path().join("unfinished.rs")).unwrap();
    run(&dir, &["session", "stop"]).unwrap();
    assert!(file(&dir).unwrap().contains("Nothing is uncommitted.\n"));
    // Git ignores it: nothing is new, and the line is in the kit.
    assert_eq!(dir.git_answer(&["status", "--porcelain"]).unwrap(), "");
    assert!(include_str!("../../src/core/kit/gitignore").contains("\ndocs/session.md\n"));

    // With a proof, what is valid for the code is told.
    let (code, text) = run(&dir, &["task", "verify"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    dir.commit_all().unwrap();
    run(&dir, &["session", "stop"]).unwrap();
    let session = file(&dir).unwrap();
    assert!(
        session.contains("The proof of E02-T01 is valid for the code of HEAD.\n"),
        "{session}"
    );
    assert!(
        session.contains("- format: passed\n") && session.contains("- tests: passed\n"),
        "{session}"
    );
    // What was done: the commits, as the log has them.
    let done = "## Done in this session\n\n(the session has no start; the last 5 commits)\n- ";
    assert!(session.contains(done), "{session}");
    assert!(session.contains(" all\n"), "{session}");
}

#[test]
fn e07_t05_c1_what_waits_for_the_developer_is_named() {
    let dir = project("session-waits").unwrap();
    let path = dir.path().join("docs/plan/E02-payment/tasks.md");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(
        &path,
        text.replace("- [ ] E02-T01-C2 [epic]", "- [ ] E02-T01-C2 [manual]"),
    )
    .unwrap();
    run(&dir, &["session", "stop"]).unwrap();
    let session = file(&dir).unwrap();
    assert!(
        session.contains("- manual criterion E02-T01-C2: The card is shown.\n"),
        "{session}"
    );
}

#[test]
fn e07_t05_c2_the_agent_adds_notes_that_stay_in_a_part_of_their_own() {
    let dir = project("session-notes").unwrap();
    run(
        &dir,
        &[
            "session",
            "stop",
            "tried   the card route;",
            "ruled out the bank",
        ],
    )
    .unwrap();
    let session = file(&dir).unwrap();
    assert!(
        session.ends_with("## Notes of the agent\n\n- tried the card route; ruled out the bank\n"),
        "{session}"
    );
    // A stop without a note keeps the notes of this session, and a new one is added below.
    run(&dir, &["session", "stop"]).unwrap();
    run(
        &dir,
        &["session", "stop", "a trap: the check script needs bash"],
    )
    .unwrap();
    let session = file(&dir).unwrap();
    assert!(
        session.ends_with(
            "- tried the card route; ruled out the bank\n- a trap: the check script needs bash\n"
        ),
        "{session}"
    );
    // The facts are above, and the notes do not change them.
    assert!(session.contains("Open task: E02-T01 card (in_progress)\n"));
    // The notes of an older session are not carried into a new one.
    let (code, text) = run(&dir, &["session", "start"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("Notes of the agent:\n  tried the card route; ruled out the bank\n"),
        "{text}"
    );
    run(&dir, &["session", "stop"]).unwrap();
    let session = file(&dir).unwrap();
    assert!(
        session.contains("Session: 1\n") && session.ends_with("## Notes of the agent\n\n(none)\n"),
        "{session}"
    );
}

#[test]
fn e07_t05_c3_start_trusts_the_real_state_and_shows_the_difference_and_the_next_step() {
    let dir = project("session-start").unwrap();
    // Without a file the facts are rebuilt.
    let (code, text) = run(&dir, &["session", "start"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains(
            "There is no session file; the facts below are rebuilt from git and the plan."
        ),
        "{text}"
    );
    assert!(text.contains("Branch: feature/E02-T01-card"), "{text}");
    assert!(text.contains("Next step: "), "{text}");
    let state = fs::read_to_string(dir.path().join(".git/devflow/session")).unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    assert_eq!(state, format!("1\n{head}\n"));

    // The file and the state agree.
    run(&dir, &["session", "stop"]).unwrap();
    let (_, text) = run(&dir, &["session", "start"]).unwrap();
    assert!(
        text.contains("The session file is as the state is now."),
        "{text}"
    );

    // Work was done outside the session: a commit and another branch.
    run(&dir, &["session", "stop"]).unwrap();
    fs::write(dir.path().join("other.rs"), "x").unwrap();
    dir.commit_all().unwrap();
    dir.git(&["switch", "--quiet", "--create", "docs/idea"])
        .unwrap();
    let (code, text) = run(&dir, &["session", "start"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("The session file differs from the real state; the real state counts:"),
        "{text}"
    );
    assert!(
        text.contains("branch: the file says 'feature/E02-T01-card', the state is 'docs/idea'"),
        "{text}"
    );
    assert!(text.contains("head: the file says '"), "{text}");
    assert!(text.contains("Branch: docs/idea"), "{text}");
    assert!(text.contains("Next step: "), "{text}");
    // The real state is trusted: the file is not rewritten by a start.
    assert!(file(&dir).unwrap().contains("Branch: feature/E02-T01-card"));
}
