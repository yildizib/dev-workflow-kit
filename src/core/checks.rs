//! What the configuration says about every check.

use crate::formats::config::{Check, Config};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting<'a> {
    Command(&'a str),
    /// The check is named, but its command has still to be filled in.
    Empty,
    /// The configuration does not name the check at all.
    Missing,
    /// With the reason.
    NotApplicable(&'a str),
}

/// Every check, in the order they run in. None is left out.
pub fn settings(config: &Config) -> impl Iterator<Item = (Check, Setting<'_>)> {
    Check::ALL
        .into_iter()
        .map(|check| (check, setting(config, check)))
}

fn setting(config: &Config, check: Check) -> Setting<'_> {
    if let Some(reason) = config.not_applicable.get(&check) {
        return Setting::NotApplicable(reason);
    }
    match config.commands.get(&check).map(String::as_str) {
        None => Setting::Missing,
        Some("") => Setting::Empty,
        Some(command) => Setting::Command(command),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_check_has_a_setting() {
        let config = Config {
            commands: [
                (Check::Lint, "run lint".to_owned()),
                (Check::Build, String::new()),
            ]
            .into(),
            not_applicable: [(Check::Screen, "no screens".to_owned())].into(),
            ..Config::default()
        };
        let found: Vec<_> = settings(&config).collect();
        assert_eq!(found.len(), Check::ALL.len());
        for (check, setting) in found {
            let expected = match check {
                Check::Lint => Setting::Command("run lint"),
                Check::Build => Setting::Empty,
                Check::Screen => Setting::NotApplicable("no screens"),
                _ => Setting::Missing,
            };
            assert_eq!(setting, expected, "{}", check.name());
        }
    }
}
