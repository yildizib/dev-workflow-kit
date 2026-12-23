//! What `devflow migrate all` finds in a project that is under way, from the names of its files.

/// What the survey of the files of a project found.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Survey {
    /// Files and folders that look like a plan or an old list of work.
    pub plan_files: Vec<String>,
    /// Parts of an earlier kit; they stay where they are.
    pub old_kit: Vec<String>,
    /// Folders of an older layout and the folder they go to.
    pub moves: Vec<Move>,
}

/// A folder that is moved as a whole, with the files that already stand in its new place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    pub from: &'static str,
    pub to: &'static str,
    /// The files that would go, from the root.
    pub files: Vec<String>,
    /// The files whose new place is taken.
    pub clashes: Vec<String>,
}

/// The folders of an older layout and where they go in the current one.
const MOVES: [(&str, &str); 2] = [("plan/", "docs/plan/"), ("logs/", "docs/logs/")];

/// The parts of the kit that came before devflow: files, and folders with a closing slash.
const OLD_KIT: [&str; 9] = [
    ".devflow/qa.conf",
    ".devflow/workflow/",
    ".devflow/templates/",
    ".devflow/qa/",
    ".devflow/security/",
    ".devflow/scripts/",
    "docs/project-profile.md",
    "docs/logs/",
    ".github/ISSUE_TEMPLATE/task.md",
];

/// Names that a list of work has, in a folder of the project that holds documents.
const PLAN_NAMES: [&str; 5] = ["plan.md", "roadmap.md", "todo.md", "backlog.md", "epic.md"];

fn is_plan_file(path: &str) -> bool {
    if path.starts_with("plan/") || path.starts_with("docs/plan/epics/") {
        return true;
    }
    let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
    let in_documents = folder.is_empty() || folder == "docs" || folder == "docs/plan";
    in_documents && PLAN_NAMES.contains(&name.to_lowercase().as_str())
}

/// Surveys the files of a project, given from its root.
pub fn survey(files: &[String]) -> Survey {
    let mut found = Survey::default();
    for file in files {
        if is_plan_file(file) {
            found.plan_files.push(file.clone());
        }
    }
    for part in OLD_KIT {
        let there = files
            .iter()
            .any(|file| file == part || part.ends_with('/') && file.starts_with(part));
        if there {
            found.old_kit.push(part.to_owned());
        }
    }
    for (from, to) in MOVES {
        let moved: Vec<String> = files
            .iter()
            .filter(|file| file.starts_with(from))
            .cloned()
            .collect();
        if moved.is_empty() {
            continue;
        }
        let clashes = moved
            .iter()
            .filter(|file| files.contains(&format!("{to}{}", &file[from.len()..])))
            .cloned()
            .collect();
        found.moves.push(Move {
            from,
            to,
            files: moved,
            clashes,
        });
    }
    found.plan_files.sort();
    found
}

/// Whether devflow itself uses the name of a branch. Others are listed as obstacles.
pub fn is_known_branch(name: &str) -> bool {
    let permanent = ["main", "master", "develop", "gh-pages", "HEAD"];
    let prefixes = [
        "epic/E",
        "feature/E",
        "hotfix/E",
        "release/",
        "docs/",
        "pages/",
        "kit/",
    ];
    permanent.contains(&name) || prefixes.iter().any(|prefix| name.starts_with(prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn e10_t03_c1_a_survey_finds_plans_old_kit_parts_and_the_folders_of_an_older_layout() {
        let found = survey(&files(&[
            "src/main.rs",
            "PLAN.md",
            "docs/ROADMAP.md",
            "docs/plan/epics/E01-card/epic.md",
            "plan/epics/E02-pay/epic.md",
            "logs/qa/run.md",
            ".devflow/qa.conf",
            ".devflow/workflow/git-workflow.md",
            "docs/logs/old.md",
        ]));
        assert_eq!(
            found.plan_files,
            [
                "PLAN.md",
                "docs/ROADMAP.md",
                "docs/plan/epics/E01-card/epic.md",
                "plan/epics/E02-pay/epic.md"
            ]
        );
        assert_eq!(
            found.old_kit,
            [".devflow/qa.conf", ".devflow/workflow/", "docs/logs/"]
        );
        assert_eq!(found.moves.len(), 2);
        assert_eq!(found.moves[0].to, "docs/plan/");
        assert_eq!(found.moves[0].files, ["plan/epics/E02-pay/epic.md"]);
        assert!(found.moves[0].clashes.is_empty());
    }

    #[test]
    fn e10_t03_c1_a_file_whose_new_place_is_taken_is_a_clash() {
        let found = survey(&files(&["logs/qa/run.md", "docs/logs/qa/run.md"]));
        assert_eq!(found.moves[0].clashes, ["logs/qa/run.md"]);
    }

    #[test]
    fn e10_t03_c1_the_branches_that_devflow_uses_are_known() {
        for name in [
            "main",
            "develop",
            "epic/E03-pay",
            "feature/E03-T01-card",
            "kit/x",
            "docs/idea",
        ] {
            assert!(is_known_branch(name), "{name}");
        }
        for name in ["feature/12/migrate-plan", "fix-login", "feature/card"] {
            assert!(!is_known_branch(name), "{name}");
        }
    }
}
