//! What differs between the approved tasks of the open epic and those of now (product document,
//! 6.7).

use super::criteria;
use super::entries::{self, Entry};
use super::tasks::is_closed;
use crate::formats::epic;
use crate::formats::tasks::{Criterion, ProofKind, Task, TaskId};
use crate::formats::terms::{EpicId, Mistake, Status};
use crate::formats::{approval, document};

const LOG: &str = "Change log";

/// The two files of an epic at one time.
#[derive(Clone)]
pub struct State {
    /// The text of `epic.md`.
    pub epic: String,
    pub tasks: Vec<Task>,
}

/// The tasks as the developer approved them, from all states of the epic, the oldest first: those
/// of the first approved state, and each task that the change log names later as it was then.
/// `None` when nothing is approved yet.
pub fn approved(states: impl IntoIterator<Item = State>) -> Option<Vec<Task>> {
    let mut found: Option<Vec<Task>> = None;
    let mut before = Vec::new();
    for state in states {
        let log = log(&state.epic);
        match &mut found {
            Some(found) => {
                let new = log.iter().filter(|line| !before.contains(*line));
                for id in new.flat_map(|line| named(line)) {
                    let now = state.tasks.iter().find(|task| task.id == id);
                    let at = found.iter().position(|task| task.id == id);
                    match (at, now) {
                        (Some(at), Some(now)) => found[at] = now.clone(),
                        (Some(at), None) => drop(found.remove(at)),
                        (None, Some(now)) => found.push(now.clone()),
                        (None, None) => {}
                    }
                }
            }
            None if matches!(approval::read(&state.epic), Ok(Some(_))) => found = Some(state.tasks),
            None => {}
        }
        before = log;
    }
    found
}

/// The criteria of the epic as the developer approved them: those of the first approved state, and
/// again those of each state whose new lines of the change log name the epic itself. `None` when
/// nothing is approved yet, or when the epic was approved without IDs: it has no lock.
pub fn approved_criteria(id: EpicId, states: &[State]) -> Option<Vec<epic::Criterion>> {
    let mut found: Option<Vec<epic::Criterion>> = None;
    let mut before = Vec::new();
    for state in states {
        let log = log(&state.epic);
        match &found {
            Some(_) => {
                if log
                    .iter()
                    .any(|line| !before.contains(line) && names_epic(line, id))
                {
                    found = Some(epic::read(id, &state.epic).0);
                }
            }
            None if matches!(approval::read(&state.epic), Ok(Some(_))) => {
                found = Some(epic::read(id, &state.epic).0);
            }
            None => {}
        }
        before = log;
    }
    found.filter(|criteria| !criteria.is_empty())
}

/// What new lines of the change log record for the epic itself.
pub fn recorded_epic(id: EpicId, before: &str, after: &str) -> bool {
    let old = log(before);
    log(after)
        .iter()
        .any(|line| !old.contains(line) && names_epic(line, id))
}

fn names_epic(line: &str, id: EpicId) -> bool {
    let names = line.split(": ").nth(1).unwrap_or_default();
    let words = names.split(|c: char| !c.is_alphanumeric());
    words.into_iter().any(|word| word == id.to_string())
}

/// How the criteria of the epic differ from the approved ones, each with the line in `epic.md`.
pub fn epic_differences(
    id: EpicId,
    approved: &[epic::Criterion],
    now: &[epic::Criterion],
) -> Vec<(usize, String)> {
    let mark = |manual: bool| if manual { "[manual]" } else { "without a mark" };
    let mut found = Vec::new();
    for old in approved {
        let name = format!("{id}-C{}", old.number);
        match now.iter().find(|new| new.number == old.number) {
            None => found.push((1, format!("criterion {name} was removed"))),
            Some(new) if new.manual != old.manual => found.push((
                new.line,
                format!(
                    "criterion {name} was {} and is {}",
                    mark(old.manual),
                    mark(new.manual)
                ),
            )),
            Some(new) if new.text != old.text => found.push((
                new.line,
                format!(
                    "criterion {name} said '{}' and says '{}'",
                    old.text, new.text
                ),
            )),
            Some(_) => {}
        }
    }
    for new in now {
        if approved.iter().all(|old| old.number != new.number) {
            let message = format!("criterion {id}-C{} is new: {}", new.number, new.text);
            found.push((new.line, message));
        }
    }
    found
}

