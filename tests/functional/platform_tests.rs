//! `scripts/test-macos.sh` and `scripts/test-linux.sh`: every check on a copy of the source in an
//! isolated place. Stand-ins for `tmux`, `docker` and `cargo` answer, so these tests need neither.

use std::fs;
use std::io;
use std::path::PathBuf;

use crate::repository::TempDir;

/// Runs the commands it is given as `tmux` would, at once, and writes the call down.
const TMUX: &str = r#"#!/bin/sh
echo "tmux $*" >> "$STUB_LOG"
for last; do :; done
case "$*" in
  *new-session*)
    # A real server makes a socket file, and leaves it when it is killed.
    mkdir -p "$TMUX_TMPDIR/tmux-$(id -u)"
    : > "$TMUX_TMPDIR/tmux-$(id -u)/$2"
    sh -c "$last" ;;
esac
"#;

/// Answers as `cargo run -- setup check` does: all green, or a failed lint and tests. It writes
/// down where it ran and with what environment.
const CARGO: &str = r#"#!/bin/sh
{
  echo "cargo $*"
  echo "cwd=$PWD"
  echo "home=$HOME"
  echo "gitconfig=$GIT_CONFIG_GLOBAL"
  echo "target=$CARGO_TARGET_DIR"
  echo "files=$(ls -A | tr '\n' ' ')"
} >> "$STUB_LOG"
if [ "$STUB_MODE" = fail ]; then
  echo "  format           passed"
  echo "  lint             failed (exit status: 1): false"
  echo "  tests            failed (exit status: 101): cargo test"
  exit 1
fi
echo "  format           passed"
echo "Everything is in place."
"#;

/// Writes the input down as a tar file, writes the call down and answers as the container would.
const DOCKER: &str = r#"#!/bin/sh
echo "docker $*" >> "$STUB_LOG"
if [ "$1" = run ]; then
  cat > "$STUB_STDIN"
  if [ "$STUB_MODE" = fail ]; then
    echo "  lint             failed (exit status: 1): false"
    echo "  tests            failed (exit status: 101): cargo test"
    exit 1
  fi
  echo "Everything is in place."
fi
"#;

struct Place {
    dir: TempDir,
    /// Where the script makes its temporary folders.
    tmp: PathBuf,
}

/// A git project with the scripts, a file and an ignored file, and the stand-ins.
fn place(name: &str) -> io::Result<Place> {
    place_with(name, include_str!("../../scripts/test-macos.sh"))
}

/// The same, with this text as the script for macOS.
fn place_with(name: &str, macos_script: &str) -> io::Result<Place> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet"])?;
    fs::write(dir.path().join("README.md"), "a project\n")?;
    fs::write(dir.path().join(".gitignore"), "secret.txt\n")?;
    fs::write(dir.path().join("secret.txt"), "not for the copy\n")?;
    dir.script("scripts/test-macos.sh", macos_script)?;
    dir.script(
        "scripts/test-linux.sh",
        include_str!("../../scripts/test-linux.sh"),
    )?;
    for (file, text) in [("tmux", TMUX), ("cargo", CARGO), ("docker", DOCKER)] {
        dir.script(&format!("../{}-bin/{file}", dir_name(&dir)), text)?;
    }
    dir.commit_all()?;
    let tmp = PathBuf::from(format!("{}-tmp", dir.path().display()));
    fs::create_dir(&tmp)?;
    Ok(Place { dir, tmp })
}

