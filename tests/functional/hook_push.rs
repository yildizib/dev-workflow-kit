use std::fs;
use std::io;
use std::process::Output;

use crate::hook_branches::{git, project};
use crate::repository::TempDir;

/// Fails when a file of the project says `bad`, and writes down that it ran.
const CHECK: &str = r#"#!/bin/sh
echo "$1" >> "$LOG"
if grep -q bad code.txt; then echo "$1 found it"; exit 3; fi
"#;

/// A project with a remote that has its three permanent branches.
fn with_remote(name: &str) -> io::Result<(TempDir, TempDir)> {
    let remote = TempDir::new(&format!("{name}-remote"))?;
    remote.git(&["init", "--quiet", "--bare"])?;
    let dir = project(name)?;
    let config = dir.path().join(".devflow/config.yml");
    let mut text = fs::read_to_string(&config)?;
    for name in ["build", "tests", "architecture", "functional", "coverage"] {
        let command = format!("\n  {name}: sh check.sh {name}\n");
        text = text.replace(&format!("\n  {name}:\n"), &command);
    }
    fs::write(config, text)?;
    dir.script("check.sh", CHECK)?;
    fs::write(dir.path().join("code.txt"), "good")?;
    dir.git(&["add", "--all"])?;
    commit(&dir, "The checks")?;
    let address = remote.path().display().to_string();
    dir.git(&["remote", "add", "origin", &address])?;
    let output = push(&dir, &["origin", "main", "develop", "gh-pages"])?;
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    Ok((dir, remote))
}

/// Commits what is staged without a hook, as somebody does who is in a hurry.
fn commit(dir: &TempDir, message: &str) -> io::Result<()> {
    let message = format!("--message={message}");
    let output = git(dir, &["commit", "--quiet", "--no-verify", &message])?;
    assert!(output.status.success(), "{output:?}");
    Ok(())
}

fn write(dir: &TempDir, file: &str, text: &str) -> io::Result<()> {
    fs::write(dir.path().join(file), text)?;
    dir.git(&["add", file])?;
    commit(dir, "Change")
}

fn push(dir: &TempDir, args: &[&str]) -> io::Result<Output> {
    let mut command = dir.command("git", dir.path());
    command.env("LOG", dir.path().join(".git/checks.log"));
    command.args(["push", "--quiet"]).args(args).output()
}

/// The checks that ran since the last time.
fn ran(dir: &TempDir) -> io::Result<String> {
    let log = dir.path().join(".git/checks.log");
    match fs::read_to_string(&log) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        text => {
            fs::remove_file(log)?;
            Ok(text?.replace('\n', " ").trim().to_owned())
        }
    }
}

fn assert_refused(remote: &TempDir, output: &Output, expected: &str) -> io::Result<()> {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains(expected), "{message}");
    // Nothing arrived, neither a new branch nor a new commit.
    let branches = remote.git_answer(&["for-each-ref", "--format=%(refname:short)"])?;
    assert_eq!(branches, "develop\ngh-pages\nmain");
    Ok(())
}

fn assert_accepted(output: &Output) {
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}

#[test]
fn e03_t06_c1_a_permanent_branch_is_pushed_once_and_never_again() {
    // The first push of all three is part of this.
    let (dir, remote) = with_remote("push-permanent").unwrap();
    let before = remote.git_answer(&["for-each-ref"]).unwrap();
    write(&dir, "code.txt", "better").unwrap();
    dir.git(&["branch", "--force", "main"]).unwrap();
    dir.git(&["checkout", "--quiet", "-b", "feature/E01-T01-code"])
        .unwrap();
    for target in [
        &["origin", "develop"][..],
        &["origin", "main"],
        &["origin", "HEAD:develop"],
        &["origin", "HEAD:refs/heads/main"],
        &["--force", "origin", "HEAD:gh-pages"],
        &["origin", "--delete", "gh-pages"],
        &["--all", "origin"],
    ] {
        let output = push(&dir, target).unwrap();
        assert_refused(&remote, &output, "only by a merged pull request").unwrap();
    }
    assert_eq!(remote.git_answer(&["for-each-ref"]).unwrap(), before);
    assert_eq!(ran(&dir).unwrap(), "");
}

