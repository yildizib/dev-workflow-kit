//! The reader of `epic.md`. Only its frame is read; everything else in it is free text.

use super::terms::{EpicId, Mistake};
use super::{approval, document};

const CRITERIA: &str = "## Epic criteria";

/// A new `epic.md` with the goal and the limits that the plan gives the epic. It passes no check
/// until the criteria are written.
pub fn frame(title: &str, goal: &str, scope: &str) -> String {
    let id = title.split(' ').next().unwrap_or("E01");
    format!(
        "# {title}

Status: draft

Goal: {goal}

Out of scope: {scope}

{CRITERIA}

<!-- What must be true when the epic closes? One line '- {id}-C1: ...' for each, and '- {id}-C2 [manual]: ...' when only the developer can say it. -->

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

/// One criterion of the epic, as `- E03-C1: text` or `- E03-C1 [manual]: text` says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Criterion {
    /// The line in `epic.md`, counted from 1.
    pub line: usize,
    /// The number after the `C` of the ID; the ID is `{epic}-C{number}`.
    pub number: u32,
    /// Whether only the developer can say it is true (`[manual]`).
    pub manual: bool,
    pub text: String,
}

/// The criteria of the epic with their IDs, and what is wrong with the points under
/// `## Epic criteria`. Every point must have the ID of this epic, once. An epic that is not a
/// draft and has no ID in any point is from before the rule: it has no criteria here and no
/// mistake. The criteria that are right are given even when others are wrong.
pub fn read(epic: EpicId, text: &str) -> (Vec<Criterion>, Vec<Mistake>) {
    let points = points(text);
    let is_draft = matches!(approval::read(text), Ok(None));
    if !is_draft && !points.iter().any(|(_, point)| has_id(point)) {
        return (Vec::new(), Vec::new());
    }
    let (mut criteria, mut mistakes) = (Vec::<Criterion>::new(), Vec::new());
    for (line, point) in points {
        match criterion(epic, line, point) {
            Ok(found) => match criteria.iter().find(|c| c.number == found.number) {
                Some(first) => mistakes.push((
                    line,
                    format!(
                        "the criterion {epic}-C{} stands twice (line {}); every ID is used once; expected '- {epic}-C1: what is true'",
                        found.number, first.line
                    ),
                )),
                None => criteria.push(found),
            },
            Err(message) => mistakes.push((line, message)),
        }
    }
    (criteria, mistakes)
}

/// The points under `## Epic criteria` with their lines, without the `- `.
fn points(text: &str) -> Vec<(usize, &str)> {
    let lines = (1..).zip(text.lines());
    let below = lines
        .skip_while(|(_, line)| line.trim_end() != CRITERIA)
        .skip(1);
    let section = below.take_while(|(_, line)| !line.starts_with('#'));
    let points = section.filter_map(|(at, line)| Some((at, line.strip_prefix("- ")?.trim())));
    points.filter(|(_, point)| !point.is_empty()).collect()
}

/// Whether the point starts with something that is meant as an ID: `E03-...`.
fn has_id(point: &str) -> bool {
    let mut chars = point.chars();
    chars.next() == Some('E') && chars.next().is_some_and(|c| c.is_ascii_digit())
}

fn criterion(epic: EpicId, line: usize, point: &str) -> Result<Criterion, String> {
    let form =
        format!("expected '- {epic}-C1: what is true' or '- {epic}-C1 [manual]: what is true'");
    if !has_id(point) {
        return Err(format!("the criterion '{point}' has no ID; {form}"));
    }
    let broken = || format!("broken criterion '{point}'; {form}");
    let (head, text) = point.split_once(':').ok_or_else(broken)?;
    let text = text.trim();
    if text.is_empty() {
        return Err(broken());
    }
    let (id, manual) = match head.split_once(' ') {
        None => (head, false),
        Some((id, "[manual]")) => (id, true),
        Some((_, "[epic]")) => {
            return Err(format!(
                "the criterion '{point}' is marked [epic], but it is about the whole epic already; {form}"
            ));
        }
        Some(_) => return Err(broken()),
    };
    let mut parts = id.split('-');
    let of_epic: EpicId = parts
        .next()
        .unwrap_or_default()
        .parse()
        .map_err(|_| broken())?;
    let (Some(last), None) = (parts.next(), parts.next()) else {
        let is_task = id.split('-').count() == 3;
        return Err(match is_task {
            true => format!("{id} is the ID of a task criterion, not of an epic criterion; {form}"),
            false => broken(),
        });
    };
    let number = super::terms::number(last, 'C', |n| format!("C{n}")).ok_or_else(broken)?;
    if of_epic != epic {
        return Err(format!(
            "the criterion {id} does not belong to {epic}; {form}"
        ));
    }
    Ok(Criterion {
        line,
        number,
        manual,
        text: text.to_owned(),
    })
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
    if let Ok(epic) = title.split(' ').next().unwrap_or_default().parse() {
        mistakes.extend(read(epic, text).1);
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

    const IDS: &str = "\
# E03 payment

Status: draft

Goal: The user can pay.

Out of scope: refunds

## Epic criteria

- E03-C1: A card is accepted.
- E03-C4 [manual]: The developer likes it.

## Decisions

- None.
";

    fn at(text: &str) -> (Vec<Criterion>, Vec<Mistake>) {
        read(EpicId::from_number(3), text)
    }

    #[test]
    fn e28_t01_c1_the_reader_gives_line_number_mark_and_text() {
        let (found, mistakes) = at(IDS);
        assert_eq!(mistakes, []);
        let first = Criterion {
            line: 11,
            number: 1,
            manual: false,
            text: "A card is accepted.".to_owned(),
        };
        let second = Criterion {
            line: 12,
            number: 4,
            manual: true,
            text: "The developer likes it.".to_owned(),
        };
        assert_eq!(found, [first, second]);
        assert_eq!(mistakes_of(IDS), []);
        // Lines of Windows are read the same.
        assert_eq!(at(&IDS.replace('\n', "\r\n")).0.len(), 2);
    }

    fn mistakes_of(text: &str) -> Vec<Mistake> {
        mistakes("E03 payment", text)
    }

    #[test]
    fn e28_t01_c2_a_draft_names_each_wrong_criterion_with_its_line() {
        for (line, expected) in [
            ("- A card is accepted.", "has no ID"),
            ("- E02-C1: A card.", "does not belong to E03"),
            ("- E03-C4: A card.", "stands twice (line 12)"),
            ("- E03-T01-C1: A card.", "ID of a task criterion"),
            ("- E03-C5 [epic]: A card.", "marked [epic]"),
            ("- E03-C5 [later]: A card.", "broken criterion"),
            ("- E03-C05: A card.", "broken criterion"),
            ("- E03-C5:", "broken criterion"),
        ] {
            let text = IDS.replace("- E03-C1: A card is accepted.", line);
            let text = if expected.contains("twice") {
                IDS.replace(
                    "- E03-C1: A card is accepted.",
                    "- E03-C1: A.\n- E03-C4: B.",
                )
            } else {
                text
            };
            let found = mistakes_of(&text);
            assert_eq!(found.len(), 1, "{line}: {found:?}");
            assert!(found[0].1.contains(expected), "{line}: {found:?}");
            assert!(found[0].1.contains("- E03-C1: what is true"), "{found:?}");
        }
        let text = IDS.replace("- E03-C1: A card is accepted.", "- one\n- E02-C1: two");
        let lines: Vec<usize> = mistakes_of(&text).iter().map(|m| m.0).collect();
        assert_eq!(lines, [11, 12]);
    }

    #[test]
    fn e28_t01_c3_an_epic_without_any_id_is_read_as_before_when_it_is_not_a_draft() {
        for status in ["Status: accepted (2026-12-21)\n\n", ""] {
            let old = IDS
                .replace("Status: draft\n\n", status)
                .replace("- E03-C1: A", "- A")
                .replace("- E03-C4 [manual]: The", "- The");
            assert_eq!(at(&old), (Vec::new(), Vec::new()), "{status}");
            assert_eq!(mistakes_of(&old), [], "{status}");
            // One line with an ID, and every line must have one.
            let mixed = old.replace("- A card", "- E03-C1: A card");
            let found = mistakes_of(&mixed);
            assert_eq!(found.len(), 1, "{status}: {found:?}");
            assert_eq!(found[0].0, if status.is_empty() { 10 } else { 12 });
            assert!(found[0].1.contains("has no ID"), "{found:?}");
        }
        let draft = IDS
            .replace("- E03-C1: A", "- A")
            .replace("- E03-C4 [manual]: The", "- The");
        assert_eq!(mistakes_of(&draft).len(), 2);
    }

    #[test]
    fn e28_t01_c4_the_frame_shows_the_form_with_the_id_of_the_epic() {
        let text = frame("E03 payment", "The user can pay.", "refunds");
        assert!(text.contains("'- E03-C1: ...'"), "{text}");
        assert!(text.contains("'- E03-C2 [manual]: ...'"), "{text}");
        assert_eq!(criteria(&text), Vec::<&str>::new());
    }

    #[test]
    fn e28_t01_c5_the_lines_for_the_notes_the_issue_and_the_pull_request_carry_the_id() {
        assert_eq!(
            criteria(IDS),
            [
                "- E03-C1: A card is accepted.",
                "- E03-C4 [manual]: The developer likes it."
            ]
        );
    }
}