fn dir_name(dir: &TempDir) -> String {
    dir.path()
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

impl Place {
    fn bin(&self) -> PathBuf {
        PathBuf::from(format!("{}-bin", self.dir.path().display()))
    }

    /// Where the stand-in of tmux makes its socket files.
    fn sockets(&self) -> PathBuf {
        PathBuf::from(format!("{}-sockets", self.dir.path().display()))
    }

    /// The socket files that are left in it, from every user folder.
    fn socket_files(&self) -> Vec<String> {
        let mut found = Vec::new();
        for folder in fs::read_dir(self.sockets()).into_iter().flatten().flatten() {
            for file in fs::read_dir(folder.path()).into_iter().flatten().flatten() {
                found.push(file.file_name().to_string_lossy().into_owned());
            }
        }
        found
    }

    fn log(&self) -> PathBuf {
        PathBuf::from(format!("{}-stub.log", self.dir.path().display()))
    }

    fn stdin(&self) -> PathBuf {
        PathBuf::from(format!("{}-stdin.tar", self.dir.path().display()))
    }

    /// Runs a script with the stand-ins; `mode` is `pass` or `fail`.
    fn run(&self, script: &str, mode: &str) -> io::Result<(Option<i32>, String)> {
        let output = self
            .dir
            .command("sh", self.dir.path())
            .arg(format!("scripts/{script}"))
            .env("PATH", format!("{}:/usr/bin:/bin", self.bin().display()))
            .env("TMPDIR", &self.tmp)
            .env("TMUX_TMPDIR", self.sockets())
            .env("STUB_LOG", self.log())
            .env("STUB_STDIN", self.stdin())
            .env("STUB_MODE", mode)
            .output()?;
        let text = [&output.stdout[..], &output.stderr[..]].concat();
        Ok((
            output.status.code(),
            String::from_utf8_lossy(&text).into_owned(),
        ))
    }

    fn calls(&self) -> String {
        fs::read_to_string(self.log()).unwrap_or_default()
    }

    /// What is left in the temporary folder of the script.
    fn leftovers(&self) -> io::Result<Vec<String>> {
        let found = fs::read_dir(&self.tmp)?
            .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
            .collect::<io::Result<Vec<_>>>()?;
        Ok(found)
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        for path in [self.bin(), self.tmp.clone(), self.sockets()] {
            let _ = fs::remove_dir_all(path);
        }
        for path in [self.log(), self.stdin()] {
            let _ = fs::remove_file(path);
        }
    }
}

fn line_with<'a>(text: &'a str, start: &str) -> &'a str {
    text.lines()
        .find_map(|line| line.strip_prefix(start))
        .unwrap_or_default()
}

#[test]
fn e11_t04_c1_the_macos_script_runs_every_check_in_its_own_tmux_session_and_home() {
    let place = place("platform-macos").unwrap();
    let (code, text) = place.run("test-macos.sh", "pass").unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("macOS: every check passed."), "{text}");
    // It says how to watch the session, and the pane gets what the run writes (the stand-in
    // output is there twice: in the pane and in what the script shows at the end).
    assert!(text.contains("tmux -L devflow-test-"), "{text}");
    assert!(text.contains("attach -r"), "{text}");
    assert!(
        text.matches("Everything is in place.").count() >= 2,
        "{text}"
    );
    let calls = place.calls();
    // A tmux server of its own, without the configuration of the developer; the session is ended.
    let tmux: Vec<&str> = calls.lines().filter(|l| l.starts_with("tmux ")).collect();
    assert!(
        tmux[0].contains("-L devflow-test-")
            && tmux[0].contains("-f /dev/null")
            && tmux[0].contains("new-session"),
        "{calls}"
    );
    assert!(
        tmux.last().is_some_and(|last| last.contains("kill-server")),
        "{calls}"
    );
    // Everything runs below one temporary folder, not in the home or the git settings of the user.
    assert!(calls.contains("cargo run -q -- setup check"), "{calls}");
    let tmp = place.tmp.display().to_string();
    for key in ["cwd=", "home=", "gitconfig=", "target="] {
        let value = line_with(&calls, key);
        assert!(value.starts_with(&tmp), "{key}{value} is not below {tmp}");
    }
    assert!(line_with(&calls, "cwd=").ends_with("/source"), "{calls}");
    // It is a copy of what git knows, and an ignored file stays out.
    let files = line_with(&calls, "files=");
    assert!(files.contains("README.md"), "{files}");
    assert!(!files.contains("secret.txt"), "{files}");
    assert_eq!(place.leftovers().unwrap(), Vec::<String>::new());
}

