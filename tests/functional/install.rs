use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use crate::repository::TempDir;

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/install.sh");

/// A folder with a release: the package of each target, with its checksum, holding a program.
pub fn release_folder(dir: &TempDir, version: &str) -> io::Result<()> {
    let release = dir.path().join("release");
    fs::create_dir_all(&release)?;
    let build = dir.path().join("build");
    fs::create_dir_all(&build)?;
    fs::write(build.join("devflow"), "#!/bin/sh\necho devflow program\n")?;
    for target in ["macos_arm64", "linux_x64"] {
        let name = format!("devflow-{version}-{target}.tar.gz");
        let archive = release.join(&name);
        let made = Command::new("tar")
            .arg("-czf")
            .arg(&archive)
            .arg("-C")
            .arg(&build)
            .arg("devflow")
            .status()?;
        assert!(made.success());
        let sum = Command::new("shasum")
            .args(["-a", "256"])
            .arg(&archive)
            .output()?;
        let sum = String::from_utf8_lossy(&sum.stdout);
        let sum = sum.split_whitespace().next().unwrap_or_default();
        fs::write(
            release.join(format!("{name}.sha256")),
            format!("{sum}  {name}\n"),
        )?;
    }
    Ok(())
}

/// A `uname` that answers for the platform of the test, and a `xattr` that writes down its call.
pub fn fake_tools(dir: &TempDir, system: &str, machine: &str) -> io::Result<String> {
    let bin = dir.path().join("fake-bin");
    fs::create_dir_all(&bin)?;
    let uname =
        format!("#!/bin/sh\ncase \"$1\" in -s) echo {system} ;; -m) echo {machine} ;; esac\n");
    let xattr = format!(
        "#!/bin/sh\necho \"$@\" >> {}/xattr.log\n",
        dir.path().display()
    );
    for (name, text) in [("uname", uname), ("xattr", xattr)] {
        dir.script(&format!("fake-bin/{name}"), &text)?;
    }
    Ok(bin.display().to_string())
}

struct Run {
    code: Option<i32>,
    said: String,
}

