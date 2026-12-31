//! The command line: finds the command, runs it and gives the exit code.

mod agents;
mod approvals;
mod brainstorm;
mod documents;
mod epic;
mod fix;
mod handover;
mod hook;
mod hooks;
mod init;
mod plan;
mod product;
mod release;
mod rights;
mod secrets;
mod session;
mod setup;
mod show;
mod status;
mod sync;
mod task;
mod update;

use std::ffi::OsString;
use std::fmt::Display;
use std::io::{self, Write};
use std::process::ExitCode;

use crate::adapters::forges;
use crate::adapters::terminal;
use crate::core::agent::Event;
use crate::core::message::is_tag;
use crate::core::secrets::review::Reading;
use crate::core::tasks::read_id;
use crate::formats::brainstorm::End;
use documents::DocumentError;
use secrets::SecretsError;

const HELP_TEMPLATE: &str = "\
devflow: a workflow tool for solo developers who build with an AI agent

Usage: devflow <command>

Commands:
  help          Show this text
  init          Set devflow up in this project (--agent <tool> for each agent tool,\n                --tracker <host> for issues and pull requests)
  update        Bring the installed devflow to the newest release
  migrate kit   Renew the kit of a project that has devflow, on a branch of its own
  migrate all   Show what it would take to bring a project under way into devflow;\n                --apply does it, after a yes
  product start Write docs/product.md with a question for every part
  product check [--approved]
                Show what is missing in it, or record that the developer approved it
  brainstorm new <topic>
                Write the file of a topic that has to be thought through
  brainstorm list
                Show the open and the closed topics
  brainstorm close <topic> planned <epic IDs>
  brainstorm close <topic> dropped <reason>
                Write down how a topic ended
  plan new      Write the first plan; the product must be approved
  plan check [--approved]
                Look for mistakes in the plan and its documents, or record that the
                developer approved it
  plan show     Show the releases with their epics, status and dependencies
  plan change [--approved <reason>]
                Show what differs from the approved plan, or record that the developer
                approved it
  epic start <ID>
                Open an epic: its branch and the files for its tasks
  epic start --approved [AI-<vendor>-<model>]
                Commit the plan of the epic, which the developer approved
  epic check    Look for mistakes in the documents of the open epic
  epic update [--cancel <task ID>] [--approved <reason>]
                Show what differs from the approved tasks, or record that the developer
                approved it
  task start <ID>
                Open a task: its branch, with its criteria locked
  task block <reason>
                Write down what the task of this branch waits for
  task unblock  Go on with it
  task verify   Run the checks of the task and write the proof of its criteria
  epic review   Show what a review of the epic has to read
  epic review clean
  epic review finding open|fixed|debt <what>
                Write the review of the epic into its review proof
  epic cancel [--approved <reason>]
                Show what the open epic made, or record that the developer cancelled it
  epic close    Merge the accepted epic into develop, close its issue and delete its branch
  epic accept   The developer accepts the verified epic (in a terminal of their own)
  epic verify   Run the checks on a frozen copy of the epic and write the proof of the epic
  task review   Show what a review of the task has to read
  task review clean
  task review finding open|fixed|debt <what>
                Write the review into the proof
  task finish   Check the task once more and merge it into the branch of its epic
  task clean    List and delete what the finished tasks left: their branches and the
                temporary files
  task next     Name the task that comes next
  session start Show where the work stopped, compare it with the real state, and name the next step
  session stop [<note>]
                Write docs/session.md; the agent adds a note of what no script knows
  fix start <topic> [--release <version>]
                Open a fix epic on hotfix/E<ID>-<topic>: a hotfix from main, or with --release the
                failures of a full QA from release/<version>
  fix verify
                Run the checks of a task and the tests of every criterion on the fix branch
  fix ship [<version>]
                Ship a verified hotfix: its full QA, a pull request into main, the tag and the release
  fix finish
                Take a shipped hotfix back into develop, and delete its branch
  release check [<version>]
                Say which epics keep a release from starting, and show its must-have list
  release start <version> [AI-<vendor>-<model>]
                Cut release/<version> from develop when the release is ready
  release verify
                Run the full QA on the release branch, with the secret scan over its whole history
  release package <version>
                Build the compiled files of a release from its tag, with a checksum file for each
  release ship  Merge the verified release into main, tag it and publish it (the developer, in a terminal of their own)
  release finish
                Merge the shipped release back into develop by a pull request and delete its branch
  rights show   Show what the agent may do without asking, and what no right opens
  rights grant|revoke <group>[:<right>]
                Let the agent do a kind of step without asking; only the developer can
  sync status   Say whether the host is connected, what waits and where the plan and the host differ
  sync push [AI-<vendor>-<model>]
                Carry what waits to the host and write the numbers back
  setup <agent> [--remove]
                Write the hooks of devflow for an agent tool ({agents}), or take only them out
  setup check   Check the files of devflow and run every check command once
  status        Show the branch, the releases, the epics and the open tasks
  secrets scan  Search the staged content for passwords, tokens and private data
  secrets review
                Show the staged changes to read them, and record the result
  secrets allow <finding> <reason>
                Release a false alarm; only the developer can
  hook <name>   Check a commit or a push, or answer an event of the agent's tool; the hooks call it
  --version     Show the version