#[test]
fn e03_t06_c2_a_task_or_fix_branch_needs_its_checks_and_tests() {
    let (dir, remote) = with_remote("push-task").unwrap();
    for branch in ["feature/E01-T01-code", "hotfix/E01-crash"] {
        dir.git(&["checkout", "--quiet", "-b", branch, "develop"])
            .unwrap();
        write(&dir, "code.txt", "bad").unwrap();
        // What is pushed counts, not what lies in the folder.
        fs::write(dir.path().join("code.txt"), "good").unwrap();
        let output = push(&dir, &["origin", branch]).unwrap();
        assert_refused(&remote, &output, "failed: build. ").unwrap();
        let shown = String::from_utf8_lossy(&output.stderr);
        assert!(shown.contains("build found it"), "{shown}");
        assert_eq!(ran(&dir).unwrap(), "build");
        dir.git(&["checkout", "--quiet", "code.txt"]).unwrap();
    }

    write(&dir, "code.txt", "better").unwrap();
    fs::write(dir.path().join("code.txt"), "bad").unwrap();
    // Another branch than the one that is checked out.
    dir.git(&["branch", "feature/E01-T02-other"]).unwrap();
    assert_accepted(&push(&dir, &["origin", "feature/E01-T02-other"]).unwrap());
    assert_eq!(ran(&dir).unwrap(), "build tests architecture");
    dir.git(&["checkout", "--quiet", "code.txt"]).unwrap();

    // The code is there already; only a document is new.
    dir.git(&["checkout", "--quiet", "feature/E01-T02-other"])
        .unwrap();
    write(&dir, "docs/idea.md", "An idea").unwrap();
    assert_accepted(&push(&dir, &["origin", "HEAD"]).unwrap());
    assert_eq!(ran(&dir).unwrap(), "");
    assert_accepted(&push(&dir, &["origin", "--delete", "feature/E01-T02-other"]).unwrap());
}

#[test]
fn e03_t06_c2_the_other_branches_need_a_clean_scan_of_every_new_commit() {
    // In two parts, so that this file holds no secret itself.
    let token = ["ghp_k2Jd8sLq0Zx7Vb4N", "m1Rt6Yw3Pc9Ha5Ge2TfU"].concat();
    let (dir, remote) = with_remote("push-scan").unwrap();
    for (branch, start) in [
        ("kit/new", "develop"),
        ("epic/E01-start", "develop"),
        ("pages/news", "gh-pages"),
    ] {
        dir.git(&["checkout", "--quiet", "-b", branch, start])
            .unwrap();
        write(&dir, "note.txt", &format!("Use {token}\n")).unwrap();
        let commit = dir
            .git_answer(&["rev-parse", "--short=12", "HEAD"])
            .unwrap();
        // A later commit takes it out of the files, but not out of the history.
        write(&dir, "note.txt", "Use the token\n").unwrap();
        let output = push(&dir, &["origin", "HEAD"]).unwrap();
        let expected = format!("note.txt:1:5: GitHub token (ghp_...) in commit {commit}");
        assert_refused(&remote, &output, &expected).unwrap();
        assert!(!format!("{output:?}").contains(&token), "{output:?}");

        dir.git(&["reset", "--quiet", "--hard", start]).unwrap();
        write(&dir, "note.txt", "Use the token\n").unwrap();
        assert_accepted(&push(&dir, &["origin", "HEAD"]).unwrap());
        assert_accepted(&push(&dir, &["origin", "--delete", branch]).unwrap());
        assert_eq!(ran(&dir).unwrap(), "", "{branch}");
    }
}

