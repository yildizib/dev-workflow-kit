//! Finds passwords, tokens, keys and private data in text (product document, 6.6).
//!
//! It looks for known patterns, for values that are assigned to a telling name, and for text
//! that looks random. It prevents accidents: a secret that somebody hides on purpose, or a
//! password made of plain words, is not found here.

pub mod allowed;
mod assigned;
mod entropy;
mod private_data;
pub mod review;
mod tokens;

use std::borrow::Cow;
use std::fmt;
use std::ops::Range;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    SecretFile,
    PrivateKey,
    /// With the name of the service that gives such tokens.
    Token(&'static str),
    ConnectionString,
    Password,
    CardNumber,
    BankAccount,
    PrivateAddress,
    Random,
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SecretFile => "a file that holds secrets",
            Self::PrivateKey => "private key",
            Self::Token(service) => return write!(f, "{service} token"),
            Self::ConnectionString => "password in an address",
            Self::Password => "password or key",
            Self::CardNumber => "card number",
            Self::BankAccount => "bank account number",
            Self::PrivateAddress => "private email address",
            Self::Random => "random text, as in a key",
        })
    }
}

/// What was found. It never holds the whole secret, so it cannot show it by mistake.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub file: PathBuf,
    /// Counted from 1.
    pub line: usize,
    /// The character in the line, counted from 1.
    pub column: usize,
    pub kind: Kind,
    /// The first characters.
    pub start: String,
    /// Tells this text in this file from every other one.
    pub mark: u64,
}

impl Finding {
    /// As it is shown, and as the developer names the finding.
    pub fn place(&self) -> String {
        format!("{}:{}:{}", self.file.display(), self.line, self.column)
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.place(), self.kind)?;
        if !self.start.is_empty() {
            write!(f, " ({}...)", self.start)?;
        }
        Ok(())
    }
}

/// Part of a line that is a secret.
type Match = (Kind, Range<usize>);

/// Everything found in the content of one file.
pub fn scan(file: &Path, content: &[u8]) -> Vec<Finding> {
    if is_secret_file(file) && !content.is_empty() {
        return vec![Finding {
            file: file.to_owned(),
            line: 1,
            column: 1,
            kind: Kind::SecretFile,
            start: String::new(),
            mark: mark(file, content),
        }];
    }
    let mut findings = Vec::new();
    // Inside the lines of a key or a certificate, which its first line has named already.
    let mut is_block = false;
    let mut from = 0;
    for (number, bytes) in (1..).zip(content.split(|byte| *byte == b'\n')) {
        let line = readable(bytes);
        if line.contains("-----BEGIN ") {
            is_block = true;
        }
        for (kind, range) in in_line(file, &line, is_block) {
            let secret = match kind {
                // The match is only the name of the key.
                Kind::PrivateKey => block(&content[from..]),
                _ => line[range.clone()].as_bytes(),
            };
            findings.push(Finding {
                file: file.to_owned(),
                line: number,
                kind,
                column: line[..range.start].chars().count() + 1,
                mark: mark(file, secret),
                start: start(&line[range]),
            });
        }
        if line.contains("-----END ") {
            is_block = false;
        }
        from += bytes.len() + 1;
    }
    findings
}

/// A key up to its last line, or all of the text when that is missing.
fn block(text: &[u8]) -> &[u8] {
    let end = b"-----END ";
    let end = text.windows(end.len()).position(|part| part == end);
    &text[..end.unwrap_or(text.len())]
}

