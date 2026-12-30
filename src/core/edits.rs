//! Whether the agent may change a file by hand (product document, sections 9 and 10). What a
//! command writes is not for a hand: proofs, statuses, locked criteria, the kit, the rights and
//! the hooks. What changes the checks or what the developer approved is asked.

use super::adapter::Protected;
use super::agent::{Decision, Edit};
use crate::formats::config;
use crate::formats::tasks::{self, Task};
use crate::formats::terms::{EpicId, ReadError, Status};

/// One change of one file, as the file is now and as it would be.
struct Change<'a> {
    /// From the root of the project, with `/` between the folders, and without `.` or `..`.
    path: &'a str,
    /// `None` for a file that is not there yet.
    old: Option<&'a str>,
    new: &'a str,
}

/// Whether the agent may change a file by hand. `old` is the file as it is now, `None` for a
/// file that is not there yet; the tool of the agent does not know it, the caller reads it.
pub fn decide(edit: &Edit<'_>, old: Option<&str>, protected: &[Protected]) -> Decision {
    judge(
        &Change {
            path: edit.file,
            old,
            new: edit.new_content,
        },
        protected,
    )
}

fn judge(change: &Change<'_>, protected: &[Protected]) -> Decision {
    let deny = |what: &str| {
        Decision::Block(format!(
            "{} is {what}; it is not edited by hand. {}",
            change.path, "A command of devflow writes it, or the developer does."
        ))
    };
    let parts: Vec<&str> = change.path.split('/').collect();
    if let Some(what) = written_by_a_command(&parts, false, protected) {
        return deny(what);
    }
    match parts.as_slice() {
        [".devflow", "config.yml"] => config_file(change),
        ["AGENTS.md"] => shared(
            change,
            "<!-- devflow:start",
            "<!-- devflow:end",
            "the project part of AGENTS.md",
        ),
        [".gitignore"] => shared(
            change,
            "# devflow:start",
            "# devflow:end",
            "the part of .gitignore that the developer owns",
        ),
        ["docs", "coding-standards.md"] => standards(change),
        ["docs", "plan", folder, "tasks.md"] => tasks_file(change, folder),
        _ => Decision::Allow,
    }
}

/// What a command writes, and no hand: by its place alone, whatever is written. A path that
/// could be anywhere (`from_anywhere`) is only judged by the places that no other file has.
fn written_by_a_command(
    parts: &[&str],
    from_anywhere: bool,
    protected: &[Protected],
) -> Option<&'static str> {
    let of_a_tool = protected.iter().find(|file| {
        (!from_anywhere || file.from_anywhere) && file.path.split('/').eq(parts.iter().copied())
    });
    match parts {
        [".git", "hooks", ..] => Some("a git hook of devflow"),
        [".git", "devflow", ..] => Some("a record of devflow, such as the rights"),
        [".devflow", "config.yml"] => None,
        [".devflow", ..] => Some("part of the kit"),
        ["docs", "plan", _, "proofs", _] => Some("a proof that devflow wrote"),
        _ => of_a_tool.map(|file| file.what),
    }
}

/// What is written into a file by a redirection of the shell (`>` and `>>`). The content cannot
/// be seen, so a file that a command writes is refused, and a file whose content decides is asked.
pub fn redirect(path: &str, protected: &[Protected]) -> Decision {
    written_into(path, "a redirection into", protected)
}

/// The same for a file that a command creates itself, such as `touch`: `how` starts the message.
pub fn written_into(path: &str, how: &str, protected: &[Protected]) -> Decision {
    if path.starts_with("/dev/") {
        return Decision::Allow;
    }
    let from_anywhere = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                // Above the place where it starts, a relative path leaves the project.
                if parts.pop().is_none() && !from_anywhere {
                    return Decision::Allow;
                }
            }
            other => parts.push(other),
        }
    }
    // An absolute path can lead to the project from any depth.
    let starts: Vec<usize> = match from_anywhere {
        true => (0..parts.len()).collect(),
        false => vec![0],
    };
    for at in &starts {
        if let Some(what) = written_by_a_command(&parts[*at..], from_anywhere, protected) {
            return Decision::Block(format!(
                "{how} {path} is refused: it is {what}; it is not edited by hand. A command of \
                 devflow writes it, or the developer does."
            ));
        }
    }
    for at in &starts {
        let decides = match &parts[*at..] {
            [".devflow", "config.yml"] | ["docs", "coding-standards.md"] => true,
            ["docs", "plan", _, "tasks.md"] => true,
            ["AGENTS.md" | ".gitignore"] => !from_anywhere,
            _ => false,
        };
        if decides {
            return Decision::Ask(format!(
                "{how} {path} changes a file whose content decides, and the shell \
                 hides the content; use the editor of the agent, so that the change can be seen."
            ));
        }
    }
    Decision::Allow
}

