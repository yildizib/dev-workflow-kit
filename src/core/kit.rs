//! The files that make a repository a devflow project.

use crate::formats::block::{self, Place};

/// The git hooks that devflow answers.
pub const HOOKS: [&str; 3] = ["pre-commit", "commit-msg", "pre-push"];

/// The script they all call. It lies in the git folder (decision record 0008).
pub const HOOK: &str = include_str!("kit/hook.sh");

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
/// `guides` are the guide files of the tools, which their adapters name.
pub fn files(guides: &[&'static str]) -> Vec<&'static str> {
    let mut all = vec![VERSION, IGNORE, GUIDE];
    all.extend(guides);
    all
}

/// The three permanent branches of every project.
pub const BRANCHES: [&str; 3] = ["main", "develop", "gh-pages"];

/// The one of them that holds only published pages. It shares nothing with the code.
pub const PAGES: &str = "gh-pages";

/// The branch the work starts from.
pub const WORK: &str = "develop";

/// The branch that holds the released versions.
pub const MAIN: &str = "main";

/// The start of the name of every branch that changes the kit of a project.
pub const BRANCH_PREFIX: &str = "kit/";

/// The branch on which devflow enters a project that has commits already.
pub const INSTALL: &str = "kit/devflow-install";

/// The branch on which `devflow migrate all --apply` moves the files of an older layout.
pub const LAYOUT: &str = "docs/devflow-layout";

/// The branch on which `devflow migrate kit` renews the kit of a project.
pub const MIGRATE: &str = "kit/devflow-update";

/// What is built, for whom, and what is out.
pub const PRODUCT: &str = "docs/product.md";

/// Holds a file for every topic that was thought through.
pub const BRAINSTORMS: &str = "docs/brainstorm";

/// The plan of a project.
pub const PLAN: &str = "docs/plan/plan.md";

/// Holds a folder for every epic that was started, for example `E03-payment`.
pub const EPICS: &str = "docs/plan";

/// Known shortcuts, one line for each.
pub const DEBTS: &str = "docs/plan/debts.md";

/// The rules for the code of a project, written from its decision records.
pub const STANDARDS: &str = "docs/coding-standards.md";

/// The folder of the decision records.
pub const DECISIONS: &str = "docs/architecture/adr";

const IGNORE: &str = ".gitignore";
/// The line with which the guide of a tool names the main guide.
const IMPORT: &str = "@AGENTS.md";

/// The block of `.gitignore` as devflow writes it: its own lines, then the files of one machine
/// that the tools name (`ignored`, from the adapters), then the groups of the languages.
pub fn gitignore(ignored: &[&str]) -> String {
    let kit = include_str!("kit/gitignore");
    if ignored.is_empty() {
        return kit.to_owned();
    }
    let (own, languages) = kit.split_once("\n\n").unwrap_or((kit, ""));
    let tools: String = ignored.iter().map(|file| format!("{file}\n")).collect();
    format!("{own}\n\n# Agent tools: the files of one machine\n{tools}\n{languages}")
}

/// A file as `devflow init` writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// From the root of the repository.
    pub path: &'static str,
    pub text: String,
}

/// The configuration of a new project. `host` is its host, by the name that `trackers:` takes.
fn configuration(host: Option<&str>) -> String {
    let text = include_str!("kit/config.yml");
    match host {
        Some(host) => text.replace("\ntrackers:\n", &format!("\ntrackers: {host}\n")),
        None => text.to_owned(),
    }
}

/// Everything that is written into a new project, besides the files of its host.
pub fn new_project(guides: &[&'static str], ignored: &[&str], host: Option<&str>) -> Vec<File> {
    let guide = format!(
        "# Agent guide\n\n{}\n## Project\n\nNot written yet: the agent fills this in when the plan is made.\n",
        include_str!("kit/agents.md")
    );
    let file = |path, text: &str| File {
        path,
        text: text.to_owned(),
    };
    let mut all = vec![
        file(CONFIG, &configuration(host)),
        file(VERSION, concat!(env!("CARGO_PKG_VERSION"), "\n")),
        file(IGNORE, &gitignore(ignored)),
        file(GUIDE, &guide),
    ];
    all.extend(guides.iter().map(|path| file(path, &format!("{IMPORT}\n"))));
    // git keeps no empty folder.
    all.extend([
        file("docs/brainstorm/.gitkeep", ""),
        file("docs/architecture/adr/.gitkeep", ""),
        file("docs/plan/.gitkeep", ""),
    ]);
    all
}

/// The lines with which a shell script in the hooks of git calls devflow and stops when
/// devflow stops.
pub fn call(name: &str) -> String {
    let script = SCRIPT;
    if name != "pre-push" {
        return format!("{script} {name} \"$@\" || exit\n");
    }
    // git writes to this hook what is pushed. The lines after ours can read it too.
    format!(
        "pushed=$(cat)\n\
         printf '%s\\n' \"$pushed\" | {script} {name} \"$@\" || exit\n\
         exec <<END\n\
         $pushed\n\
         END\n"
    )
}

/// The path is found again each time, so that a project can be moved.
const SCRIPT: &str = r#""$(git rev-parse --path-format=absolute --git-common-dir)/devflow/hook""#;

/// The hook as devflow writes it.
pub fn hook(name: &str) -> String {
    format!(
        "#!/bin/sh\n# Written by devflow. Lines of your own can follow.\n{}",
        call(name)
    )
}

/// Whether the text of a hook calls devflow, wherever its other lines come from.
pub fn calls_devflow(text: &str, name: &str) -> bool {
    let call = format!("/devflow/hook\" {name} ");
    text.lines()
        .any(|line| !line.trim_start().starts_with('#') && line.contains(&call))
}

/// The text of a file that the project shares with devflow, with the part of devflow in it.
/// `None` for a file that belongs to one of them alone; `Err` is the line of a broken marker.
pub fn with_devflow(
    path: &str,
    text: &str,
    guides: &[&str],
    ignored: &[&str],
) -> Option<Result<String, usize>> {
    match path {
        // The last matching rule wins, so the rules of the project come after ours.
        IGNORE => Some(block::put(text, &gitignore(ignored), Place::Top)),
        GUIDE => Some(block::put(
            text,
            include_str!("kit/agents.md"),
            Place::Bottom,
        )),
        _ if guides.contains(&path) => Some(Ok(block::add_line(text, IMPORT))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::config::{self, Check, Config};

    #[test]
    fn a_new_project_gets_every_file_of_the_kit() {
        let guides = ["TOOL.md"];
        let written = new_project(&guides, &[], None);
        for file in files(&guides) {
            assert!(written.iter().any(|new| new.path == file), "{file}");
        }
    }

    #[test]
    fn e03_t07_c3_a_hook_that_calls_devflow_is_recognized() {
        for name in HOOKS {
            assert!(calls_devflow(&hook(name), name));
            assert!(!calls_devflow(&hook(name), "post-merge"));
            let off = call(name).replace('\n', "\n# ");
            assert!(!calls_devflow(&format!("# {off}"), name), "{off}");
        }
        assert!(!calls_devflow("#!/bin/sh\nnpm test\n", "pre-commit"));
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

    #[test]
    fn e27_t03_c5_the_new_configuration_has_the_list_run_empty_with_its_comment() {
        let text = include_str!("kit/config.yml");
        let (before, after) = text.split_once("\nrun:\n").unwrap();
        let comment: Vec<&str> = before
            .lines()
            .rev()
            .take_while(|line| line.starts_with('#'))
            .collect();
        let comment = comment.join(" ");
        assert!(comment.contains("without a question"), "{comment}");
        assert!(comment.contains("Only the developer changes"), "{comment}");
        let found = config::read(CONFIG, text).unwrap();
        assert_eq!(found.run, Vec::<String>::new());
        assert!(after.starts_with("\nvalues:"), "{after}");
    }
}
