//! The reader of `tasks.md`: the tasks of one epic, as the product document (section 11) writes them.
//!
//! Text before the first task is free. From there on every line must be understood;
//! it is never skipped silently.

use std::fmt;
use std::iter::Peekable;
use std::str::FromStr;

use super::terms::{EpicId, Mistake, ReadError, Status, branch_word, number};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: TaskId,
    /// The line of its heading; the status and the dependencies are in the next one.
    pub line: usize,
    pub name: String,
    pub status: Status,
    /// What the `issue:` field says: empty, `pending` or `github#41`.
    pub issue: String,
    /// Empty until the task starts.
    pub branch: String,
    /// What the `pr:` field says: empty, `#12 (a1b2c3d)`, `local (a1b2c3d)` or `pending (...)`.
    pub pr: String,
    pub depends: Vec<TaskId>,
    /// What a blocked task waits for.
    pub blocked: Option<String>,
    /// What the lines `Goal:`, `Out of scope:` and `Documents:` say.
    pub goal: String,
    pub scope: String,
    pub documents: String,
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
    pub line: usize,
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
    let reading = Reader::read(epic, text);
    match reading.broken.into_iter().next() {
        Some((line, message)) => Err(ReadError {
            file: file.to_owned(),
            line,
            message,
        }),
        None => Ok(reading.tasks),
    }
}

/// A new `tasks.md` without a task. It passes no check.
pub fn frame(epic: EpicId, title: &str) -> String {
    format!(
        "# {title}: tasks

<!-- One part like this for each task. A task takes about a day at most. A criterion that only a
functional or screen test of the whole epic can prove is written {epic}-T01-C2 [epic]: ..., and one
that no test can prove {epic}-T01-C3 [manual]: ...

    ## T01 name
    status: planned | issue: | branch: | pr: | depends: none
    Goal: what is there when the task is done
    - [ ] {epic}-T01-C1: what is true then
    Out of scope: what is left out
    Documents: what the task changes in them, or none
-->
"
    )
}

/// Reads as much as possible and gives every mistake: broken lines, and parts that are missing.
pub fn read_all(epic: EpicId, text: &str) -> (Vec<Task>, Vec<Mistake>) {
    let mut reading = Reader::read(epic, text);
    if reading.tasks.is_empty() && reading.broken.is_empty() {
        let message = "the epic has no task; expected '## T01 name'";
        reading.missing.push((1, message.to_owned()));
    }
    let mut mistakes = reading.broken;
    mistakes.append(&mut reading.missing);
    (reading.tasks, mistakes)
}

struct Reader {
    epic: EpicId,
    tasks: Vec<Task>,
    /// Lines that are not understood, in the order of the file.
    broken: Vec<Mistake>,
    /// Parts that are not there. The tasks can be read without them.
    missing: Vec<Mistake>,
    /// The task the current line belongs to; `None` before the first one.
    open: Option<OpenTask>,
}

struct OpenTask {
    /// `None` when its heading does not say it.
    id: Option<TaskId>,
    line: usize,
    has_status: bool,
    has_criteria: bool,
    /// For each of `FIELDS`.
    has_field: [bool; 3],
}

const FIELDS: [(&str, &str); 3] = [
    ("Goal:", "goal"),
    ("Out of scope:", "limits"),
    ("Documents:", "documents"),
];

/// The line of a blocked task that says why, under its status line.
const BLOCKED: &str = "Blocked:";

/// The text with the reason why the task whose heading is in line `heading` waits, or without
/// one.
pub fn with_reason(text: &str, heading: usize, reason: Option<&str>) -> String {
    let mut lines: Vec<_> = text.split_inclusive('\n').map(str::to_owned).collect();
    // Below the heading and the status line.
    let below = (heading + 1).min(lines.len());
    let length = lines[below..]
        .iter()
        .take_while(|line| !is_task_heading(line));
    let end = below + length.count();
    if let Some(old) = (below..end).find(|at| lines[*at].starts_with(BLOCKED)) {
        lines.remove(old);
    }
    if let Some(reason) = reason {
        let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
        lines.insert(below, format!("{BLOCKED} {reason}{end}"));
    }
    lines.concat()
}

