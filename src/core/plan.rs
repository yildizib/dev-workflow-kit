//! The rules of a plan that no single line shows.

use crate::formats::plan::{self, Epic, Mistake, Plan};
use crate::formats::terms::EpicId;

/// Everything that is wrong in the text of a `plan.md`, in the order of its lines.
pub fn mistakes(text: &str) -> Vec<Mistake> {
    let (plan, mut mistakes) = plan::read_all(text);
    mistakes.extend(repeated(&plan));
    mistakes.extend(unknown_dependencies(&plan));
    mistakes.extend(cycles(&plan));
    mistakes.sort_by_key(|(line, _)| *line);
    mistakes
}

fn epics(plan: &Plan) -> impl Iterator<Item = &Epic> {
    plan.releases.iter().flat_map(|release| &release.epics)
}

fn find(plan: &Plan, id: EpicId) -> Option<&Epic> {
    epics(plan).find(|epic| epic.id == id)
}

/// Releases and epics whose version or ID is used before.
fn repeated(plan: &Plan) -> Vec<Mistake> {
    let releases = plan.releases.iter().filter(|r| !r.version.is_empty());
    let named = releases
        .map(|release| (release.line, format!("release {}", release.version)))
        .chain(epics(plan).map(|epic| (epic.line, format!("epic {}", epic.id))));
    let mut seen: Vec<Mistake> = Vec::new();
    let mut mistakes = Vec::new();
    for (line, name) in named {
        if let Some((first, _)) = seen.iter().find(|(_, other)| *other == name) {
            let message = format!("{name} is in the plan twice; the first is in line {first}");
            mistakes.push((line, message));
        } else {
            seen.push((line, name));
        }
    }
    mistakes
}

fn unknown_dependencies(plan: &Plan) -> Vec<Mistake> {
    let mut mistakes = Vec::new();
    for epic in epics(plan) {
        for id in &epic.depends {
            if find(plan, *id).is_none() {
                let message = format!("epic {} depends on {id}, which is not in the plan", epic.id);
                mistakes.push((epic.line + 1, message));
            }
        }
    }
    mistakes
}

/// At least one cycle of every group of epics that wait for each other.
fn cycles(plan: &Plan) -> Vec<Mistake> {
    let (mut done, mut found) = (Vec::new(), Vec::new());
    for epic in epics(plan) {
        follow(plan, epic, &mut Vec::new(), &mut done, &mut found);
    }
    found
}

