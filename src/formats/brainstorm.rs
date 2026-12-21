//! The reader and the frame of a brainstorm: one topic, from its question to its end.

use super::terms::EpicId;
use super::{date, document};

const QUESTIONS: &str = "Open questions";

/// Every part, with what belongs into it.
const PARTS: [(&str, &str); 6] = [
    ("Question", "What do we want to find out or decide?"),
    (
        "What we know",
        "Facts and limits, and the answers to the open questions.",
    ),
    (
        "Options",
        "Each one with what speaks for it and what against it.",
    ),
    (
        QUESTIONS,
        "One per line: `- [ ] question`. An answered one becomes `- [x]` or leaves the list.",
    ),
    ("Direction", "The chosen way, and why."),
    (
        "Rough tasks",
        "A sketch: the epics, and the rough tasks of each.",
    ),
];

const IS_OPEN: &str = "open";

/// How a topic ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum End {
    Planned(Vec<EpicId>),
    /// With the reason.
    Dropped(String),
}

/// The file as `devflow brainstorm new` writes it.
pub fn frame(topic: &str) -> String {
    document::frame(topic, IS_OPEN, &PARTS)
}

/// The topic in the name of a file without its ending: `payment` in `2026-12-21-payment`.
pub fn topic(name: &str) -> Option<&str> {
    let (day, topic) = name.split_at_checked("2026-12-21".len())?;
    let topic = topic.strip_prefix('-')?;
    (date::is_date(day) && !topic.is_empty()).then_some(topic)
}

/// `None` as long as the topic is open, otherwise how it ended. The error says what is wrong
/// with the status.
pub fn end(text: &str) -> Result<Option<&str>, String> {
    match document::status(text) {
        Some((_, IS_OPEN)) => Ok(None),
        Some((_, status))
            if ["planned", "dropped"]
                .iter()
                .any(|end| status.starts_with(end)) =>
        {
            Ok(Some(status))
        }
        Some((line, status)) => Err(format!(
            "unknown status '{status}' in line {line}; expected 'Status: open'"
        )),
        None => Err("no status; expected 'Status: open'".to_owned()),
    }
}

/// The questions without an answer. `None` when the part is not there, so that nobody knows.
pub fn questions(text: &str) -> Option<Vec<String>> {
    let visible = document::visible(text);
    let (_, lines) = document::part(&visible, QUESTIONS)?;
    let mut questions = Vec::new();
    let mut has_item = false;
    for line in lines {
        // More text of the item above it.
        if has_item && line.starts_with([' ', '\t']) {
            continue;
        }
        has_item = true;
        let item = line.trim().trim_start_matches(['-', '*', ' ']);
        let is_answered = item.starts_with("[x]") || item.starts_with("[X]");
        if !is_answered && !item.trim_end_matches('.').eq_ignore_ascii_case("none") {
            questions.push(item.trim_start_matches("[ ]").trim().to_owned());
        }
    }
    Some(questions)
}

/// The text of the closed topic.
pub fn close(text: &str, end: &End, date: &str) -> String {
    let status = match end {
        End::Planned(epics) => {
            let epics: Vec<_> = epics.iter().map(ToString::to_string).collect();
            format!("planned as {} ({date})", epics.join(", "))
        }
        End::Dropped(reason) => format!("dropped ({date}): {reason}"),
    };
    document::with_status(text, &status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e04_t06_c1_a_new_topic_is_open_and_has_its_parts() {
        let text = frame("payment");
        assert!(text.starts_with("# payment\n\nStatus: open\n"));
        assert_eq!(text.matches("\n## ").count(), 6);
        assert_eq!(end(&text), Ok(None));
        assert_eq!(questions(&text), Some(Vec::new()));
        assert_eq!(topic("2026-12-21-card-payment"), Some("card-payment"));
        for other in [
            "2026-12-21",
            "2026-12-21-",
            "notes",
            "çöğüçöğü-a",
            "2026-1-21-payment",
        ] {
            assert_eq!(topic(other), None, "{other}");
        }
    }

    #[test]
    fn e04_t06_c2_questions_without_an_answer_are_found() {
        let with = |list: &str| {
            let text =
                frame("payment").replace("leaves the list. -->\n", &format!("-->\n\n{list}\n"));
            questions(&text).unwrap()
        };
        for none in [
            "None.",
            "- none",
            "- [x] Which bank?\n  Ours, since May.",
            "### Later",
            "",
        ] {
            assert_eq!(with(none), [""; 0], "{none}");
        }
        assert_eq!(
            with("- [ ] Which bank?\n  Ours?\n- [x] When?\n* Which card?\nWho pays?"),
            ["Which bank?", "Which card?", "Who pays?"]
        );
        assert_eq!(questions("# payment\n"), None);
    }

    #[test]
    fn e04_t06_c2_the_end_is_written_into_the_status() {
        let text = frame("payment");
        let epics = ["E02", "E03"].map(|id| id.parse().unwrap()).to_vec();
        let planned = close(&text, &End::Planned(epics), "2026-12-21");
        assert_eq!(end(&planned), Ok(Some("planned as E02, E03 (2026-12-21)")));
        let dropped = close(&text, &End::Dropped("too expensive".into()), "2026-12-21");
        assert_eq!(
            end(&dropped),
            Ok(Some("dropped (2026-12-21): too expensive"))
        );
        assert!(end("# payment\n").is_err());
        assert!(end("Status: later\n").is_err());
    }
}
