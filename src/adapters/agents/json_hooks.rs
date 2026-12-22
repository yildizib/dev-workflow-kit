//! The hooks of devflow in the JSON file of a tool whose hooks are kept the way Claude Code keeps
//! them (`{"hooks": {Event: [{matcher, hooks: [{type, command}]}]}}`). Only its own entries are written
//! and taken away; whatever else the file holds stays as it is.

use std::collections::BTreeMap;

use crate::core::adapter::{Incoming, Request, Who};
use crate::core::agent::{Decision, Event};
use crate::formats::json::{self, Json};

/// The text of a field of an event, trimmed; `None` when it is missing or empty.
pub fn text_of<'a>(event: &'a Json, name: &str) -> Option<&'a str> {
    let found = event.get(name).and_then(Json::as_str);
    found.map(str::trim).filter(|text| !text.is_empty())
}

/// The session and the model of an event of the format that Claude Code and Codex share.
pub fn who(event: &Json) -> Option<Who> {
    Some(Who {
        session: text_of(event, "session_id")?.to_owned(),
        model: text_of(event, "model")?.to_owned(),
    })
}

/// What an event says apart from its tool, which the adapter reads itself.
pub fn read(
    input: &str,
    request: impl Fn(&str, Option<&Json>) -> Request,
) -> Result<Incoming, String> {
    let event = json::read(input)?;
    Ok(Incoming {
        folder: text_of(&event, "cwd").map(str::to_owned),
        who: who(&event),
        request: text_of(&event, "tool_name").map(|tool| request(tool, event.get("tool_input"))),
        stopped_before: matches!(event.get("stop_hook_active"), Some(Json::Bool(true))),
    })
}

/// The answer to the question before a tool runs.
pub fn decision_text(decision: &Decision) -> String {
    let (word, why) = match decision {
        Decision::Allow => (
            "allow",
            "devflow: the step is within the rights that were granted.",
        ),
        Decision::Ask(why) => ("ask", why.as_str()),
        Decision::Block(why) => ("deny", why.as_str()),
    };
    format!(
        "{{\"hookSpecificOutput\":{{\"hookEventName\":\"PreToolUse\",\"permissionDecision\":\"{word}\",\"permissionDecisionReason\":\"{}\"}}}}\n",
        json::escape(why)
    )
}

/// The answer that adds text to what the agent knows.
pub fn context_text(event: Event, text: &str) -> String {
    let name = match event {
        Event::SessionStart => "SessionStart",
        Event::SessionEnd => "SessionEnd",
        Event::BeforeTool => "PreToolUse",
        Event::AfterTool => "PostToolUse",
        Event::Stop => "Stop",
    };
    format!(
        "{{\"hookSpecificOutput\":{{\"hookEventName\":\"{name}\",\"additionalContext\":\"{}\"}}}}\n",
        json::escape(text)
    )
}

/// The answer with which the agent is held back from stopping.
pub fn hold_back_text(reason: &str) -> String {
    format!(
        "{{\"decision\":\"block\",\"reason\":\"{}\"}}\n",
        json::escape(reason)
    )
}

/// The hooks of a tool as its file holds them: the event, the tools it is about (all when none),
/// and the hook of devflow; and where the program of the project lies, seen from the tool.
pub struct Spec {
    pub events: &'static [(&'static str, Option<&'static str>, &'static str)],
    pub program: &'static str,
    /// What follows the name of the event in the command: the name of the tool, when the hook
    /// has to know whose events it reads.
    pub suffix: &'static str,
}

fn command(spec: &Spec, name: &str) -> String {
    format!("{}{name}{}", spec.program, spec.suffix)
}

fn is_ours(spec: &Spec, command: &str) -> bool {
    command.starts_with(spec.program)
}

fn text(value: &str) -> Json {
    Json::String(value.to_owned())
}

