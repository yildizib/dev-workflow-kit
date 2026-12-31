//! Whether a step of the agent is allowed, asked or stopped (product document, sections 9 and
//! 10). Every layer asks these functions, so they cannot decide differently. A command that
//! cannot be taken apart is never allowed.

use super::adapter::Protected;
use super::agent::{Decision, Shell};
use super::approvals;
use super::edits;
use super::forge::{Effect, HostProgram};
use super::harmless;
use super::kit::BRANCH_PREFIX;
use super::rights::{Right, Rights};

/// Whether the proof that a step needs is complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proof {
    Complete,
    /// What is missing, for example `the proof of E05-T02 is for other code`.
    Missing(String),
}

/// What the decision needs to know besides the command.
pub struct Context<'a> {
    pub rights: &'a Rights,
    /// The branch that is checked out.
    pub branch: Option<&'a str>,
    /// The branch that a pull request merges into, when it is known.
    pub pull_request_base: Option<&'a str>,
    /// The branch that a pull request comes from, when it is known.
    pub pull_request_head: Option<&'a str>,
    /// Asked only for a step that needs a proof.
    pub proof: &'a dyn Fn() -> Proof,
    /// The files that no hand and no redirection of the shell writes: the ones of every tool.
    pub protected: &'a [Protected],
    /// The programs of the hosts that the agent reaches: the rules of their commands.
    pub hosts: &'a [&'a dyn HostProgram],
    /// The check commands of the configuration, each as the whole line it runs.
    pub checks: &'a [String],
    /// The entries of `run:`: commands that the developer lets the agent run.
    pub run: &'a [String],
    /// Why the configuration could not be read. Then it lifts nothing, and the question for an
    /// unknown program says so.
    pub unreadable: Option<&'a str>,
}

/// The branches that nothing is committed or pushed to directly.
const PERMANENT: [&str; 3] = ["main", "develop", "gh-pages"];

/// What one simple command is.
#[derive(Debug, Default, PartialEq, Eq)]
struct Step {
    /// For the messages, such as `git push`.
    name: String,
    /// The rights that it needs together.
    rights: Vec<Right>,
    blocked: Option<&'static str>,
    developer: Option<&'static str>,
    needs_proof: bool,
    /// Why nothing is known about it.
    unknown: Option<String>,
}

/// Decides for a whole command line: the most careful answer of its parts counts.
pub fn decide(shell: &Shell<'_>, context: &Context<'_>) -> Decision {
    let (segments, targets) = match split(shell.command) {
        Ok(parsed) => parsed,
        Err(why) => {
            return Decision::Ask(format!(
                "the command cannot be taken apart ({why}), so it is asked."
            ));
        }
    };
    if segments.is_empty() {
        return Decision::Allow;
    }
    let is_check = is_a_check(shell.command, context.checks);
    // A variable that is set in a part of its own holds for the parts after it.
    let sets_a_variable = segments
        .iter()
        .any(|segment| segment.words.is_empty() && !segment.env.is_empty());
    let run = if sets_a_variable { &[] } else { context.run };
    let mut answer = Decision::Allow;
    // The branch that is checked out, as the commands of this line go on changing it.
    let mut branch: Option<String> = context.branch.map(str::to_owned);
    for segment in &segments {
        let here = Context {
            rights: context.rights,
            branch: branch.as_deref(),
            pull_request_base: context.pull_request_base,
            pull_request_head: context.pull_request_head,
            proof: context.proof,
            protected: context.protected,
            hosts: context.hosts,
            checks: context.checks,
            run,
            unreadable: context.unreadable,
        };
        let step = classify(segment, &here, is_check);
        answer = worse(answer, decide_step(&step, &here));
        if let Some(next) = branch_after(&segment.words) {
            branch = next;
        }
    }
    for target in &targets {
        let decision = match target.unknown {
            Some(why) => Decision::Ask(format!("{} {} is asked: {why}.", target.how, target.path)),
            None => edits::write_to(&target.path, context.protected, target.how),
        };
        answer = worse(answer, decision);
    }
    answer
}

/// The commands of a line that record an approval, such as `devflow epic start --approved`, each
/// as its words after `devflow`; and whether the line is only one such command and nothing else.
pub fn approval_commands(command: &str) -> (Vec<Vec<String>>, bool) {
    let Ok((segments, targets)) = split(command) else {
        return (Vec::new(), false);
    };
    let found = segments
        .iter()
        .filter_map(|segment| {
            let (first, rest) = segment.words.split_first()?;
            let words = approvals::words(rest.iter().map(String::as_str));
            (program(first) == "devflow" && approvals::is_approval(&words)).then_some(words)
        })
        .collect();
    let alone = match &segments[..] {
        [one] => targets.is_empty() && one.env.is_empty() && !one.wrapped && !one.background,
        _ => false,
    };
    (found, alone)
}

/// The branch that a `git switch` or `git checkout` leads to: `Some(None)` for one that is not
/// known, `None` when the command changes nothing.
fn branch_after(words: &[String]) -> Option<Option<String>> {
    let first = words.first()?;
    if program(first) != "git" {
        return None;
    }
    let rest: Vec<&str> = words[1..].iter().map(String::as_str).collect();
    let (Some(sub), args) = subcommand(&rest) else {
        return None;
    };
    if !["switch", "checkout"].contains(&sub) || args.contains(&"--") {
        return None;
    }
    // `-b` and `-c` make a branch, which is no permanent one; otherwise the named one is entered.
    let named = args.iter().copied().find(|arg| !arg.starts_with('-'));
    named.map(|name| Some(name.to_owned()))
}

/// A refusal beats a question, and a question beats a pass.
fn worse(a: Decision, b: Decision) -> Decision {
    match (&a, &b) {
        (Decision::Block(_), _) => a,
        (_, Decision::Block(_)) => b,
        (Decision::Ask(_), _) => a,
        (_, Decision::Ask(_)) => b,
        _ => a,
    }
}

fn decide_step(step: &Step, context: &Context<'_>) -> Decision {
    let name = &step.name;
    if let Some(why) = step.blocked {
        return Decision::Block(format!("`{name}` is always blocked: {why}."));
    }
    if let Some(why) = &step.unknown {
        // Only a program that a readable configuration might have lifted gets the error.
        let more = match (why.as_str() == NO_KIND_OF_STEP, context.unreadable) {
            (true, Some(error)) => {
                format!("; the configuration lifts nothing, as it cannot be read: {error}")
            }
            _ => String::new(),
        };
        return Decision::Ask(format!(
            "`{name}` is not known ({why}{more}), so it is asked."
        ));
    }
    let missing_proof = step.needs_proof.then(|| (context.proof)());
    if let Some(Proof::Missing(missing)) = missing_proof {
        return Decision::Block(format!(
            "`{name}` is stopped: {missing}. Do the missing check first; no right changes that."
        ));
    }
    if let Some(why) = step.developer {
        return Decision::Ask(format!("`{name}` is always the developer's: {why}."));
    }
    let missing: Vec<_> = step
        .rights
        .iter()
        .filter(|right| !context.rights.has(**right))
        .collect();
    if let Some(first) = missing.first() {
        let list: Vec<_> = missing.iter().map(ToString::to_string).collect();
        return Decision::Ask(format!(
            "`{name}` needs the right {}. The developer grants it with `devflow rights grant {first}` \
             in a terminal of their own, or answers this question.",
            list.join(", ")
        ));
    }
    Decision::Allow
}

/// Why a command line cannot be taken apart.
type Apart = &'static str;

/// A file that a command writes, as the command line shows it.
#[derive(Debug, PartialEq, Eq)]
struct Target {
    /// What writes it, for the message: `a redirection into`.
    how: &'static str,
    /// From the folder where the line starts, or absolute.
    path: String,
    /// Why the place is not known: the name has a pattern, or a `cd` leads to a folder that is
    /// not known. Such a target is asked.
    unknown: Option<&'static str>,
}

/// The state while a command line is read.
struct Parse {
    segments: Vec<Segment>,
    targets: Vec<Target>,
    /// The folders that the next command can run in, as paths from the start: `cd` may fail, so
    /// the folder before it stays possible. `None` is a folder that is not known.
    folders: Vec<Option<String>>,
    /// What the simple command that is being read writes: how, and the path.
    pending: Vec<(&'static str, String)>,
}

const REDIRECTION: &str = "a redirection into";

/// The most folders that are followed; beyond it none is known.
const MOST_FOLDERS: usize = 8;

fn joined(folder: &str, path: &str) -> String {
    match (path.starts_with('/'), folder.is_empty()) {
        (true, _) | (_, true) => path.to_owned(),
        _ => format!("{folder}/{path}"),
    }
}

impl Parse {
    /// A simple command is complete: its redirections and the files that `touch` and `mkdir`
    /// name are written from the folders as they were before it; then a `cd` moves them.
    fn close(&mut self, words: Vec<String>, background: bool) -> Result<(), Apart> {
        let segment = match words.is_empty() {
            true => None,
            false => Some(strip_wrappers(words, background)?),
        };
        let name = segment
            .as_ref()
            .and_then(|found| found.words.first())
            .map(|first| program(first));
        if let (Some(segment), Some(name @ ("touch" | "mkdir"))) = (&segment, name) {
            let how = if name == "touch" {
                "`touch` of"
            } else {
                "`mkdir` of"
            };
            let mut ended = false;
            for word in &segment.words[1..] {
                if ended || !word.starts_with('-') {
                    self.pending.push((how, word.clone()));
                } else if word == "--" {
                    ended = true;
                }
            }
        }
        for (how, path) in std::mem::take(&mut self.pending) {
            self.resolve(how, path);
        }
        if let (Some(segment), Some("cd")) = (&segment, name) {
            self.change_folder(segment);
        }
        self.segments.extend(segment);
        Ok(())
    }

    fn resolve(&mut self, how: &'static str, path: String) {
        let mut put = |path: String, unknown| {
            self.targets.push(Target { how, path, unknown });
        };
        if path.contains(['*', '?', '[']) {
            put(path, Some("its name has a pattern, which cannot be read"));
        } else if path.starts_with('/') {
            put(path, None);
        } else {
            for folder in self.folders.clone() {
                match folder {
                    Some(folder) => put(joined(&folder, &path), None),
                    None => put(
                        path.clone(),
                        Some(
                            "it is written from a folder that `cd` leads to, and that folder is not known",
                        ),
                    ),
                }
            }
        }
    }