/// The differences as mistakes of `epic check`.
pub fn epic_mistakes(
    id: EpicId,
    approved: &[epic::Criterion],
    now: &[epic::Criterion],
) -> Vec<Mistake> {
    let found = epic_differences(id, approved, now).into_iter();
    found
        .map(|(line, what)| {
            let advice = "; the criteria of the approved epic change only with the approval of \
                          the developer. `devflow epic update` shows the change, and \
                          `devflow epic update --approved <reason>` records it";
            (line, what + advice)
        })
        .collect()
}

/// The tasks that new lines of the change log name.
pub fn recorded(before: &str, after: &str) -> Vec<TaskId> {
    let old = log(before);
    let new = log(after);
    let new = new.iter().filter(|line| !old.contains(line));
    new.flat_map(|line| named(line)).collect()
}

fn log(epic: &str) -> Vec<String> {
    let visible = document::visible(epic);
    let lines = document::part(&visible, LOG).map_or(Vec::new(), |(_, lines)| lines);
    lines.iter().map(ToString::to_string).collect()
}

/// The tasks in `- 2026-12-21: T02, T03: the reason`. What the reason names is not recorded by it.
fn named(line: &str) -> Vec<TaskId> {
    let names = line.split(": ").nth(1).unwrap_or_default();
    let words = names.split(|c: char| !c.is_alphanumeric());
    words.filter_map(|word| word.parse().ok()).collect()
}

/// The text of `epic.md` with the record of these changes.
/// `of_epic` is the epic when its own criteria changed too.
pub fn record(
    epic: &str,
    date: &str,
    of_epic: Option<EpicId>,
    changes: &[Change],
    reason: &str,
) -> String {
    let names = of_epic.map(|id| id.to_string()).into_iter();
    let names: Vec<_> = names
        .chain(changes.iter().map(|change| change.id.to_string()))
        .collect();
    let point = format!("{date}: {}: {reason}", names.join(", "));
    document::with_point(epic, LOG, &point)
}

/// What is different in one task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub id: TaskId,
    /// One line for each difference.
    pub details: Vec<String>,
    /// The approved criteria that are gone or changed: what proved them proves nothing now.
    pub lost: Vec<Criterion>,
    /// The lines of the new and the changed criteria.
    pub unproven: Vec<usize>,
    /// The open tasks that wait for this one, also through another one.
    pub waiting: Vec<TaskId>,
    /// Why it must not change at all.
    pub closed: Option<Status>,
}

/// Every change. `committed` are the tasks of the last commit, whose status counts: the one in
/// `now` can be typed. What a task says about its documents is a note and no change.
pub fn between(epic: EpicId, approved: &[Task], committed: &[Task], now: &[Task]) -> Vec<Change> {
    let find = |tasks: &'_ [Task], id| tasks.iter().position(|task| task.id == id);
    let mut changes = Vec::new();
    for old in approved {
        let new = find(now, old.id).map(|at| &now[at]);
        let before = find(committed, old.id).map_or(old, |at| &committed[at]);
        let mut change = Change {
            id: old.id,
            details: Vec::new(),
            lost: Vec::new(),
            unproven: Vec::new(),
            // Those that waited for a removed one do so in the approved tasks.
            waiting: waiting(if new.is_some() { now } else { approved }, old.id),
            closed: match before.status {
                Status::Completed => Some(before.status),
                Status::Cancelled if new.is_none_or(|new| new.status != before.status) => {
                    Some(before.status)
                }
                _ => None,
            },
        };
        match new {
            Some(new) => {
                change.details = differences(old, before, new);
                for Difference { what, old, new } in of_criteria(epic, old, new) {
                    change.details.push(what);
                    change.lost.extend(old.cloned());
                    change.unproven.extend(new.map(|criterion| criterion.line));
                }
            }
            None => {
                change.details.push("removed".to_owned());
                change.lost.clone_from(&old.criteria);
            }
        }
        if !change.details.is_empty() {
            changes.push(change);
        }
    }
    for new in now {
        if find(approved, new.id).is_none() {
            let criteria = new.criteria.iter();
            let criteria = criteria.map(|c| format!("criterion C{}: {}", c.number, c.text));
            changes.push(Change {
                id: new.id,
                details: [format!("new: {}", new.name), format!("goal: {}", new.goal)]
                    .into_iter()
                    .chain(criteria)
                    .collect(),
                lost: Vec::new(),
                unproven: new.criteria.iter().map(|c| c.line).collect(),
                waiting: waiting(now, new.id),
                closed: None,
            });
        }
    }
    changes
}

