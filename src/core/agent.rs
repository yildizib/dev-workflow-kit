//! What an agent tool wants to do, and what devflow answers, in one format that names no tool
//! (decision record 0009). An adapter turns the words of its tool into these types and turns the
//! decision back. The format is internal for now: no promise of versions or of compatibility.

/// What happened in the tool of the agent. `devflow hook <name>` stands for one of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    SessionStart,
    SessionEnd,
    /// Before a tool of the agent runs: the only event that decides.
    BeforeTool,
    /// After a tool of the agent has run.
    AfterTool,
    /// The agent wants to stop.
    Stop,
}

impl Event {
    /// The event that `devflow hook <name>` answers; `None` for the hooks of git.
    pub fn of_hook(name: &str) -> Option<Self> {
        match name {
            "session-start" => Some(Self::SessionStart),
            "session-end" => Some(Self::SessionEnd),
            "pre-tool-use" => Some(Self::BeforeTool),
            "post-tool-use" => Some(Self::AfterTool),
            "stop" => Some(Self::Stop),
            _ => None,
        }
    }
}

/// A command for the shell, as a whole line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shell<'a> {
    pub command: &'a str,
}

/// A change of one file by hand: the file and the content it would have afterwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edit<'a> {
    /// From the root of the project, with `/` between the folders, and without `.` or `..`.
    pub file: &'a str,
    pub new_content: &'a str,
}

/// The kind of tool that the agent wants to use. Nothing else of a tool is known to the core.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool<'a> {
    Shell(Shell<'a>),
    Edit(Edit<'a>),
    /// A tool that starts another agent.
    SubAgent,
    /// A tool that devflow has no rule for, with its name for the message.
    Other(&'a str),
}

/// What the hook answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Allow,
    /// The developer decides; the text says why and how.
    Ask(String),
    /// The step does not happen; the text says why and what comes next.
    Block(String),
}

/// The answer for a tool that is neither a shell nor an edit: another agent is blocked, because
/// one agent works here, and a tool without a rule is asked. `None` for the kinds that other
/// functions decide.
pub fn decide_without_shell_or_edit(tool: &Tool<'_>) -> Option<Decision> {
    match tool {
        Tool::SubAgent => Some(Decision::Block(
            "one agent works here: sub-agents and parallel agents are not used. Do the work \
             yourself, one step after the other."
                .to_owned(),
        )),
        Tool::Other(name) => Some(Decision::Ask(format!(
            "the tool '{name}' is not known to devflow, so it is asked."
        ))),
        Tool::Shell(_) | Tool::Edit(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e16_t01_c1_the_hooks_of_an_agent_are_the_five_events() {
        let events = [
            ("session-start", Event::SessionStart),
            ("session-end", Event::SessionEnd),
            ("pre-tool-use", Event::BeforeTool),
            ("post-tool-use", Event::AfterTool),
            ("stop", Event::Stop),
        ];
        for (name, event) in events {
            assert_eq!(Event::of_hook(name), Some(event));
        }
    }

    #[test]
    fn e16_t01_c1_a_hook_of_git_is_no_event_of_an_agent() {
        for name in ["pre-commit", "commit-msg", "pre-push", "", "PreToolUse"] {
            assert_eq!(Event::of_hook(name), None, "{name}");
        }
    }

    #[test]
    fn e16_t01_c1_a_shell_and_an_edit_carry_only_the_command_or_the_file_and_its_content() {
        let shell = Tool::Shell(Shell { command: "ls" });
        let edit = Tool::Edit(Edit {
            file: "src/main.rs",
            new_content: "fn main() {}\n",
        });
        assert_eq!(decide_without_shell_or_edit(&shell), None);
        assert_eq!(decide_without_shell_or_edit(&edit), None);
    }

    #[test]
    fn e16_t01_c1_another_agent_is_blocked_with_its_reason() {
        let Some(Decision::Block(why)) = decide_without_shell_or_edit(&Tool::SubAgent) else {
            unreachable!("a sub-agent is blocked");
        };
        assert!(why.contains("one agent works here"), "{why}");
    }

    #[test]
    fn e16_t01_c1_a_tool_without_a_rule_is_asked_by_its_name() {
        let Some(Decision::Ask(why)) = decide_without_shell_or_edit(&Tool::Other("Mystery")) else {
            unreachable!("an unknown tool is asked");
        };
        assert!(why.contains("'Mystery'"), "{why}");
    }

    #[test]
    fn e16_t01_c3_a_decision_record_names_the_format_and_says_that_it_is_internal() {
        let record = include_str!("../../docs/architecture/adr/0009-neutral-agent-format.md");
        for name in [
            "Event", "Tool", "Shell", "Edit", "SubAgent", "Other", "Decision", "Block",
        ] {
            assert!(record.contains(name), "the record does not name {name}");
        }
        assert!(record.contains("internal for now"));
        assert!(record.contains("no promise of versions"));
    }
}