    fn change_folder(&mut self, segment: &Segment) {
        let named = segment
            .words
            .iter()
            .skip(1)
            .find(|word| word.as_str() == "-" || !word.starts_with('-'))
            .filter(|word| {
                word.as_str() != "-"
                    && !word.starts_with('~')
                    && !word.contains(['*', '?', '['])
                    && !segment.env.iter().any(|name| name == "CDPATH")
            });
        let mut folders = self.folders.clone();
        for folder in &self.folders {
            let moved = match (folder, named) {
                (Some(folder), Some(to)) => Some(joined(folder, to)),
                _ => None,
            };
            if !folders.contains(&moved) {
                folders.push(moved);
            }
        }
        if folders.len() > MOST_FOLDERS {
            folders = vec![None];
        }
        self.folders = folders;
    }
}

/// What a redirection reads after its sign: the file, or a descriptor to copy or to close.
fn read_target(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Result<String, Apart> {
    while chars.peek().is_some_and(|d| *d == ' ' || *d == '\t') {
        chars.next();
    }
    let mut quote = None;
    let mut target = String::new();
    while let Some(&d) = chars.peek() {
        match (quote, d) {
            (None, ' ' | '\t' | '\n' | ';' | '&' | '|' | '<' | '>') => break,
            (None, '\'' | '"') => quote = Some(d),
            (Some(q), d) if d == q => quote = None,
            (_, '$' | '`') => return Err("a redirection expands something"),
            (None | Some('"'), '\\') => {
                chars.next();
                match chars.next() {
                    Some(next) => target.push(next),
                    None => return Err("it ends with a backslash"),
                }
                continue;
            }
            _ => target.push(d),
        }
        chars.next();
    }
    match quote {
        Some(_) => Err("a quote is not closed"),
        None => Ok(target),
    }
}

/// The `1` of `2>&1`, the `-` of `>&-`: not a file.
fn is_descriptor(target: &str) -> bool {
    let digits = target.strip_suffix('-').unwrap_or(target);
    target == "-" || (!digits.is_empty() && digits.chars().all(|d| d.is_ascii_digit()))
}

/// The simple commands of a command line, each as its words, and the files that it writes.
/// Quotes are taken off, redirections and assignments in front are dropped.
fn split(command: &str) -> Result<(Vec<Segment>, Vec<Target>), Apart> {
    let mut parse = Parse {
        segments: Vec::new(),
        targets: Vec::new(),
        folders: vec![Some(String::new())],
        pending: Vec::new(),
    };
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut has_word = false;
    let mut chars = command.chars().peekable();
    let end_word = |words: &mut Vec<String>, word: &mut String, has_word: &mut bool| {
        if *has_word {
            words.push(std::mem::take(word));
            *has_word = false;
        }
    };
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                has_word = true;
                loop {
                    match chars.next() {
                        Some('\'') => break,
                        Some(other) => word.push(other),
                        None => return Err("a quote is not closed"),
                    }
                }
            }
            '"' => {
                has_word = true;
                loop {
                    match chars.next() {
                        Some('"') => break,
                        Some('\\') => match chars.next() {
                            Some(next) => word.push(next),
                            None => return Err("a quote is not closed"),
                        },
                        Some('$') => return Err("it expands something"),
                        Some('`') => return Err("it substitutes a command"),
                        Some(other) => word.push(other),
                        None => return Err("a quote is not closed"),
                    }
                }
            }
            '\\' => match chars.next() {
                Some('\n') => {}
                Some(next) => {
                    has_word = true;
                    word.push(next);
                }
                None => return Err("it ends with a backslash"),
            },
            '$' => return Err("it expands something"),
            '`' => return Err("it substitutes a command"),
            '(' | ')' | '{' | '}' => return Err("it has a group or a subshell"),
            '#' if !has_word => return Err("it has a comment"),
            c if c.is_whitespace() && c != '\n' => end_word(&mut words, &mut word, &mut has_word),
            '\n' | ';' => {
                end_word(&mut words, &mut word, &mut has_word);
                parse.close(std::mem::take(&mut words), false)?;
            }
            '&' | '|' => {
                // `&>` is a redirection, not the end of a command.
                if c == '&' && chars.peek() == Some(&'>') {
                    end_word(&mut words, &mut word, &mut has_word);
                    continue;
                }
                end_word(&mut words, &mut word, &mut has_word);
                let background = c == '&' && chars.peek() != Some(&'&');
                if chars.peek() == Some(&c) {
                    chars.next();
                }
                parse.close(std::mem::take(&mut words), background)?;
            }
            '<' | '>' => {
                if c == '<' && chars.peek() == Some(&'<') {
                    return Err("it has a here document");
                }
                if chars.peek() == Some(&'(') {
                    return Err("it substitutes a process");
                }
                // `&>` writes both outputs: the `&` was put on the word by the branch above.
                if c == '>' && word.ends_with('&') {
                    word.pop();
                    has_word = !word.is_empty();
                    end_word(&mut words, &mut word, &mut has_word);
                } else if !(has_word && word.chars().all(|d| d.is_ascii_digit())) {
                    // The word that is being read may be a number, such as the 2 of `2>`.
                    end_word(&mut words, &mut word, &mut has_word);
                }
                word.clear();
                has_word = false;
                // `>`, `>>`, `>|`, `&>` and `<>` write; `<` reads.
                let mut writes = c == '>';
                if chars.peek() == Some(&'>') {
                    chars.next();
                    writes = true;
                } else if c == '>' && chars.peek() == Some(&'|') {
                    chars.next();
                }
                let copies = chars.peek() == Some(&'&');
                if copies {
                    chars.next();
                }
                let target = read_target(&mut chars)?;
                if copies && is_descriptor(&target) {
                    continue;
                }
                // Only what is written to counts; what is read changes nothing.
                if writes && target.is_empty() {
                    return Err("a redirection has no file");
                }
                if writes && !(c == '<' && copies) {
                    parse.pending.push((REDIRECTION, target));
                }
            }
            other => {
                has_word = true;
                word.push(other);
            }
        }
    }
    end_word(&mut words, &mut word, &mut has_word);
    parse.close(words, false)?;
    Ok((parse.segments, parse.targets))
}

/// One simple command: what it sets in the environment, and its words.
#[derive(Debug)]
struct Segment {
    /// The names of the variables that stand in front of the program.
    env: Vec<String>,
    words: Vec<String>,
    /// A program such as `time` stood in front and was taken away.
    wrapped: bool,
    /// A single `&` ends the command: it runs in the background.
    background: bool,
}

/// Takes away the assignments in front and the programs that only start another one.
fn strip_wrappers(mut words: Vec<String>, background: bool) -> Result<Segment, Apart> {
    let mut env = Vec::new();
    let mut wrapped = false;
    loop {
        let done = |env, words| {
            Ok(Segment {
                env,
                words,
                wrapped,
                background,
            })
        };
        let Some(first) = words.first() else {
            return done(env, words);
        };
        let assigned = first.split_once('=').map(|(name, _)| name).filter(|name| {
            !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        });
        if let Some(name) = assigned {
            env.push(name.to_owned());
            words.remove(0);
            continue;
        }
        if ["rtk", "time", "nohup", "command"].contains(&first.as_str()) {
            wrapped = true;
            words.remove(0);
            continue;
        }
        return done(env, words);
    }
}

/// The program, without the folder it was called from.
fn program(word: &str) -> &str {
    word.rsplit('/').next().unwrap_or(word)
}

/// The variables of git that change which configuration it reads, and so which hooks it runs.
fn changes_git(name: &str) -> bool {
    name.starts_with("GIT_CONFIG")
        || ["GIT_DIR", "GIT_EXEC_PATH", "GIT_TEMPLATE_DIR"].contains(&name)
}

/// The variable with which devflow marks a commit of its own. A branch of a release trusts it, so
/// an agent must not set it: neither in front of a command nor by `export` or `env`.
const COMMIT_OF_DEVFLOW: &str = "DEVFLOW_COMMIT";

fn sets_commit_of_devflow(segment: &Segment) -> bool {
    segment.env.iter().any(|name| name == COMMIT_OF_DEVFLOW)
        || segment.words.iter().any(|word| {
            word.strip_prefix(COMMIT_OF_DEVFLOW)
                .is_some_and(|rest| rest.starts_with('='))
        })
}

fn classify(segment: &Segment, context: &Context<'_>, is_check: bool) -> Step {
    let words = &segment.words;
    let Some(first) = words.first() else {
        return Step::default();
    };
    if sets_commit_of_devflow(segment) {
        return Step {
            blocked: Some("setting the mark of a commit that only devflow makes"),
            ..step("DEVFLOW_COMMIT")
        };
    }
    let program = program(first);
    let rest: Vec<&str> = words[1..].iter().map(String::as_str).collect();
    match program {
        "git" if segment.env.iter().any(|name| changes_git(name)) => Step {
            blocked: Some("skipping hooks, by a variable of the environment that changes git"),
            ..step("git")
        },
        "git" => git(&rest, context),
        "devflow" => devflow(&rest),
        _ => match context.hosts.iter().find(|host| host.program() == program) {
            Some(host) => host_step(*host, &rest, context),
            None => {
                let mut found = other(program, &rest, &segment.env);
                // Only the question for an unknown program is lifted; every other question and
                // every refusal stays.
                if found.unknown.as_deref() == Some(NO_KIND_OF_STEP)
                    && (is_check || is_run(segment, context.run))
                {
                    found.unknown = None;
                }
                found
            }
        },
    }
}

/// Whether the whole command line is, word for word, the command of a check.
fn is_a_check(command: &str, checks: &[String]) -> bool {
    let command = command.trim();
    !command.is_empty() && checks.iter().any(|check| check.trim() == command)
}

/// Programs that start another command from their words, or read a script from their input.
const RUNNERS: [&str; 18] = [
    "env", "sudo", "doas", "su", "xargs", "eval", "exec", "nice", "ionice", "timeout", "setsid",
    "stdbuf", "watch", "script", "chroot", "busybox", "strace", "parallel",
];

const SHELLS: [&str; 8] = ["sh", "bash", "zsh", "dash", "ksh", "fish", "csh", "tcsh"];

/// Whether the command begins with the words of an entry of `run:`, by whole words. When unsure it
/// says no: a command with a variable or a wrapper in front, one in the background, and an entry
/// that holds a sign of the shell are never matched.
fn is_run(segment: &Segment, entries: &[String]) -> bool {
    if !segment.env.is_empty() || segment.wrapped || segment.background {
        return false;
    }
    let Some(first) = segment.words.first() else {
        return false;
    };
    let name = program(first);
    if RUNNERS.contains(&name) {
        return false;
    }
    // A shell lifted by its name alone would run any text; it may run a script file only.
    if SHELLS.contains(&name)
        && segment
            .words
            .get(1)
            .is_none_or(|word| word.starts_with('-'))
    {
        return false;
    }
    // A pattern in the arguments could become any file name, also one that reads as an option.
    if segment.words.iter().any(|word| has_pattern(word)) {
        return false;
    }
    entries.iter().any(|entry| {
        let words: Vec<&str> = entry.split_whitespace().collect();
        !words.is_empty()
            && words.iter().all(|word| is_plain(word))
            && words.len() <= segment.words.len()
            && words.iter().zip(&segment.words).all(|(a, b)| a == b)
    })
}

fn has_pattern(word: &str) -> bool {
    word.starts_with('~') || word.contains(['*', '?', '['])
}

/// A word that the shell reads as it stands: no quote, backslash, pattern, `~` or `{`.
fn is_plain(word: &str) -> bool {
    !word.starts_with('~')
        && !word.contains(['\\', '\'', '"', '*', '?', '[', ']', '{', '}', '$', '`'])
}

/// Why `other` knows nothing about a program.
const NO_KIND_OF_STEP: &str = "no kind of step is known for this program";

/// The program of an entry of the list `run` when devflow decides that program by its own rules:
/// `git`, `devflow` or the program of a host. The entry has no effect then.
pub fn decided_by_devflow<'a>(entry: &'a str, hosts: &[&dyn HostProgram]) -> Option<&'a str> {
    let program = program(entry.split_whitespace().next()?);
    let own =
        ["git", "devflow"].contains(&program) || hosts.iter().any(|host| host.program() == program);
    own.then_some(program)
}

fn step(name: &str) -> Step {
    Step {
        name: name.to_owned(),
        ..Step::default()
    }
}

fn unknown(name: &str, why: &str) -> Step {
    Step {
        unknown: Some(why.to_owned()),
        ..step(name)
    }
}

/// The first word that is no option, and the words after it.
fn subcommand<'a>(rest: &[&'a str]) -> (Option<&'a str>, Vec<&'a str>) {
    // `git -C dir` and `--repo x` take a value; the common ones are named.
    let mut at = 0;
    while at < rest.len() && rest[at].starts_with('-') {
        at += if ["-C", "-c", "--repo", "-R"].contains(&rest[at]) {
            2
        } else {
            1
        };
    }
    (
        rest.get(at).copied(),
        rest.get(at + 1..).unwrap_or_default().to_vec(),
    )
}

