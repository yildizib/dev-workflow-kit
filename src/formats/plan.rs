//! The reader of `plan.md`: releases and epics, as the product document (section 11) writes them.
//!
//! Text before the first release and under a heading that is not a release is free.
//! Inside a release every line must be understood; it is never skipped silently.

use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// In the order of the file.
    pub releases: Vec<Release>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub title: String,
    /// In the order of the file.
    pub epics: Vec<Epic>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Epic {
    pub id: EpicId,
    pub name: String,
    pub status: Status,
    pub depends: Vec<EpicId>,
}

/// The ID of an epic, for example `E03`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EpicId(u32);

impl fmt::Display for EpicId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "E{:02}", self.0)
    }
}

impl FromStr for EpicId {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.strip_prefix('E')
            .and_then(|digits| digits.parse().ok())
            .map(Self)
            // Only the one spelling that is also written: not `E3`, `E003` or `E+3`.
            .filter(|id| id.to_string() == text)
            .ok_or_else(|| format!("'{text}' is not an epic ID such as E03"))
    }
}

/// Where an epic stands in the status cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Planned,
    InProgress,
    Blocked,
    Verified,
    Accepted,
    Completed,
    Cancelled,
}

impl Status {
    const ALL: [Self; 7] = [
        Self::Planned,
        Self::InProgress,
        Self::Blocked,
        Self::Verified,
        Self::Accepted,
        Self::Completed,
        Self::Cancelled,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::InProgress => "in_progress",
            Self::Blocked => "blocked",
            Self::Verified => "verified",
            Self::Accepted => "accepted",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Status {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|status| status.name() == text)
            .ok_or_else(|| {
                let known = Self::ALL.map(Self::name).join(", ");
                format!("unknown status '{text}'; known are: {known}")
            })
    }
}

/// Why a file was refused, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadError {
    pub file: String,
    /// Counted from 1.
    pub line: usize,
    pub message: String,
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.file, self.line, self.message)
    }
}

impl std::error::Error for ReadError {}

/// Reads the text of a `plan.md`. `file` is only named in the error.
pub fn read(file: &str, text: &str) -> Result<Plan, ReadError> {
    let mut releases = Vec::new();
    // The release the current line belongs to; `None` in free text.
    let mut open: Option<Release> = None;
    let mut lines = (1..).zip(text.lines());
    while let Some((number, line)) = lines.next() {
        let refuse = |line, message| ReadError {
            file: file.to_owned(),
            line,
            message,
        };
        if let Some(heading) = line.strip_prefix("## ") {
            releases.extend(open.take());
            open = release(heading).map_err(|message| refuse(number, message))?;
        } else if is_epic_heading(line) {
            let (id, name) = epic_heading(line).map_err(|message| refuse(number, message))?;
            let Some(release) = open.as_mut() else {
                return Err(refuse(number, format!("epic {id} is not under a release")));
            };
            let (status, depends) = match lines.next() {
                Some((number, line)) => {
                    status_line(line).map_err(|message| refuse(number, message))?
                }
                None => return Err(refuse(number, format!("epic {id} has no status line"))),
            };
            release.epics.push(Epic {
                id,
                name,
                status,
                depends,
            });
        } else if let Some(release) = &open {
            let known = if release.epics.is_empty() {
                line == "Must have:" || line.starts_with("- ")
            } else {
                ["Goal:", "Out of scope:", "Notes:"]
                    .iter()
                    .any(|label| line.starts_with(label))
            };
            if !known && !line.trim().is_empty() {
                return Err(refuse(number, format!("line not understood: '{line}'")));
            }
        }
    }
    releases.extend(open);
    Ok(Plan { releases })
}

/// Reads what follows `## `. `None` is a heading that is not about a release.
fn release(heading: &str) -> Result<Option<Release>, String> {
    let Some(rest) = heading.strip_prefix("Release ") else {
        return Ok(None);
    };
    rest.split_once(": ")
        .filter(|(version, title)| is_version(version) && !title.trim().is_empty())
        .map(|(version, title)| {
            Some(Release {
                version: version.to_owned(),
                title: title.trim().to_owned(),
                epics: Vec::new(),
            })
        })
        .ok_or_else(|| {
            format!("broken release heading '## {heading}'; expected '## Release 0.1.0: title'")
        })
}

