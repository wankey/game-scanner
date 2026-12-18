//! KuroGames (库洛游戏) launcher: installed games listed by the launcher's own
//! catalog. Only installed games are reported; download/update detection is
//! unsupported and those booleans stay false. See `docs/kurogames.md`.
#[cfg(any(windows, test))]
mod manifest;
#[cfg(windows)]
mod windows;

use crate::{
    error::{Error, ErrorKind, Result},
    prelude::{Game, GameType},
};
use std::path::PathBuf;

/// Locates the first registered launcher's `launcher.exe`.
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
                    "KuroGames launcher not found",
                )
            })
    }
    #[cfg(not(windows))]
    {
        Err(Error::new(
            ErrorKind::LauncherNotFound,
            "KuroGames is only supported on Windows",
        ))
    }
}

/// Installed games of every registered launcher. `Game.id` is the catalog
/// `gameId` (e.g. `G152`).
pub fn games() -> Result<Vec<Game>> {
    #[cfg(windows)]
    {
        Ok(scan(&windows::launchers()?))
    }
    #[cfg(not(windows))]
    {
        Err(Error::new(
            ErrorKind::LauncherNotFound,
            "KuroGames is only supported on Windows",
        ))
    }
}

pub fn find(id: &str) -> Result<Game> {
    if !valid_id(id) {
        return Err(Error::new(
            ErrorKind::InvalidGame,
            "KuroGames ID must match ^[A-Za-z0-9_-]{1,64}$",
        ));
    }
    games()?
        .into_iter()
        .find(|game| game.id == id)
        .ok_or_else(|| {
            Error::new(
                ErrorKind::GameNotFound,
                format!("KuroGames game {id} not found"),
            )
        })
}

