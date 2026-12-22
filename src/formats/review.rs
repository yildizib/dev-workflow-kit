//! The review of a task, a note at the end of its proof file.

use std::fmt;
use std::str::FromStr;

const HEADING: &str = "## Review";
const CODE: &str = "Reviewed code:";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    /// The fingerprint of the code that was read.
    pub code: String,
    pub date: String,
    pub findings: Vec<(State, String)>,
}

/// What becomes of a finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Open,
    Fixed,
    /// It stays, and the list of debts names it.
    Debt,
}

impl State {
    const ALL: [Self; 3] = [Self::Open, Self::Fixed, Self::Debt];

    const fn name(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Fixed => "fixed",
            Self::Debt => "debt",
        }
    }
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for State {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut states = Self::ALL.into_iter();
        let state = states.find(|state| state.name() == text);
        state.ok_or_else(|| format!("'{text}' is not open, fixed or debt"))
    }
}

/// The review in the text of a proof file.
pub fn read(proof: &str) -> Option<Review> {
    let mut lines = proof.lines().skip_while(|line| *line != HEADING).skip(1);
    let recorded = lines.find_map(|line| {
        let line = line.strip_prefix("Recorded by `devflow ")?;
        line.split_once(" review` on ").map(|(_, rest)| rest)
    });
    let date = recorded?.split('.').next()?.to_owned();
    let code = lines
        .find_map(|line| line.strip_prefix(CODE))?
        .trim()
        .to_owned();
    let findings = lines.filter_map(|line| {
        let (state, text) = line.strip_prefix("- ")?.split_once(": ")?;
        Some((state.parse().ok()?, text.to_owned()))
    });
    Some(Review {
        code,
        date,
        findings: findings.collect(),
    })
}

/// The text of a proof file with this review in the place of an earlier one. `now` is the
/// fingerprint of the code: a review of other code is marked.
pub fn with(proof: &str, review: &Review, now: &str) -> String {
    with_by("task", proof, review, now)
}

/// The same, recorded by `devflow <kind> review`: `task` or `epic`.
pub fn with_by(kind: &str, proof: &str, review: &Review, now: &str) -> String {
    let start = proof.find(&format!("\n{HEADING}\n")).unwrap_or(proof.len());
    let mut text = format!(
        "{}\n{HEADING}\n\nRecorded by `devflow {kind} review` on {}. It is a second look, not \
         proof.\n\n{CODE} {}\n",
        &proof[..start],
        review.date,
        review.code
    );
    if review.code != now {
        text += "\nOutdated: the code changed after this review.\n";
    }
    text.push('\n');
    if review.findings.is_empty() {
        text += "Nothing was found.\n";
    }
    for (state, finding) in &review.findings {
        text += &format!("- {state}: {finding}\n");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e05_t07_c1_the_review_is_a_note_that_knows_its_code() {
        let proof = "# E03-T02 card: proof\n\nFingerprint: abc\n";
        assert_eq!(read(proof), None);
        let mut review = Review {
            code: "abc".to_owned(),
            date: "2026-12-21".to_owned(),
            findings: Vec::new(),
        };
        let text = with(proof, &review, "abc");
        assert!(text.starts_with(proof), "{text}");
        assert!(
            text.ends_with("\nReviewed code: abc\n\nNothing was found.\n"),
            "{text}"
        );
        assert_eq!(read(&text), Some(review.clone()));

        review.findings = vec![
            (State::Debt, "a: b".to_owned()),
            (State::Open, "## Review".to_owned()),
        ];
        let text = with(&text, &review, "other");
        assert_eq!(text.matches("\n## Review\n").count(), 1, "{text}");
        assert!(text.contains("\nOutdated: "), "{text}");
        assert_eq!(read(&text), Some(review.clone()));
        assert!(!with(&text, &review, "abc").contains("Outdated"));
    }

    #[test]
    fn e08_t01_c2_the_review_of_an_epic_is_read_like_the_one_of_a_task() {
        let review = Review {
            code: "abc".to_owned(),
            date: "2026-12-22".to_owned(),
            findings: vec![(State::Fixed, "a".to_owned())],
        };
        let text = with_by("epic", "# E08: review\n", &review, "abc");
        assert!(
            text.contains("Recorded by `devflow epic review` on 2026-12-22."),
            "{text}"
        );
        assert_eq!(read(&text), Some(review));
    }
}
