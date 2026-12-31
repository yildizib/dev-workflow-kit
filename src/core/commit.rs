//! Which commit is allowed on which branch (product document, 5.1 and 6.6).

use std::fmt;
use std::path::{Path, PathBuf};

use super::kit::{ALLOWED, BRANCHES, CONFIG, PAGES, WORK};

/// The only folder a commit on an epic branch may touch.
const PLAN_FOLDER: &str = "docs/plan";

/// What a commit brings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Content<'a> {
    /// The staged files, from the root of the repository.
    Files(&'a [PathBuf]),
    /// A merge; `true` when everything merged is already in `develop`.
    Merge { is_from_work: bool },
}

/// Why a commit does not belong on its branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Misplaced {
    /// A permanent branch.
    Permanent { branch: String, is_merge: bool },
    /// A release branch, and a commit that devflow did not write.
    Release { branch: String },
    /// An epic branch, and files outside of the plan.
    Files { branch: String, files: Vec<PathBuf> },
    /// An epic branch, and a merge of something else than `develop`.
    Merge { branch: String },
    /// A documents branch, and files that are not documents.
    Code { branch: String, files: Vec<PathBuf> },
}

impl fmt::Display for Misplaced {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Permanent { branch, is_merge } => {
                write!(
                    f,
                    "{branch} changes only by a merged pull request, never by a commit. "
                )?;
                if *is_merge {
                    return write!(
                        f,
                        "`git merge --abort` takes the merge back; open a pull request into \
                         {branch} instead."
                    );
                }
                let (work, new) = match branch.as_str() {
                    PAGES => ("Published pages", "pages/<topic>"),
                    WORK => ("Documents and the plan", "docs/<topic>"),
                    _ => ("An urgent fix", "hotfix/<epic ID>-<topic>"),
                };
                write!(
                    f,
                    "{work} go through a branch {new}: `git switch --create '{new}'` takes the \
                     staged files along."
                )?;
                if branch == WORK {
                    write!(f, " Code belongs on the branch of a task.")?;
                }
                Ok(())
            }
            Self::Release { branch } => write!(
                f,
                "{branch} takes no commit of your own: only the commits that `devflow release start` \
                 writes. Fixes come by the pull request of a fix epic; code belongs on a task branch."
            ),
            Self::Files { branch, files } => {
                write!(
                    f,
                    "a commit on {branch} may touch only {PLAN_FOLDER}/, because code comes from \
                     the branches of its tasks. Commit these on a task branch:"
                )?;
                list(f, files)
            }
            Self::Code { branch, files } => {
                write!(
                    f,
                    "{branch} takes documents only: files under docs/, Markdown files and \
                     .gitignore. Code belongs to an epic: move these to the branch of a task:"
                )?;
                list(f, files)
            }
            Self::Merge { branch } => write!(
                f,
                "only {WORK} is merged into {branch} here; a task enters it by a pull request. \
                 `git merge --abort` takes the merge back."
            ),
        }
    }
}

/// One indented line for each file.
pub fn list(f: &mut impl fmt::Write, files: &[PathBuf]) -> fmt::Result {
    files
        .iter()
        .try_for_each(|file| write!(f, "\n  {}", file.display()))
}

/// `None` when the commit may be made on `branch`.
/// `config_open` tells that a documents branch may change the configuration too: the project has no
/// code yet, or the configuration of `develop` cannot be read, so no task could ever set it right.
pub fn misplaced(
    branch: &str,
    content: Content,
    by_devflow: bool,
    config_open: bool,
) -> Option<Misplaced> {
    let is_epic = branch.starts_with("epic/");
    let is_permanent = BRANCHES.contains(&branch);
    let branch = branch.to_owned();
    match content {
        _ if is_permanent => {
            let is_merge = matches!(content, Content::Merge { .. });
            Some(Misplaced::Permanent { branch, is_merge })
        }
        _ if branch.starts_with("release/") => {
            (!by_devflow).then_some(Misplaced::Release { branch })
        }
        _ if branch.starts_with("docs/") => match content {
            Content::Merge { .. } => None,
            Content::Files(files) => {
                let files = not_documents(files, config_open);
                (!files.is_empty()).then_some(Misplaced::Code { branch, files })
            }
        },
        _ if !is_epic => None,
        Content::Merge { is_from_work } => (!is_from_work).then_some(Misplaced::Merge { branch }),
        Content::Files(files) => {
            let outside = files.iter().filter(|file| !is_plan(file));
            let files: Vec<_> = outside.cloned().collect();
            (!files.is_empty()).then_some(Misplaced::Files { branch, files })
        }
    }
}

