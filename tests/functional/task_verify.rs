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

/// What the test command prints when each of `tests` ended so: `ok`, `FAILED` or `ignored`. It
/// writes the plain line of each test, as the command of a project does.
pub fn tests(tests: &[(&str, &str)]) -> String {
    let lines: String = tests
        .iter()
        .map(|(name, result)| {
            let word = match *result {
                "ok" => "passed",
                "FAILED" => "failed",
                _ => "skipped",
            };
            format!("{word} {name}\n")
        })
        .collect();
    let failed = tests
        .iter()
        .filter(|(_, result)| *result == "FAILED")
        .count();
    format!("cat <<'END'\n{lines}END\nreturn {}\n", failed.min(1))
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
    for (script, why) in [
        (tests(&red), "tests failed, E02-T01-C1 is red"),
        (tests(&[("other", "ok")]), ": E02-T01-C1 is empty"),
        (tests(&[("e02_t01_c1", "ignored")]), ": E02-T01-C1 is empty"),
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
fn e27_t05_c4_a_coverage_check_of_a_task_gets_what_the_task_changed() -> io::Result<()> {
    let dir = started("verify-coverage", &tests(&GREEN))?;
    let config = CONFIG.replace(
        "coverage: sh check.sh coverage",
        "coverage: printf '%s\\n' {threshold} {changed_files} > .git/words",
    );
    let config = config + "when:\n  coverage: task\n";
    change(&dir, ".devflow/config.yml", &config)?;
    let (code, text) = run(&dir, &["task", "verify"])?;
    assert_eq!(code, Some(0), "{text}");
    let words = read(&dir, ".git/words")?;
    assert!(words.starts_with("80\n"), "{words}");
    for file in ["check.sh", "tests.sh"] {
        assert!(words.lines().any(|line| line == file), "{file}: {words}");
    }
    assert!(!words.contains("docs/"), "{words}");
    Ok(())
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

/// A test command that writes these lines and ends with `code`.
pub fn says(lines: &str, code: u8) -> String {
    format!("cat <<'END'\n{lines}\nEND\nreturn {code}\n")
}

#[test]
fn e27_t01_c2_a_line_proves_the_criterion_and_a_failed_one_wins() -> io::Result<()> {
    let dir = started(
        "verify-lines",
        &says("building\npassed e02_t01_c1_refuses", 0),
    )?;
    let (code, text) = run(&dir, &["task", "verify"])?;
    assert_eq!(code, Some(0), "{text}");
    let proof = read(&dir, PROOF)?;
    assert!(proof.contains("| e02_t01_c1_refuses | green |"), "{proof}");
    dir.commit_all()?;
    // The command ends well, and still one of its tests failed.
    let script = says("passed e02_t01_c1_refuses\nfailed e02_t01_c1_empty", 0);
    change(&dir, "tests.sh", &script)?;
    let (code, text) = run(&dir, &["task", "verify"])?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("failed: e02_t01_c1_empty"), "{text}");
    assert!(text.contains("not verified: E02-T01-C1 is red."), "{text}");
    Ok(())
}

#[test]
fn e27_t01_c3_a_criterion_without_a_line_is_named_with_the_line_it_needs() -> io::Result<()> {
    let dir = started("verify-no-line", &says("passed other", 0))?;
    let form = "`passed e02_t01_c1_<what it shows>`";
    for (lines, why) in [
        ("passed other", "no test with this ID has a result"),
        ("skipped e02_t01_c1_refuses", "its test was skipped"),
    ] {
        change(&dir, "tests.sh", &(says(lines, 0) + "# again\n"))?;
        let (code, text) = run(&dir, &["task", "verify"])?;
        assert_eq!(code, Some(1), "{text}");
        for part in [why, form, "not verified: E02-T01-C1 is empty."] {
            assert!(text.contains(part), "{part}\n{text}");
        }
        dir.commit_all()?;
    }
    Ok(())
}

#[test]
fn e27_t01_c4_the_first_error_refuses_and_nothing_runs_after_it() -> io::Result<()> {
    let dir = started("verify-stops", &says("passed e02_t01_c1_refuses", 3))?;
    let log = || read(&dir, ".git/checks.log");
    let (code, text) = run(&dir, &["task", "verify"])?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not verified: tests failed."), "{text}");
    assert!(log()?.ends_with("build\ntests\n"), "{}", log()?);
    let proof = read(&dir, PROOF)?;
    assert!(proof.contains("| architecture | not run |"), "{proof}");
    dir.commit_all()?;
    // Before the tests: a criterion is not blamed for a test that never ran.
    fs::remove_file(dir.path().join(".git/checks.log"))?;
    let config = CONFIG.replace("sh check.sh lint", "sh check.sh lint; exit 1");
    change(&dir, ".devflow/config.yml", &config)?;
    let (code, text) = run(&dir, &["task", "verify"])?;
    assert_eq!(code, Some(1), "{text}");
    assert_eq!(log()?, "format\nlint\n");
    assert!(text.contains("not verified: lint failed."), "{text}");
    assert!(!text.contains("no test with this ID"), "{text}");
    Ok(())
}

#[test]
fn e27_t01_c5_a_task_runs_no_functional_screen_or_end_to_end_check() -> io::Result<()> {
    let dir = started("verify-light", &says("passed e02_t01_c1_refuses", 0))?;
    let config = CONFIG.replace("  screen: none\n", "").replace(
        "not_applicable:",
        "  screen: sh check.sh screen\nnot_applicable:",
    );
    change(&dir, ".devflow/config.yml", &config)?;
    let (code, text) = run(&dir, &["task", "verify"])?;
    assert_eq!(code, Some(0), "{text}");
    let log = read(&dir, ".git/checks.log")?;
    for check in ["functional", "screen", "end_to_end"] {
        assert!(!log.contains(check), "{log}");
        assert!(!text.contains(check), "{text}");
    }
    Ok(())
}

#[test]
fn e27_t02_c1_when_moves_a_check_into_and_out_of_the_stages_of_a_task() -> io::Result<()> {
    let dir = started("verify-when", &says("passed e02_t01_c1_refuses", 0))?;
    let config = format!("{CONFIG}when:\n  lint: epic\n  coverage: task\n");
    change(&dir, ".devflow/config.yml", &config)?;
    let (code, text) = run(&dir, &["task", "verify"])?;
    assert_eq!(code, Some(0), "{text}");
    let log = read(&dir, ".git/checks.log")?;
    assert!(!log.contains("lint"), "{log}");
    assert!(log.contains("coverage"), "{log}");
    assert!(log.contains("tests") && log.contains("format"), "{log}");
    Ok(())
}

#[test]
fn e27_t02_c1_an_unknown_check_or_stage_in_when_is_refused_with_file_and_line() -> io::Result<()> {
    let dir = started("verify-when-wrong", &says("passed e02_t01_c1_refuses", 0))?;
    // The entry is below the lines of the configuration, an empty line and the key.
    let line = CONFIG.lines().count() + 3;
    for when in ["lnit: epic", "lint: later"] {
        let config = format!("{CONFIG}\nwhen:\n  {when}\n");
        change(&dir, ".devflow/config.yml", &config)?;
        let (code, text) = run(&dir, &["task", "verify"])?;
        assert_eq!(code, Some(2), "{text}");
        let place = format!(".devflow/config.yml:{line}:");
        assert!(text.contains(&place), "{place}\n{text}");
    }
    Ok(())
}

#[test]
fn e27_t02_c3_tests_later_than_task_is_refused_with_its_line() -> io::Result<()> {
    let dir = started("verify-when-tests", &says("passed e02_t01_c1_refuses", 0))?;
    let config = format!("{CONFIG}when:\n  tests: epic\n");
    change(&dir, ".devflow/config.yml", &config)?;
    let (code, text) = run(&dir, &["task", "verify"])?;
    assert_eq!(code, Some(2), "{text}");
    assert!(text.contains(".devflow/config.yml:"), "{text}");
    assert!(text.contains("'tests' runs at the end of a task"), "{text}");
    Ok(())
}

#[test]
fn e27_t02_c5_a_functional_check_moved_to_task_proves_the_criteria_of_the_task() -> io::Result<()> {
    let dir = started("verify-when-functional", &says("passed other", 0))?;
    let config = CONFIG.replace(
        "sh check.sh functional",
        "sh check.sh functional; echo passed e02_t01_c1_refuses",
    );
    // Without `when:` the functional check does not run in a task.
    change(&dir, ".devflow/config.yml", &config)?;
    let (code, text) = run(&dir, &["task", "verify"])?;
    assert_eq!(code, Some(1), "{text}");
    dir.commit_all()?;
    let config = format!("{config}when:\n  functional: task\n");
    change(&dir, ".devflow/config.yml", &config)?;
    let (code, text) = run(&dir, &["task", "verify"])?;
    assert_eq!(code, Some(0), "{text}");
    assert!(read(&dir, ".git/checks.log")?.contains("functional"));
    let proof = read(&dir, PROOF)?;
    assert!(proof.contains("| e02_t01_c1_refuses | green |"), "{proof}");
    Ok(())
}

#[test]
fn e28_t08_c1_a_check_that_does_nothing_writes_no_green_row_and_names_not_applicable()
-> io::Result<()> {
    for nothing in ["true", "exit 0", "echo ok", "printf ok"] {
        let dir = started("verify-nothing", &tests(&GREEN))?;
        let config = read(&dir, ".devflow/config.yml")?;
        let changed = config.replace("lint: sh check.sh lint", &format!("lint: {nothing}"));
        change(&dir, ".devflow/config.yml", &changed)?;
        let (code, text) = run(&dir, &["task", "verify"])?;
        assert_eq!(code, Some(1), "{nothing}: {text}");
        assert!(text.contains("not_applicable"), "{nothing}: {text}");
        assert!(text.contains("does nothing"), "{nothing}: {text}");
        let proof = read(&dir, PROOF)?;
        assert!(
            proof.contains("| lint | without a command |"),
            "{nothing}: {proof}"
        );
        assert!(!proof.contains("| lint | passed |"), "{nothing}: {proof}");
    }
    Ok(())
}

#[test]
fn e28_t08_c2_a_real_command_that_starts_with_these_words_is_a_command() -> io::Result<()> {
    let dir = started("verify-real", &tests(&GREEN))?;
    let config = read(&dir, ".devflow/config.yml")?;
    let changed = config.replace("lint: sh check.sh lint", "lint: true && sh check.sh lint");
    change(
        &dir,
        ".devflow/config.yml",
        &changed.replace(
            "format: sh check.sh format",
            "format: echo x | sh check.sh format",
        ),
    )?;
    let (code, text) = run(&dir, &["task", "verify"])?;
    assert_eq!(code, Some(0), "{text}");
    let log = read(&dir, ".git/checks.log")?;
    assert!(log.starts_with("format\nlint\n"), "{log}");
    Ok(())
}

#[test]
fn e28_t08_c4_an_empty_a_missing_and_a_not_applicable_check_behave_as_before() -> io::Result<()> {
    let dir = started("verify-as-before", &tests(&GREEN))?;
    let config = read(&dir, ".devflow/config.yml")?;
    let changed = config
        .replace("  lint: sh check.sh lint\n", "  lint:\n")
        .replace("  build: sh check.sh build\n", "")
        .replace("  compile: sh check.sh compile\n", "")
        .replace("not_applicable:\n", "not_applicable:\n  compile: none\n");
    change(&dir, ".devflow/config.yml", &changed)?;
    let (code, text) = run(&dir, &["task", "verify"])?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("lint without a command"), "{text}");
    assert!(text.contains("build without a command"), "{text}");
    assert!(text.contains("not applicable: none"), "{text}");
    assert!(!text.contains("does nothing"), "{text}");
    Ok(())
}
