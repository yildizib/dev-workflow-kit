//! Only what is typed after a question answers it.

use std::io;
use std::process::Output;

use crate::repository::{Step, Then};
use crate::task_start::TASKS;
use crate::task_verify::{read, started_with, tests};

fn said(output: &Output) -> (Option<i32>, String) {
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    (
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    )
}

/// The answer to the next question.
fn answer(text: &str) -> Step<'_> {
    Step {
        on: "",
        then: Then::Type(text),
    }
}

#[test]
fn e25_t07_c1_what_is_typed_during_the_full_qa_answers_nothing_of_fix_ship() -> io::Result<()> {
    let early = || Step {
        on: "The full QA of the hotfix:",
        then: Then::Type("yes\nhere\n"),
    };
    let run = |name: &str, steps: &[Step]| -> io::Result<(Option<i32>, String, String)> {
        let dir = crate::fix::packaged_hotfix(name)?;
        let mut env = crate::release::gh_env(&dir).to_vec();
        env.push(("DEVFLOW_RUN_WAIT", "0".to_owned()));
        let program = env!("CARGO_BIN_EXE_devflow");
        let args = ["fix", "ship", "1.0.1"];
        let (code, text) = said(&dir.steps_in_terminal(program, &args, steps, "", &env)?);
        Ok((code, text, crate::task_pull_request::calls(&dir)))
    };
    // The early `yes` does not ship: the command waits, and the answer is `no`.
    let (code, text, log) = run("ahead-fix-no", &[early(), answer("no\n")])?;
    assert_ne!(code, Some(0), "{text}");
    assert!(text.contains("1.0.1 was not shipped"), "{text}");
    assert!(!log.contains("pr|create"), "{log}");
    // The early `here` does not say where the packages are built.
    let steps = [early(), answer("yes\n"), answer("host\n")];
    let (_, text, log) = run("ahead-fix-host", &steps)?;
    assert!(text.contains("waiting for the run 101"), "{text}");
    assert!(log.contains("workflow|run"), "{log}");
    Ok(())
}

#[test]
fn e25_t07_c2_every_other_question_of_the_developer_waits_for_a_new_answer() -> io::Result<()> {
    let manual = TASKS.replace("C2 [epic]: The card", "C2 [manual]: The card");
    let green = [
        ("a::e02_t01_c1_refuses", "ok"),
        ("a::e02_t01_c2_shows", "ok"),
    ];
    let task = started_with("ahead-task", &tests(&green), &manual)?;
    crate::task_finish::verify(&task)?;
    let epic = crate::epic_accept::ready("ahead-epic", false)?;
    let release = crate::release::on_the_host_project("ahead-release")?;
    let rights = crate::rights::project("ahead-rights")?;
    for (dir, args, refused) in [
        (&task, &["task", "finish"][..], "not answered with yes"),
        (&epic, &["epic", "accept"], "not accepted"),
        (&release, &["release", "ship"], "was not shipped"),
        (&rights, &["rights", "grant", "git"], "Nothing was changed"),
    ] {
        let env = crate::release::gh_env(dir);
        let output = dir.devflow_typed_ahead(args, "yes\nyes\n", vec![answer("no\n")], &env)?;
        let (code, text) = said(&output);
        assert_ne!(code, Some(0), "{args:?}: {text}");
        assert!(text.contains(refused), "{args:?}: {text}");
    }
    // The question about the place of the packages is a question of its own.
    let steps = vec![answer("yes\n"), answer("host\n")];
    let mut env = crate::release::gh_env(&release).to_vec();
    env.push(("DEVFLOW_RUN_WAIT", "0".to_owned()));
    let output = release.devflow_typed_ahead(&["release", "ship"], "yes\nhere\n", steps, &env)?;
    let (_, text) = said(&output);
    assert!(text.contains("waiting for the run 101"), "{text}");
    Ok(())
}

/// `stty` that shows when the terminal is set for the reading of what was typed ahead, and gives
/// time to type into that moment.
const SLOW_STTY: &str = "#!/bin/sh
/bin/stty \"$@\" || exit
case \"$*\" in *-icanon*) echo DROPPING > /dev/tty; sleep 1 ;; esac
";

/// The state of the terminal without the mark that the kernel of macOS sets by itself when the
/// terminal goes back to whole lines, and removes at the next read. It is no setting.
fn settings(state: &str) -> String {
    const PENDIN: u32 = 0x2000_0000;
    let part = |part: &str| {
        let flags = part.strip_prefix("lflag=");
        match flags.and_then(|flags| u32::from_str_radix(flags, 16).ok()) {
            Some(flags) => format!("lflag={:x}", flags & !PENDIN),
            None => part.to_owned(),
        }
    };
    state.split(':').map(part).collect::<Vec<_>>().join(":")
}

#[test]
fn e25_t07_c3_the_terminal_is_as_before_after_an_answer_and_after_ctrl_c() -> io::Result<()> {
    for (name, on, typed, slow) in [
        ("ahead-state-answer", "", "no\n", false),
        ("ahead-state-stopped", "", "\u{3}", false),
        ("ahead-state-dropping", "DROPPING", "\u{3}", true),
    ] {
        let dir = crate::rights::project(name)?;
        let rights = crate::rights::show(&dir)?;
        let steps = vec![Step {
            on,
            then: Then::Type(typed),
        }];
        if slow {
            dir.script("bin/stty", SLOW_STTY)?;
        }
        let env = crate::release::gh_env(&dir);
        let args = ["rights", "grant", "git"];
        let (code, text) = said(&dir.devflow_typed_ahead(&args, "yes\n", steps, &env)?);
        assert_ne!(code, Some(0), "{name}: {text}");
        let before = read(&dir, ".git/tty-before")?;
        assert!(!before.trim().is_empty(), "{name}");
        let after = read(&dir, ".git/tty-after")?;
        assert_eq!(settings(&after), settings(&before), "{name}: {text}");
        assert_eq!(crate::rights::show(&dir)?, rights, "{name}");
    }
    Ok(())
}
