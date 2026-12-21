//! The rules of the tasks of an epic that no single line shows.

use super::criteria;
use super::entries::{self, Entry};
use crate::formats::tasks::{self, Criterion, ProofKind, Task, TaskId};
use crate::formats::terms::{EpicId, Mistake, Status};

/// Everything that is wrong in the text of the `tasks.md` of `epic`, in the order of its lines.
pub fn mistakes(epic: EpicId, text: &str) -> Vec<Mistake> {
    let (tasks, mut mistakes) = tasks::read_all(epic, text);
    for task in &tasks {
        let criteria = task.criteria.iter();
        let named = criteria.map(|c| {
            (
                c.line,
                format!("criterion {epic}-{}-C{}", task.id, c.number),
            )
        });
        mistakes.extend(entries::repeated(named, "the task"));
    }
    let entries: Vec<_> = tasks
        .iter()
        .map(|task| Entry {
            id: task.id,
            line: task.line,
            depends: &task.depends,
        })
        .collect();
    mistakes.extend(entries::mistakes("task", "this epic", &entries));
    mistakes.sort_by_key(|(line, _)| *line);
    mistakes
}

/// The name of the branch of a task, for example `feature/E03-T02-card`.
pub fn branch(epic: EpicId, task: &Task) -> String {
    format!("feature/{epic}-{}-{}", task.id, task.name)
}

/// The epic and the task that the name of a branch names.
pub fn of_branch(branch: &str) -> Option<(EpicId, TaskId)> {
    let mut parts = branch.strip_prefix("feature/")?.split('-');
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

/// Reads an ID such as `E03-T02`.
pub fn read_id(text: &str) -> Result<(EpicId, TaskId), String> {
    let parts = text
        .split_once('-')
        .ok_or(())
        .and_then(|(epic, task)| Ok((epic.parse().map_err(drop)?, task.parse().map_err(drop)?)));
    parts.map_err(|()| format!("'{text}' is not the ID of a task such as E03-T02"))
}

/// Whether nothing more happens in a task.
pub const fn is_closed(status: Status) -> bool {
    matches!(status, Status::Completed | Status::Cancelled)
}

/// The branch of the task that is open. `tasks` and `branches` are those of `can_start`.
pub fn open_branch(epic: EpicId, tasks: &[Task], branches: &[String]) -> Option<String> {
    let find = |id: TaskId| tasks.iter().find(|task| task.id == id);
    let of_tasks = branches.iter().filter(|name| {
        of_branch(name).is_some_and(|(of, id)| {
            of == epic && find(id).is_none_or(|task| !is_closed(task.status))
        })
    });
    let by_status = tasks
        .iter()
        .filter(|task| !matches!(task.status, Status::Planned) && !is_closed(task.status));
    let mut open = of_tasks
        .cloned()
        .chain(by_status.map(|task| branch(epic, task)));
    open.next()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next<'a> {
    /// A task is open on this branch.
    GoOn(String),
    Start(&'a Task),
    /// Every task is closed, and so the epic can be.
    Close,
    /// Tasks are left and none can start; the text says why.
    Stuck(String),
}

/// What comes next in the epic. `tasks` and `branches` are those of `can_start`.
pub fn next<'a>(epic: EpicId, tasks: &'a [Task], branches: &[String]) -> Next<'a> {
    if let Some(branch) = open_branch(epic, tasks, branches) {
        return Next::GoOn(branch);
    }
    let mut reason = None;
    for task in tasks.iter().filter(|task| !is_closed(task.status)) {
        match can_start(epic, tasks, task.id, branches) {
            Ok(()) => return Next::Start(task),
            Err(why) => reason = reason.or(Some(why)),
        }
    }
    reason.map_or(Next::Close, Next::Stuck)
}

