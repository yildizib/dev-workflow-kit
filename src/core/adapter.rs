//! What an agent tool has to tell devflow (decision record 0009). The core knows the tools only
//! through this contract, so a tool that fills it is added without a change of a rule. No file,
//! no process: whatever reads the environment or writes a file is the business of the adapter.

use super::agent::{Decision, Event};
use crate::formats::json::Json;

/// What kind of tool a tool of the agent is, as its adapter sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Shell,
    Edit,
    /// A tool that starts another agent.
    SubAgent,
    /// A tool that only looks or organizes the work of the agent: devflow has no opinion.
    Harmless,
    /// A tool that the adapter does not know: it is asked.
    Unknown,
}

/// A file that is written by devflow or by the tool itself, and never by the hand of the agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Protected {
    /// From the root of the project, with `/` between the folders.
    pub path: &'static str,
    /// What the file is, for the message: `where the hooks of the agent are`.
    pub what: &'static str,
    /// Whether the file is also protected where a path leads into the project from any depth
    /// (an absolute path). A file that every project has at its root, such as a guide, is not.
    pub from_anywhere: bool,
}

/// Which session of the tool an event belongs to, and with which model it works.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Who {
    pub session: String,
    pub model: String,
}

/// A replacement of a text in a file by hand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replacement {
    pub from: String,
    pub to: String,
    /// Every place of the text, not only the first.
    pub all: bool,
}

/// How a tool changes a file by hand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// The file gets this content.
    Content(String),
    /// The places of the text are replaced, one after the other.
    Replacements(Vec<Replacement>),
    /// A file that devflow does not look into: its text stays as it is.
    Untouched,
}

impl Change {
    /// The text of the file after the change; `old` is the text now, `None` for a new file.
    pub fn apply(&self, old: Option<&str>) -> String {
        let old = old.unwrap_or_default();
        match self {
            Self::Content(text) => text.clone(),
            Self::Replacements(list) => list.iter().fold(old.to_owned(), |now, one| {
                match (one.from.is_empty(), one.all) {
                    (true, _) => now,
                    (false, true) => now.replace(&one.from, &one.to),
                    (false, false) => now.replacen(&one.from, &one.to, 1),
                }
            }),
            Self::Untouched => old.to_owned(),
        }
    }
}

/// What a tool of the agent asks to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// A command for the shell; `None` when the event holds none.
    Shell(Option<String>),
    /// A change of a file by hand: the path as the tool gives it (`None` when missing), and the
    /// change, or why it cannot be seen.
    Edit {
        path: Option<String>,
        change: Result<Change, &'static str>,
    },
    /// A change of several files in one step (a patch): each as in `Edit`.
    Edits(Vec<(Option<String>, Result<Change, &'static str>)>),
    SubAgent,
    /// A tool that only looks or organizes the work of the agent.
    Harmless,
    /// A tool that the adapter does not know, by its name.
    Other(String),
}

/// What an event of a tool says, in the words of devflow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Incoming {
    /// The folder in which the tool works, when the event names one.
    pub folder: Option<String>,
    pub who: Option<Who>,
    /// The tool that the event is about; `None` when it names none.
    pub request: Option<Request>,
    /// The agent wants to stop after it was told once not to.
    pub stopped_before: bool,
}

/// What an adapter gives to devflow.
pub trait Adapter {
    /// The name in `devflow setup <name>`.
    fn name(&self) -> &'static str;

    /// The name of the tool in a sentence.
    fn display_name(&self) -> &'static str;

    /// The events of the tool whose hook of devflow is missing or not as it should be, in the
    /// order of the file; `Err` when the file is not understood. `file` is `None` when the file
    /// is not there.
    fn missing_hooks(&self, file: Option<&str>) -> Result<Vec<&'static str>, String>;

    /// The events of the tool for which `add_hooks` writes a hook, in the order of the file.
    fn hook_events(&self) -> Vec<&'static str>;

