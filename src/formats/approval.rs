//! The line that says whether the developer has approved a document: `Status: draft` or
//! `Status: accepted (2026-12-21)`.

use super::date;
use super::terms::Mistake;

const LABEL: &str = "Status:";

/// When the developer approved the document. `Ok(None)` is a draft.
pub fn read(text: &str) -> Result<Option<&str>, Mistake> {
    let Some((line, status)) = find(text) else {
        let message = format!("the document has no status; expected '{LABEL} draft'");
        return Err((1, message));
    };
    let date = status.strip_prefix("accepted (");
    let date = date.and_then(|rest| rest.strip_suffix(')'));
    match date.filter(|date| date::is_date(date)) {
        Some(date) => Ok(Some(date)),
        None if status == "draft" => Ok(None),
        None => {
            let message = format!(
                "unknown status '{status}'; expected '{LABEL} draft' or '{LABEL} accepted (<date>)'"
            );
            Err((line, message))
        }
    }
}

/// The text with the approval of this day. Without a status line nothing changes.
pub fn accept(text: &str, date: &str) -> String {
    let Some((at, _)) = find(text) else {
        return text.to_owned();
    };
    let lines = (1..).zip(text.split_inclusive('\n'));
    lines
        .map(|(number, line)| {
            if number != at {
                return line.to_owned();
            }
            let end = &line[line.trim_end_matches(['\r', '\n']).len()..];
            format!("{LABEL} accepted ({date}){end}")
        })
        .collect()
}

/// The first line that has a status, and what it says.
fn find(text: &str) -> Option<(usize, &str)> {
    let mut lines = (1..).zip(text.lines());
    lines.find_map(|(number, line)| Some((number, line.strip_prefix(LABEL)?.trim())))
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
