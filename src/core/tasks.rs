//! The rules of the tasks of an epic that no single line shows.

use super::entries::{self, Entry};
use crate::formats::tasks;
use crate::formats::terms::{EpicId, Mistake};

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
}
