//! The rights that the developer grants to the agent (product document, section 9). A right
//! belongs to a kind of step, not to a tool.

use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Right {
    IssueOpen,
    IssueUpdate,
    IssueClose,
    PullRequestOpen,
    PullRequestUpdate,
    PullRequestClose,
    PullRequestMerge,
    GitCommit,
    GitPush,
    GitPull,
    CleanupDelete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Issue,
    PullRequest,
    Git,
    Cleanup,
}

impl Right {
    pub const ALL: [Self; 11] = [
        Self::IssueOpen,
        Self::IssueUpdate,
        Self::IssueClose,
        Self::PullRequestOpen,
        Self::PullRequestUpdate,
        Self::PullRequestClose,
        Self::PullRequestMerge,
        Self::GitCommit,
        Self::GitPush,
        Self::GitPull,
        Self::CleanupDelete,
    ];

    pub const fn group(self) -> Group {
        match self {
            Self::IssueOpen | Self::IssueUpdate | Self::IssueClose => Group::Issue,
            Self::PullRequestOpen
            | Self::PullRequestUpdate
            | Self::PullRequestClose
            | Self::PullRequestMerge => Group::PullRequest,
            Self::GitCommit | Self::GitPush | Self::GitPull => Group::Git,
            Self::CleanupDelete => Group::Cleanup,
        }
    }

    /// The name inside its group, such as `push`.
    pub const fn action(self) -> &'static str {
        match self {
            Self::IssueOpen | Self::PullRequestOpen => "open",
            Self::IssueUpdate | Self::PullRequestUpdate => "update",
            Self::IssueClose | Self::PullRequestClose => "close",
            Self::PullRequestMerge => "merge",
            Self::GitCommit => "commit",
            Self::GitPush => "push",
            Self::GitPull => "pull",
            Self::CleanupDelete => "delete",
        }
    }
}

impl Group {
    pub const ALL: [Self; 4] = [Self::Issue, Self::PullRequest, Self::Git, Self::Cleanup];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Issue => "issue",
            Self::PullRequest => "pull-request",
            Self::Git => "git",
            Self::Cleanup => "cleanup",
        }
    }
}

impl fmt::Display for Right {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.group().name(), self.action())
    }
}

/// What a developer names: a whole group (`git`) or one right of it (`git:push`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Named {
    Group(Group),
    Right(Right),
}

impl Named {
    /// The rights that the name stands for.
    pub fn rights(self) -> Vec<Right> {
        match self {
            Self::Right(right) => vec![right],
            Self::Group(group) => Right::ALL
                .into_iter()
                .filter(|r| r.group() == group)
                .collect(),
        }
    }
}

impl FromStr for Named {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let known = || {
            let groups: Vec<_> = Group::ALL.iter().map(|group| group.name()).collect();
            let rights: Vec<_> = Right::ALL.iter().map(ToString::to_string).collect();
            format!(
                "'{text}' is no right. The groups are {}; a right is written like {}.",
                groups.join(", "),
                rights.join(", ")
            )
        };
        if let Some(group) = Group::ALL.iter().find(|group| group.name() == text) {
            return Ok(Self::Group(*group));
        }
        Right::ALL
            .iter()
            .find(|right| right.to_string() == text)
            .map(|right| Self::Right(*right))
            .ok_or_else(known)
    }
}

/// The rights that are granted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rights(BTreeSet<Right>);

impl Rights {
    pub fn has(&self, right: Right) -> bool {
        self.0.contains(&right)
    }

    pub fn grant(&mut self, named: Named) {
        self.0.extend(named.rights());
    }

    pub fn revoke(&mut self, named: Named) {
        for right in named.rights() {
            self.0.remove(&right);
        }
    }

    /// One right on each line, as `git:push`.
    pub fn write(&self) -> String {
        self.0.iter().map(|right| format!("{right}\n")).collect()
    }

    /// A line that is no right grants nothing: a file that is damaged never gives more.
    pub fn read(text: &str) -> Self {
        let rights = text
            .lines()
            .filter_map(|line| match line.trim().parse() {
                Ok(Named::Right(right)) => Some(right),
                _ => None,
            })
            .collect();
        Self(rights)
    }
}

/// Steps that no right opens: the developer decides each time (section 9).
pub const ALWAYS_THE_DEVELOPER: [&str; 14] = [
    "tags",
    "releases",
    "merging into `main` and `gh-pages`",
    "approving the tasks of an epic",
    "epic acceptance",
    "manual criteria",
    "medium and large plan changes",
    "cancelling an epic",
    "merging a `kit/` branch",
    "changing or removing a check command",
    "marking a check as not applicable",
    "releasing a secret finding",
    "granting and revoking rights",
    "approving the plan of the product",
];

/// Steps that nothing allows, not even the developer's grant.
pub const ALWAYS_BLOCKED: [&str; 6] = [
    "force push",
    "direct commits and pushes to `main`, `develop` and `gh-pages`",
    "skipping hooks",
    "hand edits of rights, proof files and locked criteria",
    "hand edits of the kit, with its part of `AGENTS.md`",
    "hand edits of the hooks",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e07_t01_c1_a_group_or_one_right_is_named_and_the_file_is_read_safely() {
        let git: Named = "git".parse().unwrap();
        let mut rights = Rights::default();
        rights.grant(git);
        assert!(
            rights.has(Right::GitPush)
                && rights.has(Right::GitCommit)
                && rights.has(Right::GitPull)
        );
        assert!(!rights.has(Right::IssueOpen));
        rights.revoke("git:push".parse().unwrap());
        assert!(!rights.has(Right::GitPush) && rights.has(Right::GitCommit));
        rights.grant("pull-request".parse().unwrap());
        assert_eq!(
            rights.write(),
            "pull-request:open\npull-request:update\npull-request:close\npull-request:merge\n\
             git:commit\ngit:pull\n"
        );
        assert_eq!(Rights::read(&rights.write()), rights);
        // A line that means nothing grants nothing, and the groups are not rights of the file.
        assert_eq!(Rights::read("git\nnonsense\ngit:push \n"), {
            let mut only = Rights::default();
            only.grant("git:push".parse().unwrap());
            only
        });
        for bad in ["", "gitt", "git:fly", "Git"] {
            assert!(bad.parse::<Named>().is_err(), "{bad}");
        }
        let said = "nope".parse::<Named>().unwrap_err();
        assert!(
            said.contains("issue, pull-request, git, cleanup") && said.contains("git:push"),
            "{said}"
        );
    }
}
