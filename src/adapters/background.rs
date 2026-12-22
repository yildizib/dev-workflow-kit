//! A run of devflow in the background of the terminal, which a later call can ask about.
//!
//! The run is a copy of the program that holds a lock on a file for as long as it lives. A call
//! that finds the file locked knows the run goes on; a file that nobody holds, with a run that is
//! not finished, is a run that stopped half way. The lock goes away with the process, whatever
//! ended it.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

/// The variable that marks the background run of `epic verify`. The run has it; what the run
/// starts must not, or a call of `epic verify` in a test would take the outer run for itself.
pub const EPIC_VERIFY_RUN: &str = "DEVFLOW_EPIC_VERIFY_RUN";

/// How long a run that did not take its lock yet counts as one that goes on.
const STARTING_SECONDS: u64 = 30;

/// Where a background run keeps what it leaves, and the name of the variable that marks the copy
/// of the program that is the run.
pub struct Slot {
    lock: PathBuf,
    log: PathBuf,
    result: PathBuf,
    marker: &'static str,
}

/// What the files of a slot say.
#[derive(Debug, PartialEq, Eq)]
pub enum Standing {
    Idle,
    Running {
        seconds: u64,
    },
    /// The run ended without writing its result: it was killed, or the computer went down.
    Stopped {
        seconds: u64,
    },
    Done {
        exit: String,
        /// What the run was told about itself when it ended, such as the code it ran on.
        note: String,
        summary: String,
    },
}

/// The lock of a running copy. It ends with the process or with `Slot::end`.
pub struct Held {
    /// Holds the lock until it is dropped.
    _lock: File,
}

impl Slot {
    /// The slot `name` in `folder`; `marker` is the variable that the run is started with.
    pub fn new(folder: &Path, name: &str, marker: &'static str) -> Self {
        Self {
            lock: folder.join(format!("{name}.lock")),
            log: folder.join(format!("{name}.log")),
            result: folder.join(format!("{name}.result")),
            marker,
        }
    }

    /// The file that gets everything the run writes.
    pub fn log(&self) -> &Path {
        &self.log
    }

    /// Whether this process is the run itself.
    pub fn is_run(&self) -> bool {
        std::env::var_os(self.marker).is_some()
    }

    pub fn standing(&self) -> io::Result<Standing> {
        let text = match fs::read_to_string(&self.lock) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return self.finished(),
            Err(error) => return Err(error),
        };
        let started = text.split_whitespace().nth(1).and_then(|n| n.parse().ok());
        let seconds = now()?.saturating_sub(started.unwrap_or(0));
        let file = match OpenOptions::new().read(true).write(true).open(&self.lock) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => return self.finished(),
            Err(error) => return Err(error),
        };
        match file.try_lock() {
            Err(TryLockError::WouldBlock) => Ok(Standing::Running { seconds }),
            Err(TryLockError::Error(error)) => Err(error),
            // Nobody holds it. A run that was just started has not taken it yet.
            Ok(()) if text.starts_with("starting") && seconds < STARTING_SECONDS => {
                Ok(Standing::Running { seconds })
            }
            Ok(()) => Ok(Standing::Stopped { seconds }),
        }
    }

    /// What the last run left, when it ended.
    fn finished(&self) -> io::Result<Standing> {
        match fs::read_to_string(&self.result) {
            Ok(text) => {
                let (first, summary) = text.split_once('\n').unwrap_or((&text, ""));
                let (exit, note) = first.split_once(' ').unwrap_or((first, ""));
                Ok(Standing::Done {
                    exit: exit.to_owned(),
                    note: note.trim().to_owned(),
                    summary: summary.trim_end().to_owned(),
                })
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Standing::Idle),
            Err(error) => Err(error),
        }
    }

    /// Claims the slot for a new run. The inner error is how long the run that is there goes on; a
    /// run that stopped half way is cleared away, and `true` says so.
    pub fn begin(&self) -> io::Result<Result<bool, u64>> {
        if let Some(folder) = self.lock.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut replaced = false;
        loop {
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&self.lock)
            {
                Ok(_) => {
                    fs::write(&self.lock, format!("starting {}", now()?))?;
                    return Ok(Ok(replaced));
                }
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                    match self.standing()? {
                        Standing::Running { seconds } => return Ok(Err(seconds)),
                        Standing::Stopped { .. } => {
                            remove(&self.lock)?;
                            replaced = true;
                        }
                        // It went away in the meantime.
                        _ => {}
                    }
                }
                Err(error) => return Err(error),
            }
        }
    }

    /// Gives the slot back, for a run that could not be started.
    pub fn abandon(&self) {
        let _ = fs::remove_file(&self.lock);
    }

    /// Starts `program` with `args` in `dir` as the run: apart from the terminal, with everything
    /// it writes in the log. Gives its process number.
    pub fn spawn(&self, program: &Path, args: &[&str], dir: &Path) -> io::Result<u32> {
        remove(&self.result)?;
        let log = File::create(&self.log)?;
        let mut command = Command::new(program);
        command
            .args(args)
            .current_dir(dir)
            .env(self.marker, "1")
            .stdin(Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log)
            // Its own group: closing the terminal does not end it.
            .process_group(0);
        Ok(command.spawn()?.id())
    }

    /// Called by the run, first: takes the lock.
    pub fn hold(&self) -> io::Result<Held> {
        let file = OpenOptions::new().read(true).write(true).open(&self.lock)?;
        file.lock()?;
        let text = fs::read_to_string(&self.lock)?;
        let started = text.split_whitespace().nth(1).unwrap_or("0");
        fs::write(
            &self.lock,
            format!("running {started} {}", std::process::id()),
        )?;
        Ok(Held { _lock: file })
    }

    /// Called by the run, last: leaves the result, with a `note` about the run, and gives the slot
    /// back. The exit is one word and the note has no line end.
    pub fn end(&self, held: Held, exit: &str, note: &str, summary: &str) -> io::Result<()> {
        fs::write(&self.result, format!("{exit} {note}\n{summary}\n"))?;
        remove(&self.lock)?;
        drop(held);
        Ok(())
    }
}

fn remove(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn now() -> io::Result<u64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_secs())
        .map_err(io::Error::other)
}
