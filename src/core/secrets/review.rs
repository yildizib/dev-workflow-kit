//! What the agent found when it read the staged changes itself.

use super::allowed::one_line;

/// The result of one reading. It holds for exactly one staged content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    /// The ID that git gives to the whole staged content.
    pub content: String,
    pub result: Reading,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reading {
    Clean,
    Finding(String),
    /// The developer released the finding.
    Released {
        reason: String,
    },
}

impl Review {
    /// `None` when the text is no review; it is the same as none at all.
    pub fn read(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        let content = lines.next()?.to_owned();
        let result = match lines.next()?.split_once(' ') {
            None => Reading::Clean,
            Some(("finding", what)) => Reading::Finding(what.to_owned()),
            Some(("released", reason)) => Reading::Released {
                reason: reason.to_owned(),
            },
            Some(_) => return None,
        };
        Some(Self { content, result })
    }

    pub fn text(&self) -> String {
        let result = match &self.result {
            Reading::Clean => "clean".to_owned(),
            Reading::Finding(what) => format!("finding {}", one_line(what)),
            Reading::Released { reason } => format!("released {}", one_line(reason)),
        };
        format!("{}\n{result}\n", self.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_review_is_read_as_it_was_written() {
        for result in [
            Reading::Clean,
            Reading::Finding("a.md:3 a password".into()),
            Reading::Released { reason: "b".into() },
        ] {
            let content = "0a1b".to_owned();
            let review = Review { content, result };
            assert_eq!(Review::read(&review.text()), Some(review));
        }
        for text in ["", "0a1b", "0a1b\nother thing\n"] {
            assert_eq!(Review::read(text), None, "{text}");
        }
    }
}
