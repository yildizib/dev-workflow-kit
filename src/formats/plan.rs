//! The reader of `plan.md`: releases and epics, as the product document (section 11) writes them.
//!
//! Text before the first release and under a heading that is not a release is free.
//! Inside a release every line must be understood; it is never skipped silently. Only a comment
//! (`<!-- ... -->`) is no part of the plan.

use std::iter::Peekable;

use super::document;
use super::terms::{EpicId, Mistake, ReadError, Status, is_name};

/// The file as `devflow plan new` writes it. The first epic is always the skeleton (product
/// document, 6.4).
pub const FRAME: &str = "\
# Plan

Status: draft

## Release 0.1.0: first release

Must have:
<!-- What must a user be able to do with this release? One line `- ...` for each point. -->

### E01 skeleton
status: planned | depends: none
Goal: <!-- Which thin flow runs from end to end, with a test at each level? -->
Out of scope: <!-- What does a later epic bring? -->
Notes: The commands of all checks come into `.devflow/config.yml`.

<!-- The next epics, each one something the user can see: `### E02 name` with the same lines. -->

## Change log
";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// In the order of the file.
    pub releases: Vec<Release>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub title: String,
    /// The line of its heading.
    pub line: usize,
    /// The points of its must-have list.
    pub must_have: Vec<String>,
    /// In the order of the file.
    pub epics: Vec<Epic>,
}

/// What a fix epic fixes. Both have a branch `hotfix/E<ID>-<name>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fix {
    /// A fault of the released version, cut from `main`.
    Hotfix,
    /// A failure of the full QA, cut from the release branch.
    Release,
}

impl Fix {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Hotfix => "hotfix",
            Self::Release => "release",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Epic {
    pub id: EpicId,
    /// The line of its heading; the status and the dependencies are in the next one.
    pub line: usize,
    pub name: String,
    pub status: Status,
    pub depends: Vec<EpicId>,
    /// Set for a fix epic: `status: in_progress | depends: none | fix: hotfix`.
    pub fix: Option<Fix>,
    pub goal: String,
    pub scope: String,
    pub notes: String,
}

/// Reads the text of a `plan.md`. `file` is only named in the error.
pub fn read(file: &str, text: &str) -> Result<Plan, ReadError> {
    let reading = Reader::read(text);
    match reading.broken.into_iter().next() {
        Some((line, message)) => Err(ReadError {
            file: file.to_owned(),
            line,
            message,
        }),
        None => Ok(Plan {
            releases: reading.releases,
        }),
    }
}

/// Reads as much as possible and gives every mistake: broken lines, and parts that are missing.
pub fn read_all(text: &str) -> (Plan, Vec<Mistake>) {
    let mut reading = Reader::read(text);
    if reading.releases.is_empty() {
        let message = "the plan has no release; expected '## Release 0.1.0: title'";
        reading.missing.push((1, message.to_owned()));
    }
    let mut mistakes = reading.broken;
    mistakes.append(&mut reading.missing);
    let releases = reading.releases;
    (Plan { releases }, mistakes)
}

#[derive(Default)]
struct Reader {
    releases: Vec<Release>,
    /// Lines that are not understood, in the order of the file.
    broken: Vec<Mistake>,
    /// Parts that are not there. The plan can be read without them.
    missing: Vec<Mistake>,
    /// The release the current line belongs to; `None` in free text.
    release: Option<OpenRelease>,
    epic: Option<OpenEpic>,
}

struct OpenRelease {
    release: Release,
    in_must_have: bool,
    has_must_have: bool,
}

struct OpenEpic {
    line: usize,
    /// How a message names it.
    name: String,
    has_status: bool,
    has_goal: bool,
    has_scope: bool,
}

const LABELS: [&str; 3] = ["Goal:", "Out of scope:", "Notes:"];

impl Reader {
    fn read(text: &str) -> Self {
        let mut reader = Self::default();
        let visible = document::visible(text);
        let mut lines = (1..).zip(visible.lines()).peekable();
        while let Some((number, line)) = lines.next() {
            if let Some(heading) = line.strip_prefix("## ") {
                reader.close_release();
                reader.open_release(number, heading);
            } else if is_epic_heading(line) {
                reader.close_epic();
                reader.open_epic(number, line, &mut lines);
            } else {
                reader.line(number, line);
            }
        }
        reader.close_release();
        reader
    }