#[test]
fn e11_t04_c2_the_linux_script_gives_a_copy_to_a_container_and_leaves_nothing_behind() {
    let place = place("platform-linux").unwrap();
    let (code, text) = place.run("test-linux.sh", "pass").unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("Linux: every check passed."), "{text}");
    let calls = place.calls();
    let run = calls
        .lines()
        .find(|line| line.starts_with("docker run"))
        .unwrap_or_default();
    // Removed at its end, fed from the input, and nothing of this machine is mounted.
    assert!(run.contains("--rm") && run.contains(" -i "), "{run}");
    for mounted in [" -v ", "--volume", "--mount"] {
        assert!(!run.contains(mounted), "{run}");
    }
    assert!(run.contains(" rust:"), "{run}");
    assert!(calls.contains("cargo run -q -- setup check"), "{calls}");
    // The container is removed also when the script is stopped.
    assert!(
        calls.contains("docker rm -f devflow-linux-test-"),
        "{calls}"
    );
    // The input is a tar file of what git knows.
    let listed = place
        .dir
        .command("tar", place.dir.path())
        .arg("-tf")
        .arg(place.stdin())
        .output()
        .unwrap();
    let listed = String::from_utf8_lossy(&listed.stdout).into_owned();
    assert!(listed.contains("README.md"), "{listed}");
    assert!(!listed.contains("secret.txt"), "{listed}");
    assert_eq!(place.leftovers().unwrap(), Vec::<String>::new());
}

#[test]
fn e11_t04_c3_both_scripts_exit_with_an_error_and_name_the_checks_that_failed() {
    let place = place("platform-failed").unwrap();
    for script in ["test-macos.sh", "test-linux.sh"] {
        let (code, text) = place.run(script, "fail").unwrap();
        assert_eq!(code, Some(1), "{script}: {text}");
        assert!(text.contains("FAILED: lint,tests"), "{script}: {text}");
        assert!(!text.contains("every check passed"), "{script}: {text}");
    }
}

#[test]
fn e14_t01_c1_the_macos_script_leaves_no_socket_file_whether_the_checks_pass_or_fail() {
    for (mode, code) in [("pass", Some(0)), ("fail", Some(1))] {
        let place = place("platform-macos-socket").unwrap();
        let (found, text) = place.run("test-macos.sh", mode).unwrap();
        assert_eq!(found, code, "{text}");
        assert_eq!(place.socket_files(), Vec::<String>::new(), "{mode}");
        assert_eq!(place.leftovers().unwrap(), Vec::<String>::new(), "{mode}");
    }
}

#[test]
fn e14_t01_c2_a_socket_file_that_stays_behind_is_seen_by_the_test() {
    let place = place("platform-macos-seen").unwrap();
    // Without the cleanup of the script, the stand-in leaves its file: the test must see it.
    let (_, text) = place.run("test-macos.sh", "pass").unwrap();
    assert!(!text.is_empty());
    let folder = place.sockets().join("tmux-0");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("devflow-test-1"), "").unwrap();
    assert_eq!(place.socket_files(), ["devflow-test-1"]);
}

/// Runs the macOS script with the stand-in of tmux, which leaves its socket file as the real
/// one does, and says what is left: `Err` names the files, or the temporary folder, that stay.
fn left_behind(name: &str, script: &str, mode: &str) -> Result<(), String> {
    let place = place_with(name, script).map_err(|e| e.to_string())?;
    let (code, text) = place
        .run("test-macos.sh", mode)
        .map_err(|e| e.to_string())?;
    let expected = if mode == "pass" { Some(0) } else { Some(1) };
    if code != expected {
        return Err(format!("the script ended with {code:?}: {text}"));
    }
    let mut left = place.socket_files();
    left.extend(place.leftovers().map_err(|e| e.to_string())?);
    match left.is_empty() {
        true => Ok(()),
        false => Err(format!("left behind: {left:?}")),
    }
}

#[test]
fn e09_t07_c1_the_test_fails_when_the_script_leaves_the_socket_file_passed_or_failed() {
    let script = include_str!("../../scripts/test-macos.sh");
    for mode in ["pass", "fail"] {
        assert_eq!(
            left_behind(&format!("platform-e09-c1-{mode}"), script, mode),
            Ok(()),
            "{mode}"
        );
    }
}

#[test]
fn e09_t07_c2_without_the_cleanup_line_of_the_script_the_same_test_fails() {
    let script = include_str!("../../scripts/test-macos.sh");
    let without: String = script
        .lines()
        .filter(|line| !line.trim_start().starts_with("rm -f \"${TMUX_TMPDIR"))
        .map(|line| format!("{line}\n"))
        .collect();
    assert_ne!(without, script, "the cleanup line was not found");
    for mode in ["pass", "fail"] {
        let found = left_behind(&format!("platform-e09-c2-{mode}"), &without, mode);
        assert!(
            found
                .as_ref()
                .is_err_and(|why| why.contains("devflow-test-")),
            "{mode}: {found:?}"
        );
    }
}
