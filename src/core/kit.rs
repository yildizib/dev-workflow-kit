//! The files that make a repository a devflow project.

/// The folder of the git hooks, from the root of the repository.
pub const HOOKS: &str = ".devflow/hooks";

/// The guide every agent reads first. It holds references that must lead somewhere.
pub const GUIDE: &str = "AGENTS.md";

/// The one file the guide may name before it exists: it is written at the first stop.
pub const SESSION: &str = "docs/session.md";

/// Every file of the kit except the configuration, without which nothing can be checked.
pub const FILES: [&str; 7] = [
    ".devflow/version",
    ".devflow/hooks/pre-commit",
    ".devflow/hooks/commit-msg",
    ".devflow/hooks/pre-push",
    ".gitignore",
    GUIDE,
    "CLAUDE.md",
];