#[test]
fn e03_t06_c2_a_false_alarm_in_a_commit_can_be_released() {
    let token = ["ghp_k2Jd8sLq0Zx7Vb4N", "m1Rt6Yw3Pc9Ha5Ge2TfU"].concat();
    let (dir, remote) = with_remote("push-allow").unwrap();
    dir.git(&["checkout", "--quiet", "-b", "kit/idea"]).unwrap();
    write(&dir, "note.txt", &token).unwrap();
    let output = push(&dir, &["origin", "HEAD"]).unwrap();
    assert_refused(&remote, &output, "note.txt:1:1:").unwrap();
    let allow = ["secrets", "allow", "note.txt:1:1", "from the manual"];
    let output = dir.devflow(dir.path(), &allow).unwrap();
    assert_accepted(&output);
    // The list has to be part of what is pushed.
    let output = push(&dir, &["origin", "HEAD"]).unwrap();
    assert_refused(&remote, &output, "note.txt:1:1:").unwrap();
    commit(&dir, "Release it").unwrap();
    assert_accepted(&push(&dir, &["origin", "HEAD"]).unwrap());
}

#[test]
fn e03_t06_c2_a_merge_is_scanned_for_what_it_brings_itself() {
    let token = ["ghp_k2Jd8sLq0Zx7Vb4N", "m1Rt6Yw3Pc9Ha5Ge2TfU"].concat();
    let (dir, remote) = with_remote("push-merge").unwrap();
    dir.git(&["checkout", "--quiet", "-b", "docs/one"]).unwrap();
    write(&dir, "note.txt", "one\n").unwrap();
    dir.git(&["checkout", "--quiet", "-b", "docs/two", "develop"])
        .unwrap();
    write(&dir, "note.txt", "two\n").unwrap();
    let output = git(&dir, &["merge", "--quiet", "docs/one"]).unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    // The secret is only in how the conflict was solved.
    write(&dir, "note.txt", &format!("one\n{token}\n")).unwrap();
    let output = push(&dir, &["origin", "HEAD"]).unwrap();
    assert_refused(&remote, &output, "note.txt:2:1: GitHub token").unwrap();
}

#[test]
fn a_branch_of_no_known_kind_is_not_pushed_and_a_tag_is() {
    let (dir, remote) = with_remote("push-names").unwrap();
    dir.git(&["checkout", "--quiet", "-b", "my-work"]).unwrap();
    let output = push(&dir, &["origin", "HEAD"]).unwrap();
    assert_refused(&remote, &output, "git branch --move").unwrap();
    dir.git(&["tag", "v0.1.0"]).unwrap();
    assert_accepted(&push(&dir, &["origin", "v0.1.0"]).unwrap());
}

#[test]
fn e03_t09_c1_a_branch_is_pushed_while_a_merge_has_a_conflict() {
    let (dir, remote) = with_remote("push-conflict").unwrap();
    for (branch, code) in [
        ("feature/E01-T01-good", "better"),
        ("feature/E01-T02-bad", "bad"),
    ] {
        dir.git(&["checkout", "--quiet", "-b", branch, "develop"])
            .unwrap();
        write(&dir, "code.txt", code).unwrap();
    }
    let output = git(&dir, &["merge", "--quiet", "feature/E01-T01-good"]).unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let output = push(&dir, &["origin", "feature/E01-T02-bad"]).unwrap();
    assert_refused(&remote, &output, "failed: build. ").unwrap();
    assert_accepted(&push(&dir, &["origin", "feature/E01-T01-good"]).unwrap());
    let status = dir.git_answer(&["status", "--porcelain"]).unwrap();
    assert_eq!(status, "UU code.txt");
}

