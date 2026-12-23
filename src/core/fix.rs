//! Rules about fix epics: the text that a fix adds to the plan.

use crate::formats::terms::EpicId;

/// The plan with a release of its own for a hotfix: `version`, and the epic in it with its
/// status line. It stands before the change log, or at the end.
pub fn plan_with_hotfix(plan: &str, version: &str, id: EpicId, name: &str) -> String {
    let block = format!(
        "## Release {version}: hotfix\nMust have:\n- {name} is fixed in the released version\n\
         ### {id} {name}\nstatus: in_progress | depends: none | fix: hotfix\n\
         Goal: The fault called {name} is fixed in the released version.\n\
         Out of scope: Anything but that fault.\n"
    );
    match plan.find("## Change log") {
        Some(at) => format!("{}{block}{}", &plan[..at], &plan[at..]),
        None => {
            let separator = if plan.ends_with('\n') { "" } else { "\n" };
            format!("{plan}{separator}{block}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::plan;

    const PLAN: &str = "# Plan\nStatus: accepted (2026-12-01)\n## Release 0.1.0: first\n\
                        Must have:\n- a\n### E01 a\nstatus: completed | depends: none\n\
                        Goal: g\nOut of scope: s\n## Change log\n- x\n";

    #[test]
    fn e13_t01_c1_the_hotfix_is_a_release_of_its_own_before_the_change_log() {
        let id: EpicId = "E02".parse().unwrap();
        let text = plan_with_hotfix(PLAN, "0.1.1", id, "crash");
        let plan = plan::read("plan.md", &text).unwrap();
        let release = &plan.releases[1];
        assert_eq!(
            (release.version.as_str(), release.title.as_str()),
            ("0.1.1", "hotfix")
        );
        assert_eq!(release.epics[0].fix, Some(plan::Fix::Hotfix));
        assert!(text.ends_with("## Change log\n- x\n"), "{text}");
        let bare = plan_with_hotfix("## Release 0.1.0: a\nMust have:\n- a", "0.1.1", id, "crash");
        assert!(bare.contains("\n## Release 0.1.1: hotfix\n"), "{bare}");
    }
}