fn object(pairs: Vec<(&str, Json)>) -> Json {
    Json::Object(
        pairs
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

/// The entry of one event, as Claude Code reads it.
fn entry(spec: &Spec, matcher: Option<&str>, name: &str) -> Json {
    let hook = object(vec![
        ("type", text("command")),
        ("command", text(&command(spec, name))),
    ]);
    let mut pairs = vec![("hooks", Json::Array(vec![hook]))];
    if let Some(matcher) = matcher {
        pairs.push(("matcher", text(matcher)));
    }
    object(pairs)
}

/// The hooks of an entry of the file.
fn hooks_of(entry: &Json) -> &[Json] {
    match entry.get("hooks") {
        Some(Json::Array(hooks)) => hooks,
        _ => &[],
    }
}

fn command_of(hook: &Json) -> &str {
    hook.get("command")
        .and_then(Json::as_str)
        .unwrap_or_default()
}

fn has_ours(spec: &Spec, entry: &Json) -> bool {
    hooks_of(entry)
        .iter()
        .any(|hook| is_ours(spec, command_of(hook)))
}

/// The file as an object; what is not one is refused, and never overwritten.
fn parse(file: Option<&str>) -> Result<BTreeMap<String, Json>, String> {
    let Some(file) = file else {
        return Ok(BTreeMap::new());
    };
    match json::read(file)? {
        Json::Object(map) => Ok(map),
        _ => Err("it is not a JSON object".to_owned()),
    }
}

fn lists(root: &mut BTreeMap<String, Json>) -> Result<&mut BTreeMap<String, Json>, String> {
    let hooks = root
        .entry("hooks".to_owned())
        .or_insert_with(|| Json::Object(BTreeMap::new()));
    match hooks {
        Json::Object(map) => Ok(map),
        _ => Err("`hooks` is not an object".to_owned()),
    }
}

/// The file with the hooks of devflow, as they should be. A second run gives the same text.
pub fn install(spec: &Spec, file: Option<&str>) -> Result<String, String> {
    let mut root = parse(file)?;
    let events = lists(&mut root)?;
    for &(event, matcher, name) in spec.events {
        let list = events
            .entry(event.to_owned())
            .or_insert_with(|| Json::Array(Vec::new()));
        let Json::Array(entries) = list else {
            return Err(format!("`hooks.{event}` is not a list"));
        };
        let wanted = entry(spec, matcher, name);
        match entries.iter().position(|one| has_ours(spec, one)) {
            // Its own entry is replaced where it stands.
            Some(at)
                if hooks_of(&entries[at])
                    .iter()
                    .all(|hook| is_ours(spec, command_of(hook))) =>
            {
                entries[at] = wanted;
            }
            // Beside the hooks of the project: only its own is taken out, and the entry follows.
            Some(at) => {
                if let Some(Json::Object(own)) = entries.get_mut(at)
                    && let Some(Json::Array(hooks)) = own.get_mut("hooks")
                {
                    hooks.retain(|hook| !is_ours(spec, command_of(hook)));
                }
                entries.push(wanted);
            }
            None => entries.push(wanted),
        }
    }
    Ok(json::write(&Json::Object(root)))
}

/// The file without the hooks of devflow; what is left of them in the file stays.
pub fn remove(spec: &Spec, file: &str) -> Result<String, String> {
    let mut root = parse(Some(file))?;
    if root.contains_key("hooks") {
        let events = lists(&mut root)?;
        for &(event, _, _) in spec.events {
            let Some(Json::Array(entries)) = events.get_mut(event) else {
                continue;
            };
            for one in entries.iter_mut() {
                if let Json::Object(own) = one
                    && let Some(Json::Array(hooks)) = own.get_mut("hooks")
                {
                    hooks.retain(|hook| !is_ours(spec, command_of(hook)));
                }
            }
            // An entry that only held ours is gone with them.
            entries.retain(|one| !hooks_of(one).is_empty() || one.get("hooks").is_none());
            if entries.is_empty() {
                events.remove(event);
            }
        }
        if events.is_empty() {
            root.remove("hooks");
        }
    }
    Ok(json::write(&Json::Object(root)))
}

/// The events whose hook of devflow is missing or not as it should be.
pub fn missing(spec: &Spec, file: Option<&str>) -> Result<Vec<&'static str>, String> {
    let root = parse(file)?;
    let mut gone = Vec::new();
    for &(event, matcher, name) in spec.events {
        let wanted = entry(spec, matcher, name);
        let found = match root.get("hooks").and_then(|hooks| hooks.get(event)) {
            Some(Json::Array(entries)) => entries.iter().any(|one| one == &wanted),
            _ => false,
        };
        if !found {
            gone.push(event);
        }
    }
    Ok(gone)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: Spec = Spec {
        events: &[
            ("PreToolUse", None, "pre-tool-use"),
            ("PostToolUse", Some("Bash"), "post-tool-use"),
            ("Stop", None, "stop"),
            ("SessionStart", None, "session-start"),
            ("SessionEnd", None, "session-end"),
        ],
        program: "\"$CLAUDE_PROJECT_DIR\"/.devflow/bin/devflow hook ",
        suffix: "",
    };

    fn install(file: Option<&str>) -> Result<String, String> {
        super::install(&SPEC, file)
    }

    fn remove(file: &str) -> Result<String, String> {
        super::remove(&SPEC, file)
    }

    fn missing(file: Option<&str>) -> Result<Vec<&'static str>, String> {
        super::missing(&SPEC, file)
    }

    const MINE: &str = r#"{
  "model": "x",
  "permissions": {"allow": ["Bash(ls)"]},
  "hooks": {
    "PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "my-lint"}]}],
    "Notification": [{"hooks": [{"type": "command", "command": "notify"}]}]
  }
}"#;

    #[test]
    fn e07_t07_c1_the_hooks_are_written_beside_what_is_there_and_a_second_run_changes_nothing() {
        let fresh = install(None).unwrap();
        for &(event, _, name) in SPEC.events {
            assert!(fresh.contains(&format!("\"{event}\"")), "{event}");
            assert!(
                fresh.contains(&format!(
                    "\"$CLAUDE_PROJECT_DIR\\\"/.devflow/bin/devflow hook {name}"
                )) || fresh.contains(&format!("devflow hook {name}")),
                "{name}"
            );
        }
        assert_eq!(install(Some(&fresh)).unwrap(), fresh);
        assert!(missing(Some(&fresh)).unwrap().is_empty());
        assert_eq!(missing(None).unwrap().len(), 5);

        let with = install(Some(MINE)).unwrap();
        let value = json::read(&with).unwrap();
        // What was there stays, in its places.
        assert_eq!(value.get("model").and_then(Json::as_str), Some("x"));
        assert!(value.get("permissions").is_some());
        assert!(
            value
                .get("hooks")
                .and_then(|hooks| hooks.get("Notification"))
                .is_some()
        );
        let pre = value
            .get("hooks")
            .and_then(|hooks| hooks.get("PreToolUse"))
            .cloned();
        let Some(Json::Array(pre)) = pre else {
            panic!("{with}");
        };
        assert_eq!(pre.len(), 2);
        assert_eq!(command_of(&hooks_of(&pre[0])[0]), "my-lint");
        assert!(is_ours(&SPEC, command_of(&hooks_of(&pre[1])[0])));
        assert_eq!(install(Some(&with)).unwrap(), with);
        assert!(missing(Some(&with)).unwrap().is_empty());
    }

    #[test]
    fn e07_t07_c1_only_its_own_entries_are_taken_away() {
        let with = install(Some(MINE)).unwrap();
        let without = remove(&with).unwrap();
        assert_eq!(json::read(&without).unwrap(), json::read(MINE).unwrap());
        // A file that only had the hooks of devflow is an empty object, and a hook of the project
        // that stands in the same entry stays.
        assert_eq!(remove(&install(None).unwrap()).unwrap(), "{}\n");
        let mixed = r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"mine"},{"type":"command","command":"\"$CLAUDE_PROJECT_DIR\"/.devflow/bin/devflow hook stop"}]}]}}"#;
        let installed = install(Some(mixed)).unwrap();
        let kept = remove(&installed).unwrap();
        assert!(
            kept.contains("\"mine\"") && !kept.contains("devflow hook"),
            "{kept}"
        );
        assert!(installed.contains("\"mine\""), "{installed}");
        assert_eq!(install(Some(&installed)).unwrap(), installed);
    }

    #[test]
    fn e07_t07_c1_a_file_that_is_not_understood_is_refused_and_never_overwritten() {
        for bad in [
            "not json",
            "[]",
            "{\"hooks\":[]}",
            "{\"hooks\":{\"Stop\":{}}}",
        ] {
            assert!(install(Some(bad)).is_err(), "{bad}");
        }
        assert!(remove("[1]").is_err());
        assert!(missing(Some("{")).is_err());
        // A file without hooks has nothing to take away.
        assert_eq!(
            remove("{\"model\":\"x\"}").unwrap(),
            "{\n  \"model\": \"x\"\n}\n"
        );
    }
}