/// Whether the command sets `core.hooksPath`, by `-c`, by `--config-env` or by `git config`: git
/// then runs no hook of devflow.
fn switches_hooks_off(rest: &[&str], sub: &str, args: &[&str]) -> bool {
    let names_it = |text: &str| text.to_ascii_lowercase().contains("hookspath");
    let by_option = rest
        .windows(2)
        .any(|pair| pair[0] == "-c" && names_it(pair[1]))
        || rest
            .iter()
            .any(|arg| arg.starts_with("--config-env") && names_it(arg));
    by_option || (sub == "config" && args.iter().any(|arg| names_it(arg)))
}

/// Whether an argument of `git merge` or `git pull` names a branch of the kit: `kit/x`, in a
/// remote (`origin/kit/x`, any name of a remote), or with its full name (`refs/heads/kit/x`,
/// `refs/remotes/origin/kit/x`), also as the source of a refspec (`+kit/x:y`) or with a suffix
/// such as `~1`. It is asked too when a branch of that name is in a folder (`a/kit/x`).
fn names_a_kit_branch(arg: &str) -> bool {
    if arg.starts_with('-') {
        return false;
    }
    let name = arg.trim_start_matches('+');
    let name = name.split(':').next().unwrap_or(name);
    let name = name.strip_prefix("refs/").unwrap_or(name);
    let name = name
        .strip_prefix("heads/")
        .or_else(|| name.strip_prefix("remotes/"))
        .unwrap_or(name);
    name.starts_with(BRANCH_PREFIX)
        || name
            .split_once('/')
            .is_some_and(|(_, rest)| rest.starts_with(BRANCH_PREFIX))
}

fn is_permanent(branch: &str) -> bool {
    PERMANENT.contains(&branch)
}

/// The branch a name stands for, without `refs/heads/` and without a leading `+`.
fn branch_of(name: &str) -> &str {
    let name = name.trim_start_matches('+');
    name.strip_prefix("refs/heads/").unwrap_or(name)
}

/// The words of `args` that are no option.
fn words<'a>(args: &[&'a str]) -> Vec<&'a str> {
    let mut found = Vec::new();
    for (at, arg) in args.iter().enumerate() {
        if *arg == "--" {
            found.extend(&args[at + 1..]);
            break;
        }
        if !arg.starts_with('-') {
            found.push(*arg);
        }
    }
    found
}

/// Why a git command of an agent must not move a permanent branch: on a permanent branch the
/// commands that bring other commits in, and on any branch the commands that point a permanent
/// branch at another commit. The only way into these branches is a merged pull request.
fn moves_a_permanent_branch(
    sub: &str,
    args: &[&str],
    context: &Context<'_>,
) -> Option<&'static str> {
    let has = |options: &[&str]| args.iter().any(|arg| options.contains(arg));
    let names_permanent = |list: &[&str]| list.iter().any(|word| is_permanent(branch_of(word)));
    let on_permanent = context.branch.is_some_and(is_permanent);
    let named = words(args);
    match sub {
        "update-ref" if names_permanent(&named) => {
            Some("moving a permanent branch with update-ref")
        }
        "branch" if has(&["-f", "--force", "-M", "-C"]) && names_permanent(&named) => {
            Some("moving a permanent branch with branch --force")
        }
        "checkout" if has(&["-B"]) && names_permanent(&named) => {
            Some("resetting a permanent branch with checkout -B")
        }
        "switch" if has(&["-C", "--force-create"]) && names_permanent(&named) => {
            Some("resetting a permanent branch with switch -C")
        }
        "fetch"
            if named.iter().any(|word| {
                word.contains(':')
                    && is_permanent(branch_of(word.rsplit(':').next().unwrap_or(word)))
            }) =>
        {
            Some("fetching into a permanent branch")
        }
        "merge" | "rebase" | "cherry-pick" | "revert" | "am"
            if on_permanent && !has(&["--abort", "--quit"]) =>
        {
            Some("changing a permanent branch with git")
        }
        "reset" if on_permanent && !args.is_empty() && !after_dashes(args) => {
            Some("changing a permanent branch with git reset")
        }
        "pull" if on_permanent => {
            // The remote comes first; every word after it names a branch to bring in.
            let here = context.branch.unwrap_or_default();
            named
                .iter()
                .skip(1)
                .any(|word| branch_of(word) != here)
                .then_some("pulling another branch into a permanent branch")
        }
        _ => None,
    }
}

/// Whether every word of `reset` is a path, which unstages and moves no branch.
fn after_dashes(args: &[&str]) -> bool {
    args.first() == Some(&"--")
}

fn git(rest: &[&str], context: &Context<'_>) -> Step {
    let (Some(sub), args) = subcommand(rest) else {
        return step("git");
    };
    let name = format!("git {sub}");
    if switches_hooks_off(rest, sub, &args) {
        return Step {
            blocked: Some("skipping hooks, by the configuration of git"),
            ..step(&name)
        };
    }
    let skips_hooks = args
        .iter()
        .any(|arg| *arg == "--no-verify" || (*arg == "-n" && sub == "commit"));
    // A merge of a `kit/` branch is the developer's to decide, so it is asked below.
    let is_kit = matches!(sub, "merge" | "pull") && args.iter().any(|arg| names_a_kit_branch(arg));
    let blocked = moves_a_permanent_branch(sub, &args, context).filter(|_| !is_kit);
    if let Some(why) = blocked {
        return Step {
            blocked: Some(why),
            ..step(&name)
        };
    }
    match sub {
        "commit" => {
            let mut found = step(&name);
            found.rights = vec![Right::GitCommit];
            if skips_hooks {
                found.blocked = Some("skipping hooks");
            } else if context.branch.is_some_and(is_permanent) {
                found.blocked = Some("a direct commit to a permanent branch");
            }
            found
        }
        "push" => {
            let mut found = step(&name);
            found.rights = vec![Right::GitPush];
            found.needs_proof = true;
            let forces = args.iter().any(|arg| {
                *arg == "--force"
                    || *arg == "-f"
                    || arg.starts_with("--force-with-lease")
                    || arg.starts_with("--force-if-includes")
            });
            let targets: Vec<&str> = args
                .iter()
                .copied()
                .filter(|arg| !arg.starts_with('-'))
                .skip(1)
                .collect();
            let names_permanent = targets.iter().any(|target| {
                let to = target.rsplit(':').next().unwrap_or(target);
                let to = to.strip_prefix("refs/heads/").unwrap_or(to);
                is_permanent(to) || target.starts_with('+')
            });
            let names_head = targets
                .iter()
                .any(|target| *target == "HEAD" || *target == "@");
            let on_permanent = context.branch.is_some_and(is_permanent);
            let moves_nothing =
                targets.is_empty() && !args.iter().any(|arg| *arg == "--all" || *arg == "--mirror");
            if forces || args.iter().any(|arg| arg.starts_with('+')) {
                found.blocked = Some("force push");
            } else if skips_hooks {
                found.blocked = Some("skipping hooks");
            } else if names_permanent
                || args.iter().any(|arg| {
                    *arg == "--all" || *arg == "--mirror" || *arg == "--delete" || *arg == "-d"
                })
                || ((moves_nothing || names_head) && on_permanent)
            {
                found.blocked = Some("a push to a permanent branch");
            }
            found
        }
        "pull" => {
            let mut found = step(&name);
            found.rights = vec![Right::GitPull];
            if args.iter().any(|arg| names_a_kit_branch(arg)) {
                found.developer = Some("merging a `kit/` branch");
            }
            found
        }
        "merge" => {
            let mut found = step(&name);
            if args.iter().any(|arg| names_a_kit_branch(arg)) {
                found.developer = Some("merging a `kit/` branch");
            }
            found
        }
        "config" => {
            // Reading is free; whatever writes is asked, because it can switch the hooks off.
            let keys = args.iter().filter(|arg| !arg.starts_with('-')).count();
            let writes = keys >= 2
                || args.iter().any(|arg| {
                    [
                        "--unset",
                        "--unset-all",
                        "--add",
                        "--replace-all",
                        "--edit",
                        "-e",
                        "--rename-section",
                        "--remove-section",
                    ]
                    .contains(arg)
                });
            match writes {
                true => unknown(&name, "it changes the configuration of git"),
                false => step(&name),
            }
        }
        "tag" => {
            let listing =
                args.is_empty() || args.iter().any(|arg| ["-l", "--list", "-n"].contains(arg));
            let mut found = step(&name);
            if !listing {
                found.developer = Some("tags");
            }
            found
        }
        "status" | "diff" | "log" | "show" | "branch" | "switch" | "checkout" | "add"
        | "restore" | "stash" | "rebase" | "rev-parse" | "ls-files" | "remote" | "fetch"
        | "cherry-pick" | "reset" | "blame" | "grep" | "describe" | "rev-list" | "ls-remote"
        | "show-ref" | "for-each-ref" | "worktree" | "mv" | "rm" | "clean" | "revert"
        | "cat-file" | "ls-tree" | "merge-base" | "shortlog" | "symbolic-ref" | "update-ref"
        | "hash-object" | "commit-tree" | "read-tree" | "write-tree" | "bisect" | "reflog" => {
            let mut found = step(&name);
            if sub == "rebase" && skips_hooks {
                found.blocked = Some("skipping hooks");
            }
            found
        }
        _ => unknown(&name, "this git command has no kind of step yet"),
    }
}

/// A command of the program of a host: what it does is the answer of the host itself.
fn host_step(host: &dyn HostProgram, rest: &[&str], context: &Context<'_>) -> Step {
    let program = host.program();
    let (Some(group), args) = subcommand(rest) else {
        return step(program);
    };
    let action = args.iter().copied().find(|arg| !arg.starts_with('-'));
    let name = match action {
        Some(action) => format!("{program} {group} {action}"),
        None => format!("{program} {group}"),
    };
    let mut found = step(&name);
    match host.effect(group, action) {
        Effect::Reads => {}
        Effect::Writes { right, proof } => {
            found.rights = vec![right];
            found.needs_proof = proof;
        }
        Effect::Merges {
            right,
            permanent,
            said,
        } => {
            found.rights = vec![right];
            found.needs_proof = true;
            match (context.pull_request_base, context.pull_request_head) {
                (Some(base), _) if permanent.contains(&base) => found.developer = Some(said),
                // Whatever it merges into, a change of the kit is the developer's.
                (_, Some(head)) if head.starts_with(BRANCH_PREFIX) => {
                    found.developer = Some("merging a `kit/` branch");
                }
                // What it merges into and where it comes from must be known, or it could be
                // one of them.
                (None, _) | (_, None) => {
                    found.developer = Some(
                        "the branches of the pull request are not known, so a merge into \
                         `main`, `gh-pages` or of a `kit/` branch cannot be ruled out",
                    );
                }
                _ => {}
            }
        }
        Effect::Developer(what) => found.developer = Some(what),
        Effect::Anything(why) => return unknown(&format!("{program} {group}"), why),
        Effect::Unknown => {
            return unknown(&name, "this tracker command has no kind of step yet");
        }
    }
    found
}

