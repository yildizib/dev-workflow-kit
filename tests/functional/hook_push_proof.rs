//! `devflow hook pre-push` on a task branch that has a proof.

use std::io::{self, Write};
use std::process::Stdio;

use crate::repository::TempDir;
use crate::task_finish::verify;
use crate::task_start::FILE;
use crate::task_verify::{GREEN, PROOF, change, read, started, tests};

const BRANCH: &str = "feature/E02-T01-card";

/// What the checks of a push log: those of a commit, then the build, the tests and the rules of
/// the architecture.
const CHECKED: &str = "format\nlint\nunused_imports\ncompile\nbuild\ntests\narchitecture\n";

/// A task with a remote that has not seen its branch. Its folder is ignored, so that the checks
/// run where the log is.
fn with_remote(name: &str) -> io::Result<TempDir> {
    let dir = started(name, &tests(&GREEN))?;
    let remote = dir.path().join("remote.git").display().to_string();
    dir.git(&["init", "--quiet", "--bare", &remote])?;
    dir.git(&["remote", "add", "origin", &remote])?;
    let ignored = "/.devflow/bin/\n/reports/\n/remote.git/\n";
    std::fs::write(dir.path().join(".gitignore"), ignored)?;
    dir.commit_all()?;
    Ok(dir)
}

/// A verified task, its proof committed.
fn verified(name: &str) -> io::Result<TempDir> {
    let dir = with_remote(name)?;
    verify(&dir)?;
    Ok(dir)
}

/// Runs the hook as git does for a push of the branch; gives its output, and the checks that ran.
fn pushed(dir: &TempDir) -> io::Result<(Option<i32>, String, String)> {
    let log = dir.path().join(".git/checks.log");
    let _ = std::fs::remove_file(&log);
    let commit = dir.git_answer(&["rev-parse", "HEAD"])?;
    let line = format!(
        "refs/heads/{BRANCH} {commit} refs/heads/{BRANCH} {}\n",
        "0".repeat(40)
    );
    let remote = dir.path().join("remote.git").display().to_string();
    let mut command = dir.command(env!("CARGO_BIN_EXE_devflow"), dir.path());
    let mut child = command
        .args(["hook", "pre-push", "origin", &remote])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(input) = child.stdin.as_mut() {
        input.write_all(line.as_bytes())?;
    }
    let output = child.wait_with_output()?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    let ran = std::fs::read_to_string(log).unwrap_or_default();
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
        ran,
    ))
}

#[test]
fn e05_t11_c1_a_green_proof_for_the_pushed_code_spares_the_checks() {
    let dir = verified("push-proof-green").unwrap();
    let (code, text, ran) = pushed(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("the proof of E02-T01 is green for this code"),
        "{text}"
    );
    assert_eq!(ran, "");
    // A change of a document keeps the proof.
    change(&dir, "docs/idea.md", "An idea").unwrap();
    let (code, text, ran) = pushed(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(ran, "");
}

#[test]
fn e05_t11_c2_without_a_proof_for_this_code_the_checks_run() {
    let unproven = with_remote("push-proof-none").unwrap();
    let (code, text, ran) = pushed(&unproven).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(!text.contains("is green for this code"), "{text}");
    assert_eq!(ran, CHECKED);

    // The code changed after the proof.
    let dir = verified("push-proof-other-code").unwrap();
    change(&dir, "code.sh", "echo other\n").unwrap();
    let (_, text, ran) = pushed(&dir).unwrap();
    assert!(!text.contains("is green for this code"), "{text}");
    assert_eq!(ran, CHECKED);
}

#[test]
fn e05_t11_c2_a_proof_changed_by_hand_does_not_count() {
    let dir = verified("push-proof-by-hand").unwrap();
    let proof = read(&dir, PROOF).unwrap();
    change(&dir, PROOF, &proof.replace("A wrong", "A")).unwrap();
    let (_, text, ran) = pushed(&dir).unwrap();
    assert!(!text.contains("is green for this code"), "{text}");
    assert_eq!(ran, CHECKED);
}

#[test]
fn e05_t11_c2_a_criterion_without_a_row_does_not_count() {
    // The fingerprint and the seal hold, but the proof never saw this criterion.
    let dir = verified("push-proof-new-criterion").unwrap();
    let tasks = read(&dir, FILE).unwrap();
    let more = "- [ ] E02-T01-C3: A card is deleted.\n- [ ] E02-T01-C2 [epic]";
    change(&dir, FILE, &tasks.replace("- [ ] E02-T01-C2 [epic]", more)).unwrap();
    let (_, text, ran) = pushed(&dir).unwrap();
    assert!(!text.contains("is green for this code"), "{text}");
    assert_eq!(ran, CHECKED);
}