/// A file with a part that devflow writes and a part of the project: the first is never edited
/// by hand, the second is asked.
fn shared(change: &Change<'_>, start: &str, end: &str, project: &str) -> Decision {
    let old = change.old.unwrap_or_default();
    if old == change.new {
        return Decision::Allow;
    }
    if block(old, start, end) != block(change.new, start, end) {
        return Decision::Block(format!(
            "{} has a part that devflow writes, between `{start}` and `{end}`; it is not edited by \
             hand. Change the text outside it, or let a command of devflow write it.",
            change.path
        ));
    }
    Decision::Ask(format!(
        "{} changes {project}; the developer decides.",
        change.path
    ))
}

/// The lines from the one with `start` to the one with `end`, both included.
fn block<'a>(text: &'a str, start: &str, end: &str) -> Vec<&'a str> {
    let lines = text.lines().skip_while(|line| !line.starts_with(start));
    let mut found = Vec::new();
    for line in lines {
        found.push(line);
        if line.starts_with(end) {
            break;
        }
    }
    found
}

/// The coding standards that were approved change only with the developer.
fn standards(change: &Change<'_>) -> Decision {
    let old = change.old.unwrap_or_default();
    let is_approved = old.lines().any(|line| line.starts_with("Status: accepted"));
    match old == change.new || !is_approved {
        true => Decision::Allow,
        false => Decision::Ask(format!(
            "{} was approved; a change of it is the developer's to decide.",
            change.path
        )),
    }
}

/// The question for a write when the old text, the new text or both cannot be read.
fn unreadable(old: Option<ReadError>, new: Option<ReadError>) -> Decision {
    let said = match (old, new) {
        (Some(old), Some(new)) => {
            format!("neither the old text ({old}) nor the new text ({new}) can be read")
        }
        (Some(old), None) => format!("the old text cannot be read ({old}); the new text can"),
        (None, Some(new)) => format!("the new text cannot be read ({new}); the old text can"),
        (None, None) => String::new(),
    };
    Decision::Ask(format!("{said}, so the change is asked."))
}

/// A command that is there may not be changed or taken away; one that is missing may be filled in.
fn config_file(change: &Change<'_>) -> Decision {
    let ask = |what: &str| {
        Decision::Ask(format!(
            "{}: {what}; only the developer decides that, so that no check is emptied to get green.",
            change.path
        ))
    };
    // devflow runs this command by itself and commits what it changed, so a first one is asked too.
    let raises =
        "the command `raise_version`, which devflow runs by itself, is set, changed or gone";
    let runs = Decision::Ask(format!(
        "{}: an entry of the list `run`, the programs that the agent runs without a question, is \
         added, changed or taken away; only the developer decides that.",
        change.path
    ));
    let moves = "`when` moves the stage in which a check first runs";
    let Some(old) = change.old else {
        return match config::read(change.path, change.new) {
            Ok(new) if new.raise_version.is_some() => ask(raises),
            Ok(new) if !new.run.is_empty() => runs,
            Ok(new) if !new.when.is_empty() => ask(moves),
            _ => Decision::Allow,
        };
    };
    if old == change.new {
        return Decision::Allow;
    }
    let (before, after) = match (
        config::read(change.path, old),
        config::read(change.path, change.new),
    ) {
        (Ok(before), Ok(after)) => (before, after),
        (before, after) => return unreadable(before.err(), after.err()),
    };
    if before.raise_version != after.raise_version {
        return ask(raises);
    }
    if before.run != after.run {
        return runs;
    }
    if before.when != after.when {
        return ask(moves);
    }
    if before
        .setup
        .as_ref()
        .is_some_and(|setup| after.setup.as_ref() != Some(setup))
    {
        return ask("the command that sets up a copy changes or goes");
    }
    for (check, command) in &before.commands {
        if !command.is_empty() && after.commands.get(check) != Some(command) {
            return ask(&format!(
                "the command of `{}` changes or goes",
                check.name()
            ));
        }
    }
    for (check, reason) in &after.not_applicable {
        if before.not_applicable.get(check) != Some(reason) {
            return ask(&format!("`{}` is marked as not applicable", check.name()));
        }
    }
    if before.values != after.values {
        return ask("a value that a project may change is changed");
    }
    Decision::Allow
}

