//! The part of a file that belongs to devflow, between two marker lines.
//! Everything outside of it belongs to the project and stays as it is.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Top,
    Bottom,
}

/// Puts `block` into `text`: in the place of the block that is there, otherwise at `place`.
/// The first and the last line of `block` are the markers; a marker ends with its first word
/// that contains `devflow:`, so the remark behind it can change. `Err` is the line of a marker
/// without its partner.
pub fn put(text: &str, block: &str, place: Place) -> Result<String, usize> {
    let mark = |line: Option<&str>| {
        let line = line.unwrap_or_default();
        let from = line.find("devflow:").unwrap_or(line.len());
        let end = line[from..].find(' ').map_or(line.len(), |to| from + to);
        line[..end].to_owned()
    };
    let (first, last) = (mark(block.lines().next()), mark(block.lines().last()));

    let (mut start, mut end, mut at) = (None, None, 0);
    for (number, line) in (1..).zip(text.split_inclusive('\n')) {
        if mark(Some(line.trim_end())) == first {
            if start.is_some() {
                return Err(number);
            }
            start = Some((number, at));
        }
        at += line.len();
        if mark(Some(line.trim_end())) == last {
            if start.is_none() || end.is_some() {
                return Err(number);
            }
            end = Some(at);
        }
    }
    match (start, end) {
        (Some((_, start)), Some(end)) => Ok(format!("{}{block}{}", &text[..start], &text[end..])),
        (Some((number, _)), None) => Err(number),
        _ if text.trim().is_empty() => Ok(format!("{text}{block}")),
        _ => Ok(match place {
            Place::Top => format!("{block}\n{text}"),
            Place::Bottom => format!("{}\n{block}", with_line_end(text)),
        }),
    }
}

/// Adds `line` at the end, unless the text has it already.
pub fn add_line(text: &str, line: &str) -> String {
    if text.lines().any(|found| found.trim() == line) {
        return text.to_owned();
    }
    format!("{}{line}\n", with_line_end(text))
}

fn with_line_end(text: &str) -> String {
    let end = if text.is_empty() || text.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    format!("{text}{end}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLOCK: &str = "# devflow:start (new)\nnew\n# devflow:end\n";

    #[test]
    fn a_text_without_a_block_gets_it_at_its_place() {
        let put = |text, place| put(text, BLOCK, place).unwrap();
        assert_eq!(put("a\n\nb", Place::Top), format!("{BLOCK}\na\n\nb"));
        assert_eq!(put("a\r\nb", Place::Bottom), format!("a\r\nb\n\n{BLOCK}"));
        assert_eq!(put("a\n", Place::Bottom), format!("a\n\n{BLOCK}"));
        assert_eq!(put("", Place::Bottom), BLOCK);
        assert_eq!(put("\n", Place::Top), format!("\n{BLOCK}"));
    }

    #[test]
    fn a_block_that_is_there_is_replaced() {
        for old in [
            "# devflow:start (old)\nold\nold\n# devflow:end\n",
            "# devflow:start\r\nold\r\n# devflow:end\r\n",
        ] {
            let text = format!("a\n{old}b");
            let found = put(&text, BLOCK, Place::Top).unwrap();
            assert_eq!(found, format!("a\n{BLOCK}b"));
            assert_eq!(put(&found, BLOCK, Place::Top).unwrap(), found);
        }
    }

    #[test]
    fn a_marker_without_its_partner_is_refused_with_its_line() {
        for (text, line) in [
            ("a\n# devflow:start (old)\nb", 2),
            ("a\nb\n# devflow:end\n", 3),
            ("# devflow:start\n# devflow:start\n# devflow:end", 2),
            ("# devflow:start\n# devflow:end\n# devflow:end", 3),
        ] {
            assert_eq!(put(text, BLOCK, Place::Top), Err(line), "{text}");
        }
    }

    #[test]
    fn a_line_is_added_once() {
        assert_eq!(add_line("a", "@b"), "a\n@b\n");
        assert_eq!(add_line("a\n@b", "@b"), "a\n@b");
        assert_eq!(add_line("", "@b"), "@b\n");
    }
}
