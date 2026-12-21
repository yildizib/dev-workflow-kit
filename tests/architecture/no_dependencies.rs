//! devflow uses the standard library only (decision record 0001).

/// The lines of a `Cargo.toml` that open a dependency table or set a dependency
/// with a dotted key. An empty table counts too: nobody needs one here.
fn dependency_lines(manifest: &str) -> Vec<&str> {
    manifest
        .lines()
        .filter(|line| {
            let key = line.split(['#', '=']).next().unwrap_or_default();
            key.split(['[', ']', '.'])
                .map(|part| part.trim().trim_matches(['"', '\'']))
                .any(|part| {
                    matches!(
                        part,
                        "dependencies" | "dev-dependencies" | "build-dependencies"
                    )
                })
        })
        .collect()
}

#[test]
fn e01_t01_c3_this_project_has_no_dependency() {
    let found = dependency_lines(include_str!("../../Cargo.toml"));
    assert!(found.is_empty(), "Cargo.toml has dependencies: {found:?}");

    // Cargo.lock lists every package cargo resolved, whatever the manifest looks like.
    let packages = include_str!("../../Cargo.lock")
        .lines()
        .filter(|line| line.trim() == "[[package]]")
        .count();
    assert_eq!(packages, 1, "Cargo.lock names packages besides devflow");
}

#[test]
fn e01_t01_c3_every_way_to_add_a_dependency_is_found() {
    for line in [
        "[dependencies]",
        "[dependencies.serde]",
        "[dev-dependencies]",
        "[build-dependencies]",
        "[target.'cfg(unix)'.dependencies]",
        "[\"dependencies\"]",
        "dependencies.serde = \"1\"",
    ] {
        assert_eq!(dependency_lines(line), [line]);
    }
    assert!(dependency_lines("# dependencies = none\nname = \"devflow\"").is_empty());
}