/// The statuses and the numbers of a task are written by commands, and the criteria of a task
/// that was started are locked. Before it starts, its plan is free.
fn tasks_file(change: &Change<'_>, folder: &str) -> Decision {
    let Some(old) = change.old else {
        return Decision::Allow;
    };
    let Some(epic) = folder
        .split('-')
        .next()
        .and_then(|id| id.parse::<EpicId>().ok())
    else {
        return Decision::Allow;
    };
    let (before, _) = tasks::read_all(epic, old);
    let (after, _) = tasks::read_all(epic, change.new);
    for task in &before {
        let Some(now) = after.iter().find(|other| other.id == task.id) else {
            if task.status == Status::Planned {
                continue;
            }
            return denied(
                change,
                &format!("task {} is gone, or its lines cannot be read", task.id),
            );
        };
        if let Some(what) = hand_edit(task, now) {
            return denied(change, &format!("task {}: {what}", task.id));
        }
    }
    Decision::Allow
}

fn denied(change: &Change<'_>, what: &str) -> Decision {
    Decision::Block(format!(
        "{}, {what}. A status, a number and the criteria of a task that was started are written by \
         commands (`devflow task ...`) or changed by `devflow epic update`; they are not edited by hand.",
        change.path
    ))
}

/// What differs in a way that only a command may change.
fn hand_edit(before: &Task, after: &Task) -> Option<&'static str> {
    if before.status != after.status {
        return Some("the status is changed");
    }
    if before.issue != after.issue || before.branch != after.branch || before.pr != after.pr {
        return Some("the issue, the branch or the pull request is changed");
    }
    if before.blocked != after.blocked {
        return Some("the reason of a blocked task is changed");
    }
    if before.status != Status::Planned {
        let key = |task: &Task| {
            let criteria = task.criteria.iter();
            criteria
                .map(|c| (c.number, c.proof, c.ticked, c.text.clone()))
                .collect::<Vec<_>>()
        };
        if key(before) != key(after) {
            return Some("a criterion that is locked is changed, ticked or taken away");
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The files of the tool that these tests are about (they come from its adapter in the
    /// program; the core only gets the list).
    const FILES_OF_A_TOOL: [Protected; 3] = [
        Protected {
            path: ".tool/settings.json",
            what: "where the hooks of the agent are",
            from_anywhere: true,
        },
        Protected {
            path: ".tool/settings.local.json",
            what: "where the hooks of the agent are",
            from_anywhere: true,
        },
        Protected {
            path: "TOOL.md",
            what: "part of the kit",
            from_anywhere: false,
        },
    ];

    fn decide_edit(path: &str, old: Option<&str>, new: &str) -> Decision {
        decide(
            &Edit {
                file: path,
                new_content: new,
            },
            old,
            &FILES_OF_A_TOOL,
        )
    }

    fn is_deny(decision: &Decision) -> bool {
        matches!(decision, Decision::Block(_))
    }

    fn is_ask(decision: &Decision) -> bool {
        matches!(decision, Decision::Ask(_))
    }

    const TASKS: &str = "\
# E02 payment: tasks

## T01 card
status: in_progress | issue: github#1 | branch: feature/E02-T01-card | pr: | depends: none
Goal: A card is saved.
- [ ] E02-T01-C1: A wrong card is refused.
Out of scope: deleting it
Documents: none

## T02 bank
status: planned | issue: | branch: | pr: | depends: none
Goal: The bank is asked.
- [ ] E02-T02-C1: A payment is made.
Out of scope: refunds
Documents: none
";

    #[test]
    fn e07_t04_c1_what_a_command_writes_is_not_edited_by_hand() {
        for path in [
            "docs/plan/E02-payment/proofs/T01.md",
            "docs/plan/E02-payment/proofs/epic.md",
            ".devflow/version",
            ".devflow/bin/devflow",
            "TOOL.md",
            ".git/hooks/pre-commit",
            ".git/devflow/rights",
            ".git/devflow/agent/s-1",
            ".tool/settings.json",
        ] {
            let decision = decide_edit(path, Some("a"), "b");
            assert!(is_deny(&decision), "{path}: {decision:?}");
            // A file that is not there yet counts too.
            assert!(is_deny(&decide_edit(path, None, "b")), "{path}");
        }
        // The locked criteria and the statuses of tasks.
        let edit = |from: &str, to: &str| {
            decide_edit(
                "docs/plan/E02-payment/tasks.md",
                Some(TASKS),
                &TASKS.replacen(from, to, 1),
            )
        };
        for (from, to) in [
            (
                "- [ ] E02-T01-C1: A wrong card is refused.",
                "- [ ] E02-T01-C1: A card is refused.",
            ),
            ("- [ ] E02-T01-C1", "- [x] E02-T01-C1"),
            ("- [ ] E02-T01-C1: A wrong card is refused.\n", ""),
            ("status: in_progress", "status: verified"),
            ("status: planned", "status: in_progress"),
            ("issue: github#1", "issue: github#2"),
            ("pr: |", "pr: #4 (abc1234) |"),
            (
                "## T01 card\nstatus: in_progress | issue: github#1 | branch: feature/E02-T01-card | pr: | depends: none\nGoal: A card is saved.\n- [ ] E02-T01-C1: A wrong card is refused.\nOut of scope: deleting it\nDocuments: none\n\n",
                "",
            ),
        ] {
            assert!(is_deny(&edit(from, to)), "{from} -> {to}");
        }
        // The block of devflow in the files that are shared.
        let agents = "<!-- devflow:start (x) -->\nOne agent.\n<!-- devflow:end -->\n\nMy part.\n";
        let changed = agents.replace("One agent.", "Many agents.");
        assert!(is_deny(&decide_edit("AGENTS.md", Some(agents), &changed)));
        let ignored = "# devflow:start (x)\n/target\n# devflow:end\n.mine\n";
        assert!(is_deny(&decide_edit(
            ".gitignore",
            Some(ignored),
            &ignored.replace("/target", "")
        )));
    }

    #[test]
    fn e26_t04_c5_every_change_of_the_command_that_raises_the_version_is_asked() {
        let without = "checks:\n  lint: cargo clippy\n";
        let with = format!("raise_version: sh raise.sh {{version}}\n{without}");
        let other = with.replace("raise.sh", "other.sh");
        for (old, new) in [
            (Some(without), with.as_str()),
            (Some(&with), other.as_str()),
            (Some(&with), without),
            (None, with.as_str()),
        ] {
            let decision = decide_edit(".devflow/config.yml", old, new);
            assert!(
                matches!(&decision, Decision::Ask(why) if why.contains("raise_version")),
                "{old:?}\n{new}\n{decision:?}"
            );
        }
        assert_eq!(
            decide_edit(
                ".devflow/config.yml",
                Some(&with),
                &format!("{with}temporary:\n  - tmp/\n")
            ),
            Decision::Allow
        );
    }

    #[test]
    fn e27_t03_c3_every_change_of_the_list_run_is_asked_and_no_other_is() {
        let without = "checks:\n  lint: lint it\n";
        let with = format!("{without}run:\n  - git status\n  - ls\n");
        let other = with.replace("ls", "pwd");
        let fewer = format!("{without}run:\n  - git status\n");
        let cases = [
            (Some(without), with.as_str()),
            (Some(&with), other.as_str()),
            (Some(&with), fewer.as_str()),
            (Some(&with), without),
            (None, with.as_str()),
            (Some("run:\n"), with.as_str()),
        ];
        for (old, new) in cases {
            let decision = decide_edit(".devflow/config.yml", old, new);
            assert!(
                matches!(&decision, Decision::Ask(why) if why.contains("run")),
                "{old:?}\n{new}\n{decision:?}"
            );
        }
        let reworded = format!("# The list.\n{with}\ntemporary:\n  - tmp/\n");
        for (old, new) in [
            (Some(with.as_str()), reworded.as_str()),
            (Some(without), "checks:\n  lint: lint it\nrun:\n"),
            (None, without),
            (None, "run:\n"),
        ] {
            assert_eq!(
                decide_edit(".devflow/config.yml", old, new),
                Decision::Allow,
                "{old:?}\n{new}"
            );
        }
    }

    #[test]
    fn e27_t02_c4_every_change_of_when_is_asked() {
        let without = "checks:\n  lint: cargo clippy\n";
        let with = format!("{without}when:\n  lint: epic\n");
        let other = with.replace("epic", "task");
        for (old, new) in [
            (Some(without), with.as_str()),
            (Some(&with), other.as_str()),
            (Some(&with), without),
            (None, with.as_str()),
        ] {
            let decision = decide_edit(".devflow/config.yml", old, new);
            assert!(
                matches!(&decision, Decision::Ask(why) if why.contains("when")),
                "{old:?}\n{new}\n{decision:?}"
            );
        }
    }

    #[test]
    fn e27_t06_c1_a_text_that_cannot_be_read_is_asked_with_its_line_and_which_text_it_is() {
        let good = "checks:\n  lint: cargo clippy\n";
        let bad = "checks:\n  lint: cargo clippy\nx: 1\n";
        let ask = |old: &str, new: &str| match decide_edit(".devflow/config.yml", Some(old), new) {
            Decision::Ask(why) => why,
            other => panic!("{other:?}"),
        };
        let after = ask(good, bad);
        assert!(
            after.contains(".devflow/config.yml:3: unknown key"),
            "{after}"
        );
        assert!(after.contains("the new text cannot be read"), "{after}");
        assert!(!after.contains("the old text cannot"), "{after}");
        let before = ask(bad, good);
        assert!(
            before.contains(".devflow/config.yml:3: unknown key"),
            "{before}"
        );
        assert!(before.contains("the old text cannot be read"), "{before}");
        assert!(!before.contains("the new text cannot"), "{before}");
        let both = ask(bad, "checks:\ny: 2\n");
        assert!(both.starts_with("neither the old text"), "{both}");
        assert!(both.contains(".devflow/config.yml:2:"), "{both}");
    }

    #[test]
    fn e27_t02_c4_a_write_that_leaves_when_as_it_is_is_not_asked_for_it() {
        let with = "checks:\n  lint: cargo clippy\nwhen:\n  lint: epic\n";
        let moved = "when:\n  lint: epic\n\n# a note\nchecks:\n  lint: cargo clippy\ntemporary:\n  - tmp/\n";
        for (old, new) in [(Some(with), moved), (Some(with), with), (None, "checks:\n")] {
            let decision = decide_edit(".devflow/config.yml", old, new);
            assert_eq!(decision, Decision::Allow, "{new}");
        }
    }

    #[test]
    fn e07_t04_c2_what_changes_the_checks_or_what_was_approved_is_asked() {
        let config = "checks:\n  lint: cargo clippy\n  tests: cargo test\n  build:\nnot_applicable:\n  screen: no screens\nvalues:\n  coverage_threshold: 80\n";
        let edit = |to: &str| decide_edit(".devflow/config.yml", Some(config), to);
        for changed in [
            config.replace("cargo clippy", "true"),
            config.replace("  lint: cargo clippy\n", ""),
            config.replace("not_applicable:\n", "not_applicable:\n  coverage: none\n"),
            config.replace("coverage_threshold: 80", "coverage_threshold: 81"),
            "checks:\n lint\n".to_owned(),
        ] {
            let decision = edit(&changed);
            assert!(is_ask(&decision), "{changed}\n{decision:?}");
        }
        // A setup that is new is a command that is filled in.
        assert_eq!(
            edit(&config.replace("checks:\n", "setup: make\nchecks:\n")),
            Decision::Allow
        );
        // A command may be filled in where there is none, and other lines are free.
        assert_eq!(
            edit(&config.replace("  build:\n", "  build: cargo build\n")),
            Decision::Allow
        );
        assert_eq!(
            edit(&format!("{config}temporary:\n  - tmp/\n")),
            Decision::Allow
        );
        assert_eq!(
            decide_edit(".devflow/config.yml", None, config),
            Decision::Allow
        );

        let agents = "<!-- devflow:start (x) -->\nOne agent.\n<!-- devflow:end -->\n\nMy part.\n";
        assert!(is_ask(&decide_edit(
            "AGENTS.md",
            Some(agents),
            &agents.replace("My part.", "Other part.")
        )));
        let standards = "# Coding standards\n\nStatus: accepted (2026-12-21).\n\n- one\n";
        assert!(is_ask(&decide_edit(
            "docs/coding-standards.md",
            Some(standards),
            &standards.replace("one", "two")
        )));
        let draft = standards.replace("accepted (2026-12-21)", "draft");
        assert_eq!(
            decide_edit(
                "docs/coding-standards.md",
                Some(&draft),
                &draft.replace("one", "two")
            ),
            Decision::Allow
        );
    }

    #[test]
    fn e07_t04_c3_every_other_edit_is_allowed_also_in_a_folder_of_the_same_name_elsewhere() {
        for path in [
            "src/main.rs",
            "README.md",
            "docs/plan/plan.md",
            "docs/plan/E02-payment/epic.md",
            "docs/product.md",
            // The same names, not at the place that counts.
            "src/docs/plan/E02-payment/proofs/T01.md",
            "examples/.devflow/version",
            "examples/.devflow/config.yml",
            "sub/AGENTS.md",
            "sub/TOOL.md",
            "tests/.git/hooks/pre-commit",
            "docs/plan/E02-payment/proofs/more/T01.md",
            "docs/plan/E02-payment/notes/tasks.md",
            "docs/other/coding-standards.md",
            "fixtures/.tool/settings.json",
        ] {
            assert_eq!(decide_edit(path, Some("a"), "b"), Decision::Allow, "{path}");
        }
        // What does not touch the locked parts of a tasks file is free: a task that is only
        // planned, a new task, the goal of a task.
        let path = "docs/plan/E02-payment/tasks.md";
        let planned = TASKS.replace(
            "- [ ] E02-T02-C1: A payment is made.",
            "- [ ] E02-T02-C1: A payment is made and shown.",
        );
        assert_eq!(decide_edit(path, Some(TASKS), &planned), Decision::Allow);
        let more = format!(
            "{TASKS}\n## T03 report\nstatus: planned | issue: | branch: | pr: | depends: none\nGoal: g\n- [ ] E02-T03-C1: c\nOut of scope: o\nDocuments: none\n"
        );
        assert_eq!(decide_edit(path, Some(TASKS), &more), Decision::Allow);
        let goal = TASKS.replace("A card is saved.", "A card is kept.");
        assert_eq!(decide_edit(path, Some(TASKS), &goal), Decision::Allow);
        assert_eq!(
            decide_edit(
                path,
                Some(TASKS),
                &TASKS.replace("## T02 bank", "## T02 bank account")
            ),
            Decision::Allow
        );
        assert_eq!(decide_edit(path, None, TASKS), Decision::Allow);
        // The part outside the block of a shared file is asked, never denied, and no change is free.
        let agents = "<!-- devflow:start (x) -->\nOne agent.\n<!-- devflow:end -->\n";
        assert_eq!(
            decide_edit("AGENTS.md", Some(agents), agents),
            Decision::Allow
        );
    }

    #[test]
    fn e16_t01_c2_an_edit_is_decided_for_the_neutral_edit_and_the_old_content() {
        let edit = Edit {
            file: ".git/hooks/pre-commit",
            new_content: "exit 0\n",
        };
        assert!(matches!(decide(&edit, None, &[]), Decision::Block(_)));
        let edit = Edit {
            file: "src/main.rs",
            new_content: "fn main() {}\n",
        };
        assert_eq!(
            decide(&edit, Some("fn main() {\n}\n"), &[]),
            Decision::Allow
        );
    }
}
