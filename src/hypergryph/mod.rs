//! Hypergryph (鹰角) launcher: installed catalog games under each registered
//! launcher's `games` directory. Only installed games are reported;
//! download/update detection is unsupported and those booleans stay false.
//! Games installed outside `<launcher>\games` are not discovered. See
//! `docs/hypergryph.md`.
#[cfg(any(windows, test))]
mod catalog;
#[cfg(windows)]
mod windows;

use crate::{
    error::{Error, ErrorKind, Result},
    prelude::{Game, GameType},
};
use std::path::PathBuf;

/// Locates the first registered launcher's `Launcher.exe`.
pub fn executable() -> Result<PathBuf> {
    #[cfg(windows)]
    {
        windows::launchers()?
            .into_iter()
            .next()
            .map(|dir| dir.join(windows::LAUNCHER_EXE))
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::LauncherNotFound,
                    "Hypergryph launcher not found",
                )
            })
    }
    #[cfg(not(windows))]
    {
        Err(Error::new(
            ErrorKind::LauncherNotFound,
            "Hypergryph is only supported on Windows",
        ))
    }
}

/// Installed catalog games. `Game.id` is the game appcode
/// (e.g. `6LL0KJuqHBVz33WK` for Arknights: Endfield CN).
pub fn games() -> Result<Vec<Game>> {
    #[cfg(windows)]
    {
        Ok(scan(&windows::launchers()?))
    }
    #[cfg(not(windows))]
    {
        Err(Error::new(
            ErrorKind::LauncherNotFound,
            "Hypergryph is only supported on Windows",
        ))
    }
}

pub fn find(id: &str) -> Result<Game> {
    let valid = (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    if !valid {
        return Err(Error::new(
            ErrorKind::InvalidGame,
            "Hypergryph ID must match ^[A-Za-z0-9_-]{1,64}$",
        ));
    }
    games()?
        .into_iter()
        .find(|game| game.id == id)
        .ok_or_else(|| {
            Error::new(
                ErrorKind::GameNotFound,
                format!("Hypergryph game {id} not found"),
            )
        })
}

#[cfg(any(windows, test))]
fn non_empty_file(path: &std::path::Path) -> bool {
    std::fs::metadata(path).is_ok_and(|meta| meta.is_file() && meta.len() > 0)
}

/// `app.info` is `<company>\n<product>`; read at most 4 KiB.
#[cfg(any(windows, test))]
fn app_info(path: &std::path::Path) -> Option<(String, String)> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(4096)
        .read_to_end(&mut bytes)
        .ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let mut lines = text.trim_start_matches('\u{feff}').lines().map(str::trim);
    Some((lines.next()?.to_string(), lines.next()?.to_string()))
}

/// Whether `dir` holds any non-empty file at any depth. Installed
/// games keep empty per-task subdirectories in `launcher_tmp` (observed:
/// `launcher_tmp\<32 hex>\` with no files), so only real files count. Links
/// are not followed; an unreadable tree or an exhausted 256-entry budget is
/// treated as staged data.
#[cfg(any(windows, test))]
fn has_files(dir: &std::path::Path, budget: &mut usize) -> bool {
    let items = match std::fs::read_dir(dir) {
        Ok(items) => items,
        Err(error) => return error.kind() != std::io::ErrorKind::NotFound,
    };
    for item in items {
        if *budget == 0 {
            return true;
        }
        *budget -= 1;
        let Ok(item) = item else {
            return true;
        };
        let Ok(meta) = std::fs::symlink_metadata(item.path()) else {
            return true;
        };
        if meta.is_file() && meta.len() > 0 {
            return true;
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if meta.file_attributes() & 0x400 != 0 {
                continue;
            }
        }
        if meta.is_dir() && has_files(&item.path(), budget) {
            return true;
        }
    }
    false
}

#[cfg(any(windows, test))]
fn matches(root: &std::path::Path, game: &catalog::CatalogGame) -> bool {
    let data = root.join(game.data_dir);
    let staging_empty = !has_files(&root.join("launcher_tmp"), &mut 256);
    non_empty_file(&root.join(game.exe))
        && data.join("globalgamemanagers").is_file()
        && app_info(&data.join("app.info"))
            .is_some_and(|(company, product)| company == catalog::COMPANY && product == game.product)
        && staging_empty
}

