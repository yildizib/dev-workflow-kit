//! Secrets that are known by their form.

use super::{Kind, Match, is_placeholder, is_reference, pieces};

/// The start of a token, what may follow, and how many of these at least.
struct Form(&'static str, &'static str, Chars, usize);

#[derive(Clone, Copy)]
enum Chars {
    Upper,
    Hex,
    Word,
    /// With dots and dashes.
    Any,
}

impl Chars {
    fn has(self, char: char) -> bool {
        match self {
            Self::Upper => char.is_ascii_uppercase() || char.is_ascii_digit(),
            Self::Hex => char.is_ascii_hexdigit(),
            Self::Word => char.is_ascii_alphanumeric() || char == '_',
            Self::Any => char.is_ascii_alphanumeric() || "_-.".contains(char),
        }
    }
}

const FORMS: [Form; 41] = [
    Form("AWS", "AKIA", Chars::Upper, 16),
    Form("AWS", "ASIA", Chars::Upper, 16),
    Form("GitHub", "ghp_", Chars::Word, 36),
    Form("GitHub", "gho_", Chars::Word, 36),
    Form("GitHub", "ghu_", Chars::Word, 36),
    Form("GitHub", "ghs_", Chars::Word, 36),
    Form("GitHub", "ghr_", Chars::Word, 36),
    Form("GitHub", "github_pat_", Chars::Word, 22),
    Form("GitLab", "glpat-", Chars::Any, 20),
    Form("GitLab", "glrt-", Chars::Any, 20),
    Form("GitLab", "gldt-", Chars::Any, 20),
    Form("Slack", "xoxb-", Chars::Any, 20),
    Form("Slack", "xoxp-", Chars::Any, 20),
    Form("Slack", "xoxa-", Chars::Any, 20),
    Form("Slack", "xoxs-", Chars::Any, 20),
    Form("Slack", "xoxe-", Chars::Any, 20),
    Form("Slack", "xapp-", Chars::Any, 20),
    Form("Stripe", "sk_live_", Chars::Word, 16),
    Form("Stripe", "rk_live_", Chars::Word, 16),
    Form("Stripe", "sk_test_", Chars::Word, 16),
    Form("Stripe", "whsec_", Chars::Word, 24),
    Form("Google", "AIza", Chars::Any, 35),
    Form("Google", "ya29.", Chars::Any, 20),
    Form("Google", "GOCSPX-", Chars::Any, 20),
    Form("Anthropic", "sk-ant-", Chars::Any, 20),
    Form("OpenAI", "sk-", Chars::Any, 32),
    Form("npm", "npm_", Chars::Word, 36),
    Form("PyPI", "pypi-", Chars::Any, 50),
    Form("DigitalOcean", "dop_v1_", Chars::Hex, 64),
    Form("SendGrid", "SG.", Chars::Any, 60),
    Form("Twilio", "SK", Chars::Hex, 32),
    Form("Hugging Face", "hf_", Chars::Word, 30),
    Form("Shopify", "shpat_", Chars::Hex, 32),
    Form("Shopify", "shpss_", Chars::Hex, 32),
    Form("Docker", "dckr_pat_", Chars::Any, 20),
    Form("Vault", "hvs.", Chars::Any, 24),
    Form("Databricks", "dapi", Chars::Hex, 32),
    Form("Linear", "lin_api_", Chars::Word, 32),
    Form("Figma", "figd_", Chars::Any, 32),
    Form("Atlassian", "ATATT3", Chars::Any, 50),
    Form("age", "AGE-SECRET-KEY-1", Chars::Upper, 50),
];

pub fn find(line: &str) -> Vec<Match> {
    let mut found = Vec::new();
    if let Some((_, rest)) = line.split_once("-----BEGIN ")
        && let Some(name) = rest.split("-----").next()
        && name.contains("PRIVATE KEY")
        // Not the pattern of a program that looks for keys, like this one.
        && name.chars().all(|char| char == ' ' || Chars::Upper.has(char))
    {
        let from = line.len() - rest.len();
        // The name of the block is no secret, so it may be shown.
        found.push((Kind::PrivateKey, from..from + name.len()));
    }
    for form in &FORMS {
        starts(line, form.1, |from| {
            let after = &line[from + form.1.len()..];
            let end = after.find(|char| !form.2.has(char));
            let length = end.unwrap_or(after.len());
            let end = from + form.1.len() + length;
            // Tokens of these two have a fixed length; a longer word is something else.
            let is_long = form.3 < length && matches!(form.2, Chars::Upper | Chars::Hex);
            if length >= form.3 && !is_long && !is_example(&line[from..end]) {
                found.push((Kind::Token(form.0), from..end));
            }
        });
    }
    starts(line, "eyJ", |from| {
        let rest = &line[from..];
        let end = rest.find(|char| !Chars::Any.has(char));
        let token = &rest[..end.unwrap_or(rest.len())];
        let parts: Vec<_> = token.split('.').collect();
        if let [header, body, sign] = parts[..]
            && header.len() >= 10
            && body.starts_with("eyJ")
            && sign.len() >= 20
        {
            found.push((Kind::Token("JSON Web"), from..from + token.len()));
        }
    });
    found.extend(webhooks(line));
    found.extend(connections(line));
    found
}

