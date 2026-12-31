//! The mark of an approval: a command with `--approved` works for an agent only after the hook
//! asked the developer for it. The commands run here with no terminal, as an agent has them.

use std::fs;
use std::io;
use std::process::Output;

use crate::epic_start::{FOLDER, PLAN, TAG, fill, project, start};
use crate::hook_tool::{event, quoted, shell, try_answer};
use crate::repository::TempDir;

const APPROVE: [&str; 4] = ["epic", "start", "--approved", TAG];
const REFUSED: &str = "records an approval that only the developer gives";

/// A project with an epic that is filled in and waits for the approval.
fn waiting(name: &str) -> io::Result<TempDir> {
    let dir = project(name, PLAN)?;
    let (code, text) = start(&dir, &["E02"])?;
    assert_eq!(code, Some(0), "{text}");
    fill(&dir)?;
    Ok(dir)
}

fn said(output: &Output) -> (Option<i32>, String) {
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    (
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    )
}

/// Runs devflow with a name for commits; no hook was asked before.
fn run(dir: &TempDir, args: &[&str]) -> io::Result<(Option<i32>, String)> {
    let mut command = dir.command(env!("CARGO_BIN_EXE_devflow"), dir.path());
    for who in ["AUTHOR", "COMMITTER"] {
        command
            .env(format!("GIT_{who}_NAME"), "t")
            .env(format!("GIT_{who}_EMAIL"), "t@t");
    }
    Ok(said(&command.args(args).output()?))
}

/// What the hook answers before the agent runs this command line.
fn hook(dir: &TempDir, line: &str) -> io::Result<String> {
    Ok(try_answer(dir, &shell(dir, line))?.0)
}

fn line(args: &[&str]) -> String {
    format!("devflow {}", args.join(" "))
}

fn epic(dir: &TempDir) -> io::Result<String> {
    fs::read_to_string(dir.path().join(FOLDER).join("epic.md"))
}

/// Adds a line to the tasks of the epic.
fn change_the_tasks(dir: &TempDir) -> io::Result<()> {
    let tasks = dir.path().join(FOLDER).join("tasks.md");
    let text = fs::read_to_string(&tasks)?;
    fs::write(&tasks, text.replace("A card is saved.", "Two are saved."))
}

#[test]
fn e28_t05_c1_an_approval_without_a_mark_is_refused_and_runs_for_the_developer() -> io::Result<()> {
    let dir = waiting("mark-none")?;
    let before = epic(&dir)?;
    let commands: [&[&str]; 6] = [
        &["product", "check", "--approved"],
        &["plan", "check", "--approved"],
        &["plan", "change", "--approved", "a reason"],
        &["epic", "update", "--approved", "a reason"],
        &["epic", "cancel", "--approved", "a reason"],
        &APPROVE,
    ];
    for args in commands {
        let (code, text) = run(&dir, args)?;
        assert_eq!(code, Some(1), "{args:?}: {text}");
        assert!(text.contains(REFUSED), "{args:?}: {text}");
        // A terminal does not help an agent that carries its mark.
        let (code, text) = said(&dir.devflow_in_terminal_as_agent(args, "")?);
        assert_eq!(code, Some(1), "{args:?}: {text}");
        assert!(text.contains(REFUSED), "{args:?}: {text}");
    }
    assert_eq!(epic(&dir)?, before);
    // The developer: each command says or does what it did before.
    for args in commands {
        let (_, text) = said(&dir.devflow_in_terminal(args, "")?);
        assert!(!text.contains(REFUSED), "{args:?}: {text}");
    }
    // Without the approval a command needs no mark.
    let (_, text) = run(&dir, &["epic", "check"])?;
    assert!(!text.contains(REFUSED), "{text}");
    Ok(())
}

