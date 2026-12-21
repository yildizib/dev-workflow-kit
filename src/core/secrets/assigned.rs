//! Values that are assigned to a telling name, such as `password = "..."`.

use std::ops::Range;
use std::path::Path;

use super::{Kind, Match, is_placeholder};

/// How the name ends, in lower case and without `_`, `-` and `.`.
const NAMES: [&str; 15] = [
    "password",
    "passwd",
    "passphrase",
    "pwd",
    "secret",
    "secretkey",
    "token",
    "apikey",
    "accesskey",
    "privatekey",
    "encryptionkey",
    "signingkey",
    "accountkey",
    "credential",
    "authorization",
];

/// In these a value without quotes is an expression or a type, not text.
const CODE: [&str; 32] = [
    "rs", "js", "jsx", "mjs", "cjs", "ts", "tsx", "py", "go", "java", "kt", "kts", "swift", "c",
    "h", "cc", "cpp", "hpp", "cs", "rb", "php", "scala", "dart", "ex", "exs", "lua", "pl", "r",
    "vue", "svelte", "sql", "zig",
];

/// Where a value without quotes comes from another place.
const PLACES: [&str; 10] = [
    "var.",
    "local.",
    "data.",
    "module.",
    "process.",
    "os.",
    "env.",
    "secrets.",
    "config.",
    "settings.",
];

pub fn find(file: &Path, line: &str) -> Vec<Match> {
    let ending = file.extension().unwrap_or_default().to_string_lossy();
    let is_code = CODE.contains(&ending.to_lowercase().as_str());
    let mut found: Vec<Match> = Vec::new();
    for (at, sign) in line
        .char_indices()
        .filter(|(_, sign)| "=:>".contains(*sign))
    {
        let left = &line[..at];
        // `password: &str = "..."` has its type between the name and the value.
        let typed = left.rsplit_once(':').filter(|_| sign == '=');
        if !is_telling(left) && !typed.is_some_and(|(name, _)| is_telling(name)) {
            continue;
        }
        // In `:=` and `=>` both signs lead to the same value.
        if let Some(range) = value(line, at + sign.len_utf8(), is_code)
            && found.last().is_none_or(|last| last.1 != range)
        {
            found.push((Kind::Password, range));
        }
    }
    found
}

/// Whether the text ends with a telling name.
fn is_telling(text: &str) -> bool {
    let text = text.trim_end_matches(|char: char| char.is_whitespace() || "\"'`:]?".contains(char));
    let start = text.rfind(|char: char| !char.is_alphanumeric() && !"_-.".contains(char));
    let name = start.map_or(text, |at| &text[at..]).to_lowercase();
    let name: String = name.chars().filter(|char| char.is_alphanumeric()).collect();
    let name = name.trim_end_matches(|char: char| char.is_ascii_digit());
    NAMES.iter().any(|end| name.ends_with(end))
}

/// The value that starts at `from`, when it looks like a secret.
fn value(line: &str, from: usize, is_code: bool) -> Option<Range<usize>> {
    let rest = &line[from..];
    // The second sign of `=>` and `:=`.
    let rest = rest.trim_start_matches(|char: char| char.is_whitespace() || "=>".contains(char));
    // The letters before the quotes in `b"..."`, `rb'...'` and the like.
    let letters = rest.find(|char: char| !char.is_ascii_alphabetic());
    let quoted = &rest[letters.filter(|at| *at <= 2).unwrap_or(0)..];
    let quote = quoted.chars().next().filter(|char| "\"'`".contains(*char));
    let mut value = match quote {
        Some(quote) => quoted[1..].split(quote).next()?,
        None if is_code => return None,
        None => without_quotes(rest)?,
    };
    for scheme in ["Bearer ", "Basic ", "Token "] {
        value = value.strip_prefix(scheme).unwrap_or(value);
    }
    let start = value.as_ptr().addr() - line.as_ptr().addr();
    is_secret(value).then_some(start..start + value.len())
}