    /// What is said of the version of the tool on this machine, under its label: `None` when
    /// the tool has no version rule. It asks the tool, so it takes a process.
    fn version_line(&self) -> Option<(&'static str, String)>;

    /// What the developer must know once the hooks are set up, when the tool does not run them
    /// at once (a review, a trust); `None` when there is nothing to add.
    fn hooks_note(&self) -> Option<&'static str> {
        None
    }
    /// Whether the tool can ask the developer. A tool that cannot has every ask turned into a block.
    fn can_ask(&self) -> bool;

    /// The variable of the environment that the tool sets, not empty, for every command that it
    /// starts. `None` for a tool that sets no mark: then only the terminal tells the agent from the
    /// developer (decision record 0007).
    fn mark(&self) -> Option<&'static str>;

    /// The variable of the environment that holds the session of the tool for the commands that
    /// it starts; the git hook finds the model recorded for that session with it. `None` for a
    /// tool that sets none, whose commits are then not compared with a model.
    fn session_variable(&self) -> Option<&'static str> {
        None
    }

    /// What a real session showed about the commands of a tool with no mark: that they do not
    /// come from an interactive terminal (decision record 0007). `None` when it was not shown.
    fn terminal_proof(&self) -> Option<&'static str> {
        None
    }

    /// The session and the model that the event of the tool names; `None` when it names none, or
    /// an empty one.
    fn who(&self, event: &Json) -> Option<Who>;

    /// What the text of an event of the tool says; `Err` says why it could not be read.
    fn read(&self, input: &str) -> Result<Incoming, String>;

    /// The answer of the tool's format to the question before a tool runs.
    fn decision_text(&self, decision: &Decision) -> String;

    /// The answer that adds text to what the agent knows, for the event.
    fn context_text(&self, event: Event, text: &str) -> String;

    /// The answer with which the agent is held back from stopping, with the reason.
    fn hold_back_text(&self, reason: &str) -> String;

    /// The kind of a tool of the agent, by the name that the tool gives it.
    fn kind_of(&self, tool: &str) -> Kind;

    /// The files that the hand of the agent never changes.
    fn protected_files(&self) -> &'static [Protected];

    /// The guide that the tool reads, from the root of the project, when it has one of its own.
    fn guide_file(&self) -> Option<&'static str>;

    /// The files of the tool that belong to one machine, so `.gitignore` names them: settings of
    /// one developer, logs, credentials.
    fn ignored_files(&self) -> &'static [&'static str];

    /// The file that holds the hooks of devflow, from the root of the project.
    fn hooks_file(&self) -> &'static str;

    /// The hooks file with the hooks of devflow as they should be; a second run gives the same
    /// text. `file` is the text now, `None` when the file is not there. What is not understood
    /// is refused and never overwritten.
    fn add_hooks(&self, file: Option<&str>) -> Result<String, String>;

    /// The hooks file without the hooks of devflow; whatever else it holds stays. An empty text
    /// means that nothing else is in the file, and the file is taken away.
    fn remove_hooks(&self, file: &str) -> Result<String, String>;
}

/// An ask for a tool that cannot ask is a block, with the reason, so nothing is let through
/// that the developer was meant to decide.
pub fn without_ask(decision: Decision, can_ask: bool) -> Decision {
    match decision {
        Decision::Ask(why) if !can_ask => Decision::Block(format!(
            "{why} (This tool cannot ask the developer, so the step does not happen; the developer \
             does it, or grants the right.)"
        )),
        other => other,
    }
}

/// Whether the mark of any adapter is on a command. `is_set` says whether a variable of the
/// environment is set and not empty.
pub fn is_marked(adapters: &[&dyn Adapter], is_set: &dyn Fn(&str) -> bool) -> bool {
    adapters
        .iter()
        .filter_map(|adapter| adapter.mark())
        .any(is_set)
}

/// Whether the developer is at the command. A command that the mark of a tool names is the
/// agent's; without a mark, only a terminal that somebody can type into says that the developer
/// is there. The steps that only the developer may run need this.
pub fn developer_is_here(is_marked: bool, has_terminal: bool) -> bool {
    !is_marked && has_terminal
}