#[test]
fn e03_t09_c2_a_tag_is_scanned_too() {
    let token = ["ghp_k2Jd8sLq0Zx7Vb4N", "m1Rt6Yw3Pc9Ha5Ge2TfU"].concat();
    let (dir, remote) = with_remote("push-tag").unwrap();
    dir.git(&["checkout", "--quiet", "-b", "docs/idea"])
        .unwrap();
    write(&dir, "note.txt", &token).unwrap();
    dir.git(&["tag", "light"]).unwrap();
    let name = [
        "tag",
        "--annotate",
        "--no-sign",
        "--message=x",
        "full",
        "HEAD",
    ];
    assert_eq!(git(&dir, &name).unwrap().status.code(), Some(0));
    write(&dir, "note.txt", "Use the token\n").unwrap();
    for tag in ["light", "full"] {
        let output = push(&dir, &["origin", tag]).unwrap();
        assert_refused(&remote, &output, "note.txt:1:1: GitHub token").unwrap();
    }
    let allow = ["secrets", "allow", "note.txt:1:1", "from the manual"];
    assert_accepted(&dir.devflow(dir.path(), &allow).unwrap());
    commit(&dir, "Release it").unwrap();
    assert_accepted(&push(&dir, &["origin", "light", "full"]).unwrap());
    assert_accepted(&push(&dir, &["origin", "--delete", "light"]).unwrap());
}

#[test]
fn e04_t04_c1_a_docs_branch_with_a_broken_plan_is_not_pushed() {
    let (dir, remote) = with_remote("push-plan").unwrap();
    let plan = "Status: draft\n## Release 0.1.0: first\nMust have:\n- a\n### E01 start\nstatus: planned | \
                depends: none\nGoal: a\nOut of scope: b\n";
    let broken = plan.replace("depends: none", "depends: E07");
    dir.git(&["checkout", "--quiet", "-b", "docs/plan"])
        .unwrap();
    fs::create_dir_all(dir.path().join("docs/plan")).unwrap();
    write(&dir, "docs/plan/plan.md", &broken).unwrap();

    // Corrected in the working copy, but not in the commit.
    fs::write(dir.path().join("docs/plan/plan.md"), plan).unwrap();
    let output = push(&dir, &["origin", "HEAD"]).unwrap();
    assert_refused(&remote, &output, "plan.md:6: epic E01 depends on E07").unwrap();
    assert_refused(&remote, &output, "has mistakes. Correct them, commit").unwrap();

    dir.git(&["add", "--all"]).unwrap();
    commit(&dir, "Correct it").unwrap();
    // Broken in the working copy, but not in the commit.
    fs::write(dir.path().join("docs/plan/plan.md"), &broken).unwrap();
    assert_accepted(&push(&dir, &["origin", "HEAD"]).unwrap());
    let file = fs::read_to_string(dir.path().join("docs/plan/plan.md")).unwrap();
    assert_eq!(file, broken);
    // Only documents are checked, and only on a docs/ branch.
    assert_eq!(ran(&dir).unwrap(), "");
    dir.git(&["checkout", "--quiet", "-b", "kit/plan"]).unwrap();
    write(&dir, "docs/plan/plan.md", &broken).unwrap();
    assert_accepted(&push(&dir, &["origin", "HEAD"]).unwrap());
}

#[test]
fn e04_t04_c1_a_reference_leads_to_a_file_of_the_commit() {
    let (dir, remote) = with_remote("push-reference").unwrap();
    dir.git(&["checkout", "--quiet", "-b", "docs/guide"])
        .unwrap();
    let guide = dir.path().join("AGENTS.md");
    let text = fs::read_to_string(&guide).unwrap() + "\nRead `docs/product.md`.\n";
    write(&dir, "AGENTS.md", &text).unwrap();
    // It is there, but nobody else gets it.
    fs::write(dir.path().join("docs/product.md"), "A shop\n").unwrap();
    let output = push(&dir, &["origin", "HEAD"]).unwrap();
    assert_refused(&remote, &output, "docs/product.md does not exist").unwrap();
    dir.git(&["add", "--all"]).unwrap();
    commit(&dir, "Add it").unwrap();
    assert_accepted(&push(&dir, &["origin", "HEAD"]).unwrap());
}