/// Only a value that is alone on the rest of its line, or before a comment or a tag.
fn without_quotes(rest: &str) -> Option<&str> {
    let mut text = rest;
    for scheme in ["Bearer ", "Basic "] {
        text = text.strip_prefix(scheme).unwrap_or(text);
    }
    let end = text.find(|char: char| char.is_whitespace() || "\"'<".contains(char));
    let (value, after) = text.split_at(end.unwrap_or(text.len()));
    let after = after.trim_start();
    let is_alone = after.is_empty() || "#<\"'".contains(&after[..1.min(after.len())]);
    let is_elsewhere = PLACES.iter().any(|place| value.starts_with(place));
    let is_call = value.contains(['(', ')']);
    (is_alone && !is_elsewhere && !is_call).then(|| value.trim_end_matches([',', ';']))
}

/// Words, names and paths are no secrets; a digit or a sign in the middle makes the difference.
fn is_secret(value: &str) -> bool {
    // The end of a text in C.
    let value = value.trim_end_matches("\\0");
    let is_sign = |char: char| "!@#$%^&*+=?~".contains(char);
    let has_mark = value
        .char_indices()
        .any(|(at, char)| char.is_ascii_digit() || at > 0 && is_sign(char));
    value.chars().count() >= 8
        && has_mark
        && !value.contains(char::is_whitespace)
        && !value.contains("://")
        && !value.starts_with(['/', '.', '~'])
        && !is_placeholder(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(file: &str, parts: &[&str]) -> Vec<String> {
        let line = parts.concat();
        let found = find(Path::new(file), &line);
        found
            .into_iter()
            .map(|(_, range)| line[range].to_owned())
            .collect()
    }

    const PW: &str = "hunter22!";

    #[test]
    fn e03_t04_c1_a_value_with_a_telling_name_is_found() {
        for (file, start, end) in [
            ("a.rs", "const PASSWORD: &str = \"", "\";"),
            ("a.py", "db_password: str = '", "'"),
            ("a.py", "client_secret = b\"", "\""),
            ("a.ts", "apiKey: \"", "\","),
            ("a.json", "\"access-token\": \"", "\""),
            ("a.go", "authToken := `", "`"),
            ("a.rb", ":password => '", "'"),
            ("a.yml", "password: ", ""),
            ("a.yml", "  api_key: ", "  # the real one"),
            ("deploy.sh", "export DB_PASSWORD2=", ""),
            ("a.xml", "<password>", "</password>"),
            ("notes.md", "The password: ", ""),
            ("notes.md", "Authorization: Bearer ", ""),
            ("a.js", "headers.Authorization = \"Bearer ", "\""),
            ("a.txt", "AccountKey=", ""),
        ] {
            assert_eq!(found(file, &[start, PW, end]), [PW], "{file}: {start}");
        }
    }

    #[test]
    fn a_name_a_reference_or_an_example_is_no_finding() {
        for (file, line) in [
            ("a.rs", "let token = tokens.next2();"),
            ("a.rs", "token: TokenV2Reader,"),
            ("a.ts", "password: \"Password\","),
            ("a.rs", "const TOKEN: &[u8] = b\"the-token\\0\";"),
            ("a.ts", "password: \"Forgot your password 2?\","),
            ("a.ts", "tokenUrl: \"/oauth2/token\","),
            ("a.ts", "passwordHint: \"abcd1234\","),
            ("a.ts", "password: \"#password\","),
            ("a.yml", "password: ${DB_PASSWORD1}"),
            ("a.yml", "token: ${{ secrets.TOKEN_2 }}"),
            ("a.tf", "password = var.password_2"),
            ("a.tf", "password = lookup(a, \"b2\")"),
            ("a.yml", "password: changeme123"),
            ("a.yml", "token: short1"),
            ("notes.md", "The token: 1 of 2 parts"),
            ("notes.md", "password: <password1>"),
        ] {
            assert_eq!(found(file, &[line]), [""; 0], "{line}");
        }
    }
}
