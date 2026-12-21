//! The status cycle: which status may follow which (product document, section 11).

use std::fmt::Display;

use crate::formats::plan::Plan;
use crate::formats::status_line::with_value;
use crate::formats::tasks::{Task, TaskId};
use crate::formats::terms::{EpicId, Status};

use Status::{Accepted, Blocked, Cancelled, Completed, InProgress, Planned, Verified};

fn after_of_task(status: Status) -> &'static [Status] {
    match status {
        Planned => &[InProgress, Cancelled],
        InProgress => &[Verified, Blocked, Cancelled],
        Blocked => &[InProgress, Cancelled],
        Verified => &[Completed, InProgress, Cancelled],
        // A task is never accepted.
        Accepted | Completed | Cancelled => &[],
    }
}

fn after_of_epic(status: Status) -> &'static [Status] {
    match status {
        Verified => &[Accepted, InProgress, Cancelled],
        Accepted => &[Completed, InProgress, Cancelled],
        other => after_of_task(other),
    }
}

/// The text of a `tasks.md` with another status of one of its `tasks`.
pub fn move_task(text: &str, tasks: &[Task], id: TaskId, to: Status) -> Result<String, String> {
    let found = tasks.iter().filter(|task| task.id == id);
    let places: Vec<_> = found.map(|task| (task.line, task.status)).collect();
    moved(text, &format!("task {id}"), &places, to, after_of_task)
}

/// The text of a `plan.md` with another status of one of its epics.
pub fn move_epic(text: &str, plan: &Plan, id: EpicId, to: Status) -> Result<String, String> {
    let epics = plan.releases.iter().flat_map(|release| &release.epics);
    let found = epics.filter(|epic| epic.id == id);
    let places: Vec<_> = found.map(|epic| (epic.line, epic.status)).collect();
    moved(text, &format!("epic {id}"), &places, to, after_of_epic)
}

/// `places` has the heading and the status of everything that is called `name`.
fn moved(
    text: &str,
    name: &str,
    places: &[(usize, Status)],
    to: Status,
    after: fn(Status) -> &'static [Status],
) -> Result<String, String> {
    let (line, from) = match places {
        [place] => *place,
        [] => return Err(format!("{name} is not in the plan")),
        _ => return Err(format!("{name} is in the plan more than once")),
    };
    if !after(from).contains(&to) {
        return Err(refusal(name, from, to, after(from)));
    }
    with_value(text, line + 1, "status", to.name())
        .ok_or_else(|| format!("{name} has no status line under its heading"))
}

fn refusal(name: &str, from: Status, to: Status, allowed: &[Status]) -> String {
    if allowed.is_empty() {
        let kind = name.split(' ').next().unwrap_or(name);
        return format!("{name} is {from}, and that is final; more work is a new {kind}");
    }
    format!(
        "{name} is {from} and cannot become {to}; allowed: {}",
        list(allowed)
    )
}

fn list(items: &[impl Display]) -> String {
    let items: Vec<_> = items.iter().map(ToString::to_string).collect();
    items.join(", ")
}

/// The status that still holds: `verified` says no more than the proof does.
pub fn holding(status: Status, proven: Option<&str>, code: Option<&str>) -> Status {
    match status {
        Verified if proven.is_none() || proven != code => InProgress,
        status => status,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::{plan, tasks};

    /// From `from` to each of these.
    const TASK_MOVES: [(Status, &[Status]); 6] = [
        (Planned, &[InProgress, Cancelled]),
        (InProgress, &[Verified, Blocked, Cancelled]),
        (Blocked, &[InProgress, Cancelled]),
        (Verified, &[Completed, InProgress, Cancelled]),
        (Completed, &[]),
        (Cancelled, &[]),
    ];

    const ALL: [Status; 7] = [
        Planned, InProgress, Blocked, Verified, Accepted, Completed, Cancelled,
    ];

    fn check(
        name: &str,
        text: &str,
        before: &str,
        (from, allowed): (Status, &[Status]),
        moved: impl Fn(Status) -> Result<String, String>,
    ) {
        for to in ALL {
            let result = moved(to);
            if allowed.contains(&to) {
                let expected = text.replace(before, &before.replace(from.name(), to.name()));
                assert_eq!(result, Ok(expected), "{from} -> {to}");
                continue;
            }
            let message = result.unwrap_err();
            assert!(message.contains(name), "{message}");
            assert!(message.contains(from.name()), "{message}");
            for status in allowed {
                assert!(message.contains(status.name()), "{message}");
            }
        }
    }

    #[test]
    fn e05_t02_c1_a_task_moves_only_the_allowed_way() {
        let epic: EpicId = "E03".parse().unwrap();
        for (from, allowed) in TASK_MOVES {
            let before = format!("status: {from} | issue: github#4 | branch: | pr: | depends: T01");
            let text = format!(
                "# T\n\n## T01 a\nstatus: {from} | issue: | branch: | pr: | depends: none\n\n\
                 ## T02 b\n{before}\nGoal: status: {from}\n"
            );
            let tasks = tasks::read("tasks.md", epic, &text).unwrap();
            let id = "T02".parse().unwrap();
            check("T02", &text, &before, (from, allowed), |to| {
                move_task(&text, &tasks, id, to)
            });
        }
    }

    #[test]
    fn e05_t02_c1_an_epic_is_accepted_before_it_is_completed() {
        let mut moves = TASK_MOVES.to_vec();
        moves.retain(|(from, _)| *from != Verified);
        moves.push((Verified, &[Accepted, InProgress, Cancelled]));
        moves.push((Accepted, &[Completed, InProgress, Cancelled]));
        for (from, allowed) in moves {
            let before = format!("status: {from} | depends: E01");
            let text = format!(
                "## Release 0.1.0: a\n\n### E01 a\nstatus: {from} | depends: none\n\n\
                 ### E02 b\n{before}\nNotes: status: {from}\n"
            );
            let plan = plan::read("plan.md", &text).unwrap();
            let id = "E02".parse().unwrap();
            check("E02", &text, &before, (from, allowed), |to| {
                move_epic(&text, &plan, id, to)
            });
        }
    }

    #[test]
    fn e05_t02_c1_a_task_that_is_missing_or_there_twice_is_refused() {
        let epic: EpicId = "E03".parse().unwrap();
        let one = "## T01 a\nstatus: planned | issue: | branch: | pr: | depends: none\n";
        for (text, id, why) in [
            (one.to_owned(), "T02", "not in the plan"),
            (one.repeat(2), "T01", "more than once"),
        ] {
            let tasks = tasks::read("tasks.md", epic, &text).unwrap();
            let result = move_task(&text, &tasks, id.parse().unwrap(), InProgress);
            assert!(result.unwrap_err().contains(why));
        }
    }

    #[test]
    fn e05_t02_c2_only_verified_falls_back() {
        for status in ALL {
            assert_eq!(holding(status, Some("a"), Some("a")), status);
            let expected = if status == Verified {
                InProgress
            } else {
                status
            };
            for (proven, code) in [(Some("a"), Some("b")), (None, Some("b")), (None, None)] {
                assert_eq!(holding(status, proven, code), expected);
            }
        }
    }
}
