//! The rules of a release: which one is meant, whether it is ready, and which version may come.
use crate::formats::plan::{Plan, Release};
use crate::formats::terms::Status;

/// A version as `1.2.0`: three numbers.
pub fn parse_version(text: &str) -> Option<(u64, u64, u64)> {
    let mut parts = text.split('.');
    let mut number = || {
        let part = parts.next()?;
        let plain = !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
        plain.then(|| part.parse().ok())?
    };
    let version = (number()?, number()?, number()?);
    parts.next().is_none().then_some(version)
}

/// The tag of a version.
pub fn tag(version: &str) -> String {
    format!("v{version}")
}

/// The branch of a release.
pub fn branch(version: &str) -> String {
    format!("release/{version}")
}

/// The highest version that a tag `v<version>` names; other tags are no release.
pub fn last_version(tags: &[String]) -> Option<(u64, u64, u64)> {
    let versions = tags
        .iter()
        .filter_map(|name| parse_version(name.strip_prefix('v')?));
    versions.max()
}

/// The version after the last tag with the patch number one higher, for a hotfix.
pub fn next_patch(tags: &[String]) -> Option<String> {
    let (major, minor, patch) = last_version(tags)?;
    Some(format!("{major}.{minor}.{}", patch + 1))
}

/// The release of the plan with this version.
pub fn find<'a>(plan: &'a Plan, version: &str) -> Option<&'a Release> {
    plan.releases
        .iter()
        .find(|release| release.version == version)
}

/// The release that is meant when no version is given: the first one that has no tag yet.
pub fn next<'a>(plan: &'a Plan, tags: &[String]) -> Option<&'a Release> {
    let released = |release: &&Release| tags.contains(&tag(&release.version));
    plan.releases.iter().find(|release| !released(release))
}

/// Where the notes of a release are kept.
pub fn notes_file(version: &str) -> String {
    format!("docs/releases/{version}.md")
}

/// What one closed epic brings to the notes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// As the plan names it: `E12 debts`.
    pub title: String,
    pub goal: String,
    pub criteria: Vec<String>,
}

/// The notes of a release: for each epic that was completed, its goal and its criteria.
pub fn notes(release: &Release, parts: &[Part]) -> String {
    let mut text = format!("# Release {}: {}\n", release.version, release.title);
    for part in parts {
        text += &section(part);
    }
    text
}

/// The notes with one more part at the end, such as a release fix that went into the release
/// after the notes were written. A part that is in the notes already changes nothing.
pub fn with_part(notes: &str, part: &Part) -> String {
    if notes.contains(&format!("\n## {}\n", part.title)) {
        return notes.to_owned();
    }
    format!("{}\n{}", notes.trim_end_matches('\n'), section(part))
}

fn section(part: &Part) -> String {
    let mut text = format!("\n## {}\n\n{}\n", part.title, part.goal);
    if !part.criteria.is_empty() {
        text.push('\n');
        for criterion in &part.criteria {
            text += &format!("- {criterion}\n");
        }
    }
    text
}

/// What stands between a release and its start.
#[derive(Debug, PartialEq, Eq)]
pub struct Readiness<'a> {
    /// The epics that are neither completed nor cancelled, as `E09 release (in_progress)`.
    pub open: Vec<String>,
    /// The points that the developer reads; no program can tell if they are met.
    pub must_have: &'a [String],
}

impl Readiness<'_> {
    pub fn is_ready(&self) -> bool {
        self.open.is_empty() && !self.must_have.is_empty()
    }
}

pub fn readiness(release: &Release) -> Readiness<'_> {
    let done = |status| matches!(status, Status::Completed | Status::Cancelled);
    let open = release.epics.iter().filter(|epic| !done(epic.status));
    Readiness {
        open: open
            .map(|epic| format!("{} {} ({})", epic.id, epic.name, epic.status))
            .collect(),
        must_have: &release.must_have,
    }
}