/// What started or was cancelled and is not as the developer approved it. A tick is no change; it
/// says only that the criterion is proven.
pub fn mistakes(epic: EpicId, approved: &[Task], now: &[Task]) -> Vec<Mistake> {
    let mut mistakes = Vec::new();
    for old in approved {
        let Some(new) = now.iter().find(|task| task.id == old.id) else {
            mistakes.push((1, format!("task {} was approved and is gone", old.id)));
            continue;
        };
        if new.status == Status::Cancelled && old.status != Status::Cancelled {
            let message = format!("task {} is cancelled, and no reason is recorded", old.id);
            mistakes.push((new.line, message));
        }
        if new.status != Status::Planned {
            let found = of_criteria(epic, old, new).into_iter();
            mistakes
                .extend(found.map(|found| (found.new.map_or(new.line, |c| c.line), found.what)));
        }
    }
    for new in now {
        if new.status != Status::Planned && approved.iter().all(|old| old.id != new.id) {
            mistakes.push((new.line, format!("task {} was never approved", new.id)));
        }
    }
    for (_, message) in &mut mistakes {
        *message += "; the criteria of a started task change only with the approval of the \
                     developer. `devflow epic update` shows the change and records it";
    }
    mistakes
}

struct Difference<'a> {
    what: String,
    old: Option<&'a Criterion>,
    new: Option<&'a Criterion>,
}

fn of_criteria<'a>(epic: EpicId, old: &'a Task, new: &'a Task) -> Vec<Difference<'a>> {
    let name = |criterion: &Criterion| criteria::id(epic, old.id, criterion.number);
    let mut found = Vec::new();
    for before in &old.criteria {
        let after = new.criteria.iter().find(|c| c.number == before.number);
        let what = match after {
            None => "was removed".to_owned(),
            Some(after) if after.proof != before.proof => {
                format!("was {} and is {}", mark(before.proof), mark(after.proof))
            }
            Some(after) if after.text != before.text => {
                format!("said '{}' and says '{}'", before.text, after.text)
            }
            Some(_) => continue,
        };
        found.push(Difference {
            what: format!("criterion {} {what}", name(before)),
            old: Some(before),
            new: after,
        });
    }
    for after in &new.criteria {
        if old.criteria.iter().all(|c| c.number != after.number) {
            found.push(Difference {
                what: format!("criterion {} is new: {}", name(after), after.text),
                old: None,
                new: Some(after),
            });
        }
    }
    found
}

/// Everything but the criteria. `before` is the task in the last commit.
fn differences(old: &Task, before: &Task, new: &Task) -> Vec<String> {
    let list = |task: &Task| {
        let ids: Vec<_> = task.depends.iter().map(ToString::to_string).collect();
        ids.join(", ")
    };
    let mut details = Vec::new();
    for (field, old, new) in [
        ("name", &old.name, &new.name),
        ("depends", &list(old), &list(new)),
        ("goal", &old.goal, &new.goal),
        ("out of scope", &old.scope, &new.scope),
    ] {
        if old != new {
            details.push(format!("{field}: '{old}' -> '{new}'"));
        }
    }
    let is_cancelled = new.status == Status::Cancelled && old.status != Status::Cancelled;
    if is_cancelled || (is_closed(before.status) && before.status != new.status) {
        let from = if is_cancelled { old } else { before };
        details.push(format!("status: {} -> {}", from.status, new.status));
    }
    details
}

