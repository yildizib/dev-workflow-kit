//! What the message of a commit has to say (product document, 6.6, step 4).

use std::fmt;

use super::kit::BRANCHES;
use crate::formats::tasks::TaskId;
use crate::formats::terms::EpicId;

/// What git puts before the subject of a commit that a rebase folds into an earlier one.
const FOLDED: [&str; 3] = ["fixup! ", "squash! ", "amend! "];

/// The branches whose commits belong to no epic.
const WITHOUT_ID: [&str; 4] = ["docs/", "pages/", "kit/", "release/"];

/// Why a message is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// The subject does not start with the ID that fits the branch, or says nothing after it.
    Id { branch: String, id: String },
    /// The name of the branch does not say which epic or task it belongs to.
    Branch { branch: String },
    /// A commit of the agent that does not name its model.
    Tag,
    /// A commit of the agent whose tag does not name the model that the session recorded.
    Model {
        recorded: String,
        tagged: Vec<String>,
    },
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Id { branch, id } => write!(
                f,
                "a message on {branch} starts with its ID: `{id}: <what the commit does>`."
            ),
            Self::Branch { branch } => write!(
                f,
                "the name {branch} does not say what its commits belong to. Rename it with \
                 `git branch --move <new name>`: feature/E03-T02-<name> for a task, \
                 epic/E03-<name>, hotfix/E09-<topic>, docs/<topic>, pages/<topic>, kit/<topic> \
                 or release/<version>."
            ),
            Self::Tag => write!(
                f,
                "a commit of an AI agent names its model on a line of its own: \
                 AI-<vendor>-<model>, for example AI-Anthropic-claude-opus-5-5. A command typed \
                 with `!` counts as the agent's; use a normal terminal for a commit of your own."
            ),
            Self::Model { recorded, tagged } => write!(
                f,
                "the tag of this commit names {}, and the model of this session is {recorded}. \
                 Give the tag of the model that works now: AI-<vendor>-{recorded}.",
                tagged.join(", ")
            ),
        }
    }
}

/// Everything that is wrong with `text`, the message as git hands it to the hook.
/// Without a branch, as in a rebase, no ID is demanded.
pub fn refused(text: &str, branch: Option<&str>, is_merge: bool, is_agent: bool) -> Vec<Refused> {
    let mut refused = Vec::new();
    if let Some(branch) = branch
        && !is_merge
    {
        let to_owned = || branch.to_owned();
        match id(branch) {
            Ok(Some(id)) if !has_id(subject(text), &id) => refused.push(Refused::Id {
                branch: to_owned(),
                id,
            }),
            Ok(_) => {}
            Err(()) => refused.push(Refused::Branch { branch: to_owned() }),
        }
    }
    if is_agent && !text.lines().any(is_tag) {
        refused.push(Refused::Tag);
    }
    refused
}

/// Whether the tag of the agent's commit names the model that was recorded for the session. With
/// no record nothing is asked (decision record 0007, point 4, stays open until every adapter
/// records its model); a message without a tag is refused by `refused`.
pub fn refused_for_model(text: &str, recorded: Option<&str>) -> Option<Refused> {
    let recorded = recorded?;
    let tagged: Vec<String> = text
        .lines()
        .filter(|line| is_tag(line))
        .map(|line| line.trim_end().to_owned())
        .collect();
    let names_it = |tag: &String| {
        tag.strip_prefix("AI-")
            .and_then(|name| name.split_once('-'))
            .is_some_and(|(_, model)| model == recorded)
    };
    (!tagged.is_empty() && !tagged.iter().any(names_it)).then(|| Refused::Model {
        recorded: recorded.to_owned(),
        tagged,
    })
}

/// `Some` when the name of the branch does not say what it belongs to.
pub fn unknown(branch: &str) -> Option<Refused> {
    let branch = branch.to_owned();
    id(&branch).is_err().then_some(Refused::Branch { branch })
}

/// The ID that a commit on `branch` carries; `Err` when the name fits no kind of branch.
fn id(branch: &str) -> Result<Option<String>, ()> {
    // Whether a permanent branch takes a commit at all is another rule.
    if BRANCHES.contains(&branch) || WITHOUT_ID.iter().any(|kind| branch.starts_with(kind)) {
        return Ok(None);
    }
    let (kind, name) = branch.split_once('/').ok_or(())?;
    let mut parts = name.split('-');
    let epic: EpicId = parts.next().and_then(|id| id.parse().ok()).ok_or(())?;
    match kind {
        "epic" | "hotfix" => Ok(Some(epic.to_string())),
        "feature" => {
            let task: TaskId = parts.next().and_then(|id| id.parse().ok()).ok_or(())?;
            Ok(Some(format!("{epic}-{task}")))
        }
        _ => Err(()),
    }
}

/// The first line that is neither empty nor a comment of git.
fn subject(text: &str) -> &str {
    let mut lines = text.lines().map(str::trim);
    lines
        .find(|line| !line.is_empty() && !line.starts_with('#'))
        .unwrap_or_default()
}

fn has_id(mut subject: &str, id: &str) -> bool {
    while let Some(rest) = FOLDED.iter().find_map(|word| subject.strip_prefix(word)) {
        subject = rest;
    }
    let rest = subject.strip_prefix(id);
    let rest = rest.and_then(|rest| rest.strip_prefix(": "));
    rest.is_some_and(|rest| !rest.trim().is_empty())
}