";

/// How a command ended, as the caller of the program sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Passed,
    /// A gate found something that is not in order.
    Refused,
    /// Wrong use, or an error of devflow itself.
    Error,
}

impl From<Exit> for ExitCode {
    fn from(exit: Exit) -> Self {
        match exit {
            Exit::Passed => Self::SUCCESS,
            Exit::Refused => Self::from(1),
            Exit::Error => Self::from(2),
        }
    }
}

/// Runs the command in `args` as the project wants it: with the devflow of the project.
pub fn start(args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    // These two are about the program that was called, and work also when the copy does not.
    let about_itself = args.first().is_none_or(|command| {
        [
            "help",
            "--help",
            "-h",
            "--version",
            "-V",
            "update",
            "migrate",
        ]
        .contains(&&*command.to_string_lossy())
    });
    let is_off = std::env::var_os(handover::SWITCH).is_some_and(|value| value == "off");
    if !about_itself && !is_off {
        let handed_over = match std::env::current_dir() {
            Ok(dir) => handover::run(&dir, args, err),
            // The command itself reports this.
            Err(_) => Ok(()),
        };
        if let Err(error) = handed_over {
            return failed(err, &error).unwrap_or(Exit::Error);
        }
    }
    run(args, out, err)
}

/// Runs the command in `args` (without the program name).
pub fn run(args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let words: Vec<String> = args
        .iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let mark = match approvals::enter(&words) {
        Ok(mark) => mark,
        Err(why) => {
            let _ = writeln!(err, "devflow: {why}");
            return Exit::Refused;
        }
    };
    // Output that cannot be written is an error: a result nobody saw is not a pass.
    let exit = dispatch(args, out, err).unwrap_or(Exit::Error);
    if exit == Exit::Passed {
        mark.used_up();
    }
    exit
}

/// The names of the agent tools that devflow knows, joined.
fn agents_text(between: &str) -> String {
    crate::adapters::agents::names().join(between)
}

/// The text of `devflow help`: the names of the agent tools come from the registry.
fn help_text() -> String {
    HELP_TEMPLATE.replace("{agents}", &agents_text(", "))
}