fn valid_id(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

#[cfg(any(windows, test))]
fn report(error: Error) {
    crate::error::print_error(&error);
}

/// Absolute, non-UNC directory text (network shares are never probed).
#[cfg(any(windows, test))]
fn local_dir(path: &std::path::Path) -> bool {
    let text = path.as_os_str().to_string_lossy();
    path.is_absolute() && !text.starts_with(r"\\") && !text.starts_with("//")
}

/// Every key file is a non-empty regular file inside `root`.
#[cfg(any(windows, test))]
fn installed(root: &std::path::Path, key_files: &[&str]) -> bool {
    use std::path::{Component, Path};
    key_files.iter().all(|file| {
        let relative = Path::new(file);
        relative
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
            && std::fs::metadata(root.join(relative))
                .is_ok_and(|meta| meta.is_file() && meta.len() > 0)
    })
}

#[cfg(any(windows, test))]
fn scan(launchers: &[PathBuf]) -> Vec<Game> {
    use std::collections::BTreeMap;
    let mut found = BTreeMap::<String, (PathBuf, Game)>::new();
    for launcher in launchers {
        let catalog = match manifest::catalog(launcher) {
            Ok(catalog) => catalog,
            Err(error) => {
                report(Error::new(
                    error.kind(),
                    format!("{}: {error}", launcher.display()),
                ));
                continue;
            }
        };
        let resources = manifest::resources(launcher).unwrap_or_else(|error| {
            report(Error::new(
                error.kind(),
                format!("{}: {error}", launcher.display()),
            ));
            Vec::new()
        });
        for entry in catalog {
            if !valid_id(&entry.game_id) {
                report(Error::new(
                    ErrorKind::InvalidGame,
                    format!("Invalid KuroGames gameId {:?}", entry.game_id),
                ));
                continue;
            }
            let key_files = entry.key_files();
            if key_files.is_empty() {
                continue;
            }
            let mut candidates: Vec<PathBuf> = resources
                .iter()
                .filter(|res| !entry.res_id.is_empty() && res.res_id == entry.res_id)
                .map(|res| PathBuf::from(res.install_dir_path.trim()))
                .collect();
            if !entry.game_dir_name.trim().is_empty() {
                candidates.push(launcher.join(entry.game_dir_name.trim()));
            }
            for candidate in candidates {
                if !local_dir(&candidate) {
                    continue;
                }
                let Ok(canonical) = candidate.canonicalize() else {
                    continue;
                };
                if !installed(&canonical, &key_files) {
                    continue;
                }
                if let Some((previous, _)) = found.get(&entry.game_id) {
                    if *previous == canonical {
                        continue;
                    }
                    report(Error::new(
                        ErrorKind::InvalidGame,
                        format!("Multiple KuroGames installations for {}", entry.game_id),
                    ));
                    if *previous < canonical {
                        continue;
                    }
                }
                let mut game = Game::default();
                game._type = GameType::KuroGames.to_string();
                game.id = entry.game_id.clone();
                game.name = entry.display_name();
                game.path = Some(candidate);
                game.state.installed = true;
                found.insert(entry.game_id.clone(), (canonical, game));
            }
        }
    }
    found.into_values().map(|(_, game)| game).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    const CATALOG: &str = r#"{"games":[
        {"gameId":"G152","resId":"10003","gameName":{"zh-Hans":"鸣潮"},
         "gameDirName":"Wuthering Waves Game","gameExeName":"Wuthering Waves.exe",
         "keyFileCheckList":["Client/Binaries/Win64/Client-Win64-Shipping.exe","Wuthering Waves.exe"]},
        {"gameId":"G148","resId":"10012","gameName":{"zh-Hans":"战双帕弥什"},
         "gameDirName":"Punishing Gray Raven Game","gameExeName":"PGR.exe","keyFileCheckList":["PGR.exe"]}
    ]}"#;

    fn launcher(catalog: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let assets = dir.path().join("3.2.0.2").join("Assets");
        fs::create_dir_all(&assets).unwrap();
        fs::write(assets.join("KRApp.conf"), manifest::encode(catalog)).unwrap();
        dir
    }

    fn resources(launcher: &Path, records: &[(&str, &str, &Path)]) {
        let inner: Vec<_> = records
            .iter()
            .map(|(res, bundle, path)| {
                serde_json::json!({"resId": res, "bundleName": bundle, "installDirPath": path})
            })
            .collect();
        let settings = serde_json::json!({
            "speedLimit": "0",
            "resources": serde_json::to_string(&inner).unwrap(),
        });
        let cache = launcher.join("kr_game_cache");
        fs::create_dir_all(&cache).unwrap();
        fs::write(
            cache.join("kr_game_temp.bin"),
            manifest::encode(&settings.to_string()),
        )
        .unwrap();
    }

    fn install_wuwa(root: &Path) {
        fs::create_dir_all(root.join("Client/Binaries/Win64")).unwrap();
        fs::write(root.join("Client/Binaries/Win64/Client-Win64-Shipping.exe"), b"ue").unwrap();
        fs::write(root.join("Wuthering Waves.exe"), b"entry").unwrap();
    }

    #[test]
    fn three_bundles_in_one_directory_are_one_installed_game() {
        let launcher = launcher(CATALOG);
        let games_dir = tempfile::tempdir().unwrap();
        let root = games_dir.path().join("Wuthering Waves Game");
        install_wuwa(&root);
        resources(
            launcher.path(),
            &[("10003", "HD", &root), ("10003", "UHD", &root), ("10003", "SD", &root)],
        );
        let games = scan(&[launcher.path().into()]);
        assert_eq!(games.len(), 1);
        let game = &games[0];
        assert_eq!(game._type, "kurogames");
        assert_eq!(game.id, "G152");
        assert_eq!(game.name, "鸣潮");
        assert_eq!(game.path.as_deref(), Some(root.as_path()));
        assert!(game.state.installed);
        assert!(!game.state.downloading && !game.state.needs_update);
        assert!(game.commands.launch.is_none());
    }

    #[test]
    fn falls_back_to_default_directory_without_install_records() {
        let launcher = launcher(CATALOG);
        let root = launcher.path().join("Punishing Gray Raven Game");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("PGR.exe"), b"pgr").unwrap();
        let games = scan(&[launcher.path().into()]);
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].id, "G148");
    }

    #[test]
    fn download_in_progress_and_missing_or_empty_key_files_are_not_installed() {
        // Observed 3.2.0.2 download: only launcherDownload data, no key files.
        let launcher = launcher(CATALOG);
        let root = launcher.path().join("Wuthering Waves Game");
        fs::create_dir_all(root.join("launcherDownload")).unwrap();
        fs::write(
            root.join("launcherDownload/launcherDownloadConfig.json"),
            r#"{"version":"3.8.0","state":"","appId":"10003"}"#,
        )
        .unwrap();
        resources(launcher.path(), &[("10003", "SD", &root)]);
        assert!(scan(&[launcher.path().into()]).is_empty());
        fs::write(root.join("Wuthering Waves.exe"), b"entry").unwrap();
        assert!(scan(&[launcher.path().into()]).is_empty());
        install_wuwa(&root);
        fs::write(root.join("Wuthering Waves.exe"), b"").unwrap();
        assert!(scan(&[launcher.path().into()]).is_empty());
    }

    #[test]
    fn same_game_in_two_launchers_is_stable_and_bad_launcher_is_skipped() {
        let first = launcher(CATALOG);
        let second = launcher(CATALOG);
        install_wuwa(&first.path().join("Wuthering Waves Game"));
        install_wuwa(&second.path().join("Wuthering Waves Game"));
        let broken = tempfile::tempdir().unwrap();
        let a = scan(&[first.path().into(), second.path().into(), broken.path().into()]);
        let b = scan(&[broken.path().into(), second.path().into(), first.path().into()]);
        assert_eq!(a.len(), 1);
        assert_eq!(a[0].path, b[0].path);
    }

    #[test]
    fn rejects_invalid_ids_and_escaping_key_files() {
        let launcher = launcher(
            r#"{"games":[{"gameId":"G 1","gameDirName":"A","keyFileCheckList":["a.exe"]},
                         {"gameId":"G2","gameDirName":"B","keyFileCheckList":["../outside.exe"]}]}"#,
        );
        for dir in ["A", "B"] {
            fs::create_dir_all(launcher.path().join(dir)).unwrap();
        }
        fs::write(launcher.path().join("A/a.exe"), b"x").unwrap();
        fs::write(launcher.path().join("outside.exe"), b"x").unwrap();
        assert!(scan(&[launcher.path().into()]).is_empty());
        for id in ["", "G 1", "G152;", &"G".repeat(65)] {
            assert!(find(id).is_err());
        }
    }
}
