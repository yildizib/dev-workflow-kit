use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use devflow::adapters::agents;
use devflow::core::kit;

/// The configuration and the documents belong to the project; everything else is ours.
#[test]
fn e02_t07_c1_the_kit_of_this_repository_is_the_one_that_init_writes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let guides = agents::guide_files();
    let ignored = agents::ignored_files();
    let files = kit::new_project(&guides, &ignored, None);
    for path in kit::files(&guides) {
        let file = files.iter().find(|file| file.path == path).unwrap();
        let text = fs::read_to_string(root.join(path)).unwrap();
        match kit::with_devflow(path, &text, &guides, &ignored) {
            // Shared with the project: putting our part in once more changes nothing.
            Some(expected) => assert_eq!(expected.as_ref(), Ok(&text), "{path}"),
            None => assert_eq!(text, file.text, "{path}"),
        }
        let mode = fs::metadata(root.join(path)).unwrap().permissions().mode();
        assert_eq!(mode & 0o111, 0, "{path}");
    }
}

/// The version that the program, the files that carry it and the command of the setting agree on.
#[test]
fn e21_t02_c1_this_repository_reports_one_version_in_every_place() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let version = env!("CARGO_PKG_VERSION");
    assert_ne!(version, "0.1.0");
    assert_ne!(version, "0.2.0");
    let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap();
    assert!(
        lock.contains(&format!("name = \"devflow\"\nversion = \"{version}\"")),
        "Cargo.lock"
    );
    let config = fs::read_to_string(root.join(".devflow/config.yml")).unwrap();
    let command = config
        .lines()
        .find_map(|line| line.strip_prefix("version: "))
        .expect("the key version in .devflow/config.yml");
    let printed = std::process::Command::new("sh")
        .args(["-c", command])
        .current_dir(root)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&printed.stdout).trim(), version);
}

#[test]
fn e21_t02_c2_the_version_file_is_the_one_of_the_kit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join(".devflow/version")).unwrap();
    assert_eq!(text, concat!(env!("CARGO_PKG_VERSION"), "\n"));
}

/// The documents name the setting `version`, the commands that compare it, and the message.
#[test]
fn e21_t03_c1_the_documents_name_the_setting_and_the_places_of_the_check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let product = fs::read_to_string(root.join("docs/devflow-product-plan.md")).unwrap();
    let commands = fs::read_to_string(root.join("docs/commands.md")).unwrap();
    for part in [
        "`version:`",
        "`release start` makes the same comparison again",
        "`devflow release ship` refuses without a green full QA",
        "`fix start` does not check it",
        "was not checked",
    ] {
        assert!(product.contains(part), "the product document lacks: {part}");
    }
    for part in [
        "`version` is one command that prints the version of the project",
        "`release check`, `release start`, `release verify`, `release ship`",
        "`fix verify` for a hotfix",
        "version: <command>",
    ] {
        assert!(commands.contains(part), "docs/commands.md lacks: {part}");
    }
}
