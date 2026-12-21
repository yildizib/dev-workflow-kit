//! Whether GitHub can be reached, and what the developer does when it cannot (product document,
//! section 12). Work never stops because of it: what needs GitHub is recorded as pending.

use std::fmt;

/// What the program `gh` answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gh {
    /// It cannot be started: it is not installed, or not in the path.
    Missing,
    NotLoggedIn,
    /// It is there and logged in, but the repository did not answer; the text is what it said.
    NotReached(String),
    /// The name of the repository, such as `owner/name`.
    Reached(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Connection {
    /// Nothing is carried to a tracker, on purpose.
    Local(Local),
    /// A tracker is named and a remote exists, but GitHub cannot be reached now.
    Offline(Offline),
    /// The name of the repository.
    Connected(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Local {
    /// The configuration names no tracker, whatever the remote is.
    NoTracker,
    NoRemote,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Offline {
    NoGh,
    NotLoggedIn,
    NotReached(String),
}

/// Whether the project is local only, without asking GitHub anything.
pub fn local(has_tracker: bool, has_remote: bool) -> Option<Local> {
    match (has_tracker, has_remote) {
        (false, _) => Some(Local::NoTracker),
        (true, false) => Some(Local::NoRemote),
        (true, true) => None,
    }
}

impl From<Gh> for Connection {
    fn from(gh: Gh) -> Self {
        match gh {
            Gh::Missing => Self::Offline(Offline::NoGh),
            Gh::NotLoggedIn => Self::Offline(Offline::NotLoggedIn),
            Gh::NotReached(said) => Self::Offline(Offline::NotReached(said)),
            Gh::Reached(name) => Self::Connected(name),
        }
    }
}

impl Connection {
    /// Whether what needs GitHub can be done now.
    pub fn is_connected(&self) -> bool {
        matches!(self, Self::Connected(_))
    }
}

impl fmt::Display for Connection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Connected(name) => write!(f, "connected: GitHub, {name}."),
            Self::Local(Local::NoTracker) => write!(
                f,
                "local only: .devflow/config.yml names no tracker. Add `trackers: github` to \
                 connect GitHub; until then every merge is made on this machine."
            ),
            Self::Local(Local::NoRemote) => write!(
                f,
                "local only: the project has no remote. `git remote add origin <address>` \
                 connects one; until then every merge is made on this machine."
            ),
            Self::Offline(Offline::NoGh) => write!(
                f,
                "offline: the program `gh` was not found. Install it (https://cli.github.com) and \
                 run `devflow sync status` again. The work goes on here; what needs GitHub is \
                 recorded as pending."
            ),
            Self::Offline(Offline::NotLoggedIn) => write!(
                f,
                "offline: `gh` is not logged in. Run `gh auth login`, then `devflow sync status`. \
                 The work goes on here; what needs GitHub is recorded as pending."
            ),
            Self::Offline(Offline::NotReached(said)) => {
                let said = said.lines().next().unwrap_or_default().trim();
                write!(
                    f,
                    "offline: GitHub did not answer ({said}). Check the connection and the \
                     remote, then run `devflow sync status`. The work goes on here; what needs \
                     GitHub is recorded as pending."
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e06_t01_c1_the_state_is_one_of_three_and_each_names_the_next_step() {
        assert_eq!(local(false, true), Some(Local::NoTracker));
        assert_eq!(local(false, false), Some(Local::NoTracker));
        assert_eq!(local(true, false), Some(Local::NoRemote));
        assert_eq!(local(true, true), None);
        let states = [
            Connection::Local(Local::NoTracker),
            Connection::Local(Local::NoRemote),
            Gh::Missing.into(),
            Gh::NotLoggedIn.into(),
            Gh::NotReached("no route\nmore".to_owned()).into(),
        ];
        let next = [
            "trackers: github",
            "git remote add",
            "Install it",
            "gh auth login",
            "Check",
        ];
        for (state, step) in states.iter().zip(next) {
            let text = state.to_string();
            assert!(text.contains(step), "{text}");
            assert!(!state.is_connected(), "{text}");
        }
        assert!(states[4].to_string().contains("(no route)"));
        let connected: Connection = Gh::Reached("me/shop".to_owned()).into();
        assert!(connected.is_connected());
        assert_eq!(connected.to_string(), "connected: GitHub, me/shop.");
    }
}
