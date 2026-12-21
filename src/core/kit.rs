//! The files that make a repository a devflow project.

/// The folder of the git hooks, from the root of the repository.
pub const HOOKS: &str = ".devflow/hooks";

/// From the root of the repository.
pub const CONFIG: &str = ".devflow/config.yml";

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

/// The three permanent branches of every project.
pub const BRANCHES: [&str; 3] = ["main", "develop", "gh-pages"];

/// The branch the work starts from.
pub const WORK: &str = "develop";

const HOOK: &str = include_str!("kit/hook.sh");

/// A file as `devflow init` writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// From the root of the repository.
    pub path: &'static str,
    pub text: String,
    pub executable: bool,
}

/// Everything that is written into a new project.
pub fn new_project() -> Vec<File> {
    let guide = format!(
        "# Agent guide\n\n{}\n## Project\n\nNot written yet: the agent fills this in when the plan is made.\n",
        include_str!("kit/agents.md")
    );
    let hook = |path| File {
        path,
        text: HOOK.to_owned(),
        executable: true,
    };
    let file = |path, text: &str| File {
        path,
        text: text.to_owned(),
        executable: false,
    };
    vec![
        file(CONFIG, include_str!("kit/config.yml")),
        file(".devflow/version", concat!(env!("CARGO_PKG_VERSION"), "\n")),
        hook(".devflow/hooks/pre-commit"),
        hook(".devflow/hooks/commit-msg"),
        hook(".devflow/hooks/pre-push"),
        file(".gitignore", include_str!("kit/gitignore")),
        file(GUIDE, &guide),
        file("CLAUDE.md", "@AGENTS.md\n"),
        // git keeps no empty folder.
        file("docs/brainstorm/.gitkeep", ""),
        file("docs/architecture/adr/.gitkeep", ""),
        file("docs/plan/.gitkeep", ""),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::config::{self, Check, Config};

    #[test]
    fn a_new_project_gets_every_file_of_the_kit() {
        let written = new_project();
        for file in FILES {
            assert!(written.iter().any(|new| new.path == file), "{file}");
        }
    }

    #[test]
    fn the_new_configuration_names_every_check_and_sets_only_defaults() {
        let found = config::read(CONFIG, include_str!("kit/config.yml")).unwrap();
        let expected = Config {
            commands: Check::ALL.map(|check| (check, String::new())).into(),
            ..Config::default()
        };
        assert_eq!(found, expected);
    }
}
