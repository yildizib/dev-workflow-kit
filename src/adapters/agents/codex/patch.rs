//! The patch that the tool `apply_patch` of Codex carries in `tool_input.command`: one or more
//! files, each added, deleted or changed by hunks. It is read into the changes of the core, so the
//! rules for the files that the hand of the agent never changes hold for a patch too.

use crate::core::adapter::{Change, Replacement};

/// One file of a patch, with its path as the patch names it.
pub type FileChange = (Option<String>, Result<Change, &'static str>);

/// The files that the patch changes. A patch without the frame of a patch names none.
pub fn files_of(patch: &str) -> Vec<FileChange> {
    let mut files: Vec<FileChange> = Vec::new();
    let mut open: Option<Open> = None;
    for line in patch.lines() {
        if let Some(path) = line.strip_prefix("*** Add File: ") {
            close(&mut files, open.take());
            open = Some(Open::new(path, Kind::Add));
        } else if let Some(path) = line.strip_prefix("*** Delete File: ") {
            close(&mut files, open.take());
            files.push((
                Some(path.trim().to_owned()),
                Ok(Change::Content(String::new())),
            ));
        } else if let Some(path) = line.strip_prefix("*** Update File: ") {
            close(&mut files, open.take());
            open = Some(Open::new(path, Kind::Update));
        } else if line.starts_with("*** Move to: ") {
            if let Some(one) = open.as_mut() {
                one.moved = true;
            }
        } else if line.starts_with("*** End Patch") || line.starts_with("*** Begin Patch") {
            close(&mut files, open.take());
        } else if let Some(one) = open.as_mut() {
            one.take(line);
        }
    }
    close(&mut files, open.take());
    files
}

#[derive(PartialEq)]
enum Kind {
    Add,
    Update,
}

/// A file whose lines are still being read.
struct Open {
    path: String,
    kind: Kind,
    moved: bool,
    /// The lines of an added file.
    added: Vec<String>,
    /// The hunks: what stands in the file, and what stands there after.
    hunks: Vec<(Vec<String>, Vec<String>)>,
    /// A hunk that only adds has no place that devflow can find.
    unplaced: bool,
}

impl Open {
    fn new(path: &str, kind: Kind) -> Self {
        Self {
            path: path.trim().to_owned(),
            kind,
            moved: false,
            added: Vec::new(),
            hunks: Vec::new(),
            unplaced: false,
        }
    }

    fn take(&mut self, line: &str) {
        if self.kind == Kind::Add {
            if let Some(text) = line.strip_prefix('+') {
                self.added.push(text.to_owned());
            }
            return;
        }
        if line.starts_with("@@") {
            self.hunks.push((Vec::new(), Vec::new()));
            return;
        }
        if self.hunks.is_empty() {
            self.hunks.push((Vec::new(), Vec::new()));
        }
        let Some((from, to)) = self.hunks.last_mut() else {
            return;
        };
        match line.chars().next() {
            Some('-') => from.push(line[1..].to_owned()),
            Some('+') => to.push(line[1..].to_owned()),
            Some(' ') => {
                from.push(line[1..].to_owned());
                to.push(line[1..].to_owned());
            }
            None => {
                from.push(String::new());
                to.push(String::new());
            }
            // `\ No newline at end of file`, or what is not a line of a hunk.
            Some(_) => {}
        }
    }
}

fn close(files: &mut Vec<FileChange>, open: Option<Open>) {
    let Some(mut one) = open else {
        return;
    };
    let path = Some(one.path.clone());
    if one.moved {
        files.push((path, Err("a move cannot be seen")));
        return;
    }
    if one.kind == Kind::Add {
        let mut text = one.added.join("\n");
        if !one.added.is_empty() {
            text.push('\n');
        }
        files.push((path, Ok(Change::Content(text))));
        return;
    }
    one.hunks
        .retain(|(from, to)| !from.is_empty() || !to.is_empty());
    let replacements: Vec<Replacement> = one
        .hunks
        .iter()
        .map(|(from, to)| {
            if from.is_empty() {
                one.unplaced = true;
            }
            Replacement {
                from: from.join("\n"),
                to: to.join("\n"),
                all: false,
            }
        })
        .collect();
    if one.unplaced {
        files.push((
            path,
            Err("a hunk that only adds has no place that can be found"),
        ));
    } else {
        files.push((path, Ok(Change::Replacements(replacements))));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn replacement(from: &str, to: &str) -> Replacement {
        Replacement {
            from: from.to_owned(),
            to: to.to_owned(),
            all: false,
        }
    }

    #[test]
    fn e17_t01_c1_a_patch_is_read_file_by_file() {
        let patch = "*** Begin Patch\n*** Add File: a.txt\n+one\n+two\n*** Update File: b.txt\n@@ fn x\n keep\n-old\n+new\n*** Delete File: c.txt\n*** End Patch\n";
        assert_eq!(
            files_of(patch),
            vec![
                (
                    Some("a.txt".to_owned()),
                    Ok(Change::Content("one\ntwo\n".to_owned()))
                ),
                (
                    Some("b.txt".to_owned()),
                    Ok(Change::Replacements(vec![replacement(
                        "keep\nold",
                        "keep\nnew"
                    )]))
                ),
                (Some("c.txt".to_owned()), Ok(Change::Content(String::new()))),
            ]
        );
    }

    #[test]
    fn e17_t01_c1_a_move_and_a_hunk_that_only_adds_cannot_be_seen() {
        let moved = files_of("*** Update File: a\n*** Move to: b\n@@\n-x\n+y\n");
        assert_eq!(
            moved,
            vec![(Some("a".to_owned()), Err("a move cannot be seen"))]
        );
        let adds = files_of("*** Update File: a\n@@\n+x\n");
        assert!(matches!(adds.as_slice(), [(Some(_), Err(_))]), "{adds:?}");
    }

    #[test]
    fn e17_t01_c1_text_that_is_no_patch_names_no_file() {
        assert!(files_of("echo hello").is_empty());
        assert!(files_of("").is_empty());
    }
}