#[cfg(any(windows, test))]
fn scan(launchers: &[PathBuf]) -> Vec<Game> {
    use std::collections::BTreeMap;
    let mut found = BTreeMap::<&str, (PathBuf, Game)>::new();
    for launcher in launchers {
        let dirs = match std::fs::read_dir(launcher.join("games")) {
            Ok(dirs) => dirs,
            Err(error) => {
                if error.kind() != std::io::ErrorKind::NotFound {
                    crate::error::print_error(&Error::new(ErrorKind::IO, error));
                }
                continue;
            }
        };
        for dir in dirs.flatten() {
            let root = dir.path();
            if !root.is_dir() {
                continue;
            }
            let Some(game) = catalog::GAMES.iter().find(|game| matches(&root, game)) else {
                continue;
            };
            let Ok(canonical) = root.canonicalize() else {
                continue;
            };
            if let Some((previous, _)) = found.get(game.id) {
                if *previous == canonical {
                    continue;
                }
                crate::error::print_error(&Error::new(
                    ErrorKind::InvalidGame,
                    format!("Multiple Hypergryph installations for {}", game.id),
                ));
                if *previous < canonical {
                    continue;
                }
            }
            let mut entry = Game::default();
            entry._type = GameType::Hypergryph.to_string();
            entry.id = game.id.to_string();
            entry.name = game.name.to_string();
            entry.path = Some(root);
            entry.state.installed = true;
            found.insert(game.id, (canonical, entry));
        }
    }
    found.into_values().map(|(_, game)| game).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    fn install(root: &Path) {
        fs::create_dir_all(root.join("Endfield_Data")).unwrap();
        // Real installs keep an empty per-task directory here.
        fs::create_dir_all(root.join("launcher_tmp/24dab91fe61d1e55938b25b74963cbc5/download/a/b")).unwrap();
        fs::write(root.join("Endfield.exe"), b"exe").unwrap();
        fs::write(root.join("Endfield_Data/globalgamemanagers"), b"unity").unwrap();
        // Byte-identical to the real-machine fixture.
        fs::write(root.join("Endfield_Data/app.info"), b"Hypergryph\nEndfield").unwrap();
    }

    #[test]
    fn installed_endfield_maps_to_appcode_and_renamed_directory_still_matches() {
        let launcher = tempfile::tempdir().unwrap();
        let root = launcher.path().join("games").join("Endfield Renamed");
        install(&root);
        let games = scan(&[launcher.path().into()]);
        assert_eq!(games.len(), 1);
        let game = &games[0];
        assert_eq!(game._type, "hypergryph");
        assert_eq!(game.id, "6LL0KJuqHBVz33WK");
        assert_eq!(game.name, "明日方舟：终末地");
        assert_eq!(game.path.as_deref(), Some(root.as_path()));
        assert!(game.state.installed && !game.state.downloading && !game.state.needs_update);
    }

    #[test]
    fn incomplete_or_foreign_layouts_are_rejected() {
        let launcher = tempfile::tempdir().unwrap();
        let root = launcher.path().join("games").join("Arknights Endfield");
        let cases: [(&str, fn(&Path)); 5] = [
            ("empty exe", |r| fs::write(r.join("Endfield.exe"), b"").unwrap()),
            ("no unity data", |r| fs::remove_file(r.join("Endfield_Data/globalgamemanagers")).unwrap()),
            ("other company", |r| fs::write(r.join("Endfield_Data/app.info"), "Other\nEndfield").unwrap()),
            ("other product", |r| fs::write(r.join("Endfield_Data/app.info"), "Hypergryph\nArknights").unwrap()),
            ("staging files", |r| {
                fs::write(r.join("launcher_tmp/24dab91fe61d1e55938b25b74963cbc5/download/a/b/part.zip"), b"zip").unwrap()
            }),
        ];
        for (label, break_layout) in cases {
            install(&root);
            assert_eq!(scan(&[launcher.path().into()]).len(), 1, "{label}: baseline");
            break_layout(&root);
            assert!(scan(&[launcher.path().into()]).is_empty(), "{label}");
            fs::remove_dir_all(&root).unwrap();
        }
    }

    #[test]
    fn accepts_crlf_bom_app_info_and_missing_staging_directory() {
        let launcher = tempfile::tempdir().unwrap();
        let root = launcher.path().join("games").join("Arknights Endfield");
        install(&root);
        fs::remove_dir_all(root.join("launcher_tmp")).unwrap();
        fs::write(root.join("Endfield_Data/app.info"), "\u{feff}Hypergryph\r\nEndfield\r\n").unwrap();
        assert_eq!(scan(&[launcher.path().into()]).len(), 1);
    }

    #[test]
    fn only_registered_launcher_games_are_scanned_and_duplicates_are_stable() {
        let a = tempfile::tempdir().unwrap();
        let b = tempfile::tempdir().unwrap();
        install(&a.path().join("games").join("Arknights Endfield"));
        install(&b.path().join("games").join("Arknights Endfield"));
        // A copy outside any `games` directory (e.g. an old drive) is ignored.
        install(&a.path().join("Arknights Endfield"));
        let first = scan(&[a.path().into(), b.path().into()]);
        let second = scan(&[b.path().into(), a.path().into()]);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].path, second[0].path);
        assert!(scan(&[]).is_empty());
    }

    #[test]
    fn rejects_invalid_ids_before_scanning() {
        for id in ["", "6LL0 KJ", "a/b", &"x".repeat(65)] {
            assert!(find(id).is_err());
        }
    }
}