/// Follows the dependencies of `epic`. `path` are the epics on the way to it.
fn follow<'a>(
    plan: &'a Plan,
    epic: &'a Epic,
    path: &mut Vec<&'a Epic>,
    done: &mut Vec<EpicId>,
    found: &mut Vec<Mistake>,
) {
    if let Some(start) = path.iter().position(|other| other.id == epic.id) {
        let ids = path[start..].iter().chain([&epic]);
        let circle: Vec<_> = ids.map(|epic| epic.id.to_string()).collect();
        let message = format!("epics wait for each other: {}", circle.join(" -> "));
        found.push((path[start].line + 1, message));
        return;
    }
    if done.contains(&epic.id) {
        return;
    }
    path.push(epic);
    for id in &epic.depends {
        if let Some(next) = find(plan, *id) {
            follow(plan, next, path, done, found);
        }
    }
    path.pop();
    done.push(epic.id);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plan in order, with one epic per entry: its ID and what it depends on.
    fn plan(epics: &[(&str, &str)]) -> String {
        let mut text = "## Release 0.1.0: first\nMust have:\n- it works\n".to_owned();
        for (id, depends) in epics {
            text += &format!(
                "### {id} name\nstatus: planned | depends: {depends}\nGoal: a\nOut of scope: b\n"
            );
        }
        text
    }

    fn found(text: &str) -> Vec<String> {
        let lines = mistakes(text).into_iter();
        lines
            .map(|(line, text)| format!("{line}: {text}"))
            .collect()
    }

    #[test]
    fn a_plan_in_order_has_no_mistake() {
        let text = plan(&[("E01", "none"), ("E03", "E01"), ("E02", "E01, E03")]);
        assert_eq!(found(&text), [""; 0]);
        let own = include_str!("../../docs/plan/plan.md");
        assert_eq!(found(own), [""; 0]);
    }

    #[test]
    fn e04_t01_c1_every_missing_part_is_named_with_its_line() {
        let text = plan(&[("E01", "none"), ("E02", "none")]);
        for (from, to, expected) in [
            ("- it works\n", "- \n", "1: the release has no must-have"),
            ("Must have:\n", "", "1: the release has no must-have"),
            ("Goal: a", "", "4: epic E01 has no goal"),
            ("Goal: a", "Goal: ", "4: epic E01 has no goal"),
            ("Out of scope: b", "", "4: epic E01 has no limits"),
            ("### E02 name", "### E02 a name", "8: broken epic heading"),
            ("### E02 name", "### E2 name", "8: broken epic heading"),
            (
                "### E02 name",
                "### E01 name",
                "8: epic E01 is in the plan twice; the first is in line 4",
            ),
        ] {
            let broken = text.replacen(from, to, 1);
            let found = found(&broken);
            assert_eq!(found.len(), 1, "{found:?}");
            assert!(found[0].starts_with(expected), "{found:?}");
        }
    }

    #[test]
    fn a_release_is_in_the_plan_once() {
        let text = plan(&[("E01", "none")]);
        let twice = format!("{text}{}", text.replace("E01", "E02"));
        assert_eq!(
            found(&twice),
            ["8: release 0.1.0 is in the plan twice; the first is in line 1"]
        );
    }

    #[test]
    fn a_plan_without_a_release_is_a_mistake() {
        for text in ["", "# Plan\n\n## release 0.1.0: first\n"] {
            let found = found(text);
            assert_eq!(found.len(), 1, "{found:?}");
            assert!(
                found[0].starts_with("1: the plan has no release"),
                "{found:?}"
            );
        }
    }

    #[test]
    fn e04_t01_c2_an_unknown_dependency_is_named() {
        let text = plan(&[("E01", "none"), ("E02", "E01, E07")]);
        assert_eq!(
            found(&text),
            ["9: epic E02 depends on E07, which is not in the plan"]
        );
    }

    #[test]
    fn e04_t01_c2_a_cycle_is_shown() {
        for (epics, expected) in [
            (
                &[("E01", "E01")][..],
                &["5: epics wait for each other: E01 -> E01"][..],
            ),
            (
                &[
                    ("E01", "none"),
                    ("E02", "E01, E04"),
                    ("E03", "E02"),
                    ("E04", "E03"),
                ],
                &["9: epics wait for each other: E02 -> E04 -> E03 -> E02"],
            ),
            (
                &[("E01", "E02"), ("E02", "E03"), ("E03", "E02")],
                &["9: epics wait for each other: E02 -> E03 -> E02"],
            ),
            (
                &[
                    ("E01", "E02"),
                    ("E02", "E01"),
                    ("E03", "E04"),
                    ("E04", "E03"),
                ],
                &[
                    "5: epics wait for each other: E01 -> E02 -> E01",
                    "13: epics wait for each other: E03 -> E04 -> E03",
                ],
            ),
        ] {
            assert_eq!(found(&plan(epics)), expected);
        }
    }

    #[test]
    fn e04_t01_c3_all_mistakes_come_in_one_run_and_each_once() {
        let text = "\
## Release 0.1: first
Must have:
- it works
### E1 name
status: planned | depends: none
Goal: a
### E02 a name
status: started | depends: none
Out of scope: b
### E03 name

status: planned | depends: E02
Goal: a
Out of scope: b
what is this
## Later
### E04 name
status: planned | depends: E03, E09
Goal: a
Out of scope: b
### E05 name
Goal: a
Out of scope: b
";
        let starts = [
            "1: broken release heading",
            "4: broken epic heading '### E1 name'",
            "4: the epic has no limits",
            "7: broken epic heading '### E02 a name'",
            "7: epic E02 has no goal",
            "8: unknown status 'started'",
            "11: expected 'status:",
            "15: line not understood: 'what is this'",
            "17: epic E04 is not under a release",
            "18: epic E04 depends on E09",
            "22: expected 'status:",
        ];
        let found = found(text);
        assert_eq!(found.len(), starts.len(), "{found:#?}");
        for (found, start) in found.iter().zip(starts) {
            assert!(found.starts_with(start), "{found} / {start}");
        }
    }
}