#[test]
fn e28_t05_c1_the_developer_approves_an_epic_in_the_terminal_without_a_question_of_the_hook()
-> io::Result<()> {
    let dir = waiting("mark-terminal")?;
    dir.name_the_committer()?;
    let (code, text) = said(&dir.devflow_in_terminal(&["epic", "start", "--approved"], "")?);
    assert_eq!(code, Some(0), "{text}");
    assert!(epic(&dir)?.contains("Status: accepted ("));
    Ok(())
}

#[test]
fn e28_t05_c2_the_question_of_the_hook_lets_the_command_run() -> io::Result<()> {
    let dir = waiting("mark-asked")?;
    assert_eq!(hook(&dir, &line(&APPROVE))?, "ask");
    let (code, text) = run(&dir, &APPROVE)?;
    assert_eq!(code, Some(0), "{text}");
    assert!(epic(&dir)?.contains("Status: accepted ("));
    // A longer line that is asked works too: the yes of the developer is for all of it.
    let dir = waiting("mark-asked-line")?;
    let long = format!("cd . && {} | tail -5", line(&APPROVE));
    assert_eq!(hook(&dir, &long)?, "ask");
    let (code, text) = run(&dir, &APPROVE)?;
    assert_eq!(code, Some(0), "{text}");
    Ok(())
}

#[test]
fn e28_t05_c3_a_mark_is_for_its_words_its_content_and_ten_minutes() -> io::Result<()> {
    let dir = waiting("mark-words")?;
    assert_eq!(
        hook(&dir, "devflow epic cancel --approved 'no money'")?,
        "ask"
    );
    for args in [
        &["epic", "cancel", "--approved", "no time"][..],
        &["epic", "update", "--approved", "no money"],
        &APPROVE,
    ] {
        let (code, text) = run(&dir, args)?;
        assert_eq!(code, Some(1), "{args:?}: {text}");
        assert!(text.contains(REFUSED), "{args:?}: {text}");
    }

    let dir = waiting("mark-content")?;
    assert_eq!(hook(&dir, &line(&APPROVE))?, "ask");
    change_the_tasks(&dir)?;
    let (code, text) = run(&dir, &APPROVE)?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains(REFUSED), "{text}");
    assert_eq!(hook(&dir, &line(&APPROVE))?, "ask");
    let (code, text) = run(&dir, &APPROVE)?;
    assert_eq!(code, Some(0), "{text}");

    let dir = waiting("mark-old")?;
    assert_eq!(hook(&dir, &line(&APPROVE))?, "ask");
    let file = dir.path().join(".git/devflow/approvals/pending");
    let text = fs::read_to_string(&file)?;
    let (time, key) = text.trim().split_once(' ').ok_or(io::ErrorKind::Other)?;
    let time: u64 = time.parse().map_err(io::Error::other)?;
    fs::write(&file, format!("{} {key}\n", time - 11 * 60))?;
    let (code, text) = run(&dir, &APPROVE)?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains(REFUSED), "{text}");
    Ok(())
}

#[test]
fn e28_t05_c4_a_success_uses_the_mark_up() -> io::Result<()> {
    let dir = waiting("mark-used")?;
    assert_eq!(hook(&dir, &line(&APPROVE))?, "ask");
    let (code, text) = run(&dir, &APPROVE)?;
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = run(&dir, &APPROVE)?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains(REFUSED), "{text}");
    assert_eq!(hook(&dir, &line(&APPROVE))?, "ask");
    Ok(())
}

#[test]
fn e28_t05_c4_a_command_that_stopped_half_way_is_not_asked_again() -> io::Result<()> {
    let dir = waiting("mark-half")?;
    // The commit of the approval is stopped, as the review of its secrets stops it.
    dir.script(".git/hooks/pre-commit", "#!/bin/sh\nexit 1\n")?;
    assert_eq!(hook(&dir, &line(&APPROVE))?, "ask");
    let (code, text) = run(&dir, &APPROVE)?;
    assert_ne!(code, Some(0), "{text}");
    assert!(!text.contains(REFUSED), "{text}");
    assert!(epic(&dir)?.contains("Status: accepted ("));
    // Only the command alone passes, not a line with more in it.
    let more = format!("{} && git push", line(&APPROVE));
    assert_eq!(hook(&dir, &more)?, "ask");
    assert_eq!(hook(&dir, &line(&APPROVE))?, "allow");
    fs::remove_file(dir.path().join(".git/hooks/pre-commit"))?;
    let (code, text) = run(&dir, &APPROVE)?;
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(dir.git_answer(&["status", "--porcelain"])?, "");
    Ok(())
}

