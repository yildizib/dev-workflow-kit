//! The scripts with which this repository proves its own criteria and its coverage. Stand-ins
//! take the place of the Rust toolchain, because the real checks would run inside themselves.

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Output;

use crate::repository::TempDir;

/// Prints the results of a run of tests and ends as `$CODE` says.
const CARGO_OF_TESTS: &str = "#!/bin/sh
echo \"$*\" > \"$TOOLS/called\"
echo 'running 4 tests'
echo 'test a::e01_t01_c1_good ... ok'
echo 'test a::e01_t01_c2_bad ... FAILED'
echo 'test a::e01_t01_c3_left_out ... ignored, not here'
echo 'test a::e01_t01_c4_loud ... it says something'
echo 'ok'
exit \"$CODE\"
";

/// Names one test program, as cargo does when it is asked for messages.
const CARGO_OF_COVERAGE: &str = "#!/bin/sh
case \"$*\" in *--no-run*) echo '{\"executable\":\"/program\"}' ;; esac
";

/// Reports 8 of 10 lines of `src/a.rs` and 0 of 10 of `src/b.rs`.
const LLVM_COV: &str = "#!/bin/sh
[ \"$1\" = export ] || exit 0
root=$(pwd -P)
printf 'SF:%s/src/a.rs\\nLF:10\\nLH:8\\nend_of_record\\n' \"$root\"
printf 'SF:%s/src/b.rs\\nLF:10\\nLH:0\\nend_of_record\\n' \"$root\"
";

fn program(path: &Path, text: &str) -> io::Result<()> {
    fs::write(path, text)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
}

/// A copy of the scripts beside a small source, with the stand-in for cargo.
fn project(name: &str, cargo: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts");
    for folder in ["scripts", "src", "tools/lib", "tools/bin"] {
        fs::create_dir_all(dir.path().join(folder))?;
    }
    for script in ["test-lines.sh", "coverage.sh"] {
        fs::copy(own.join(script), dir.path().join("scripts").join(script))?;
    }
    for file in ["src/a.rs", "src/b.rs"] {
        fs::write(dir.path().join(file), "")?;
    }
    let tools = dir.path().join("tools/bin");
    program(&tools.join("cargo"), cargo)?;
    program(&tools.join("rustc"), "#!/bin/sh\necho \"$TOOLS/lib\"\n")?;
    program(&tools.join("llvm-profdata"), "#!/bin/sh\n")?;
    program(&tools.join("llvm-cov"), LLVM_COV)?;
    Ok(dir)
}

fn run(dir: &TempDir, script: &str, args: &[&str], code: &str) -> io::Result<Output> {
    let tools = dir.path().join("tools");
    let path = std::env::var("PATH").unwrap_or_default();
    dir.command("sh", dir.path())
        .env("PATH", format!("{}/bin:{path}", tools.display()))
        .env("TOOLS", &tools)
        .env("CODE", code)
        .arg(format!("scripts/{script}"))
        .args(args)
        .output()
}

#[test]
fn e27_t05_c5_the_configuration_names_the_scripts_of_this_repository() {
    let own = Path::new(env!("CARGO_MANIFEST_DIR")).join(".devflow/config.yml");
    let config = fs::read_to_string(own).unwrap();
    for line in [
        "  tests: sh scripts/test-lines.sh ",
        "  functional: sh scripts/test-lines.sh ",
        "  end_to_end: sh scripts/test-lines.sh\n",
        "  coverage: sh scripts/coverage.sh {threshold} {changed_files}\n",
    ] {
        assert!(config.contains(line), "{line}");
    }
}

#[test]
fn e27_t05_c5_the_script_of_the_tests_writes_a_line_for_each_test_and_keeps_the_exit_code() {
    let dir = project("own-checks-lines", CARGO_OF_TESTS).unwrap();
    for code in [0, 101] {
        let output = run(
            &dir,
            "test-lines.sh",
            &["--test", "functional"],
            &code.to_string(),
        )
        .unwrap();
        assert_eq!(output.status.code(), Some(code), "{output:?}");
        let text = String::from_utf8_lossy(&output.stdout);
        let results: Vec<&str> = text
            .lines()
            .filter(|line| {
                ["passed ", "failed ", "skipped "]
                    .iter()
                    .any(|word| line.starts_with(word))
            })
            .collect();
        assert_eq!(
            results,
            [
                "passed a::e01_t01_c1_good",
                "failed a::e01_t01_c2_bad",
                "skipped a::e01_t01_c3_left_out",
                "passed a::e01_t01_c4_loud",
            ]
        );
    }
    let called = fs::read_to_string(dir.path().join("tools/called")).unwrap();
    assert_eq!(called, "test --test functional\n");
}

#[test]
fn e27_t05_c5_the_script_of_the_coverage_decides_by_the_threshold_and_the_changed_files() {
    let dir = project("own-checks-coverage", CARGO_OF_COVERAGE).unwrap();
    for (args, code) in [
        (&["80", "src/a.rs", "tests/x.rs", "src/gone.rs"][..], 0),
        (&["81", "src/a.rs"], 1),
        (&["80", "src/a.rs", "src/b.rs"], 1),
        (&["80", "README.md"], 0),
        (&["much", "src/a.rs"], 2),
        (&[], 2),
    ] {
        let output = run(&dir, "coverage.sh", args, "0").unwrap();
        assert_eq!(output.status.code(), Some(code), "{args:?}: {output:?}");
    }
}