fn is_version(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

/// Every heading of the third level, also one without the space after `###`.
fn is_epic_heading(line: &str) -> bool {
    line.strip_prefix("###")
        .is_some_and(|rest| !rest.starts_with('#'))
}

fn epic_heading(line: &str) -> Result<(EpicId, String), String> {
    let broken =
        |why: &str| format!("broken epic heading '{line}': {why}; expected '### E03 name'");
    let (id, name) = line
        .strip_prefix("### ")
        .and_then(|rest| rest.split_once(' '))
        .ok_or_else(|| broken("the ID or the name is missing"))?;
    let id = id.parse().map_err(|why: String| broken(&why))?;
    let is_name = |c: u8| c.is_ascii_alphanumeric() || c == b'-';
    if name.is_empty() || !name.bytes().all(is_name) {
        return Err(broken(
            "a name has only ASCII letters, digits and '-', without spaces",
        ));
    }
    Ok((id, name.to_owned()))
}

/// Reads `status: planned | depends: E01, E02`.
fn status_line(line: &str) -> Result<(Status, Vec<EpicId>), String> {
    let (status, depends) = line
        .strip_prefix("status:")
        .and_then(|rest| rest.split_once('|'))
        .and_then(|(status, rest)| Some((status, rest.trim_start().strip_prefix("depends:")?)))
        .ok_or_else(|| {
            format!(
                "expected 'status: planned | depends: none' under the epic heading, got '{line}'"
            )
        })?;
    let status = status.trim().parse()?;
    let depends = match depends.trim() {
        "none" => Vec::new(),
        ids => ids
            .split(',')
            .map(|id| id.trim().parse())
            .collect::<Result<_, _>>()?,
    };
    Ok((status, depends))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAN: &str = "\
# Plan

Free text.

## Release 0.1.0: the daily loop

Must have:
- one thing

### E01 skeleton
status: completed | depends: none
Goal: It starts.
Out of scope: the rest

### E03 git-hooks
status: in_progress | depends: E01
Goal: It stops.

## Release 0.2.0: releases

### E02 payment
status: planned | depends: E01, E03
Goal: It pays.
Notes: optional

## Not planned yet

Any text, also - a list:

- parallel tasks
";

    fn id(text: &str) -> EpicId {
        text.parse().unwrap()
    }

    fn refused(text: &str) -> String {
        read("docs/plan/plan.md", text).unwrap_err().to_string()
    }

    #[test]
    fn e01_t04_c1_reads_releases_and_epics_with_status_order_and_dependencies() {
        let plan = read("plan.md", PLAN).unwrap();
        let releases: Vec<_> = plan
            .releases
            .iter()
            .map(|r| (r.version.as_str(), r.title.as_str(), r.epics.len()))
            .collect();
        assert_eq!(
            releases,
            [("0.1.0", "the daily loop", 2), ("0.2.0", "releases", 1)]
        );
        let epics: Vec<_> = plan
            .releases
            .into_iter()
            .flat_map(|release| release.epics)
            .map(|e| (e.id, e.name, e.status, e.depends))
            .collect();
        assert_eq!(
            epics,
            [
                (id("E01"), "skeleton".into(), Status::Completed, vec![]),
                (
                    id("E03"),
                    "git-hooks".into(),
                    Status::InProgress,
                    vec![id("E01")]
                ),
                (
                    id("E02"),
                    "payment".into(),
                    Status::Planned,
                    vec![id("E01"), id("E03")]
                ),
            ]
        );
    }

    #[test]
    fn e01_t04_c1_every_status_of_the_cycle_is_read() {
        for status in Status::ALL {
            let text = PLAN.replace("in_progress", status.name());
            let plan = read("plan.md", &text).unwrap();
            assert_eq!(plan.releases[0].epics[1].status, status);
        }
    }

    #[test]
    fn e01_t04_c2_an_unknown_status_is_refused_with_file_and_line() {
        let message = refused(&PLAN.replace("in_progress", "started"));
        assert!(
            message.starts_with("docs/plan/plan.md:16: unknown status 'started'"),
            "{message}"
        );
        assert!(message.contains("in_progress"), "{message}");
    }

    #[test]
    fn e01_t04_c2_a_broken_epic_heading_is_refused_with_file_and_line() {
        for broken in [
            "### E3 git-hooks",
            "### E003 git-hooks",
            "### E+3 git-hooks",
            "### e03 git-hooks",
            "### git-hooks",
            "### E03",
            "### E03 ",
            "### E03 git hooks",
            "### E03 ödeme",
            "###E03 git-hooks",
        ] {
            let message = refused(&PLAN.replace("### E03 git-hooks", broken));
            let start = format!("docs/plan/plan.md:15: broken epic heading '{broken}'");
            assert!(message.starts_with(&start), "{message}");
        }
    }

    #[test]
    fn e01_t04_c3_the_plan_of_this_repository_is_read() {
        let text = include_str!("../../docs/plan/plan.md");
        let plan = read("docs/plan/plan.md", text).unwrap();
        let read: usize = plan.releases.iter().map(|r| r.epics.len()).sum();
        let written = text.lines().filter(|l| l.starts_with("### E")).count();
        assert!(read > 0);
        assert_eq!(read, written);
    }

    #[test]
    fn a_broken_line_inside_a_release_is_refused() {
        for (from, to, expected) in [
            (
                "Goal: It stops.",
                "Gaol: It stops.",
                ":17: line not understood",
            ),
            ("- one thing", "one thing", ":8: line not understood"),
            (
                "depends: E01\n",
                "depends: E1\n",
                ":16: 'E1' is not an epic ID",
            ),
            ("depends: E01\n", "depends:\n", ":16: '' is not an epic ID"),
            (" | depends: E01\n", "\n", ":16: expected 'status: "),
            (
                "status: in_progress",
                "\nstatus: in_progress",
                ":16: expected",
            ),
            (
                "Release 0.1.0:",
                "Release 0.1:",
                ":5: broken release heading",
            ),
            (
                "Release 0.1.0: the daily loop",
                "Release 0.1.0",
                ":5: broken",
            ),
            (
                "## Release 0.1.0",
                "## Later 0.1.0",
                ":10: epic E01 is not under",
            ),
        ] {
            let text = PLAN.replacen(from, to, 1);
            assert_ne!(text, PLAN, "{from}");
            let message = refused(&text);
            assert!(message.contains(expected), "{message}");
        }
    }

    #[test]
    fn a_heading_at_the_end_has_no_status_line() {
        let message = refused("## Release 0.1.0: first\n### E01 skeleton");
        assert_eq!(message, "docs/plan/plan.md:2: epic E01 has no status line");
    }

    #[test]
    fn line_ends_of_windows_are_read() {
        assert_eq!(
            read("plan.md", &PLAN.replace('\n', "\r\n")),
            read("plan.md", PLAN)
        );
    }
}