#[test]
fn e28_t05_c4_a_half_done_approval_of_changed_documents_is_asked_again() -> io::Result<()> {
    let dir = waiting("mark-half-changed")?;
    dir.script(".git/hooks/pre-commit", "#!/bin/sh\nexit 1\n")?;
    assert_eq!(hook(&dir, &line(&APPROVE))?, "ask");
    let (code, text) = run(&dir, &APPROVE)?;
    assert_ne!(code, Some(0), "{text}");
    change_the_tasks(&dir)?;
    let (code, text) = run(&dir, &APPROVE)?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains(REFUSED), "{text}");
    assert_eq!(hook(&dir, &line(&APPROVE))?, "ask");
    Ok(())
}

#[test]
fn e28_t05_c5_after_a_no_the_same_command_is_asked_again() -> io::Result<()> {
    // After a no the tool does not run the command, so the hook only sees it once more.
    let dir = waiting("mark-no")?;
    assert_eq!(hook(&dir, &line(&APPROVE))?, "ask");
    assert_eq!(hook(&dir, &line(&APPROVE))?, "ask");
    assert!(epic(&dir)?.contains("Status: draft"));
    Ok(())
}

#[test]
fn e28_t05_c6_a_tool_that_cannot_ask_is_refused_and_leaves_no_mark() -> io::Result<()> {
    let dir = waiting("mark-codex")?;
    let said = crate::codex_hooks::before_a_command(&dir, &line(&APPROVE))?;
    assert!(said.contains("\"deny\""), "{said}");
    assert!(said.contains("in a terminal of their own"), "{said}");
    let (code, text) = run(&dir, &APPROVE)?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains(REFUSED), "{text}");
    Ok(())
}

#[test]
fn e28_t05_c6_an_approval_that_stands_as_a_check_or_in_run_is_still_asked() -> io::Result<()> {
    let dir = waiting("mark-config")?;
    fs::create_dir_all(dir.path().join(".devflow"))?;
    fs::write(
        dir.path().join(".devflow/config.yml"),
        "checks:\n  lint: devflow epic start --approved\nrun:\n  - devflow plan check\n  - acme\n",
    )?;
    assert_eq!(hook(&dir, "acme run")?, "allow");
    for command in [
        "devflow epic start --approved",
        "devflow plan check --approved",
    ] {
        assert_eq!(hook(&dir, command)?, "ask", "{command}");
    }
    Ok(())
}

/// What the hook answers when the agent edits `file`, or writes into it with the shell.
fn edited(dir: &TempDir, file: &str, from: &str, to: &str) -> io::Result<(String, String)> {
    let input = format!(
        "{{\"file_path\":{},\"old_string\":{},\"new_string\":{}}}",
        quoted(&dir.path().join(file).display().to_string()),
        quoted(from),
        quoted(to)
    );
    try_answer(dir, &event(dir, "Edit", &input, Some("claude-opus-5-5")))
}

