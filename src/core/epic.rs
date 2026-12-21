//! Rules about epics.

use crate::formats::plan::{Epic, Plan};
use crate::formats::terms::Status;

/// The epics that were started and are neither closed nor cancelled, in the order of the plan.
/// There can be two: a fix epic may be open beside another one.
pub fn open(plan: &Plan) -> impl Iterator<Item = &Epic> {
    plan.releases
        .iter()
        .flat_map(|release| &release.epics)
        .filter(|epic| is_open(epic.status))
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
}
