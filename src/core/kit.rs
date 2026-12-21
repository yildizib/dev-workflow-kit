//! The files that make a repository a devflow project.

use crate::formats::block::{self, Place};

/// The folder of the git hooks, from the root of the repository.
pub const HOOKS: &str = ".devflow/hooks";

/// From the root of the repository.
pub const CONFIG: &str = ".devflow/config.yml";

/// The secret findings that the developer has released. It is there after the first one.
pub const ALLOWED: &str = ".devflow/allowed-secrets";

/// Names the version of devflow that the project runs.
pub const VERSION: &str = ".devflow/version";

/// The guide every agent reads first. It holds references that must lead somewhere.
pub const GUIDE: &str = "AGENTS.md";

/// The one file the guide may name before it exists: it is written at the first stop.
pub const SESSION: &str = "docs/session.md";

/// Every file of the kit except the configuration, without which nothing can be checked.
pub const FILES: [&str; 7] = [
    VERSION,
    ".devflow/hooks/pre-commit",
    ".devflow/hooks/commit-msg",
    ".devflow/hooks/pre-push",
    IGNORE,
    GUIDE,
    CLAUDE,
];

/// The three permanent branches of every project.
pub const BRANCHES: [&str; 3] = ["main", "develop", "gh-pages"];

/// The one of them that holds only published pages. It shares nothing with the code.
pub const PAGES: &str = "gh-pages";

/// The branch the work starts from.
pub const WORK: &str = "develop";

/// The branch on which devflow enters a project that has commits already.
pub const INSTALL: &str = "kit/devflow-install";

/// The plan of a project.
pub const PLAN: &str = "docs/plan/plan.md";

const IGNORE: &str = ".gitignore";
/// The guide of Claude Code; it only names the other one.
pub const CLAUDE: &str = "CLAUDE.md";
const IMPORT: &str = "@AGENTS.md";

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
        file(VERSION, concat!(env!("CARGO_PKG_VERSION"), "\n")),
        hook(".devflow/hooks/pre-commit"),
        hook(".devflow/hooks/commit-msg"),
        hook(".devflow/hooks/pre-push"),
        file(IGNORE, include_str!("kit/gitignore")),
        file(GUIDE, &guide),
        file(CLAUDE, &format!("{IMPORT}\n")),
        // git keeps no empty folder.
        file("docs/brainstorm/.gitkeep", ""),
        file("docs/architecture/adr/.gitkeep", ""),
        file("docs/plan/.gitkeep", ""),
    ]
}

/// The text of a file that the project shares with devflow, with the part of devflow in it.
/// `None` for a file that belongs to one of them alone; `Err` is the line of a broken marker.
pub fn with_devflow(path: &str, text: &str) -> Option<Result<String, usize>> {
    match path {
        // The last matching rule wins, so the rules of the project come after ours.
        IGNORE => Some(block::put(text, include_str!("kit/gitignore"), Place::Top)),
        GUIDE => Some(block::put(
            text,
            include_str!("kit/agents.md"),
            Place::Bottom,
        )),
        CLAUDE => Some(Ok(block::add_line(text, IMPORT))),
        _ => None,
    }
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