/// Why the task `id` cannot start. `tasks` are those on the branch of the epic: there a task is
/// completed only together with its merge. `branches` are all that start with `feature/`; an
/// open task says so on its own branch and not on the one of the epic.
pub fn can_start(
    epic: EpicId,
    tasks: &[Task],
    id: TaskId,
    branches: &[String],
) -> Result<(), String> {
    let find = |id: TaskId| tasks.iter().find(|task| task.id == id);
    let Some(task) = find(id) else {
        return Err(format!("task {id} is not in epic {epic}."));
    };
    let own = branch(epic, task);
    if is_closed(task.status) {
        return Err(format!(
            "task {epic}-{id} is {}, and that is final; more work is a new task.",
            task.status
        ));
    }
    if branches.contains(&own) {
        return Err(format!(
            "task {epic}-{id} has a branch already. Go on there: `git switch {own}`."
        ));
    }
    if let Some(open) = open_branch(epic, tasks, branches) {
        return Err(format!(
            "only one task is open at a time, and {open} is not finished. Go on there: \
             `git switch {open}`."
        ));
    }
    let status = |id| find(id).map_or(Status::Planned, |task| task.status);
    let waits_for = task.depends.iter().map(|id| (id, status(*id)));
    let waits_for = waits_for.filter(|(_, status)| *status != Status::Completed);
    let waits_for: Vec<_> = waits_for.map(|(id, s)| format!("{id} ({s})")).collect();
    if !waits_for.is_empty() {
        return Err(format!(
            "task {epic}-{id} depends on tasks that are not completed: {}.",
            waits_for.join(", ")
        ));
    }
    Ok(())
}

