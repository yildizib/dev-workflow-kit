use std::fs;
use std::path::Path;

use crate::hook_branches::{assert_stopped, git, project};
use crate::repository::TempDir;

/// In two parts, so that this file holds no secret itself.
const TOKEN: [&str; 2] = ["ghp_k2Jd8sLq0Zx7Vb4N", "m1Rt6Yw3Pc9Ha5Ge2TfU"];

#[test]
fn e03_t04_c2_a_secret_stops_the_commit_with_its_place_and_is_not_shown() {
    let dir = project("secrets-commit").unwrap();
    dir.git(&["checkout", "--quiet", "-b", "docs/idea"])
        .unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let file = dir.path().join("docs/a \u{11f}.md");
    fs::write(&file, format!("# Idea\n\nUse {}.\n", TOKEN.concat())).unwrap();
    dir.git(&["add", "docs"]).unwrap();
    // What counts is staged, not what lies in the folder.
    fs::write(&file, "# Idea\n").unwrap();
    let commit = ["commit", "--quiet", "--message=Idea"];
    let output = git(&dir, &commit).unwrap();
    let expected = "docs/a \u{11f}.md:3: GitHub token (ghp_...)";
    assert_stopped(&dir, &output, expected, &head).unwrap();
    assert!(!format!("{output:?}").contains("k2Jd"), "{output:?}");

    dir.git(&["add", "docs"]).unwrap();
    let output = git(&dir, &commit).unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn e03_t04_c2_the_scan_reads_every_staged_file_and_only_those() {
    let dir = TempDir::new("secrets-scan").unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    // Also from a folder below, and before the first commit.
    let below = dir.path().join("below");
    fs::create_dir(&below).unwrap();
    let scan = || {
        let output = dir.devflow(&below, &["secrets", "scan"]).unwrap();
        let text = [output.stdout, output.stderr].concat();
        (output.status.code(), String::from_utf8(text).unwrap())
    };
    assert_eq!(scan().0, Some(0));
    let secret = TOKEN.concat();
    for file in ["a.rs", "b.md", "deleted", "not-staged"] {
        fs::write(dir.path().join(file), &secret).unwrap();
    }
    // Larger than what a pipe holds, before and after the others.
    let large = vec![0xff_u8; 300_000];
    fs::write(dir.path().join("a.png"), &large).unwrap();
    fs::write(dir.path().join("empty"), "").unwrap();
    dir.git(&["add", "a.rs", "b.md", "deleted", "a.png", "empty"])
        .unwrap();
    dir.git(&["rm", "--quiet", "--cached", "deleted"]).unwrap();
    let (exit, text) = scan();
    assert_eq!(exit, Some(1), "{text}");
    assert_eq!(text.matches("GitHub token").count(), 2, "{text}");
    assert!(
        text.contains("a.rs:1:") && text.contains("b.md:1:"),
        "{text}"
    );
}

#[test]
fn e03_t04_c3_this_repository_is_scanned_without_a_finding() {
    let dir = TempDir::new("secrets-here").unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    // Stages everything that this repository does not ignore, in the other one.
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = format!("--work-tree={}", here.display());
    dir.git(&[&work, "add", "--all"]).unwrap();
    let files = dir.git_answer(&["ls-files"]).unwrap();
    assert!(
        files.lines().any(|file| file == "src/core/secrets.rs"),
        "{files}"
    );
    let output = dir.devflow(dir.path(), &["secrets", "scan"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}
