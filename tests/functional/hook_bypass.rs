//! `devflow hook pre-tool-use`: the steps that are always blocked cannot be reached another way
//! round. Every command here was allowed before the review of E07.

use std::fs;
use std::io;

use crate::hook_tool::{shell, try_answer};
use crate::repository::TempDir;

fn project(name: &str, branch: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet", &format!("--initial-branch={branch}")])?;
    fs::write(dir.path().join("README"), "x")?;
    dir.commit_all()?;
    let folder = dir.path().join(".git/devflow");
    fs::create_dir_all(&folder)?;
    fs::write(
        folder.join("rights"),
        "git:commit\ngit:push\ngit:pull\nissue:open\ncleanup:delete\n",
    )?;
    Ok(dir)
}

fn say(dir: &TempDir, command: &str) -> io::Result<(String, String)> {
    try_answer(dir, &shell(dir, command))
}

#[test]
fn e07_t08_c1_the_hooks_stay_on_whatever_the_command_line_says() {
    let dir = project("bypass-hooks", "feature/E07-T08-x").unwrap();
    for command in [
        "git -c core.hooksPath=/dev/null commit -m x",
        "git config core.hooksPath /dev/null",
        "GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0=/dev/null git commit -m x",
    ] {
        let (word, why) = say(&dir, command).unwrap();
        assert_eq!(word, "deny", "{command}: {why}");
        assert!(why.contains("skipping hooks"), "{why}");
    }
    let (word, why) = say(&dir, "git config user.name Somebody").unwrap();
    assert_eq!(word, "ask", "{why}");
    assert_eq!(say(&dir, "git commit -m 'E07-T08: x'").unwrap().0, "allow");
}

#[test]
fn e07_t08_c2_a_permanent_branch_is_not_entered_by_the_same_command_line() {
    let dir = project("bypass-branch", "feature/E07-T08-x").unwrap();
    for command in [
        "git switch main && git commit -m x",
        "git checkout develop && git push origin HEAD",
    ] {
        let (word, why) = say(&dir, command).unwrap();
        assert_eq!(word, "deny", "{command}: {why}");
        assert!(why.contains("always blocked"), "{why}");
    }
    let on_main = project("bypass-main", "main").unwrap();
    for command in ["git push origin HEAD", "git push", "git commit -m x"] {
        assert_eq!(say(&on_main, command).unwrap().0, "deny", "{command}");
    }
}

#[test]
fn e07_t08_c3_a_redirection_does_not_write_what_an_edit_may_not() {
    let dir = project("bypass-redirect", "feature/E07-T08-x").unwrap();
    for command in [
        "echo x > .devflow/version",
        "echo x >> docs/plan/E01-a/proofs/T01.md",
        "echo '{}' > .claude/settings.json",
        "echo x > .git/devflow/rights",
    ] {
        let (word, why) = say(&dir, command).unwrap();
        assert_eq!(word, "deny", "{command}: {why}");
        assert!(why.contains("a redirection into"), "{why}");
    }
    for command in [
        "echo x > .devflow/config.yml",
        "echo x >> docs/plan/E01-a/tasks.md",
        "echo x > AGENTS.md",
    ] {
        let (word, why) = say(&dir, command).unwrap();
        assert_eq!(word, "ask", "{command}: {why}");
    }
    for command in [
        "echo x > notes.txt",
        "cargo test > /tmp/out.txt 2>&1",
        "git status 2>/dev/null",
    ] {
        assert_eq!(say(&dir, command).unwrap().0, "allow", "{command}");
    }
    // Nothing was written.
    assert!(!dir.path().join(".devflow").exists());
}
