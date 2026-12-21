//! The line that says whether the developer has approved a document: `Status: draft` or
//! `Status: accepted (2026-12-21)`.

use super::terms::Mistake;
use super::{date, document};

/// When the developer approved the document. `Ok(None)` is a draft.
pub fn read(text: &str) -> Result<Option<&str>, Mistake> {
    let Some((line, status)) = document::status(text) else {
        let message = "the document has no status; expected 'Status: draft'".to_owned();
        return Err((1, message));
    };
    let (status, _) = with_note(status);
    let date = status.strip_prefix("accepted (");
    let date = date.and_then(|rest| rest.strip_suffix(')'));
    match date.filter(|date| date::is_date(date)) {
        Some(date) => Ok(Some(date)),
        None if status == "draft" => Ok(None),
        None => {
            let message = format!(
                "unknown status '{status}'; expected 'Status: draft' or 'Status: accepted (<date>)'"
            );
            Err((line, message))
        }
    }
}

/// The text with the approval of this day. Without a status line nothing changes.
pub fn accept(text: &str, date: &str) -> String {
    let (_, note) = document::status(text).map_or(("", ""), |(_, status)| with_note(status));
    document::with_status(text, &format!("accepted ({date}){note}"))
}

/// The status, and what the line says after it: `. Source: the old plan`.
fn with_note(status: &str) -> (&str, &str) {
    status.split_at(status.find('.').unwrap_or(status.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_approval_is_read_and_written() {
        let draft = "# Product\r\n\r\nStatus: draft\r\n\r\nStatus: of the user\r\n";
        assert_eq!(read(draft), Ok(None));
        let accepted = accept(draft, "2026-12-21");
        assert_eq!(
            accepted,
            "# Product\r\n\r\nStatus: accepted (2026-12-21)\r\n\r\nStatus: of the user\r\n"
        );
        assert_eq!(read(&accepted), Ok(Some("2026-12-21")));
        let again = accept(&accepted, "2027-01-02");
        assert_eq!(read(&again), Ok(Some("2027-01-02")));
        let with_note = accept("Status: draft. Source: a.md.\n", "2026-12-21");
        assert_eq!(with_note, "Status: accepted (2026-12-21). Source: a.md.\n");
        assert_eq!(read(&with_note), Ok(Some("2026-12-21")));
    }

    #[test]
    fn a_missing_or_unknown_status_is_a_mistake() {
        assert_eq!(read("# Product\n").unwrap_err().0, 1);
        assert_eq!(accept("# Product\n", "2026-12-21"), "# Product\n");
        for status in [
            "",
            "accepted",
            "accepted (soon)",
            "accepted (2026-12-21) by me",
        ] {
            let (line, message) = read(&format!("# Product\nStatus: {status}\n")).unwrap_err();
            assert_eq!(line, 2);
            assert!(message.contains(&format!("'{status}'")), "{message}");
        }
    }
}
