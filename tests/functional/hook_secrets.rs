use std::fs;
use std::io;
use std::path::Path;
use std::process::Output;

use crate::hook_branches::{assert_stopped, git, project};
use crate::repository::TempDir;

/// In two parts, so that this file holds no secret itself.
const TOKEN: [&str; 2] = ["ghp_k2Jd8sLq0Zx7Vb4N", "m1Rt6Yw3Pc9Ha5Ge2TfU"];

#[test]
fn e03_t04_c2_a_secret_stops_the_commit_with_its_place_and_is_not_shown() {
    let dir = project("secrets-commit").unwrap();
    dir.git(&["checkout", "--quiet", "-b", "docs/idea"])
        .unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let file = dir.path().join("docs/a \u{11f}.md");
    fs::write(&file, format!("# Idea\n\nUse {}.\n", TOKEN.concat())).unwrap();
    dir.git(&["add", "docs"]).unwrap();
    // What counts is staged, not what lies in the folder.
    fs::write(&file, "# Idea\n").unwrap();
    let commit = ["commit", "--quiet", "--message=Idea"];
    let output = git(&dir, &commit).unwrap();
    let expected = "docs/a \u{11f}.md:3:5: GitHub token (ghp_...)";
    assert_stopped(&dir, &output, expected, &head).unwrap();
    assert!(!format!("{output:?}").contains("k2Jd"), "{output:?}");

    dir.git(&["add", "docs"]).unwrap();
    let output = git(&dir, &commit).unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn e03_t04_c2_the_scan_reads_every_staged_file_and_only_those() {
    let dir = TempDir::new("secrets-scan").unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    // Also from a folder below, and before the first commit.
    let below = dir.path().join("below");
    fs::create_dir(&below).unwrap();
    let scan = || {
        let output = dir.devflow(&below, &["secrets", "scan"]).unwrap();
        let text = [output.stdout, output.stderr].concat();
        (output.status.code(), String::from_utf8(text).unwrap())
    };
    assert_eq!(scan().0, Some(0));
    let secret = TOKEN.concat();
    for file in ["a.rs", "b.md", "deleted", "not-staged"] {
        fs::write(dir.path().join(file), &secret).unwrap();
    }
    // Larger than what a pipe holds, before and after the others.
    let large = vec![0xff_u8; 300_000];
    fs::write(dir.path().join("a.png"), &large).unwrap();
    fs::write(dir.path().join("empty"), "").unwrap();
    dir.git(&["add", "a.rs", "b.md", "deleted", "a.png", "empty"])
        .unwrap();
    dir.git(&["rm", "--quiet", "--cached", "deleted"]).unwrap();
    let (exit, text) = scan();
    assert_eq!(exit, Some(1), "{text}");
    assert_eq!(text.matches("GitHub token").count(), 2, "{text}");
    assert!(
        text.contains("a.rs:1:") && text.contains("b.md:1:"),
        "{text}"
    );
}

#[test]
fn e03_t04_c3_this_repository_is_scanned_without_a_finding() {
    let dir = TempDir::new("secrets-here").unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    // Stages everything that this repository does not ignore, in the other one.
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = format!("--work-tree={}", here.display());
    dir.git(&[&work, "add", "--all"]).unwrap();
    let files = dir.git_answer(&["ls-files"]).unwrap();
    assert!(
        files.lines().any(|file| file == "src/core/secrets.rs"),
        "{files}"
    );
    let output = dir.devflow(dir.path(), &["secrets", "scan"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}

/// Runs devflow, by hand or as the agent, and gives its exit code and everything it wrote.
fn devflow(dir: &TempDir, is_agent: bool, args: &[&str]) -> io::Result<(Option<i32>, String)> {
    let mut command = dir.command(env!("CARGO_BIN_EXE_devflow"), dir.path());
    if is_agent {
        command.env("CLAUDE_CODE_CHILD_SESSION", "1");
    }
    let output = command.args(args).output()?;
    let text = [output.stdout, output.stderr].concat();
    let text = String::from_utf8_lossy(&text).into_owned();
    Ok((output.status.code(), text))
}

/// A commit as the agent makes it.
fn agent_commit(dir: &TempDir, args: &[&str]) -> io::Result<Output> {
    let mut command = dir.command("git", dir.path());
    command
        .env("CLAUDE_CODE_CHILD_SESSION", "1")
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .args(["commit", "--quiet"])
        .args(["--message=Idea", "--message=AI-Anthropic-claude-opus-5-5"]);
    command.args(args).output()
}

/// A project on a branch for documents, with `docs/idea.md` staged.
fn with_idea(name: &str, text: &str) -> io::Result<TempDir> {
    let dir = project(name)?;
    dir.git(&["checkout", "--quiet", "-b", "docs/idea"])?;
    stage(&dir, text)?;
    Ok(dir)
}

fn stage(dir: &TempDir, text: &str) -> io::Result<()> {
    fs::write(dir.path().join("docs/idea.md"), text)?;
    dir.git(&["add", "docs"])
}

/// The ID that `secrets review` shows for what is staged.
fn shown_id(dir: &TempDir) -> io::Result<String> {
    let (exit, text) = devflow(dir, true, &["secrets", "review"])?;
    assert_eq!(exit, Some(0), "{text}");
    let last = text.rsplit("devflow secrets review ").next();
    let id = last.and_then(|rest| rest.split(' ').next());
    Ok(id.unwrap_or_default().to_owned())
}

#[test]
fn e03_t05_c1_a_commit_of_the_agent_needs_its_reading_of_exactly_this_content() {
    let dir = with_idea("review-content", "The first idea\n").unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let missing = "nobody has read these staged changes";
    assert_stopped(&dir, &agent_commit(&dir, &[]).unwrap(), missing, &head).unwrap();

    let (_, text) = devflow(&dir, true, &["secrets", "review"]).unwrap();
    assert!(text.contains("+The first idea"), "{text}");
    let id = shown_id(&dir).unwrap();
    let clean = ["secrets", "review", &id, "clean"];
    assert_eq!(devflow(&dir, true, &clean).unwrap().0, Some(0));
    // Another content: the record and the ID are worth nothing.
    stage(&dir, "The second idea\n").unwrap();
    assert_stopped(&dir, &agent_commit(&dir, &[]).unwrap(), missing, &head).unwrap();
    let (exit, text) = devflow(&dir, true, &clean).unwrap();
    assert_eq!(exit, Some(1), "{text}");
    assert_stopped(&dir, &agent_commit(&dir, &[]).unwrap(), missing, &head).unwrap();
    // Also when the commit itself stages it.
    stage(&dir, "The first idea\n").unwrap();
    fs::write(dir.path().join("docs/idea.md"), "The third idea\n").unwrap();
    let output = agent_commit(&dir, &["--all"]).unwrap();
    assert_stopped(&dir, &output, missing, &head).unwrap();

    let output = agent_commit(&dir, &[]).unwrap();
    assert!(output.status.success(), "{output:?}");
    // Only the message changes.
    dir.git(&["checkout", "--quiet", "docs"]).unwrap();
    let output = agent_commit(&dir, &["--amend"]).unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn e03_t05_c1_a_finding_of_the_agent_stops_the_commit_until_the_developer_releases_it() {
    let dir = with_idea("review-finding", "The password is the name of the cat.\n").unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let id = shown_id(&dir).unwrap();
    let what = "docs/idea.md:1 a password in words";
    let finding = ["secrets", "review", &id, "finding", what];
    assert_eq!(devflow(&dir, true, &finding).unwrap().0, Some(0));
    assert_stopped(&dir, &agent_commit(&dir, &[]).unwrap(), what, &head).unwrap();
    // The agent cannot take it back.
    let (exit, text) = devflow(&dir, true, &["secrets", "review", &id, "clean"]).unwrap();
    assert_eq!(exit, Some(1), "{text}");
    let allow = ["secrets", "allow", "review", "only a story"];
    let (exit, text) = devflow(&dir, true, &allow).unwrap();
    assert_eq!(exit, Some(1), "{text}");
    assert_stopped(&dir, &agent_commit(&dir, &[]).unwrap(), what, &head).unwrap();

    assert_eq!(devflow(&dir, false, &allow).unwrap().0, Some(0));
    let output = agent_commit(&dir, &[]).unwrap();
    assert!(output.status.success(), "{output:?}");
    // There is nothing to release for the next content.
    stage(&dir, "Another idea\n").unwrap();
    assert_eq!(devflow(&dir, false, &allow).unwrap().0, Some(1));
}

#[test]
fn e03_t05_c1_a_commit_by_hand_needs_no_reading() {
    let dir = with_idea("review-by-hand", "The idea\n").unwrap();
    let output = git(&dir, &["commit", "--quiet", "--message=Idea"]).unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn e03_t05_c2_the_developer_releases_one_finding_with_a_reason() {
    let other = ["ghp_Zx8Qn3Wd6Rk1", "Tb5Yh9Lm2Vc7Jf4Gs0PaEu"].concat();
    let secret = TOKEN.concat();
    let dir = with_idea("allow", &format!("{secret} {other}\n")).unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let first = "docs/idea.md:1:1";
    let second = "docs/idea.md:1:42";
    // The changes are not shown while the scan finds something.
    let (exit, text) = devflow(&dir, true, &["secrets", "review"]).unwrap();
    assert_eq!(exit, Some(1), "{text}");
    assert!(text.contains(second) && !text.contains(&secret), "{text}");

    for (is_agent, finding, reason, expected) in [
        (true, first, "a test", "only the developer"),
        (false, first, " ", "say why"),
        (false, "docs/idea.md:2:1", "a test", "no finding at"),
        (false, "review", "a test", "no finding for"),
    ] {
        let (exit, text) = devflow(&dir, is_agent, &["secrets", "allow", finding, reason]).unwrap();
        assert_eq!(exit, Some(1), "{text}");
        assert!(text.contains(expected), "{text}");
    }
    assert!(!dir.path().join(".devflow/allowed-secrets").exists());

    let allow = |finding| {
        devflow(
            &dir,
            false,
            &["secrets", "allow", finding, "from the manual"],
        )
        .unwrap()
    };
    assert_eq!(allow(first).0, Some(0));
    let commit = ["commit", "--quiet", "--message=Idea"];
    let output = git(&dir, &commit).unwrap();
    assert_stopped(&dir, &output, second, &head).unwrap();
    assert!(!format!("{output:?}").contains(first), "{output:?}");
    assert_eq!(allow(second).0, Some(0));
    let output = git(&dir, &commit).unwrap();
    assert!(output.status.success(), "{output:?}");
    // The list is part of the commit, and holds no secret.
    let list = dir
        .git_answer(&["show", "HEAD:.devflow/allowed-secrets"])
        .unwrap();
    assert_eq!(list.matches("from the manual").count(), 2, "{list}");
    assert!(!list.contains("ghp_"), "{list}");

    fs::write(dir.path().join(".devflow/allowed-secrets"), "<<<<<<<\n").unwrap();
    dir.git(&["add", ".devflow"]).unwrap();
    let (exit, text) = devflow(&dir, false, &["secrets", "scan"]).unwrap();
    assert_eq!(exit, Some(2), "{text}");
    assert!(text.contains("allowed-secrets:1"), "{text}");
}

#[test]
fn e03_t05_c1_words_that_do_not_fit_record_nothing() {
    let dir = with_idea("review-words", "The idea\n").unwrap();
    let id = shown_id(&dir).unwrap();
    for args in [
        &["secrets", "review", &id][..],
        &["secrets", "review", &id, "ok"],
        &["secrets", "review", &id, "finding"],
        &["secrets", "review", &id, "finding", " "],
        &["secrets", "allow", "review"],
    ] {
        let (exit, text) = devflow(&dir, true, args).unwrap();
        assert_eq!(exit, Some(2), "{args:?}: {text}");
    }
    let (exit, _) = devflow(&dir, true, &["secrets", "review", "", "clean"]).unwrap();
    assert_eq!(exit, Some(1));
    assert!(!dir.path().join(".git/devflow/secrets-review").exists());
}
