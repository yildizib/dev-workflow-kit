//! What the configuration says about every check.

use std::path::Path;

use super::coverage;
use super::kit::GUIDE;
use crate::formats::config::{Check, Config, Stage};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting<'a> {
    Command(&'a str),
    /// The check is named, but its command has still to be filled in.
    Empty,
    /// The command is there, but it does nothing (see `does_nothing`), so it counts as no command.
    Nothing(&'a str),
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

/// The first stage of a check when the configuration does not move it. The quick checks run for
/// every commit, the ones of a task at its end, and the slow ones for the whole epic.
fn default_stage(check: Check) -> Stage {
    use Check::{Architecture, Build, Compile, Format, Lint, Tests, UnusedImports};
    match check {
        Format | Lint | UnusedImports | Compile => Stage::Commit,
        Build | Tests | Architecture => Stage::Task,
        _ => Stage::Epic,
    }
}

/// The first stage in which a check runs.
pub fn first_stage(config: &Config, check: Check) -> Stage {
    config
        .when
        .get(&check)
        .copied()
        .unwrap_or_else(|| default_stage(check))
}

/// Whether a check runs in a stage: in its first one and in every later one.
pub fn runs_in(config: &Config, stage: Stage, check: Check) -> bool {
    first_stage(config, check) <= stage
}

/// The command of a check as it runs. Only the command of `coverage` has places to fill in: the
/// threshold of the configuration and the files that the work changed.
pub fn command(config: &Config, check: Check, command: &str) -> String {
    match check {
        Check::Coverage => coverage::command(command, config.values.coverage_threshold),
        _ => command.to_owned(),
    }
}

/// Whether the lines that a check writes can prove a criterion.
pub fn proves(check: Check) -> bool {
    use Check::{EndToEnd, Functional, Screen, Tests};
    matches!(check, Tests | Functional | Screen | EndToEnd)
}

/// Whether a file, seen from the root of the repository, counts for the fingerprint
/// (decision record 0005). The others are documents, which no check command looks at.
/// `guides` are the guide files of the tools.
pub fn is_code(file: &Path, guides: &[&str]) -> bool {
    !file.starts_with("docs")
        && file != Path::new(GUIDE)
        && !guides.iter().any(|name| file == Path::new(name))
}

/// Whether a file, seen from the root of the repository, is code of the project itself. Not so
/// are the documents, the pages that every repository has, and the files whose name or folder
/// starts with a dot, which are settings of devflow, of the agent tools and of the host.
pub fn is_code_of_project(file: &Path, guides: &[&str]) -> bool {
    let first = file.iter().next().unwrap_or_default().to_string_lossy();
    let is_page = file.components().count() == 1
        && ["README", "LICENSE", "CHANGELOG"]
            .iter()
            .any(|page| first.split('.').next() == Some(page));
    is_code(file, guides) && !first.starts_with('.') && !is_page
}

/// What a check says whose command does nothing. It names the way out.
pub const NOTHING: &str = "the command `{command}` does nothing, so it counts as no command; name a real \
    one, or give the reason under 'not_applicable'";

/// Whether a command does nothing, so that a check with it would be green and prove nothing: the
/// whole command is `true`, `:`, `exit` or `exit 0`, or it is one `echo` or `printf`. A command that
/// chains, pipes, redirects or substitutes something is a real one, whatever it starts with.
pub fn does_nothing(command: &str) -> bool {
    let command = command.trim();
    if matches!(command, "true" | ":" | "exit" | "exit 0") {
        return true;
    }
    let first = command.split_whitespace().next().unwrap_or_default();
    matches!(first, "echo" | "printf")
        && !command.contains([';', '&', '|', '>', '<', '$', '`', '(', ')', '\n', '\\'])
}

fn setting(config: &Config, check: Check) -> Setting<'_> {
    if let Some(reason) = config.not_applicable.get(&check) {
        return Setting::NotApplicable(reason);
    }
    match config.commands.get(&check).map(String::as_str) {
        None => Setting::Missing,
        Some("") => Setting::Empty,
        Some(command) if does_nothing(command) => Setting::Nothing(command),
        Some(command) => Setting::Command(command),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::config;

    fn with_when(text: &str) -> Config {
        config::read("config.yml", text).unwrap()
    }

    #[test]
    fn e27_t05_c4_only_the_command_of_coverage_gets_the_threshold_and_the_files() {
        let config = with_when("values:\n  coverage_threshold: 90\n");
        let line = "run {threshold} {changed_files}";
        assert_eq!(command(&config, Check::Coverage, line), "run 90 \"$@\"");
        for check in Check::ALL.into_iter().filter(|c| *c != Check::Coverage) {
            assert_eq!(command(&config, check, line), line);
        }
    }

    #[test]
    fn e27_t02_c1_a_check_runs_in_its_first_stage_and_in_every_later_one() {
        let config = with_when("when:\n  lint: epic\n  functional: task\n  coverage: commit\n");
        let runs = |stage| {
            Check::ALL
                .into_iter()
                .filter(|check| runs_in(&config, stage, *check))
                .collect::<Vec<_>>()
        };
        assert!(!runs(Stage::Commit).contains(&Check::Lint));
        assert!(!runs(Stage::Task).contains(&Check::Lint));
        assert!(runs(Stage::Epic).contains(&Check::Lint));
        assert!(!runs(Stage::Commit).contains(&Check::Functional));
        assert!(runs(Stage::Task).contains(&Check::Functional));
        assert!(runs(Stage::Epic).contains(&Check::Functional));
        assert!(runs(Stage::Commit).contains(&Check::Coverage));
    }

    #[test]
    fn e27_t02_c1_a_check_that_is_not_named_keeps_its_default() {
        let config = with_when("when:\n  lint: epic\n");
        let of = |stage| {
            Check::ALL
                .into_iter()
                .filter(|check| runs_in(&config, stage, *check))
                .map(Check::name)
                .collect::<Vec<_>>()
        };
        assert_eq!(of(Stage::Commit), ["format", "unused_imports", "compile"]);
        assert_eq!(
            of(Stage::Task),
            [
                "format",
                "unused_imports",
                "compile",
                "build",
                "tests",
                "architecture"
            ]
        );
        assert_eq!(of(Stage::Epic).len(), Check::ALL.len());
    }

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
    fn e26_t02_c4_settings_and_pages_are_no_code_of_the_project() {
        for (file, expected) in [
            ("docs/plan/plan.md", false),
            ("AGENTS.md", false),
            (".devflow/config.yml", false),
            (".github/workflows/release.yml", false),
            (".gitignore", false),
            ("README.md", false),
            ("LICENSE", false),
            ("README/a.js", true),
            ("package.json", true),
            ("src/.hidden/a.js", true),
            ("index.js", true),
        ] {
            assert_eq!(is_code_of_project(Path::new(file), &[]), expected, "{file}");
        }
    }

    #[test]
    fn e28_t08_c1_the_forms_that_do_nothing_are_found() {
        for command in [
            "true",
            " true ",
            ":",
            "exit",
            "exit 0",
            "echo",
            "echo ok",
            "printf ok",
            "printf '%s' x",
        ] {
            assert!(does_nothing(command), "{command}");
        }
    }

    #[test]
    fn e28_t08_c2_a_command_that_only_starts_with_these_words_is_a_command() {
        for command in [
            "true && cargo test",
            "echo x | sh x.sh",
            "echo x; cargo test",
            "echo $(cargo test)",
            "echo x > out",
            "exit 1",
            "exit 0 || cargo test",
            "trueish",
            "echoes x",
            "cargo test",
            "",
            "echo x\ncargo test",
        ] {
            assert!(!does_nothing(command), "{command}");
        }
    }

    #[test]
    fn e28_t08_c1_a_command_that_does_nothing_is_a_setting_of_its_own() {
        let config =
            with_when("checks:\n  lint: true\n  build: echo ok\n  tests: true && cargo test\n");
        assert_eq!(setting(&config, Check::Lint), Setting::Nothing("true"));
        assert_eq!(setting(&config, Check::Build), Setting::Nothing("echo ok"));
        assert_eq!(
            setting(&config, Check::Tests),
            Setting::Command("true && cargo test")
        );
    }

    #[test]
    fn e28_t08_c4_an_empty_a_missing_and_a_not_applicable_check_stay_as_they_were() {
        let config =
            with_when("checks:\n  lint:\n  build: true\nnot_applicable:\n  screen: none\n");
        assert_eq!(setting(&config, Check::Lint), Setting::Empty);
        assert_eq!(setting(&config, Check::Tests), Setting::Missing);
        assert_eq!(
            setting(&config, Check::Screen),
            Setting::NotApplicable("none")
        );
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