    fn open_release(&mut self, line: usize, heading: &str) {
        let (version, title) = match release(heading) {
            Ok(None) => return,
            Ok(Some(found)) => found,
            // Its epics are still read.
            Err(message) => {
                self.broken.push((line, message));
                (String::new(), String::new())
            }
        };
        self.release = Some(OpenRelease {
            release: Release {
                version,
                title,
                line,
                must_have: Vec::new(),
                epics: Vec::new(),
            },
            in_must_have: false,
            has_must_have: false,
        });
    }

    fn close_release(&mut self) {
        self.close_epic();
        let Some(open) = self.release.take() else {
            return;
        };
        if !open.has_must_have {
            let message = "the release has no must-have list; expected 'Must have:' under its \
                           heading, and a line '- ...' for each point";
            self.missing.push((open.release.line, message.to_owned()));
        }
        self.releases.push(open.release);
    }

    fn open_epic<'a>(
        &mut self,
        number: usize,
        line: &str,
        lines: &mut Peekable<impl Iterator<Item = (usize, &'a str)>>,
    ) {
        let (id, name) = match epic_heading(line) {
            Ok((id, name)) => (Some(id), name),
            Err(message) => {
                self.broken.push((number, message));
                (id_in(line), String::new())
            }
        };
        let label = id.map_or_else(|| "the epic".to_owned(), |id| format!("epic {id}"));
        if self.release.is_none() {
            let message = format!("{label} is not under a release");
            self.broken.push((number, message));
            // The epics after it have the same mistake; it is reported once.
            self.release = Some(OpenRelease {
                release: Release {
                    version: String::new(),
                    title: String::new(),
                    line: number,
                    must_have: Vec::new(),
                    epics: Vec::new(),
                },
                in_must_have: false,
                has_must_have: true,
            });
        }
        let is_other = |line: &str| {
            line.starts_with('#') || LABELS.iter().any(|label| line.starts_with(label))
        };
        let status = match lines.peek().copied() {
            Some((number, line)) => {
                if !is_other(line) {
                    lines.next();
                }
                status_line(line).map_err(|message| (number, message))
            }
            None => Err((number, format!("{label} has no status line"))),
        };
        let has_status = status.is_ok();
        let (status, depends, fix) = status.unwrap_or_else(|mistake| {
            self.broken.push(mistake);
            (Status::Planned, Vec::new(), None)
        });
        if let (Some(id), Some(open)) = (id, &mut self.release) {
            open.release.epics.push(Epic {
                id,
                line: number,
                name,
                status,
                depends,
                fix,
                goal: String::new(),
                scope: String::new(),
                notes: String::new(),
            });
        }
        self.epic = Some(OpenEpic {
            line: number,
            name: label,
            has_status,
            has_goal: false,
            has_scope: false,
        });
    }

    fn close_epic(&mut self) {
        let Some(epic) = self.epic.take() else {
            return;
        };
        for (is_there, part, label) in [
            (epic.has_goal, "goal", "Goal:"),
            (epic.has_scope, "limits", "Out of scope:"),
        ] {
            if !is_there {
                let message = format!("{} has no {part}; expected '{label} ...'", epic.name);
                self.missing.push((epic.line, message));
            }
        }
    }

