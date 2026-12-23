//! The contract of a host (decision record 0010): the same questions are asked of every adapter
//! of the registry, so an adapter that is added is held to them as soon as it has its line.

use std::fs;
use std::path::Path;

use devflow::adapters::forges;
use devflow::core::connection::Connection;
use devflow::core::forge::{self, Effect};
use devflow::formats::config;

#[test]
fn e22_t07_c3_every_registered_adapter_keeps_the_contract() {
    let all = forges::all();
    assert!(
        all.len() >= 2,
        "the registry has the hosts and the local one"
    );
    let names = forges::names();
    for forge in &all {
        let name = forge.name();
        assert!(!name.is_empty() && !forge.shown_name().is_empty());
        assert_eq!(
            names.iter().filter(|other| **other == name).count(),
            1,
            "{name} is not unique"
        );
        assert_eq!(forges::find(name).map(|found| found.name()), Ok(name));
        // A reference in a plan is written and read with the name of the adapter, and by it only.
        let reference = forge::reference(name, 41);
        assert_eq!(forge::issue_number(name, &reference), Some(41), "{name}");
        assert_eq!(forge::issue_number("other", &reference), None, "{name}");
        // Without a remote nothing is asked of the host: the answer is local, with no process.
        let nowhere = Path::new("/nonexistent");
        assert!(
            matches!(forge.connection(nowhere, false), Connection::Local(_)),
            "{name}"
        );
        // What an agent runs: an unknown command is never read-only, and the program has a name.
        if let Some(program) = forge.host_program() {
            assert!(!program.program().is_empty(), "{name}");
            let unknown = program.effect("not-a-command-of-any-host", None);
            assert!(
                matches!(unknown, Effect::Unknown | Effect::Anything(_)),
                "{name}: {unknown:?}"
            );
        }
        if name == "local" {
            continue;
        }
        // A host is named in `trackers:` and is the adapter of a project that names it.
        let text = format!("trackers: {name}\n");
        let read = config::read("config.yml", &text);
        let trackers = read.map(|read| read.trackers).unwrap_or_default();
        assert_eq!(forges::of(&trackers).name(), name, "{name} in trackers:");
        assert!(forges::how_to_connect().contains(name), "{name}");
    }
}

#[test]
fn e22_t07_c3_the_guide_names_what_a_new_host_adds_and_every_method_of_the_contract() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let guide = fs::read_to_string(root.join("docs/forge-adapters.md")).unwrap_or_default();
    let contract = fs::read_to_string(root.join("src/core/forge.rs")).unwrap_or_default();
    let code = contract.split("#[cfg(test)]").next().unwrap_or_default();
    let mut methods = Vec::new();
    for name in ["Tracker", "CodeHost", "Forge", "HostProgram"] {
        let body = code
            .split(&format!("pub trait {name}"))
            .nth(1)
            .and_then(|rest| rest.split("\n}\n").next())
            .unwrap_or_default();
        methods.extend(
            body.lines()
                .filter_map(|line| line.trim().strip_prefix("fn "))
                .filter_map(|rest| rest.split(['(', '<']).next().map(str::to_owned)),
        );
    }
    assert!(methods.len() >= 15, "{methods:?}");
    for method in methods {
        assert!(
            guide.contains(&format!("`{method}`")),
            "the guide does not name `{method}`"
        );
    }
    for part in [
        "an adapter",
        "a line in the registry",
        "a name for `trackers:`",
        "all_adapters",
    ] {
        assert!(
            guide.to_lowercase().contains(&part.to_lowercase()),
            "the guide does not say: {part}"
        );
    }
}

#[test]
fn e22_t07_c2_the_address_of_the_releases_of_devflow_is_the_adapters() {
    let source = include_str!("../../src/core/update.rs");
    let code = source.split("#[cfg(test)]").next().unwrap_or_default();
    assert!(
        !code.to_lowercase().contains("github"),
        "core/update.rs names a host"
    );
    let host = forges::devflow_releases().map(|forge| forge.name());
    assert_eq!(host, Some("github"));
    let files = forges::devflow_releases().and_then(|forge| forge.devflow_release_files("1.2.3"));
    assert!(files.is_some_and(|address| address.ends_with("/releases/download/v1.2.3")));
}
