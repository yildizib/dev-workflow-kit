//! What the command of `coverage` gets to know. devflow reads no coverage number: the command
//! decides by its exit code alone (product document, 6.8, step 4).

use crate::formats::config::{CHANGED_FILES, THRESHOLD};

/// The command with its two places filled in. The names of the files are not put into its text:
/// the shell takes them from its arguments, so nothing in a name is ever read as a command.
pub fn command(template: &str, threshold: u32) -> String {
    template
        .replace(THRESHOLD, &threshold.to_string())
        .replace(CHANGED_FILES, "\"$@\"")
}

/// One name as an argument. One that starts with a dash is led by `./`, so the command does not
/// read it as an option.
pub fn argument(file: &str) -> String {
    match file.starts_with('-') {
        true => format!("./{file}"),
        false => file.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e27_t05_c4_the_threshold_and_the_files_are_put_in_their_places() {
        assert_eq!(command("check {threshold} x", 85), "check 85 x");
        assert_eq!(command("run {changed_files}", 80), "run \"$@\"");
        assert_eq!(command("check", 85), "check");
    }

    #[test]
    fn e27_t05_c4_a_file_with_a_dash_is_no_option() {
        for (file, expected) in [
            ("-rf", "./-rf"),
            ("--version", "./--version"),
            ("-", "./-"),
            ("src/a-b", "src/a-b"),
        ] {
            assert_eq!(argument(file), expected);
        }
    }
}
