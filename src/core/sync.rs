//! What waits for a tracker, and where the plan and the tracker differ (product document,
//! section 12). The plan files are the source: a difference is shown and never taken over.

use std::collections::BTreeMap;
use std::fmt;

use crate::core::forge;
use crate::formats::tasks::{Task, TaskId};
use crate::formats::terms::{EpicId, Status};

/// Something that `devflow sync push` carries to the tracker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pending {
    EpicIssue,
    TaskIssue(TaskId),
    /// A task that was merged here and has no pull request on the tracker.
    TaskMerge(TaskId),
    /// A branch whose commits the remote does not have; `None` when it was never pushed.
    Branch {
        name: String,
        commits: Option<usize>,
    },
}

impl fmt::Display for Pending {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EpicIssue => write!(f, "the issue of the epic is not opened"),
            Self::TaskIssue(task) => write!(f, "task {task}: the issue is not opened"),
            Self::TaskMerge(task) => write!(
                f,
                "task {task}: merged here, its issue is not closed and no pull request shows it"
            ),
            Self::Branch {
                name,
                commits: None,
            } => {
                write!(f, "branch {name}: the remote does not have it yet")
            }
            Self::Branch {
                name,
                commits: Some(commits),
            } => {
                let s = if *commits == 1 { "" } else { "s" };
                write!(
                    f,
                    "branch {name}: {commits} commit{s} that the remote does not have"
                )
            }
        }
    }
}

/// What waits. `epic_issue` is the value of the `Issue:` line of `epic.md`; `ahead` lists the
/// branches that the remote does not have in full.
pub fn pending(
    epic_issue: &str,
    tasks: &[Task],
    ahead: &[(String, Option<usize>)],
) -> Vec<Pending> {
    let mut pending = Vec::new();
    if epic_issue == "pending" {
        pending.push(Pending::EpicIssue);
    }
    for task in tasks {
        if task.issue == "pending" {
            pending.push(Pending::TaskIssue(task.id));
        }
        if task.pr.starts_with("pending") {
            pending.push(Pending::TaskMerge(task.id));
        }
    }
    let branches = ahead.iter().filter(|(_, commits)| *commits != Some(0));
    pending.extend(branches.map(|(name, commits)| Pending::Branch {
        name: name.clone(),
        commits: *commits,
    }));
    pending
}

/// What the host says about an issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Issue {
    Open,
    Closed,
}

/// What the host says about a pull request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pull {
    Open,
    Merged,
    Closed,
}

/// What was looked up on the tracker.
#[derive(Debug, Default)]
pub struct Seen {
    pub epic_issue: Option<Issue>,
    pub issues: BTreeMap<TaskId, Issue>,
    /// The pull request that the plan names, or that the host has for the branch of the task.
    pub pulls: BTreeMap<TaskId, (u64, Pull)>,
}

/// One thing that the plan and the tracker say differently.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    pub what: String,
    pub plan: String,
    /// What the tracker says.
    pub said: String,
    /// The shown name of the tracker.
    pub host: String,
}

impl fmt::Display for Difference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: the plan says {}, {} says {}",
            self.what, self.plan, self.host, self.said
        )
    }
}

fn is_closed(status: Status) -> bool {
    matches!(status, Status::Completed | Status::Cancelled)
}