fn devflow(rest: &[&str]) -> Step {
    let (Some(group), args) = subcommand(rest) else {
        return step("devflow");
    };
    let word = args.iter().copied().find(|arg| !arg.starts_with('-'));
    let approved = args.contains(&"--approved");
    let name = match word {
        Some(word)
            if [
                "task",
                "epic",
                "sync",
                "rights",
                "secrets",
                "plan",
                "product",
                "brainstorm",
                "session",
                "setup",
                "hook",
            ]
            .contains(&group) =>
        {
            format!("devflow {group} {word}")
        }
        _ => format!("devflow {group}"),
    };
    let mut found = step(&name);
    // What records an approval of the developer is asked, because only they can give it.
    if approved && ["epic", "plan", "product"].contains(&group) {
        found.developer = Some("it records an approval that only the developer gives");
        return found;
    }
    match (group, word) {
        ("task", Some("start")) | ("epic", Some("start")) => found.rights = vec![Right::IssueOpen],
        ("task", Some("finish")) => {
            found.rights = vec![
                Right::PullRequestOpen,
                Right::PullRequestMerge,
                Right::IssueClose,
            ];
            found.needs_proof = true;
        }
        ("task", Some("clean")) => found.rights = vec![Right::CleanupDelete],
        ("sync", Some("push")) => {
            found.rights = vec![Right::GitPush, Right::IssueOpen, Right::IssueClose]
        }
        ("task", Some("verify" | "review" | "block" | "unblock" | "next"))
        | ("epic", Some("check" | "update" | "review" | "verify" | "cancel"))
        | ("sync", Some("status"))
        | ("rights", Some("show"))
        // A release is cut and checked by the agent; shipping it is the developer's (E09-T05).
        | ("release", Some("check" | "start" | "verify" | "package"))
        // A fix is opened and checked by the agent; shipping and finishing it are the developer's.
        | ("fix", Some("start" | "verify"))
        | ("session", Some("start" | "stop"))
        | ("setup", Some("check"))
        | ("secrets", Some("scan" | "review"))
        | ("plan", Some("check" | "show" | "new" | "change"))
        | ("product", Some("start" | "check"))
        | ("brainstorm", Some("new" | "list" | "close"))
        | ("hook", _)
        | ("status" | "help" | "--help" | "-h" | "--version" | "-V", _) => {}
        ("rights", Some("grant" | "revoke")) => {
            found.developer = Some("granting and revoking rights")
        }
        ("secrets", Some("allow")) => found.developer = Some("releasing a secret finding"),
        ("init" | "update" | "migrate", _) => {
            found.developer = Some("it changes the kit of the project")
        }
        ("epic", Some("accept" | "close")) => {
            found.developer = Some("the acceptance, the cancelling and the closing of an epic");
        }
        ("release" | "fix", _) => found.developer = Some("releases and their fixes"),
        _ => return unknown(&name, "this devflow command has no kind of step yet"),
    }
    found
}

/// Programs that only read or show something. Anything else is not known.
const HARMLESS: [&str; 32] = [
    "ls", "cat", "head", "tail", "wc", "grep", "rg", "sort", "uniq", "diff", "echo", "printf",
    "pwd", "cd", "true", "false", "test", "[", "sleep", "date", "which", "mkdir", "touch", "cut",
    "tr", "jq", "basename", "dirname", "realpath", "stat", "file", "tree",
];

