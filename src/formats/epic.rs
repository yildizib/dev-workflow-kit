//! The reader of `epic.md`. Only its frame is read; everything else in it is free text.

use super::terms::Mistake;
use super::{approval, document};

const CRITERIA: &str = "## Epic criteria";

/// A new `epic.md` with the goal and the limits that the plan gives the epic. It passes no check
/// until the criteria are written.
pub fn frame(title: &str, goal: &str, scope: &str) -> String {
    format!(
        "# {title}

Status: draft

Goal: {goal}

Out of scope: {scope}

{CRITERIA}

<!-- What must be true when the epic closes? One line '- ...' for each. -->

## Decisions

<!-- What was decided for this epic, and why? One line '- ...' for each. -->

## Change log
"
    )
}

/// What the line `Issue:` says: a number such as `github#157`, `pending`, or nothing.
pub fn issue_value(text: &str) -> &str {
    let line = text.lines().find_map(|line| line.strip_prefix("Issue:"));
    line.map_or("", str::trim)
}

/// The number of the epic issue on GitHub, from the line `Issue: github#157`; `None` when the
/// epic has none yet or it is pending.
pub fn issue(text: &str) -> Option<u64> {
    issue_value(text)
        .strip_prefix("github#")?
        .trim()
        .parse()
        .ok()
}

/// Whether the line `Issue:` says anything yet: a number, or `pending`.
pub fn has_issue(text: &str) -> bool {
    !issue_value(text).is_empty()
}

/// The text with `Issue: <value>`: the line that is there gets the value, otherwise the line is
/// put under the status line, in a paragraph of its own. Without a status line, and without an
/// `Issue:` line, nothing changes.
pub fn with_issue(text: &str, value: &str) -> String {
    let has_line = text.lines().any(|line| line.starts_with("Issue:"));
    let at = match has_line {
        true => text
            .lines()
            .position(|line| line.starts_with("Issue:"))
            .map(|at| at + 1),
        false => document::status(text).map(|(at, _)| at),
    };
    let Some(at) = at else {
        return text.to_owned();
    };
    let lines = (1..).zip(text.split_inclusive('\n'));
    lines
        .map(|(number, line)| match (number == at, has_line) {
            (true, true) => {
                let end = &line[line.trim_end_matches(['\r', '\n']).len()..];
                format!("Issue: {value}{end}")
            }
            (true, false) => {
                format!(
                    "{}\n\nIssue: {value}\n",
                    line.trim_end_matches(['\r', '\n'])
                )
            }
            _ => line.to_owned(),
        })
        .collect()
}

/// The points under `## Epic criteria`, each as its line says it.
pub fn criteria(text: &str) -> Vec<&str> {
    let below = text
        .lines()
        .skip_while(|line| line.trim() != CRITERIA)
        .skip(1);
    let section = below.take_while(|line| !line.starts_with("## "));
    section.filter(|line| line.starts_with("- ")).collect()
}

