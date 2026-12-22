//! `devflow task verify`: the checks of a task and its proof.

use std::fs;
use std::io;

use crate::repository::TempDir;
use crate::task_start::{EPIC, FILE, TASKS, project_with, run};

/// The quick checks pass, and each of them writes down that it ran.
pub const CONFIG: &str = "\
checks:
  format: sh check.sh format
  lint: sh check.sh lint
  unused_imports: sh check.sh unused_imports
  compile: sh check.sh compile
  build: sh check.sh build
  tests: sh check.sh tests
  architecture: sh check.sh architecture
  functional: sh check.sh functional
  end_to_end: sh check.sh end_to_end
  coverage: sh check.sh coverage
not_applicable:
  screen: none
  dependency_scan: none
";

const CHECK: &str = r#"#!/bin/sh
echo "$1" >> .git/checks.log
if [ "$1" = tests ]; then . ./tests.sh; fi
"#;

pub const PROOF: &str = "docs/plan/E02-payment/proofs/T01.md";

/// What the test command prints when each of `tests` ended so.
pub fn tests(tests: &[(&str, &str)]) -> String {
    let count = |result| tests.iter().filter(|(_, r)| *r == result).count();
    let lines: String = tests
        .iter()
        .map(|(name, result)| format!("test {name} ... {result}\n"))
        .collect();
    let failed = count("FAILED");
    format!(
        "cat <<'END'\nrunning {} tests\n{lines}\ntest result: x. {} passed; {failed} failed; {} \
         ignored; 0 measured\nEND\nreturn {}\n",
        tests.len(),
        count("ok"),
        count("ignored"),
        failed.min(1)
    )
}

/// A project whose task E02-T01 is open and committed.
pub fn started(name: &str, script: &str) -> io::Result<TempDir> {
    started_with(name, script, TASKS)
}

pub fn started_with(name: &str, script: &str, tasks: &str) -> io::Result<TempDir> {
    let dir = project_with(name, EPIC, tasks)?;
    run(&dir, &["task", "start", "E02-T01"])?;
    fs::create_dir_all(dir.path().join(".devflow"))?;
    fs::write(dir.path().join(".devflow/config.yml"), CONFIG)?;
    let version = concat!(env!("CARGO_PKG_VERSION"), "\n");
    fs::write(dir.path().join(".devflow/version"), version)?;
    fs::write(dir.path().join(".gitignore"), "/.devflow/bin/\n/reports/\n")?;
    fs::write(dir.path().join("check.sh"), CHECK)?;
    fs::write(dir.path().join("tests.sh"), script)?;
    dir.commit_all()?;
    Ok(dir)
}

pub fn change(dir: &TempDir, file: &str, text: &str) -> io::Result<()> {
    fs::write(dir.path().join(file), text)?;
    dir.commit_all()
}

pub fn read(dir: &TempDir, file: &str) -> io::Result<String> {
    fs::read_to_string(dir.path().join(file))
}

pub const GREEN: [(&str, &str); 2] = [("card::e02_t01_c1_refuses", "ok"), ("other", "ok")];

