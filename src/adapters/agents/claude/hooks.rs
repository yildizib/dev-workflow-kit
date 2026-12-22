//! The hooks of devflow in `.claude/settings.json` of a project: what Claude Code calls its events
//! and where its program lies. The file is read and written by `json_hooks`.

use crate::adapters::agents::json_hooks::{self, Spec};

/// The event of Claude Code, the tools it is about (all when none), and the hook of devflow.
pub const EVENTS: [(&str, Option<&str>, &str); 5] = [
    ("PreToolUse", None, "pre-tool-use"),
    ("PostToolUse", Some("Bash"), "post-tool-use"),
    ("Stop", None, "stop"),
    ("SessionStart", None, "session-start"),
    ("SessionEnd", None, "session-end"),
];

/// Where the program of the project lies, seen from the folder that Claude Code names.
const SPEC: Spec = Spec {
    events: &EVENTS,
    program: "\"$CLAUDE_PROJECT_DIR\"/.devflow/bin/devflow hook ",
    suffix: "",
};

/// The oldest Claude Code that gives the hook the model of the agent (decision record 0007).
pub const OLDEST: [u32; 3] = [2, 1, 345];

/// The file with the hooks of devflow, as they should be. A second run gives the same text.
pub fn install(file: Option<&str>) -> Result<String, String> {
    json_hooks::install(&SPEC, file)
}

/// The file without the hooks of devflow; what is left of them in the file stays.
pub fn remove(file: &str) -> Result<String, String> {
    json_hooks::remove(&SPEC, file)
}

/// The events whose hook of devflow is missing or not as it should be.
pub fn missing(file: Option<&str>) -> Result<Vec<&'static str>, String> {
    json_hooks::missing(&SPEC, file)
}

/// The version in the output of `claude --version`, such as `2.1.352 (Claude Code)`.
pub fn version_of(said: &str) -> Option<[u32; 3]> {
    let word = said.split_whitespace().next()?;
    let mut parts = word.split('.').map(|part| part.parse::<u32>());
    let found = [
        parts.next()?.ok()?,
        parts.next()?.ok()?,
        parts.next()?.ok()?,
    ];
    parts.next().is_none().then_some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e07_t07_c2_the_version_of_claude_code_is_read_from_its_answer() {
        assert_eq!(version_of("2.1.352 (Claude Code)\n"), Some([2, 1, 352]));
        assert_eq!(version_of("2.1.345"), Some([2, 1, 345]));
        assert!(version_of("2.1.344").is_some_and(|found| found < OLDEST));
        assert!(version_of("2.2.0").is_some_and(|found| found >= OLDEST));
        for bad in ["", "claude", "2.1", "2.1.x", "1.2.3.4"] {
            assert_eq!(version_of(bad), None, "{bad}");
        }
    }
}