/// Runs the script with a home of its own, for a platform, with the path that is given.
fn install(dir: &TempDir, system: &str, machine: &str, path: &str) -> io::Result<Run> {
    let fake = fake_tools(dir, system, machine)?;
    let home = dir.path().join("home");
    fs::create_dir_all(&home)?;
    let release = dir.path().join("release");
    let output = Command::new("/bin/sh")
        .arg(SCRIPT)
        .env_clear()
        .env("HOME", &home)
        .env("PATH", format!("{fake}:{path}"))
        .env("TMPDIR", dir.path())
        .env("DEVFLOW_VERSION", "1.0.0")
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

fn home(dir: &TempDir) -> std::path::PathBuf {
    dir.path().join("home")
}

fn untouched(dir: &TempDir) {
    assert!(!home(dir).join(".devflow").exists());
    assert!(!home(dir).join(".local").exists());
}

pub fn run_program(path: &Path) -> io::Result<String> {
    let output = Command::new(path).output()?;
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

const TOOLS: &str = "/usr/bin:/bin";

#[test]
fn e15_t02_c1_the_package_of_the_platform_is_checked_unpacked_and_linked() -> io::Result<()> {
    for (system, machine) in [("Darwin", "arm64"), ("Linux", "x86_64")] {
        let dir = TempDir::new(&format!("install-{system}"))?;
        release_folder(&dir, "1.0.0")?;
        let run = install(&dir, system, machine, TOOLS)?;
        assert_eq!(run.code, Some(0), "{}", run.said);
        assert!(
            run.said.contains("devflow 1.0.0 is installed"),
            "{}",
            run.said
        );
        let program = home(&dir).join(".devflow/bin/devflow");
        assert_eq!(run_program(&program)?, "devflow program");
        let link = home(&dir).join(".local/bin/devflow");
        assert_eq!(fs::read_link(&link)?, program);
        // Run again: the program is replaced and nothing fails.
        let again = install(&dir, system, machine, TOOLS)?;
        assert_eq!(again.code, Some(0), "{}", again.said);
        assert_eq!(run_program(&link)?, "devflow program");
    }
    Ok(())
}

#[test]
fn e15_t02_c2_a_bad_checksum_a_missing_package_and_an_unknown_platform_change_nothing()
-> io::Result<()> {
    // The checksum does not match.
    let dir = TempDir::new("install-sum")?;
    release_folder(&dir, "1.0.0")?;
    let sum = dir
        .path()
        .join("release/devflow-1.0.0-macos_arm64.tar.gz.sha256");
    fs::write(
        &sum,
        format!("{}  devflow-1.0.0-macos_arm64.tar.gz\n", "0".repeat(64)),
    )?;
    let run = install(&dir, "Darwin", "arm64", TOOLS)?;
    assert_eq!(run.code, Some(1), "{}", run.said);
    assert!(
        run.said
            .contains("checksum of devflow-1.0.0-macos_arm64.tar.gz does not match"),
        "{}",
        run.said
    );
    untouched(&dir);

    // The release has no package for this target.
    let dir = TempDir::new("install-missing")?;
    release_folder(&dir, "1.0.0")?;
    fs::remove_file(dir.path().join("release/devflow-1.0.0-linux_x64.tar.gz"))?;
    let run = install(&dir, "Linux", "x86_64", TOOLS)?;
    assert_eq!(run.code, Some(1), "{}", run.said);
    assert!(
        run.said
            .contains("devflow-1.0.0-linux_x64.tar.gz could not be fetched"),
        "{}",
        run.said
    );
    untouched(&dir);

    // Other systems and other processors.
    for (system, machine) in [
        ("Linux", "aarch64"),
        ("Darwin", "x86_64"),
        ("FreeBSD", "amd64"),
    ] {
        let dir = TempDir::new(&format!("install-{system}-{machine}"))?;
        release_folder(&dir, "1.0.0")?;
        let run = install(&dir, system, machine, TOOLS)?;
        assert_eq!(run.code, Some(1), "{}", run.said);
        assert!(
            run.said
                .contains(&format!("{system} on {machine} is not supported")),
            "{}",
            run.said
        );
        untouched(&dir);
    }

    // A file in the place of the link is not taken.
    let dir = TempDir::new("install-file")?;
    release_folder(&dir, "1.0.0")?;
    fs::create_dir_all(home(&dir).join(".local/bin"))?;
    fs::write(home(&dir).join(".local/bin/devflow"), "mine")?;
    let run = install(&dir, "Linux", "x86_64", TOOLS)?;
    assert_eq!(run.code, Some(1), "{}", run.said);
    assert_eq!(
        fs::read_to_string(home(&dir).join(".local/bin/devflow"))?,
        "mine"
    );
    assert!(!home(&dir).join(".devflow").exists());
    Ok(())
}

#[test]
fn e15_t02_c3_the_path_is_told_about_the_profile_is_left_alone_and_the_mark_goes_on_a_mac()
-> io::Result<()> {
    let dir = TempDir::new("install-path")?;
    release_folder(&dir, "1.0.0")?;
    fs::create_dir_all(home(&dir))?;
    for profile in [".zshrc", ".bashrc", ".profile"] {
        fs::write(home(&dir).join(profile), "# mine\n")?;
    }
    let run = install(&dir, "Darwin", "arm64", TOOLS)?;
    assert_eq!(run.code, Some(0), "{}", run.said);
    assert!(run.said.contains("is not on your PATH"), "{}", run.said);
    assert!(run.said.contains("export PATH="), "{}", run.said);
    for profile in [".zshrc", ".bashrc", ".profile"] {
        assert_eq!(fs::read_to_string(home(&dir).join(profile))?, "# mine\n");
    }
    let log = fs::read_to_string(dir.path().join("xattr.log"))?;
    assert!(
        log.contains("-d com.apple.quarantine") && log.contains(".devflow/bin/devflow"),
        "{log}"
    );

    // On the path already: no word about it. On Linux: no mark to remove.
    let dir = TempDir::new("install-on-path")?;
    release_folder(&dir, "1.0.0")?;
    let on_path = format!("{}:{TOOLS}", home(&dir).join(".local/bin").display());
    let run = install(&dir, "Linux", "x86_64", &on_path)?;
    assert_eq!(run.code, Some(0), "{}", run.said);
    assert!(!run.said.contains("PATH"), "{}", run.said);
    assert!(!dir.path().join("xattr.log").exists());
    Ok(())
}

const LINE: &str =
    "curl -fsSL https://raw.githubusercontent.com/yildizib/dev-workflow-kit/main/install.sh | sh";

fn own_file(path: &str) -> io::Result<String> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
}

#[test]
fn e15_t03_c1_the_readme_has_the_install_part_below_what_devflow_solves_and_a_status_that_is_right()
-> io::Result<()> {
    let readme = own_file("README.md")?;
    let problem = readme.find("## The problem").unwrap_or(usize::MAX);
    let install = readme.find("## Install").unwrap_or(usize::MAX);
    let how = readme.find("## How it works").unwrap_or(0);
    assert!(
        problem < install && install < how,
        "Install lies between the problem and how it works"
    );
    let part = &readme[install..how];
    assert!(part.contains(LINE), "{part}");
    assert!(
        part.contains("macOS on Apple processors") && part.contains("Linux on x86-64"),
        "{part}"
    );
    // The text no longer says that releases and hotfixes are missing.
    assert!(!readme.contains("Releases, hotfixes,"), "{readme}");
    assert!(readme.contains("`update` and `migrate`"), "{readme}");
    // The install script that the line names is in the repository.
    assert!(own_file("install.sh")?.starts_with("#!/bin/sh"));
    Ok(())
}

/// Runs the script without a version: the newest release with a package for the platform.
fn install_newest(dir: &TempDir, system: &str, machine: &str) -> io::Result<Run> {
    let fake = fake_tools(dir, system, machine)?;
    let home = dir.path().join("home");
    fs::create_dir_all(&home)?;
    let release = dir.path().join("release");
    let listing = dir.path().join("releases.json");
    let tags = ["v3.0.0", "v2.0.0", "v1.0.0"];
    let entries: Vec<String> = tags
        .iter()
        .map(|tag| format!("  {{\n    \"tag_name\": \"{tag}\",\n    \"draft\": false\n  }}"))
        .collect();
    fs::write(&listing, format!("[\n{}\n]\n", entries.join(",\n")))?;
    let output = Command::new("/bin/sh")
        .arg(SCRIPT)
        .env_clear()
        .env("HOME", &home)
        .env("PATH", format!("{fake}:{TOOLS}"))
        .env("TMPDIR", dir.path())
        .env(
            "DEVFLOW_RELEASES_URL",
            format!("file://{}", listing.display()),
        )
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

#[test]
fn e24_t05_c1_without_a_version_the_newest_release_with_a_package_for_the_platform_is_taken()
-> io::Result<()> {
    // 3.0.0 has no package at all, 2.0.0 only for macOS, 1.0.0 for both.
    let dir = TempDir::new("install-newest-linux")?;
    release_folder(&dir, "1.0.0")?;
    release_folder(&dir, "2.0.0")?;
    fs::remove_file(dir.path().join("release/devflow-2.0.0-linux_x64.tar.gz"))?;
    let run = install_newest(&dir, "Linux", "x86_64")?;
    assert_eq!(run.code, Some(0), "{}", run.said);
    assert!(
        run.said.contains("devflow 1.0.0 is installed"),
        "{}",
        run.said
    );

    let dir = TempDir::new("install-newest-mac")?;
    release_folder(&dir, "1.0.0")?;
    release_folder(&dir, "2.0.0")?;
    fs::remove_file(dir.path().join("release/devflow-2.0.0-linux_x64.tar.gz"))?;
    let run = install_newest(&dir, "Darwin", "arm64")?;
    assert_eq!(run.code, Some(0), "{}", run.said);
    assert!(
        run.said.contains("devflow 2.0.0 is installed"),
        "{}",
        run.said
    );

    // A version that is named is taken as it is, also when it is not the newest.
    let dir = TempDir::new("install-named")?;
    release_folder(&dir, "1.0.0")?;
    let run = install(&dir, "Linux", "x86_64", TOOLS)?;
    assert!(
        run.said.contains("devflow 1.0.0 is installed"),
        "{}",
        run.said
    );
    Ok(())
}
