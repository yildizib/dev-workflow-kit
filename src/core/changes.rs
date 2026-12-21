//! What differs between two plans, and whether the difference is written down (product document,
//! 6.7).

use crate::formats::document;
use crate::formats::plan::{self, Epic, Plan, Release};
use crate::formats::terms::{EpicId, Mistake, Status};

const LOG: &str = "Change log";

/// What is different in one epic or one release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// How the change log names it: `E05`, or `0.1.0` for a release.
    pub name: String,
    /// Its line in the new plan; the first one when it was removed.
    pub line: usize,
    /// One line for each difference.
    pub details: Vec<String>,
    /// The epics that wait for it, also through another one.
    pub needed_by: Vec<EpicId>,
    /// Why it must not change at all.
    pub closed: Option<Status>,
    /// A changed note is small; the agent writes it without an approval.
    pub is_small: bool,
}

/// Every change, the releases first. A status is no change, because only commands write it; the
/// one of a closed epic is, because it is final.
pub fn between(before: &Plan, after: &Plan) -> Vec<Change> {
    let mut changes = Vec::new();
    let release = |plan: &'_ Plan, version: &str| {
        let mut releases = plan.releases.iter();
        releases.position(|release| release.version == version)
    };
    for old in &before.releases {
        let new = release(after, &old.version).map(|at| &after.releases[at]);
        changes.extend(of_release(old, new));
    }
    for new in &after.releases {
        if release(before, &new.version).is_none() {
            let details = vec![format!("new: {}", new.title), must_have(new)];
            changes.push(change(&new.version, new.line, details));
        }
    }
    for (old, version) in epics(before) {
        let new = epics(after).find(|(new, _)| new.id == old.id);
        let mut details = match new {
            Some((new, now)) => differences(old, version, new, now),
            None => vec![format!("removed; it was in release {version}")],
        };
        let mut is_small = false;
        if let Some((new, _)) = new.filter(|(new, _)| new.notes != old.notes) {
            is_small = details.is_empty();
            details.extend(difference("notes", &old.notes, &new.notes));
        }
        if !details.is_empty() {
            let line = new.map_or(1, |(new, _)| new.line);
            // Those that waited for a removed one do so in the old plan.
            let plan = if new.is_some() { after } else { before };
            let is_closed = matches!(old.status, Status::Completed | Status::Cancelled);
            changes.push(Change {
                needed_by: waiting(plan, old.id),
                closed: is_closed.then_some(old.status),
                is_small,
                ..change(&old.id.to_string(), line, details)
            });
        }
    }
    for (new, version) in epics(after) {
        if epics(before).all(|(old, _)| old.id != new.id) {
            let details = vec![
                format!("new: {}, in release {version}", new.name),
                format!("goal: {}", new.goal),
            ];
            changes.push(Change {
                needed_by: waiting(after, new.id),
                ..change(&new.id.to_string(), new.line, details)
            });
        }
    }
    changes
}

/// The changes that need a record and have none: no new line of the change log names them.
pub fn unrecorded<'a>(before: &str, after: &str, changes: &'a [Change]) -> Vec<&'a Change> {
    let (before, after) = (document::visible(before), document::visible(after));
    let old = document::part(&before, LOG).map_or(Vec::new(), |(_, lines)| lines);
    let mut new = document::part(&after, LOG).map_or(Vec::new(), |(_, lines)| lines);
    new.retain(|line| !old.contains(line));
    let is_named = |name: &str| {
        let is_other = |c: char| !c.is_alphanumeric() && c != '.';
        let mut words = new.iter().flat_map(|line| line.split(is_other));
        words.any(|word| word.trim_matches('.') == name)
    };
    let changes = changes.iter();
    changes
        .filter(|change| !change.is_small && !is_named(&change.name))
        .collect()
}

/// What is wrong in a plan whose approved state is `before`.
pub fn mistakes(before: &str, after: &str) -> Vec<Mistake> {
    let changes = between(&plan::read_all(before).0, &plan::read_all(after).0);
    let closed = changes.iter().filter_map(|change| {
        let status = change.closed?;
        let message = format!(
            "{} is {status}, so it does not change any more; plan a new epic instead. Different \
             from the approved plan: {}",
            change.name,
            change.details.join("; ")
        );
        Some((change.line, message))
    });
    let mut mistakes: Vec<_> = closed.collect();
    for change in unrecorded(before, after, &changes) {
        if change.closed.is_none() {
            let message = format!(
                "{} differs from the approved plan, and no new line under '## {LOG}' names it. \
                 `devflow plan change` shows the change and records it",
                change.name
            );
            mistakes.push((change.line, message));
        }
    }
    mistakes.sort_by_key(|(line, _)| *line);
    mistakes
}

