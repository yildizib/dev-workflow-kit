//! The hosts that devflow knows: one adapter for each, found by the name that `trackers:` gives
//! it (decision record 0010). A host that fills the contract of `core::forge` is added here with
//! one line.
use crate::adapters::git::{GitError, Repository};
use crate::adapters::github::GitHub;
use crate::adapters::local::LocalOnly;
use crate::core::connection::Connection;
use crate::core::forge::{Forge, HostProgram};
use crate::formats::config::{Config, Tracker};

/// The adapter of a project that names no tracker.
const LOCAL: &LocalOnly = &LocalOnly;

fn all_adapters() -> [&'static dyn Forge; 2] {
    [&GitHub, LOCAL]
}

/// Every adapter, the hosts first and the local one last.
pub fn all() -> Vec<&'static dyn Forge> {
    all_adapters().to_vec()
}

/// The names of the adapters, as `trackers:` takes them (`local` is the answer to no name).
pub fn names() -> Vec<&'static str> {
    all_adapters().iter().map(|forge| forge.name()).collect()
}

/// The names of the hosts that a project can name, without the local adapter.
pub fn host_names() -> Vec<&'static str> {
    let mut names = names();
    names.retain(|name| *name != LOCAL.name());
    names
}

/// The host with this name; `None` for the name of the local adapter.
pub fn find_host(name: &str) -> Result<Option<&'static dyn Forge>, String> {
    let forge = find(name)?;
    Ok((forge.name() != LOCAL.name()).then_some(forge))
}

/// The host of a project and how it answers now. Nothing is asked of the host for a project that
/// is local only, or has no remote.
pub fn connect(
    repository: &Repository,
    config: &Config,
) -> Result<(&'static dyn Forge, Connection), GitError> {
    let forge = of(&config.trackers);
    let has_remote = repository.remote()?.is_some();
    let connection = forge.connection(&repository.root, has_remote);
    Ok((forge, connection))
}

/// The host that the words of the commands are about: the host of the project, and for a project
/// that names no tracker the first host of the registry, the one it would connect. What is
/// pending waits for it, and the references of a plan that names no tracker are read as its own.
pub fn named_host(forge: &dyn Forge) -> &'static dyn Forge {
    let mut hosts = all_adapters()
        .into_iter()
        .filter(|candidate| candidate.name() != LOCAL.name());
    let found = match forge.name() == LOCAL.name() {
        true => hosts.next(),
        false => hosts.find(|candidate| candidate.name() == forge.name()),
    };
    found.unwrap_or(LOCAL)
}

/// The name that devflow shows for the host that what is pending waits for.
pub fn pending_host(forge: &dyn Forge) -> &'static str {
    named_host(forge).shown_name()
}

/// The programs that an agent runs to reach a host, for the rules of its steps.
pub fn programs() -> Vec<&'static dyn HostProgram> {
    all_adapters()
        .into_iter()
        .filter_map(|forge| forge.host_program())
        .collect()
}

/// The host that holds the releases of devflow itself, which `devflow update` fetches.
pub fn devflow_releases() -> Option<&'static dyn Forge> {
    all_adapters()
        .into_iter()
        .find(|forge| forge.newest_devflow_release().is_some())
}

/// What the developer adds to name a host, in the words of the registry: `trackers: github` to
/// connect GitHub. Several hosts are joined with `or`.
pub fn how_to_connect() -> String {
    all_adapters()
        .iter()
        .filter(|forge| forge.name() != LOCAL.name())
        .map(|forge| {
            format!(
                "`trackers: {}` to connect {}",
                forge.name(),
                forge.shown_name()
            )
        })
        .collect::<Vec<_>>()
        .join(" or ")
}

/// The adapter with this name. A name that is not known is refused with the names that are.
pub fn find(name: &str) -> Result<&'static dyn Forge, String> {
    all_adapters()
        .into_iter()
        .find(|forge| forge.name() == name)
        .ok_or_else(|| {
            format!(
                "'{name}' is not a host that devflow knows; the hosts are: {}.",
                names().join(", ")
            )
        })
}

