//! The hooks with the configuration of this repository. A stand-in for cargo writes down how it
//! is called, because the real checks would run inside themselves.

use std::fs;
use std::io;
use std::path::Path;
use std::process::Output;

use crate::hook_branches::project;
use crate::repository::TempDir;

/// Fails when the code says `broken`.
const CARGO: &str = "#!/bin/sh\necho \"$*\" >> \"$LOG\"\n! grep -q broken code.rs\n";

const OF_A_COMMIT: &str = "\
fmt --check
clippy --all-targets -- -D warnings
clippy --all-targets -- -D unused_imports
check --all-targets
";

/// What is called when the code is broken: nothing runs after the first failure.
const FIRST: &str = "fmt --check\n";

const OF_A_PUSH: &str = "\
build --release
test --lib --bins --test functional
test --test architecture
";

fn git(dir: &TempDir, args: &[&str]) -> io::Result<Output> {
    let bin = dir.path().join(".git/bin").display().to_string();
    let path = std::env::var("PATH").unwrap_or_default();
    dir.command("git", dir.path())
        .env("PATH", format!("{bin}:{path}"))
        .env("LOG", dir.path().join(".git/cargo.log"))
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .args(args)
        .output()
}

/// How cargo was called since the last time.
fn called(dir: &TempDir) -> io::Result<String> {
    let log = dir.path().join(".git/cargo.log");
    let text = fs::read_to_string(&log)?;
    fs::remove_file(log)?;
    Ok(text)
}

fn assert_ended(output: &Output, code: i32, expected: &str) {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains(expected), "{message}");
}

#[test]
fn e03_t08_c2_commits_and_pushes_run_the_checks_of_this_repository() {
    let dir = project("own-hooks").unwrap();
    let remote = TempDir::new("own-hooks-remote").unwrap();
    remote.git(&["init", "--quiet", "--bare"]).unwrap();
    let address = remote.path().display().to_string();
    let config = Path::new(env!("CARGO_MANIFEST_DIR")).join(".devflow/config.yml");
    fs::copy(config, dir.path().join(".devflow/config.yml")).unwrap();
    // The checks of the tests run through the script of this repository.
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/test-lines.sh");
    fs::create_dir_all(dir.path().join("scripts")).unwrap();
    fs::copy(script, dir.path().join("scripts/test-lines.sh")).unwrap();
    dir.commit_all().unwrap();
    dir.script(".git/bin/cargo", CARGO).unwrap();
    let branch = "feature/E03-T08-trial";
    dir.git(&["checkout", "--quiet", "-b", branch]).unwrap();
    let commit = ["commit", "--quiet", "--message=E03-T08: Trial"];
    let push = ["push", "--quiet", &address, branch];

    for (code, is_good) in [("good", true), ("broken", false)] {
        fs::write(dir.path().join("code.rs"), code).unwrap();
        dir.git(&["add", "code.rs"]).unwrap();
        let output = git(&dir, &commit).unwrap();
        let all = [OF_A_COMMIT, OF_A_PUSH].concat();
        let (of_a_commit, of_a_push) = if is_good {
            (OF_A_COMMIT, all.as_str())
        } else {
            (FIRST, FIRST)
        };
        assert_eq!(called(&dir).unwrap(), of_a_commit);
        if is_good {
            assert_ended(&output, 0, "");
        } else {
            assert_ended(&output, 1, "failed: format. ");
            // Somebody goes around the first hook; the second one still sees it.
            let output = git(&dir, &[&commit[..], &["--no-verify"]].concat()).unwrap();
            assert_ended(&output, 0, "");
        }
        let output = git(&dir, &push).unwrap();
        assert_eq!(called(&dir).unwrap(), of_a_push);
        if is_good {
            assert_ended(&output, 0, "");
        } else {
            assert_ended(&output, 1, "failed: format. ");
        }
    }
    // Only the good one arrived.
    let good = dir.git_answer(&["rev-parse", "HEAD~1"]).unwrap();
    assert_eq!(remote.git_answer(&["rev-parse", branch]).unwrap(), good);
}