/// The number in `#12 (a1b2c3d)`.
pub fn pull_number(value: &str) -> Option<u64> {
    value
        .strip_prefix('#')?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

/// Where the plan and the tracker `host` (its name, and the name that is shown) disagree. Nothing
/// in the plan is changed because of it.
pub fn differences(
    host: (&str, &str),
    epic: EpicId,
    epic_status: Status,
    epic_issue: &str,
    tasks: &[Task],
    seen: &Seen,
) -> Vec<Difference> {
    let (host, shown) = host;
    let issue_number = |value: &str| forge::issue_number(host, value);
    let difference = |what, plan, said: String| Difference {
        what,
        plan,
        said,
        host: shown.to_owned(),
    };
    let mut found = Vec::new();
    let closed = issue_number(epic_issue).filter(|_| seen.epic_issue == Some(Issue::Closed));
    if let Some(number) = closed.filter(|_| !is_closed(epic_status)) {
        found.push(difference(
            format!("epic {epic}, issue {}", forge::reference(host, number)),
            format!("the epic is {epic_status}"),
            "the issue is closed".to_owned(),
        ));
    }
    for task in tasks {
        let name = format!("task {epic}-{}", task.id);
        if let (Some(number), Some(state)) = (issue_number(&task.issue), seen.issues.get(&task.id))
        {
            let what = format!("{name}, issue {}", forge::reference(host, number));
            match state {
                Issue::Closed if !is_closed(task.status) => found.push(difference(
                    what,
                    format!("the task is {}", task.status),
                    "the issue is closed".to_owned(),
                )),
                // A task that was merged here and waits for its push has an open issue by design.
                Issue::Open
                    if task.status == Status::Completed && !task.pr.starts_with("pending") =>
                {
                    found.push(difference(
                        what,
                        "the task is completed".to_owned(),
                        "the issue is open".to_owned(),
                    ));
                }
                _ => {}
            }
        }
        let Some(&(number, pull)) = seen.pulls.get(&task.id) else {
            continue;
        };
        let what = format!("{name}, pull request #{number}");
        match (task.status == Status::Completed, pull) {
            (true, Pull::Merged) | (false, Pull::Open) => {}
            (true, other) => found.push(difference(
                what,
                "the task is merged".to_owned(),
                format!("the pull request is {}", pull_word(other)),
            )),
            (false, other) => found.push(difference(
                what,
                format!("the task is {}", task.status),
                format!("the pull request is {}", pull_word(other)),
            )),
        }
    }
    found
}

fn pull_word(pull: Pull) -> &'static str {
    match pull {
        Pull::Open => "open",
        Pull::Merged => "merged",
        Pull::Closed => "closed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::tasks::read;

    fn tasks() -> Vec<Task> {
        let text = "\
## T01 a
status: completed | issue: github#1 | branch: feature/E02-T01-a | pr: #5 (abc1234) | depends: none
Goal: g
- [x] E02-T01-C1: c
Out of scope: o
Documents: none

## T02 b
status: completed | issue: github#2 | branch: feature/E02-T02-b | pr: pending (local abc1234) | depends: T01
Goal: g
- [x] E02-T02-C1: c
Out of scope: o
Documents: none

## T03 c
status: in_progress | issue: pending | branch: feature/E02-T03-c | pr: | depends: T02
Goal: g
- [ ] E02-T03-C1: c
Out of scope: o
Documents: none
";
        read("tasks.md", "E02".parse().unwrap(), text).unwrap()
    }

    #[test]
    fn e06_t05_c1_every_pending_thing_is_listed() {
        let ahead = [
            ("epic/E02-pay".to_owned(), Some(2)),
            ("feature/E02-T03-c".to_owned(), None),
            ("epic/E02-other".to_owned(), Some(0)),
        ];
        let found = pending("pending", &tasks(), &ahead);
        let texts: Vec<_> = found.iter().map(ToString::to_string).collect();
        assert_eq!(
            texts,
            [
                "the issue of the epic is not opened",
                "task T02: merged here, its issue is not closed and no pull request shows it",
                "task T03: the issue is not opened",
                "branch epic/E02-pay: 2 commits that the remote does not have",
                "branch feature/E02-T03-c: the remote does not have it yet",
            ]
        );
        assert!(pending("github#9", &[], &[]).is_empty());
    }

    #[test]
    fn e22_t05_c2_a_reference_is_read_with_the_name_of_the_host_of_the_project() {
        let seen = Seen {
            epic_issue: Some(Issue::Closed),
            ..Seen::default()
        };
        let epic = "E02".parse().unwrap();
        let of = |host: (&str, &str), issue: &str| {
            let found = differences(host, epic, Status::InProgress, issue, &[], &seen);
            found.iter().map(ToString::to_string).collect::<Vec<_>>()
        };
        assert_eq!(
            of(("gitlab", "GitLab"), "gitlab#9"),
            [
                "epic E02, issue gitlab#9: the plan says the epic is in_progress, GitLab says the issue is closed"
            ]
        );
        assert!(of(("gitlab", "GitLab"), "github#9").is_empty());
        assert!(of(("github", "GitHub"), "gitlab#9").is_empty());
    }

    #[test]
    fn e06_t05_c2_a_difference_names_both_sides() {
        let mut seen = Seen::default();
        let ids: Vec<_> = tasks().iter().map(|task| task.id).collect();
        seen.epic_issue = Some(Issue::Closed);
        seen.issues.insert(ids[0], Issue::Open);
        seen.issues.insert(ids[1], Issue::Open);
        seen.issues.insert(ids[2], Issue::Closed);
        seen.pulls.insert(ids[0], (5, Pull::Closed));
        seen.pulls.insert(ids[2], (7, Pull::Merged));
        let epic = "E02".parse().unwrap();
        let found = differences(
            ("github", "GitHub"),
            epic,
            Status::InProgress,
            "github#9",
            &tasks(),
            &seen,
        );
        let texts: Vec<_> = found.iter().map(ToString::to_string).collect();
        assert_eq!(
            texts,
            [
                "epic E02, issue github#9: the plan says the epic is in_progress, GitHub says the issue is closed",
                "task E02-T01, issue github#1: the plan says the task is completed, GitHub says the issue is open",
                "task E02-T01, pull request #5: the plan says the task is merged, GitHub says the pull request is closed",
                "task E02-T03, pull request #7: the plan says the task is in_progress, GitHub says the pull request is merged",
            ]
        );
        // T02 waits for its push: its open issue is no difference. T03 has no issue number.
        assert!(!texts.iter().any(|text| text.contains("T02")));
        assert_eq!(pull_number("#12 (a1b2c3d)"), Some(12));
        assert_eq!(pull_number("local (a1b2c3d)"), None);
    }
}