    /// A line that is no heading and no status.
    fn line(&mut self, number: usize, line: &str) {
        let has_text = |label| {
            line.strip_prefix(label)
                .is_some_and(|rest: &str| !rest.trim().is_empty())
        };
        let known = if let Some(epic) = &mut self.epic {
            epic.has_goal |= has_text("Goal:");
            epic.has_scope |= has_text("Out of scope:");
            let epics = self
                .release
                .iter_mut()
                .flat_map(|open| &mut open.release.epics);
            // An epic with a broken heading is not in the list.
            if let Some(read) = epics.last().filter(|read| read.line == epic.line) {
                for (label, text) in [
                    ("Goal:", &mut read.goal),
                    ("Out of scope:", &mut read.scope),
                    ("Notes:", &mut read.notes),
                ] {
                    if let Some(more) = line.strip_prefix(label) {
                        *text = format!("{text} {}", more.trim()).trim().to_owned();
                    }
                }
            }
            // The status line that was missing in its place is reported already.
            LABELS.iter().any(|label| line.starts_with(label))
                || (!epic.has_status && line.starts_with("status:"))
        } else if let Some(open) = &mut self.release {
            open.in_must_have |= line == "Must have:";
            if open.in_must_have && has_text("- ") {
                open.has_must_have = true;
                open.release.must_have.push(line[2..].trim().to_owned());
            }
            line == "Must have:" || line.starts_with("- ")
        } else {
            true
        };
        if !known && !line.trim().is_empty() {
            let message = format!("line not understood: '{line}'");
            self.broken.push((number, message));
        }
    }
}

/// The ID in a heading that is broken for another reason.
fn id_in(heading: &str) -> Option<EpicId> {
    let words = heading.trim_start_matches('#');
    words.split_whitespace().next()?.parse().ok()
}

/// Reads what follows `## `. `None` is a heading that is not about a release.
fn release(heading: &str) -> Result<Option<(String, String)>, String> {
    let Some(rest) = heading.strip_prefix("Release ") else {
        return Ok(None);
    };
    rest.split_once(": ")
        .filter(|(version, title)| is_version(version) && !title.trim().is_empty())
        .map(|(version, title)| Some((version.to_owned(), title.trim().to_owned())))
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
    if !is_name(name) {
        return Err(broken(
            "a name has only ASCII letters, digits and '-', without spaces",
        ));
    }
    Ok((id, name.to_owned()))
}

/// Reads `status: planned | depends: E01, E02`, and for a fix epic `| fix: hotfix` after it.
fn status_line(line: &str) -> Result<(Status, Vec<EpicId>, Option<Fix>), String> {
    let wrong = || {
        format!("expected 'status: planned | depends: none' under the epic heading, got '{line}'")
    };
    let (status, rest) = line
        .strip_prefix("status:")
        .and_then(|rest| rest.split_once('|'))
        .ok_or_else(wrong)?;
    let (depends, fix) = match rest.split_once('|') {
        Some((depends, fix)) => (depends, Some(fix)),
        None => (rest, None),
    };
    let depends = depends
        .trim_start()
        .strip_prefix("depends:")
        .ok_or_else(wrong)?;
    let status = status.trim().parse()?;
    let depends = match depends.trim() {
        "none" => Vec::new(),
        ids => ids
            .split(',')
            .map(|id| id.trim().parse())
            .collect::<Result<_, _>>()?,
    };
    let fix = match fix.map(|fix| fix.trim().strip_prefix("fix:").map(str::trim)) {
        None => None,
        Some(Some("hotfix")) => Some(Fix::Hotfix),
        Some(Some("release")) => Some(Fix::Release),
        Some(_) => {
            return Err(format!(
                "expected '| fix: hotfix' or '| fix: release', got '{line}'"
            ));
        }
    };
    Ok((status, depends, fix))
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
    fn e04_t07_c1_the_frame_starts_with_the_skeleton_and_asks_for_the_rest() {
        let (plan, mistakes) = read_all(FRAME);
        let [release] = &plan.releases[..] else {
            panic!("{plan:?}");
        };
        let [epic] = &release.epics[..] else {
            panic!("{plan:?}");
        };
        assert_eq!(epic.name, "skeleton");
        assert_eq!((epic.id.to_string(), epic.depends.len()), ("E01".into(), 0));
        let messages: Vec<_> = mistakes
            .iter()
            .map(|(line, text)| (*line, &text[..20]))
            .collect();
        assert_eq!(
            messages,
            [
                (10, "epic E01 has no goal"),
                (10, "epic E01 has no limi"),
                (5, "the release has no m"),
            ]
        );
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