/// Calls `then` for every place where `word` starts and is not the middle of another word.
fn starts(line: &str, word: &str, mut then: impl FnMut(usize)) {
    for (at, _) in line.match_indices(word) {
        let before = line[..at].chars().next_back();
        if !before.is_some_and(|char| char.is_ascii_alphanumeric() || "_-".contains(char)) {
            then(at);
        }
    }
}

/// Real tokens can hold a word such as `test` by chance or on purpose; these they do not hold.
fn is_example(token: &str) -> bool {
    let lower = token.to_lowercase();
    ["example", "xxxxx", "00000", "....", "12345678"]
        .iter()
        .any(|part| lower.contains(part))
}

/// Addresses that let everybody who knows them write a message.
fn webhooks(line: &str) -> Vec<Match> {
    let mut found = Vec::new();
    for (service, start) in [
        ("Slack", "hooks.slack.com/services/"),
        ("Discord", "discord.com/api/webhooks/"),
        ("Discord", "discordapp.com/api/webhooks/"),
    ] {
        for (at, _) in line.match_indices(start) {
            let from = at + start.len();
            let after = &line[from..];
            let end = after.find(|char: char| !Chars::Any.has(char) && char != '/');
            let secret = &after[..end.unwrap_or(after.len())];
            if secret.len() >= 30 && !is_example(secret) {
                found.push((Kind::Token(service), from..from + secret.len()));
            }
        }
    }
    found
}

/// `scheme://user:password@host`
fn connections(line: &str) -> Vec<Match> {
    let mut found = Vec::new();
    for address in pieces(line, |char| {
        !char.is_whitespace() && !"\"'`<>/?#".contains(char)
    }) {
        // The two slashes are no part of a piece, so it starts right after them.
        if !line[..address.start].ends_with("://") {
            continue;
        }
        let Some((user, host)) = line[address.clone()].rsplit_once('@') else {
            continue;
        };
        let Some((name, password)) = user.split_once(':') else {
            continue;
        };
        let usual = ["password", "pass", "pw", "pwd", "secret", "root", "admin"];
        let is_usual = password == name || usual.contains(&password.to_lowercase().as_str());
        // These hosts are reserved for documentation.
        let host = host.split(':').next().unwrap_or_default();
        let is_example = ["example.com", "example.org", "example.net"]
            .iter()
            .any(|end| host.ends_with(end));
        if password.chars().count() >= 4
            && !is_example
            && !is_usual
            && !is_reference(password)
            && !is_placeholder(password)
        {
            let from = address.start + name.len() + 1;
            found.push((Kind::ConnectionString, from..from + password.len()));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(parts: &[&str]) -> Vec<Kind> {
        let found = find(&parts.concat());
        found.into_iter().map(|(kind, _)| kind).collect()
    }

    #[test]
    fn e03_t04_c1_every_known_form_of_a_token_is_found() {
        // Long enough for every form, and of the characters that the form takes.
        let word = "9A8B7C6D5E4F3A2B1C0D9E8F7A6B5C4D".repeat(2);
        for form in &FORMS {
            let end = match form.2 {
                Chars::Upper | Chars::Hex => &word[..form.3],
                Chars::Word | Chars::Any => &word,
            };
            assert_eq!(
                kinds(&["a: ", form.1, end, " b"]).first(),
                Some(&Kind::Token(form.0)),
                "{}",
                form.1
            );
            assert_eq!(kinds(&["x", form.1, end]), [], "{}", form.1);
            assert_eq!(kinds(&[form.1, &end[..form.3 / 2]]), [], "{}", form.1);
            assert_eq!(kinds(&[form.1]), []);
        }
        let end = "Q1w2E3r4T5y6U7i8O9p0";
        let web = ["eyJhbGciOiJI", ".eyJzdWIi", end, ".", end];
        assert_eq!(kinds(&web), [Kind::Token("JSON Web")]);
        let hook = ["https://hooks.slack.com/", "services/T0A/B0C/", end, end];
        assert_eq!(kinds(&hook), [Kind::Token("Slack")]);
    }

    #[test]
    fn e03_t04_c1_a_password_in_an_address_is_found() {
        for (parts, expected) in [
            (&["postgres://app:", "s3cr3tPw@db.shop.io/x"][..], 1),
            (&["a=\"redis://:", "s3cr3tPw@cache\" b"], 1),
            (&["https://me:", "gR8t@host, then text"], 1),
            (&["postgres://postgres:postgres@localhost/x"], 0),
            (&["postgres://app:${PASSWORD}@db/x"], 0),
            (&["postgres://<user>:<password>@db/x"], 0),
            (&["postgres://app:password@db/x"], 0),
            (&["https://shop.io/a:b@c"], 0),
            (&["redis://foo:bar@host/0"], 0),
            (&["https://me:gR8tPw@api.example.com:80/"], 0),
            (&["https://shop.io:8080/a"], 0),
            (&["git@github.com:me/shop.git"], 0),
        ] {
            assert_eq!(kinds(parts).len(), expected, "{parts:?}");
        }
    }

    #[test]
    fn an_example_of_a_token_is_no_finding() {
        assert_eq!(kinds(&["AKIA", "IOSFODNN7EXAMPLE"]), []);
        assert_eq!(kinds(&["-----BEGIN [A-Z ]*PRIVATE ", "KEY-----"]), []);
        assert_eq!(kinds(&["ghp_", &"x".repeat(36)]), []);
    }
}
