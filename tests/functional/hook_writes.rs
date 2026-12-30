//! `devflow hook pre-tool-use`: a command that passes without a question writes no file that only
//! devflow or the developer writes (E28-T04). The commands are never run: they are only asked
//! to the hook, in a temporary repository.

use std::fs;
use std::io;

use crate::hook_tool::{shell, try_answer};
use crate::repository::TempDir;

fn project(name: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet", "--initial-branch=feature/E28-T04-x"])?;
    fs::write(dir.path().join("README"), "x")?;
    dir.commit_all()?;
    let folder = dir.path().join(".git/devflow");
    fs::create_dir_all(&folder)?;
    fs::write(folder.join("rights"), "git:commit\n")?;
    Ok(dir)
}

fn say(dir: &TempDir, command: &str) -> io::Result<String> {
    Ok(try_answer(dir, &shell(dir, command))?.0)
}

fn all_say(dir: &TempDir, commands: &[&str], word: &str) -> io::Result<()> {
    for command in commands {
        assert_eq!(say(dir, command)?, word, "{command}");
    }
    Ok(())
}

#[test]
fn e28_t04_c1_every_form_of_a_redirection_is_a_target() {
    let dir = project("writes-forms").unwrap();
    all_say(
        &dir,
        &[
            "echo x >& .git/devflow/rights",
            "echo x 2>& .git/devflow/rights",
            "echo x 1<> .git/devflow/rights",
            "echo x >| .git/devflow/rights",
            "echo x &> .git/devflow/rights",
            "echo x > a>.git/devflow/rights",
            "echo x > .GIT/devflow/rights",
        ],
        "deny",
    )
    .unwrap();
    all_say(
        &dir,
        &["ls 2>&1", "ls >&-", "ls 2>/dev/null", "grep x README 2>&1"],
        "allow",
    )
    .unwrap();
    assert_eq!(
        fs::read_to_string(dir.path().join(".git/devflow/rights")).unwrap(),
        "git:commit\n"
    );
}

#[test]
fn e28_t04_c2_the_folder_of_cd_decides_where_a_redirection_goes() {
    let dir = project("writes-cd").unwrap();
    all_say(
        &dir,
        &[
            "cd .git/devflow && echo x > rights",
            "cd .git && echo x > devflow/rights",
            "cd nowhere; echo x > .git/devflow/rights",
        ],
        "deny",
    )
    .unwrap();
    all_say(
        &dir,
        &["cd - && echo x > notes.txt", "echo x > .git/devfl*/rights"],
        "ask",
    )
    .unwrap();
    all_say(
        &dir,
        &["cd src && ls > /dev/null", "cd src && echo x > out.txt"],
        "allow",
    )
    .unwrap();
}

#[test]
fn e28_t04_c3_a_harmless_program_that_writes_is_asked_and_touch_is_refused() {
    let dir = project("writes-harmless").unwrap();
    all_say(
        &dir,
        &[
            "sort -o a b",
            "uniq a b",
            "tree -o out.txt",
            "rg --pre sh x",
            "PATH=. ls",
        ],
        "ask",
    )
    .unwrap();
    all_say(
        &dir,
        &["touch .git/devflow/rights", "mkdir .git/devflow/approvals"],
        "deny",
    )
    .unwrap();
    all_say(
        &dir,
        &[
            "sort a | uniq -c",
            "touch notes.txt",
            "mkdir -p out/x",
            "tree -L 2",
        ],
        "allow",
    )
    .unwrap();
}

#[test]
fn e28_t04_c4_sed_awk_and_find_are_asked_only_when_they_write_or_run() {
    let dir = project("writes-programs").unwrap();
    all_say(
        &dir,
        &[
            "sed -n 'w out.txt' a",
            "awk 'BEGIN{print 1 > \"out.txt\"}'",
            "awk 'BEGIN{print 1 | \"sh\"}'",
            "find . -fprintf out.txt x",
        ],
        "ask",
    )
    .unwrap();
    all_say(
        &dir,
        &[
            "sed -n 1,5p README",
            "awk '{print $1}' README",
            "find . -name x",
            "grep x README 2>&1",
        ],
        "allow",
    )
    .unwrap();
}
