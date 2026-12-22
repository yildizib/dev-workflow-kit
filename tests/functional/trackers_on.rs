//! This repository carries its work to GitHub, and its debts of E08 are paid.

use std::fs;
use std::path::Path;

fn project_file(name: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(name)).unwrap_or_default()
}

#[test]
fn e11_t05_c1_the_configuration_of_this_project_names_github() {
    let config = project_file(".devflow/config.yml");
    assert!(
        config.lines().any(|line| line == "trackers: github"),
        "{config}"
    );
}

#[test]
fn e11_t05_c2_the_debts_of_e08_are_paid_and_removed() {
    let debts = project_file("docs/plan/debts.md");
    for paid in [
        "epic verify runs in the foreground",
        "tried with a stand-in only",
        "does not make the docs branch",
    ] {
        assert!(!debts.contains(paid), "{paid}: {debts}");
    }
    assert!(debts.starts_with("# Debts"), "{debts}");
}