/// The text with the criterion in each of `lines` ticked or not.
pub fn with_ticks(text: &str, lines: &[usize], ticked: bool) -> String {
    let (before, after) = match ticked {
        true => ("- [ ] ", "- [x] "),
        false => ("- [x] ", "- [ ] "),
    };
    let numbered = (1..).zip(text.split_inclusive('\n'));
    numbered
        .map(|(number, line)| match line.strip_prefix(before) {
            Some(rest) if lines.contains(&number) => format!("{after}{rest}"),
            _ => line.to_owned(),
        })
        .collect()
}

impl Reader {
    fn read(epic: EpicId, text: &str) -> Self {
        let mut reader = Self {
            epic,
            tasks: Vec::new(),
            broken: Vec::new(),
            missing: Vec::new(),
            open: None,
        };
        let mut lines = (1..).zip(text.lines()).peekable();
        while let Some((number, line)) = lines.next() {
            if is_task_heading(line) {
                reader.close();
                reader.open(number, line, &mut lines);
            } else {
                reader.line(number, line);
            }
        }
        reader.close();
        reader
    }

    fn open<'a>(
        &mut self,
        number: usize,
        line: &str,
        lines: &mut Peekable<impl Iterator<Item = (usize, &'a str)>>,
    ) {
        let (id, name) = match task_heading(line) {
            Ok((id, name)) => (Some(id), name),
            Err(message) => {
                self.broken.push((number, message));
                let words = line.trim_start_matches('#');
                let id = words.split_whitespace().next();
                (id.and_then(|id| id.parse().ok()), String::new())
            }
        };
        let status = match lines.peek().copied() {
            Some((number, line)) => {
                if !line.starts_with(['#', '-']) && field(line).is_none() {
                    lines.next();
                }
                status_line(line).map_err(|message| (number, message))
            }
            None => {
                let message = format!("{} has no status line", label(id));
                Err((number, message))
            }
        };
        let has_status = status.is_ok();
        let (status, issue, branch, pr, depends) = status.unwrap_or_else(|mistake| {
            self.broken.push(mistake);
            (
                Status::Planned,
                String::new(),
                String::new(),
                String::new(),
                Vec::new(),
            )
        });
        if let Some(id) = id {
            self.tasks.push(Task {
                id,
                line: number,
                name,
                status,
                issue,
                branch,
                pr,
                depends,
                blocked: None,
                goal: String::new(),
                scope: String::new(),
                documents: String::new(),
                criteria: Vec::new(),
            });
        }
        self.open = Some(OpenTask {
            id,
            line: number,
            has_status,
            has_criteria: false,
            has_field: [false; 3],
        });
    }

    fn close(&mut self) {
        let Some(task) = self.open.take() else {
            return;
        };
        let name = label(task.id);
        for ((field, part), is_there) in FIELDS.into_iter().zip(task.has_field) {
            if !is_there {
                let message = format!("{name} has no {part}; expected '{field} ...'");
                self.missing.push((task.line, message));
            }
        }
        if !task.has_criteria {
            let id = task
                .id
                .map_or_else(|| "T01".to_owned(), |id| id.to_string());
            let message = format!(
                "{name} has no criterion; expected '- [ ] {}-{id}-C1: what is true'",
                self.epic
            );
            self.missing.push((task.line, message));
        }
    }

