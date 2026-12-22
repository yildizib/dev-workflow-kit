//! What a push to each branch needs (product document, 6.6, step 8).

use std::fmt;

use super::kit::BRANCHES;
use super::message;

/// One line that git gives to the `pre-push` hook.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    /// The commit that is pushed; `None` when the branch or tag is deleted on the remote.
    pub commit: Option<String>,
    /// The name on the remote, such as `refs/heads/develop`. It counts, whatever the branch is
    /// called here.
    pub name: String,
    /// What the remote has under this name now.
    pub before: Option<String>,
}

/// Reads all lines. The error is the first line that is none of git.
pub fn read(text: &str) -> Result<Vec<Update>, String> {
    let commit = |id: &str| id.contains(|digit| digit != '0').then(|| id.to_owned());
    text.lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            // `<local name> <local ID> <remote name> <remote ID>`; the first can be anything.
            let mut parts = line.rsplitn(4, ' ');
            match (parts.next(), parts.next(), parts.next(), parts.next()) {
                (Some(before), Some(name), Some(here), Some(_)) => Ok(Update {
                    commit: commit(here),
                    name: name.to_owned(),
                    before: commit(before),
                }),
                _ => Err(line.to_owned()),
            }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Need {
    /// Something is deleted, or a permanent branch that the remote does not have yet.
    Nothing,
    Scan,
    /// The scan, and the check of the plan.
    Documents,
    /// The scan, and the checks and tests of a task.
    Checks,
    Refused(Refused),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    Permanent(String),
    Unknown(message::Refused),
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Permanent(branch) => write!(
                f,
                "{branch} changes only by a merged pull request, never by a push. Push the \
                 branch you work on, and open a pull request into {branch}."
            ),
            Self::Unknown(reason) => reason.fmt(f),
        }
    }
}

impl Update {
    pub fn is_branch(&self) -> bool {
        self.name.starts_with("refs/heads/")
    }
}

pub fn need(update: &Update) -> Need {
    let Some(branch) = update.name.strip_prefix("refs/heads/") else {
        // A tag brings its commits along, like a branch.
        return match update.commit {
            Some(_) => Need::Scan,
            None => Need::Nothing,
        };
    };
    if BRANCHES.contains(&branch) {
        return match update {
            // `devflow init` makes these branches, and somebody has to push them once.
            Update {
                commit: Some(_),
                before: None,
                ..
            } => Need::Nothing,
            _ => Need::Refused(Refused::Permanent(branch.to_owned())),
        };
    }
    if update.commit.is_none() {
        return Need::Nothing;
    }
    if let Some(reason) = message::unknown(branch) {
        return Need::Refused(Refused::Unknown(reason));
    }
    match branch.split_once('/') {
        Some(("feature" | "hotfix", _)) => Need::Checks,
        Some(("docs", _)) => Need::Documents,
        // The code of an epic or a release came by checked pull requests.
        _ => Need::Scan,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: &str = "0000000000000000000000000000000000000000";
    const NEW: &str = "1111111111111111111111111111111111111111";
    const OLD: &str = "2222222222222222222222222222222222222222";

    fn need_of(here: &str, name: &str, before: &str) -> Need {
        let line = format!("HEAD~1 {here} {name} {before}\n");
        need(&read(&line).unwrap()[0])
    }

    #[test]
    fn e03_t06_c1_a_permanent_branch_is_pushed_only_once() {
        for branch in ["main", "develop", "gh-pages"] {
            let name = format!("refs/heads/{branch}");
            let refused = Need::Refused(Refused::Permanent(branch.to_owned()));
            assert_eq!(need_of(NEW, &name, OLD), refused);
            assert_eq!(need_of(NONE, &name, OLD), refused);
            assert_eq!(need_of(NEW, &name, NONE), Need::Nothing);
        }
    }

    #[test]
    fn e03_t06_c2_every_kind_of_branch_has_its_checks() {
        for (name, expected) in [
            ("refs/heads/feature/E03-T06-push", Need::Checks),
            ("refs/heads/hotfix/E09-crash", Need::Checks),
            ("refs/heads/docs/plan", Need::Documents),
            ("refs/heads/pages/news", Need::Scan),
            ("refs/heads/kit/devflow-install", Need::Scan),
            ("refs/heads/epic/E03-git-hooks", Need::Scan),
            ("refs/heads/release/0.1.0", Need::Scan),
            ("refs/tags/v0.1.0", Need::Scan),
        ] {
            assert_eq!(need_of(NEW, name, OLD), expected, "{name}");
            assert_eq!(need_of(NONE, name, OLD), Need::Nothing, "{name}");
        }
        let unknown = need_of(NEW, "refs/heads/my-work", NONE);
        assert!(matches!(unknown, Need::Refused(Refused::Unknown(_))));
    }

    #[test]
    fn a_line_that_is_not_from_git_is_an_error() {
        assert_eq!(read(""), Ok(Vec::new()));
        assert_eq!(read("a b c\n"), Err("a b c".to_owned()));
    }
}