fn dispatch(args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit> {
    let Some((command, rest)) = args.split_first() else {
        return wrong_use(err, "no command given");
    };
    let mut command = command.to_string_lossy().into_owned();
    let mut rest = rest;
    let setup_words = format!("check or {}", agents_text(" or "));
    let seconds = match command.as_str() {
        "setup" => setup_words.as_str(),
        "epic" => "start, check, update, review, verify, accept, close or cancel",
        "task" => "start, block, unblock, verify, review, finish, clean or next",
        "plan" => "new, check, show or change",
        "product" => "start or check",
        "brainstorm" => "new, list or close",
        "secrets" => "scan, review or allow",
        "hook" => {
            "pre-commit, commit-msg, pre-push, pre-tool-use, post-tool-use, stop, session-start or session-end"
        }
        "sync" => "status or push",
        "release" => "check, start, verify, package, ship or finish",
        "fix" => "start, verify, ship or finish",
        "migrate" => "kit or all",
        "rights" => "show, grant or revoke",
        "session" => "start or stop",
        _ => "",
    };
    if !seconds.is_empty() {
        let Some((step, after)) = rest.split_first() else {
            return wrong_use(err, &format!("'{command}' needs a second word: {seconds}"));
        };
        command = format!("{command} {}", step.to_string_lossy());
        rest = after;
    }
    // `setup <agent>` is one command for every adapter of the registry.
    let mut agent_name = String::new();
    if let Some(name) = command.strip_prefix("setup ")
        && name != "check"
    {
        match crate::adapters::agents::find(name) {
            Ok(_) => {
                agent_name = name.to_owned();
                command = "setup agent".to_owned();
            }
            Err(why) => {
                return wrong_use(
                    err,
                    &format!("unknown command '{command}'. {}", why.trim_end_matches('.')),
                );
            }
        }
    }
    let known = matches!(
        command.as_str(),
        "help"
            | "--help"
            | "-h"
            | "--version"
            | "-V"
            | "init"
            | "update"
            | "migrate kit"
            | "migrate all"
            | "setup check"
            | "setup agent"
            | "product start"
            | "product check"
            | "brainstorm new"
            | "brainstorm list"
            | "brainstorm close"
            | "plan new"
            | "plan check"
            | "plan show"
            | "plan change"
            | "epic start"
            | "fix start"
            | "fix verify"
            | "fix ship"
            | "fix finish"
            | "epic check"
            | "epic update"
            | "epic review"
            | "epic verify"
            | "epic accept"
            | "epic close"
            | "epic cancel"
            | "task start"
            | "task block"
            | "task unblock"
            | "task verify"
            | "task review"
            | "task finish"
            | "task clean"
            | "task next"
            | "sync status"
            | "sync push"
            | "session start"
            | "session stop"
            | "release check"
            | "release start"
            | "release verify"
            | "release package"
            | "release ship"
            | "release finish"
            | "rights show"
            | "rights grant"
            | "rights revoke"
            | "status"
            | "secrets scan"
            | "secrets review"
            | "secrets allow"
            | "hook pre-commit"
            | "hook commit-msg"
            | "hook pre-push"
            | "hook pre-tool-use"
            | "hook post-tool-use"
            | "hook stop"
            | "hook session-start"
            | "hook session-end"
    );
    if !known {
        return wrong_use(err, &format!("unknown command '{command}'"));
    }
    let takes = match command.as_str() {
        // git names the file with the message.
        "hook commit-msg" | "hook pre-tool-use" | "hook post-tool-use" | "hook stop"
        | "hook session-start" | "hook session-end" | "brainstorm new" | "task start"
        | "sync push" | "rights grant" | "rights revoke" | "setup agent" => 1,
        "epic start" => 2,
        "fix start" => 3,
        "fix verify" => 0,
        "fix ship" => 1,
        "fix finish" => 0,
        "release check" => 1,
        "release start" => 2,
        "release verify" => 0,
        "release package" => 1,
        "release ship" => 0,
        "release finish" => 0,
        "migrate all" => 1,
        // The IDs or the reason, in as many words as it takes.
        "init" | "brainstorm close" | "plan change" | "epic update" | "epic review"
        | "epic cancel" | "task block" | "task review" | "session stop" => usize::MAX,
        "product check" | "plan check" if rest.first().is_some_and(|word| word == "--approved") => {
            1
        }
        "secrets review" => 3,
        // The remote, by its name and its address.
        "secrets allow" | "hook pre-push" => 2,
        _ => 0,
    };
    if let Some(extra) = rest.get(takes) {
        let extra = extra.to_string_lossy();
        return wrong_use(
            err,
            &format!("'{command}' takes no such argument: '{extra}'"),
        );
    }
    let text = match command.as_str() {
        "product start" => match product::start(&std::env::current_dir()?, out) {
            Ok(exit) => return Ok(exit),
            Err(error) => return failed(err, &error),
        },
        "product check" => {
            let is_approved = !rest.is_empty();
            match product::check(&std::env::current_dir()?, is_approved, out) {
                Ok(exit) => return Ok(exit),
                Err(error) => return failed(err, &error),
            }
        }
        "plan check" => {
            let is_approved = !rest.is_empty();
            match plan::check(&std::env::current_dir()?, is_approved, out) {
                Ok(exit) => return Ok(exit),
                Err(error) => return failed(err, &error),
            }
        }
        "plan new" | "plan show" | "plan change" => {
            let dir = std::env::current_dir()?;
            let words: Vec<_> = rest.iter().map(|word| word.to_string_lossy()).collect();
            let result = match command.as_str() {
                "plan new" => plan::new(&dir),
                "plan change" if words.is_empty() => plan::change(&dir, None),
                "plan change" => {
                    // One line, also when the reason has more.
                    let reason = words[1..].join(" ");
                    let reason = reason.split_whitespace().collect::<Vec<_>>().join(" ");
                    let has_reason = reason.contains(|c: char| c.is_alphanumeric());
                    if words[0] != "--approved" || !has_reason {
                        let message = "it is `devflow plan change`, and after the approval `devflow \
                                       plan change --approved <reason>`";
                        return wrong_use(err, message);
                    }
                    plan::change(&dir, Some(&reason))
                }
                _ => plan::show(&dir),
            };
            match result {
                Ok(Ok(text)) => text,
                Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
                Err(error) => return failed(err, &error),
            }
        }
        "release check" => {
            let version = rest.first().map(|word| word.to_string_lossy().into_owned());
            match release::check(&std::env::current_dir()?, version.as_deref(), out) {
                Ok(exit) => return Ok(exit),
                Err(error) => return failed(err, &error),
            }
        }
        "release start" => {
            let Some(version) = rest.first().map(|word| word.to_string_lossy().into_owned()) else {
                return wrong_use(err, "it is `devflow release start <version>`, as 1.2.0");
            };
            let tag = rest.get(1).map(|word| word.to_string_lossy().into_owned());
            if tag.as_deref().is_some_and(|tag| !is_tag(tag)) {
                return wrong_use(
                    err,
                    "the second word is the tag of the model: AI-<vendor>-<model>",
                );
            }
            match release::start(&std::env::current_dir()?, &version, tag.as_deref()) {
                Ok(Ok(text)) => text,
                Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
                Err(error) => return failed(err, &error),
            }
        }
        "release finish" => match release::back(&std::env::current_dir()?, out) {
            Ok(Ok(exit)) => return Ok(exit),
            Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
            Err(error) => return failed(err, &error),
        },
        "release ship" => match release::ship(&std::env::current_dir()?, out) {
            Ok(Ok(exit)) => return Ok(exit),
            Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
            Err(error) => return failed(err, &error),
        },
        "release package" => {
            let Some(version) = rest.first().map(|word| word.to_string_lossy().into_owned()) else {
                return wrong_use(err, "it is `devflow release package <version>`, as 1.2.0");
            };
            match release::package(&std::env::current_dir()?, &version, out) {
                Ok(Ok(exit)) => return Ok(exit),
                Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
                Err(error) => return failed(err, &error),
            }
        }
        "release verify" => match release::verify(&std::env::current_dir()?, out) {
            Ok(Ok(exit)) => return Ok(exit),
            Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
            Err(error) => return failed(err, &error),
        },
        "epic check" => match epic::check(&std::env::current_dir()?, out) {
            Ok(exit) => return Ok(exit),
            Err(error) => return failed(err, &error),
        },
        "epic update" => {
            let dir = std::env::current_dir()?;
            let words: Vec<_> = rest.iter().map(|word| word.to_string_lossy()).collect();
            // One line, also when the reason has more.
            let words = words.join(" ");
            let words: Vec<&str> = words.split_whitespace().collect();
            let (cancel, words) = match &words[..] {
                ["--cancel", id, rest @ ..] => match read_id(id) {
                    Ok(id) => (Some(id), rest),
                    Err(message) => return wrong_use(err, &message),
                },
                words => (None, words),
            };
            let reason = match words {
                [] => None,
                ["--approved", reason @ ..]
                    if reason
                        .iter()
                        .any(|word| word.contains(char::is_alphanumeric)) =>
                {
                    Some(reason.join(" "))
                }
                _ => {
                    let message = "it is `devflow epic update`, with `--cancel <task ID>` to \
                                   cancel a task, and after the approval with `--approved \
                                   <reason>`";
                    return wrong_use(err, message);
                }
            };
            match epic::update(&dir, cancel, reason.as_deref()) {
                Ok(Ok(text)) => text,
                Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
                Err(error) => return failed(err, &error),
            }
        }
        "fix start" => {
            let words: Vec<String> = rest
                .iter()
                .map(|w| w.to_string_lossy().into_owned())
                .collect();
            let (topic, release) = match words.as_slice() {
                [topic] => (topic, None),
                [topic, flag, version] if flag == "--release" => (topic, Some(version.as_str())),
                _ => {
                    return wrong_use(
                        err,
                        "it is `devflow fix start <topic>` or `devflow fix start <topic> --release <version>`",
                    );
                }
            };
            match fix::start(&std::env::current_dir()?, topic, release) {
                Ok(Ok(text)) => text,
                Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
                Err(error) => return failed(err, &error),
            }
        }
        "epic start" => {
            let dir = std::env::current_dir()?;
            let words: Vec<_> = rest.iter().map(|word| word.to_string_lossy()).collect();
            let result = match words.iter().map(|word| &**word).collect::<Vec<_>>()[..] {
                ["--approved"] => epic::approve(&dir, None),
                ["--approved", tag] if is_tag(tag) => epic::approve(&dir, Some(tag)),
                [id] if id != "--approved" => match id.parse() {
                    Ok(id) => epic::start(&dir, id),
                    Err(message) => return wrong_use(err, &message),
                },
                _ => {
                    let message = "it is `devflow epic start <ID>`, and after the approval \
                                   `devflow epic start --approved [AI-<vendor>-<model>]`";
                    return wrong_use(err, message);
                }
            };
            match result {
                Ok(Ok(text)) => text,
                Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
                Err(error) => return failed(err, &error),
            }
        }
        "task start" | "task block" | "task unblock" | "task finish" | "task clean"
        | "task next" => {
            let dir = std::env::current_dir()?;
            let words: Vec<_> = rest.iter().map(|word| word.to_string_lossy()).collect();
            // One line, also when the reason has more.
            let words = words.join(" ");
            let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
            let result = match command.as_str() {
                "task start" => match read_id(&words) {
                    Ok((epic, task)) => task::start(&dir, epic, task),
                    Err(message) => return wrong_use(err, &message),
                },
                "task block" if !words.contains(|c: char| c.is_alphanumeric()) => {
                    return wrong_use(err, "it is `devflow task block <reason>`");
                }
                "task block" => task::block(&dir, &words),
                "task finish" => task::finish(&dir),
                "task clean" => task::clean(&dir, out),
                "task next" => task::next(&dir),
                _ => task::unblock(&dir),
            };
            match result {
                Ok(Ok(text)) => text,
                Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
                Err(error) => return failed(err, &error),
            }
        }
        "setup agent" => {
            let remove = match rest.first().map(|word| word.to_string_lossy().into_owned()) {
                None => false,
                Some(word) if word == "--remove" => true,
                Some(word) => {
                    return wrong_use(
                        err,
                        &format!("'setup {agent_name}' takes `--remove` or nothing, not '{word}'"),
                    );
                }
            };
            match agents::install(&std::env::current_dir()?, &agent_name, remove) {
                Ok(Ok(text)) => text,
                Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
                Err(error) => return failed(err, &error),
            }
        }
        "session start" | "session stop" => {
            let dir = std::env::current_dir()?;
            // The notes of the agent: one line, whatever the words are.
            let words: Vec<_> = rest.iter().map(|word| word.to_string_lossy()).collect();
            let note = words
                .join(" ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            let result = match command.as_str() {
                "session start" => session::start(&dir),
                _ => session::stop(&dir, &note),
            };
            match result {
                Ok(Ok(text)) => text,
                Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
                Err(error) => return failed(err, &error),
            }
        }
        "rights show" | "rights grant" | "rights revoke" => {
            let dir = std::env::current_dir()?;
            let word = rest.first().map(|word| word.to_string_lossy().into_owned());
            let result = match (command.as_str(), word) {
                ("rights show", _) => rights::show(&dir),
                (_, None) => {
                    return wrong_use(
                        err,
                        &format!("it is `devflow {command} <group>` or `<group>:<right>`"),
                    );
                }
                (_, Some(word)) => rights::change(&dir, command == "rights grant", &word),
            };
            match result {
                Ok(Ok(text)) => text,
                Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
                Err(error) => return failed(err, &error),
            }
        }
        "sync push" => {
            let tag = rest.first().map(|word| word.to_string_lossy().into_owned());
            match sync::push(&std::env::current_dir()?, tag.as_deref()) {
                Ok(Ok(text)) => text,
                Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
                Err(error) => return failed(err, &error),
            }
        }
        "sync status" => match sync::status(&std::env::current_dir()?) {
            Ok(Ok(text)) => text,
            Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
            Err(error) => return failed(err, &error),
        },
        "epic review" => {
            let dir = std::env::current_dir()?;
            let words: Vec<_> = rest.iter().map(|word| word.to_string_lossy()).collect();
            let words = words.join(" ");
            let words: Vec<&str> = words.split_whitespace().collect();
            let result = match &words[..] {
                [] => epic::show_review(&dir),
                ["clean"] => epic::record_review(&dir, epic::Reading::Clean),
                ["finding", state, what @ ..] if !what.is_empty() => match state.parse() {
                    Ok(state) => {
                        let what = what.join(" ");
                        epic::record_review(&dir, epic::Reading::Finding(state, &what))
                    }
                    Err(message) => return wrong_use(err, &message),
                },
                _ => {
                    let message = "it is `devflow epic review`, then `devflow epic review clean` \
                                   or `devflow epic review finding open|fixed|debt <what>`";
                    return wrong_use(err, message);
                }
            };
            match result {
                Ok(Ok(text)) => text,
                Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
                Err(error) => return failed(err, &error),
            }
        }
        "task review" => {
            let dir = std::env::current_dir()?;
            let words: Vec<_> = rest.iter().map(|word| word.to_string_lossy()).collect();
            let words = words.join(" ");
            let words: Vec<&str> = words.split_whitespace().collect();
            let result = match &words[..] {
                [] => task::show_review(&dir),
                ["clean"] => task::record_review(&dir, task::Reading::Clean),
                ["finding", state, what @ ..] if !what.is_empty() => match state.parse() {
                    Ok(state) => {
                        let what = what.join(" ");
                        task::record_review(&dir, task::Reading::Finding(state, &what))
                    }
                    Err(message) => return wrong_use(err, &message),
                },
                _ => {
                    let message = "it is `devflow task review`, then `devflow task review clean` \
                                   or `devflow task review finding open|fixed|debt <what>`";
                    return wrong_use(err, message);
                }
            };
            match result {
                Ok(Ok(text)) => text,
                Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
                Err(error) => return failed(err, &error),
            }
        }
        "epic cancel" => {
            let dir = std::env::current_dir()?;
            let words: Vec<_> = rest.iter().map(|word| word.to_string_lossy()).collect();
            let words = words.join(" ");
            let words: Vec<&str> = words.split_whitespace().collect();
            let result = match &words[..] {
                [] => epic::cancel(&dir, None),
                ["--approved", reason @ ..]
                    if reason
                        .iter()
                        .any(|word| word.contains(char::is_alphanumeric)) =>
                {
                    epic::cancel(&dir, Some(&reason.join(" ")))
                }
                _ => {
                    let message = "it is `devflow epic cancel`, and after the approval \
                                   `devflow epic cancel --approved <reason>`";
                    return wrong_use(err, message);
                }
            };
            match result {
                Ok(Ok(text)) => text,
                Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
                Err(error) => return failed(err, &error),
            }
        }
        "epic close" => match epic::close(&std::env::current_dir()?) {
            Ok(Ok(text)) => text,
            Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
            Err(error) => return failed(err, &error),
        },
        "epic accept" => match epic::accept(&std::env::current_dir()?) {
            Ok(Ok(text)) => text,
            Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
            Err(error) => return failed(err, &error),
        },
        "epic verify" => match epic::verify(&std::env::current_dir()?, out) {
            Ok(Ok(exit)) => return Ok(exit),
            Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
            Err(error) => return failed(err, &error),
        },
        "fix finish" => match fix::finish(&std::env::current_dir()?, out) {
            Ok(Ok(exit)) => return Ok(exit),
            Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
            Err(error) => return failed(err, &error),
        },
        "fix ship" => {
            let version = rest.first().map(|word| word.to_string_lossy().into_owned());
            match fix::ship(&std::env::current_dir()?, version.as_deref(), out) {
                Ok(Ok(exit)) => return Ok(exit),
                Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
                Err(error) => return failed(err, &error),
            }
        }
        "fix verify" => match epic::verify_fix(&std::env::current_dir()?, out) {
            Ok(Ok(exit)) => return Ok(exit),
            Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
            Err(error) => return failed(err, &error),
        },
        "task verify" => match task::verify(&std::env::current_dir()?, out) {
            Ok(Ok(exit)) => return Ok(exit),
            Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
            Err(error) => return failed(err, &error),
        },
        "setup check" => match setup::check(&std::env::current_dir()?, out) {
            Ok(exit) => return Ok(exit),
            Err(error) => return failed(err, &error),
        },
        _ if command.starts_with("brainstorm ") => {
            let Some(result) = about_a_topic(&command, rest)? else {
                return wrong_use(
                    err,
                    "it is `devflow brainstorm new <topic>`, `devflow brainstorm list`, and \
                     `devflow brainstorm close <topic> planned <epic IDs>` or \
                     `... <topic> dropped <reason>`",
                );
            };
            match result {
                Ok(Ok(text)) => text,
                Ok(Err(reason)) => return hooked::<DocumentError>(Ok(vec![reason]), err),
                Err(error) => return failed(err, &error),
            }
        }
        _ if command.starts_with("secrets ") => {
            let Some(result) = about_secrets(&command, rest)? else {
                return wrong_use(
                    err,
                    "it is `devflow secrets review`, then `devflow secrets review <id> clean` or \
                     `... <id> finding <what>`, and `devflow secrets allow <finding> <reason>`",
                );
            };
            match result {
                Ok(Ok(text)) => text,
                Ok(Err(reason)) => return hooked::<SecretsError>(Ok(vec![reason]), err),
                Err(error) => return failed(err, &error),
            }
        }
        "hook pre-commit" => return hooked(hook::pre_commit(&std::env::current_dir()?, out), err),
        "hook post-tool-use" | "hook stop" | "hook session-start" | "hook session-end" => {
            let event = io::read_to_string(io::stdin().lock()).unwrap_or_default();
            let dir = std::env::current_dir()?;
            let adapter = match crate::adapters::agents::of_hook(rest.first()) {
                Ok(adapter) => adapter,
                Err(why) => return wrong_use(err, &why),
            };
            let said = match Event::of_hook(command.trim_start_matches("hook ")) {
                Some(Event::AfterTool) => hook::post_tool_use(adapter, &dir, &event),
                Some(Event::Stop) => hook::stop(adapter, &dir, &event),
                Some(Event::SessionStart) => hook::session_start(adapter, &dir, &event),
                _ => hook::session_end(adapter, &dir, &event),
            };
            write!(out, "{said}")?;
            return Ok(Exit::Passed);
        }
        "hook pre-tool-use" => {
            // Claude Code gives the event on the standard input and reads the answer from the
            // standard output; a decision is no failure, so the exit code stays 0.
            let event = io::read_to_string(io::stdin().lock()).unwrap_or_default();
            let adapter = match crate::adapters::agents::of_hook(rest.first()) {
                Ok(adapter) => adapter,
                Err(why) => return wrong_use(err, &why),
            };
            write!(
                out,
                "{}",
                hook::pre_tool_use(adapter, &std::env::current_dir()?, &event)
            )?;
            return Ok(Exit::Passed);
        }
        "hook pre-push" => {
            let Some(remote) = rest.first() else {
                return wrong_use(err, "'hook pre-push' needs the name of the remote");
            };
            let dir = std::env::current_dir()?;
            let pushed = io::read_to_string(io::stdin().lock())?;
            // git leaves its own output free for programs that read it.
            let result = hook::pre_push(&dir, &remote.to_string_lossy(), &pushed, err);
            return hooked(result, err);
        }
        "hook commit-msg" => {
            let Some(file) = rest.first() else {
                return wrong_use(err, "'hook commit-msg' needs the file with the message");
            };
            let result = hook::commit_msg(&std::env::current_dir()?, file.as_ref());
            return hooked(result, err);
        }
        "init" => {
            let tools = match init_tools(rest) {
                Ok(tools) => tools,
                Err(why) => return wrong_use(err, &why),
            };
            match init::run(&std::env::current_dir()?, &tools) {
                Ok(text) => text,
                Err(error) => return failed(err, &error),
            }
        }
        "migrate all" => {
            let dir = std::env::current_dir()?;
            let result = match rest.first().map(|word| word.to_string_lossy()) {
                None => init::migrate_preview(&dir),
                Some(word) if word == "--apply" => init::migrate_apply(&dir),
                Some(word) => {
                    return wrong_use(
                        err,
                        &format!("'migrate all' takes `--apply` or nothing, not '{word}'"),
                    );
                }
            };
            match result {
                Ok(text) => text,
                Err(error) => return failed(err, &error),
            }
        }
        "migrate kit" => match init::migrate_kit(&std::env::current_dir()?) {
            Ok(text) => text,
            Err(error) => return failed(err, &error),
        },
        "update" => match update::run() {
            Ok(text) => text,
            Err(error) => return failed(err, &error),
        },
        "status" => match status::text(&std::env::current_dir()?) {
            Ok(text) => text,
            Err(error) => return failed(err, &error),
        },
        "--version" | "-V" => format!("devflow {}\n", env!("CARGO_PKG_VERSION")),
        _ => help_text(),
    };
    out.write_all(text.as_bytes())?;
    out.flush()?;
    Ok(Exit::Passed)
}

/// What the words after `init` name.
#[derive(Default)]
struct InitWords {
    /// `--agent codex`, `--agent=claude,codex`, as often as wanted.
    agents: Vec<String>,
    /// `--tracker <host>`, once.
    tracker: Option<String>,
}

fn init_words(rest: &[OsString]) -> Result<InitWords, String> {
    let mut found = InitWords::default();
    let mut words = rest.iter().map(|word| word.to_string_lossy().into_owned());
    while let Some(word) = words.next() {
        let (option, value) = match word.split_once('=') {
            Some((option, value)) => (option, Some(value.to_owned())),
            None => (word.as_str(), None),
        };
        let what = match option {
            "--agent" => "an agent tool",
            "--tracker" => "a tracker",
            _ => return Err(format!("'init' takes no such argument: '{word}'")),
        };
        let value = value
            .or_else(|| words.next())
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| format!("'init {option}' needs the name of {what}"))?;
        if option == "--agent" {
            found.agents.extend(names_in(&value));
        } else if found.tracker.replace(value.trim().to_owned()).is_some() {
            return Err("'init' takes one tracker".to_owned());
        }
    }
    Ok(found)
}

