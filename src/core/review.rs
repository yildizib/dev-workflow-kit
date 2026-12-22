//! What a review means for its task (product document, 6.6, step 10).

use crate::formats::review::{Review, State};

/// Writes a finding down. One that is there already gets another state.
pub fn note(review: &mut Review, state: State, finding: &str) {
    let mut findings = review.findings.iter_mut();
    match findings.find(|(_, text)| text == finding) {
        Some((old, _)) => *old = state,
        None => review.findings.push((state, finding.to_owned())),
    }
}

/// The findings nobody has decided about.
pub fn open(review: &Review) -> Vec<&str> {
    let findings = review.findings.iter();
    let open = findings.filter(|(state, _)| *state == State::Open);
    open.map(|(_, finding)| finding.as_str()).collect()
}

/// Why the task cannot be finished. `code` is the fingerprint of its code; `is_required` is
/// what the configuration says.
pub fn problem(review: Option<&Review>, code: &str, is_required: bool) -> Option<String> {
    problem_of("task", review, code, is_required)
}

/// The same for the review of a `task` or of an `epic`.
pub fn problem_of(
    kind: &str,
    review: Option<&Review>,
    code: &str,
    is_required: bool,
) -> Option<String> {
    if let Some(open) = review.map(open).filter(|open| !open.is_empty()) {
        return Some(format!(
            "the review has open findings: {}. Say of each whether it is fixed or a debt, with \
             `devflow {kind} review finding fixed <what>` or `... finding debt <what>`",
            open.join("; ")
        ));
    }
    let what = match review {
        _ if !is_required => return None,
        Some(review) if review.code == code => return None,
        Some(_) => "the review is for other code".to_owned(),
        None => format!("the {kind} has no review"),
    };
    Some(format!(
        "{what}, and this project demands one. `devflow {kind} review` shows what to read"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e05_t07_c3_a_demanded_review_must_be_there_and_be_for_this_code() {
        let mut review = Review {
            code: "abc".to_owned(),
            date: "2026-12-21".to_owned(),
            findings: Vec::new(),
        };
        let why = |review: Option<&Review>, required| problem(review, "abc", required);
        assert_eq!(why(None, false), None);
        assert!(why(None, true).unwrap().contains("has no review"));
        assert_eq!(why(Some(&review), true), None);
        review.code = "old".to_owned();
        assert_eq!(why(Some(&review), false), None);
        assert!(why(Some(&review), true).unwrap().contains("other code"));

        // A finding is decided in every project.
        review.code = "abc".to_owned();
        note(&mut review, State::Open, "a");
        note(&mut review, State::Open, "b");
        for required in [false, true] {
            assert!(why(Some(&review), required).unwrap().contains("a; b"));
        }
        note(&mut review, State::Fixed, "a");
        note(&mut review, State::Debt, "b");
        assert_eq!(review.findings.len(), 2);
        assert_eq!(why(Some(&review), true), None);
    }

    #[test]
    fn e08_t01_c3_the_words_of_the_problem_name_the_epic_review() {
        let mut review = Review {
            code: "old".to_owned(),
            date: "2026-12-22".to_owned(),
            findings: Vec::new(),
        };
        let why = problem_of("epic", None, "abc", true).unwrap();
        assert!(why.contains("the epic has no review") && why.contains("`devflow epic review`"));
        let why = problem_of("epic", Some(&review), "abc", true).unwrap();
        assert!(why.contains("other code"), "{why}");
        note(&mut review, State::Open, "x");
        let why = problem_of("epic", Some(&review), "old", true).unwrap();
        assert!(why.contains("`devflow epic review finding fixed"), "{why}");
    }
}
