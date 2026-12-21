//! Whether the agent started this command (decision record 0007).

/// Claude Code sets it for every command it starts, also for one typed with `!`.
const MARK: &str = "CLAUDE_CODE_CHILD_SESSION";

pub fn is_running() -> bool {
    std::env::var_os(MARK).is_some_and(|value| !value.is_empty())
}
