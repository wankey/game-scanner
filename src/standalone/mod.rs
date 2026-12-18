//! Generic backend for standalone PC games that ship with single-game
//! launchers instead of a shared multi-game platform.
//!
//! Adding a new standalone game only requires adding a probe submodule here
//! and registering one entry in [`PROBES`]; FFI, Node, GUI, Engine, and GM
//! platform enums remain unchanged.

#[cfg(windows)]
mod nte;
#[cfg(windows)]
mod yysls;

use crate::error::{Error, ErrorKind, Result};
use crate::prelude::Game;
use std::path::PathBuf;

#[cfg(windows)]
struct Probe {
    id: &'static str,
    detect: fn(&[crate::utils::uninstall::UninstallKey]) -> Result<Option<Game>>,
}

#[cfg(windows)]
const PROBES: &[Probe] = &[
    Probe {
        id: nte::ID,
        detect: nte::detect,
    },
    Probe {
        id: yysls::ID,
        detect: yysls::detect,
    },
];

/// Standalone games each ship their own launcher executable, so there is no
/// single shared launcher binary to return.
pub fn executable() -> Result<PathBuf> {
    Err(Error::new(
        ErrorKind::LauncherNotFound,
        "Standalone games do not share a single launcher executable",
    ))
}

#[cfg(windows)]
pub fn games() -> Result<Vec<Game>> {
    let keys = crate::utils::uninstall::uninstall_keys()?;
    let mut found = Vec::new();
    for probe in PROBES {
        match (probe.detect)(&keys) {
            Ok(Some(game)) => found.push(game),
            Ok(None) => {}
            Err(error) => crate::error::print_error(&error),
        }
    }
    found.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(found)
}

#[cfg(not(windows))]
pub fn games() -> Result<Vec<Game>> {
    Err(Error::new(
        ErrorKind::LauncherNotFound,
        "Standalone games are only supported on Windows",
    ))
}

#[cfg(windows)]
pub fn find(id: &str) -> Result<Game> {
    let probe = PROBES.iter().find(|p| p.id == id).ok_or_else(|| {
        Error::new(
            ErrorKind::GameNotFound,
            format!("Standalone game not found: {id}"),
        )
    })?;
    let keys = crate::utils::uninstall::uninstall_keys()?;
    match (probe.detect)(&keys)? {
        Some(game) => Ok(game),
        None => Err(Error::new(
            ErrorKind::GameNotFound,
            format!("Standalone game not found: {id}"),
        )),
    }
}

#[cfg(not(windows))]
pub fn find(id: &str) -> Result<Game> {
    let _ = id;
    Err(Error::new(
        ErrorKind::LauncherNotFound,
        "Standalone games are only supported on Windows",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn executable_is_unsupported() {
        let err = executable().unwrap_err();
        assert_eq!(err.kind(), ErrorKind::LauncherNotFound);
    }

    #[test]
    fn find_rejects_unknown_id_before_registry_scan() {
        for bad in ["", "unknown.game", "perfectworld:1289", "PERFECTWORLD.1289"] {
            let err = find(bad).unwrap_err();
            assert_eq!(err.kind(), ErrorKind::GameNotFound, "id={bad}");
        }
    }
}
