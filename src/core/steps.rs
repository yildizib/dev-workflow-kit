//! Whether a step of the agent is allowed, asked or stopped (product document, sections 9 and
//! 10). Every layer asks these functions, so they cannot decide differently. A command that
//! cannot be taken apart is never allowed.

use super::adapter::Protected;
use super::agent::{Decision, Shell};
use super::edits;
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
    /// Asked only for a step that needs a proof.
    pub proof: &'a dyn Fn() -> Proof,
    /// The files that no hand and no redirection of the shell writes: the ones of every tool.
    pub protected: &'a [Protected],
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
    let mut answer = Decision::Allow;
    // The branch that is checked out, as the commands of this line go on changing it.
    let mut branch: Option<String> = context.branch.map(str::to_owned);
    for segment in &segments {
        let here = Context {
            rights: context.rights,
            branch: branch.as_deref(),
            pull_request_base: context.pull_request_base,
            proof: context.proof,
            protected: context.protected,
        };
        let step = classify(segment, &here);
        answer = worse(answer, decide_step(&step, &here));
        if let Some(next) = branch_after(&segment.words) {
            branch = next;
        }
    }
    for target in &targets {
        answer = worse(answer, edits::redirect(target, context.protected));
    }
    answer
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
        return Decision::Ask(format!("`{name}` is not known ({why}), so it is asked."));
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

/// The simple commands of a command line, each as its words. Quotes are taken off, redirections
/// and assignments in front are dropped.
fn split(command: &str) -> Result<(Vec<Segment>, Vec<String>), Apart> {
    let mut segments: Vec<Vec<String>> = Vec::new();
    let mut targets: Vec<String> = Vec::new();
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
                segments.push(std::mem::take(&mut words));
            }
            '&' | '|' => {
                // `2>&1` and `&>` are redirections, not the end of a command.
                if c == '&' && (word.ends_with('>') || chars.peek() == Some(&'>')) {
                    word.push(c);
                    has_word = true;
                    continue;
                }
                end_word(&mut words, &mut word, &mut has_word);
                if chars.peek() == Some(&c) {
                    chars.next();
                }
                segments.push(std::mem::take(&mut words));
            }
            '<' | '>' => {
                if c == '<' && chars.peek() == Some(&'<') {
                    return Err("it has a here document");
                }
                if chars.peek() == Some(&'(') {
                    return Err("it substitutes a process");
                }
                // The word that is being read may be a number, such as the 2 of `2>`.
                if !(has_word && word.chars().all(|d| d.is_ascii_digit())) {
                    end_word(&mut words, &mut word, &mut has_word);
                }
                word.clear();
                has_word = false;
                if chars.peek() == Some(&'>') {
                    chars.next();
                }
                if chars.peek() == Some(&'&') {
                    chars.next();
                    while chars
                        .peek()
                        .is_some_and(|d| d.is_ascii_digit() || *d == '-')
                    {
                        chars.next();
                    }
                    continue;
                }
                // The target of a redirection is not a word of the command.
                while chars.peek().is_some_and(|d| *d == ' ' || *d == '\t') {
                    chars.next();
                }
                let mut quote = None;
                let mut target = String::new();
                while let Some(&d) = chars.peek() {
                    match (quote, d) {
                        (None, ' ' | '\t' | '\n' | ';' | '&' | '|') => break,
                        (None, '\'' | '"') => quote = Some(d),
                        (Some(q), d) if d == q => quote = None,
                        (_, '$' | '`') => return Err("a redirection expands something"),
                        _ => target.push(d),
                    }
                    chars.next();
                }
                // Only what is written to counts; what is read changes nothing.
                if c == '>' && !target.is_empty() {
                    targets.push(target);
                }
            }
            other => {
                has_word = true;
                word.push(other);
            }
        }
    }
    end_word(&mut words, &mut word, &mut has_word);
    segments.push(words);
    segments.retain(|segment| !segment.is_empty());
    let parsed: Result<Vec<Segment>, Apart> = segments.into_iter().map(strip_wrappers).collect();
    Ok((parsed?, targets))
}