/// The text with the record of these changes.
pub fn record(text: &str, date: &str, changes: &[&Change], reason: &str) -> String {
    let names: Vec<_> = changes.iter().map(|change| &*change.name).collect();
    let point = format!("{date}: {}: {reason}", names.join(", "));
    document::with_point(text, LOG, &point)
}

fn change(name: &str, line: usize, details: Vec<String>) -> Change {
    Change {
        name: name.to_owned(),
        line,
        details,
        needed_by: Vec::new(),
        closed: None,
        is_small: false,
    }
}

/// Every epic with the version of its release.
fn epics(plan: &Plan) -> impl Iterator<Item = (&Epic, &str)> {
    let releases = plan.releases.iter();
    releases.flat_map(|release| release.epics.iter().map(|epic| (epic, &*release.version)))
}

fn of_release(old: &Release, new: Option<&Release>) -> Option<Change> {
    let Some(new) = new else {
        let details = vec![format!("removed; it was: {}", old.title)];
        return Some(change(&old.version, 1, details));
    };
    let mut details = Vec::new();
    details.extend(difference("title", &old.title, &new.title));
    if old.must_have != new.must_have {
        details.push(format!("before, {}", must_have(old)));
        details.push(format!("now, {}", must_have(new)));
    }
    // Only epics that stay in the release can change places.
    let order = |release: &Release, other: &Release| {
        let is_in_both = |epic: &&Epic| other.epics.iter().any(|other| other.id == epic.id);
        let ids = release.epics.iter().filter(is_in_both);
        list(&ids.map(|epic| epic.id).collect::<Vec<_>>())
    };
    details.extend(difference("order", &order(old, new), &order(new, old)));
    (!details.is_empty()).then(|| change(&old.version, new.line, details))
}

fn must_have(release: &Release) -> String {
    format!("must have: {}", release.must_have.join("; "))
}

/// Everything but the notes.
fn differences(old: &Epic, version: &str, new: &Epic, now: &str) -> Vec<String> {
    let (depends, depends_now) = (list(&old.depends), list(&new.depends));
    let mut details: Vec<_> = [
        ("name", &*old.name, &*new.name),
        ("release", version, now),
        ("depends", &depends, &depends_now),
        ("goal", &old.goal, &new.goal),
        ("out of scope", &old.scope, &new.scope),
    ]
    .into_iter()
    .filter_map(|(field, old, new)| difference(field, old, new))
    .collect();
    if matches!(old.status, Status::Completed | Status::Cancelled) {
        details.extend(difference("status", old.status.name(), new.status.name()));
    }
    details
}

fn difference(field: &str, old: &str, new: &str) -> Option<String> {
    (old != new).then(|| format!("{field}: '{old}' -> '{new}'"))
}

/// The epics that wait for `id`, also through another one, in the order of the plan.
fn waiting(plan: &Plan, id: EpicId) -> Vec<EpicId> {
    let mut found = vec![id];
    loop {
        let next = epics(plan).map(|(epic, _)| epic).find(|epic| {
            !found.contains(&epic.id) && epic.depends.iter().any(|id| found.contains(id))
        });
        let Some(next) = next else { break };
        found.push(next.id);
    }
    let all = epics(plan).map(|(epic, _)| epic.id);
    all.filter(|other| *other != id && found.contains(other))
        .collect()
}