/// The protected files of every adapter together, each once: the hooks of one tool cannot be
/// switched off from another.
pub fn protected_files(adapters: &[&dyn Adapter]) -> Vec<Protected> {
    let mut all: Vec<Protected> = Vec::new();
    for adapter in adapters {
        for file in adapter.protected_files() {
            if !all.contains(file) {
                all.push(*file);
            }
        }
    }
    all
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// An adapter for the tests: it fills the contract without being a tool.
    pub struct Stand {
        pub name: &'static str,
        pub can_ask: bool,
        pub mark: Option<&'static str>,
        pub files: &'static [Protected],
    }

    impl Adapter for Stand {
        fn name(&self) -> &'static str {
            self.name
        }
        fn can_ask(&self) -> bool {
            self.can_ask
        }
        fn display_name(&self) -> &'static str {
            self.name
        }
        fn missing_hooks(&self, _file: Option<&str>) -> Result<Vec<&'static str>, String> {
            Ok(vec!["Event"])
        }
        fn hook_events(&self) -> Vec<&'static str> {
            vec!["Event"]
        }
        fn version_line(&self) -> Option<(&'static str, String)> {
            None
        }
        fn mark(&self) -> Option<&'static str> {
            self.mark
        }
        fn who(&self, _event: &Json) -> Option<Who> {
            None
        }
        fn read(&self, _input: &str) -> Result<Incoming, String> {
            Err("the stand reads nothing".to_owned())
        }
        fn decision_text(&self, decision: &Decision) -> String {
            format!("{decision:?}")
        }
        fn context_text(&self, _event: Event, text: &str) -> String {
            text.to_owned()
        }
        fn hold_back_text(&self, reason: &str) -> String {
            reason.to_owned()
        }
        fn kind_of(&self, tool: &str) -> Kind {
            match tool {
                "run" => Kind::Shell,
                "write" => Kind::Edit,
                "spawn" => Kind::SubAgent,
                "look" => Kind::Harmless,
                _ => Kind::Unknown,
            }
        }
        fn protected_files(&self) -> &'static [Protected] {
            self.files
        }
        fn guide_file(&self) -> Option<&'static str> {
            None
        }
        fn ignored_files(&self) -> &'static [&'static str] {
            &[".stand/local.json"]
        }
        fn hooks_file(&self) -> &'static str {
            ".stand/hooks.json"
        }
        fn add_hooks(&self, file: Option<&str>) -> Result<String, String> {
            Ok(file.unwrap_or_default().to_owned())
        }
        fn remove_hooks(&self, file: &str) -> Result<String, String> {
            Ok(file.to_owned())
        }
    }

    const HOOKS_OF_A: Protected = Protected {
        path: ".a/hooks.json",
        what: "where the hooks of the agent are",
        from_anywhere: true,
    };
    const GUIDE_OF_A: Protected = Protected {
        path: "A.md",
        what: "part of the kit",
        from_anywhere: false,
    };
    const HOOKS_OF_B: Protected = Protected {
        path: ".b/hooks.json",
        what: "where the hooks of the agent are",
        from_anywhere: true,
    };
    static FILES_OF_A: [Protected; 2] = [HOOKS_OF_A, GUIDE_OF_A];
    static FILES_OF_B: [Protected; 2] = [HOOKS_OF_B, GUIDE_OF_A];

    pub fn stand(name: &'static str, can_ask: bool) -> Stand {
        let files: &'static [Protected] = if name == "b" {
            &FILES_OF_B
        } else {
            &FILES_OF_A
        };
        Stand {
            name,
            can_ask,
            mark: None,
            files,
        }
    }

    #[test]
    fn e16_t02_c1_the_contract_gives_what_the_core_needs_to_know_of_a_tool() {
        let tool = stand("a", true);
        assert_eq!(tool.name(), "a");
        assert!(tool.can_ask());
        assert_eq!(tool.kind_of("run"), Kind::Shell);
        assert_eq!(tool.kind_of("write"), Kind::Edit);
        assert_eq!(tool.kind_of("spawn"), Kind::SubAgent);
        assert_eq!(tool.kind_of("look"), Kind::Harmless);
        assert_eq!(tool.kind_of("something"), Kind::Unknown);
        assert_eq!(tool.protected_files(), &FILES_OF_A);
        assert_eq!(tool.guide_file(), None);
        assert_eq!(tool.hooks_file(), ".stand/hooks.json");
        assert_eq!(tool.add_hooks(Some("x")), Ok("x".to_owned()));
        assert_eq!(tool.remove_hooks("x"), Ok("x".to_owned()));
    }

    #[test]
    fn e16_t02_c3_an_ask_is_a_block_with_the_reason_when_the_tool_cannot_ask() {
        let tool = stand("a", false);
        let asked = Decision::Ask("the rights could not be read".to_owned());
        let Decision::Block(why) = without_ask(asked, tool.can_ask()) else {
            unreachable!("an ask of a tool that cannot ask is a block");
        };
        assert!(why.starts_with("the rights could not be read"), "{why}");
        assert!(why.contains("cannot ask"), "{why}");
    }

    #[test]
    fn e16_t02_c3_a_tool_that_can_ask_keeps_its_ask_and_the_other_answers_stay() {
        let asked = Decision::Ask("why".to_owned());
        assert_eq!(without_ask(asked.clone(), true), asked);
        for kept in [Decision::Allow, Decision::Block("no".to_owned())] {
            assert_eq!(without_ask(kept.clone(), false), kept);
        }
    }

    #[test]
    fn e16_t02_c4_the_protected_files_are_the_union_of_every_adapter_each_once() {
        let (a, b) = (stand("a", true), stand("b", true));
        let all = protected_files(&[&a, &b]);
        let paths: Vec<&str> = all.iter().map(|file| file.path).collect();
        assert_eq!(paths, [".a/hooks.json", "A.md", ".b/hooks.json"]);
    }

    #[test]
    fn e16_t02_c4_one_tool_cannot_switch_off_the_hooks_of_another() {
        let (a, b) = (stand("a", true), stand("b", true));
        let only_b = protected_files(&[&b]);
        assert!(!only_b.iter().any(|file| file.path == ".a/hooks.json"));
        let both = protected_files(&[&a, &b]);
        assert!(both.iter().any(|file| file.path == ".a/hooks.json"));
        assert!(both.iter().any(|file| file.path == ".b/hooks.json"));
    }

    fn marked_stand(name: &'static str, mark: Option<&'static str>) -> Stand {
        Stand {
            mark,
            ..stand(name, true)
        }
    }

    #[test]
    fn e16_t03_c2_a_command_is_the_agents_when_the_mark_of_any_adapter_is_on_it() {
        let (a, b) = (
            marked_stand("a", Some("A_CHILD")),
            marked_stand("b", Some("B_CHILD")),
        );
        let on = |name: &'static str| move |variable: &str| variable == name;
        assert!(is_marked(&[&a, &b], &on("A_CHILD")));
        assert!(is_marked(&[&a, &b], &on("B_CHILD")));
        assert!(!is_marked(&[&a, &b], &on("SOMETHING_ELSE")));
        assert!(!is_marked(&[], &on("A_CHILD")));
    }

    #[test]
    fn e16_t03_c3_a_tool_without_a_mark_leaves_only_the_terminal_to_tell_the_agent() {
        let silent = marked_stand("silent", None);
        let marked = is_marked(&[&silent], &|_| true);
        assert!(!marked, "an adapter without a mark marks nothing");
        // Somebody at a terminal is the developer; no terminal, no developer.
        assert!(developer_is_here(marked, true));
        assert!(!developer_is_here(marked, false));
    }

    #[test]
    fn e16_t03_c3_the_mark_of_a_tool_refuses_the_steps_of_the_developer_also_at_a_terminal() {
        assert!(!developer_is_here(true, true));
        assert!(!developer_is_here(true, false));
    }

    #[test]
    fn e16_t03_c1_decision_record_0007_is_written_for_any_tool() {
        let record = include_str!("../../docs/architecture/adr/0007-mark-of-the-agent.md");
        for word in [
            "what an adapter must give",
            "terminal only",
            "no mark",
            "union",
            "model",
            "Why not",
        ] {
            assert!(record.contains(word), "the record does not say '{word}'");
        }
    }

    #[test]
    fn e17_t04_c4_a_tool_has_no_proof_of_its_terminal_until_a_real_session_gave_one() {
        assert_eq!(marked_stand("tool", None).terminal_proof(), None);
    }
}