fn waiting(tasks: &[Task], id: TaskId) -> Vec<TaskId> {
    let open = tasks.iter().filter(|task| !is_closed(task.status));
    let entries: Vec<_> = open
        .map(|task| Entry {
            id: task.id,
            line: task.line,
            depends: &task.depends,
        })
        .collect();
    entries::waiting(&entries, id)
}

const fn mark(proof: ProofKind) -> &'static str {
    match proof {
        ProofKind::Task => "without a mark",
        ProofKind::Epic => "[epic]",
        ProofKind::Manual => "[manual]",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::tasks;

    fn epic() -> EpicId {
        "E03".parse().unwrap()
    }

    fn read(text: &str) -> Vec<Task> {
        tasks::read("tasks.md", epic(), text).unwrap()
    }

    fn task(id: &str, status: &str, depends: &str, criteria: &str) -> String {
        format!(
            "## {id} a\nstatus: {status} | issue: | branch: | pr: | depends: {depends}\n{criteria}"
        )
    }

    const CRITERIA: &str = "- [ ] E03-T01-C1: a\n- [ ] E03-T01-C2 [epic]: b\n";

    #[test]
    fn e05_t05_c2_every_change_of_a_locked_criterion_is_found() {
        let approved = task("T01", "planned", "none", CRITERIA);
        let found = |status: &str, criteria: &str| {
            let now = task("T01", status, "none", criteria);
            mistakes(epic(), &read(&approved), &read(&now))
        };
        assert_eq!(found("in_progress", CRITERIA), []);
        assert_eq!(found("in_progress", &CRITERIA.replace("[ ]", "[x]")), []);
        for (from, to, line, what) in [
            (": a", ": less", 3, "E03-T01-C1 said 'a'"),
            (
                "C1:",
                "C1 [manual]:",
                3,
                "E03-T01-C1 was without a mark and is [manual]",
            ),
            (
                " [epic]",
                "",
                4,
                "E03-T01-C2 was [epic] and is without a mark",
            ),
            ("- [ ] E03-T01-C1: a\n", "", 1, "E03-T01-C1 was removed"),
            (
                ": b\n",
                ": b\n- [ ] E03-T01-C3: c\n",
                5,
                "E03-T01-C3 is new",
            ),
        ] {
            let changed = CRITERIA.replace(from, to);
            for status in ["in_progress", "blocked", "verified", "completed"] {
                let mistakes = found(status, &changed);
                assert_eq!(mistakes.len(), 1, "{mistakes:?}");
                assert_eq!(mistakes[0].0, line, "{mistakes:?}");
                assert!(mistakes[0].1.contains(what), "{mistakes:?}");
            }
            // The lock begins with the start.
            assert_eq!(found("planned", &changed), []);
        }
        let gone = mistakes(epic(), &read(&approved), &[]);
        assert!(
            gone[0].1.contains("T01 was approved and is gone"),
            "{gone:?}"
        );
    }

    #[test]
    fn e05_t10_c1_a_change_names_what_drops_and_what_waits() {
        let approved = [
            task("T01", "planned", "none", CRITERIA),
            task("T02", "planned", "T01", ""),
            task("T03", "planned", "T02", ""),
            task("T04", "completed", "T01", ""),
        ]
        .concat();
        let approved = read(&approved);
        assert_eq!(between(epic(), &approved, &approved, &approved), []);
        let now = [
            task(
                "T01",
                "in_progress",
                "none",
                &CRITERIA.replace(": b", ": c"),
            ),
            task("T02", "planned", "T01", "Goal: more\nDocuments: README\n"),
            task("T04", "completed", "T01", ""),
            task("T05", "planned", "T02", "- [ ] E03-T05-C1: d\n"),
        ]
        .concat();
        let changes = between(epic(), &approved, &approved, &read(&now));
        let ids = |ids: &[TaskId]| ids.iter().map(ToString::to_string).collect::<String>();
        let found: Vec<_> = changes
            .iter()
            .map(|c| (c.id.to_string(), c.details.join("; "), ids(&c.waiting)))
            .collect();
        let expected = [
            (
                "T01",
                "criterion E03-T01-C2 said 'b' and says 'c'",
                "T02T05",
            ),
            ("T02", "goal: '' -> 'more'", "T05"),
            ("T03", "removed", ""),
            ("T05", "new: a; goal: ; criterion C1: d", ""),
        ];
        let expected = expected.map(|(a, b, c)| (a.to_owned(), b.to_owned(), c.to_owned()));
        assert_eq!(found, expected);
        assert_eq!(changes[0].lost.len(), 1);
        assert_eq!(changes[0].lost[0].number, 2);
        assert_eq!(changes[0].unproven, [4]);
    }

    #[test]
    fn e05_t10_c1_a_record_counts_for_the_tasks_that_it_names() {
        let state = |log: &str, criterion: &str| State {
            epic: format!("# E03 a\n\nStatus: accepted (2026-12-21)\n\n## Change log\n\n{log}"),
            tasks: read(
                &[
                    task(
                        "T01",
                        "planned",
                        "none",
                        &format!("- [ ] E03-T01-C1: {criterion}\n"),
                    ),
                    task(
                        "T02",
                        "planned",
                        "none",
                        &format!("- [ ] E03-T02-C1: {criterion}\n"),
                    ),
                ]
                .concat(),
            ),
        };
        let draft = State {
            epic: "# E03 a\n\nStatus: draft\n".to_owned(),
            tasks: Vec::new(),
        };
        let first = "- 2026-12-21: first draft, T02 is hard\n";
        let second = format!("{first}- 2026-12-22: T01: T02 needs it\n");
        let states = [
            draft,
            state(first, "a"),
            state(first, "b"),
            state(&second, "c"),
            state(&second, "d"),
        ];
        let approved = approved(states).unwrap();
        let texts: Vec<_> = approved
            .iter()
            .map(|task| &*task.criteria[0].text)
            .collect();
        assert_eq!(texts, ["c", "a"]);
        let named = recorded(&state(first, "a").epic, &state(&second, "a").epic);
        assert_eq!(named, [approved[0].id]);
        assert!(super::approved([]).is_none());
    }

    #[test]
    fn e05_t10_c3_a_closed_task_does_not_change() {
        let approved = read(&task("T01", "planned", "none", CRITERIA));
        let closed = |before: &str, now: &str, criteria: &str| {
            let before = read(&task("T01", before, "none", CRITERIA));
            let now = read(&task("T01", now, "none", criteria));
            let changes = between(epic(), &approved, &before, &now);
            changes.first().map(|change| change.closed)
        };
        let changed = CRITERIA.replace(": a", ": less");
        assert_eq!(closed("completed", "completed", CRITERIA), None);
        for (before, now, criteria, expected) in [
            ("completed", "completed", &*changed, Some(Status::Completed)),
            ("completed", "planned", &*changed, Some(Status::Completed)),
            ("completed", "planned", CRITERIA, Some(Status::Completed)),
            ("completed", "cancelled", CRITERIA, Some(Status::Completed)),
            ("cancelled", "planned", CRITERIA, Some(Status::Cancelled)),
            // This one was typed, and gets its reason now.
            ("cancelled", "cancelled", CRITERIA, None),
            ("planned", "cancelled", CRITERIA, None),
        ] {
            assert_eq!(
                closed(before, now, criteria),
                Some(expected),
                "{before} {now}"
            );
        }
        let now = read(&task("T01", "cancelled", "none", CRITERIA));
        let found = mistakes(epic(), &approved, &now);
        assert!(found[0].1.contains("no reason is recorded"), "{found:?}");
        let started = read(&task("T02", "in_progress", "none", ""));
        let found = mistakes(epic(), &[], &started);
        assert!(found[0].1.contains("T02 was never approved"), "{found:?}");
    }
}
