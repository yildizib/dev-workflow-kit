//! What the configuration says about every check.

use std::path::Path;

use super::kit::GUIDE;
use crate::formats::config::{Check, Config};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting<'a> {
    Command(&'a str),
    /// The check is named, but its command has still to be filled in.
    Empty,
    /// The configuration does not name the check at all.
    Missing,
    /// With the reason.
    NotApplicable(&'a str),
}

/// Every check, in the order they run in. None is left out.
pub fn settings(config: &Config) -> impl Iterator<Item = (Check, Setting<'_>)> {
    Check::ALL
        .into_iter()
        .map(|check| (check, setting(config, check)))
}

/// Whether a check is quick enough for every commit.
pub fn of_a_commit(check: Check) -> bool {
    use Check::{Compile, Format, Lint, UnusedImports};
    matches!(check, Format | Lint | UnusedImports | Compile)
}

/// Whether a check belongs to a task. The slow ones run for the whole epic.
pub fn of_a_task(check: Check) -> bool {
    use Check::{Architecture, Build, Tests};
    of_a_commit(check) || matches!(check, Build | Tests | Architecture)
}

/// Whether a file, seen from the root of the repository, counts for the fingerprint
/// (decision record 0005). The others are documents, which no check command looks at.
/// `guides` are the guide files of the tools.
pub fn is_code(file: &Path, guides: &[&str]) -> bool {
    !file.starts_with("docs")
        && file != Path::new(GUIDE)
        && !guides.iter().any(|name| file == Path::new(name))
}

fn setting(config: &Config, check: Check) -> Setting<'_> {
    if let Some(reason) = config.not_applicable.get(&check) {
        return Setting::NotApplicable(reason);
    }
    match config.commands.get(&check).map(String::as_str) {
        None => Setting::Missing,
        Some("") => Setting::Empty,
        Some(command) => Setting::Command(command),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e03_t03_c3_only_documents_are_no_code() {
        for (file, expected) in [
            ("docs/plan/plan.md", false),
            ("AGENTS.md", false),
            ("TOOL.md", false),
            ("README.md", true),
            ("src/docs/a.rs", true),
            ("docs.rs", true),
            (".devflow/config.yml", true),
        ] {
            assert_eq!(is_code(Path::new(file), &["TOOL.md"]), expected, "{file}");
        }
    }

    #[test]
    fn every_check_has_a_setting() {
        let config = Config {
            commands: [
                (Check::Lint, "run lint".to_owned()),
                (Check::Build, String::new()),
            ]
            .into(),
            not_applicable: [(Check::Screen, "no screens".to_owned())].into(),
            ..Config::default()
        };
        let found: Vec<_> = settings(&config).collect();
        assert_eq!(found.len(), Check::ALL.len());
        for (check, setting) in found {
            let expected = match check {
                Check::Lint => Setting::Command("run lint"),
                Check::Build => Setting::Empty,
                Check::Screen => Setting::NotApplicable("no screens"),
                _ => Setting::Missing,
            };
            assert_eq!(setting, expected, "{}", check.name());
        }
    }
}
