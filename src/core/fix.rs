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

/// The block of the release `version` in a plan: its heading to the next release or the change log.
pub fn release_block<'a>(plan: &'a str, version: &str) -> Option<&'a str> {
    let heading = format!("## Release {version}:");
    let start = if plan.starts_with(&heading) {
        0
    } else {
        plan.find(&format!("\n{heading}"))? + 1
    };
    let after = start + heading.len();
    let end = plan[after..]
        .find("\n## ")
        .map_or(plan.len(), |at| after + at + 1);
    Some(&plan[start..end])
}

/// The plan with a block of a release in it, before the change log or at the end; the plan as it
/// was when it has the release already.
pub fn plan_with_block(plan: &str, version: &str, block: &str) -> String {
    if release_block(plan, version).is_some() {
        return plan.to_owned();
    }
    let block = if block.ends_with('\n') {
        block.to_owned()
    } else {
        format!("{block}\n")
    };
    match plan.find("## Change log") {
        Some(at) => format!("{}{block}{}", &plan[..at], &plan[at..]),
        None => {
            let separator = if plan.ends_with('\n') { "" } else { "\n" };
            format!("{plan}{separator}{block}")
        }
    }
}

/// The plan with the epic of a release fix at the end of the release `version`, which it fixes.
/// `None` when the plan has no such release.
pub fn plan_with_release_fix(plan: &str, version: &str, id: EpicId, name: &str) -> Option<String> {
    let heading = format!("## Release {version}:");
    let start = if plan.starts_with(&heading) {
        0
    } else {
        plan.find(&format!("\n{heading}"))? + 1
    };
    let after = start + heading.len();
    let end = plan[after..]
        .find("\n## ")
        .map_or(plan.len(), |at| after + at + 1);
    let before = match &plan[..end] {
        text if text.ends_with("\n\n") => "",
        text if text.ends_with('\n') => "\n",
        _ => "\n\n",
    };
    let after = if plan[end..].is_empty() { "" } else { "\n" };
    let block = format!(
        "{before}### {id} {name}\nstatus: in_progress | depends: none | fix: release\n\
         Goal: The failures of the full QA of release {version} are fixed.\n\
         Out of scope: Anything but those failures.\n{after}"
    );
    Some(format!("{}{block}{}", &plan[..end], &plan[end..]))
}

/// What failed in a proof of the full QA, one text for each, as in its `Result:` line.
/// Empty when the proof is green.
pub fn failures(proof: &str) -> Vec<String> {
    let Some(result) = proof
        .lines()
        .find_map(|line| line.strip_prefix("Result: not verified: "))
    else {
        return Vec::new();
    };
    result.split(", ").map(str::to_owned).collect()
}

/// The part of `tasks.md` for the failures of a full QA: one task that lists them all, because
/// they often have one cause. It has no criterion: only who found the cause can write one that a
/// test proves, and `epic check` refuses the task until then.
pub fn task_for(version: &str, failures: &[String]) -> String {
    format!(
        "\n## T01 full-qa\nstatus: planned | issue: | branch: | pr: | depends: none\n\
         Goal: The full QA of {version} no longer reports: {}.\n\
         Out of scope: Anything but the cause of these failures.\nDocuments: none\n",
        failures.join("; ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::plan;

    const PLAN: &str = "# Plan\nStatus: accepted (2026-12-01)\n## Release 0.1.0: first\n\
                        Must have:\n- a\n### E01 a\nstatus: completed | depends: none\n\
                        Goal: g\nOut of scope: s\n## Change log\n- x\n";

    #[test]
    fn e13_t06_c1_the_block_of_a_hotfix_is_taken_into_another_plan() {
        let id: EpicId = "E02".parse().unwrap();
        let hotfix = plan_with_hotfix(PLAN, "0.1.1", id, "crash");
        let block = release_block(&hotfix, "0.1.1").unwrap();
        assert!(block.starts_with("## Release 0.1.1: hotfix") && block.contains("### E02 crash"));
        assert!(!block.contains("Change log"), "{block}");
        let other = "# Plan\n## Release 0.1.0: first\nMust have:\n- a\n### E01 a\nstatus: completed | depends: none\nGoal: g\nOut of scope: s\n## Change log\n- y\n";
        let text = plan_with_block(other, "0.1.1", block);
        assert!(
            text.contains("- y\n") && text.contains("### E02 crash"),
            "{text}"
        );
        assert_eq!(plan_with_block(&text, "0.1.1", block), text);
        plan::read("plan.md", &text).unwrap();
    }

    #[test]
    fn e13_t02_c1_a_release_fix_joins_its_release_and_its_task_lists_every_failure() {
        let id: EpicId = "E02".parse().unwrap();
        let text = plan_with_release_fix(PLAN, "0.1.0", id, "qa").unwrap();
        let plan = plan::read("plan.md", &text).unwrap();
        assert_eq!(plan.releases[0].epics[1].fix, Some(plan::Fix::Release));
        assert!(text.ends_with("## Change log\n- x\n"), "{text}");
        assert!(plan_with_release_fix(PLAN, "9.9.9", id, "qa").is_none());
        // An empty line stands on both sides of it.
        let spaced = "# Plan\n\n## Release 0.1.0: a\n\n### E01 a\n\n## Release 0.2.0: b\n";
        let text = plan_with_release_fix(spaced, "0.1.0", id, "qa").unwrap();
        assert!(text.contains("### E01 a\n\n### E02 qa\n"), "{text}");
        assert!(
            text.contains("those failures.\n\n## Release 0.2.0"),
            "{text}"
        );
        let proof = "Result: not verified: lint failed, the history holds secrets\n";
        let found = failures(proof);
        assert_eq!(found, ["lint failed", "the history holds secrets"]);
        let tasks = task_for("0.1.0", &found);
        assert_eq!(tasks.matches("## T").count(), 1, "{tasks}");
        assert!(
            tasks.contains("lint failed; the history holds secrets"),
            "{tasks}"
        );
        assert!(failures("Result: verified\n").is_empty());
    }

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
