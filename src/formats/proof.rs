//! The proof file of a task, `proofs/T01.md`. Only commands write it.

const FINGERPRINT: &str = "Fingerprint:";

/// What `devflow task verify` found out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proof {
    /// For example `E03-T02 card`.
    pub title: String,
    pub date: String,
    pub fingerprint: String,
    pub criteria: Vec<Row>,
    /// The name of each check and how it ended.
    pub checks: Vec<(String, String)>,
}

/// One criterion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// With its mark: `E03-T02-C1` or `E03-T02-C2 [epic]`.
    pub criterion: String,
    pub shows: String,
    pub tests: Vec<String>,
    /// `green`, `red`, `empty` or `open`.
    pub result: String,
}

pub fn write(proof: &Proof) -> String {
    write_by("task", proof)
}

/// The proof as `devflow <kind> verify` writes it: `task` or `epic`.
pub fn write_by(kind: &str, proof: &Proof) -> String {
    let mut text = format!(
        "# {}: proof\n\nWritten by `devflow {kind} verify` on {}. It is never edited by hand.\n\n\
         {FINGERPRINT} {}\n\n## Criteria\n\n\
         | Criterion | What it shows | Tests | Result |\n|---|---|---|---|\n",
        proof.title, proof.date, proof.fingerprint
    );
    for row in &proof.criteria {
        let tests: Vec<_> = row.tests.iter().map(|name| cell(name)).collect();
        text += &format!(
            "| {} | {} | {} | {} |\n",
            row.criterion,
            cell(&row.shows),
            tests.join("<br>"),
            row.result
        );
    }
    text += "\n## Checks\n\n| Check | Result |\n|---|---|\n";
    for (name, result) in &proof.checks {
        text += &format!("| {name} | {} |\n", cell(result));
    }
    text
}

/// The result in the row of a criterion, which is named with its mark.
pub fn result<'a>(text: &'a str, criterion: &str) -> Option<&'a str> {
    let row = row(text, criterion)?.trim_end().strip_suffix('|')?;
    Some(row.rsplit_once('|')?.1.trim())
}

/// The text with the answer of the developer in the row of a `[manual]` criterion.
pub fn with_answer(text: &str, criterion: &str, date: &str) -> Option<String> {
    let old = row(text, criterion)?;
    let start = old.strip_suffix("|  | open |")?;
    let new = format!("{start}| answer of the developer on {date} | yes |");
    Some(text.replacen(old, &new, 1))
}

/// The text without the row of a criterion; `None` when it has none.
pub fn without(text: &str, criterion: &str) -> Option<String> {
    let row = row(text, criterion)?;
    Some(text.replacen(&format!("{row}\n"), "", 1))
}

fn row<'a>(text: &'a str, criterion: &str) -> Option<&'a str> {
    let start = format!("| {criterion} | ");
    text.lines().find(|line| line.starts_with(&start))
}

/// Whether the proof of an epic says that everything it ran is green.
pub fn is_verified(text: &str) -> bool {
    let mut lines = text.lines().skip_while(|line| *line != "## Result");
    lines.nth(2) == Some("verified")
}

/// The criteria that nobody answered yet: their label and what they say.
pub fn open_rows(text: &str) -> Vec<(String, String)> {
    let rows = text.lines().filter_map(|line| {
        let cells: Vec<&str> = line
            .strip_prefix("| ")?
            .strip_suffix(" |")?
            .split(" | ")
            .collect();
        match cells[..] {
            [label, shows, _, "open"] if label.contains("-C") => {
                Some((label.to_owned(), shows.to_owned()))
            }
            _ => None,
        }
    });
    rows.collect()
}

/// The proof of an epic with the acceptance of the developer in the place of an earlier one.
pub fn with_acceptance(text: &str, date: &str, fingerprint: &str) -> String {
    let start = text.find("\n## Acceptance\n").unwrap_or(text.len());
    format!(
        "{}\n## Acceptance\n\nAccepted by the developer on {date}.\n\nAccepted code: {fingerprint}\n",
        text[..start].trim_end_matches('\n').to_owned() + "\n"
    )
}

/// The fingerprint of the code that the developer accepted.
pub fn accepted_code(text: &str) -> Option<&str> {
    let mut lines = text.lines().skip_while(|line| *line != "## Acceptance");
    lines
        .find_map(|line| line.strip_prefix("Accepted code: "))
        .map(str::trim)
}

/// The demo part of a proof.
pub fn demo(text: &str) -> Option<String> {
    let start = text.find("\n## Demo\n")? + 1;
    let rest = &text[start..];
    let end = rest[1..].find("\n## ").map_or(rest.len(), |at| at + 2);
    Some(rest[..end].to_owned())
}

/// Text that stays in its cell of a table.
fn cell(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    text.replace('\\', "\\\\").replace('|', "\\|")
}

/// Whether every check of the proof passed, and there is at least one.
pub fn checks_passed(text: &str) -> bool {
    let Some((_, checks)) = text.split_once("\n## Checks\n") else {
        return false;
    };
    let rows = checks.lines().filter(|line| line.starts_with("| "));
    // The first two lines of the table are its head and its rule.
    let results: Vec<_> = rows.skip(1).map(result_of).collect();
    !results.is_empty() && results.iter().all(|result| *result == Some("passed"))
}