/// The files that a documents branch does not take.
pub fn not_documents(files: &[PathBuf], config_open: bool) -> Vec<PathBuf> {
    let is_document = |file: &&PathBuf| {
        file.starts_with("docs")
            || file.extension().is_some_and(|ext| ext == "md")
            || file.as_path() == Path::new(".gitignore")
            // The list of released false alarms goes with the document that has one.
            || file.as_path() == Path::new(ALLOWED)
            || (config_open && file.as_path() == Path::new(CONFIG))
    };
    files
        .iter()
        .filter(|file| !is_document(file))
        .cloned()
        .collect()
}

fn is_plan(file: &Path) -> bool {
    file.starts_with(PLAN_FOLDER)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAN: &str = "docs/plan/E03-payment/tasks.md";

    fn message(branch: &str, content: Content) -> Option<String> {
        misplaced(branch, content, false, false).map(|reason| reason.to_string())
    }

    #[test]
    fn e03_t01_c1_a_permanent_branch_takes_no_commit_and_names_the_right_one() {
        for (branch, right) in [
            ("main", "hotfix/"),
            ("develop", "docs/<topic>"),
            ("gh-pages", "pages/<topic>"),
        ] {
            let text = message(branch, Content::Files(&[PLAN.into()])).unwrap();
            assert!(text.contains(right), "{text}");
            for is_from_work in [false, true] {
                let text = message(branch, Content::Merge { is_from_work }).unwrap();
                assert!(text.contains("git merge --abort"), "{text}");
            }
        }
    }

    #[test]
    fn e03_t01_c2_an_epic_branch_takes_only_the_plan_and_develop() {
        let epic = "epic/E03-payment";
        assert_eq!(message(epic, Content::Files(&[PLAN.into()])), None);
        assert_eq!(message(epic, Content::Files(&[])), None);
        assert_eq!(message(epic, Content::Merge { is_from_work: true }), None);
        let other = Content::Merge {
            is_from_work: false,
        };
        assert!(message(epic, other).unwrap().contains("only develop"));

        let files = [PLAN, "src/lib.rs", "docs/planning.md"].map(PathBuf::from);
        let text = message(epic, Content::Files(&files)).unwrap();
        assert!(
            text.ends_with(":\n  src/lib.rs\n  docs/planning.md"),
            "{text}"
        );
    }

    #[test]
    fn e09_t02_c2_a_release_branch_takes_only_the_commit_that_devflow_writes() {
        let files = Content::Files(&["docs/releases/1.0.0.md".into()]);
        let text = misplaced("release/1.0.0", files, false, false)
            .unwrap()
            .to_string();
        assert!(
            text.contains("only the commits that `devflow release start`"),
            "{text}"
        );
        let merge = Content::Merge { is_from_work: true };
        assert!(misplaced("release/1.0.0", merge, false, false).is_some());
        assert_eq!(misplaced("release/1.0.0", files, true, false), None);
    }

    #[test]
    fn every_other_branch_takes_any_file_and_any_merge() {
        for branch in [
            "feature/E03-T01-card",
            "pages/news",
            "kit/devflow-install",
            "hotfix/E09-crash",
            "main-menu",
        ] {
            assert_eq!(
                misplaced(branch, Content::Files(&["a".into()]), false, false),
                None
            );
            let merge = Content::Merge {
                is_from_work: false,
            };
            assert_eq!(misplaced(branch, merge, false, false), None);
        }
    }

    #[test]
    fn e28_t07_c1_a_documents_branch_takes_documents_only() {
        let branch = "docs/plan";
        let ok = [
            "docs/a.md",
            "README.md",
            ".gitignore",
            ".devflow/allowed-secrets",
        ]
        .map(PathBuf::from);
        assert_eq!(message(branch, Content::Files(&ok)), None);
        let merge = Content::Merge {
            is_from_work: false,
        };
        assert_eq!(message(branch, merge), None);
        let files = ["docs/a.md", "src/lib.rs", ".devflow/config.yml"].map(PathBuf::from);
        let text = message(branch, Content::Files(&files)).unwrap();
        assert!(
            text.ends_with(":\n  src/lib.rs\n  .devflow/config.yml"),
            "{text}"
        );
        assert!(text.contains("epic") || text.contains("task"), "{text}");
    }

    #[test]
    fn e28_t07_c2_the_configuration_is_open_only_when_no_task_could_set_it() {
        let files = [PathBuf::from(".devflow/config.yml")];
        let content = Content::Files(&files);
        assert!(misplaced("docs/setup", content, false, false).is_some());
        assert_eq!(misplaced("docs/setup", content, false, true), None);
        let code = [PathBuf::from("src/lib.rs")];
        assert!(misplaced("docs/setup", Content::Files(&code), false, true).is_some());
    }
}
