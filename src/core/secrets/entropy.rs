//! Text that looks random. A name has long parts of one kind of letter; a key changes between
//! small letters, capitals and digits all the time.

use std::ops::Range;

use super::{Kind, Match, is_placeholder, pieces};

/// Shorter text looks random by chance; longer text is a picture or other data.
const LENGTH: Range<usize> = 24..400;

/// Shannon entropy in bits for each character.
const ENTROPY: f64 = 3.5;

pub fn find(line: &str) -> Vec<Match> {
    let mut found = Vec::new();
    for piece in pieces(line, |char| {
        char.is_ascii_alphanumeric() || "+/=_-".contains(char)
    }) {
        let text = &line[piece.clone()];
        let (before, after) = (&line[..piece.start], &line[piece.end..]);
        // Hashes of files, public keys, and data that is written into the text.
        let is_known = ["sha256-", "sha384-", "sha512-", "AAAA"]
            .iter()
            .any(|start| text.starts_with(start))
            || before.ends_with("base64,");
        // The name of a function or a type in code.
        let is_name =
            after.starts_with(['(', '<']) || after.starts_with("::") || before.ends_with("::");
        if is_known || is_name || !LENGTH.contains(&text.len()) {
            continue;
        }
        let is_path = text.contains('/') && !text.contains('+') && !text.ends_with('=');
        if !is_path || mixture(text) == Mixture::Strong {
            if is_random(text) {
                found.push((Kind::Random, piece));
            }
            continue;
        }
        let mut from = piece.start;
        for part in text.split('/') {
            if LENGTH.contains(&part.len()) && is_random(part) {
                found.push((Kind::Random, from..from + part.len()));
            }
            from += part.len() + 1;
        }
    }
    found
}

fn is_random(text: &str) -> bool {
    mixture(text) != Mixture::None && entropy(text) >= ENTROPY && !is_placeholder(text)
}

/// How often the text changes between small letters, capitals and digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mixture {
    None,
    /// Too often for a name.
    Weak,
    /// Too often for a path with short names too.
    Strong,
}

fn mixture(text: &str) -> Mixture {
    let class = |char: char| match char {
        'a'..='z' => 0,
        'A'..='Z' => 1,
        '0'..='9' => 2,
        _ => 3,
    };
    let mut has = [false; 3];
    let (mut length, mut changes, mut numbers) = (0, 0, 0);
    // A dash or a slash between two words is no change.
    for part in text.split(|char| class(char) == 3) {
        let mut last = None;
        for class in part.chars().map(class) {
            has[class] = true;
            length += 1;
            if last != Some(class) {
                changes += usize::from(last.is_some());
                numbers += usize::from(class == 2);
            }
            last = Some(class);
        }
    }
    let is_often = changes * 2 >= length;
    match numbers {
        _ if has != [true; 3] => Mixture::None,
        3.. if is_often => Mixture::Strong,
        3.. if changes * 5 >= length * 2 => Mixture::Weak,
        // With few numbers in it, it can be a name made of short words.
        2 if is_often => Mixture::Weak,
        _ => Mixture::None,
    }
}

fn entropy(text: &str) -> f64 {
    let mut counts = [0_u32; 128];
    let mut length = 0.0;
    for byte in text.bytes().filter(u8::is_ascii) {
        counts[usize::from(byte)] += 1;
        length += 1.0;
    }
    let part = |count: &u32| {
        let share = f64::from(*count) / length;
        -share * share.log2()
    };
    counts.iter().filter(|count| **count > 0).map(part).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e03_t04_c1_text_that_looks_random_is_found() {
        for parts in [
            [
                "key(\"",
                "wJ7rXUt9nFEMI2K7MDEN",
                "G8bPxRfiCYq3kLp0aZs5",
                "\")",
            ],
            ["use ", "q8Zr2LmX0vTb", "7YcN4dKs9WfH", " here"],
            ["a/b/", "Xk29vLpQ7rTz4mNb", "8WcY1sHd6JfG3aEu", "/c"],
            ["x=", "Ab3/xY9+Kd72LmQz0Pv", "R5tWn8Hs1Jc4GfE6uBi", "="],
        ] {
            assert_eq!(find(&parts.concat()).len(), 1, "{parts:?}");
        }
    }

    #[test]
    fn names_paths_and_hashes_are_no_finding() {
        for line in [
            "fn e03_t04_c1_text_that_looks_random_is_found() {",
            "AbstractSingletonProxyFactoryBean2Configuration",
            "let next = sqlite3Fts3SegReaderCursor;",
            "utils.bigInt64AndBufferU8CheckIsX2(1)",
            "src/Components/Shop2/CardFormWithAddressAndName.tsx",
            "2d70154a082255ad1fbe4d984df06c781a78bdbe",
            "123e4567-e89b-12d3-a456-426614174000",
            "sha512-Xk29vLpQ7rTz4mNb8WcY1sHd6JfG3aEu==",
            "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAUA9x3Kq2",
            "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIJx3Kq29vLpQ7rTz4m",
            "feature/E02-T03-setup-check-files",
            "AI-Anthropic-claude-opus-5-5 and E03-T04-secret-scan",
        ] {
            assert_eq!(find(line), [], "{line}");
        }
    }
}
