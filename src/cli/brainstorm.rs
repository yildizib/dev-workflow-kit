//! `devflow brainstorm`: one file per topic, from its question to its end.

use std::path::Path;

use super::documents::{Answer, today};
use crate::adapters::git::Repository;
use crate::adapters::project_files::{self, Topic};
use crate::core::kit::{BRAINSTORMS, PLAN};
use crate::formats::brainstorm::{self, End};
use crate::formats::terms::is_name;

/// Writes the file of a new topic.
pub fn new(dir: &Path, topic: &str) -> Answer {
    if !is_name(topic) {
        return Ok(Err(format!(
            "'{topic}' cannot be the name of a file. A topic has only ASCII letters, digits and \
             '-', for example card-payment."
        )));
    }
    let root = Repository::find(dir)?.root;
    let topics = project_files::topics(&root)?;
    let is_same = |other: &&Topic| brainstorm::topic(&other.name) == Some(topic);
    // After its end a topic can come up again on another day.
    let open = topics.iter().filter(is_same).find(|other| is_open(other));
    if let Some(open) = open {
        let file = project_files::topic_file(&open.name);
        return Ok(Err(format!(
            "{file} has this topic already, and it is open."
        )));
    }
    let file = project_files::topic_file(&format!("{}-{topic}", today(&root)?));
    if !project_files::create(&root, &file, &brainstorm::frame(topic))? {
        return Ok(Err(format!("{file} exists already and stays as it is.")));
    }
    Ok(Ok(format!(
        "Written: {file}\n\nNext step: fill it in, and ask the developer the open questions until \
         none is left. Then close it: `devflow brainstorm close {topic} planned <epic IDs>` or \
         `... {topic} dropped <reason>`.\n"
    )))
}

/// Shows the open topics with their questions, and the closed ones with their end.
pub fn list(dir: &Path) -> Answer {
    let root = Repository::find(dir)?.root;
    let topics = project_files::topics(&root)?;
    if topics.is_empty() {
        return Ok(Ok(format!(
            "No topic in {BRAINSTORMS} yet. `devflow brainstorm new <topic>` starts one.\n"
        )));
    }
    let width = topics.iter().map(|topic| topic.name.len()).max();
    let width = width.unwrap_or_default();
    let (mut open, mut closed) = (String::new(), String::new());
    for Topic { name, text } in &topics {
        let (list, state) = match brainstorm::end(text) {
            Ok(Some(end)) => (&mut closed, end.to_owned()),
            Ok(None) => (&mut open, questions(text)),
            Err(problem) => (&mut open, problem),
        };
        *list += &format!("  {name:width$}  {state}\n");
    }
    let or_none = |list: String| {
        if list.is_empty() {
            "  none\n".into()
        } else {
            list
        }
    };
    Ok(Ok(format!(
        "Open:\n{}\nClosed:\n{}",
        or_none(open),
        or_none(closed)
    )))
}

/// Writes down how the topic ended. `topic` is its name with or without the date.
pub fn close(dir: &Path, topic: &str, end: &End) -> Answer {
    let root = Repository::find(dir)?.root;
    let mut topics = project_files::topics(&root)?;
    topics.retain(|other| other.name == topic || brainstorm::topic(&other.name) == Some(topic));
    if topics.is_empty() {
        return Ok(Err(format!(
            "there is no topic '{topic}'. `devflow brainstorm list` shows all."
        )));
    }
    topics.retain(is_open);
    let [Topic { name, text }] = &topics[..] else {
        return Ok(Err(match topics.is_empty() {
            true => format!(
                "'{topic}' is not open. `devflow brainstorm list` shows how it ended, or what is \
                 wrong with its status."
            ),
            false => format!("'{topic}' is open more than once. Name it with its date."),
        }));
    };
    let file = project_files::topic_file(name);
    match brainstorm::questions(text) {
        None => {
            return Ok(Err(format!(
                "{file} has no part '## Open questions', so nobody knows whether one is left."
            )));
        }
        Some(left) if !left.is_empty() => {
            return Ok(Err(format!(
                "{file} has open questions. Ask the developer, write down the answer and mark the \
                 question with `- [x]`:\n  {}",
                left.join("\n  ")
            )));
        }
        Some(_) => {}
    }
    if let End::Planned(epics) = end {
        let Some(plan) = project_files::plan(&root)? else {
            return Ok(Err(format!(
                "{PLAN} does not exist yet, so no epic can come from '{topic}'. `devflow plan new` \
                 writes it; then write the epics into it, and close the topic."
            )));
        };
        let planned: Vec<_> = plan.releases.iter().flat_map(|r| &r.epics).collect();
        let unknown = epics
            .iter()
            .filter(|id| planned.iter().all(|epic| epic.id != **id));
        let unknown: Vec<_> = unknown.map(ToString::to_string).collect();
        if !unknown.is_empty() {
            return Ok(Err(format!(
                "not in {PLAN}: {}. Write the epics into the plan first.",
                unknown.join(", ")
            )));
        }
    }
    project_files::change(&root, &file, &brainstorm::close(text, end, &today(&root)?))?;
    let next = match project_files::exists(&root, PLAN)? {
        true => "`devflow plan check` shows whether the plan is complete",
        false => "`devflow plan new` starts the plan, when no other topic is open",
    };
    Ok(Ok(format!("Closed: {file}\n\nNext step: {next}.\n")))
}

fn is_open(topic: &Topic) -> bool {
    brainstorm::end(&topic.text) == Ok(None)
}

fn questions(text: &str) -> String {
    match brainstorm::questions(text).map(|questions| questions.len()) {
        None => "no part '## Open questions'".to_owned(),
        Some(0) => "no open question: it can be closed".to_owned(),
        Some(1) => "1 open question".to_owned(),
        Some(number) => format!("{number} open questions"),
    }
}
