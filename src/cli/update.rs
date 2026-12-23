//! `devflow update`: brings the installed devflow to the newest release.
//!
//! Every step that can fail comes before the first change: the new program is fetched, checked
//! and unpacked in a folder of its own, and only then does it take the place of the old one.

use std::env;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::adapters::forges;
use crate::adapters::package;
use crate::adapters::program::VERSION;
use crate::adapters::release_fetch as fetch;
use crate::core::update;

/// Where the program is installed, when the developer did not say.
const HOME_FOLDER: &str = ".devflow";

#[derive(Debug)]
pub enum UpdateError {
    /// The running program is not the one that `install.sh` put in the devflow home.
    NotInstalled {
        running: PathBuf,
        home: PathBuf,
    },
    NoHome,
    Platform {
        system: String,
        machine: String,
    },
    Latest(String),
    Fetch {
        name: String,
        reason: String,
    },
    Checksum {
        name: String,
    },
    Unpack(String),
    Replace {
        path: PathBuf,
        error: io::Error,
    },
}

impl fmt::Display for UpdateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInstalled { running, home } => write!(
                f,
                "this devflow ({}) does not run from {}/bin, where `install.sh` puts it, so `update` leaves it alone. \
                 Install devflow with `install.sh` first, then `devflow update` works.",
                running.display(),
                home.display()
            ),
            Self::NoHome => write!(
                f,
                "neither DEVFLOW_HOME nor HOME is set, so the devflow home is not known."
            ),
            Self::Platform { system, machine } => write!(
                f,
                "{system} on {machine} is not supported. devflow has packages for macOS on Apple processors and for Linux on x86-64."
            ),
            Self::Latest(reason) => {
                write!(f, "the newest release could not be found: {reason}")
            }
            Self::Fetch { name, reason } => write!(f, "{name} could not be fetched: {reason}"),
            Self::Checksum { name } => write!(
                f,
                "the checksum of {name} does not match. Nothing was changed."
            ),
            Self::Unpack(reason) => write!(f, "the package could not be unpacked: {reason}"),
            Self::Replace { path, error } => write!(
                f,
                "the program at {} could not be replaced: {error}",
                path.display()
            ),
        }
    }
}

fn devflow_home() -> Result<PathBuf, UpdateError> {
    if let Some(home) = env::var_os("DEVFLOW_HOME") {
        return Ok(PathBuf::from(home));
    }
    let user = env::var_os("HOME").ok_or(UpdateError::NoHome)?;
    Ok(Path::new(&user).join(HOME_FOLDER))
}

/// The program that is installed: the one that is running, when it lies in the devflow home.
fn installed_program() -> Result<PathBuf, UpdateError> {
    let home = devflow_home()?;
    let program = home.join("bin/devflow");
    let running = env::current_exe().and_then(fs::canonicalize).ok();
    let installed = fs::canonicalize(&program).ok();
    match (running, installed) {
        (Some(running), Some(installed)) if running == installed => Ok(program),
        (running, _) => Err(UpdateError::NotInstalled {
            running: running.unwrap_or_default(),
            home,
        }),
    }
}

/// The version that is wanted: the one that the developer named, else the newest release.
fn wanted_version() -> Result<String, UpdateError> {
    if let Some(version) = env::var_os("DEVFLOW_VERSION") {
        return Ok(version.to_string_lossy().into_owned());
    }
    let latest = forges::devflow_releases()
        .and_then(|host| host.newest_devflow_release())
        .ok_or_else(|| UpdateError::Latest("no host holds the releases of devflow".to_owned()))?;
    let address = fetch::redirected_to(&latest).map_err(UpdateError::Latest)?;
    update::version_of_release_address(&address)
        .ok_or_else(|| UpdateError::Latest(format!("it leads to {address}, which has no version")))
}

/// Brings the installed program to the newest release, and says what happened.
pub fn run() -> Result<String, UpdateError> {
    let program = installed_program()?;
    let (system, machine) = fetch::platform().map_err(UpdateError::Latest)?;
    let target =
        update::target(&system, &machine).ok_or(UpdateError::Platform { system, machine })?;
    let version = wanted_version()?;
    if !update::is_newer(&version, VERSION) {
        return Ok(format!(
            "devflow {VERSION} is the newest release already.\n"
        ));
    }
    let base = match env::var("DEVFLOW_RELEASE_URL") {
        Ok(base) => base,
        Err(_) => forges::devflow_releases()
            .and_then(|host| host.devflow_release_files(&version))
            .ok_or_else(|| {
                UpdateError::Latest("no host holds the releases of devflow".to_owned())
            })?,
    };
    let name = update::package_name(&version, target);

    let work = env::temp_dir().join(format!("devflow-update-{}", std::process::id()));
    let result = fetch_and_replace(&work, &base, &name, &program);
    let _ = fs::remove_dir_all(&work);
    result?;
    Ok(format!(
        "devflow is updated from {VERSION} to {version}: {}\n",
        program.display()
    ))
}

fn fetch_and_replace(
    work: &Path,
    base: &str,
    name: &str,
    program: &Path,
) -> Result<(), UpdateError> {
    let unpacked = work.join("unpacked");
    fs::create_dir_all(&unpacked).map_err(|error| UpdateError::Unpack(error.to_string()))?;
    let (archive, sum_file) = (work.join(name), work.join(format!("{name}.sha256")));
    for (file, address) in [
        (&archive, format!("{base}/{name}")),
        (&sum_file, format!("{base}/{name}.sha256")),
    ] {
        fetch::download(&address, file).map_err(|reason| UpdateError::Fetch {
            name: address.rsplit('/').next().unwrap_or_default().to_owned(),
            reason,
        })?;
    }
    let expected =
        fs::read_to_string(&sum_file).map_err(|error| UpdateError::Unpack(error.to_string()))?;
    let expected = expected.split_whitespace().next().unwrap_or_default();
    let actual = package::checksum(&archive).map_err(UpdateError::Unpack)?;
    if expected.is_empty() || expected != actual {
        return Err(UpdateError::Checksum {
            name: name.to_owned(),
        });
    }
    fetch::unpack(&archive, &unpacked).map_err(UpdateError::Unpack)?;
    let new = unpacked.join("devflow");
    if !new.is_file() {
        return Err(UpdateError::Unpack(format!(
            "{name} holds no file devflow."
        )));
    }
    replace(&new, program).map_err(|error| UpdateError::Replace {
        path: program.to_owned(),
        error,
    })
}

/// Puts `new` in the place of `program` in one step, so that a program is always there.
fn replace(new: &Path, program: &Path) -> io::Result<()> {
    let beside = program.with_extension("new");
    let result = fs::copy(new, &beside).and_then(|_| {
        fs::set_permissions(&beside, std::os::unix::fs::PermissionsExt::from_mode(0o755))?;
        fs::rename(&beside, program)
    });
    if result.is_err() {
        let _ = fs::remove_file(&beside);
    }
    result
}