/// One simple command: what it sets in the environment, and its words.
#[derive(Debug, Default)]
struct Segment {
    /// The names of the variables that stand in front of the program.
    env: Vec<String>,
    words: Vec<String>,
}

/// Takes away the assignments in front and the programs that only start another one.
fn strip_wrappers(mut words: Vec<String>) -> Result<Segment, Apart> {
    let mut env = Vec::new();
    loop {
        let Some(first) = words.first() else {
            return Ok(Segment { env, words });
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
            words.remove(0);
            continue;
        }
        return Ok(Segment { env, words });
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

fn classify(segment: &Segment, context: &Context<'_>) -> Step {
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
        "gh" => gh(&rest, context),
        "devflow" => devflow(&rest),
        "cargo" => cargo(&rest),
        _ => other(program, &rest),
    }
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
    // `git -C dir` and `gh --repo x` take a value; the common ones are named.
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

fn is_permanent(branch: &str) -> bool {
    PERMANENT.contains(&branch)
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
        | "restore" | "stash" | "merge" | "rebase" | "rev-parse" | "ls-files" | "remote"
        | "fetch" | "cherry-pick" | "reset" | "blame" | "grep" | "describe" | "rev-list"
        | "ls-remote" | "show-ref" | "for-each-ref" | "worktree" | "mv" | "rm" | "clean"
        | "revert" | "cat-file" | "ls-tree" | "merge-base" | "shortlog" | "symbolic-ref"
        | "update-ref" | "hash-object" | "commit-tree" | "read-tree" | "write-tree" | "bisect"
        | "reflog" => {
            let mut found = step(&name);
            if sub == "rebase" && skips_hooks {
                found.blocked = Some("skipping hooks");
            }
            found
        }
        _ => unknown(&name, "this git command has no kind of step yet"),
    }
}

fn gh(rest: &[&str], context: &Context<'_>) -> Step {
    let (Some(group), args) = subcommand(rest) else {
        return step("gh");
    };
    let action = args.iter().copied().find(|arg| !arg.starts_with('-'));
    let name = match action {
        Some(action) => format!("gh {group} {action}"),
        None => format!("gh {group}"),
    };
    let mut found = step(&name);
    match (group, action) {
        ("issue", Some("create")) => found.rights = vec![Right::IssueOpen],
        (
            "issue",
            Some("edit" | "comment" | "reopen" | "transfer" | "pin" | "unpin" | "lock" | "unlock"),
        ) => {
            found.rights = vec![Right::IssueUpdate];
        }
        ("issue", Some("close")) => found.rights = vec![Right::IssueClose],
        ("issue", Some("view" | "list" | "status")) => {}
        ("pr", Some("create")) => {
            found.rights = vec![Right::PullRequestOpen];
            found.needs_proof = true;
        }
        ("pr", Some("edit" | "comment" | "ready" | "review" | "reopen" | "update-branch")) => {
            found.rights = vec![Right::PullRequestUpdate];
        }
        ("pr", Some("close")) => found.rights = vec![Right::PullRequestClose],
        ("pr", Some("merge")) => {
            found.rights = vec![Right::PullRequestMerge];
            found.needs_proof = true;
            match context.pull_request_base {
                Some("main" | "gh-pages") => {
                    found.developer = Some("merging into `main` and `gh-pages`");
                }
                // What it merges into must be known, or it could be one of them.
                None => {
                    found.developer =
                        Some("the branch that the pull request merges into is not known");
                }
                Some(_) => {}
            }
        }
        ("pr", Some("view" | "list" | "status" | "diff" | "checks")) => {}
        ("release", Some("view" | "list" | "download")) => {}
        ("release", _) => found.developer = Some("releases"),
        ("repo", Some("view" | "list" | "clone")) => {}
        ("auth", Some("status")) => {}
        ("run", Some("view" | "list" | "watch")) => {}
        ("api", _) => return unknown("gh api", "a call of the API can write anything"),
        _ => return unknown(&name, "this tracker command has no kind of step yet"),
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

fn cargo(rest: &[&str]) -> Step {
    let (sub, _) = subcommand(rest);
    let name = sub.map_or("cargo".to_owned(), |sub| format!("cargo {sub}"));
    let mut found = step(&name);
    if matches!(sub, Some("publish" | "yank" | "owner" | "login" | "logout")) {
        found.developer = Some("it publishes or changes the registry");
    }
    found
}

/// Programs that read, or that build and test here. Anything else is not known.
const HARMLESS: [&str; 34] = [
    "ls", "cat", "head", "tail", "wc", "grep", "rg", "sort", "uniq", "diff", "echo", "printf",
    "pwd", "cd", "true", "false", "test", "[", "sleep", "date", "which", "rustc", "rustfmt",
    "mkdir", "touch", "cut", "tr", "jq", "basename", "dirname", "realpath", "stat", "file", "tree",
];

fn other(program: &str, rest: &[&str]) -> Step {
    let name = program.to_owned();
    match program {
        "sed" | "awk" | "find" | "rm" | "cp" | "mv" | "tee" | "bd" => {
            let writes = rest.iter().any(|arg| {
                *arg == "-i"
                    || arg.starts_with("-i") && program == "sed"
                    || *arg == "--in-place"
                    || ["-delete", "-exec", "-execdir", "-ok", "-fprint"].contains(arg)
            });
            if program == "sed" || program == "find" || program == "awk" {
                return match writes || rest.iter().any(|arg| arg.contains("system(")) {
                    true => unknown(&name, "it can write or run something"),
                    false => step(&name),
                };
            }
            unknown(&name, "it changes files or a tracker")
        }
        _ if HARMLESS.contains(&program) => step(&name),
        _ => unknown(&name, "no kind of step is known for this program"),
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
            proof: &proven,
            protected: &FILES_OF_A_TOOL,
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
        for command in [
            "gh issue create --title x",
            "devflow task start E07-T02",
            "devflow epic start E08",
        ] {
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
            "gh issue close 4",
            &["issue:open"],
            feature,
            Proof::Complete
        )));
        assert_eq!(
            decide_with(
                "gh issue close 4",
                &["issue:close"],
                feature,
                Proof::Complete
            ),
            Decision::Allow
        );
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
        for command in [
            "gh api -X POST repos/x/y/issues",
            "gh gist create f",
            "git frobnicate",
            "devflow frobnicate",
            "curl x",
        ] {
            assert!(
                is_ask(&decide_with(command, &all(), feature, Proof::Complete)),
                "{command}"
            );
        }
        // Reading needs no right.
        for command in [
            "gh pr view 3",
            "gh issue list",
            "git log --oneline",
            "devflow status",
            "devflow sync status",
            "cargo test",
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
            "gh release create v1",
            "devflow rights grant git",
            "devflow secrets allow x y",
            "devflow epic start --approved",
            "devflow plan change --approved reason",
            "devflow init",
            "devflow epic accept",
            "cargo publish",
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
        // A merge into `main` is the developer's, whatever is granted.
        let rights = rights(&all());
        let complete = || Proof::Complete;
        let context = Context {
            rights: &rights,
            branch: feature,
            pull_request_base: Some("main"),
            proof: &complete,
            protected: &FILES_OF_A_TOOL,
        };
        assert!(
            matches!(decide(&Shell { command: "gh pr merge 4 --squash" }, &context), Decision::Ask(text) if text.contains("`main` and `gh-pages`"))
        );
        let context = Context {
            rights: &rights,
            branch: feature,
            pull_request_base: Some("develop"),
            proof: &complete,
            protected: &FILES_OF_A_TOOL,
        };
        assert_eq!(
            decide(
                &Shell {
                    command: "gh pr merge 4 --squash"
                },
                &context
            ),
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
            "cargo test 2> .git/devflow/rights",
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
            "cargo test > /tmp/out.txt 2>&1",
            "cargo test 2>/dev/null",
            "echo x > src/docs/plan/E01-a/proofs/T01.md",
            "echo x > sub/TOOL.md",
            "echo x > ../outside/.devflow/version",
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
            proof: &proven,
            protected: &FILES_OF_A_TOOL,
        };
        let shell = Shell {
            command: "git push --force",
        };
        assert!(matches!(decide(&shell, &context), Decision::Block(_)));
        let shell = Shell { command: "ls" };
        assert_eq!(decide(&shell, &context), Decision::Allow);
    }
}