/// Everything that is wrong in the text of the `epic.md` of the epic that `plan.md` calls
/// `title`, for example `E03 payment`.
pub fn mistakes(title: &str, text: &str) -> Vec<Mistake> {
    let mut mistakes = Vec::new();
    let expected = format!("# {title}");
    let mut lines = (1..).zip(text.lines());
    let heading = lines.find(|(_, line)| !line.trim().is_empty());
    let (line, heading) = heading.unwrap_or((1, ""));
    if heading.trim_end() != expected {
        let message = format!(
            "the heading is '{heading}', but plan.md names this epic '{title}'; expected '{expected}'"
        );
        mistakes.push((line, message));
    }
    for (label, part) in [("Goal:", "goal"), ("Out of scope:", "limits")] {
        let is_there = text.lines().any(|line| {
            line.strip_prefix(label)
                .is_some_and(|text| !text.trim().is_empty())
        });
        if !is_there {
            let message = format!("the epic has no {part}; expected '{label} ...'");
            mistakes.push((line, message));
        }
    }
    let section = text.lines().skip_while(|line| line.trim_end() != CRITERIA);
    let mut section = section.skip(1).take_while(|line| !line.starts_with('#'));
    let is_point = |line: &str| {
        line.strip_prefix("- ")
            .is_some_and(|t| !t.trim().is_empty())
    };
    if !section.any(is_point) {
        let message =
            format!("the epic has no criteria; expected '{CRITERIA}', and a line '- ...' for each");
        mistakes.push((line, message));
    }
    // The epics from before `devflow epic start` have no status.
    if document::status(text).is_some() {
        mistakes.extend(approval::read(text).err());
    }
    mistakes
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPIC: &str = "\
# E03 payment

Goal: The user can pay.

Out of scope: refunds

## Epic criteria

- A card is accepted.

## Decisions

- None.
";

    #[test]
    fn e05_t04_c2_a_new_file_has_everything_but_the_criteria() {
        let text = frame("E03 payment", "The user can pay.", "refunds");
        let found = mistakes("E03 payment", &text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.starts_with("the epic has no criteria"));
        assert_eq!(approval::read(&text), Ok(None));
        let text = text.replace("Status: draft", "Status: yes");
        let found = mistakes("E03 payment", &text);
        assert_eq!((found.len(), found[1].0), (2, 3), "{found:?}");
    }

    #[test]
    fn e04_t03_c3_a_missing_part_or_another_name_is_refused() {
        assert_eq!(mistakes("E03 payment", EPIC), []);
        assert_eq!(mistakes("E03 payment", &EPIC.replace('\n', "\r\n")), []);
        for (from, to, expected) in [
            ("Goal: The", "The", "the epic has no goal"),
            ("Goal: The user can pay.", "Goal: ", "the epic has no goal"),
            ("Out of scope: refunds", "", "the epic has no limits"),
            (
                "## Epic criteria",
                "## Criteria",
                "the epic has no criteria",
            ),
            ("- A card is accepted.", "", "the epic has no criteria"),
            (
                "E03 payment",
                "E03 paying",
                "the heading is '# E03 paying', but plan.md",
            ),
            (
                "E03 payment",
                "E02 payment",
                "the heading is '# E02 payment', but",
            ),
            ("# E03", "E03", "the heading is 'E03 payment', but"),
        ] {
            let found = mistakes("E03 payment", &EPIC.replacen(from, to, 1));
            assert_eq!(found.len(), 1, "{found:?}");
            assert_eq!(found[0].0, 1);
            assert!(found[0].1.starts_with(expected), "{found:?}");
        }
        assert_eq!(mistakes("E03 payment", "").len(), 4);
    }

    #[test]
    fn e06_t02_c1_the_issue_of_the_epic_is_read_only_when_it_is_a_number() {
        assert_eq!(
            issue("# E01 a\n\nIssue: github#157\n\nGoal: x\n"),
            Some(157)
        );
        for text in [
            "Issue: pending\n",
            "Issue:\n",
            "Goal: x\n",
            "Issue: github#x\n",
        ] {
            assert_eq!(issue(text), None, "{text}");
        }
    }

    #[test]
    fn e06_t03_c1_the_issue_line_goes_under_the_status_and_the_criteria_are_listed() {
        let text = "# E01 a\n\nStatus: accepted (2026-12-22)\n\nGoal: x\n\n## Epic criteria\n\n- one\n- two\n\n## Decisions\n\n- not this\n";
        assert!(!has_issue(text));
        let with = with_issue(text, "github#7");
        assert!(
            with.contains("Status: accepted (2026-12-22)\n\nIssue: github#7\n\nGoal: x"),
            "{with}"
        );
        assert!(has_issue(&with));
        assert_eq!(issue(&with), Some(7));
        assert_eq!(criteria(text), ["- one", "- two"]);
        assert!(!has_issue("Issue:\n"));
        assert_eq!(with_issue("no status\n", "pending"), "no status\n");
    }

    #[test]
    fn e06_t06_c2_an_issue_line_that_is_there_gets_the_number() {
        let text = "# E01 a\n\nStatus: accepted (2026-12-22)\n\nIssue: pending\n\nGoal: x\n";
        let with = with_issue(text, "github#7");
        assert_eq!(
            with,
            "# E01 a\n\nStatus: accepted (2026-12-22)\n\nIssue: github#7\n\nGoal: x\n"
        );
        assert_eq!(issue(&with), Some(7));
    }
}
