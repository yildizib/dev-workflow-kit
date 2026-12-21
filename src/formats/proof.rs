//! The proof file of a task, `proofs/T01.md`.

const FINGERPRINT: &str = "Fingerprint:";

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
    fn the_fingerprint_is_read_from_its_line() {
        assert_eq!(fingerprint("# T01\n\nFingerprint: abc\n"), Some("abc"));
        for text in ["", "# T01\n", "Fingerprint: \n", "a Fingerprint: abc\n"] {
            assert_eq!(fingerprint(text), None, "{text}");
        }
    }
}
