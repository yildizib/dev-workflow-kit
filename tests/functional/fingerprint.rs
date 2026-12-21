//! The identity of the code, as `devflow status` shows it.

use std::fs;
use std::io;

use crate::repository::TempDir;

/// What `devflow status` says behind `name`.
fn shown(dir: &TempDir, name: &str) -> io::Result<Option<String>> {
    let output = dir.devflow(dir.path(), &["status"])?;
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let mut lines = text.lines();
    Ok(lines.find_map(|line| Some(line.strip_prefix(name)?.to_owned())))
}

fn code(dir: &TempDir) -> io::Result<String> {
    let code = shown(dir, "Code: ")?;
    code.ok_or_else(|| io::Error::other("no line with the code"))
}

fn write(dir: &TempDir, file: &str, text: &str) -> io::Result<()> {
    let path = dir.path().join(file);
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, text)
}

fn project(name: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet", "--initial-branch=develop"])?;
    write(&dir, ".gitignore", "ignored\n")?;
    write(&dir, "src/a.sh", "echo a\n")?;
    write(&dir, "src/docs/ünit b.sh", "echo b\n")?;
    write(&dir, "docs/guide.md", "Guide\n")?;
    write(&dir, "AGENTS.md", "Agents\n")?;
    write(&dir, "CLAUDE.md", "@AGENTS.md\n")?;
    dir.commit_all()?;
    Ok(dir)
}

#[test]
fn e05_t01_c1_equal_code_has_one_fingerprint_whatever_the_documents_say() {
    let dir = project("fingerprint-same").unwrap();
    let before = code(&dir).unwrap();
    dir.git(&["checkout", "--quiet", "-b", "other"]).unwrap();
    assert_eq!(code(&dir).unwrap(), before);
    for file in ["docs/guide.md", "docs/new.md", "AGENTS.md", "CLAUDE.md"] {
        write(&dir, file, "changed\n").unwrap();
        dir.commit_all().unwrap();
        assert_eq!(code(&dir).unwrap(), before, "{file}");
    }
    // The same code again, on a way of its own.
    write(&dir, "src/a.sh", "echo c\n").unwrap();
    dir.commit_all().unwrap();
    assert_ne!(code(&dir).unwrap(), before);
    write(&dir, "src/a.sh", "echo a\n").unwrap();
    dir.commit_all().unwrap();
    assert_eq!(code(&dir).unwrap(), before);
}

#[test]
fn e05_t01_c1_every_change_of_the_code_changes_the_fingerprint() {
    let dir = project("fingerprint-other").unwrap();
    let mut seen = vec![code(&dir).unwrap()];
    let steps: [(&str, &[&str]); 5] = [
        ("content", &["sh", "-c", "echo 'echo c' > src/a.sh"]),
        ("mode", &["chmod", "755", "src/a.sh"]),
        ("name", &["mv", "src/a.sh", "src/c.sh"]),
        (
            "a folder that is called docs too",
            &["rm", "-r", "src/docs"],
        ),
        (
            "a guide that is not at the top",
            &["cp", "AGENTS.md", "src"],
        ),
    ];
    for (what, step) in steps {
        let mut command = dir.command(step[0], dir.path());
        assert!(command.args(&step[1..]).status().unwrap().success());
        dir.commit_all().unwrap();
        let now = code(&dir).unwrap();
        assert!(!seen.contains(&now), "{what}");
        seen.push(now);
    }
}

#[test]
fn e05_t01_c2_uncommitted_code_is_named_and_documents_are_not() {
    let dir = project("fingerprint-dirty").unwrap();
    let not_committed = || shown(&dir, "Not committed: ").unwrap();
    for file in ["docs/guide.md", "docs/new.md", "AGENTS.md", "ignored"] {
        write(&dir, file, "changed\n").unwrap();
    }
    assert_eq!(not_committed(), None);

    write(&dir, "src/a.sh", "echo c\n").unwrap();
    assert_eq!(not_committed().unwrap(), "src/a.sh");
    // A setting of the user does not hide a new file, and a staged one counts too.
    dir.git(&["config", "status.showUntrackedFiles", "no"])
        .unwrap();
    write(&dir, "new/x.sh", "echo x\n").unwrap();
    dir.git(&["mv", "src/docs/ünit b.sh", "src/b.sh"]).unwrap();
    assert_eq!(
        not_committed().unwrap(),
        "src/a.sh, src/b.sh, src/docs/ünit b.sh, new/x.sh"
    );
    for name in ["1", "2", "3"] {
        write(&dir, &format!("new/{name}"), "").unwrap();
    }
    let text = not_committed().unwrap();
    assert!(text.ends_with(" and 2 more"), "{text}");
}
