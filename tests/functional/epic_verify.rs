//! `devflow epic verify`: the medium QA on a frozen copy and the proof of the epic.

use std::fs;
use std::io;

use crate::release::set_up;
use crate::repository::{TempDir, install_a_package};
use crate::task_finish::{finish, verify};
use crate::task_start::{TASKS, run};
use crate::task_verify::{CONFIG, change, read, says, started_with, tests};

const PROOF: &str = "docs/plan/E02-payment/proofs/epic.md";
const GREEN: [(&str, &str); 2] = [
    ("a::e02_t01_c1_refuses", "ok"),
    ("a::e02_t01_c2_shows", "ok"),
];

/// An epic with one task, which is finished and cleaned. The checkout is on the epic branch.
fn finished(name: &str) -> io::Result<TempDir> {
    let one = TASKS.split("## T02").next().unwrap_or(TASKS);
    let dir = started_with(name, &tests(&GREEN), one)?;
    verify(&dir)?;
    let (code, text) = finish(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = run(&dir, &["task", "clean"])?;
    assert_eq!(code, Some(0), "{text}");
    Ok(dir)
}

/// Runs `epic verify`, which starts the checks in the background, and waits until the run is over.
/// Gives the exit and the text as the run in the foreground did: what the command said, then what
/// the run wrote. A command that refused to start gives what it said.
pub fn verified(dir: &TempDir) -> io::Result<(Option<i32>, String)> {
    let (code, started) = run(dir, &["epic", "verify"])?;
    if code != Some(0) {
        return Ok((code, started));
    }
    let folder = dir.path().join(".git/devflow");
    wait_for_the_end(&folder)?;
    let log = fs::read_to_string(folder.join("epic-verify.log"))?;
    let result = fs::read_to_string(folder.join("epic-verify.result"))?;
    let exit = result.split_whitespace().next();
    let code = if exit == Some("passed") {
        Some(0)
    } else {
        Some(1)
    };
    Ok((code, format!("{started}{log}")))
}

/// Waits, for two minutes at most, until the lock of the run is gone.
pub fn wait_for_the_end(folder: &std::path::Path) -> io::Result<()> {
    for _ in 0..2400 {
        if !folder.join("epic-verify.lock").exists() {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    Err(io::Error::other("the run did not end in two minutes"))
}

fn epic_verify(dir: &TempDir) -> io::Result<(Option<i32>, String)> {
    verified(dir)
}

#[test]
fn e08_t02_c1_every_check_runs_on_a_frozen_copy_and_a_failure_is_named() {
    let dir = finished("epic-verify-copy").unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let copies = dir.copies().display().to_string();
    assert!(text.contains(&copies), "{text}");
    for check in [
        "format",
        "lint",
        "build",
        "tests",
        "architecture",
        "functional",
        "end_to_end",
    ] {
        assert!(text.contains(check), "{check}: {text}");
    }
    assert!(text.contains("Epic E02 payment is verified"), "{text}");
    let proof = read(&dir, PROOF).unwrap();
    assert!(
        proof.contains("Written by `devflow epic verify`"),
        "{proof}"
    );
    // What a check writes in the copy stays out of the project.
    assert_eq!(
        dir.git_answer(&["status", "--porcelain"])
            .unwrap()
            .lines()
            .count(),
        1
    );

    // A check that fails is named, and nothing is called verified.
    let broken = CONFIG.replace("lint: sh check.sh lint", "lint: false");
    change(&dir, ".devflow/config.yml", &broken).unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not verified: lint failed"), "{text}");
    assert!(read(&dir, PROOF).unwrap().contains("| lint | failed |"));
}

#[test]
fn e08_t02_c1_the_tests_of_every_criterion_run_again_on_the_final_code() {
    let dir = finished("epic-verify-again").unwrap();
    let proof = |dir: &TempDir| read(dir, PROOF).unwrap();
    epic_verify(&dir).unwrap();
    let text = proof(&dir);
    assert!(text.contains("| E02-T01-C1 |"), "{text}");
    assert!(text.contains("a::e02_t01_c1_refuses"), "{text}");

    // The code of the task was green once; now a test of it is red.
    let red = tests(&[
        ("a::e02_t01_c1_refuses", "FAILED"),
        ("a::e02_t01_c2_shows", "ok"),
    ]);
    change(&dir, "tests.sh", &red).unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("failed: a::e02_t01_c1_refuses"), "{text}");
    assert!(text.contains("E02-T01-C1 is red"), "{text}");
}

#[test]
fn e08_t02_c2_an_epic_criterion_must_turn_green() {
    let dir = finished("epic-verify-epic").unwrap();
    let none = tests(&[("a::e02_t01_c1_refuses", "ok"), ("other", "ok")]);
    change(&dir, "tests.sh", &none).unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("E02-T01-C2 [epic] is empty"), "{text}");
    change(&dir, "tests.sh", &tests(&GREEN)).unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(read(&dir, PROOF).unwrap().contains("| E02-T01-C2 [epic] |"));
}

/// A coverage command that writes the words it got, each ended by a zero byte, outside the copy.
fn coverage_that_keeps_its_words(dir: &TempDir, ends: &str) -> io::Result<()> {
    let config = CONFIG.replace(
        "coverage: sh check.sh coverage",
        "coverage: sh cov.sh {threshold} {changed_files}",
    );
    change(dir, ".devflow/config.yml", &config)?;
    let words = dir.path().join(".git/cov.words");
    let script = format!("printf '%s\\0' \"$@\" > '{}'\n{ends}\n", words.display());
    change(dir, "cov.sh", &script)
}

fn words_of_coverage(dir: &TempDir) -> io::Result<Vec<String>> {
    let words = fs::read_to_string(dir.path().join(".git/cov.words"))?;
    Ok(words
        .split_terminator('\0')
        .map(ToOwned::to_owned)
        .collect())
}

#[test]
fn e27_t05_c4_the_coverage_command_gets_the_threshold_and_the_changed_files() {
    let dir = finished("epic-verify-coverage-words").unwrap();
    coverage_that_keeps_its_words(&dir, "exit 0").unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let words = words_of_coverage(&dir).unwrap();
    assert_eq!(words[0], "80");
    for file in ["cov.sh", "check.sh", ".devflow/config.yml"] {
        assert!(words.contains(&file.to_owned()), "{file}: {words:?}");
    }
    // The documents of the epic are no code that the tests reach.
    assert!(
        words.iter().all(|word| !word.starts_with("docs/")),
        "{words:?}"
    );

    // The threshold is the one of the configuration.
    let config = read(&dir, ".devflow/config.yml").unwrap() + "values:\n  coverage_threshold: 91\n";
    change(&dir, ".devflow/config.yml", &config).unwrap();
    epic_verify(&dir).unwrap();
    assert_eq!(words_of_coverage(&dir).unwrap()[0], "91");
}

#[test]
fn e27_t05_c4_each_changed_file_is_one_word_whatever_its_name() {
    let dir = finished("epic-verify-coverage-names").unwrap();
    let names = [
        "with space.txt",
        "it's.txt",
        "quote\".txt",
        "$HOME `id` $(id).txt",
        "semi;colon&pipe|.txt",
        "new\nline.txt",
        "-dash.txt",
        "--version",
        "star*.txt",
        "~tilde.txt",
        "back\\slash.txt",
    ];
    for name in names {
        fs::write(dir.path().join(name), "x").unwrap();
    }
    coverage_that_keeps_its_words(&dir, "exit 0").unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let words = words_of_coverage(&dir).unwrap();
    for name in names {
        // A name with a dash is led by `./`, so that it is no option.
        let word = if name.starts_with('-') {
            format!("./{name}")
        } else {
            name.to_owned()
        };
        assert_eq!(
            words.iter().filter(|w| **w == word).count(),
            1,
            "{name:?}: {words:?}"
        );
    }
    assert!(!dir.path().join("id").exists());
}

#[test]
fn e27_t05_c4_the_exit_code_of_the_coverage_command_alone_decides() {
    let dir = finished("epic-verify-coverage-exit").unwrap();
    coverage_that_keeps_its_words(&dir, "echo 'coverage 99%'; exit 1").unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not verified: coverage failed"), "{text}");
    assert!(read(&dir, PROOF).unwrap().contains("| coverage | failed |"));
    coverage_that_keeps_its_words(&dir, "echo 'coverage 1%'; exit 0").unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let proof = read(&dir, PROOF).unwrap();
    assert!(proof.contains("| coverage | passed |"), "{proof}");
    assert!(proof.contains("a threshold of 80% and "), "{proof}");
}

#[test]
fn e08_t02_c3_the_proof_has_the_fingerprint_and_a_demo_to_follow() {
    let dir = finished("epic-verify-demo").unwrap();
    epic_verify(&dir).unwrap();
    let proof = read(&dir, PROOF).unwrap();
    let code = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    assert!(!code.is_empty());
    for line in [
        "# E02 payment: proof",
        "Fingerprint: ",
        "| E02-T01-C1 | A wrong card is refused. |",
        "| E02-T01-C2 [epic] | The card is shown. | a::e02_t01_c2_shows | green |",
        "## Demo",
        "1. `git switch epic/E02-payment`",
        "2. Build it: `sh check.sh build`",
        "- E02-T01-C2 [epic]: The card is shown.: green",
        "- build: passed",
        "The review of the epic is not complete: the epic has no review",
    ] {
        assert!(proof.contains(line), "{line}\n{proof}");
    }
    // After the review, the demo says so.
    run(&dir, &["epic", "review", "clean"]).unwrap();
    dir.commit_all().unwrap();
    epic_verify(&dir).unwrap();
    let proof = read(&dir, PROOF).unwrap();
    assert!(
        proof.contains("The review of the epic is complete for this code."),
        "{proof}"
    );
}

#[test]
fn e08_t02_c4_only_committed_code_of_a_finished_epic_is_verified() {
    let dir = finished("epic-verify-gate").unwrap();
    std::fs::write(dir.path().join("more.sh"), "echo\n").unwrap();
    let (code, text) = epic_verify(&dir).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not committed"), "{text}");
    let open = started_with("epic-verify-open", &tests(&GREEN), TASKS).unwrap();
    let (code, text) = epic_verify(&open).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not the branch of the open epic"), "{text}");
}

/// Makes the lint check wait until the file `gate` exists, so that a test decides when the run is
/// over. The file lies next to the project, not in it.
fn gated(dir: &TempDir) -> io::Result<String> {
    let gate = format!("{}-gate", dir.path().display());
    let wait = format!("lint: while [ ! -e {gate} ]; do sleep 0.05; done");
    change(
        dir,
        ".devflow/config.yml",
        &CONFIG.replace("lint: sh check.sh lint", &wait),
    )?;
    Ok(gate)
}

fn folder(dir: &TempDir) -> std::path::PathBuf {
    dir.path().join(".git/devflow")
}

#[test]
fn e11_t03_c1_the_verify_starts_in_the_background_and_a_second_start_is_refused() {
    let dir = finished("epic-verify-background").unwrap();
    let gate = gated(&dir).unwrap();
    let (code, text) = run(&dir, &["epic", "verify"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("run in the background"), "{text}");
    // The command is back while the check still waits, so there is no proof yet.
    assert!(read(&dir, PROOF).is_err());
    let (code, text) = run(&dir, &["epic", "verify"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("has gone on for"), "{text}");
    fs::write(&gate, "").unwrap();
    wait_for_the_end(&folder(&dir)).unwrap();
    assert!(read(&dir, PROOF).unwrap().contains("verified"));
    let _ = fs::remove_file(&gate);
}

#[test]
fn e11_t03_c2_the_status_says_that_the_run_goes_on_and_shows_the_result() {
    let dir = finished("epic-verify-status").unwrap();
    let gate = gated(&dir).unwrap();
    let (code, text) = run(&dir, &["epic", "verify"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let (_, text) = run(&dir, &["status"]).unwrap();
    assert!(
        text.contains("Epic verify: the checks have been running for"),
        "{text}"
    );
    fs::write(&gate, "").unwrap();
    wait_for_the_end(&folder(&dir)).unwrap();
    let (_, text) = run(&dir, &["status"]).unwrap();
    assert!(
        text.contains("Epic verify: the last run is for the code of now and is done: verified."),
        "{text}"
    );
    let _ = fs::remove_file(&gate);
}

#[test]
fn e11_t03_c3_a_run_that_is_killed_writes_no_proof_and_the_next_one_starts_anew() {
    let dir = finished("epic-verify-killed").unwrap();
    let gate = gated(&dir).unwrap();
    let (code, text) = run(&dir, &["epic", "verify"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    // The run writes its process number into the lock when it starts.
    let lock = folder(&dir).join("epic-verify.lock");
    let pid = loop {
        let text = fs::read_to_string(&lock).unwrap();
        if let Some(pid) = text
            .strip_prefix("running ")
            .and_then(|t| t.split(' ').nth(1))
        {
            break pid.to_owned();
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    let killed = std::process::Command::new("kill")
        .args(["-9", &pid])
        .status()
        .unwrap();
    assert!(killed.success());
    // The lock goes with the process; the status finds a run that stopped half way.
    let said = loop {
        let (_, text) = run(&dir, &["status"]).unwrap();
        if text.contains("stopped half way") {
            break text;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    assert!(said.contains("wrote no proof"), "{said}");
    assert!(read(&dir, PROOF).is_err(), "a killed run leaves no proof");

    fs::write(&gate, "").unwrap();
    let (code, text) = run(&dir, &["epic", "verify"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("starts anew"), "{text}");
    wait_for_the_end(&folder(&dir)).unwrap();
    assert!(read(&dir, PROOF).unwrap().contains("verified"));
    let _ = fs::remove_file(&gate);
}

#[test]
fn e25_t10_c2_what_a_killed_run_left_half_written_does_not_stop_the_next_one() -> io::Result<()> {
    let dir = finished("epic-verify-half-written")?;
    assert_eq!(epic_verify(&dir)?.0, Some(0));
    fs::remove_file(dir.path().join(PROOF))?;
    fs::write(folder(&dir).join("epic-setup"), "")?;
    fs::write(folder(&dir).join("epic-setup.devflow-new"), "")?;
    let (code, text) = epic_verify(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    assert!(read(&dir, PROOF)?.contains("verified"), "{text}");
    Ok(())
}

#[test]
fn e11_t06_c2_an_epic_verify_inside_a_run_of_epic_verify_is_a_call_of_its_own() {
    let outer = finished("epic-verify-outer").unwrap();
    let inner = finished("epic-verify-inner").unwrap();
    // A check of the outer run calls `epic verify` of another project, as a test does when it runs
    // inside the frozen copy. It must start a run of its own and not take the outer one for itself.
    let call = format!(
        "lint: cd {} && {} epic verify | grep -q 'run in the background'",
        inner.path().display(),
        env!("CARGO_BIN_EXE_devflow"),
    );
    let config = CONFIG.replace("lint: sh check.sh lint", &call);
    change(&outer, ".devflow/config.yml", &config).unwrap();
    let (code, text) = verified(&outer).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("Epic E02 payment is verified"), "{text}");
    // The call of the check started a run in the inner project; it ends on its own.
    wait_for_the_end(&folder(&inner)).unwrap();
    assert!(read(&inner, PROOF).unwrap().contains("verified"));
}

/// The result file of the last run: its first line is the exit and the fingerprint of the code.
fn result_of(dir: &TempDir) -> io::Result<String> {
    fs::read_to_string(folder(dir).join("epic-verify.result"))
}

#[test]
fn e12_t02_c1_a_run_writes_the_fingerprint_of_its_code_into_its_result() {
    let dir = finished("epic-verify-fingerprint").unwrap();
    let (code, text) = verified(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let result = result_of(&dir).unwrap();
    let first = result.lines().next().unwrap_or_default();
    let (exit, print) = first.split_once(' ').unwrap_or_default();
    assert_eq!(exit, "passed", "{result}");
    assert_eq!(print.len(), 40, "{result}");
    assert!(print.chars().all(|c| c.is_ascii_hexdigit()), "{result}");
    // It is the one that the proof of the epic names.
    assert!(read(&dir, PROOF).unwrap().contains(print), "{print}");
}

#[test]
fn e12_t02_c2_the_status_says_whether_the_last_run_is_for_the_code_of_now() {
    let dir = finished("epic-verify-now").unwrap();
    let (code, text) = verified(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let (_, now) = run(&dir, &["status"]).unwrap();
    assert!(
        now.contains("the last run is for the code of now and is done: verified"),
        "{now}"
    );
    // New committed code: the result is for older code.
    change(&dir, "more.txt", "new code\n").unwrap();
    let (_, older) = run(&dir, &["status"]).unwrap();
    assert!(
        older.contains("the last run is for older code ("),
        "{older}"
    );
    assert!(
        older.contains("`devflow epic verify` runs it again"),
        "{older}"
    );
    // Code that is not committed cannot be compared.
    fs::write(dir.path().join("more.txt"), "changed again\n").unwrap();
    let (_, open) = run(&dir, &["status"]).unwrap();
    assert!(open.contains("changes that are not committed"), "{open}");
}

#[test]
fn e12_t02_c3_a_result_for_older_code_is_never_called_a_proof_to_commit() {
    let dir = finished("epic-verify-older").unwrap();
    let (code, text) = verified(&dir).unwrap();
    assert_eq!(code, Some(0), "{text}");
    change(&dir, "more.txt", "new code\n").unwrap();
    let (_, older) = run(&dir, &["status"]).unwrap();
    let said = older
        .lines()
        .find(|line| line.starts_with("Epic verify:"))
        .unwrap_or_default();
    assert!(!said.contains("proof is written"), "{said}");
    assert!(!said.contains("commit it"), "{said}");
    // A result from before the fingerprint was kept does not count either.
    fs::write(
        folder(&dir).join("epic-verify.result"),
        "passed\nverified\n",
    )
    .unwrap();
    let (_, unknown) = run(&dir, &["status"]).unwrap();
    assert!(
        unknown.contains("did not say which code it ran on"),
        "{unknown}"
    );
    assert!(!unknown.contains("proof is written"), "{unknown}");
}

#[test]
fn e25_t03_c2_the_setup_runs_again_only_when_the_copy_changed() -> io::Result<()> {
    let dir = finished("epic-verify-setup")?;
    let setup = "test -f wanted.txt || exit 1\necho epic >> \"$(git rev-parse --git-common-dir)/setup.log\"\n";
    fs::write(dir.path().join("setup.sh"), setup)?;
    fs::write(dir.path().join("wanted.txt"), "one\n")?;
    let config = read(&dir, ".devflow/config.yml")?;
    let config = format!("setup: sh setup.sh\n{config}");
    change(&dir, ".devflow/config.yml", &config)?;
    let mut runs = Vec::new();
    for wanted in ["one\n", "one\n", "two\n", "two\n"] {
        if read(&dir, "wanted.txt")? != wanted {
            change(&dir, "wanted.txt", wanted)?;
        }
        let (code, text) = epic_verify(&dir)?;
        assert_eq!(code, Some(0), "{text}");
        runs.push(set_up(&dir)?.len());
    }
    assert_eq!(runs, [1, 0, 1, 0]);
    // One that failed is not taken as done.
    dir.git(&["rm", "--quiet", "wanted.txt"])?;
    dir.commit_all()?;
    for _ in 0..2 {
        let (code, text) = epic_verify(&dir)?;
        assert_eq!(code, Some(1), "{text}");
        assert!(text.contains("the setup command failed"), "{text}");
    }
    Ok(())
}

#[test]
fn e25_t04_c2_epic_verify_finds_no_package_of_the_working_copy() -> io::Result<()> {
    let dir = finished("epic-verify-packages")?;
    let config = read(&dir, ".devflow/config.yml")?;
    let config = config.replace("lint: sh check.sh lint", "lint: sh find.sh");
    change(&dir, ".devflow/config.yml", &config)?;
    install_a_package(&dir)?;
    let (code, text) = epic_verify(&dir)?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("not verified: lint failed"), "{text}");
    // The setup that installs the package makes the same project green.
    let config = format!("setup: mkdir -p packages/left-pad\n{config}");
    change(&dir, ".devflow/config.yml", &config)?;
    let (code, text) = epic_verify(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    Ok(())
}

#[test]
fn e27_t01_c2_a_functional_test_alone_proves_the_criterion_of_the_epic() -> io::Result<()> {
    let dir = finished("epic-verify-functional")?;
    change(&dir, "tests.sh", &says("passed e02_t01_c1_refuses", 0))?;
    let functional =
        |line: &str| CONFIG.replace("sh check.sh functional", &format!("echo {line} | cat"));
    change(
        &dir,
        ".devflow/config.yml",
        &functional("passed e02_t01_c2_shows"),
    )?;
    let (code, text) = epic_verify(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    let proof = read(&dir, PROOF)?;
    assert!(proof.contains("| e02_t01_c2_shows | green |"), "{proof}");
    // A test that passed in one check and failed in another is red.
    dir.commit_all()?;
    change(
        &dir,
        ".devflow/config.yml",
        &functional("failed e02_t01_c1_refuses"),
    )?;
    let (code, text) = epic_verify(&dir)?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("E02-T01-C1 is red"), "{text}");
    assert!(text.contains("E02-T01-C2 [epic] is empty"), "{text}");
    Ok(())
}

#[test]
fn e27_t02_c2_epic_verify_runs_every_check_whatever_when_says() -> io::Result<()> {
    let dir = finished("epic-verify-when")?;
    change(
        &dir,
        "tests.sh",
        &says("passed e02_t01_c1_refuses\npassed e02_t01_c2_shows", 0),
    )?;
    let config = format!("{CONFIG}when:\n  format: epic\n  lint: epic\n  functional: epic\n");
    change(&dir, ".devflow/config.yml", &config)?;
    let (code, text) = epic_verify(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    for check in ["format", "lint", "build", "tests", "functional", "coverage"] {
        assert!(text.contains(&format!("{check} ")), "{check}: {text}");
    }
    Ok(())
}

/// The words of the line of the log that begins with `name`.
fn words_of(log: &str, name: &str) -> Vec<String> {
    let line = log
        .lines()
        .find(|line| line.split_whitespace().next() == Some(name));
    line.map(|line| line.split_whitespace().map(str::to_owned).collect())
        .unwrap_or_default()
}

#[test]
fn e27_t06_c3_the_setup_has_its_line_in_the_log_and_its_row_in_the_proof() -> io::Result<()> {
    let dir = finished("epic-verify-setup-row")?;
    let config = read(&dir, ".devflow/config.yml")?;
    change(
        &dir,
        ".devflow/config.yml",
        &format!("setup: true\n{config}"),
    )?;
    let (code, text) = epic_verify(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(words_of(&text, "setup"), ["setup", "passed"], "{text}");
    let proof = read(&dir, PROOF)?;
    assert!(proof.contains("| setup | passed |"), "{proof}");
    assert!(proof.contains("- setup: passed"), "{proof}");
    // A copy that is set up already says so in the log and in the proof.
    let (code, text) = epic_verify(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    let said = [
        "setup", "not", "run:", "the", "copy", "is", "as", "it", "was",
    ];
    assert_eq!(words_of(&text, "setup"), said, "{text}");
    let proof = read(&dir, PROOF)?;
    let row = "| setup | not run: the copy is as it was |";
    assert!(proof.contains(row), "{proof}");
    assert!(proof.contains("## Result\n\nverified\n"), "{proof}");
    // A setup that fails says so.
    let failing = finished("epic-verify-setup-failed")?;
    let config = read(&failing, ".devflow/config.yml")?;
    change(
        &failing,
        ".devflow/config.yml",
        &format!("setup: false\n{config}"),
    )?;
    let (code, text) = epic_verify(&failing)?;
    assert_eq!(code, Some(1), "{text}");
    assert_eq!(
        words_of(&text, "setup").get(1).map(String::as_str),
        Some("failed"),
        "{text}"
    );
    assert!(!text.contains("lint"), "{text}");
    let proof = read(&failing, PROOF)?;
    assert!(proof.contains("| setup | failed |"), "{proof}");
    assert!(
        proof.contains("not verified: the setup command failed\n"),
        "{proof}"
    );
    Ok(())
}

#[test]
fn e27_t06_c4_the_demo_has_the_setup_as_its_step_before_the_build() -> io::Result<()> {
    let dir = finished("epic-verify-demo-setup")?;
    let config = read(&dir, ".devflow/config.yml")?;
    change(
        &dir,
        ".devflow/config.yml",
        &format!("setup: true\n{config}"),
    )?;
    let (code, text) = epic_verify(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    let proof = read(&dir, PROOF)?;
    let lines: Vec<&str> = proof.lines().collect();
    let at = lines
        .iter()
        .position(|line| line.starts_with("1. `git switch"))
        .ok_or_else(|| io::Error::other(proof.clone()))?;
    assert_eq!(lines[at + 1], "2. Set it up: `true`", "{proof}");
    assert_eq!(lines[at + 2], "3. Build it: `sh check.sh build`", "{proof}");
    Ok(())
}

/// The epic with four criteria of its own: two with a test, one that only the developer answers.
pub const EPIC_WITH_IDS: &str = "\
# E02 payment

Status: accepted (2026-12-21)

Goal: It pays.

Out of scope: refunds

## Epic criteria

- E02-C1: A card is accepted.
- E02-C2: A card is refused.
- E02-C3 [manual]: The payment looks right.
";

/// The epic of `finished`, with criteria of its own, committed.
pub fn with_own_criteria(dir: &TempDir, text: &str) -> io::Result<()> {
    change(dir, "docs/plan/E02-payment/epic.md", text)
}

fn own_script(lines: &str) -> String {
    says(
        &format!("passed e02_t01_c1_refuses\npassed e02_t01_c2_shows\n{lines}"),
        0,
    )
}

#[test]
fn e28_t02_c1_every_criterion_of_the_epic_has_a_row() -> io::Result<()> {
    let dir = finished("epic-verify-own")?;
    with_own_criteria(&dir, EPIC_WITH_IDS)?;
    let lines = "passed e02_c1_accepts\nfailed e02_c2_refuses\n";
    change(&dir, "tests.sh", &own_script(lines))?;
    let (code, text) = epic_verify(&dir)?;
    assert_eq!(code, Some(1), "{text}");
    let proof = read(&dir, PROOF)?;
    for row in [
        "| E02-C1 [epic] | A card is accepted. | e02_c1_accepts | green |",
        "| E02-C2 [epic] | A card is refused. | e02_c2_refuses | red |",
        "| E02-C3 [manual] | The payment looks right. |  | open |",
    ] {
        assert!(proof.lines().any(|line| line == row), "{row}\n{proof}");
    }
    // One without a line is empty.
    change(&dir, "tests.sh", &own_script("passed e02_c1_accepts\n"))?;
    epic_verify(&dir)?;
    let proof = read(&dir, PROOF)?;
    assert!(proof.contains("| E02-C2 [epic] | A card is refused. |  | empty |"));
    Ok(())
}

#[test]
fn e28_t02_c2_a_red_or_empty_criterion_of_the_epic_stops_the_proof_and_is_named() -> io::Result<()>
{
    let dir = finished("epic-verify-own-red")?;
    with_own_criteria(&dir, EPIC_WITH_IDS)?;
    let lines = "passed e02_c1_accepts\nfailed e02_c2_refuses\n";
    change(&dir, "tests.sh", &own_script(lines))?;
    let (code, text) = epic_verify(&dir)?;
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("not verified: E02-C2 [epic] is red"),
        "{text}"
    );
    assert!(text.contains("failed: e02_c2_refuses"), "{text}");
    assert!(read(&dir, PROOF)?.contains("not verified: E02-C2 [epic] is red"));

    change(&dir, "tests.sh", &own_script("passed e02_c1_accepts\n"))?;
    let (code, text) = epic_verify(&dir)?;
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("not verified: E02-C2 [epic] is empty"),
        "{text}"
    );
    assert!(text.contains("`passed e02_c2_<what it shows>`"), "{text}");
    Ok(())
}

#[test]
fn e28_t02_c3_done_tasks_with_only_manual_criteria_still_read_the_lines_for_the_epic()
-> io::Result<()> {
    let manual = TASKS
        .split("## T02")
        .next()
        .unwrap_or(TASKS)
        .replace("C1: A wrong", "C1 [manual]: A wrong")
        .replace("C2 [epic]: The card", "C2 [manual]: The card");
    let dir = started_with("epic-verify-manual", &tests(&[]), &manual)?;
    verify(&dir)?;
    let output = dir.devflow_in_terminal(&["task", "finish"], "yes\nyes\n")?;
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(run(&dir, &["task", "clean"])?.0, Some(0));
    with_own_criteria(&dir, EPIC_WITH_IDS)?;
    change(
        &dir,
        "tests.sh",
        &says("passed e02_c1_accepts\npassed e02_c2_refuses", 0),
    )?;
    let (code, text) = epic_verify(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    let proof = read(&dir, PROOF)?;
    assert!(proof.contains("| E02-C1 [epic] | A card is accepted. | e02_c1_accepts | green |"));
    assert!(proof.contains("| E02-C2 [epic] | A card is refused. | e02_c2_refuses | green |"));
    Ok(())
}

#[test]
fn e28_t02_c4_the_demo_lists_every_criterion_of_the_epic_with_its_tests() -> io::Result<()> {
    let dir = finished("epic-verify-own-demo")?;
    with_own_criteria(&dir, EPIC_WITH_IDS)?;
    let lines = "passed e02_c1_accepts\npassed e02_c2_refuses\n";
    change(&dir, "tests.sh", &own_script(lines))?;
    let (code, text) = epic_verify(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    let proof = read(&dir, PROOF)?;
    let demo = proof.split("## Demo").nth(1).unwrap_or_default();
    for line in [
        "- E02-C1 [epic]: A card is accepted.: green",
        "  - `e02_c1_accepts`",
        "- E02-C2 [epic]: A card is refused.: green",
        "  - `e02_c2_refuses`",
        "- E02-C3 [manual]: The payment looks right.: open",
    ] {
        assert!(demo.lines().any(|other| other == line), "{line}\n{demo}");
    }
    Ok(())
}

#[test]
fn e28_t02_c6_an_epic_without_ids_gets_no_rows_of_its_own() -> io::Result<()> {
    let dir = finished("epic-verify-no-ids")?;
    let (code, text) = epic_verify(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    let proof = read(&dir, PROOF)?;
    assert!(!proof.contains("| E02-C"), "{proof}");
    assert!(proof.contains("| E02-T01-C2 [epic] |"), "{proof}");
    Ok(())
}

#[test]
fn e28_c2_e28_t09_c1_epic_verify_writes_a_row_for_every_criterion_and_a_red_or_empty_one_stops_it()
-> io::Result<()> {
    let dir = finished("e28-c2")?;
    with_own_criteria(&dir, EPIC_WITH_IDS)?;
    let lines = "passed e02_c1_accepts\nfailed e02_c2_refuses\n";
    change(&dir, "tests.sh", &own_script(lines))?;
    let (code, text) = epic_verify(&dir)?;
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("not verified: E02-C2 [epic] is red"),
        "{text}"
    );
    let proof = read(&dir, PROOF)?;
    for row in [
        "| E02-C1 [epic] | A card is accepted. | e02_c1_accepts | green |",
        "| E02-C2 [epic] | A card is refused. | e02_c2_refuses | red |",
        "| E02-C3 [manual] | The payment looks right. |  | open |",
    ] {
        assert!(proof.lines().any(|line| line == row), "{row}\n{proof}");
    }
    change(&dir, "tests.sh", &own_script("passed e02_c1_accepts\n"))?;
    let (code, text) = epic_verify(&dir)?;
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("not verified: E02-C2 [epic] is empty"),
        "{text}"
    );
    Ok(())
}
