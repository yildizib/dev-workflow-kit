use std::fs;
use std::path::Path;
use std::process::Output;

use crate::repository::TempDir;

fn assert_shows(output: &Output, root: &Path, branch: &str) {
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("Repository: {}\nBranch: {branch}\n", root.display())
    );
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[test]
fn e01_t06_c1_root_and_branch_are_found_from_a_subfolder() {
    let dir = TempDir::new("subfolder").unwrap();
    dir.git(&["init", "--quiet", "--initial-branch=feature/E03-T02-card"])
        .unwrap();
    let below = dir.path().join("src/deep");
    fs::create_dir_all(&below).unwrap();
    let output = dir.devflow(&below, &["status"]).unwrap();
    assert_shows(&output, dir.path(), "feature/E03-T02-card");
}

#[test]
fn e01_t06_c2_a_path_with_spaces_and_non_ascii_characters_works() {
    let dir = TempDir::new("çalışma klasörü 日本").unwrap();
    dir.git(&["init", "--quiet", "--initial-branch=işler"])
        .unwrap();
    let below = dir.path().join("alt klasör");
    fs::create_dir(&below).unwrap();
    let output = dir.devflow(&below, &["status"]).unwrap();
    assert_shows(&output, dir.path(), "işler");
}

#[test]
fn e01_t06_c3_outside_a_repository_it_exits_with_2_and_says_why() {
    let dir = TempDir::new("outside").unwrap();
    let output = dir.devflow(dir.path(), &["status"]).unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let message = String::from_utf8_lossy(&output.stderr);
    let place = format!("no usable git repository in '{}'", dir.path().display());
    assert!(message.contains(&place), "{message}");
}

#[test]
fn a_detached_head_has_no_branch() {
    let dir = TempDir::new("detached").unwrap();
    dir.git(&["init", "--quiet"]).unwrap();
    let name = ["-c", "user.name=Test", "-c", "user.email=test@example.com"];
    let commit = ["commit", "--quiet", "--allow-empty", "-m", "first"];
    dir.git(&[name.as_slice(), commit.as_slice()].concat())
        .unwrap();
    dir.git(&["checkout", "--quiet", "--detach"]).unwrap();
    let output = dir.devflow(dir.path(), &["status"]).unwrap();
    assert_shows(&output, dir.path(), "none (detached HEAD)");
}
