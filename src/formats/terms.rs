//! What the plan files have in common: IDs, statuses and the error of a reader.

use std::fmt;
use std::str::FromStr;

/// The number in an ID such as `E03`, only in the one spelling that `write` gives:
/// not `E3`, `E003` or `E+3`.
pub(super) fn number(text: &str, letter: char, write: impl Fn(u32) -> String) -> Option<u32> {
    text.strip_prefix(letter)?
        .parse()
        .ok()
        .filter(|number| write(*number) == text)
}

/// The ID of an epic, for example `E03`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EpicId(u32);

impl EpicId {
    /// The ID with this number, for example 4 for `E04`.
    pub const fn from_number(number: u32) -> Self {
        Self(number)
    }

    pub const fn number(self) -> u32 {
        self.0
    }
}

impl fmt::Display for EpicId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "E{:02}", self.0)
    }
}

impl FromStr for EpicId {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        number(text, 'E', |id| Self(id).to_string())
            .map(Self)
            .ok_or_else(|| format!("'{text}' is not an epic ID such as E03"))
    }
}

/// Whether the text can be a part of the name of a branch, a folder and a file.
pub fn is_name(text: &str) -> bool {
    let is_allowed = |c: u8| c.is_ascii_alphanumeric() || c == b'-';
    !text.is_empty() && text.bytes().all(is_allowed)
}

/// A name as people write it, as a part of the name of a branch: `Card registration` gives
/// `card-registration`. Letters of every language stay. A mark that is a character of its own is
/// left out, for example the dot that the lower case of `İ` has.
pub fn branch_word(name: &str) -> String {
    let is_mark = |c: &char| ('\u{300}'..='\u{36f}').contains(c);
    let mut word = String::new();
    for c in name.to_lowercase().chars().filter(|c| !is_mark(c)) {
        if c.is_alphanumeric() {
            word.push(c);
        } else if !word.is_empty() && !word.ends_with('-') {
            word.push('-');
        }
    }
    word.truncate(word.trim_end_matches('-').len());
    word
}

/// Where an epic or a task stands in the status cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Planned,
    InProgress,
    Blocked,
    Verified,
    Accepted,
    Completed,
    Cancelled,
}

impl Status {
    pub(super) const ALL: [Self; 7] = [
        Self::Planned,
        Self::InProgress,
        Self::Blocked,
        Self::Verified,
        Self::Accepted,
        Self::Completed,
        Self::Cancelled,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::InProgress => "in_progress",
            Self::Blocked => "blocked",
            Self::Verified => "verified",
            Self::Accepted => "accepted",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Status {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|status| status.name() == text)
            .ok_or_else(|| {
                let known = Self::ALL.map(Self::name).join(", ");
                format!("unknown status '{text}'; known are: {known}")
            })
    }
}

/// A line, counted from 1, and what is wrong there.
pub type Mistake = (usize, String);

/// Why a file was refused, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadError {
    pub file: String,
    /// Counted from 1.
    pub line: usize,
    pub message: String,
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.file, self.line, self.message)
    }
}

impl std::error::Error for ReadError {}

#[cfg(test)]
mod tests {
    use super::branch_word;

    #[test]
    fn e26_t01_c1_everything_between_letters_and_digits_becomes_one_dash() {
        for (name, word) in [
            ("Card registration", "card-registration"),
            ("card-crash", "card-crash"),
            ("  a -- b..c@{d}~ ", "a-b-c-d"),
            ("Çıkış İŞLEMİ 2", "çıkış-işlemi-2"),
            ("O\u{308}deme", "odeme"),
            ("支払い", "支払い"),
            ("../.lock", "lock"),
            ("!!!", ""),
        ] {
            assert_eq!(branch_word(name), word, "{name}");
        }
    }
}
