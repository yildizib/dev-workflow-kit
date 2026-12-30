//! The mark of an approval (product document, section 9). A command that records an approval
//! of the developer works for an agent only when the hook asked the developer for this very
//! command and these very documents. The mark stops an accident; it does not stop an agent that
//! forges it. No files and no clock here: the adapter keeps the marks and tells the time.

/// How long a question of the hook stays valid, in seconds.
pub const VALID_SECONDS: u64 = 10 * 60;

/// How long a mark of a command that began is kept, in seconds.
pub const KEPT_SECONDS: u64 = 24 * 60 * 60;

/// The commands that record an approval of the developer, as the words after `devflow`.
const COMMANDS: [[&str; 2]; 6] = [
    ["product", "check"],
    ["plan", "check"],
    ["plan", "change"],
    ["epic", "start"],
    ["epic", "update"],
    ["epic", "cancel"],
];

/// The words of the arguments of `devflow`, one by one, without the tag of a model (`AI-...`),
/// which is no part of what the developer approves.
pub fn words<'a>(args: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    args.into_iter()
        .flat_map(str::split_whitespace)
        .filter(|word| !word.starts_with("AI-"))
        .map(str::to_owned)
        .collect()
}

/// Whether the words are a command that records an approval.
pub fn is_approval(words: &[String]) -> bool {
    let named = |pair: &[&str; 2]| words.len() > 2 && words[0] == pair[0] && words[1] == pair[1];
    COMMANDS.iter().any(named) && words[2..].iter().any(|word| word == "--approved")
}

/// The text without the lines `Status:`, `Issue:` and `status:`, which a command of the approval
/// itself writes (the last one stands in the plan and the tasks), and without empty lines, as
/// a written line brings one with it.
pub fn without_written_lines(text: &str) -> String {
    text.lines()
        .filter(|line| {
            !line.trim().is_empty()
                && !line.starts_with("Status:")
                && !line.starts_with("Issue:")
                && !line.starts_with("status:")
        })
        .fold(String::new(), |mut all, line| {
            all.push_str(line);
            all.push('\n');
            all
        })
}

/// The name of a mark: it holds for these words and this content only. A hash of 64 bits is
/// enough, as no one is kept out by it.
pub fn key(words: &[String], content: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |bytes: &[u8]| {
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
    };
    feed(words.join(" ").as_bytes());
    feed(&[0]);
    feed(content.as_bytes());
    format!("{hash:016x}")
}

/// The marks that a file holds: a line is the second of the time and the key.
pub fn read(text: &str) -> Vec<(u64, String)> {
    text.lines()
        .filter_map(|line| {
            let (time, key) = line.split_once(' ')?;
            Some((time.parse().ok()?, key.to_owned()))
        })
        .collect()
}

/// The text of a file of marks.
pub fn write(marks: &[(u64, String)]) -> String {
    marks
        .iter()
        .map(|(time, key)| format!("{time} {key}\n"))
        .collect()
}

/// Whether a question of the hook for `key` was asked in the last ten minutes of `now`.
pub fn is_fresh(marks: &[(u64, String)], key: &str, now: u64) -> bool {
    marks
        .iter()
        .any(|(time, one)| one == key && now.saturating_sub(*time) <= VALID_SECONDS)
}

/// The marks that are not too old, and not `key`.
pub fn kept(
    marks: Vec<(u64, String)>,
    key: Option<&str>,
    now: u64,
    longest: u64,
) -> Vec<(u64, String)> {
    marks
        .into_iter()
        .filter(|(time, one)| now.saturating_sub(*time) <= longest && Some(one.as_str()) != key)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(text: &str) -> Vec<String> {
        words(text.split(' '))
    }

    #[test]
    fn the_six_commands_with_the_approval_are_found() {
        for text in [
            "product check --approved",
            "plan check --approved",
            "plan change --approved the reason",
            "epic start --approved AI-claude-opus",
            "epic update --cancel E01-T01 --approved a reason",
            "epic cancel --approved no money",
        ] {
            assert!(is_approval(&of(text)), "{text}");
        }
        for text in [
            "product check",
            "epic start E01",
            "epic check --approved",
            "task finish --approved",
            "plan",
            "",
        ] {
            assert!(!is_approval(&of(text)), "{text}");
        }
    }

    #[test]
    fn the_tag_of_a_model_is_no_part_of_the_words() {
        assert_eq!(
            of("epic start --approved AI-a-b"),
            of("epic start --approved")
        );
        assert_eq!(words(["a  b", "c"]), ["a", "b", "c"]);
    }

    #[test]
    fn the_key_follows_the_words_and_the_content_but_not_the_written_lines() {
        let text = "# Epic\nStatus: draft\nIssue: pending\n- C1: one\n";
        let after = "# Epic\nStatus: accepted (2026-12-29)\nIssue: github#4\n- C1: one\n";
        let command = of("epic start --approved");
        let key_of = |text: &str| key(&command, &without_written_lines(text));
        assert_eq!(key_of(text), key_of(after));
        assert_ne!(key_of(text), key_of(&text.replace("one", "two")));
        let other = of("epic update --approved x");
        assert_ne!(key(&command, "a"), key(&other, "a"));
    }

    #[test]
    fn a_question_is_valid_for_ten_minutes_only() {
        let marks = read(&write(&[(1000, "k".to_owned())]));
        assert!(is_fresh(&marks, "k", 1000 + VALID_SECONDS));
        assert!(!is_fresh(&marks, "k", 1000 + VALID_SECONDS + 1));
        assert!(!is_fresh(&marks, "other", 1000));
        assert!(kept(marks.clone(), None, 1000 + KEPT_SECONDS + 1, KEPT_SECONDS).is_empty());
        assert!(kept(marks, Some("k"), 1000, KEPT_SECONDS).is_empty());
    }
}
