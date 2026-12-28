//! Rules about epics.

use super::kit::{MAIN, WORK};
use super::release;
use crate::formats::plan::{Epic, Fix, Plan};
use crate::formats::terms::{EpicId, Status};

/// The epics that were started and are neither closed nor cancelled, in the order of the plan.
/// There can be two: a fix epic may be open beside another one.
pub fn open(plan: &Plan) -> impl Iterator<Item = &Epic> {
    plan.releases
        .iter()
        .flat_map(|release| &release.epics)
        .filter(|epic| is_open(epic.status))
}

pub fn find(plan: &Plan, id: EpicId) -> Option<&Epic> {
    let mut epics = plan.releases.iter().flat_map(|release| &release.epics);
    epics.find(|epic| epic.id == id)
}

/// The name of its branch, for example `epic/E03-payment`.
pub fn branch(epic: &Epic) -> String {
    let kind = if epic.fix.is_some() { "hotfix" } else { "epic" };
    format!("{kind}/{}-{}", epic.id, epic.name)
}

/// The branch that the branch of the epic was cut from.
pub fn base(plan: &Plan, epic: &Epic) -> String {
    let mut releases = plan.releases.iter();
    match epic.fix {
        None => WORK.to_owned(),
        Some(Fix::Hotfix) => MAIN.to_owned(),
        Some(Fix::Release) => releases
            .find(|release| release.epics.iter().any(|other| other.id == epic.id))
            .map_or(WORK.to_owned(), |found| release::branch(&found.version)),
    }
}

/// The first ID that no epic of the plan has.
pub fn next_id(plan: &Plan) -> EpicId {
    let epics = plan.releases.iter().flat_map(|release| &release.epics);
    let last = epics.map(|epic| epic.id.number()).max().unwrap_or(0);
    EpicId::from_number(last + 1)
}

/// Why a fix epic cannot start: only one is open at a time. `branches` are the `hotfix/`
/// branches, here and on the remote.
pub fn can_start_fix(branches: &[String]) -> Result<(), String> {
    match branches.first() {
        Some(open) => Err(format!(
            "only one fix epic is open at a time, and {open} is not closed. Finish or cancel it first."
        )),
        None => Ok(()),
    }
}

/// Why the epic `id` cannot start. `plan` is the one on `develop`: there an epic is closed only
/// together with its merge. `branches` are all that start with `epic/`; an open epic says so on
/// its own branch and not on `develop`.
pub fn can_start(plan: &Plan, id: EpicId, branches: &[String]) -> Result<(), String> {
    let Some(epic) = find(plan, id) else {
        return Err(format!("epic {id} is not in the plan on {WORK}."));
    };
    if branches.contains(&branch(epic)) {
        return Err(format!(
            "epic {id} has a branch already. Go on there: `git switch {}`.",
            branch(epic)
        ));
    }
    let closed = |status| matches!(status, Status::Completed | Status::Cancelled);
    let is_closed = |name: &&String| {
        let mut epics = plan.releases.iter().flat_map(|release| &release.epics);
        epics.any(|epic| closed(epic.status) && branch(epic) == **name)
    };
    // A fix epic is open beside any other epic and does not keep one from starting.
    let by_plan = open(plan)
        .find(|epic| epic.id != id && epic.fix.is_none())
        .map(branch);
    let by_branch = || branches.iter().find(|name| !is_closed(name)).cloned();
    if let Some(open) = by_plan.or_else(by_branch) {
        return Err(format!(
            "only one epic is open at a time, and {open} is not closed. Finish or cancel it first."
        ));
    }
    let status = |id| find(plan, id).map_or(Status::Planned, |epic| epic.status);
    let waits_for = epic.depends.iter().map(|id| (id, status(*id)));
    let waits_for = waits_for.filter(|(_, status)| *status != Status::Completed);
    let waits_for: Vec<_> = waits_for.map(|(id, s)| format!("{id} ({s})")).collect();
    if !waits_for.is_empty() {
        return Err(format!(
            "epic {id} depends on epics that are not completed on {WORK}: {}.",
            waits_for.join(", ")
        ));
    }
    Ok(())
}

const fn is_open(status: Status) -> bool {
    match status {
        Status::InProgress | Status::Blocked | Status::Verified | Status::Accepted => true,
        Status::Planned | Status::Completed | Status::Cancelled => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::plan;

    #[test]
    fn only_started_and_unfinished_epics_are_open() {
        let mut text = String::from("## Release 0.1.0: first\n");
        for (number, status) in (1..).zip([
            "planned",
            "in_progress",
            "blocked",
            "verified",
            "accepted",
            "completed",
            "cancelled",
        ]) {
            text += &format!("### E{number:02} name\nstatus: {status} | depends: none\n");
        }
        let plan = plan::read("plan.md", &text).unwrap();
        let open: Vec<_> = open(&plan).map(|epic| epic.id.to_string()).collect();
        assert_eq!(open, ["E02", "E03", "E04", "E05"]);
    }

    #[test]
    fn e25_t01_c3_every_kind_of_epic_has_its_own_base() {
        let text = "\
## Release 0.1.0: first
### E01 a
status: in_progress | depends: none
### E02 b
status: in_progress | depends: none | fix: release
## Release 0.0.2: hotfix
### E03 c
status: in_progress | depends: none | fix: hotfix
";
        let plan = plan::read("plan.md", text).unwrap();
        let bases: Vec<_> = open(&plan).map(|epic| base(&plan, epic)).collect();
        assert_eq!(bases, ["develop", "release/0.1.0", "main"]);
    }

    #[test]
    fn e05_t04_c1_an_epic_starts_only_when_nothing_is_open_or_missing() {
        let text = "\
## Release 0.1.0: first
### E01 a
status: completed | depends: none
### E02 b
status: cancelled | depends: E01
### E03 c
status: planned | depends: E01
### E04 d
status: planned | depends: E01, E02, E03
### E05 e
status: planned | depends: none
";
        let plan = plan::read("plan.md", text).unwrap();
        let start = |plan: &Plan, id: &str, branches: &[&str]| {
            let branches: Vec<_> = branches.iter().map(ToString::to_string).collect();
            can_start(plan, id.parse().unwrap(), &branches)
        };
        // The branches of closed epics may still be there.
        assert_eq!(start(&plan, "E03", &["epic/E01-a", "epic/E02-b"]), Ok(()));
        for (id, branches, why) in [
            ("E09", &[][..], "E09 is not in the plan"),
            ("E03", &["epic/E03-c"], "git switch epic/E03-c"),
            ("E03", &["epic/E05-e"], "epic/E05-e is not closed"),
            ("E03", &["epic/E08-x"], "epic/E08-x is not closed"),
            ("E04", &[], "E02 (cancelled), E03 (planned)."),
        ] {
            let message = start(&plan, id, branches).unwrap_err();
            assert!(message.contains(why), "{message}");
        }
        let text = text.replacen("planned", "blocked", 1);
        let plan = plan::read("plan.md", &text).unwrap();
        let message = start(&plan, "E05", &[]).unwrap_err();
        assert!(message.contains("epic/E03-c is not closed"), "{message}");
    }
}