/// Names with commas between them.
fn names_in(text: &str) -> impl Iterator<Item = String> + '_ {
    let names = text.split(',').map(str::trim);
    names.filter(|name| !name.is_empty()).map(str::to_owned)
}

/// What `init` sets up: what the words name, else the answers of the developer in a terminal,
/// else what `init` always did. A name that a registry does not know is refused with the names
/// that it knows.
fn init_tools(rest: &[OsString]) -> Result<init::Tools, String> {
    let InitWords {
        mut agents,
        mut tracker,
    } = init_words(rest)?;
    let ask = |question: &str| terminal::ask(question).map_err(|error| error.to_string());
    if agents.is_empty() && terminal::is_interactive() {
        let answer = ask(&format!(
            "Which agent tools do you work with? ({}; several with commas; Enter for none of them): ",
            agents_text(", ")
        ))?;
        agents.extend(names_in(&answer));
    }
    let tools = match agents.is_empty() {
        true => init::Tools::as_before()?,
        false => init::Tools::named(&agents)?,
    };
    if tracker.is_none() && terminal::is_interactive() {
        let answer = ask(&format!(
            "Where are the issues and pull requests? ({}; Enter for this machine only): ",
            forges::host_names().join(", ")
        ))?;
        tracker = Some(answer).filter(|answer| !answer.is_empty());
    }
    let host = match tracker {
        Some(name) => forges::find_host(&name)?,
        None => None,
    };
    Ok(tools.with_host(host))
}