/// The criteria of started tasks that are not as the developer approved them. A tick is no
/// change; it says only that the criterion is proven.
pub fn unlocked(epic: EpicId, approved: &[Task], now: &[Task]) -> Vec<Mistake> {
    let mut mistakes = Vec::new();
    for old in approved {
        let Some(new) = now.iter().find(|task| task.id == old.id) else {
            mistakes.push((1, format!("task {} was approved and is gone", old.id)));
            continue;
        };
        if new.status == Status::Planned {
            continue;
        }
        let name = |criterion: &Criterion| criteria::id(epic, old.id, criterion.number);
        for before in &old.criteria {
            let after = new.criteria.iter().find(|c| c.number == before.number);
            let (line, what) = match after {
                None => (new.line, "was removed".to_owned()),
                Some(after) if after.proof != before.proof => (
                    after.line,
                    format!("was {} and is {}", mark(before.proof), mark(after.proof)),
                ),
                Some(after) if after.text != before.text => {
                    (after.line, format!("said '{}'", before.text))
                }
                Some(_) => continue,
            };
            mistakes.push((line, format!("criterion {} {what}", name(before))));
        }
        for after in &new.criteria {
            if !old.criteria.iter().any(|c| c.number == after.number) {
                let message = format!("criterion {} is new", name(after));
                mistakes.push((after.line, message));
            }
        }
    }
    for (_, message) in &mut mistakes {
        *message += "; the criteria of a started task change only with the approval of the \
                     developer";
    }
    mistakes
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

    /// Tasks in order, one per entry: the ID and what it depends on.
    fn tasks(tasks: &[(&str, &str)]) -> String {
        let mut text = "# E03 payment: tasks\n".to_owned();
        for (id, depends) in tasks {
            text += &format!(
                "## {id} name\nstatus: planned | issue: | branch: | pr: | depends: {depends}\n\
                 Goal: a\n- [ ] E03-{id}-C1: b\nOut of scope: c\nDocuments: none\n"
            );
        }
        text
    }

    fn found(text: &str) -> Vec<String> {
        let mistakes = mistakes("E03".parse().unwrap(), text).into_iter();
        mistakes
            .map(|(line, text)| format!("{line}: {text}"))
            .collect()
    }

    #[test]
    fn e04_t03_c1_every_missing_part_is_named_with_its_line() {
        let text = tasks(&[("T01", "none"), ("T02", "T01")]);
        assert_eq!(found(&text), [""; 0]);
        for (from, to, expected) in [
            ("Goal: a", "", "2: task T01 has no goal"),
            ("Goal: a", "Goal:", "2: task T01 has no goal"),
            ("Out of scope: c", "", "2: task T01 has no limits"),
            ("Documents: none", "", "2: task T01 has no documents"),
            ("- [ ] E03-T01-C1: b", "", "2: task T01 has no criterion"),
            (
                "E03-T01-C1",
                "E03-T02-C1",
                "5: criterion E03-T02-C1 does not belong to E03-T01",
            ),
            (
                "E03-T01-C1",
                "E02-T01-C1",
                "5: criterion E02-T01-C1 does not belong to E03-T01",
            ),
            ("E03-T01-C1: b", "E03-T01: b", "5: broken criterion"),
            (
                "- [ ] E03-T01-C1: b\n",
                "- [ ] E03-T01-C1: b\n- [ ] E03-T01-C1: d\n",
                "6: criterion E03-T01-C1 is in the task twice; the first is in line 5",
            ),
            (
                "## T02 name",
                "## T01 name",
                "8: task T01 is in this epic twice",
            ),
        ] {
            let mut broken = text.replacen(from, to, 1);
            if to == "## T01 name" {
                broken = broken.replace("E03-T02", "E03-T01");
            }
            let found = found(&broken);
            assert_eq!(found.len(), 1, "{found:?}");
            assert!(found[0].starts_with(expected), "{found:?}");
        }
    }

    #[test]
    fn e04_t03_c2_unknown_dependencies_and_cycles_are_named() {
        let text = tasks(&[("T01", "T02"), ("T02", "T01, T07")]);
        assert_eq!(
            found(&text),
            [
                "3: tasks wait for each other: T01 -> T02 -> T01",
                "9: task T02 depends on T07, which is not in this epic",
            ]
        );
    }

    #[test]
    fn all_mistakes_come_in_one_run_and_each_once() {
        let text = "\
## T1 name
status: planned | issue: | branch: | pr: | depends: none
Goal: a
- [ ] E03-T01-C1: b
Documents: none
## T02
Goal: a
- [ ] E03-T02-C1: b
Out of scope: c
Documents: none
## T03 name

status: planned | issue: | branch: | pr: | depends: T02
Goal: a
what is this
";
        let starts = [
            "1: broken task heading '## T1 name'",
            "1: the task has no limits",
            "6: broken task heading '## T02'",
            "7: expected 'status:",
            "11: task T03 has no limits",
            "11: task T03 has no documents",
            "11: task T03 has no criterion",
            "12: expected 'status:",
            "15: line not understood: 'what is this'",
        ];
        let found = found(text);
        assert_eq!(found.len(), starts.len(), "{found:#?}");
        for (found, start) in found.iter().zip(starts) {
            assert!(found.starts_with(start), "{found} / {start}");
        }
        assert_eq!(
            super::mistakes("E03".parse().unwrap(), "# E03 payment\n").len(),
            1
        );
    }

    fn read(text: &str) -> Vec<Task> {
        tasks::read("tasks.md", "E03".parse().unwrap(), text).unwrap()
    }

    fn task(id: &str, status: &str, depends: &str, criteria: &str) -> String {
        format!(
            "## {id} a\nstatus: {status} | issue: | branch: | pr: | depends: {depends}\n{criteria}"
        )
    }

    #[test]
    fn e05_t05_c1_a_task_starts_only_when_nothing_is_open_or_missing() {
        let text = [
            task("T01", "completed", "none", ""),
            task("T02", "cancelled", "none", ""),
            task("T03", "planned", "T01", ""),
            task("T04", "planned", "T01, T02, T03", ""),
        ]
        .concat();
        let start = |text: &str, id: &str, branches: &[&str]| {
            let branches: Vec<_> = branches.iter().map(ToString::to_string).collect();
            can_start(
                "E03".parse().unwrap(),
                &read(text),
                id.parse().unwrap(),
                &branches,
            )
        };
        let closed = ["feature/E03-T01-a", "feature/E02-T09-x", "feature/other"];
        assert_eq!(start(&text, "T03", &closed), Ok(()));
        for (id, branches, why) in [
            ("T09", &[][..], "T09 is not in epic E03"),
            ("T01", &[], "E03-T01 is completed"),
            (
                "T03",
                &["feature/E03-T03-a"],
                "git switch feature/E03-T03-a",
            ),
            (
                "T03",
                &["feature/E03-T04-a"],
                "feature/E03-T04-a is not finished",
            ),
            (
                "T03",
                &["feature/E03-T08-a"],
                "feature/E03-T08-a is not finished",
            ),
            ("T04", &[], "T02 (cancelled), T03 (planned)."),
        ] {
            let message = start(&text, id, branches).unwrap_err();
            assert!(message.contains(why), "{message}");
        }
        // A blocked task is open too.
        let text = text.replace("cancelled", "blocked");
        let message = start(&text, "T03", &[]).unwrap_err();
        assert!(
            message.contains("feature/E03-T02-a is not finished"),
            "{message}"
        );
        assert_eq!(
            read_id("E03-T02").map(|(e, t)| format!("{e}{t}")),
            Ok("E03T02".to_owned())
        );
        for text in ["E03", "T02", "E3-T02", "E03-T02-C1", ""] {
            assert!(read_id(text).is_err(), "{text}");
        }
    }

    #[test]
    fn e05_t09_c3_the_next_task_is_the_first_without_an_open_dependency() {
        let text = [
            task("T01", "completed", "none", ""),
            task("T02", "planned", "T03", ""),
            task("T03", "planned", "T01", ""),
            task("T04", "planned", "none", ""),
        ]
        .concat();
        let next = |text: &str, branches: &[&str]| {
            let branches: Vec<_> = branches.iter().map(ToString::to_string).collect();
            match super::next("E03".parse().unwrap(), &read(text), &branches) {
                Next::GoOn(branch) => branch,
                Next::Start(task) => task.id.to_string(),
                Next::Close => "close".to_owned(),
                Next::Stuck(reason) => reason,
            }
        };
        assert_eq!(next(&text, &["feature/E03-T01-a"]), "T03");
        let open = "feature/E03-T04-a";
        assert_eq!(next(&text, &[open]), open);
        assert_eq!(next(&text.replace("planned", "completed"), &[]), "close");
        assert_eq!(next(&text.replace("planned", "cancelled"), &[]), "close");
        let stuck = task("T01", "cancelled", "none", "") + &task("T02", "planned", "T01", "");
        assert!(next(&stuck, &[]).contains("E03-T02 depends on"));
    }

    #[test]
    fn e05_t05_c2_every_change_of_a_locked_criterion_is_found() {
        let criteria = "- [ ] E03-T01-C1: a\n- [ ] E03-T01-C2 [epic]: b\n";
        let approved = task("T01", "planned", "none", criteria);
        let found = |status: &str, criteria: &str| {
            let now = task("T01", status, "none", criteria);
            unlocked("E03".parse().unwrap(), &read(&approved), &read(&now))
        };
        assert_eq!(found("in_progress", criteria), []);
        assert_eq!(found("in_progress", &criteria.replace("[ ]", "[x]")), []);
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
            let changed = criteria.replace(from, to);
            for status in [
                "in_progress",
                "blocked",
                "verified",
                "completed",
                "cancelled",
            ] {
                let mistakes = found(status, &changed);
                assert_eq!(mistakes.len(), 1, "{mistakes:?}");
                assert_eq!(mistakes[0].0, line, "{mistakes:?}");
                assert!(mistakes[0].1.contains(what), "{mistakes:?}");
            }
            // The lock begins with the start.
            assert_eq!(found("planned", &changed), []);
        }
        let gone = unlocked("E03".parse().unwrap(), &read(&approved), &[]);
        assert!(
            gone[0].1.contains("T01 was approved and is gone"),
            "{gone:?}"
        );
    }
}
