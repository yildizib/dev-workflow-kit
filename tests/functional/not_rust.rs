//! A project that is not written in Rust: shell scripts only, and the flow with its own tools.

use std::fs;
use std::io;

use crate::epic_start::{FOLDER, PLAN, TAG, start};
use crate::epic_verify::verified;
use crate::hook_branches::git;
use crate::hook_tool::{shell, try_answer};
use crate::init::init;
use crate::repository::TempDir;
use crate::task_start::run;

const CONFIG: &str = "\
setup: sh scripts/setup.sh
checks:
  format: sh scripts/format.sh
  lint: sh scripts/lint.sh
  tests: sh scripts/test.sh unit
  functional: sh scripts/test.sh functional
not_applicable:
  unused_imports: shell scripts have no imports
  compile: shell scripts are not compiled
  build: nothing is built
  architecture: the project has one folder of code
  screen: it is a command-line tool
  end_to_end: the functional tests are the whole of it
  coverage: no tool measures shell scripts
  dependency_scan: it has no dependencies
run:
  - sh scripts/demo.sh
";

/// Writes `passed <name>` or `failed <name>` for each script of a folder of tests.
const TEST: &str = "\
#!/bin/sh
[ \"$1\" = unit ] || [ -f .setup-done ] || { echo 'setup did not run'; exit 2; }
status=0
for file in tests/$1/*.sh; do
  name=$(basename \"$file\" .sh)
  if sh \"$file\"; then echo \"passed $name\"; else echo \"failed $name\"; status=1; fi
done
exit $status
";

const FORMAT: &str = "\
#!/bin/sh
if grep -rn '[[:space:]]$' src tests scripts; then echo 'trailing space'; exit 1; fi
";

const LINT: &str = "\
#!/bin/sh
for file in src/*.sh tests/*/*.sh scripts/*.sh; do sh -n \"$file\" || exit 1; done
";

const CARD_WRONG: &str = "\
#!/bin/sh
case \"$1\" in
  check) exit 0 ;;
  show) echo \"**** $(echo \"$2\" | cut -c13-16)\" ;;
esac
";

const CARD_RIGHT: &str = "\
#!/bin/sh
case \"$1\" in
  check) case \"$2\" in *[!0-9]*|'') exit 1 ;; esac; [ ${#2} -eq 16 ] ;;
  show) echo \"**** $(echo \"$2\" | cut -c13-16)\" ;;
esac
";

const REFUSES: &str = "#!/bin/sh\nsh src/card.sh check abc && exit 1\nexit 0\n";
const SHOWS: &str = "#!/bin/sh\n[ \"$(sh src/card.sh show 4242424242424242)\" = '**** 4242' ]\n";

const TASKS: &str = "\
# E02 payment: tasks

## T01 card
status: planned | issue: | branch: | pr: | depends: none
Goal: A card is saved.
- [ ] E02-T01-C1: A card with letters is refused.
- [ ] E02-T01-C2 [epic]: The card is shown with its last four digits.
Out of scope: deleting it
Documents: none
";

/// Writes a file of the project, with its folders.
fn write(dir: &TempDir, file: &str, text: &str) -> io::Result<()> {
    let path = dir.path().join(file);
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, text)
}

/// Stages everything and commits with the hooks on.
fn commit(dir: &TempDir, message: &str) -> io::Result<()> {
    dir.git(&["add", "--all"])?;
    let output = git(dir, &["commit", "--quiet", &format!("--message={message}")])?;
    assert!(output.status.success(), "{message}: {output:?}");
    Ok(())
}

fn devflow(dir: &TempDir, args: &[&str]) -> io::Result<(Option<i32>, String)> {
    let output = dir.devflow_with_name(dir.path(), args)?;
    let text = [&output.stdout[..], &output.stderr[..]].concat();
    Ok((
        output.status.code(),
        String::from_utf8_lossy(&text).into_owned(),
    ))
}

/// The answer of the hook before a shell command.
fn asked(dir: &TempDir, command: &str) -> io::Result<String> {
    Ok(try_answer(dir, &shell(dir, command))?.0)
}

#[test]
fn e27_t07_c1_a_project_of_shell_scripts_goes_through_the_whole_flow() -> io::Result<()> {
    let dir = TempDir::new("not-rust")?;
    let (output, _) = init(&dir)?;
    assert_eq!(output.status.code(), Some(0), "{output:?}");

    // The plan and the scripts of the project are on `develop`, as a fixture.
    write(&dir, ".devflow/config.yml", CONFIG)?;
    write(&dir, "docs/plan/plan.md", PLAN)?;
    write(&dir, "scripts/setup.sh", "#!/bin/sh\ntouch .setup-done\n")?;
    write(&dir, "scripts/test.sh", TEST)?;
    write(&dir, "scripts/format.sh", FORMAT)?;
    write(&dir, "scripts/lint.sh", LINT)?;
    write(
        &dir,
        "scripts/demo.sh",
        "#!/bin/sh\nsh src/card.sh show \"$1\"\n",
    )?;
    write(&dir, "src/card.sh", CARD_WRONG)?;
    write(
        &dir,
        "tests/unit/e02_t01_c1_a_card_with_letters_is_refused.sh",
        REFUSES,
    )?;
    write(
        &dir,
        "tests/functional/e02_t01_c2_the_card_is_shown.sh",
        SHOWS,
    )?;
    // The criterion of the epic itself has its own test since E28-T02.
    write(
        &dir,
        "tests/functional/e02_c1_a_card_is_saved.sh",
        "#!/bin/sh\nsh src/card.sh check 4242424242424242\n",
    )?;
    dir.commit_all()?;

    // The epic: the frames, filled in, and the approval.
    let (code, text) = start(&dir, &["E02"])?;
    assert_eq!(code, Some(0), "{text}");
    let epic = dir.path().join(FOLDER).join("epic.md");
    let text = fs::read_to_string(&epic)?;
    let heading = "## Epic criteria\n";
    let filled = text.replace(heading, &format!("{heading}\n- E02-C1: A card is saved.\n"));
    fs::write(&epic, filled)?;
    write(&dir, &format!("{FOLDER}/tasks.md"), TASKS)?;
    let (code, text) = start(&dir, &["--approved", TAG])?;
    assert_eq!(code, Some(0), "{text}");

    // The red test comes first. The commit goes through the hooks and their checks.
    let (code, text) = run(&dir, &["task", "start", "E02-T01"])?;
    assert_eq!(code, Some(0), "{text}");
    commit(&dir, "E02-T01: Test that a card with letters is refused")?;
    let (code, text) = run(&dir, &["task", "verify"])?;
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("E02-T01-C1 is red"), "{text}");
    assert!(
        text.contains("e02_t01_c1_a_card_with_letters_is_refused"),
        "{text}"
    );

    // The hooks are on: the format check of the project stops a commit.
    write(&dir, "src/spaces.sh", "echo \n")?;
    dir.git(&["add", "--all"])?;
    let output = git(&dir, &["commit", "--quiet", "--message=E02-T01: Spaces"])?;
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("format"),
        "{output:?}"
    );
    fs::remove_file(dir.path().join("src/spaces.sh"))?;
    dir.git(&["reset", "--quiet"])?;

    // The correction turns it green.
    write(&dir, "src/card.sh", CARD_RIGHT)?;
    commit(&dir, "E02-T01: Refuse a card with letters")?;
    let (code, text) = run(&dir, &["task", "verify"])?;
    assert_eq!(code, Some(0), "{text}");
    commit(&dir, "E02-T01: Prove the task")?;
    let (code, text) = devflow(&dir, &["task", "finish"])?;
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = run(&dir, &["task", "clean"])?;
    assert_eq!(code, Some(0), "{text}");

    // The epic: its `[epic]` criterion is proven by the lines of `functional`.
    let (code, text) = run(&dir, &["epic", "review", "clean"])?;
    assert_eq!(code, Some(0), "{text}");
    dir.commit_all()?;
    let (code, text) = verified(&dir)?;
    assert_eq!(code, Some(0), "{text}");
    let proof = fs::read_to_string(dir.path().join(FOLDER).join("proofs/epic.md"))?;
    assert!(
        proof.contains("| E02-T01-C2 [epic] |") && proof.contains("e02_t01_c2_the_card_is_shown"),
        "{proof}"
    );
    dir.commit_all()?;
    let output = dir.devflow_in_terminal(&["epic", "accept"], "yes\n")?;
    let text = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(0), "{text}");
    assert!(text.contains("is accepted for the code"), "{text}");

    // The commands of the checks and the entry of `run:` are not asked; another command is.
    for command in [
        "sh scripts/format.sh",
        "sh scripts/lint.sh",
        "sh scripts/test.sh unit",
        "sh scripts/test.sh functional",
        "sh scripts/demo.sh 4242424242424242",
    ] {
        assert_eq!(asked(&dir, command)?, "allow", "{command}");
    }
    assert_eq!(asked(&dir, "curl https://example.com")?, "ask");
    Ok(())
}
