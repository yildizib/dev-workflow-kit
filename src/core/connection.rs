//! Whether the host of the project can be reached, and what the developer does when it cannot
//! (product document, section 12). Work never stops because of it: what needs the host is
//! recorded as pending. The words about a host come from its adapter (decision record 0010).
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Connection {
    /// Nothing is carried to a tracker, on purpose or because there is no remote.
    Local(Local),
    /// A tracker is named and a remote exists, but the host cannot be reached now.
    Offline(Offline),
    Connected(Reached),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Local {
    /// The configuration names no tracker, whatever the remote is. The text is what the
    /// developer adds to name one, as the registry of hosts words it.
    NoTracker(String),
    NoRemote,
}

/// A host that cannot be reached now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offline {
    /// The name that devflow shows for the host.
    pub host: String,
    /// What is the matter and what the developer does about it, as the adapter words it.
    pub why: String,
}

/// A host that answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reached {
    /// The name that devflow shows for the host.
    pub host: String,
    /// The name of the repository, such as `owner/name`.
    pub repository: String,
}

impl Connection {
    /// Whether what needs the host can be done now.
    pub fn is_connected(&self) -> bool {
        matches!(self, Self::Connected(_))
    }
}

impl fmt::Display for Connection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Connected(reached) => {
                write!(f, "connected: {}, {}.", reached.host, reached.repository)
            }
            Self::Local(Local::NoTracker(hint)) => write!(
                f,
                "local only: .devflow/config.yml names no tracker. Add {hint}; until then every \
                 merge is made on this machine."
            ),
            Self::Local(Local::NoRemote) => write!(
                f,
                "local only: the project has no remote. `git remote add origin <address>` \
                 connects one; until then every merge is made on this machine."
            ),
            Self::Offline(offline) => write!(
                f,
                "offline: {} The work goes on here; what needs {} is recorded as pending.",
                offline.why, offline.host
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e22_t02_c2_the_words_about_the_host_are_the_ones_that_the_adapter_gave() {
        let local = Connection::Local(Local::NoTracker(
            "`trackers: other` to connect Other".to_owned(),
        ));
        assert_eq!(
            local.to_string(),
            "local only: .devflow/config.yml names no tracker. Add `trackers: other` to connect \
             Other; until then every merge is made on this machine."
        );
        let offline = Connection::Offline(Offline {
            host: "Other".to_owned(),
            why: "Other did not answer.".to_owned(),
        });
        assert_eq!(
            offline.to_string(),
            "offline: Other did not answer. The work goes on here; what needs Other is recorded \
             as pending."
        );
        let reached = Connection::Connected(Reached {
            host: "Other".to_owned(),
            repository: "me/shop".to_owned(),
        });
        assert_eq!(reached.to_string(), "connected: Other, me/shop.");
        assert!(reached.is_connected());
        assert!(!offline.is_connected() && !local.is_connected());
    }

    #[test]
    fn e22_t02_c2_a_project_without_a_remote_says_so_without_a_host() {
        let text = Connection::Local(Local::NoRemote).to_string();
        assert!(text.contains("git remote add origin"), "{text}");
    }
}