#[test]
fn e04_t08_c3_a_docs_branch_with_an_unrecorded_change_is_not_pushed() {
    let (dir, remote) = with_remote("push-change").unwrap();
    let plan = "Status: accepted (2026-12-01)\n## Release 0.1.0: first\nMust have:\n- a\n### E01 \
                start\nstatus: planned | depends: none\nGoal: a\nOut of scope: b\n";
    fs::create_dir_all(dir.path().join("docs/plan")).unwrap();
    write(&dir, "docs/plan/plan.md", plan).unwrap();
    dir.git(&["checkout", "--quiet", "-b", "docs/plan"])
        .unwrap();
    let changed = plan.replace("Goal: a", "Goal: c");
    write(&dir, "docs/plan/plan.md", &changed).unwrap();
    let output = push(&dir, &["origin", "HEAD"]).unwrap();
    assert_refused(&remote, &output, "plan.md:5: E01 differs from the approved").unwrap();
    let recorded = changed + "## Change log\n- 2026-12-21: E01: x\n";
    write(&dir, "docs/plan/plan.md", &recorded).unwrap();
    assert_accepted(&push(&dir, &["origin", "HEAD"]).unwrap());
}

#[test]
fn e28_t07_c3_a_documents_branch_with_code_against_develop_is_not_pushed() {
    let (dir, remote) = with_remote("push-docs-code").unwrap();
    dir.git(&["checkout", "--quiet", "-b", "docs/idea"])
        .unwrap();
    fs::create_dir_all(dir.path().join("docs")).unwrap();
    write(&dir, "docs/idea.md", "An idea\n").unwrap();
    // Committed past the hook of a commit, the code is still stopped on the way out.
    write(&dir, "main.rs", "fn main() {}\n").unwrap();
    let output = push(&dir, &["origin", "HEAD"]).unwrap();
    assert_refused(&remote, &output, "takes documents only").unwrap();
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("main.rs"), "{message}");
    dir.git(&["rm", "--quiet", "main.rs"]).unwrap();
    commit(&dir, "Take the code out").unwrap();
    // The history still holds it, but the changes against develop are documents.
    assert_accepted(&push(&dir, &["origin", "HEAD"]).unwrap());
}

#[test]
fn e28_c8_e28_t09_c1_a_documents_branch_with_code_is_refused_and_develop_cannot_be_moved() {
    let (dir, remote) = with_remote("e28-c8").unwrap();
    dir.git(&["checkout", "--quiet", "-b", "docs/idea"])
        .unwrap();
    fs::write(dir.path().join("main.rs"), "fn main() {}\n").unwrap();
    dir.git(&["add", "main.rs"]).unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let output = git(&dir, &["commit", "--quiet", "--message=Code"]).unwrap();
    assert_ne!(output.status.code(), Some(0), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("takes documents only"), "{message}");
    assert_eq!(dir.git_answer(&["rev-parse", "HEAD"]).unwrap(), head);
    // Committed past the hook, it is refused on the way out.
    commit(&dir, "Code").unwrap();
    let output = push(&dir, &["origin", "HEAD"]).unwrap();
    assert_refused(&remote, &output, "takes documents only").unwrap();

    let answer = |command: &str| {
        let input = crate::hook_tool::shell(&dir, command);
        crate::hook_tool::try_answer(&dir, &input).unwrap()
    };
    for command in [
        "git update-ref refs/heads/develop HEAD",
        "git branch -f develop HEAD",
        "git checkout -B develop",
        "git switch -C develop",
        "git fetch . HEAD:develop",
    ] {
        let (word, why) = answer(command);
        assert_eq!(word, "deny", "{command}: {why}");
    }
    dir.git(&["checkout", "--quiet", "develop"]).unwrap();
    for command in ["git merge docs/idea", "git reset --hard docs/idea"] {
        let (word, why) = answer(command);
        assert_eq!(word, "deny", "{command}: {why}");
    }
}
