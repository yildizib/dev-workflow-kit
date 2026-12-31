//! The steps of the commands of a host's program, decided with the rules that the adapter gives
//! (decision record 0010). The cases are the ones that `core::steps` held for `gh` before the
//! rules moved to the adapter; the expectations are the same.

use devflow::adapters::forges;
use devflow::core::agent::{Decision, Shell};
use devflow::core::rights::Rights;
use devflow::core::steps::{Context, Proof, decide};

const FEATURE: Option<&str> = Some("feature/E07-T02-x");

fn rights(granted: &[&str]) -> Rights {
    let mut rights = Rights::default();
    for name in granted {
        if let Ok(right) = name.parse() {
            rights.grant(right);
        }
    }
    rights
}

fn all() -> [&'static str; 4] {
    ["issue", "pull-request", "git", "cleanup"]
}

fn decide_for(command: &str, granted: &[&str], base: Option<&str>) -> Decision {
    // A pull request that is known comes from an ordinary branch.
    let head = base.map(|_| "feature/x");
    decide_ends(command, granted, base, head)
}

fn decide_ends(
    command: &str,
    granted: &[&str],
    base: Option<&str>,
    head: Option<&str>,
) -> Decision {
    let rights = rights(granted);
    let complete = || Proof::Complete;
    let hosts = forges::programs();
    let context = Context {
        rights: &rights,
        branch: FEATURE,
        pull_request_base: base,
        pull_request_head: head,
        proof: &complete,
        protected: &[],
        hosts: &hosts,
        checks: &[],
        run: &[],
        unreadable: None,
    };
    decide(&Shell { command }, &context)
}

fn is_ask(decision: &Decision) -> bool {
    matches!(decision, Decision::Ask(_))
}

#[test]
fn e22_t06_c2_a_right_belongs_to_the_kind_of_step_of_the_host_program() {
    let command = "gh issue create --title x";
    assert!(is_ask(&decide_for(command, &["git"], None)), "{command}");
    assert_eq!(
        decide_for(command, &["issue:open"], None),
        Decision::Allow,
        "{command}"
    );
    assert!(is_ask(&decide_for(
        "gh issue close 4",
        &["issue:open"],
        None
    )));
    assert_eq!(
        decide_for("gh issue close 4", &["issue:close"], None),
        Decision::Allow
    );
    // An unknown writing command is asked, also with everything granted.
    for command in ["gh api -X POST repos/x/y/issues", "gh gist create f"] {
        assert!(is_ask(&decide_for(command, &all(), None)), "{command}");
    }
    // Reading needs no right.
    for command in ["gh pr view 3", "gh issue list"] {
        assert_eq!(decide_for(command, &[], None), Decision::Allow, "{command}");
    }
}

#[test]
fn e22_t06_c2_a_release_is_the_developers_and_a_merge_into_a_permanent_branch_too() {
    let release = decide_for("gh release create v1", &all(), None);
    assert!(
        matches!(&release, Decision::Ask(text) if text.contains("developer")),
        "{release:?}"
    );
    // A merge into `main` is the developer's, whatever is granted.
    let merge = "gh pr merge 4 --squash";
    assert!(
        matches!(decide_for(merge, &all(), Some("main")), Decision::Ask(text) if text.contains("`main` and `gh-pages`"))
    );
    assert_eq!(decide_for(merge, &all(), Some("develop")), Decision::Allow);
    // What it merges into must be known.
    assert!(is_ask(&decide_for(merge, &all(), None)));
}

#[test]
fn e28_t06_c1_the_merge_of_a_kit_branch_is_asked_whatever_its_base_and_the_rights() {
    let merge = "gh pr merge 4 --squash";
    for base in ["develop", "main", "gh-pages", "epic/E01-x"] {
        let decision = decide_ends(merge, &all(), Some(base), Some("kit/devflow-update"));
        assert!(is_ask(&decision), "{base}: {decision:?}");
    }
    let decision = decide_ends(merge, &all(), Some("develop"), Some("kit/anything"));
    assert!(matches!(decision, Decision::Ask(text) if text.contains("`kit/` branch")));
}

#[test]
fn e28_t06_c2_the_merge_of_another_head_into_develop_is_asked_no_more_than_before() {
    let merge = "gh pr merge 4 --squash";
    for head in [
        "feature/E01-T01-x",
        "epic/E01-x",
        "docs/x",
        "fix/kit",
        "kitchen/x",
    ] {
        assert_eq!(
            decide_ends(merge, &all(), Some("develop"), Some(head)),
            Decision::Allow,
            "{head}"
        );
    }
    // Without the right it is asked, as before.
    assert!(is_ask(&decide_ends(
        merge,
        &["issue"],
        Some("develop"),
        Some("feature/x")
    )));
}

#[test]
fn e28_t06_c3_a_merge_whose_head_cannot_be_found_is_asked() {
    let merge = "gh pr merge 4 --squash";
    assert!(is_ask(&decide_ends(merge, &all(), None, None)));
    assert!(is_ask(&decide_ends(merge, &all(), Some("develop"), None)));
    assert!(is_ask(&decide_ends(merge, &all(), None, Some("feature/x"))));
}

#[test]
fn e23_t02_c3_looking_at_runs_and_releases_needs_no_right_and_starting_a_run_is_asked() {
    for command in [
        "gh run list --workflow release.yml --branch v1.0.0",
        "gh run watch 7 --exit-status",
        "gh run view 7",
        "gh release view v1.0.0 --json assets",
    ] {
        assert_eq!(decide_for(command, &[], None), Decision::Allow, "{command}");
    }
    // Starting a run, creating a release and calling the API are never allowed by a right.
    for command in [
        "gh workflow run release.yml --ref v1.0.0",
        "gh release create v1.0.0",
        "gh api -X POST repos/x/y/dispatches",
    ] {
        assert!(is_ask(&decide_for(command, &all(), None)), "{command}");
    }
}