/// `None` when the words after the command do not fit.
fn about_secrets(command: &str, rest: &[OsString]) -> io::Result<Option<secrets::Answer>> {
    let dir = std::env::current_dir()?;
    let words: Vec<_> = rest.iter().map(|word| word.to_string_lossy()).collect();
    let words: Vec<&str> = words.iter().map(|word| &**word).collect();
    Ok(Some(match (command, &words[..]) {
        ("secrets scan", []) => secrets::scan(&dir),
        ("secrets review", []) => secrets::show(&dir),
        ("secrets review", [id, "clean"]) => secrets::review(&dir, id, Reading::Clean),
        ("secrets review", [id, "finding", what]) if !what.trim().is_empty() => {
            secrets::review(&dir, id, Reading::Finding((*what).to_owned()))
        }
        ("secrets allow", [finding, reason]) => secrets::allow(&dir, finding, reason),
        _ => return Ok(None),
    }))
}

/// `None` when the words after the command do not fit.
fn about_a_topic(command: &str, rest: &[OsString]) -> io::Result<Option<documents::Answer>> {
    let dir = std::env::current_dir()?;
    let words: Vec<_> = rest.iter().map(|word| word.to_string_lossy()).collect();
    let words: Vec<&str> = words
        .iter()
        .flat_map(|word| word.split_whitespace())
        .collect();
    let end = match (command, &words[..]) {
        ("brainstorm new", [topic]) => return Ok(Some(brainstorm::new(&dir, topic))),
        ("brainstorm list", []) => return Ok(Some(brainstorm::list(&dir))),
        ("brainstorm close", [_, "planned", ids @ ..]) => {
            let ids = ids.iter().flat_map(|word| word.split(','));
            let ids = ids.filter(|id| !id.is_empty()).map(str::parse);
            let mut ids: Vec<_> = match ids.collect() {
                Ok(ids) => ids,
                Err(_) => return Ok(None),
            };
            ids.sort_unstable();
            ids.dedup();
            End::Planned(ids)
        }
        ("brainstorm close", [_, "dropped", reason @ ..]) => End::Dropped(reason.join(" ")),
        _ => return Ok(None),
    };
    let is_empty = match &end {
        End::Planned(ids) => ids.is_empty(),
        End::Dropped(reason) => !reason.contains(|c: char| c.is_alphanumeric()),
    };
    Ok((!is_empty).then(|| brainstorm::close(&dir, words[0], &end)))
}