/// Why `version` cannot be the next release, or nothing when it can.
pub fn refuse_version(version: &str, tags: &[String]) -> Option<String> {
    let Some(new) = parse_version(version) else {
        return Some(format!(
            "'{version}' is not a version: write three numbers, as 1.2.0."
        ));
    };
    match last_version(tags) {
        Some(last) if new <= last => Some(format!(
            "{version} is not higher than the last release, {}.{}.{}.",
            last.0, last.1, last.2
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    fn part(title: &str) -> Part {
        Part {
            title: title.to_owned(),
            goal: "It pays.".to_owned(),
            criteria: vec!["A card is paid.".to_owned()],
        }
    }

    #[test]
    fn e24_t04_c1_a_release_fix_is_added_to_the_end_of_the_notes_once() {
        let plan = plan();
        let release = find(&plan, "0.2.0").unwrap();
        let notes = notes(release, &[part("E02 payment")]);
        let fixed = with_part(&notes, &part("E05 pay-fix"));
        assert!(fixed.starts_with(&notes), "{fixed}");
        assert!(
            fixed.ends_with("## E05 pay-fix\n\nIt pays.\n\n- A card is paid.\n"),
            "{fixed}"
        );
        assert_eq!(with_part(&fixed, &part("E05 pay-fix")), fixed);
    }

    #[test]
    fn e24_t04_c2_the_notes_of_a_release_without_a_fix_are_as_before() {
        let plan = plan();
        let release = find(&plan, "0.2.0").unwrap();
        let text = notes(release, &[part("E02 payment")]);
        assert_eq!(
            text,
            format!(
                "# Release {}: {}\n\n## E02 payment\n\nIt pays.\n\n- A card is paid.\n",
                "0.2.0", "second"
            )
        );
    }

    use super::*;
    use crate::formats::plan::read_all;

    fn plan() -> Plan {
        let text = "# Plan\n## Release 0.1.0: first\nMust have:\n- one\n### E01 skeleton\nstatus: completed | depends: none\nGoal: g\nOut of scope: o\n## Release 0.2.0: second\nMust have:\n- two\n### E02 more\nstatus: in_progress | depends: none\nGoal: g\nOut of scope: o\n### E03 other\nstatus: cancelled | depends: none\nGoal: g\nOut of scope: o\n";
        read_all(text).0
    }

    #[test]
    fn e09_t01_c1_an_epic_that_is_not_closed_stands_in_the_way() {
        let plan = plan();
        let release = find(&plan, "0.2.0").unwrap();
        let ready = readiness(release);
        assert_eq!(ready.open, ["E02 more (in_progress)"]);
        assert!(!ready.is_ready());
        let first = readiness(find(&plan, "0.1.0").unwrap());
        assert!(first.open.is_empty() && first.is_ready());
    }

    #[test]
    fn e09_t01_c1_a_release_without_a_must_have_list_is_not_ready() {
        let release = Release {
            version: "1.0.0".to_owned(),
            title: String::new(),
            line: 1,
            must_have: Vec::new(),
            epics: Vec::new(),
        };
        assert!(!readiness(&release).is_ready());
    }

    #[test]
    fn e09_t01_c2_a_version_must_be_three_numbers_and_higher_than_the_last_tag() {
        let tags = [
            "v0.1.0".to_owned(),
            "v0.10.0".to_owned(),
            "other".to_owned(),
        ];
        assert_eq!(refuse_version("0.11.0", &tags), None);
        assert!(
            refuse_version("0.2.0", &tags)
                .unwrap()
                .contains("not higher")
        );
        assert!(
            refuse_version("0.10.0", &tags)
                .unwrap()
                .contains("not higher")
        );
        for wrong in ["1.2", "v1.2.0", "1.2.x", "1.2.0.1", "", "1..0"] {
            assert!(
                refuse_version(wrong, &tags)
                    .unwrap()
                    .contains("not a version"),
                "{wrong}"
            );
        }
        assert_eq!(refuse_version("0.0.1", &[]), None);
    }

    #[test]
    fn e09_t02_c1_the_notes_name_the_release_and_each_epic_with_its_goal_and_criteria() {
        let plan = plan();
        let release = find(&plan, "0.2.0").unwrap();
        let parts = [
            Part {
                title: "E02 more".to_owned(),
                goal: "It does more.".to_owned(),
                criteria: vec!["One.".to_owned(), "Two.".to_owned()],
            },
            Part {
                title: "E03 bare".to_owned(),
                goal: "Nothing to list.".to_owned(),
                criteria: Vec::new(),
            },
        ];
        assert_eq!(
            notes(release, &parts),
            "# Release 0.2.0: second\n\n## E02 more\n\nIt does more.\n\n- One.\n- Two.\n\n## E03 bare\n\nNothing to list.\n"
        );
        assert_eq!(notes_file("0.2.0"), "docs/releases/0.2.0.md");
    }

    #[test]
    fn e09_t01_c1_without_a_version_the_first_release_with_no_tag_is_meant() {
        let plan = plan();
        assert_eq!(next(&plan, &[]).unwrap().version, "0.1.0");
        assert_eq!(
            next(&plan, &["v0.1.0".to_owned()]).unwrap().version,
            "0.2.0"
        );
        assert!(next(&plan, &["v0.1.0".to_owned(), "v0.2.0".to_owned()]).is_none());
    }
}
