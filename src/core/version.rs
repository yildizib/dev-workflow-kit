//! The version that the project reports, against the version number of a release.

use super::kit::CONFIG;
use crate::formats::config::NUMBER;

/// The line that says a version was not compared, and what would compare it.
pub fn not_checked() -> String {
    format!(
        "The version of the project was not checked: name the command that prints it in {CONFIG} \
         with `version: <command>`."
    )
}

/// Why a release or a hotfix cannot go on: the project reports another version than the number
/// that it is asked for. `place` says where the project was asked, `command` how.
pub fn differs(place: &str, command: &str, expected: &str, reported: &str) -> String {
    format!(
        "the project reports version {reported} on {place}, and this is version {expected}. \
         Raise the version of the project to {expected} (it is read by `{command}`, \
         {CONFIG} key `version`), commit it, and run the command again."
    )
}

/// The line of `release check` when the version is raised later. `reported` is what the project
/// says now, when it names the command that prints its version.
pub fn is_raised_later(command: &str, version: &str, reported: Option<&str>) -> String {
    let now = match reported {
        Some(reported) => format!("The project reports version {reported} now. "),
        None => format!("{} ", not_checked()),
    };
    let command = command.replace(NUMBER, version);
    format!("{now}`devflow release start {version}` raises it to {version} with `{command}`.")
}

/// What the command that raises the version did, when nothing speaks against it.
pub fn was_run(command: &str, version: &str, has_changed: bool) -> String {
    let command = command.replace(NUMBER, version);
    match has_changed {
        true => format!(
            "The version of the project is raised to {version} with `{command}`, in a commit of \
             its own."
        ),
        false => format!("`{command}` was run for {version} and changed nothing."),
    }
}

/// How many of the last lines of a failed command are shown.
const LAST_LINES: usize = 20;

/// Why the command that raises the version failed: how it ended and what it said last.
pub fn failed(status: &str, said: &str) -> String {
    let lines: Vec<_> = said.trim().lines().collect();
    let last = lines[lines.len().saturating_sub(LAST_LINES)..].join("\n");
    match (last.is_empty(), lines.len() > LAST_LINES) {
        (true, _) => format!("the command failed ({status}) and said nothing."),
        (_, false) => format!("the command failed ({status}):\n\n{last}"),
        (_, true) => format!(
            "the command failed ({status}). Its last {LAST_LINES} lines of {}:\n\n{last}",
            lines.len()
        ),
    }
}

/// Why the version was not raised.
pub fn not_raised(command: &str, version: &str, why: &str) -> String {
    let command = command.replace(NUMBER, version);
    format!(
        "the version was not raised to {version} by `{command}` ({CONFIG} key `raise_version`): \
         {why}"
    )
}

/// What the approval of a hotfix says when the version was not raised. The approved plan stays
/// committed, and the developer raises the version by hand. `why` is a clause that says the
/// version was not raised.
pub fn hotfix_not_raised(why: &str, epic: &str, version: &str) -> String {
    format!(
        "the approved plan is committed and stays, but {why}\n\n\
         Raise the version to {version} by hand on this branch and commit it as `{}`; \
         `devflow fix verify` compares it.",
        raise_subject(epic, version)
    )
}

/// The first line of the commit that raises the version of a hotfix.
pub fn raise_subject(epic: &str, version: &str) -> String {
    format!("{epic}: Raise the version to {version}")
}

/// Why the command of the version gave none.
pub fn unreadable(command: &str, said: &str) -> String {
    let said = said.trim();
    match said.is_empty() {
        true => format!("the command of the version, `{command}`, printed nothing."),
        false => {
            format!("the command of the version, `{command}`, failed or printed nothing: {said}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e21_t01_c3_the_message_names_both_numbers_the_place_and_the_setting() {
        let text = differs("develop", "sh version.sh", "0.3.0", "0.1.0");
        for part in ["0.1.0", "0.3.0", "develop", "sh version.sh", "version"] {
            assert!(text.contains(part), "{part}: {text}");
        }
    }

    #[test]
    fn e26_t04_c3_a_failed_command_is_told_with_its_end_and_its_last_lines() {
        assert!(failed("exit status: 4", "\n").ends_with("(exit status: 4) and said nothing."));
        let short = failed("exit status: 1", "one\ntwo\n");
        assert!(short.ends_with(":\n\none\ntwo"), "{short}");
        let long: Vec<_> = (1..=30).map(|number| format!("line {number}.")).collect();
        let long = failed("exit status: 1", &long.join("\n"));
        assert!(long.contains("last 20 lines of 30"), "{long}");
        assert!(
            long.contains("line 11.") && long.contains("line 30."),
            "{long}"
        );
        assert!(!long.contains("line 10."), "{long}");
    }

    #[test]
    fn e26_t05_c2_the_message_says_what_stays_and_how_to_go_on() {
        let text = hotfix_not_raised("the version was not raised: it broke", "E04", "0.1.1");
        for part in ["committed and stays", "it broke", "by hand", "0.1.1"] {
            assert!(text.contains(part), "{part}: {text}");
        }
        assert!(text.contains("`E04: Raise the version to 0.1.1`"), "{text}");
        assert!(!text.contains("again"), "{text}");
    }

    #[test]
    fn e21_t01_c5_the_note_names_the_setting() {
        assert!(not_checked().contains("version: <command>"));
        assert!(not_checked().contains(CONFIG));
    }

    #[test]
    fn e21_t01_c2_a_command_that_printed_nothing_says_so() {
        assert!(unreadable("x", "").contains("printed nothing"));
        assert!(unreadable("x", "boom\n").contains("boom"));
    }
}
