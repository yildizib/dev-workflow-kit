//! Whether the agent started this command (decision record 0007).

use super::{agents, terminal};

/// Whether the mark of a tool of the agent is on this command: the union over every adapter.
pub fn is_running() -> bool {
    agents::is_marked()
}

/// Whether the developer is at the command: the steps that only the developer may run need it.
pub fn developer_is_here() -> bool {
    crate::core::adapter::developer_is_here(is_running(), terminal::is_interactive())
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
