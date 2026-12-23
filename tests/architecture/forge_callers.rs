//! The commands reach a host only through the contract of `core::forge` (decision record 0010):
//! they take its adapter from the registry and call no function of the adapter of a host.
use std::fs;
use std::io;
use std::path::Path;

/// The commands that have been moved to the contract so far. A command that is moved is added
/// here; the last task of the epic widens this to the whole of `src/cli` and `src/core`.
const MOVED: [&str; 5] = [
    "src/cli/task/finish.rs",
    "src/cli/task/issue.rs",
    "src/cli/epic/close.rs",
    "src/cli/epic/issue.rs",
    "src/cli/epic/cancel.rs",
];

#[test]
fn e22_t04_c1_the_commands_of_tasks_and_epics_call_no_function_of_a_host() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for file in MOVED {
        let text = fs::read_to_string(root.join(file))?;
        for (number, line) in text.lines().enumerate() {
            let lower = line.to_lowercase();
            assert!(
                !lower.contains("github"),
                "{file}:{}: names a host: {line}",
                number + 1
            );
            assert!(
                !line.contains("adapters::github") && !line.contains("github::"),
                "{file}:{}: calls the adapter of a host: {line}",
                number + 1
            );
        }
        assert!(
            text.contains("forges::"),
            "{file} does not take its adapter from the registry"
        );
    }
    Ok(())
}

/// The commands of the sync, the releases and the fixes, and the hook and the survey that ask
/// the host something, with the words of `core::sync`.
const MOVED_BY_T05: [&str; 9] = [
    "src/cli/sync.rs",
    "src/cli/sync/push.rs",
    "src/cli/release/ship.rs",
    "src/cli/release/finished.rs",
    "src/cli/fix/ship.rs",
    "src/cli/fix/finish.rs",
    "src/cli/init/survey.rs",
    "src/cli/hook/pre_tool_use.rs",
    "src/core/sync.rs",
];

#[test]
fn e22_t05_c1_sync_release_fix_init_and_the_hook_call_no_function_of_a_host() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for file in MOVED_BY_T05 {
        let text = fs::read_to_string(root.join(file))?;
        let code = text.split("#[cfg(test)]").next().unwrap_or_default();
        for (number, line) in code.lines().enumerate() {
            assert!(
                !line.to_lowercase().contains("github"),
                "{file}:{}: names a host: {line}",
                number + 1
            );
        }
    }
    Ok(())
}
