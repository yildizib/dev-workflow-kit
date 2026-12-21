//! Data of persons: card numbers, bank accounts and private email addresses.

use super::{Kind, Match, is_placeholder, pieces};

/// Numbers that the card companies publish for tests.
const TEST_CARDS: [&str; 8] = [
    "4242424242424242",
    "4111111111111111",
    "4000000000000002",
    "4012888888881881",
    "5555555555554444",
    "5105105105105100",
    "378282246310005",
    "6011111111111117",
];

/// Accounts from the documentation of the standard.
const TEST_ACCOUNTS: [&str; 2] = ["GB82WEST12345698765432", "DE89370400440532013000"];

/// Where persons have their own address; one of a company is mostly meant to be public.
const PRIVATE_MAIL: [&str; 14] = [
    "gmail.com",
    "googlemail.com",
    "outlook.com",
    "hotmail.com",
    "live.com",
    "msn.com",
    "yahoo.com",
    "icloud.com",
    "me.com",
    "aol.com",
    "gmx.de",
    "gmx.net",
    "proton.me",
    "protonmail.com",
];

pub fn find(line: &str) -> Vec<Match> {
    let mut found = Vec::new();
    for piece in pieces(line, |char| char.is_ascii_digit() || " -".contains(char)) {
        let text = line[piece.clone()].trim_matches([' ', '-']);
        let from = text.as_ptr().addr() - line.as_ptr().addr();
        let range = from..from + text.len();
        let is_alone = !line[..from].ends_with(is_word) && !goes_on(&line[range.end..]);
        if is_alone && is_card(text) {
            found.push((Kind::CardNumber, range));
        }
    }
    for piece in pieces(line, |char| char.is_ascii_alphanumeric() || char == ' ') {
        accounts(line, piece.start, &line[piece.clone()], &mut found);
    }
    for piece in pieces(line, |char| {
        char.is_ascii_alphanumeric() || "@._%+-".contains(char)
    }) {
        let text = line[piece.clone()].trim_end_matches('.');
        if let Some((name, host)) = text.split_once('@')
            && !name.is_empty()
            && PRIVATE_MAIL.contains(&host.to_lowercase().as_str())
            && !is_placeholder(name)
        {
            found.push((Kind::PrivateAddress, piece.start..piece.start + text.len()));
        }
    }
    found
}

fn is_word(char: char) -> bool {
    char.is_alphanumeric() || "_.".contains(char)
}

/// Whether the number is only the start of something longer; a point can end a sentence.
fn goes_on(after: &str) -> bool {
    let after = after.strip_prefix('.').unwrap_or(after);
    after.starts_with(|char: char| char.is_alphanumeric() || char == '_')
}

/// Written in one piece or in groups with one sign between them.
fn is_card(text: &str) -> bool {
    let digits: Vec<_> = text.chars().filter_map(|char| char.to_digit(10)).collect();
    let number: String = text.chars().filter(char::is_ascii_digit).collect();
    let groups: Vec<_> = text.split([' ', '-']).map(str::len).collect();
    if !matches!(groups[..], [15 | 16] | [4, 4, 4, 4] | [4, 6, 5]) {
        return false;
    }
    let start = |length: usize| number[..length].parse().unwrap_or(0_u32);
    let is_known = match digits.len() {
        15 => matches!(start(2), 34 | 37),
        _ => {
            start(1) == 4
                || matches!(start(2), 51..=55 | 65)
                || matches!(start(4), 2221..=2720 | 6011)
        }
    };
    // The check of Luhn: every second digit from the end counts twice.
    let sum: u32 = (0..)
        .zip(digits.iter().rev())
        .map(|(at, digit)| match digit * (1 + at % 2) {
            double if double > 9 => double - 9,
            single => single,
        })
        .sum();
    is_known && sum.is_multiple_of(10) && !TEST_CARDS.contains(&number.as_str())
}

/// Bank accounts (IBAN), in one piece or in groups of four.
fn accounts(line: &str, start: usize, text: &str, found: &mut Vec<Match>) {
    let mut words = Vec::new();
    let mut from = start;
    for word in text.split(' ') {
        words.push((from, word));
        from += word.len() + 1;
    }
    for (at, (from, word)) in words.iter().enumerate() {
        let mut number = (*word).to_owned();
        let mut end = from + word.len();
        // As many groups as follow, and then one less until the check fits.
        let mut ends = vec![(number.clone(), end)];
        if word.len() == 4 {
            for (from, group) in &words[at + 1..] {
                if group.is_empty() || group.len() > 4 {
                    break;
                }
                number += group;
                end = from + group.len();
                ends.push((number.clone(), end));
                if group.len() < 4 {
                    break;
                }
            }
        }
        let is_alone = |end: usize| !line[..*from].ends_with(is_word) && !goes_on(&line[end..]);
        let hit = ends.iter().rev().find(|(number, _)| is_account(number));
        if let Some((_, end)) = hit.filter(|(_, end)| is_alone(*end)) {
            found.push((Kind::BankAccount, *from..*end));
        }
    }
}

fn is_account(number: &str) -> bool {
    let bytes = number.as_bytes();
    let has_form = (15..=34).contains(&bytes.len())
        && bytes[..2].iter().all(u8::is_ascii_uppercase)
        && bytes[2..4].iter().all(u8::is_ascii_digit)
        && bytes[4..]
            .iter()
            .filter(|byte| byte.is_ascii_digit())
            .count()
            >= 8
        && !bytes.iter().any(u8::is_ascii_lowercase);
    if !has_form || TEST_ACCOUNTS.contains(&number) {
        return false;
    }
    // The first four characters go to the end, letters count from 10, and the rest by 97 is 1.
    let turned = number[4..].chars().chain(number[..4].chars());
    let rest = turned
        .filter_map(|char| char.to_digit(36))
        .fold(0, |rest, value| {
            (rest * if value > 9 { 100 } else { 10 } + value) % 97
        });
    rest == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(parts: &[&str]) -> Vec<Kind> {
        let found = find(&parts.concat());
        found.into_iter().map(|(kind, _)| kind).collect()
    }

    #[test]
    fn e03_t04_c1_private_data_is_found() {
        for (parts, expected) in [
            (&["card: 45", "39 1488 0343 6467."][..], Kind::CardNumber),
            (&["\"45", "39148803436467\""], Kind::CardNumber),
            (&["37", "1449635398431"], Kind::CardNumber),
            (
                &["IBAN TR33 0006 ", "1005 1978 6457 8413 26 is"],
                Kind::BankAccount,
            ),
            (&["\"FR14200410", "10050500013M02606\""], Kind::BankAccount),
            (&["by jane.doe", "@gmail.com."], Kind::PrivateAddress),
        ] {
            assert_eq!(kinds(parts), [expected], "{parts:?}");
        }
    }

    #[test]
    fn numbers_and_public_addresses_are_no_finding() {
        for parts in [
            &["4242 4242 4242 4242 is for tests"][..],
            &["45", "39148803436468"],
            &["1.45", "39148803436467"],
            &["1734567890123456"],
            &["2026-12-21 10-20-30"],
            &["TR33 0006 ", "1005 1978 6457 8413 27"],
            &["GB82WEST12345698765432"],
            &["support@shop.io, your.name@gmail.com, @gmail.com"],
            &[""],
        ] {
            assert_eq!(kinds(parts), [], "{parts:?}");
        }
    }
}