/// Whether a line is a tag such as `AI-Anthropic-claude-opus-5-5`, and nothing else.
pub fn is_tag(line: &str) -> bool {
    let name = line.trim_end().strip_prefix("AI-");
    let Some((vendor, model)) = name.and_then(|name| name.split_once('-')) else {
        return false;
    };
    let is_name = |text: &str, others: &[char]| {
        text.starts_with(|first: char| first.is_ascii_alphanumeric())
            && text
                .chars()
                .all(|char| char.is_ascii_alphanumeric() || others.contains(&char))
    };
    is_name(vendor, &['.', '_']) && is_name(model, &['.', '_', '-'])
}

#[cfg(test)]
mod tests {
    use super::*;

    const TASK: &str = "feature/E03-T02-card";

    fn by_developer(text: &str, branch: &str) -> Vec<Refused> {
        refused(text, Some(branch), false, false)
    }

    #[test]
    fn e03_t02_c1_the_id_that_fits_the_branch_is_demanded() {
        for (branch, id) in [
            (TASK, "E03-T02"),
            ("epic/E03-payment", "E03"),
            ("hotfix/E09-crash", "E09"),
        ] {
            let good = format!("{id}: Add a card");
            assert_eq!(by_developer(&good, branch), []);
            assert_eq!(by_developer(&format!("fixup! {good}"), branch), []);
            assert_eq!(
                by_developer(&format!("# a comment\n\n{good}\n"), branch),
                []
            );
            for bad in [
                "",
                "Add a card",
                "E04-T02: Add a card",
                &format!("{id}:"),
                &format!("{id}: \n\nAdd a card"),
                &format!("{id} Add a card"),
                &format!("Add a card\n\n{good}"),
            ] {
                let expected = Refused::Id {
                    branch: branch.to_owned(),
                    id: id.to_owned(),
                };
                assert_eq!(by_developer(bad, branch), [expected], "{bad:?}");
            }
        }
        // The ID of the epic is not enough for a task, and one of a task too much for an epic.
        assert_eq!(by_developer("E03: Add a card", TASK).len(), 1);
        assert_eq!(by_developer("E03-T02: Add", "epic/E03-payment").len(), 1);
    }

    #[test]
    fn e03_t02_c1_other_branches_and_merges_need_no_id() {
        for branch in ["docs/idea", "pages/news", "kit/x", "release/1.2.0", "main"] {
            assert_eq!(by_developer("Add a card", branch), []);
        }
        assert_eq!(refused("Merge", Some(TASK), true, false), []);
        assert_eq!(refused("Add a card", None, false, false), []);
    }

    #[test]
    fn e24_t03_c1_a_tag_that_does_not_end_in_the_recorded_model_is_refused() {
        let tagged = "E03-T02: Add a card\n\nAI-Vendor-model-a-1\n";
        let refused = refused_for_model(tagged, Some("model-b-2")).unwrap();
        let said = refused.to_string();
        assert!(said.contains("AI-Vendor-model-a-1"), "{said}");
        assert!(said.contains("model-b-2"), "{said}");
        assert_eq!(refused_for_model(tagged, Some("model-a-1")), None);
    }

    #[test]
    fn e24_t03_c3_without_a_record_or_a_tag_this_rule_asks_nothing() {
        let tagged = "E03-T02: Add a card\n\nAI-Vendor-model-a-1\n";
        assert_eq!(refused_for_model(tagged, None), None);
        assert_eq!(refused_for_model("E03-T02: Add a card", Some("x")), None);
    }

    #[test]
    fn a_branch_that_does_not_say_what_it_belongs_to_is_refused() {
        for branch in [
            "card",
            "main-menu",
            "fix/card",
            "epic/payment",
            "feature/E03-card",
            "feature/E3-T2-card",
        ] {
            let expected = Refused::Branch {
                branch: branch.to_owned(),
            };
            assert_eq!(by_developer("E03-T02: Add", branch), [expected], "{branch}");
        }
    }

    #[test]
    fn e03_t02_c2_the_agent_names_its_model_on_a_line_of_its_own() {
        let by_agent = |end: &str| {
            let text = format!("E03-T02: Add a card\n\n{end}\n");
            refused(&text, Some(TASK), false, true)
        };
        for tag in [
            "AI-Anthropic-claude-opus-5-5",
            "AI-OpenAI-gpt-6.1",
            "AI-Anthropic-claude-opus-5-5\nCo-Authored-By: Someone",
        ] {
            assert_eq!(by_agent(tag), [], "{tag}");
        }
        for wrong in [
            "",
            "AI-Anthropic",
            "AI-Anthropic-",
            "AI--claude",
            "AI-<vendor>-<model>",
            "by AI-Anthropic-claude-opus-5-5",
            "AI-Anthropic-claude opus",
            "# AI-Anthropic-claude-opus-5-5",
        ] {
            assert_eq!(by_agent(wrong), [Refused::Tag], "{wrong}");
        }
        // A merge needs no ID, but the tag.
        assert_eq!(refused("Merge", Some(TASK), true, true), [Refused::Tag]);
        assert_eq!(by_developer("E03-T02: Add a card", TASK), []);
    }
}
