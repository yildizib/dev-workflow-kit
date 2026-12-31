use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const FILES: [&str; 3] = ["Cargo.toml", "Cargo.lock", ".devflow/version"];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// A copy of the three files that carry the version, with the script beside them.
fn copy(name: &str) -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("devflow-raise-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join(".devflow"))?;
    fs::create_dir_all(dir.join("scripts"))?;
    for file in FILES {
        fs::copy(root().join(file), dir.join(file))?;
    }
    fs::copy(
        root().join("scripts/raise-version.sh"),
        dir.join("scripts/raise-version.sh"),
    )?;
    Ok(dir)
}

fn run(dir: &Path, args: &[&str]) -> io::Result<Output> {
    Command::new("sh")
        .arg("scripts/raise-version.sh")
        .args(args)
        .current_dir(dir)
        .output()
}

fn text(dir: &Path, file: &str) -> io::Result<String> {
    fs::read_to_string(dir.join(file))
}

#[test]
fn e31_t01_c1_the_script_writes_the_number_in_each_place_and_nothing_else() -> io::Result<()> {
    let dir = copy("c1")?;
    let mut before = Vec::new();
    for file in FILES {
        before.push(text(&dir, file)?);
    }
    let out = run(&dir, &["9.8.7"])?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    for (file, old) in FILES.iter().zip(&before) {
        let new = text(&dir, file)?;
        assert!(new.contains("9.8.7"), "{file}");
        let old_lines: Vec<&str> = old.lines().collect();
        let new_lines: Vec<&str> = new.lines().collect();
        assert_eq!(old_lines.len(), new_lines.len(), "{file}");
        let changed = old_lines
            .iter()
            .zip(&new_lines)
            .filter(|(a, b)| a != b)
            .count();
        assert_eq!(changed, 1, "{file}: exactly one line changes");
    }
    assert_eq!(text(&dir, ".devflow/version")?, "9.8.7\n");
    assert!(text(&dir, "Cargo.lock")?.contains("name = \"devflow\"\nversion = \"9.8.7\""));
    fs::remove_dir_all(&dir)
}

#[test]
fn e31_t01_c2_the_script_refuses_a_number_that_is_not_three_numbers() -> io::Result<()> {
    let dir = copy("c2")?;
    let mut before = Vec::new();
    for file in FILES {
        before.push(text(&dir, file)?);
    }
    for number in ["1.2", "v1.2.3", "1.2.3-rc1", "1.2.3.4", "a.b.c", ""] {
        let out = run(&dir, &[number])?;
        assert!(!out.status.success(), "{number:?} was accepted");
    }
    let out = run(&dir, &[])?;
    assert!(!out.status.success(), "a missing number was accepted");
    for (file, old) in FILES.iter().zip(&before) {
        assert_eq!(&text(&dir, file)?, old, "{file}");
    }
    fs::remove_dir_all(&dir)
}

#[test]
fn e31_t01_c3_the_configuration_names_the_script() -> io::Result<()> {
    let config = fs::read_to_string(root().join(".devflow/config.yml"))?;
    assert!(
        config
            .lines()
            .any(|line| line == "raise_version: sh scripts/raise-version.sh {version}"),
        "raise_version"
    );
    Ok(())
}

/// The command of the configuration, run with a number, and the command of `version:` then
/// prints that number.
#[test]
fn e31_c1_the_command_of_raise_version_makes_the_project_report_the_number() -> io::Result<()> {
    let dir = copy("e31")?;
    let config = fs::read_to_string(root().join(".devflow/config.yml"))?;
    let value = |key: &str| {
        config
            .lines()
            .find_map(|line| line.strip_prefix(key))
            .map(str::to_string)
            .ok_or_else(|| io::Error::other(format!("{key} is not in .devflow/config.yml")))
    };
    let raise = value("raise_version: ")?.replace("{version}", "4.5.6");
    let out = Command::new("sh")
        .args(["-c", &raise])
        .current_dir(&dir)
        .output()?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let printed = Command::new("sh")
        .args(["-c", &value("version: ")?])
        .current_dir(&dir)
        .output()?;
    assert_eq!(String::from_utf8_lossy(&printed.stdout).trim(), "4.5.6");
    assert_eq!(text(&dir, ".devflow/version")?, "4.5.6\n");
    assert!(text(&dir, "Cargo.lock")?.contains("name = \"devflow\"\nversion = \"4.5.6\""));
    fs::remove_dir_all(&dir)
}