/// Shows why a gate stops the step.
fn hooked<E: Display>(result: Result<Vec<String>, E>, err: &mut dyn Write) -> io::Result<Exit> {
    let reasons = match result {
        Ok(reasons) => reasons,
        Err(error) => return failed(err, &error),
    };
    for reason in &reasons {
        writeln!(err, "devflow: {reason}")?;
    }
    Ok(match reasons.is_empty() {
        true => Exit::Passed,
        false => Exit::Refused,
    })
}

fn failed(err: &mut dyn Write, error: &dyn Display) -> io::Result<Exit> {
    writeln!(err, "devflow: {error}")?;
    Ok(Exit::Error)
}

fn wrong_use(err: &mut dyn Write, message: &str) -> io::Result<Exit> {
    let message = message.trim_end_matches('.');
    writeln!(
        err,
        "devflow: {message}. Run `devflow help` to see the commands."
    )?;
    Ok(Exit::Error)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_with(args: &[&str]) -> (Exit, String, String) {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = run(&args, &mut out, &mut err);
        (
            exit,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    #[test]
    fn help_goes_to_stdout() {
        let (exit, out, err) = run_with(&["help"]);
        assert_eq!(
            (exit, out.as_str(), err.as_str()),
            (Exit::Passed, help_text().as_str(), "")
        );
    }

    #[test]
    fn no_command_is_wrong_use() {
        let (exit, out, err) = run_with(&[]);
        assert_eq!((exit, out.as_str()), (Exit::Error, ""));
        assert!(err.contains("no command given"), "{err}");
    }

    #[test]
    fn an_extra_argument_is_refused() {
        let (exit, out, err) = run_with(&["--version", "now"]);
        assert_eq!((exit, out.as_str()), (Exit::Error, ""));
        assert!(err.contains("'now'"), "{err}");
    }

    #[test]
    fn e16_t05_c1_help_lists_the_agents_of_the_registry() {
        let (_, out, _) = run_with(&["help"]);
        assert!(out.contains("setup <agent> [--remove]"), "{out}");
        for name in crate::adapters::agents::names() {
            assert!(out.contains(name), "{name}");
        }
        assert!(!out.contains("{agents}"), "{out}");
    }

    #[test]
    fn e16_t05_c1_an_agent_that_is_not_known_is_refused_with_the_names_that_are() {
        let (exit, out, err) = run_with(&["setup", "mystery"]);
        assert_eq!((exit, out.as_str()), (Exit::Error, ""));
        assert!(err.contains("unknown command 'setup mystery'"), "{err}");
        for name in crate::adapters::agents::names() {
            assert!(err.contains(name), "{err}");
        }
        let (_, _, err) = run_with(&["setup"]);
        assert!(err.contains("check or claude"), "{err}");
    }

    #[test]
    fn setup_needs_a_known_second_word() {
        for (args, expected) in [
            (&["setup"][..], "'setup' needs a second word"),
            (&["setup", "now"], "unknown command 'setup now'"),
            (
                &["setup", "check", "all"],
                "'setup check' takes no such argument",
            ),
        ] {
            let (exit, out, err) = run_with(args);
            assert_eq!((exit, out.as_str()), (Exit::Error, ""));
            assert!(err.contains(expected), "{err}");
        }
    }

    #[test]
    fn output_that_cannot_be_written_is_an_error() {
        let mut full: &mut [u8] = &mut [];
        let exit = run(&["help".into()], &mut full, &mut Vec::new());
        assert_eq!(exit, Exit::Error);
    }
}
