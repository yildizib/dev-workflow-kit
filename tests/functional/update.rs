use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::Command;

use crate::install::{fake_tools, release_folder, run_program};
use crate::repository::TempDir;

const CURRENT: &str = env!("CARGO_PKG_VERSION");
const BUILT: &str = env!("CARGO_BIN_EXE_devflow");

/// A devflow home with the program that runs the tests as its installed program.
fn installed(dir: &TempDir) -> io::Result<PathBuf> {
    let program = dir.path().join("home/.devflow/bin/devflow");
    fs::create_dir_all(program.parent().unwrap_or(dir.path()))?;
    fs::copy(BUILT, &program)?;
    Ok(program)
}

struct Run {
    code: Option<i32>,
    said: String,
}

/// Runs `update` of `program` in `folder`, for a platform, with the release folder of `dir`.
fn update(
    dir: &TempDir,
    program: &std::path::Path,
    folder: &std::path::Path,
    version: &str,
) -> io::Result<Run> {
    let fake = fake_tools(dir, "Darwin", "arm64")?;
    let release = dir.path().join("release");
    let mut command = Command::new(program);
    command.arg("update").current_dir(folder).env_clear();
    // A measurement of coverage writes its profile where it is told, not into the project.
    if let Some(profile) = std::env::var_os("LLVM_PROFILE_FILE") {
        command.env("LLVM_PROFILE_FILE", profile);
    }
    let output = command
        .env("HOME", dir.path().join("home"))
        .env("PATH", format!("{fake}:/usr/bin:/bin"))
        .env("TMPDIR", dir.path())
        .env("DEVFLOW_VERSION", version)
        .env(
            "DEVFLOW_RELEASE_URL",
            format!("file://{}", release.display()),
        )
        .output()?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok(Run {
        code: output.status.code(),
        said: String::from_utf8_lossy(&text).into_owned(),
    })
}

fn untouched(program: &std::path::Path, original: &[u8]) -> io::Result<()> {
    assert_eq!(
        fs::read(program)?,
        original,
        "the installed program was changed"
    );
    assert!(!program.with_extension("new").exists());
    Ok(())
}

#[test]
fn e10_t01_c1_update_brings_the_newest_release_and_changes_no_project() -> io::Result<()> {
    let dir = TempDir::new("update-new")?;
    release_folder(&dir, "99.0.0")?;
    let program = installed(&dir)?;
    // Run inside a project: the program that runs is not the copy of the project, and the project stays.
    let project = crate::hook_branches::project("update-project")?;
    let before = project.git_answer(&["status", "--porcelain"])?;
    let run = update(&dir, &program, project.path(), "99.0.0")?;
    assert_eq!(run.code, Some(0), "{}", run.said);
    assert!(
        run.said
            .contains(&format!("updated from {CURRENT} to 99.0.0")),
        "{}",
        run.said
    );
    assert_eq!(run_program(&program)?, "devflow program");
    assert_eq!(project.git_answer(&["status", "--porcelain"])?, before);
    assert!(!program.with_extension("new").exists());
    Ok(())
}

#[test]
fn e10_t01_c2_a_release_that_is_not_newer_changes_nothing() -> io::Result<()> {
    for version in [CURRENT, "0.0.1"] {
        let dir = TempDir::new(&format!("update-same-{}", version.replace('.', "")))?;
        release_folder(&dir, version)?;
        let program = installed(&dir)?;
        let original = fs::read(&program)?;
        let run = update(&dir, &program, dir.path(), version)?;
        assert_eq!(run.code, Some(0), "{}", run.said);
        assert!(
            run.said.contains("is the newest release already"),
            "{}",
            run.said
        );
        untouched(&program, &original)?;
    }
    Ok(())
}

#[test]
fn e10_t01_c3_a_bad_checksum_a_missing_package_and_a_program_outside_the_home_change_nothing()
-> io::Result<()> {
    // The checksum does not match.
    let dir = TempDir::new("update-sum")?;
    release_folder(&dir, "99.0.0")?;
    fs::write(
        dir.path()
            .join("release/devflow-99.0.0-macos_arm64.tar.gz.sha256"),
        format!("{}  devflow-99.0.0-macos_arm64.tar.gz\n", "0".repeat(64)),
    )?;
    let program = installed(&dir)?;
    let original = fs::read(&program)?;
    let run = update(&dir, &program, dir.path(), "99.0.0")?;
    assert_eq!(run.code, Some(2), "{}", run.said);
    assert!(
        run.said
            .contains("checksum of devflow-99.0.0-macos_arm64.tar.gz does not match"),
        "{}",
        run.said
    );
    untouched(&program, &original)?;

    // The release has no package for this platform.
    let dir = TempDir::new("update-missing")?;
    release_folder(&dir, "99.0.0")?;
    fs::remove_file(dir.path().join("release/devflow-99.0.0-macos_arm64.tar.gz"))?;
    let program = installed(&dir)?;
    let original = fs::read(&program)?;
    let run = update(&dir, &program, dir.path(), "99.0.0")?;
    assert_eq!(run.code, Some(2), "{}", run.said);
    assert!(
        run.said
            .contains("devflow-99.0.0-macos_arm64.tar.gz could not be fetched"),
        "{}",
        run.said
    );
    untouched(&program, &original)?;

    // The newest release cannot be found: curl fails, and no version was named.
    let dir = TempDir::new("update-latest")?;
    release_folder(&dir, "99.0.0")?;
    dir.script("curl-bin/curl", "#!/bin/sh\nexit 22\n")?;
    let program = installed(&dir)?;
    let original = fs::read(&program)?;
    let fake = fake_tools(&dir, "Darwin", "arm64")?;
    let output = Command::new(&program)
        .arg("update")
        .current_dir(dir.path())
        .env_clear()
        .env("HOME", dir.path().join("home"))
        .env(
            "PATH",
            format!(
                "{}:{fake}:/usr/bin:/bin",
                dir.path().join("curl-bin").display()
            ),
        )
        .env("TMPDIR", dir.path())
        .output()?;
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("newest release could not be found"),
        "{output:?}"
    );
    untouched(&program, &original)?;

    // A program that does not run from the devflow home, such as a build, is left alone.
    let dir = TempDir::new("update-outside")?;
    release_folder(&dir, "99.0.0")?;
    let program = installed(&dir)?;
    let original = fs::read(&program)?;
    let run = update(&dir, std::path::Path::new(BUILT), dir.path(), "99.0.0")?;
    assert_eq!(run.code, Some(2), "{}", run.said);
    assert!(
        run.said.contains("does not run from") && run.said.contains("install.sh"),
        "{}",
        run.said
    );
    untouched(&program, &original)?;
    Ok(())
}

#[test]
fn e10_t05_c1_update_in_a_project_leaves_no_file_there_also_under_a_measurement_of_coverage()
-> io::Result<()> {
    let dir = TempDir::new("update-profile")?;
    release_folder(&dir, "99.0.0")?;
    let program = installed(&dir)?;
    let project = crate::hook_branches::project("update-profile-project")?;
    let run = update(&dir, &program, project.path(), "99.0.0")?;
    assert_eq!(run.code, Some(0), "{}", run.said);
    // A profile of coverage in the project would show here.
    assert!(project.git_answer(&["status", "--porcelain"])?.is_empty());
    Ok(())
}
