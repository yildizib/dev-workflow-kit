//! The devflow home: the folder of the installed program and of the copies of the projects.

use std::env;
use std::path::{Path, PathBuf};

const FOLDER: &str = ".devflow";

/// The folder that `DEVFLOW_HOME` names, else `.devflow` in the home of the user. `None` when
/// neither variable is set.
pub fn devflow_home() -> Option<PathBuf> {
    let set = |name| env::var_os(name).filter(|value| !value.is_empty());
    set("DEVFLOW_HOME")
        .map(PathBuf::from)
        .or_else(|| set("HOME").map(|user| Path::new(&user).join(FOLDER)))
}