fn result_of(row: &str) -> Option<&str> {
    Some(row.trim_end().strip_suffix('|')?.rsplit_once('|')?.1.trim())
}

/// The code the proof was made for.
pub fn fingerprint(text: &str) -> Option<&str> {
    let mut lines = text.lines();
    let value = lines
        .find_map(|line| line.strip_prefix(FINGERPRINT))?
        .trim();
    (!value.is_empty()).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e05_t06_c1_every_criterion_has_its_row() {
        let row = |criterion: &str, tests: &[&str], result: &str| Row {
            criterion: criterion.to_owned(),
            shows: "a | b".to_owned(),
            tests: tests.iter().map(ToString::to_string).collect(),
            result: result.to_owned(),
        };
        let proof = Proof {
            title: "E03-T02 card".to_owned(),
            date: "2026-12-21".to_owned(),
            fingerprint: "abc".to_owned(),
            criteria: vec![
                row(
                    "E03-T02-C1",
                    &["x::e03_t02_c1", "E03-T02-C1:\na|b"],
                    "green",
                ),
                row("E03-T02-C2 [epic]", &[], "open"),
            ],
            checks: vec![("lint".to_owned(), "passed".to_owned())],
        };
        let text = write(&proof);
        assert_eq!(fingerprint(&text), Some("abc"));
        for line in [
            "# E03-T02 card: proof",
            "| E03-T02-C1 | a \\| b | x::e03_t02_c1<br>E03-T02-C1: a\\|b | green |",
            "| E03-T02-C2 [epic] | a \\| b |  | open |",
            "| lint | passed |",
        ] {
            assert!(text.lines().any(|other| other == line), "{line}\n{text}");
        }
        assert_eq!(result(&text, "E03-T02-C1"), Some("green"));
        assert_eq!(result(&text, "E03-T02-C2"), None);
        assert_eq!(result(&text, "E03-T02-C2 [epic]"), Some("open"));
        let answered = with_answer(&text, "E03-T02-C2 [epic]", "2027-01-02").unwrap();
        assert_eq!(result(&answered, "E03-T02-C2 [epic]"), Some("yes"));
        assert!(answered.contains("| a \\| b | answer of the developer on 2027-01-02 |"));
        assert_eq!(with_answer(&text, "E03-T02-C1", "2027-01-02"), None);
        let short = without(&text, "E03-T02-C1").unwrap();
        assert_eq!(result(&short, "E03-T02-C1"), None);
        assert_eq!(result(&short, "E03-T02-C2 [epic]"), Some("open"));
        assert_eq!(without(&short, "E03-T02-C1"), None);
    }

    #[test]
    fn the_fingerprint_is_read_from_its_line() {
        assert_eq!(fingerprint("# T01\n\nFingerprint: abc\n"), Some("abc"));
        for text in ["", "# T01\n", "Fingerprint: \n", "a Fingerprint: abc\n"] {
            assert_eq!(fingerprint(text), None, "{text}");
        }
    }

    #[test]
    fn e05_t11_c2_checks_are_passed_only_when_every_one_passed() {
        let table =
            |rows: &str| format!("# t\n\n## Checks\n\n| Check | Result |\n|---|---|\n{rows}");
        assert!(checks_passed(&table(
            "| format | passed |\n| lint | passed |\n"
        )));
        assert!(!checks_passed(&table(
            "| format | passed |\n| lint | failed |\n"
        )));
        assert!(!checks_passed(&table("")));
        assert!(!checks_passed("# t\n\nno table\n"));
    }

    #[test]
    fn e08_t03_c1_the_proof_of_an_epic_knows_its_result_its_open_rows_and_its_acceptance() {
        let text = "# E02 x: proof\n\nFingerprint: abc\n\n## Criteria\n\n\
                    | Criterion | What it shows | Tests | Result |\n|---|---|---|---|\n\
                    | E02-T01-C1 | a | t | green |\n\
                    | E02-T01-C2 [manual] | It is so. |  | open |\n\n\
                    ## Result\n\nverified\n\n## Demo\n\nStep one.\n";
        assert!(is_verified(text));
        assert!(!is_verified(
            &text.replace("\nverified\n", "\nnot verified: x\n")
        ));
        assert!(!is_verified("# nothing\n"));
        assert_eq!(
            open_rows(text),
            vec![("E02-T01-C2 [manual]".to_owned(), "It is so.".to_owned())]
        );
        assert_eq!(demo(text).as_deref(), Some("## Demo\n\nStep one.\n"));
        assert_eq!(accepted_code(text), None);
        let accepted = with_acceptance(text, "2026-12-22", "abc");
        assert_eq!(accepted_code(&accepted), Some("abc"));
        // A second acceptance takes the place of the first.
        let again = with_acceptance(&accepted, "2026-12-23", "def");
        assert_eq!(again.matches("## Acceptance").count(), 1, "{again}");
        assert_eq!(accepted_code(&again), Some("def"));
    }
}
