//! What epics and tasks have in common: each has an ID and waits for others.

use std::fmt::Display;

use crate::formats::terms::Mistake;

/// An epic of a plan or a task of an epic.
pub struct Entry<'a, Id> {
    pub id: Id,
    /// The line of its heading. Its dependencies are in the next one.
    pub line: usize,
    pub depends: &'a [Id],
}

/// Repeated IDs, unknown dependencies and cycles. `kind` is "epic" or "task", `place` the
/// name of what holds them.
pub fn mistakes<Id: Copy + Eq + Display>(
    kind: &str,
    place: &str,
    entries: &[Entry<Id>],
) -> Vec<Mistake> {
    let named = entries
        .iter()
        .map(|entry| (entry.line, format!("{kind} {}", entry.id)));
    let mut mistakes = repeated(named, place);
    for entry in entries {
        for id in entry.depends {
            if find(entries, *id).is_none() {
                let message = format!(
                    "{kind} {} depends on {id}, which is not in {place}",
                    entry.id
                );
                mistakes.push((entry.line + 1, message));
            }
        }
    }
    let mut done = Vec::new();
    for entry in entries {
        follow(
            kind,
            entries,
            entry,
            &mut Vec::new(),
            &mut done,
            &mut mistakes,
        );
    }
    mistakes
}

/// Names that are used before, each with its line.
pub fn repeated(names: impl Iterator<Item = (usize, String)>, place: &str) -> Vec<Mistake> {
    let (mut seen, mut mistakes) = (Vec::<Mistake>::new(), Vec::new());
    for (line, name) in names {
        if let Some((first, _)) = seen.iter().find(|(_, other)| *other == name) {
            let message = format!("{name} is in {place} twice; the first is in line {first}");
            mistakes.push((line, message));
        } else {
            seen.push((line, name));
        }
    }
    mistakes
}

/// The entries that wait for `id`, also through another one, in their order.
pub fn waiting<Id: Copy + Eq>(entries: &[Entry<Id>], id: Id) -> Vec<Id> {
    let mut found = vec![id];
    while let Some(next) = entries.iter().find(|entry| {
        !found.contains(&entry.id) && entry.depends.iter().any(|id| found.contains(id))
    }) {
        found.push(next.id);
    }
    let all = entries.iter().map(|entry| entry.id);
    all.filter(|other| *other != id && found.contains(other))
        .collect()
}

fn find<'a, 'b, Id: Copy + Eq>(entries: &'a [Entry<'b, Id>], id: Id) -> Option<&'a Entry<'b, Id>> {
    entries.iter().find(|entry| entry.id == id)
}

/// Follows the dependencies of `entry` and finds at least one cycle of every group of entries
/// that wait for each other. `path` are the entries on the way to it.
fn follow<'a, Id: Copy + Eq + Display>(
    kind: &str,
    entries: &'a [Entry<'a, Id>],
    entry: &'a Entry<'a, Id>,
    path: &mut Vec<&'a Entry<'a, Id>>,
    done: &mut Vec<Id>,
    found: &mut Vec<Mistake>,
) {
    if let Some(start) = path.iter().position(|other| other.id == entry.id) {
        let circle = path[start..].iter().chain([&entry]);
        let circle: Vec<_> = circle.map(|entry| entry.id.to_string()).collect();
        let message = format!("{kind}s wait for each other: {}", circle.join(" -> "));
        found.push((path[start].line + 1, message));
        return;
    }
    if done.contains(&entry.id) {
        return;
    }
    path.push(entry);
    for id in entry.depends {
        if let Some(next) = find(entries, *id) {
            follow(kind, entries, next, path, done, found);
        }
    }
    path.pop();
    done.push(entry.id);
}