    /// A line that is no heading and no status.
    fn line(&mut self, number: usize, line: &str) {
        let Some(open) = &mut self.open else {
            return;
        };
        if line.starts_with("- ") {
            open.has_criteria = true;
            // Without the ID of the task nobody can say whether the criterion belongs to it.
            let task = self
                .tasks
                .last_mut()
                .filter(|task| Some(task.id) == open.id);
            if let Some(task) = task {
                match criterion(self.epic, task.id, number, line) {
                    Ok(criterion) => task.criteria.push(criterion),
                    Err(message) => self.broken.push((number, message)),
                }
            }
        } else if let Some(reason) = line.strip_prefix(BLOCKED) {
            let task = self.tasks.last_mut();
            if let Some(task) = task.filter(|task| Some(task.id) == open.id) {
                task.blocked = Some(reason.trim().to_owned());
            }
        } else if let Some((index, text)) = field(line) {
            open.has_field[index] |= !text.trim().is_empty();
            let task = self.tasks.last_mut();
            if let Some(task) = task.filter(|task| Some(task.id) == open.id) {
                let place = [&mut task.goal, &mut task.scope, &mut task.documents];
                // In the order of `FIELDS`.
                for (at, place) in place.into_iter().enumerate() {
                    if at == index {
                        text.trim().clone_into(place);
                    }
                }
            }
        } else if !line.trim().is_empty() && (open.has_status || !line.starts_with("status:")) {
            let message = format!("line not understood: '{line}'");
            self.broken.push((number, message));
        }
    }
}

/// How a message names a task.
fn label(id: Option<TaskId>) -> String {
    id.map_or_else(|| "the task".to_owned(), |id| format!("task {id}"))
}

/// Which of `FIELDS` the line is, and what it says.
fn field(line: &str) -> Option<(usize, &str)> {
    let mut fields = FIELDS.iter().enumerate();
    fields.find_map(|(index, (field, _))| Some((index, line.strip_prefix(field)?)))
}

/// Every heading of the second level, also one without the space after `##`.
fn is_task_heading(line: &str) -> bool {
    line.strip_prefix("##")
        .is_some_and(|rest| !rest.starts_with('#'))
}

/// The bytes that the name of a task can have in the name of its branch. Git keeps a branch as
/// a file, whose name can have 255.
const LONGEST_NAME: usize = 200;

fn task_heading(line: &str) -> Result<(TaskId, String), String> {
    let broken = |why: &str| format!("broken task heading '{line}': {why}; expected '## T02 name'");
    let (id, name) = line
        .strip_prefix("## ")
        .and_then(|rest| rest.split_once(' '))
        .filter(|(_, name)| !name.trim().is_empty())
        .ok_or_else(|| broken("the ID or the name is missing"))?;
    let id = id.parse().map_err(|why: String| broken(&why))?;
    match branch_word(name).len() {
        0 => Err(broken("the name has no letter and no digit")),
        1..=LONGEST_NAME => Ok((id, name.trim().to_owned())),
        _ => Err(broken("the name is too long for a branch")),
    }
}

/// Reads `status: planned | issue: | branch: | pr: | depends: T01, T02`.
fn status_line(line: &str) -> Result<(Status, String, String, String, Vec<TaskId>), String> {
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
    let [status, issue, branch, pr, depends] = values;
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
    Ok((
        status,
        issue.to_owned(),
        branch.to_owned(),
        pr.to_owned(),
        depends,
    ))
}

fn not_a_status_line(line: &str) -> String {
    format!(
        "expected 'status: planned | issue: | branch: | pr: | depends: none' \
         under the task heading, got '{line}'"
    )
}

/// Reads `- [ ] E03-T02-C1 [epic]: text`.
fn criterion(epic: EpicId, task: TaskId, at: usize, line: &str) -> Result<Criterion, String> {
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
        line: at,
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
    fn e05_t05_c3_the_reason_of_a_blocked_task_is_written_and_removed() {
        let epic = "E03".parse().unwrap();
        for end in ["\n", "\r\n"] {
            let task = |id| {
                format!(
                    "## {id} a\nstatus: blocked | issue: | branch: | pr: | depends: none\nGoal: b\n"
                )
            };
            let text = (task("T01") + &task("T02")).replace('\n', end);
            let with = with_reason(&text, 4, Some("the key"));
            let tasks = read("tasks.md", epic, &with).unwrap();
            let reasons: Vec<_> = tasks.iter().map(|task| task.blocked.as_deref()).collect();
            assert_eq!(reasons, [None, Some("the key")]);
            let other = with_reason(&with, 4, Some("the bank"));
            assert_eq!(other, with.replace("the key", "the bank"));
            assert_eq!(with_reason(&other, 1, None), other);
            assert_eq!(with_reason(&other, 4, None), text);
        }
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
