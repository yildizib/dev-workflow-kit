//! The reader of `tasks.md`: the tasks of one epic, as the product document (section 11) writes them.
//!
//! Text before the first task is free. From there on every line must be understood;
//! it is never skipped silently.

use std::fmt;
use std::str::FromStr;

use super::terms::{EpicId, ReadError, Status, number};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: TaskId,
    pub name: String,
    pub status: Status,
    pub depends: Vec<TaskId>,
    /// In the order of the file.
    pub criteria: Vec<Criterion>,
}

/// The ID of a task inside its epic, for example `T02`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TaskId(u32);

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "T{:02}", self.0)
    }
}

impl FromStr for TaskId {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        number(text, 'T', |id| Self(id).to_string())
            .map(Self)
            .ok_or_else(|| format!("'{text}' is not a task ID such as T02"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Criterion {
    /// The last part of the ID: 1 in `E03-T02-C1`.
    pub number: u32,
    pub proof: ProofKind,
    pub ticked: bool,
    pub text: String,
}

/// What proves a criterion, and when.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProofKind {
    /// A test, when the task finishes.
    Task,
    /// `[epic]`: a functional or screen test, when the epic closes.
    Epic,
    /// `[manual]`: the answer of the developer.
    Manual,
}

/// Reads the text of the `tasks.md` of `epic`. `file` is only named in the error.
pub fn read(file: &str, epic: EpicId, text: &str) -> Result<Vec<Task>, ReadError> {
    let mut tasks: Vec<Task> = Vec::new();
    let mut lines = (1..).zip(text.lines());
    while let Some((number, line)) = lines.next() {
        let refuse = |line, message| ReadError {
            file: file.to_owned(),
            line,
            message,
        };
        if is_task_heading(line) {
            let (id, name) = task_heading(line).map_err(|message| refuse(number, message))?;
            let (status, depends) = match lines.next() {
                Some((number, line)) => {
                    status_line(line).map_err(|message| refuse(number, message))?
                }
                None => return Err(refuse(number, format!("task {id} has no status line"))),
            };
            tasks.push(Task {
                id,
                name,
                status,
                depends,
                criteria: Vec::new(),
            });
        } else if let Some(task) = tasks.last_mut() {
            if line.starts_with("- ") {
                let read = criterion(epic, task.id, line);
                task.criteria
                    .push(read.map_err(|message| refuse(number, message))?);
            } else if !line.trim().is_empty() && !is_field(line) {
                return Err(refuse(number, format!("line not understood: '{line}'")));
            }
        }
    }
    Ok(tasks)
}

fn is_field(line: &str) -> bool {
    ["Goal:", "Out of scope:", "Documents:"]
        .iter()
        .any(|label| line.starts_with(label))
}

/// Every heading of the second level, also one without the space after `##`.
fn is_task_heading(line: &str) -> bool {
    line.strip_prefix("##")
        .is_some_and(|rest| !rest.starts_with('#'))
}

fn task_heading(line: &str) -> Result<(TaskId, String), String> {
    let broken = |why: &str| format!("broken task heading '{line}': {why}; expected '## T02 name'");
    let (id, name) = line
        .strip_prefix("## ")
        .and_then(|rest| rest.split_once(' '))
        .filter(|(_, name)| !name.trim().is_empty())
        .ok_or_else(|| broken("the ID or the name is missing"))?;
    let id = id.parse().map_err(|why: String| broken(&why))?;
    Ok((id, name.trim().to_owned()))
}

/// Reads `status: planned | issue: | branch: | pr: | depends: T01, T02`.
fn status_line(line: &str) -> Result<(Status, Vec<TaskId>), String> {
    let mut parts = line.split('|');
    let mut values = [""; 5];
    for (value, key) in values
        .iter_mut()
        .zip(["status:", "issue:", "branch:", "pr:", "depends:"])
    {
        *value = parts
            .next()
            .and_then(|part| part.trim().strip_prefix(key))
            .ok_or_else(|| not_a_status_line(line))?
            .trim();
    }
    if parts.next().is_some() {
        return Err(not_a_status_line(line));
    }
    let [status, _, _, _, depends] = values;
    let status = status.parse()?;
    if status == Status::Accepted {
        return Err("a task is never 'accepted'; only an epic is".to_owned());
    }
    let depends = match depends {
        "none" => Vec::new(),
        ids => ids
            .split(',')
            .map(|id| id.trim().parse())
            .collect::<Result<_, _>>()?,
    };
    Ok((status, depends))
}

fn not_a_status_line(line: &str) -> String {
    format!(
        "expected 'status: planned | issue: | branch: | pr: | depends: none' \
         under the task heading, got '{line}'"
    )
}

/// Reads `- [ ] E03-T02-C1 [epic]: text`.
fn criterion(epic: EpicId, task: TaskId, line: &str) -> Result<Criterion, String> {
    let broken =
        || format!("broken criterion '{line}'; expected '- [ ] {epic}-{task}-C1: what is true'");
    let (ticked, rest) = if let Some(rest) = line.strip_prefix("- [ ] ") {
        (false, rest)
    } else if let Some(rest) = line.strip_prefix("- [x] ") {
        (true, rest)
    } else {
        return Err(broken());
    };
    let (head, text) = rest.split_once(':').ok_or_else(broken)?;
    let text = text.trim();
    if text.is_empty() {
        return Err(broken());
    }
    let (id, proof) = match head.split_once(' ') {
        None => (head, ProofKind::Task),
        Some((id, "[epic]")) => (id, ProofKind::Epic),
        Some((id, "[manual]")) => (id, ProofKind::Manual),
        Some(_) => return Err(broken()),
    };
    let mut parts = id.split('-');
    let (Some(of_epic), Some(of_task), Some(last), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(broken());
    };
    let of_epic: EpicId = of_epic.parse().map_err(|_| broken())?;
    let of_task: TaskId = of_task.parse().map_err(|_| broken())?;
    let number = number(last, 'C', |n| format!("C{n}")).ok_or_else(broken)?;
    if (of_epic, of_task) != (epic, task) {
        return Err(format!("criterion {id} does not belong to {epic}-{task}"));
    }
    Ok(Criterion {
        number,
        proof,
        ticked,
        text: text.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TASKS: &str = "\
# E03 payment: tasks

Free text.

## T01 setup
status: completed | issue: | branch: feature/E03-T01-setup | pr: #83 (7851b4d) | depends: none
Goal: It starts.
- [x] E03-T01-C1: It builds: always.

## T02 Card registration
status: in_progress | issue: github#41, jira#PAY-12 | branch: | pr: | depends: T01
Goal: The user can save a card.
- [ ] E03-T02-C1: An invalid card is refused.
- [ ] E03-T02-C2 [epic]: The card is shown.
- [x] E03-T02-C3 [manual]: The developer likes it.
Out of scope: deleting a card
Documents: README (payment section)

## T03 refund
status: planned | issue: | branch: | pr: | depends: T01, T02
";

    fn epic() -> EpicId {
        "E03".parse().unwrap()
    }

    fn id(text: &str) -> TaskId {
        text.parse().unwrap()
    }

    fn refused(from: &str, to: &str) -> String {
        let text = TASKS.replacen(from, to, 1);
        assert_ne!(text, TASKS, "{from}");
        read("tasks.md", epic(), &text).unwrap_err().to_string()
    }

    #[test]
    fn e01_t05_c1_reads_tasks_with_status_and_dependencies() {
        let tasks: Vec<_> = read("tasks.md", epic(), TASKS)
            .unwrap()
            .into_iter()
            .map(|t| (t.id, t.name, t.status, t.depends))
            .collect();
        assert_eq!(
            tasks,
            [
                (id("T01"), "setup".into(), Status::Completed, vec![]),
                (
                    id("T02"),
                    "Card registration".into(),
                    Status::InProgress,
                    vec![id("T01")]
                ),
                (
                    id("T03"),
                    "refund".into(),
                    Status::Planned,
                    vec![id("T01"), id("T02")]
                ),
            ]
        );
    }

    #[test]
    fn e01_t05_c1_reads_criteria_with_their_proof_and_tick() {
        let criteria: Vec<Vec<_>> = read("tasks.md", epic(), TASKS)
            .unwrap()
            .into_iter()
            .map(|task| {
                task.criteria
                    .into_iter()
                    .map(|c| (c.number, c.proof, c.ticked, c.text))
                    .collect()
            })
            .collect();
        assert_eq!(
            criteria,
            [
                vec![(1, ProofKind::Task, true, "It builds: always.".to_owned())],
                vec![
                    (
                        1,
                        ProofKind::Task,
                        false,
                        "An invalid card is refused.".to_owned()
                    ),
                    (2, ProofKind::Epic, false, "The card is shown.".to_owned()),
                    (
                        3,
                        ProofKind::Manual,
                        true,
                        "The developer likes it.".to_owned()
                    ),
                ],
                vec![],
            ]
        );
    }

    #[test]
    fn e01_t05_c1_the_tasks_of_this_epic_are_read() {
        let text = include_str!("../../docs/plan/E01-skeleton/tasks.md");
        let tasks = read("tasks.md", "E01".parse().unwrap(), text).unwrap();
        let count = |start| text.lines().filter(|l| l.starts_with(start)).count();
        assert!(!tasks.is_empty());
        assert_eq!(tasks.len(), count("## T"));
        let criteria: usize = tasks.iter().map(|t| t.criteria.len()).sum();
        assert_eq!(criteria, count("- ["));
    }

    #[test]
    fn e01_t05_c2_a_criterion_of_another_task_is_refused_with_file_and_line() {
        for wrong in ["E03-T01-C2", "E04-T02-C2"] {
            assert_eq!(
                refused("E03-T02-C2", wrong),
                format!("tasks.md:14: criterion {wrong} does not belong to E03-T02")
            );
        }
    }

    #[test]
    fn a_broken_criterion_is_refused() {
        for wrong in [
            "- [ ] E03-T02: text",
            "- [ ] E03-T02-C01: text",
            "- [ ] E03-T02-C2-1: text",
            "- [ ] E03-T02-C2 [later]: text",
            "- [ ] E03-T02-C2:",
            "- [ ] E03-T02-C2 text",
            "- [X] E03-T02-C2: text",
            "- E03-T02-C2: text",
        ] {
            let message = refused("- [ ] E03-T02-C2 [epic]: The card is shown.", wrong);
            let start = format!("tasks.md:14: broken criterion '{wrong}'");
            assert!(message.starts_with(&start), "{message}");
        }
    }

    #[test]
    fn a_broken_task_is_refused() {
        for (from, to, expected) in [
            ("## T02 Card", "## T2 Card", ":10: broken task heading"),
            ("## T02 Card", "##T02 Card", ":10: broken task heading"),
            ("## T02 Card registration", "## Notes", ":10: broken task"),
            ("in_progress", "started", ":11: unknown status 'started'"),
            ("in_progress", "accepted", ":11: a task is never 'accepted'"),
            ("depends: T01\n", "depends:\n", ":11: '' is not a task ID"),
            ("depends: T01\n", "depends: T1\n", ":11: 'T1' is not a task"),
            (" | depends: T01\n", "\n", ":11: expected 'status: planned"),
            ("T01\nGoal", "T01 | more:\nGoal", ":11: expected 'status:"),
            ("Goal: The", "Gaol: The", ":12: line not understood"),
        ] {
            let message = refused(from, to);
            assert!(message.contains(expected), "{message}");
        }
    }

    #[test]
    fn a_heading_at_the_end_has_no_status_line() {
        let error = read("tasks.md", epic(), "## T01 setup").unwrap_err();
        assert_eq!(error.to_string(), "tasks.md:1: task T01 has no status line");
    }
}