/// The adapter of a project: the first tracker that its configuration names, and the local
/// adapter when it names none.
pub fn of(trackers: &[Tracker]) -> &'static dyn Forge {
    match trackers.first() {
        Some(Tracker::Github) => &GitHub,
        None => LOCAL,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::forge::OPERATIONS;

    #[test]
    fn e22_t01_c3_the_tracker_of_the_config_names_the_adapter_and_none_names_local() {
        assert_eq!(of(&[Tracker::Github]).name(), "github");
        assert_eq!(of(&[]).name(), "local");
        assert_eq!(find("github").map(|forge| forge.name()), Ok("github"));
        assert_eq!(find("local").map(|forge| forge.name()), Ok("local"));
    }

    #[test]
    fn e22_t01_c3_a_name_that_is_not_in_the_registry_is_refused_with_the_names_that_exist() {
        let said = find("gitlab").map(|forge| forge.name()).unwrap_err();
        assert_eq!(
            said,
            "'gitlab' is not a host that devflow knows; the hosts are: github, local."
        );
        assert_eq!(names(), ["github", "local"]);
        assert_eq!(all().len(), 2);
    }

    #[test]
    fn e22_t04_c2_what_is_pending_waits_for_the_host_of_the_project_or_the_first_host() {
        assert_eq!(pending_host(of(&[Tracker::Github])), "GitHub");
        assert_eq!(pending_host(of(&[])), "GitHub");
        assert_eq!(named_host(of(&[])).name(), "github");
        assert_eq!(named_host(of(&[Tracker::Github])).name(), "github");
    }

    #[test]
    fn e22_t06_c1_the_rules_of_the_steps_name_no_program_of_a_host() {
        let steps = include_str!("../core/steps.rs");
        let code = steps.split("#[cfg(test)]").next().unwrap_or_default();
        for program in programs().iter().map(|host| host.program()) {
            for (number, line) in code.lines().enumerate() {
                let words = line.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'));
                assert!(
                    !words.clone().any(|word| word == program),
                    "core/steps.rs:{}: names the program {program}: {line}",
                    number + 1
                );
            }
        }
    }

    #[test]
    fn e22_t05_c1_sync_release_fix_init_and_the_hook_call_no_function_of_a_host() {
        let files = [
            ("sync.rs", include_str!("../cli/sync.rs")),
            ("sync/push.rs", include_str!("../cli/sync/push.rs")),
            ("release/ship.rs", include_str!("../cli/release/ship.rs")),
            (
                "release/finished.rs",
                include_str!("../cli/release/finished.rs"),
            ),
            ("fix/ship.rs", include_str!("../cli/fix/ship.rs")),
            ("fix/finish.rs", include_str!("../cli/fix/finish.rs")),
            ("init/survey.rs", include_str!("../cli/init/survey.rs")),
            (
                "hook/pre_tool_use.rs",
                include_str!("../cli/hook/pre_tool_use.rs"),
            ),
            ("core/sync.rs", include_str!("../core/sync.rs")),
        ];
        for (file, text) in files {
            let code = text.split("#[cfg(test)]").next().unwrap_or_default();
            for (number, line) in code.lines().enumerate() {
                assert!(
                    !line.to_lowercase().contains("github"),
                    "{file}:{}: names a host: {line}",
                    number + 1
                );
            }
        }
    }

    #[test]
    fn e28_t06_c4_base_and_head_come_by_one_operation_in_the_contract_the_adapters_and_the_document()
     {
        // One operation gives both ends; the old one that gave the base alone is gone.
        assert!(OPERATIONS.contains(&"pull_request_ends"));
        assert!(!OPERATIONS.contains(&"pull_request_base"));
        assert!(include_str!("github.rs").contains("pub fn pull_request_ends("));
        assert!(!include_str!("github.rs").contains("pull_request_base"));
        assert!(include_str!("local.rs").contains("fn pull_request_ends("));
        assert!(include_str!("../../docs/forge-adapters.md").contains("`pull_request_ends`"));
        assert!(!include_str!("../../docs/forge-adapters.md").contains("pull_request_base"));
        // The contract names no host.
        let contract = include_str!("../core/forge.rs");
        let (code, _) = contract
            .split_once("#[cfg(test)]")
            .unwrap_or((contract, ""));
        assert!(!code.to_lowercase().contains("github"));
    }

    #[test]
    fn e22_t01_c2_every_public_function_of_the_github_adapter_maps_to_one_operation() {
        // The functions of the file that the core can reach, and the operation of each.
        let mapped = [
            ("create_issue", "create_issue"),
            ("close_issue", "close_issue"),
            ("close_issue_not_planned", "close_issue_not_planned"),
            ("issue_state", "issue_state"),
            ("pull_request", "find_pull_request"),
            ("pull_request_into", "find_pull_request"),
            ("create_pull_request", "create_pull_request"),
            ("squash_pull_request", "squash_pull_request"),
            ("merge_pull_request", "merge_pull_request"),
            ("pull_state", "pull_state"),
            ("pull_request_ends", "pull_request_ends"),
            ("create_release", "create_release"),
            ("add_release_files", "add_release_files"),
            ("start_run", "start_run"),
            ("wait_for_run", "wait_for_run"),
            ("release_files", "release_files"),
        ];
        let source = include_str!("github.rs");
        let public: Vec<&str> = source
            .lines()
            .filter_map(|line| line.strip_prefix("pub fn "))
            .filter_map(|rest| rest.split('(').next())
            .collect();
        for name in &public {
            assert!(
                mapped.iter().any(|(function, _)| function == name),
                "`{name}` of github.rs maps to no operation of the contract"
            );
        }
        for (function, operation) in mapped {
            assert!(
                public.contains(&function),
                "{function} is gone from github.rs"
            );
            assert!(
                OPERATIONS.contains(&operation),
                "{operation} is no operation"
            );
        }
        // Every operation of the contract is the answer of some function.
        // `connection` is the method of `Forge` itself, no function of the file.
        for operation in OPERATIONS
            .iter()
            .filter(|operation| **operation != "connection")
        {
            assert!(
                mapped.iter().any(|(_, mapped)| mapped == operation),
                "{operation} has no function in github.rs"
            );
        }
    }
}
