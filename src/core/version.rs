//! The version that the project reports, against the version number of a release.

use super::kit::CONFIG;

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