#[test]
fn e05_t06_c1_the_proof_has_every_criterion_and_the_fingerprint() {
    let dir = started("verify-proof", &tests(&GREEN)).unwrap();
    let (code, text) = run(&dir, &["task", "verify"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let log = read(&dir, ".git/checks.log").unwrap();
    let expected = "format\nlint\nunused_imports\ncompile\nbuild\ntests\narchitecture\n";
    assert_eq!(log, expected);
    let proof = read(&dir, PROOF).unwrap();
    for line in [
        "# E02-T01 card: proof",
        "| E02-T01-C1 | A wrong card is refused. | card::e02_t01_c1_refuses | green |",
        "| E02-T01-C2 [epic] | The card is shown. |  | open |",
        "| architecture | passed |",
    ] {
        assert!(proof.lines().any(|other| other == line), "{line}\n{proof}");
    }
    let (_, status) = run(&dir, &["status"]).unwrap();
    let code = status.lines().find_map(|line| line.strip_prefix("Code: "));
    let expected = format!("\nFingerprint: {}", code.unwrap());
    assert!(proof.contains(&expected), "{proof}");
    // The proof is a document: with it the code is still the same.
    dir.commit_all().unwrap();
    let (_, status) = run(&dir, &["status"]).unwrap();
    assert!(status.contains("  T01 card  verified\n"), "{status}");
}

#[test]
fn e05_t06_c2_only_a_green_task_is_verified() {
    let dir = started("verify-red", &tests(&GREEN)).unwrap();
    let open = read(&dir, FILE).unwrap();
    let red = [("e02_t01_c1_a", "ok"), ("e02_t01_c1_b", "FAILED")];
    let broken = tests(&GREEN).replace("test result", "");
    for (script, why) in [
        (tests(&red), "tests failed, E02-T01-C1 is red"),
        (tests(&[("other", "ok")]), ": E02-T01-C1 is empty"),
        (tests(&[("e02_t01_c1", "ignored")]), ": E02-T01-C1 is empty"),
        (broken, "tests failed, E02-T01-C1 is empty"),
        (
            tests(&GREEN).replace("return 0", "return 3"),
            ": tests failed.",
        ),
    ] {
        change(&dir, "tests.sh", &script).unwrap();
        let (code, text) = run(&dir, &["task", "verify"]).unwrap();
        assert_eq!(code, Some(1), "{text}");
        assert!(text.contains(why), "{text}");
        assert_eq!(read(&dir, FILE).unwrap(), open);
        dir.commit_all().unwrap();
    }

    change(&dir, "tests.sh", &tests(&GREEN)).unwrap();
    let (code, text) = run(&dir, &["task", "verify"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let verified = open.replacen("in_progress", "verified", 1).replacen(
        "- [ ] E02-T01-C1",
        "- [x] E02-T01-C1",
        1,
    );
    assert_eq!(read(&dir, FILE).unwrap(), verified);
    dir.commit_all().unwrap();
    // What was green and is red now loses its status and its tick.
    let config = CONFIG.replace("sh check.sh lint", "\"false\"");
    change(&dir, ".devflow/config.yml", &config.replace('"', "")).unwrap();
    let (code, text) = run(&dir, &["task", "verify"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not verified: lint failed."), "{text}");
    assert_eq!(read(&dir, FILE).unwrap(), open);
    dir.commit_all().unwrap();
    // A check without a command is not passed.
    let config = CONFIG.replace("sh check.sh lint", "");
    change(&dir, ".devflow/config.yml", &config).unwrap();
    let (code, text) = run(&dir, &["task", "verify"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("lint without a command"), "{text}");
}

#[test]
fn e05_t06_c2_a_report_counts_only_when_it_is_new() {
    let report = "<testsuite><testcase name=\"E02-T01-C1: a\"/></testsuite>";
    let write = format!("mkdir -p reports; echo '{report}' > reports/junit.xml\n");
    let dir = started("verify-report", &write).unwrap();
    let config = format!("{CONFIG}results:\n  tests: reports/junit.xml\n");
    change(&dir, ".devflow/config.yml", &config).unwrap();
    let (code, text) = run(&dir, &["task", "verify"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    dir.commit_all().unwrap();
    change(&dir, "tests.sh", "true\n").unwrap();
    let (code, text) = run(&dir, &["task", "verify"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("no new report to reports/junit.xml"),
        "{text}"
    );
}

#[test]
fn e05_t06_c3_only_committed_code_is_verified() {
    let dir = started("verify-dirty", &tests(&GREEN)).unwrap();
    let open = read(&dir, FILE).unwrap();
    fs::write(dir.path().join("new.sh"), "").unwrap();
    let (code, text) = run(&dir, &["task", "verify"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not committed: new.sh"), "{text}");
    assert!(!dir.path().join(".git/checks.log").exists());
    fs::remove_file(dir.path().join("new.sh")).unwrap();

    // While the checks run, a file changes or a commit is made.
    let commit = "git -c user.name=a -c user.email=a commit --quiet --no-verify -am x";
    for more in [
        "echo x > written.sh\n".to_owned(),
        format!("echo '# x' >> check.sh; {commit}\n"),
    ] {
        change(&dir, "tests.sh", &(more + &tests(&GREEN))).unwrap();
        let (code, text) = run(&dir, &["task", "verify"]).unwrap();
        assert_eq!(code, Some(1), "{text}");
        assert!(text.contains("nothing is recorded"), "{text}");
        assert!(!dir.path().join(PROOF).exists());
        assert_eq!(read(&dir, FILE).unwrap(), open);
        let _ = fs::remove_file(dir.path().join("written.sh"));
    }
}

#[test]
fn e05_t06_c3_nothing_is_verified_with_a_loosened_criterion_or_a_blocked_task() {
    let dir = started("verify-lock", &tests(&GREEN)).unwrap();
    let open = read(&dir, FILE).unwrap();
    change(&dir, FILE, &open.replace("A wrong card", "A card")).unwrap();
    let (code, text) = run(&dir, &["task", "verify"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("criterion E02-T01-C1 said"), "{text}");
    change(&dir, FILE, &open).unwrap();
    run(&dir, &["task", "block", "the key"]).unwrap();
    let (code, text) = run(&dir, &["task", "verify"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("E02-T01 is blocked"), "{text}");
    assert!(!dir.path().join(".git/checks.log").exists());
}