/// `none`, or the IDs as the plan writes them.
fn list(ids: &[EpicId]) -> String {
    let ids: Vec<_> = ids.iter().map(ToString::to_string).collect();
    match ids.is_empty() {
        true => "none".to_owned(),
        false => ids.join(", "),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAN: &str = "\
Status: accepted (2026-12-21)
## Release 0.1.0: first
Must have:
- it works
### E01 start
status: completed | depends: none
Goal: a
Out of scope: b
### E02 card
status: planned | depends: E01
Goal: a
Out of scope: b
### E03 refund
status: planned | depends: E02
Goal: a
Out of scope: b
### E04 report
status: planned | depends: E03
Goal: a
Out of scope: b
## Change log
- 2026-12-01: E02: old
";

    fn changes(after: &str) -> Vec<Change> {
        between(&plan::read_all(PLAN).0, &plan::read_all(after).0)
    }

    #[test]
    fn e04_t08_c1_every_difference_is_shown_with_the_epics_that_wait() {
        let e02 = "### E02 card\nstatus: planned | depends: E01\nGoal: a\nOut of scope: b\n";
        let release = "## Release 0.2.0: more\nMust have:\n- c\n";
        for (from, to, name, detail, needed_by) in [
            (
                "card",
                "cards",
                "E02",
                "name: 'card' -> 'cards'",
                "E03, E04",
            ),
            (
                "depends: E02",
                "depends: E01",
                "E03",
                "depends: 'E02' -> 'E01'",
                "E04",
            ),
            (
                e02,
                "",
                "E02",
                "removed; it was in release 0.1.0",
                "E03, E04",
            ),
            (
                "- it works",
                "- it runs",
                "0.1.0",
                "now, must have: it runs",
                "none",
            ),
            (
                ": first",
                ": second",
                "0.1.0",
                "title: 'first' -> 'second'",
                "none",
            ),
            (
                "## Change log",
                "### E05 new\nstatus: planned | depends: E01\nGoal: c\nOut of scope: d\n## Change log",
                "E05",
                "new: new, in release 0.1.0",
                "none",
            ),
            (
                "### E04",
                &format!("{release}### E04"),
                "E04",
                "release: '0.1.0' -> '0.2.0'",
                "none",
            ),
            (
                "## Change log",
                &format!("{release}## Change log"),
                "0.2.0",
                "new: more",
                "none",
            ),
        ] {
            let found = changes(&PLAN.replacen(from, to, 1));
            let change = found.iter().find(|change| change.name == name).unwrap();
            assert!(change.details.iter().any(|d| d == detail), "{change:?}");
            assert_eq!(list(&change.needed_by), needed_by);
            assert!(!change.is_small && change.closed.is_none());
        }
        let moved = PLAN
            .replacen(e02, "", 1)
            .replacen("### E04", &format!("{e02}### E04"), 1);
        let found = changes(&moved);
        let expected = "order: 'E01, E02, E03, E04' -> 'E01, E03, E02, E04'";
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].details, [expected]);
    }

    #[test]
    fn a_status_is_no_change_and_a_note_is_a_small_one() {
        assert_eq!(changes(PLAN), []);
        assert_eq!(changes(&PLAN.replace("planned", "in_progress")), []);
        let text = PLAN.replacen("### E03", "Notes: more\n### E03", 1);
        assert!(changes(&text)[0].is_small);
        assert_eq!(mistakes(PLAN, &text), []);
    }

    #[test]
    fn e04_t08_c2_a_closed_epic_does_not_change() {
        for (from, to) in [
            ("### E01 start", "### E01 begin"),
            ("completed", "planned"),
            ("### E02", "Notes: more\n### E02"),
        ] {
            let text = PLAN.replacen(from, to, 1) + "- 2026-12-21: E01: we want it\n";
            let found = mistakes(PLAN, &text);
            assert_eq!(found.len(), 1, "{found:?}");
            assert_eq!(found[0].0, 5);
            assert!(found[0].1.starts_with("E01 is completed, so"), "{found:?}");
        }
        let cancelled = PLAN.replacen("planned", "cancelled", 1);
        let changed = cancelled.replacen("E02 card", "E02 cards", 1);
        let found = mistakes(&cancelled, &changed);
        assert!(found[0].1.starts_with("E02 is cancelled, so"), "{found:?}");
    }

    #[test]
    fn e04_t08_c3_a_change_needs_a_new_line_that_names_it() {
        let changed =
            PLAN.replacen("E02 card", "E02 cards", 1)
                .replacen("E04 report", "E04 reports", 1);
        // The old line about E02 does not count.
        let lines =
            |text: &str| -> Vec<_> { mistakes(PLAN, text).iter().map(|(line, _)| *line).collect() };
        assert_eq!(lines(&changed), [9, 17]);
        assert_eq!(lines(&format!("{changed}- 2026-12-21: E02: why\n")), [17]);
        assert_eq!(lines(&format!("{changed}- E020 and E041\n")), [9, 17]);
        assert_eq!(lines(&format!("{changed}- names of E02, E04.\n")), [0; 0]);
        let found = changes(&changed);
        let recorded = record(&changed, "2026-12-21", &[&found[0], &found[1]], "why");
        assert!(recorded.ends_with(": old\n- 2026-12-21: E02, E04: why\n"));
        assert_eq!(lines(&recorded), [0; 0]);
        // A release is named by its version.
        let changed = PLAN.replacen(": first", ": second", 1);
        assert_eq!(lines(&changed), [2]);
        assert_eq!(
            lines(&format!("{changed}- the title of release 0.1.0.\n")),
            [0; 0]
        );
    }
}