#[test]
fn e28_t05_c7_no_hand_turns_a_draft_into_an_approved_document() -> io::Result<()> {
    let dir = waiting("mark-hand")?;
    let files = [
        "docs/product.md".to_owned(),
        "docs/plan/plan.md".to_owned(),
        format!("{FOLDER}/epic.md"),
    ];
    let accepted = "Status: accepted (2026-12-29)";
    for file in &files {
        fs::write(
            dir.path().join(file),
            "# A\n\nStatus: draft\n\nGoal: one.\n",
        )?;
        let (word, why) = edited(&dir, file, "Status: draft", accepted)?;
        assert_eq!(word, "deny", "{file}: {why}");
        assert!(why.contains("only the developer approves"), "{file}: {why}");
        let command = format!("echo '{accepted}' > {file}");
        assert_eq!(hook(&dir, &command)?, "deny", "{command}");
        // Every other edit is as before, in a draft and in an approved document.
        let (word, why) = edited(&dir, file, "Goal: one.", "Goal: two.")?;
        assert_eq!(word, "none", "{file}: {why}");
        fs::write(
            dir.path().join(file),
            format!("# A\n\n{accepted}\n\nGoal: one.\n"),
        )?;
        let (word, why) = edited(&dir, file, "Goal: one.", "Goal: two.")?;
        assert_eq!(word, "none", "{file}: {why}");
        let (word, why) = edited(&dir, file, accepted, "Status: draft")?;
        assert_eq!(word, "none", "{file}: {why}");
    }
    Ok(())
}

#[test]
fn e28_c5_e28_t09_c1_an_approval_runs_only_after_the_question_for_its_content_and_uses_the_mark_up()
-> io::Result<()> {
    let dir = waiting("e28-c5")?;
    let (code, text) = run(&dir, &APPROVE)?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains(REFUSED), "{text}");
    assert_eq!(hook(&dir, &line(&APPROVE))?, "ask");
    let (code, text) = run(&dir, &APPROVE)?;
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = run(&dir, &APPROVE)?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains(REFUSED), "{text}");

    // The mark is for the content that was asked.
    let dir = waiting("e28-c5-content")?;
    assert_eq!(hook(&dir, &line(&APPROVE))?, "ask");
    change_the_tasks(&dir)?;
    let (code, text) = run(&dir, &APPROVE)?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains(REFUSED), "{text}");

    // A command that stops half way keeps it.
    let dir = waiting("e28-c5-half")?;
    dir.script(".git/hooks/pre-commit", "#!/bin/sh\nexit 1\n")?;
    assert_eq!(hook(&dir, &line(&APPROVE))?, "ask");
    let (code, text) = run(&dir, &APPROVE)?;
    assert_ne!(code, Some(0), "{text}");
    assert!(!text.contains(REFUSED), "{text}");
    fs::remove_file(dir.path().join(".git/hooks/pre-commit"))?;
    let (code, text) = run(&dir, &APPROVE)?;
    assert_eq!(code, Some(0), "{text}");
    Ok(())
}

#[test]
fn e28_c6_e28_t09_c1_no_agent_approves_a_document_and_no_unasked_command_writes_a_protected_file()
-> io::Result<()> {
    let dir = waiting("e28-c6")?;
    let accepted = "Status: accepted (2026-12-31)";
    for file in [
        "docs/product.md".to_owned(),
        "docs/plan/plan.md".to_owned(),
        format!("{FOLDER}/epic.md"),
    ] {
        fs::write(
            dir.path().join(&file),
            "# A\n\nStatus: draft\n\nGoal: one.\n",
        )?;
        let (word, why) = edited(&dir, &file, "Status: draft", accepted)?;
        assert_eq!(word, "deny", "{file}: {why}");
        let command = format!("echo '{accepted}' > {file}");
        assert_eq!(hook(&dir, &command)?, "deny", "{command}");
    }
    fs::create_dir_all(dir.path().join(".git/devflow"))?;
    fs::write(dir.path().join(".git/devflow/rights"), "git:commit\n")?;
    for command in [
        "echo x >| .git/devflow/rights",
        "echo x &> .git/devflow/rights",
        "cd .git/devflow && echo x > rights",
        "sort -o .git/devflow/rights README",
        "touch .git/devflow/rights",
    ] {
        assert_ne!(hook(&dir, command)?, "allow", "{command}");
    }
    assert_eq!(
        fs::read_to_string(dir.path().join(".git/devflow/rights"))?,
        "git:commit\n"
    );
    Ok(())
}
