//! Whether the agent started this command (decision record 0007).

/// Claude Code sets it for every command it starts, also for one typed with `!`.
const MARK: &str = "CLAUDE_CODE_CHILD_SESSION";

pub fn is_running() -> bool {
    std::env::var_os(MARK).is_some_and(|value| !value.is_empty())
}

/// The answer of `claude --version`, when Claude Code is installed.
pub fn claude_version() -> Option<String> {
    let output = std::process::Command::new("claude")
        .arg("--version")
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    let said = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (output.status.success() && !said.is_empty()).then_some(said)
}