/// FNV-1a over the name of the file and the text. It must stay as it is, because it is written
/// into the projects.
fn mark(file: &Path, text: &[u8]) -> u64 {
    let name = file.as_os_str().as_encoded_bytes();
    let bytes = name.iter().chain(&[0]).chain(text);
    bytes.fold(0xcbf2_9ce4_8422_2325, |mark, byte| {
        (mark ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The secrets of a line; of two that overlap only the first kind.
fn in_line(file: &Path, line: &str, is_block: bool) -> Vec<Match> {
    let mut found = Vec::new();
    let mut add = |matches: Vec<Match>| {
        for (kind, range) in matches {
            let overlaps = |other: &Match| range.start < other.1.end && other.1.start < range.end;
            if !range.is_empty() && !found.iter().any(overlaps) {
                found.push((kind, range));
            }
        }
    };
    add(tokens::find(line));
    // The rest would find something in every picture and program.
    if line.chars().all(|char| char == '\t' || !char.is_control()) && !line.contains('\u{fffd}') {
        add(assigned::find(file, line));
        add(private_data::find(line));
        if !is_block && !is_lock_file(file) {
            add(entropy::find(line));
        }
    }
    found.sort_by_key(|(_, range)| range.start);
    found
}

/// Without the zero bytes that stand between the letters in UTF-16.
fn readable(bytes: &[u8]) -> Cow<'_, str> {
    let bytes = bytes.strip_suffix(b"\r").unwrap_or(bytes);
    if bytes.contains(&0) {
        let bytes: Vec<_> = bytes.iter().copied().filter(|byte| *byte != 0).collect();
        return String::from_utf8_lossy(&bytes).into_owned().into();
    }
    String::from_utf8_lossy(bytes)
}

/// Four characters at most, and never more than a third.
fn start(secret: &str) -> String {
    let length = (secret.chars().count() / 3).min(4);
    secret.chars().take(length).collect()
}

fn is_secret_file(file: &Path) -> bool {
    let name = lower_name(file);
    let is_env = name == ".env" || name.starts_with(".env.");
    let is_example = ["example", "sample", "template", "dist"]
        .iter()
        .any(|end| name.ends_with(end));
    let is_key = [".p12", ".pfx", ".jks", ".keystore", ".kdbx"]
        .iter()
        .any(|end| name.ends_with(end));
    let ssh = ["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519"];
    is_env && !is_example || is_key || ssh.contains(&name.as_str())
}

/// The names and hashes of the packages a project uses.
fn is_lock_file(file: &Path) -> bool {
    let name = lower_name(file);
    let ends = [".lock", "-lock.json", "-lock.yaml", ".sum"];
    ends.iter().any(|end| name.ends_with(end))
}

fn lower_name(file: &Path) -> String {
    let name = file.file_name().unwrap_or_default();
    name.to_string_lossy().to_lowercase()
}

/// Whether a value only stands for a secret, as in an example or a test.
fn is_placeholder(value: &str) -> bool {
    let lower = value.to_lowercase();
    let words = [
        "example",
        "changeme",
        "change-me",
        "change_me",
        "your",
        "placeholder",
        "dummy",
        "sample",
        "fake",
        "test",
        "redacted",
        "xxxx",
        "****",
        "...",
    ];
    let mut chars = value.chars();
    let first = chars.next();
    is_reference(value)
        || words.iter().any(|word| lower.contains(word))
        || chars.all(|char| Some(char) == first)
}

/// Whether a value is taken from somewhere else, as in `${PASSWORD}` or `<password>`.
fn is_reference(value: &str) -> bool {
    let mut chars = value.chars();
    match chars.next() {
        Some('$') => chars
            .next()
            .is_none_or(|next| next.is_alphabetic() || "{(_".contains(next)),
        Some(first) => "<{%[".contains(first) || value.contains("${") || value.contains("{{"),
        None => true,
    }
}

/// The longest pieces of `line` that consist of such characters, with their place.
fn pieces(line: &str, is_part: impl Fn(char) -> bool) -> Vec<Range<usize>> {
    let mut pieces = Vec::new();
    let mut open = None;
    for (at, char) in line.char_indices().chain([(line.len(), '\0')]) {
        let is_inside = at < line.len() && is_part(char);
        match open {
            None if is_inside => open = Some(at),
            Some(from) if !is_inside => {
                pieces.push(from..at);
                open = None;
            }
            _ => {}
        }
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e27_t05_c1_the_lock_files_of_every_tool_are_known_by_their_ending() {
        for file in [
            "Cargo.lock",
            "yarn.lock",
            "package-lock.json",
            "pnpm-lock.yaml",
            "go.sum",
            "sub/Gemfile.lock",
        ] {
            assert!(is_lock_file(Path::new(file)), "{file}");
        }
        for file in ["lock.rs", "package.json", "notes.txt"] {
            assert!(!is_lock_file(Path::new(file)), "{file}");
        }
    }

    /// Joins the parts of every line, so that this file holds no secret itself.
    fn scan_text(file: &str, lines: &[&[&str]]) -> Vec<Finding> {
        let lines: Vec<_> = lines.iter().map(|parts| parts.concat()).collect();
        scan(Path::new(file), lines.join("\n").as_bytes())
    }

    #[test]
    fn e03_t04_c2_a_finding_names_the_place_and_only_the_start() {
        let secret = ["ghp_", "k2Jd8sLq0Zx7Vb4Nm1", "Rt6Yw3Pc9Ha5Ge2TfU"];
        let found = scan_text(
            "docs/a.md",
            &[&["text"], &["use ", secret[0], secret[1], secret[2], "!"]],
        );
        assert_eq!(found.len(), 1);
        let text = found[0].to_string();
        assert_eq!(text, "docs/a.md:2:5: GitHub token (ghp_...)");
        assert!(!format!("{found:?}").contains("k2Jd"));
        assert_eq!(start("abc"), "a");
    }

    #[test]
    fn two_secrets_in_a_line_are_two_findings_and_one_secret_is_one() {
        let secret = ["ghp_", "k2Jd8sLq0Zx7Vb4Nm1", "Rt6Yw3Pc9Ha5Ge2TfU"].concat();
        let line = ["token = \"", &secret, "\"; key(\"", &secret, "\")"];
        assert_eq!(scan_text("a.rs", &[&line]).len(), 2);
    }

    #[test]
    fn a_file_that_holds_secrets_is_found_by_its_name() {
        for (file, expected) in [
            (".env", 1),
            ("app/.env.production", 1),
            (".env.example", 0),
            ("keys/store.P12", 1),
            ("id_ed25519", 1),
            ("id_ed25519.pub", 0),
            ("environment.ts", 0),
        ] {
            assert_eq!(scan_text(file, &[&["a"]]).len(), expected, "{file}");
        }
        assert_eq!(scan_text(".env", &[]).len(), 0);
    }

    #[test]
    fn e03_t05_c2_the_mark_of_a_key_covers_the_whole_key_and_never_changes() {
        let key = |body: &str| {
            let name = "PRIVATE KEY";
            let lines: [&[&str]; 3] = [
                &["-----BEGIN ", name, "-----"],
                &[body],
                &["-----END ", name, "-----"],
            ];
            scan_text("a", &lines)[0].mark
        };
        assert_eq!(key("b"), key("b"));
        assert_ne!(key("b"), key("c"));
        // Published values of the hash.
        assert_eq!(mark(Path::new(""), b""), 0xaf63_bd4c_8601_b7df);
    }

    #[test]
    fn a_key_is_one_finding_and_a_certificate_is_none() {
        let body = ["Zm9vYmFyMTIzNEFiQ2RF", "ZkdoSWpLbE1uT3", "BRclN0VXZXeFl6"];
        for (name, expected) in [
            ("RSA PRIVATE KEY", 1),
            ("OPENSSH PRIVATE KEY", 1),
            ("CERTIFICATE", 0),
            ("PUBLIC KEY", 0),
        ] {
            let block: [&[&str]; 3] = [
                &["-----BEGIN ", name, "-----"],
                &body,
                &["-----END ", name, "-----"],
            ];
            assert_eq!(scan_text("a.pem", &block).len(), expected, "{name}");
        }
        assert_eq!(scan_text("a.pem", &[&body]).len(), 1);
    }

    #[test]
    fn text_in_utf_16_is_read_and_a_picture_is_no_finding() {
        let secret = ["AK", "IAQ7RT2WXZ5NCV3K8B"].concat();
        let utf16: Vec<u8> = secret.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let random: Vec<u8> = (0..4000_u32)
            .map(|at| (at.wrapping_mul(2_654_435_761) >> 13).to_le_bytes()[0])
            .filter(|byte| *byte != b'\n')
            .collect();
        for (bytes, expected) in [(utf16, 1), (random, 0)] {
            assert_eq!(scan(Path::new("a"), &bytes).len(), expected);
        }
    }
}