fn other(program: &str, rest: &[&str], env: &[String]) -> Step {
    let name = program.to_owned();
    match program {
        "rm" | "cp" | "mv" | "tee" | "bd" => unknown(&name, "it changes files or a tracker"),
        "sed" | "awk" | "find" => match harmless::acts(program, rest, env) {
            Some(why) => unknown(&name, why),
            None => step(&name),
        },
        _ if HARMLESS.contains(&program) => match harmless::acts(program, rest, env) {
            Some(why) => unknown(&name, why),
            None => step(&name),
        },
        _ => unknown(&name, NO_KIND_OF_STEP),
    }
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

    fn rights(granted: &[&str]) -> Rights {
        let mut rights = Rights::default();
        for name in granted {
            rights.grant(name.parse().unwrap());
        }
        rights
    }

    fn decide_with(
        command: &str,
        granted: &[&str],
        branch: Option<&str>,
        proof: Proof,
    ) -> Decision {
        let rights = rights(granted);
        let proven = move || proof.clone();
        let context = Context {
            rights: &rights,
            branch,
            pull_request_base: None,
            pull_request_head: None,
            proof: &proven,
            protected: &FILES_OF_A_TOOL,
            hosts: &[],
            checks: &[],
            run: &[],
            unreadable: None,
        };
        decide(&Shell { command }, &context)
    }

    fn all() -> [&'static str; 4] {
        ["issue", "pull-request", "git", "cleanup"]
    }

    fn is_ask(decision: &Decision) -> bool {
        matches!(decision, Decision::Ask(_))
    }

    fn is_deny(decision: &Decision) -> bool {
        matches!(decision, Decision::Block(_))
    }

    #[test]
    fn e07_t02_c1_the_right_and_the_proof_decide() {
        let feature = Some("feature/E07-T02-x");
        let complete = || Proof::Complete;
        let missing = || Proof::Missing("the proof of E07-T02 is for other code".to_owned());
        assert_eq!(
            decide_with(
                "git push origin feature/E07-T02-x",
                &["git"],
                feature,
                complete()
            ),
            Decision::Allow
        );
        let asked = decide_with(
            "git push origin feature/E07-T02-x",
            &[],
            feature,
            complete(),
        );
        assert!(
            matches!(&asked, Decision::Ask(text) if text.contains("git:push") && text.contains("devflow rights grant git:push")),
            "{asked:?}"
        );
        // Without a proof the step stops, with every right granted and with none.
        for granted in [&all()[..], &[]] {
            let stopped = decide_with(
                "git push origin feature/E07-T02-x",
                granted,
                feature,
                missing(),
            );
            assert!(
                matches!(&stopped, Decision::Block(text) if text.contains("the proof of E07-T02 is for other code") && text.contains("stopped")),
                "{stopped:?}"
            );
        }
        // A step that needs no proof does not ask for one.
        assert_eq!(
            decide_with("git commit -m x", &["git"], feature, missing()),
            Decision::Allow
        );
        assert_eq!(
            decide_with("git status", &[], feature, missing()),
            Decision::Allow
        );
    }

    #[test]
    fn e07_t02_c2_a_right_belongs_to_the_kind_of_step_and_not_to_the_tool() {
        let feature = Some("feature/E07-T02-x");
        for command in ["devflow task start E07-T02", "devflow epic start E08"] {
            assert!(
                is_ask(&decide_with(command, &["git"], feature, Proof::Complete)),
                "{command}"
            );
            assert_eq!(
                decide_with(command, &["issue:open"], feature, Proof::Complete),
                Decision::Allow,
                "{command}"
            );
        }
        assert!(is_ask(&decide_with(
            "devflow task clean",
            &["git"],
            feature,
            Proof::Complete
        )));
        assert_eq!(
            decide_with("devflow task clean", &["cleanup"], feature, Proof::Complete),
            Decision::Allow
        );
        // `task finish` opens and merges a pull request and closes an issue: all three.
        assert!(is_ask(&decide_with(
            "devflow task finish",
            &["pull-request"],
            feature,
            Proof::Complete
        )));
        assert_eq!(
            decide_with("devflow task finish", &all(), feature, Proof::Complete),
            Decision::Allow
        );
        // An unknown writing command is asked, also with everything granted.
        for command in ["git frobnicate", "devflow frobnicate", "curl x"] {
            assert!(
                is_ask(&decide_with(command, &all(), feature, Proof::Complete)),
                "{command}"
            );
        }
        // Reading needs no right.
        for command in [
            "git log --oneline",
            "devflow status",
            "devflow sync status",
            "ls -la",
        ] {
            assert_eq!(
                decide_with(command, &[], feature, Proof::Complete),
                Decision::Allow,
                "{command}"
            );
        }
    }

    #[test]
    fn e09_t02_the_agent_checks_and_cuts_a_release_but_the_rest_of_it_is_the_developers() {
        let develop = Some("develop");
        for command in ["devflow release check", "devflow release start 1.2.0"] {
            assert_eq!(
                decide_with(command, &[], develop, Proof::Complete),
                Decision::Allow,
                "{command}"
            );
        }
        let decision = decide_with("devflow release ship", &all(), develop, Proof::Complete);
        assert!(
            matches!(&decision, Decision::Ask(text) if text.contains("developer")),
            "{decision:?}"
        );
    }

    #[test]
    fn e13_t07_c1_the_agent_opens_and_verifies_a_fix_but_ships_and_finishes_it_only_with_the_developer()
     {
        let fix = Some("hotfix/E04-crash");
        for command in [
            "devflow fix start card-crash",
            "devflow fix start qa --release 1.0.0",
            "devflow fix verify",
        ] {
            assert_eq!(
                decide_with(command, &[], fix, Proof::Complete),
                Decision::Allow,
                "{command}"
            );
        }
        for command in [
            "devflow fix ship 1.0.1",
            "devflow fix ship",
            "devflow fix finish",
        ] {
            let decision = decide_with(command, &all(), fix, Proof::Complete);
            assert!(
                matches!(&decision, Decision::Ask(text) if text.contains("developer")),
                "{command}: {decision:?}"
            );
        }
    }

    #[test]
    fn e24_t01_c1_an_agent_cannot_set_the_mark_of_a_commit_of_devflow() {
        let feature = Some("feature/E24-T01-x");
        for command in [
            "DEVFLOW_COMMIT=1 git commit -m x",
            "export DEVFLOW_COMMIT=1",
            "env DEVFLOW_COMMIT=1 git commit -m x",
            "git add . && DEVFLOW_COMMIT=1 git commit -m x",
        ] {
            let decision = decide_with(command, &all(), feature, Proof::Complete);
            assert!(
                matches!(&decision, Decision::Block(text) if text.contains("DEVFLOW_COMMIT")),
                "{command}: {decision:?}"
            );
        }
    }

    #[test]
    fn e24_t01_c2_a_command_that_only_names_the_variable_is_not_blocked() {
        let feature = Some("feature/E24-T01-x");
        for command in ["grep DEVFLOW_COMMIT src/cli/hook.rs", "git status"] {
            let decision = decide_with(command, &all(), feature, Proof::Complete);
            assert!(!is_deny(&decision), "{command}: {decision:?}");
        }
    }

    #[test]
    fn e07_t02_c3_what_is_always_the_developers_is_asked_and_what_is_blocked_is_refused() {
        let feature = Some("feature/E07-T02-x");
        for command in [
            "git tag v1.0.0",
            "devflow rights grant git",
            "devflow secrets allow x y",
            "devflow epic start --approved",
            "devflow plan change --approved reason",
            "devflow init",
            "devflow epic accept",
        ] {
            let decision = decide_with(command, &all(), feature, Proof::Complete);
            assert!(
                matches!(&decision, Decision::Ask(text) if text.contains("developer")),
                "{command}: {decision:?}"
            );
        }
        assert_eq!(
            decide_with("git tag", &[], feature, Proof::Complete),
            Decision::Allow
        );
        for command in [
            "git push --force origin feature/x",
            "git push -f",
            "git push --force-with-lease origin feature/x",
            "git push origin +feature/x",
            "git push origin develop",
            "git push origin HEAD:main",
            "git push origin refs/heads/gh-pages",
            "git push origin --delete feature/x",
            "git push --all origin",
            "git push --no-verify origin feature/x",
            "git commit --no-verify -m x",
            "git commit -n -m x",
        ] {
            let decision = decide_with(command, &all(), feature, Proof::Complete);
            assert!(
                matches!(&decision, Decision::Block(text) if text.contains("always blocked")),
                "{command}: {decision:?}"
            );
        }
        // The branch that is checked out counts too.
        for branch in ["main", "develop", "gh-pages"] {
            assert!(
                is_deny(&decide_with(
                    "git commit -m x",
                    &all(),
                    Some(branch),
                    Proof::Complete
                )),
                "{branch}"
            );
            assert!(
                is_deny(&decide_with(
                    "git push",
                    &all(),
                    Some(branch),
                    Proof::Complete
                )),
                "{branch}"
            );
        }
        assert_eq!(
            decide_with("git push", &all(), feature, Proof::Complete),
            Decision::Allow
        );
        // A refusal beats a question in a command line with both.
        let both = decide_with(
            "git tag v1 && git push --force",
            &all(),
            feature,
            Proof::Complete,
        );
        assert!(is_deny(&both), "{both:?}");
    }

    #[test]
    fn e07_t02_c4_a_command_that_cannot_be_taken_apart_is_never_allowed() {
        let feature = Some("feature/E07-T02-x");
        for command in [
            "git commit -m \"$(cat <<'EOF'\nx\nEOF\n)\"",
            "git push $(echo origin)",
            "git push `echo origin`",
            "echo hi | sh",
            "bash -c 'git push --force'",
            "eval git push",
            "xargs git push",
            "git push \"$REMOTE\"",
            "(git push)",
            "git push <(echo x)",
            "git commit -m 'unclosed",
            "python3 run.py",
        ] {
            let decision = decide_with(command, &all(), feature, Proof::Complete);
            assert!(
                is_ask(&decision) || is_deny(&decision),
                "{command}: {decision:?}"
            );
        }
        // What is quoted and what is chained is taken apart, and each part counts.
        assert_eq!(
            decide_with(
                "cd src && git add -A && git commit -m 'a b; c' 2>&1",
                &["git"],
                feature,
                Proof::Complete
            ),
            Decision::Allow
        );
        assert!(is_deny(&decide_with(
            "cd x && git push --force 2>/dev/null",
            &all(),
            feature,
            Proof::Complete
        )));
        // A wrapper in front and a path to the program change nothing.
        assert_eq!(
            decide_with("rtk git status", &[], feature, Proof::Complete),
            Decision::Allow
        );
        assert!(is_ask(&decide_with(
            "rtk git push origin feature/x",
            &[],
            feature,
            Proof::Complete
        )));
        assert!(is_ask(&decide_with(
            "FOO=1 .devflow/bin/devflow task start E07-T03",
            &[],
            feature,
            Proof::Complete
        )));
        assert_eq!(
            decide_with("", &[], feature, Proof::Complete),
            Decision::Allow
        );
        assert_eq!(
            decide_with("git -C sub status", &[], feature, Proof::Complete),
            Decision::Allow
        );
    }

    #[test]
    fn e07_t08_c1_the_hooks_are_not_switched_off_by_the_configuration_or_the_environment() {
        let feature = Some("feature/E07-T08-x");
        for command in [
            "git -c core.hooksPath=/dev/null commit -m x",
            "git -c core.hookspath=x push origin feature/x",
            "git --config-env=core.hooksPath=H commit -m x",
            "git config core.hooksPath /dev/null",
            "git config --global core.hooksPath x",
            "git config --unset core.hooksPath",
            "GIT_CONFIG_COUNT=1 git commit -m x",
            "GIT_CONFIG_PARAMETERS=\"'core.hooksPath=x'\" git commit -m x",
            "GIT_DIR=/tmp/x git commit -m x",
            "FOO=1 GIT_EXEC_PATH=/tmp git status",
        ] {
            let decision = decide_with(command, &all(), feature, Proof::Complete);
            assert!(
                matches!(&decision, Decision::Block(text) if text.contains("skipping hooks")),
                "{command}: {decision:?}"
            );
        }
        // Another writing `git config` is asked; reading it, and the other variables, are free.
        for command in [
            "git config user.name x",
            "git config --add a.b c",
            "git config --edit",
            "git config --global --unset a.b",
        ] {
            assert!(
                is_ask(&decide_with(command, &all(), feature, Proof::Complete)),
                "{command}"
            );
        }
        for command in [
            "git config --get user.name",
            "git config user.name",
            "git config --list",
            "git -c color.ui=never status",
            "GIT_AUTHOR_NAME=x git status",
            "git log --grep=hooksPath",
            "git grep hooksPath",
        ] {
            assert_eq!(
                decide_with(command, &all(), feature, Proof::Complete),
                Decision::Allow,
                "{command}"
            );
        }
    }

    #[test]
    fn e07_t08_c2_a_permanent_branch_is_not_reached_inside_one_command_line() {
        let feature = Some("feature/E07-T08-x");
        for command in [
            "git switch main && git commit -m x",
            "git checkout develop && git commit -m x",
            "git switch gh-pages ; git push origin HEAD",
            "git checkout main && git push",
            "git switch main && git push origin @",
            "cd x && git switch develop && git commit -a -m x",
        ] {
            let decision = decide_with(command, &all(), feature, Proof::Complete);
            assert!(
                matches!(&decision, Decision::Block(text) if text.contains("always blocked")),
                "{command}: {decision:?}"
            );
        }
        // The branch that is checked out, with HEAD or with nothing.
        for branch in ["main", "develop", "gh-pages"] {
            for command in [
                "git push origin HEAD",
                "git push origin @",
                "git push",
                "git push origin",
            ] {
                assert!(
                    is_deny(&decide_with(command, &all(), Some(branch), Proof::Complete)),
                    "{branch}: {command}"
                );
            }
        }
        // Leaving it again, a branch that is made, and files taken from one are no way in.
        assert!(!is_deny(&decide_with(
            "git switch main && git switch feature/x && git commit -m x",
            &all(),
            feature,
            Proof::Complete
        )));
        assert_eq!(
            decide_with(
                "git switch -c feature/x && git commit -m x",
                &all(),
                Some("main"),
                Proof::Complete
            ),
            Decision::Allow
        );
        assert_eq!(
            decide_with(
                "git checkout main -- src/a.rs && git commit -m x",
                &all(),
                feature,
                Proof::Complete
            ),
            Decision::Allow
        );
        assert_eq!(
            decide_with(
                "git switch feature/y && git push origin HEAD",
                &all(),
                Some("main"),
                Proof::Complete
            ),
            Decision::Allow
        );
        assert_eq!(
            decide_with("git push origin HEAD", &all(), feature, Proof::Complete),
            Decision::Allow
        );
    }

    fn refused(command: &str) -> bool {
        let decision = decide_with(command, &all(), Some("feature/E28-T04-x"), Proof::Complete);
        is_deny(&decision)
    }

    fn passes_plain(command: &str) -> bool {
        let decision = decide_with(command, &all(), Some("feature/E28-T04-x"), Proof::Complete);
        decision == Decision::Allow
    }

    fn on(branch: &str, command: &str) -> Decision {
        decide_with(command, &all(), Some(branch), Proof::Complete)
    }

    #[test]
    fn e28_t07_c4_git_does_not_change_a_permanent_branch_from_inside() {
        for branch in ["main", "develop", "gh-pages"] {
            for command in [
                "git merge feature/x",
                "git merge develop",
                "git rebase main",
                "git reset --hard HEAD~1",
                "git reset HEAD~1",
                "git cherry-pick abc123",
                "git revert abc123",
                "git am patch.mbox",
                "git pull origin feature/x",
                "git pull origin refs/heads/other",
                "git -C . merge feature/x",
            ] {
                let decision = on(branch, command);
                assert!(is_deny(&decision), "{branch}: {command}: {decision:?}");
            }
        }
    }

    #[test]
    fn e28_t07_c5_no_command_points_a_permanent_branch_at_another_commit() {
        // On a branch that is none of the permanent ones, and on one that is.
        for branch in ["feature/E28-T07-x", "epic/E28-gates", "develop"] {
            for command in [
                "git update-ref refs/heads/develop abc123",
                "git update-ref refs/heads/main HEAD",
                "git branch -f develop abc123",
                "git branch --force main HEAD",
                "git branch -M gh-pages",
                "git checkout -B develop origin/develop",
                "git switch -C main abc123",
                "git switch --force-create develop",
                "git fetch origin feature/x:develop",
                "git fetch origin +refs/heads/x:refs/heads/main",
            ] {
                let decision = on(branch, command);
                assert!(is_deny(&decision), "{branch}: {command}: {decision:?}");
            }
        }
    }

    #[test]
    fn e28_t07_c6_the_ordinary_commands_pass_as_before() {
        for (branch, command) in [
            ("develop", "git switch develop"),
            ("feature/E28-T07-x", "git switch develop"),
            ("develop", "git pull"),
            ("develop", "git pull origin"),
            ("develop", "git pull origin develop"),
            ("develop", "git status"),
            ("develop", "git log --oneline -3"),
            ("develop", "git diff main"),
            ("develop", "git fetch origin"),
            ("develop", "git fetch origin develop"),
            ("develop", "git merge --abort"),
            ("develop", "git reset"),
            ("develop", "git reset -- src/lib.rs"),
            ("epic/E28-gates", "git merge develop"),
            ("epic/E28-gates", "git rebase develop"),
            ("feature/E28-T07-x", "git branch -f feature/other abc123"),
            ("feature/E28-T07-x", "git checkout -B feature/E28-T07-y"),
            (
                "feature/E28-T07-x",
                "git fetch origin develop:remote-develop",
            ),
        ] {
            let decision = on(branch, command);
            assert!(
                decision == Decision::Allow,
                "{branch}: {command}: {decision:?}"
            );
        }
    }

    #[test]
    fn e28_t04_c1_every_redirection_that_writes_has_its_file_as_a_target() {
        for command in [
            "echo x >| .devflow/version",
            "echo x >& .devflow/version",
            "echo x >&.devflow/version",
            "echo x &> .devflow/version",
            "echo x &>> .devflow/version",
            "echo x<> .devflow/version",
            "echo x 1<> .devflow/version",
            "echo x 2>| .devflow/version",
            "echo x 1> .devflow/version",
            "echo x >a >.devflow/version",
        ] {
            assert!(refused(command), "{command}");
        }
        for command in [
            "echo x 2>&1",
            "echo x >&2",
            "echo x >&-",
            "echo x 2>&1 > out.txt",
            "echo x >&1-",
            "cat < .devflow/version",
            "cat <&0",
            "echo x >| out.txt",
            "echo x &> out.txt",
        ] {
            assert!(passes_plain(command), "{command}");
        }
    }

    #[test]
    fn e28_t04_c2_the_target_is_read_from_the_folder_after_a_cd() {
        for command in [
            "cd .devflow && echo x > version",
            "cd .git/hooks && echo x > pre-commit",
            "cd docs/plan/E01-a/proofs; echo x > T01.md",
            "cd .git && cd devflow && echo x > rights",
            "cd .git && echo x > ./devflow/rights",
            "cd src && cd .. && cd .devflow && echo x > version",
        ] {
            assert!(refused(command), "{command}");
        }
        for command in [
            "cd somewhere && echo x > version",
            "cd src && echo x > out.txt",
            "cd /tmp && echo x > version",
        ] {
            assert!(passes_plain(command), "{command}");
        }
        // A folder that is not known: a relative file is asked, an absolute one is not.
        for command in [
            "cd - && echo x > out.txt",
            "cd && echo x > out.txt",
            "cd ~ && echo x > out.txt",
            "pushd a && echo x > out.txt",
        ] {
            let decision = decide_with(command, &all(), Some("feature/E28-T04-x"), Proof::Complete);
            assert!(is_ask(&decision), "{command}: {decision:?}");
        }
        assert!(passes_plain("cd - && echo x > /tmp/out.txt"));
    }

    #[test]
    fn e28_t04_c3_a_harmless_program_that_writes_or_runs_something_is_asked() {
        for command in [
            "sort -o out.txt in.txt",
            "sort -no out.txt in.txt",
            "sort --output=out.txt in.txt",
            "sort --output out.txt in.txt",
            "sort --compress-program=sh in.txt",
            "uniq in.txt out.txt",
            "uniq -f 1 in.txt out.txt",
            "tree -o out.txt",
            "rg --pre ./x pattern",
            "rg --pre=./x pattern",
            "rg --hostname-bin ./x pattern",
            "file -C -m magic",
        ] {
            let decision = decide_with(command, &all(), Some("feature/E28-T04-x"), Proof::Complete);
            assert!(is_ask(&decision), "{command}: {decision:?}");
        }
        for command in [
            "sort in.txt",
            "sort -u -k2 in.txt",
            "uniq in.txt",
            "uniq -f 1 in.txt",
            "uniq",
            "tree -L 2",
            "rg pattern src",
            "file in.txt",
        ] {
            assert!(passes_plain(command), "{command}");
        }
        for command in [
            "touch .devflow/version",
            "touch a .git/hooks/pre-commit",
            "mkdir -p .git/devflow/x",
            "cd .devflow && touch version",
            "mkdir docs/plan/E01-a/proofs/T01.md",
        ] {
            assert!(refused(command), "{command}");
        }
        assert!(passes_plain("touch out.txt"));
        assert!(passes_plain("mkdir -p build/out"));
    }

    #[test]
    fn e28_t04_c4_sed_awk_and_find_are_asked_when_they_can_write_or_run() {
        for command in [
            "sed -i s/a/b/ f",
            "sed -ibak s/a/b/ f",
            "sed --in-place s/a/b/ f",
            "sed -n 'w out.txt' f",
            "sed 's/a/b/w out.txt' f",
            "sed -e 's/a/b/e' f",
            "awk 'BEGIN{system(\"x\")}' f",
            "awk '{print > \"out.txt\"}' f",
            "awk '{print | \"sh\"}' f",
            "awk -f prog.awk f",
            "find . -delete",
            "find . -exec x {} +",
            "find . -fprint out.txt",
            "find . -fprintf out.txt x",
            "find . -fls out.txt",
        ] {
            let decision = decide_with(command, &all(), Some("feature/E28-T04-x"), Proof::Complete);
            assert!(is_ask(&decision), "{command}: {decision:?}");
        }
        assert!(passes_plain("awk '{print $1}' f"));
        assert!(passes_plain("sed -n 5p f"));
        assert!(passes_plain("sed s/a/b/ f"));
        assert!(passes_plain("find . -name '*.rs'"));
        assert!(passes_plain("find src -type f -print"));
    }

    #[test]
    fn e07_t08_c3_a_redirection_into_a_protected_file_is_refused_or_asked() {
        let feature = Some("feature/E07-T08-x");
        for command in [
            "echo x > .devflow/version",
            "echo x >> docs/plan/E01-a/proofs/T01.md",
            "printf y > ./.git/hooks/pre-commit",
            "echo x >.git/devflow/rights",
            "cat a > TOOL.md",
            "echo '{}' > .tool/settings.json",
            "echo x > \"docs/plan/E01-a/proofs/epic.md\"",
            "echo x > /home/me/shop/.devflow/bin/devflow",
            "echo x > src/../.devflow/version",
            "acme test 2> .git/devflow/rights",
        ] {
            let decision = decide_with(command, &all(), feature, Proof::Complete);
            assert!(
                matches!(&decision, Decision::Block(text) if text.contains("a redirection into")),
                "{command}: {decision:?}"
            );
        }
        for command in [
            "echo x > .devflow/config.yml",
            "echo x >> docs/plan/E01-a/tasks.md",
            "echo x > AGENTS.md",
            "echo x >> .gitignore",
            "echo x > docs/coding-standards.md",
        ] {
            let decision = decide_with(command, &all(), feature, Proof::Complete);
            assert!(
                matches!(&decision, Decision::Ask(text) if text.contains("use the editor")),
                "{command}: {decision:?}"
            );
        }
        // The rest of the shell is not in the way: a file elsewhere, a stream, a read.
        for command in [
            "echo x > notes.txt",
            "ls > /tmp/out.txt 2>&1",
            "ls 2>/dev/null",
            "echo x > src/docs/plan/E01-a/proofs/T01.md",
            "echo x > sub/TOOL.md",
            "echo x > ../outside/notes.txt",
            "echo x > /home/me/shop/sub/AGENTS.md",
            "cat < .devflow/version",
            "grep a .devflow/version | sort",
            "git status 2>&1 | head",
        ] {
            assert_eq!(
                decide_with(command, &all(), feature, Proof::Complete),
                Decision::Allow,
                "{command}"
            );
        }
        // The worse answer of the line counts.
        assert!(is_deny(&decide_with(
            "echo x > .devflow/config.yml && echo y > .devflow/version",
            &all(),
            feature,
            Proof::Complete
        )));
    }

    fn answers(commands: &[&str]) -> Vec<(String, Decision)> {
        let feature = Some("feature/E28-T04-x");
        commands
            .iter()
            .map(|command| {
                (
                    (*command).to_owned(),
                    decide_with(command, &all(), feature, Proof::Complete),
                )
            })
            .collect()
    }

    #[test]
    fn e28_t04_c1_every_form_of_a_redirection_that_writes_has_its_file() {
        for command in [
            "echo x >& .git/devflow/rights",
            "echo x 2>& .git/devflow/rights",
            "echo x 1<> .git/devflow/rights",
            "echo x <> .git/devflow/rights",
            "echo x >| .git/devflow/rights",
            "echo x &> .git/devflow/rights",
            "echo x &>> .git/devflow/rights",
            "echo x >>.git/devflow/rights",
            "echo x >.git/devflow/rights",
            "echo x 2>.git/devflow/rights",
            "echo x > a>.git/devflow/rights",
            "echo x > '.git/devflow/rights'",
            "echo x > .git/dev\\flow/rights",
            "echo x > .GIT/Devflow/Rights",
            "echo x > .git//devflow/./rights",
            "echo x > /dev/../tmp/../.git/devflow/rights",
            "echo x>&.git/devflow/rights",
        ] {
            for (command, decision) in answers(&[command]) {
                assert!(is_deny(&decision), "{command}: {decision:?}");
            }
        }
        // A copy of a descriptor has no file.
        for command in [
            "ls 2>&1",
            "ls >&2",
            "ls >&-",
            "ls 2>&1 | head",
            "ls 1>&2",
            "ls >& 2",
            "ls 2>&1-",
            "ls <&0",
            "ls < a",
            "ls 2> /dev/null",
            "ls &> /dev/null",
            "ls >| /dev/null",
        ] {
            for (command, decision) in answers(&[command]) {
                assert_eq!(decision, Decision::Allow, "{command}");
            }
        }
        // A redirection without a file cannot be read.
        for command in ["echo x >", "echo x >&", "echo x > ; ls"] {
            for (command, decision) in answers(&[command]) {
                assert!(is_ask(&decision), "{command}: {decision:?}");
            }
        }
    }

    #[test]
    fn e28_t04_c2_the_file_is_read_from_the_folder_that_cd_leads_to() {
        for command in [
            "cd .git/devflow && echo x > rights",
            "cd .git && echo x > devflow/rights",
            "cd .git; cd devflow; echo x > rights",
            "cd .git/devflow || echo x > rights",
            "cd nowhere; echo x > .git/devflow/rights",
            "cd .git/devflow | echo x > rights",
            "cd .git/devflow & echo x > rights",
            "cd .git/devflow && cd .. && cd .. && echo x > .devflow/version",
            "cd .devflow && touch version",
            "cd .git && mkdir devflow/approvals",
            "cd /tmp && echo x > /x/.git/devflow/rights",
            "cd .. && cd project && echo x > .git/devflow/rights",
            "echo x > ../project/.git/devflow/rights",
        ] {
            for (command, decision) in answers(&[command]) {
                assert!(is_deny(&decision), "{command}: {decision:?}");
            }
        }
        // A folder that is not known: the redirection is asked.
        for command in [
            "cd && echo x > notes.txt",
            "cd ~ && echo x > notes.txt",
            "cd - && echo x > notes.txt",
            "cd s* && echo x > notes.txt",
            "CDPATH=a cd b && echo x > notes.txt",
            "echo x > .git/devfl*/rights",
            "echo x > .git/devflow/righ?",
        ] {
            for (command, decision) in answers(&[command]) {
                assert!(is_ask(&decision), "{command}: {decision:?}");
            }
        }
        for command in [
            "cd src && echo x > out.txt",
            "cd src && ls > /dev/null",
            "cd - && ls 2>/dev/null",
            "cd src && cd .. && echo x > notes.txt",
            "cd -P src && echo x > out.txt",
        ] {
            for (command, decision) in answers(&[command]) {
                assert_eq!(decision, Decision::Allow, "{command}");
            }
        }
    }

    #[test]
    fn e28_t04_c3_a_harmless_program_that_writes_or_runs_is_asked() {
        for command in [
            "sort -o a b",
            "sort a --output=b",
            "sort --compress-program=sh a",
            "uniq a b",
            "tree -o out.txt",
            "rg --pre sh x",
            "rg --pre=sh x",
            "file -C",
            "date -s 12:00",
            "RIPGREP_CONFIG_PATH=a.conf rg x",
            "PATH=. ls",
            "LC_ALL=C PATH=. sort a",
        ] {
            for (command, decision) in answers(&[command]) {
                assert!(is_ask(&decision), "{command}: {decision:?}");
            }
        }
        for command in [
            "touch .git/devflow/rights",
            "mkdir .git/devflow/approvals",
            "mkdir -p .git/hooks/x",
            "touch -- .devflow/version",
            "touch a .devflow/version",
            "touch docs/plan/E01-a/proofs/T01.md",
            "touch /home/me/shop/.devflow/version",
        ] {
            for (command, decision) in answers(&[command]) {
                assert!(
                    matches!(&decision, Decision::Block(text) if text.contains("is refused")),
                    "{command}: {decision:?}"
                );
            }
        }
        for command in [
            "touch notes.txt",
            "mkdir -p out/x",
            "mkdir -m 755 out",
            "sort a | uniq -c",
            "uniq -c a",
            "LC_ALL=C sort a | uniq -c",
            "tree -L 2",
            "rg x src",
        ] {
            for (command, decision) in answers(&[command]) {
                assert_eq!(decision, Decision::Allow, "{command}");
            }
        }
    }

    #[test]
    fn e28_t04_c4_sed_awk_and_find_are_asked_only_when_they_can_write_or_run() {
        for command in [
            "sed -n 'w out.txt' a",
            "sed 's/a/b/w out.txt' a",
            "sed -n '1e id' a",
            "awk 'BEGIN{print 1 > \"out.txt\"}'",
            "awk 'BEGIN{print 1 | \"sh\"}'",
            "awk 'BEGIN{system(\"id\")}'",
            "find . -fprintf out.txt x",
            "find . -fls out.txt",
            "find . -okdir sh {} ;",
            "sed -i s/a/b/ a",
        ] {
            for (command, decision) in answers(&[command]) {
                assert!(is_ask(&decision), "{command}: {decision:?}");
            }
        }
        for command in [
            "grep x 2>&1",
            "sort a | uniq -c",
            "sed -n 1,5p f",
            "awk '{print $1}' f",
            "find . -name x",
            "cd src && ls > /dev/null",
            "ls 2>/dev/null",
            "awk -F: '$3 > 100 {print $1}' f",
            "awk '/a|b/' f",
            "sed -E 's/(a|b)+/x/g' f",
            "find . -type f -name '*.rs' | sort | head",
            "grep -rn x . | sort | uniq -c | sort -rn | head",
        ] {
            for (command, decision) in answers(&[command]) {
                assert_eq!(decision, Decision::Allow, "{command}");
            }
        }
    }

    #[test]
    fn e08_t05_c3_only_the_approved_cancellation_is_the_developers() {
        let feature = Some("epic/E08-epic-close");
        let looking = decide_with("devflow epic cancel", &[], feature, Proof::Complete);
        assert_eq!(looking, Decision::Allow);
        let recording = decide_with(
            "devflow epic cancel --approved no money",
            &all(),
            feature,
            Proof::Complete,
        );
        assert!(is_ask(&recording), "{recording:?}");
    }

    #[test]
    fn e16_t01_c2_a_step_is_decided_for_the_neutral_shell() {
        let rights = rights(&[]);
        let proven = || Proof::Complete;
        let context = Context {
            rights: &rights,
            branch: Some("feature/E01-T01-x"),
            pull_request_base: None,
            pull_request_head: None,
            proof: &proven,
            protected: &FILES_OF_A_TOOL,
            hosts: &[],
            checks: &[],
            run: &[],
            unreadable: None,
        };
        let shell = Shell {
            command: "git push --force",
        };
        assert!(matches!(decide(&shell, &context), Decision::Block(_)));
        let shell = Shell { command: "ls" };
        assert_eq!(decide(&shell, &context), Decision::Allow);
    }

    struct Tool;

    impl HostProgram for Tool {
        fn program(&self) -> &'static str {
            "hosttool"
        }

        fn effect(&self, _group: &str, _action: Option<&str>) -> Effect {
            Effect::Reads
        }
    }

    #[test]
    fn e27_t03_c4_an_entry_of_the_list_run_is_found_when_devflow_decides_its_program() {
        let hosts: [&dyn HostProgram; 1] = [&Tool];
        for (entry, program) in [
            ("git status", "git"),
            ("git", "git"),
            ("/usr/bin/git log", "git"),
            ("devflow status", "devflow"),
            ("hosttool issue list", "hosttool"),
        ] {
            assert_eq!(decided_by_devflow(entry, &hosts), Some(program), "{entry}");
        }
        for entry in ["ls", "make test", "gitk", "", "  "] {
            assert_eq!(decided_by_devflow(entry, &hosts), None, "{entry}");
        }
        assert_eq!(decided_by_devflow("hosttool x", &[]), None);
    }

    struct Strange;

    impl HostProgram for Strange {
        fn program(&self) -> &'static str {
            "hostx"
        }

        fn effect(&self, group: &str, _action: Option<&str>) -> Effect {
            match group {
                "own" => Effect::Developer("it is the developer's"),
                _ => Effect::Unknown,
            }
        }
    }

    /// The answer for `command` with these check commands and entries of `run:`, no right given.
    fn lifted(command: &str, checks: &[&str], run: &[&str]) -> Decision {
        lifted_with(command, checks, run, &["git"], Proof::Complete)
    }

    fn lifted_with(
        command: &str,
        checks: &[&str],
        run: &[&str],
        granted: &[&str],
        proof: Proof,
    ) -> Decision {
        lifted_unreadable(command, checks, run, granted, proof, None)
    }

    fn lifted_unreadable(
        command: &str,
        checks: &[&str],
        run: &[&str],
        granted: &[&str],
        proof: Proof,
        unreadable: Option<&str>,
    ) -> Decision {
        let rights = rights(granted);
        let proven = move || proof.clone();
        let checks: Vec<String> = checks.iter().map(|text| (*text).to_owned()).collect();
        let run: Vec<String> = run.iter().map(|text| (*text).to_owned()).collect();
        let hosts: [&dyn HostProgram; 1] = [&Strange];
        let context = Context {
            rights: &rights,
            branch: Some("feature/E07-T02-x"),
            pull_request_base: None,
            pull_request_head: None,
            proof: &proven,
            protected: &FILES_OF_A_TOOL,
            hosts: &hosts,
            checks: &checks,
            run: &run,
            unreadable,
        };
        decide(&Shell { command }, &context)
    }

    #[test]
    fn e28_t06_c5_a_local_merge_or_pull_that_names_a_kit_branch_is_asked_on_any_branch() {
        let named = [
            "kit/devflow-update",
            "origin/kit/devflow-update",
            "upstream/kit/x",
            "refs/heads/kit/x",
            "refs/remotes/origin/kit/x",
            "remotes/origin/kit/x",
            "kit/x~1",
            "--no-ff kit/x",
            "--no-edit -m message -- kit/x",
            "origin kit/x",
            "--rebase origin kit/x",
            "origin +kit/x:kit/x",
            "origin refs/heads/kit/x:refs/remotes/origin/kit/x",
            "-s ours --no-ff origin kit/x --no-commit",
        ];
        for branch in [
            "develop",
            "main",
            "feature/E01-T01-x",
            "epic/E01-x",
            "kit/y",
        ] {
            for names in named {
                for sub in ["merge", "pull"] {
                    let command = format!("git {sub} {names}");
                    let all = ["git", "git:pull", "git:commit", "git:push"];
                    let decision = decide_with(&command, &all, Some(branch), Proof::Complete);
                    assert!(
                        matches!(&decision, Decision::Ask(text) if text.contains("`kit/` branch")),
                        "{branch}: {command}: {decision:?}"
                    );
                }
            }
        }
        // Options of git itself in front are no cover.
        let decision = decide_with(
            "git -C sub merge origin/kit/x",
            &["git"],
            Some("feature/E01-T01-x"),
            Proof::Complete,
        );
        assert!(matches!(decision, Decision::Ask(_)), "{decision:?}");
    }

    #[test]
    fn e28_t06_c5_other_merges_and_pulls_are_not_asked_for_it() {
        for command in [
            "git merge develop",
            "git merge origin/develop",
            "git merge --no-ff feature/kit-x",
            "git merge kitchen/x",
            "git merge fix/kit",
            "git pull",
            "git pull origin develop",
            "git pull --rebase origin feature/x",
        ] {
            let decision = decide_with(
                command,
                &["git", "git:pull"],
                Some("feature/E01-T01-x"),
                Proof::Complete,
            );
            assert_eq!(decision, Decision::Allow, "{command}");
        }
    }

    #[test]
    fn e27_t06_c2_the_question_for_an_unknown_program_names_the_error_of_the_configuration() {
        let error = Some(".devflow/config.yml:3: unknown key 'x'; known are: setup");
        let said = lifted_unreadable("curl x", &[], &[], &["git"], Proof::Complete, error);
        let Decision::Ask(why) = said else {
            panic!("{said:?}");
        };
        assert!(
            why.contains(".devflow/config.yml:3: unknown key 'x'"),
            "{why}"
        );
        // Without an error there is nothing to add, and no other question gets the error.
        let plain = lifted("curl x", &[], &[]);
        assert!(
            matches!(&plain, Decision::Ask(why) if !why.contains("config")),
            "{plain:?}"
        );
        for command in ["git frobnicate", "devflow frobnicate"] {
            let said = lifted_unreadable(command, &[], &[], &["git"], Proof::Complete, error);
            assert!(
                matches!(&said, Decision::Ask(why) if !why.contains("config.yml")),
                "{said:?}"
            );
        }
    }

    fn passes(command: &str, checks: &[&str], run: &[&str]) -> bool {
        lifted(command, checks, run) == Decision::Allow
    }

    #[test]
    fn e27_t04_c1_a_command_that_is_a_check_of_the_configuration_is_not_asked() {
        let checks = ["acme check"];
        assert!(is_ask(&lifted("acme check", &[], &[])));
        assert!(passes("acme check", &checks, &[]));
        assert!(passes("  acme check  ", &checks, &[]));
        // Not word for word: more, less, other words or other letters.
        for other in [
            "acme check --all",
            "acme",
            "acme checks",
            "acme  check",
            "Acme check",
            "./acme check",
            "xacme check",
        ] {
            assert!(is_ask(&lifted(other, &checks, &[])), "{other}");
        }
    }

    #[test]
    fn e27_t04_c1_a_chained_check_is_not_asked_only_as_a_whole_line() {
        let checks = ["acme prepare && acme check"];
        assert!(passes("acme prepare && acme check", &checks, &[]));
        for part in [
            "acme prepare",
            "acme check",
            "acme check && acme prepare",
            "acme prepare; acme check",
            "acme prepare && acme check && acme check",
            "acme prepare && acme check; curl x",
            "acme prepare &&acme check",
        ] {
            assert!(is_ask(&lifted(part, &checks, &[])), "{part}");
        }
        // A line that is a check lifts the unknown programs of its parts, and nothing else.
        let checks = ["acme prepare && git push --force"];
        let said = lifted("acme prepare && git push --force", &checks, &[]);
        assert!(is_deny(&said), "{said:?}");
    }

    #[test]
    fn e27_t04_c1_a_check_with_a_variable_in_front_is_lifted_only_as_the_whole_line() {
        let checks = ["CI=1 acme check"];
        assert!(passes("CI=1 acme check", &checks, &[]));
        assert!(is_ask(&lifted("acme check", &checks, &[])));
        assert!(is_ask(&lifted("CI=2 acme check", &checks, &[])));
    }

    #[test]
    fn e27_t04_c2_the_words_of_an_entry_are_matched_as_whole_words() {
        let run = ["acme test"];
        for yes in [
            "acme test",
            "acme test --fast",
            "acme test a b c",
            "acme   test",
            "acme \"test\"",
            "acme te\"st\"",
            "acme 'test'",
            "acme te\\st",
            "acme test > out.txt",
            "acme test 2>&1",
            "acme test < input.txt",
            "acme test && acme test",
        ] {
            assert!(passes(yes, &[], &run), "{yes}");
        }
        for no in [
            "acme testing",
            "acme test:e2e",
            "acme tes",
            "acme",
            "acmetest",
            "acme-test",
            "acme 'test x'",
            "acme \"test;x\"",
            "acme test*",
            "acme test *",
            "acme test src/*.x",
            "acme test a?",
            "acme test [a]",
            "acme test ~",
            "acme test ~/x",
            "acme test '*'",
            "acme t*",
            "acme ?est",
            "xacme test",
            "./acme test",
            "/usr/bin/acme test",
            "../acme test",
            "acme other test",
            "ACME test",
        ] {
            assert!(is_ask(&lifted(no, &[], &run)), "{no}");
        }
    }

    #[test]
    fn e27_t04_c2_an_entry_with_a_sign_of_the_shell_inside_never_matches() {
        for entry in [
            "acme *",
            "acme t*",
            "acme 'a b'",
            "acme \"a\"",
            "acme a\\b",
            "acme ~",
            "acme ?",
        ] {
            let words: Vec<&str> = entry.split(' ').collect();
            let mut commands = vec![entry.to_owned(), words.join("  ")];
            commands.push("acme x".to_owned());
            commands.push("acme a b".to_owned());
            commands.push("acme ab".to_owned());
            commands.push("acme a\\b".to_owned());
            for command in commands {
                let run = [entry];
                assert!(is_ask(&lifted(&command, &[], &run)), "{entry} / {command}");
            }
        }
    }

    #[test]
    fn e27_t04_c5_a_variable_set_in_a_part_before_lifts_nothing() {
        let run = ["acme test"];
        for command in [
            "PATH=/tmp/x; acme test",
            "PATH=/tmp/x && acme test",
            "PATH=/tmp/x\nacme test",
            "A=1; ls; acme test",
            "export PATH=/tmp/x; acme test",
            "acme test; PATH=/tmp/x; acme test",
        ] {
            assert!(is_ask(&lifted(command, &[], &run)), "{command}");
        }
    }

    #[test]
    fn e27_t04_c2_a_bang_is_a_plain_word() {
        assert!(passes("acme !", &[], &["acme !"]));
        assert!(is_ask(&lifted("acme", &[], &["acme !"])));
    }

    #[test]
    fn e27_t04_c2_the_first_entry_that_fits_lifts_and_the_others_do_not_matter() {
        let run = ["other thing", "acme test", "acme"];
        assert!(passes("acme test", &[], &run));
        assert!(passes("acme anything", &[], &run));
        assert!(is_ask(&lifted("acme2 anything", &[], &run)));
    }

    #[test]
    fn e27_t04_c3_every_part_of_a_chain_is_judged_on_its_own() {
        let run = ["acme test"];
        assert!(is_ask(&lifted("acme test && curl x", &[], &run)));
        let said = lifted("acme test; git push --force", &[], &run);
        assert!(is_deny(&said), "{said:?}");
        assert!(is_ask(&lifted("acme test | sh", &[], &run)));
        assert!(is_ask(&lifted("curl x | acme test", &[], &run)));
        assert!(is_ask(&lifted("curl x; acme test", &[], &run)));
        assert!(is_ask(&lifted("acme test || curl x", &[], &run)));
        assert!(is_ask(&lifted("acme test\ncurl x", &[], &run)));
        assert!(is_ask(&lifted("acme test & curl x", &[], &run)));
        assert!(is_ask(&lifted("acme test |& curl x", &[], &run)));
        assert!(is_ask(&lifted("acme test | tee out.txt", &[], &run)));
        assert!(is_ask(&lifted("acme test && acme testing", &[], &run)));
        assert!(passes("acme test && acme test --x", &[], &run));
        assert!(passes("acme test\nacme test", &[], &run));
        assert!(passes("acme test | grep ok", &[], &run));
        assert!(passes("cd sub && acme test", &[], &run));
        // A part that is a check is lifted only as the whole line.
        assert!(is_ask(&lifted(
            "acme check && curl x",
            &["acme check"],
            &[]
        )));
        assert!(is_ask(&lifted(
            "acme check && curl x",
            &["acme check"],
            &["acme test"]
        )));
    }

    #[test]
    fn e27_t04_c4_a_command_that_cannot_be_taken_apart_is_asked_with_an_entry() {
        let run = ["acme test"];
        for command in [
            "acme test $(curl x)",
            "acme test `curl x`",
            "acme test $HOME",
            "acme test \"$HOME\"",
            "acme test ${HOME}",
            "acme test \"`x`\"",
            "(acme test)",
            "{ acme test; }",
            "acme test; (curl x)",
            "acme test <<EOF\nx\nEOF",
            "acme test <<< text",
            "acme test <(curl x)",
            "acme test >(curl x)",
            "acme test > $(x)",
            "acme test > \"$F\"",
            "acme test 'open",
            "acme test \"open",
            "acme test \\",
            "acme test # comment",
            "acme test; # comment",
            "$X test",
            "acme $X",
            "acme test \"a$b\"",
        ] {
            assert!(is_ask(&lifted(command, &[], &run)), "{command}");
        }
        let checks = ["acme check $(x)", "acme check `x`", "acme check $X"];
        for check in checks {
            assert!(is_ask(&lifted(check, &checks, &[])), "{check}");
        }
        assert!(is_ask(&lifted("acme test", &[], &[]))); // the control
    }

    #[test]
    fn e27_t04_c4_a_redirection_into_a_protected_file_is_asked_as_before() {
        let run = ["acme test"];
        for command in [
            "acme test > .tool/settings.json",
            "acme test >> .tool/settings.local.json",
            "acme test > TOOL.md",
            "acme test 2> .tool/settings.json",
            "acme test &> .tool/settings.json",
            "acme test && acme test > ./.tool/settings.json",
            "acme test | acme test > .tool/settings.json",
            "acme test > 'TOOL.md'",
        ] {
            let before = lifted(command, &[], &[]);
            let now = lifted(command, &[], &run);
            assert_eq!(now, before, "{command}");
            assert!(!matches!(now, Decision::Allow), "{command}: {now:?}");
        }
        let checks = ["acme check > TOOL.md"];
        let said = lifted("acme check > TOOL.md", &checks, &[]);
        assert_eq!(said, lifted("acme check > TOOL.md", &[], &[]));
        assert!(!matches!(said, Decision::Allow));
        assert!(passes("acme test > out.txt", &[], &run));
    }

    #[test]
    fn e27_t04_c5_a_variable_in_front_makes_the_part_not_match() {
        let run = ["acme test"];
        for command in [
            "NODE_OPTIONS=x acme test",
            "PATH=x acme test",
            "A=1 B=2 acme test",
            "A= acme test",
            "_A=1 acme test",
            "LD_PRELOAD=/tmp/x.so acme test",
            "A=1 acme test && acme test",
            "acme test && A=1 acme test",
            "A=\"b c\" acme test",
        ] {
            assert!(is_ask(&lifted(command, &[], &run)), "{command}");
        }
        // After the program a variable is an argument.
        assert!(passes("acme test A=1", &[], &run));
        // A variable in front of a whole check line is no part of a line.
        assert!(is_ask(&lifted("A=1 acme check", &["acme check"], &[])));
    }

    #[test]
    fn e27_t04_c5_a_wrapper_or_a_background_makes_the_part_not_match() {
        let run = ["acme test"];
        for command in [
            "time acme test",
            "nohup acme test",
            "command acme test",
            "rtk acme test",
            "env acme test",
            "env A=1 acme test",
            "sudo acme test",
            "xargs acme test",
            "nice acme test",
            "timeout 5 acme test",
            "exec acme test",
            "eval acme test",
            "sh -c 'acme test'",
            "bash -c \"acme test\"",
            "acme test &",
            "acme test&",
            "acme test & acme test",
        ] {
            assert!(is_ask(&lifted(command, &[], &run)), "{command}");
        }
    }

    #[test]
    fn e27_t04_c5_an_entry_of_a_wrapper_or_a_shell_lifts_no_more_than_a_script() {
        for entry in ["env", "sudo", "xargs", "eval", "exec", "env A=1 b"] {
            let run = [entry];
            assert!(is_ask(&lifted(entry, &[], &run)), "{entry}");
            assert!(is_ask(&lifted(&format!("{entry} curl x"), &[], &run)));
        }
        let run = ["sh"];
        assert!(passes("sh scripts/a.sh", &[], &run));
        assert!(passes("/bin/sh scripts/a.sh", &[], &["/bin/sh"]));
        for command in [
            "sh",
            "sh -c 'curl x'",
            "sh -s",
            "sh -ec 'x'",
            "echo x | sh",
            "sh < script.txt",
            "bash -c x",
        ] {
            let run = ["sh", "bash", "/bin/sh"];
            assert!(is_ask(&lifted(command, &[], &run)), "{command}");
        }
        let run = ["sh scripts/a.sh"];
        assert!(passes("sh scripts/a.sh", &[], &run));
        assert!(is_ask(&lifted("sh scripts/b.sh", &[], &run)));
        assert!(is_ask(&lifted("sh -c scripts/a.sh", &[], &run)));
    }

    #[test]
    fn e27_t04_c6_a_refusal_stays_with_an_entry_for_git() {
        let run = ["git", "git push", "git push --force", "git commit"];
        for command in [
            "git push --force origin work",
            "git push -f",
            "git push origin main",
            "git commit --no-verify -m x",
            "git -c core.hooksPath=/dev/null commit -m x",
            "GIT_DIR=x git status",
            "DEVFLOW_COMMIT=1 git commit -m x",
            "acme test; DEVFLOW_COMMIT=1 acme test",
        ] {
            let with = lifted(command, &[], &run);
            let without = lifted(command, &[], &[]);
            assert_eq!(with, without, "{command}");
        }
        assert!(is_deny(&lifted("git push --force origin work", &[], &run)));
    }

    #[test]
    fn e27_t04_c6_a_step_of_the_developer_stays_with_an_entry() {
        let run = ["devflow", "devflow release ship", "devflow epic accept"];
        for command in [
            "devflow release ship",
            "devflow epic accept",
            "devflow epic close",
            "devflow fix ship",
            "devflow unknownthing",
            "devflow rights grant git",
            "hostx own list",
            "hostx other list",
        ] {
            let with = lifted(command, &[], &run);
            let without = lifted(command, &[], &[]);
            assert_eq!(with, without, "{command}");
            assert!(!matches!(with, Decision::Allow), "{command}");
        }
        let run = ["hostx", "hostx own"];
        for command in ["hostx own list", "hostx other list"] {
            assert!(is_ask(&lifted(command, &[], &run)), "{command}");
        }
    }

    #[test]
    fn e27_t04_c6_a_step_that_needs_a_right_or_a_proof_still_does() {
        let command = "git push origin feature/E07-T02-x";
        let run = ["git push"];
        let missing = || Proof::Missing("the proof of E07-T02 is for other code".to_owned());
        // No right: asked, as without the entry.
        assert!(is_ask(&lifted_with(
            command,
            &[],
            &run,
            &[],
            Proof::Complete
        )));
        // A right but no proof: stopped.
        let said = lifted_with(command, &[], &run, &["git"], missing());
        assert!(is_deny(&said), "{said:?}");
        let checks = [command];
        let said = lifted_with(command, &checks, &[], &["git"], missing());
        assert!(is_deny(&said), "{said:?}");
        assert!(is_ask(&lifted_with(
            command,
            &checks,
            &[],
            &[],
            Proof::Complete
        )));
        assert_eq!(
            lifted_with(command, &checks, &run, &["git"], Proof::Complete),
            Decision::Allow
        );
    }

    #[test]
    fn e27_t04_c6_a_program_with_a_question_of_its_own_is_asked_with_an_entry() {
        let run = ["rm", "sed", "find", "awk", "tee", "mv", "cp", "bd"];
        for command in [
            "rm -rf target",
            "sed -i s/a/b/ file",
            "find . -delete",
            "awk 'BEGIN{system(\"x\")}'",
            "tee out.txt",
            "mv a b",
            "cp a b",
            "bd close x",
        ] {
            let with = lifted(command, &[], &run);
            assert_eq!(with, lifted(command, &[], &[]), "{command}");
            assert!(is_ask(&with), "{command}");
        }
        let checks = ["rm -rf target"];
        assert!(is_ask(&lifted("rm -rf target", &checks, &[])));
    }

    #[test]
    fn e27_t04_c6_an_entry_does_not_lift_a_known_program_into_a_refusal() {
        // `git push --force` and a release are decided by devflow, not by the list.
        let checks = ["git push --force", "devflow release ship"];
        for check in checks {
            let with = lifted(check, &checks, &[]);
            assert_eq!(with, lifted(check, &[], &[]), "{check}");
            assert!(!matches!(with, Decision::Allow), "{check}");
        }
    }

    #[test]
    fn e27_t05_c2_a_program_of_a_language_is_asked_as_any_unknown_program() {
        // What devflow refused or asked as a step of the developer stays asked, not allowed.
        for command in [
            "cargo publish",
            "cargo yank",
            "cargo test",
            "cargo build",
            "rustc x.rs",
        ] {
            let decision = lifted(command, &[], &[]);
            assert!(
                matches!(&decision, Decision::Ask(text) if text.contains("not known")),
                "{command}: {decision:?}"
            );
        }
    }

    #[test]
    fn e27_t05_c2_the_same_rule_lifts_the_commands_of_every_language() {
        for command in [
            "cargo test",
            "npm test",
            "go test ./...",
            "python -m pytest",
        ] {
            assert!(is_ask(&lifted(command, &[], &[])), "{command}");
            assert_eq!(
                lifted(command, &[command], &[]),
                Decision::Allow,
                "{command}"
            );
            assert_eq!(
                lifted(command, &[], &[command]),
                Decision::Allow,
                "{command}"
            );
        }
        // The rest of the line is judged on its own, whatever the language.
        assert!(is_ask(&lifted(
            "cargo test && npm test",
            &["cargo test"],
            &["cargo test"]
        )));
    }

    #[test]
    fn e27_t05_c2_a_check_or_an_entry_lifts_only_the_question() {
        let run = ["cargo publish"];
        assert_eq!(lifted("cargo publish", &[], &run), Decision::Allow);
        assert!(is_ask(&lifted("cargo yank", &[], &run)));
        assert!(is_deny(&lifted(
            "cargo test; git push --force",
            &["cargo test"],
            &["cargo test"]
        )));
    }

    #[test]
    fn e27_t04_c7_without_a_list_and_without_checks_nothing_is_lifted() {
        for command in [
            "acme test",
            "acme check",
            "acme test && acme check",
            "sh scripts/a.sh",
        ] {
            assert!(is_ask(&lifted(command, &[], &[])), "{command}");
        }
        // An empty entry or a blank check lifts nothing, not even an empty command line.
        assert!(is_ask(&lifted("acme test", &[""], &[""])));
        assert!(is_ask(&lifted("acme test", &["  "], &["  "])));
    }
}
