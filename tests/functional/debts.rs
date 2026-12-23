use std::fs;
use std::io;
use std::path::Path;

fn read(file: &str) -> io::Result<String> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
}

/// The single line of `debts.md` that holds `key`.
fn record(debts: &str, key: &str) -> String {
    let lines: Vec<&str> = debts.lines().filter(|line| line.contains(key)).collect();
    assert_eq!(lines.len(), 1, "{key:?} must be in one record: {lines:?}");
    lines[0].to_owned()
}

#[test]
fn e24_t06_c1_the_records_that_are_paid_end_in_what_proves_it() -> io::Result<()> {
    let debts = read("docs/plan/debts.md")?;
    let paid = [
        "byte slice (note[..12])",
        "lists the files of Claude Code (`.claude",
        "trusts DEVFLOW_COMMIT=1",
        "fix finish (T06) must handle plan.md",
        "do not list release-fix epics",
    ];
    for key in paid {
        let line = record(&debts, key);
        assert!(
            line.ends_with(')') && line[line.find(key).unwrap_or(0)..].contains("(paid: "),
            "{key:?} does not end in `(paid: ...)`: {line}"
        );
    }
    // Paid in part: the paid part is named, and what stays a debt is said.
    for key in [
        "nothing reads it",
        "resolves the latest version by the redirect",
    ] {
        let line = record(&debts, key);
        assert!(
            line.ends_with(')') && line.contains("(partly paid: ") && line.contains("stays a debt"),
            "{key:?} does not say what is paid and what stays: {line}"
        );
    }
    // The byte slice of E12 is gone from the code that the record names.
    let status = read("src/cli/status.rs")?;
    assert!(
        !status.contains("[.."),
        "status.rs cuts text with a byte slice"
    );
    Ok(())
}

#[test]
fn e24_t06_c2_the_gitignore_debt_of_the_agent_tools_is_one_record() -> io::Result<()> {
    let debts = read("docs/plan/debts.md")?;
    let lines: Vec<&str> = debts
        .lines()
        .filter(|line| line.contains("kit/gitignore"))
        .collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    Ok(())
}
