//! Registered Windows installations of any game biz, from the CN launcher (miHoYo HYP 1_1)
//! and the global launcher (Cognosphere HYP 1_0; layout not yet verified on a real machine).
//! The launch file comes from the region's official snapshot (catalog) or, for a biz not in it,
//! from the launcher's own current record. Download state comes from a validated current
//! MMKV snapshot; update checks are unsupported.
#[cfg(any(windows, test))]
mod catalog;
#[cfg(any(windows, test))]
mod download;
#[cfg(any(windows, test))]
mod manifest;
#[cfg(windows)]
mod windows;

use crate::{
    error::{Error, ErrorKind, Result},
    prelude::Game,
};
use std::path::PathBuf;

pub fn executable() -> Result<PathBuf> {
    #[cfg(windows)]
    {
        windows::executable()
    }
    #[cfg(not(windows))]
    {
        Err(Error::new(
            ErrorKind::LauncherNotFound,
            "HoYoPlay detection is only supported on Windows",
        ))
    }
}

/// Returns registered installed games and current initial downloads.
/// This is not a full integrity or playability check. See docs/hoyoplay.md for coverage.
pub fn games() -> Result<Vec<Game>> {
    #[cfg(windows)]
    {
        let entries = windows::entries()?;
        let mut records = std::collections::HashMap::new();
        for region in Region::ALL {
            let wanted = entries
                .iter()
                .filter(|e| e.region == region)
                .map(|e| e.biz.clone())
                .collect();
            match windows::records(region, &wanted) {
                Ok(found) => records.extend(found),
                // The global data format is unverified; it must not hide CN or installed games.
                Err(error) if region == Region::Global => crate::error::print_error(&error),
                Err(error) => return Err(error),
            }
        }
        Ok(scan(entries, windows::still_registered, &records))
    }
    #[cfg(not(windows))]
    {
        Err(Error::new(
            ErrorKind::LauncherNotFound,
            "HoYoPlay detection is only supported on Windows",
        ))
    }
}

/// HoYoPlay game biz, e.g. `nap_cn`.
fn valid_biz(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

pub fn find(id: &str) -> Result<Game> {
    if !valid_biz(id) {
        return Err(Error::new(
            ErrorKind::InvalidGame,
            "HoYoPlay ID must be a lowercase game biz, e.g. nap_cn",
        ));
    }
    games()?
        .into_iter()
        .find(|game| game.id == id)
        .ok_or_else(|| {
            Error::new(
                ErrorKind::GameNotFound,
                format!("HoYoPlay game {id} not found"),
            )
        })
}

/// Which HoYoPlay launcher registered the game. Game biz values already differ by region
/// (`*_cn` / `*_global`), so the region is not part of `Game.id`.
#[cfg(any(windows, test))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Region {
    Cn,
    Global,
}

#[cfg(any(windows, test))]
impl Region {
    const ALL: [Region; 2] = [Region::Cn, Region::Global];

    /// Accepted config.ini `sub_channel` values (channel must be 1). CN 1 is verified;
    /// global 0 comes from community samples, so global also accepts 1. Unverified.
    fn sub_channels(self) -> &'static [&'static str] {
        match self {
            Region::Cn => &["1"],
            Region::Global => &["0", "1"],
        }
    }
}

#[cfg(any(windows, test))]
#[derive(Clone)]
struct Entry {
    region: Region,
    biz: String,
    root: PathBuf,
}

#[cfg(any(windows, test))]
fn scan(
    mut entries: Vec<Entry>,
    still_registered: impl Fn(&Entry) -> bool,
    records: &std::collections::HashMap<String, download::Record>,
) -> Vec<Game> {
    use std::collections::BTreeMap;
    entries.sort_by(|a, b| (&a.biz, &a.root).cmp(&(&b.biz, &b.root)));
    let mut games = BTreeMap::new();
    for entry in entries {
        let record = records
            .get(&entry.biz)
            .filter(|r| r.describes(&entry.biz, &entry.root));
        // Snapshot first, so known games use the same exe as GM; local record only for new biz.
        let (name, exe) = match catalog::find(entry.region, &entry.biz) {
            Some(config) => (config.name.to_owned(), config.exe.to_owned()),
            None => match record.and_then(|r| r.exe()) {
                Some(exe) if manifest::plain_exe(exe) => (entry.biz.clone(), exe.to_owned()),
                _ => continue,
            },
        };
        let downloading = record.is_some_and(|r| r.downloading(&entry.biz, &entry.root));
        let installed = match manifest::installed(&entry.root, &exe, entry.region.sub_channels()) {
            Ok(installed) => installed,
            Err(error) => {
                use std::error::Error as _;
                let missing = error
                    .source()
                    .and_then(|e| e.downcast_ref::<std::io::Error>())
                    .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound);
                if !missing {
                    crate::error::print_error(&error);
                    continue;
                }
                false
            }
        };
        if !(installed || downloading) || !still_registered(&entry) {
            continue;
        }
        if let Some(previous) = games.get(&entry.biz) {
            let previous: &Game = previous;
            if previous.path.as_ref().and_then(|p| p.canonicalize().ok())
                != entry.root.canonicalize().ok()
            {
                crate::error::print_error(&Error::new(
                    ErrorKind::InvalidGame,
                    format!("Multiple HoYoPlay installations for {}", entry.biz),
                ));
            }
            continue;
        }
        let mut game = Game {
            _type: "hoyoplay".into(),
            id: entry.biz.clone(),
            name,
            path: Some(entry.root.clone()),
            ..Game::default()
        };
        game.state.installed = installed;
        game.state.downloading = downloading;
        games.insert(entry.biz, game);
    }
    games.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn region_of(biz: &str) -> Region {
        if biz.ends_with("_global") {
            Region::Global
        } else {
            Region::Cn
        }
    }

    fn fixture(biz: &str, ini: &str, exe: bool) -> (tempfile::TempDir, Entry) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("游戏 with spaces");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("config.ini"), ini).unwrap();
        let region = region_of(biz);
        if exe {
            fs::write(
                root.join(catalog::find(region, biz).unwrap().exe),
                b"fixture payload",
            )
            .unwrap();
        }
        (
            dir,
            Entry {
                region,
                biz: biz.into(),
                root,
            },
        )
    }

    #[test]
    fn real_download_and_completed_snapshots_use_same_scan_path() {
        let (_a, a) = fixture(
            "hkrpg_cn",
            include_str!("fixtures/starrail-downloading.ini"),
            false,
        );
        let (_b, b) = fixture("nap_cn", include_str!("fixtures/zzz-installed.ini"), true);
        let games = scan(vec![a, b.clone(), b], |_| true, &Default::default());
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].id, "nap_cn");
        assert_eq!(games[0]._type, "hoyoplay");
        assert!(games[0].state.installed);
        assert!(games[0].commands.launch.is_none());
        assert!(!games[0].state.downloading);
    }

    #[test]
    fn version_executable_and_channel_are_all_required() {
        for ini in [
            "[General]\ngame_version=\nchannel=1\nsub_channel=1",
            "[General]\ngame_version=3.3.0\nchannel=2\nsub_channel=1",
            "[General]\ngame_version=3.3.0\nchannel=1",
        ] {
            let (_dir, entry) = fixture("nap_cn", ini, true);
            assert!(scan(vec![entry], |_| true, &Default::default()).is_empty());
        }
        let (_dir, entry) = fixture(
            "nap_cn",
            "[General]\ngame_version=3.3.0\nchannel=1\nsub_channel=1",
            false,
        );
        assert!(scan(vec![entry], |_| true, &Default::default()).is_empty());
    }

    #[test]
    fn malformed_candidate_does_not_hide_valid_installation() {
        let (_a, a) = fixture(
            "nap_cn",
            "[General]\ngame_version=1\ngame_version=2\nchannel=1\nsub_channel=1",
            true,
        );
        let (_b, b) = fixture(
            "hkrpg_cn",
            "\u{feff}[General]\r\ngame_version=4.6.0\r\nchannel=1\r\nsub_channel=1\r\nfuture=true",
            true,
        );
        let games = scan(vec![a, b], |_| true, &Default::default());
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].id, "hkrpg_cn");
    }

    #[test]
    fn changing_registration_and_unknown_games_are_not_returned() {
        let (_dir, mut entry) = fixture(
            "nap_cn",
            "[General]\ngame_version=3.3.0\nchannel=1\nsub_channel=1",
            true,
        );
        assert!(scan(vec![entry.clone()], |_| false, &Default::default()).is_empty());
        entry.biz = "unknown_cn".into();
        assert!(scan(vec![entry], |_| true, &Default::default()).is_empty());
    }

    #[test]
    fn invalid_ids_are_rejected_before_registry_access() {
        for id in ["", "NAP_CN", "../nap_cn", "nap cn", "原神"] {
            assert_eq!(find(id).unwrap_err().kind(), ErrorKind::InvalidGame);
        }
    }

    #[test]
    fn initial_download_and_installed_download_have_independent_flags() {
        let (_a, a) = fixture(
            "hkrpg_cn",
            include_str!("fixtures/starrail-downloading.ini"),
            false,
        );
        let (_b, b) = fixture("nap_cn", include_str!("fixtures/zzz-installed.ini"), true);
        let mut downloads = std::collections::HashMap::new();
        for entry in [&a, &b] {
            downloads.insert(
                entry.biz.clone(),
                serde_json::from_value(serde_json::json!({
                    "gameBiz":entry.biz,"installPath":entry.root,"downloading":true
                }))
                .unwrap(),
            );
        }
        let games = scan(vec![a.clone(), b.clone()], |_| true, &downloads);
        assert_eq!(games.len(), 2);
        assert_eq!(games[0].id, "hkrpg_cn");
        assert!(!games[0].state.installed);
        assert!(games[0].state.downloading);
        assert!(games[1].state.installed);
        assert!(games[1].state.downloading);
        // Clearing a task must not remove an already committed installation.
        let games = scan(vec![a, b], |_| true, &Default::default());
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].id, "nap_cn");
        assert!(games[0].state.installed);
        assert!(!games[0].state.downloading);
    }

    #[test]
    fn rejects_oversized_config_empty_payload_and_directory_payload() {
        let (_dir, entry) = fixture("nap_cn", &"x".repeat(65_537), true);
        assert!(scan(vec![entry.clone()], |_| true, &Default::default()).is_empty());
        fs::write(
            entry.root.join("config.ini"),
            "[General]\ngame_version=3.3.0\nchannel=1\nsub_channel=1",
        )
        .unwrap();
        let exe = entry.root.join("ZenlessZoneZero.exe");
        fs::write(&exe, b"").unwrap();
        assert!(scan(vec![entry.clone()], |_| true, &Default::default()).is_empty());
        fs::remove_file(&exe).unwrap();
        fs::create_dir(&exe).unwrap();
        assert!(scan(vec![entry], |_| true, &Default::default()).is_empty());
    }

    const INSTALLED: &str = "[General]\ngame_version=5.2.0\nchannel=1\nsub_channel=1";

    fn record(biz: &str, root: &std::path::Path, exe: Option<&str>) -> download::Record {
        let mut json = serde_json::json!({"gameBiz":biz,"installPath":root,"downloading":false});
        if let Some(exe) = exe {
            json["gameInstallStatus"] = serde_json::json!({"gameExeName": exe});
        }
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn catalog_is_the_official_cn_snapshot() {
        let ids: Vec<_> = catalog::GAMES.iter().map(|(id, _)| *id).collect();
        assert_eq!(
            ids,
            ["hk4e_cn", "hkrpg_cn", "nap_cn", "bh3_cn", "hyg_cn", "abc_cn"]
        );
        for (id, config) in &catalog::GAMES {
            assert!(valid_biz(id));
            assert!(manifest::plain_exe(config.exe), "{id}");
        }
    }

    // Synthetic fixtures: hk4e_cn/bh3_cn have no local installation evidence yet.
    #[test]
    fn catalog_games_use_the_same_rules_without_local_records() {
        let (_a, genshin) = fixture("hk4e_cn", INSTALLED, true);
        let (_b, bh3) = fixture(
            "bh3_cn",
            "[General]\ngame_version=\nchannel=1\nsub_channel=1",
            false,
        );
        let games = scan(vec![genshin, bh3], |_| true, &Default::default());
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].id, "hk4e_cn");
        assert_eq!(games[0].name, "原神");
        assert!(games[0].state.installed);
    }

    #[test]
    fn unknown_biz_uses_launcher_record_executable() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("New Game");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("config.ini"), INSTALLED).unwrap();
        fs::write(root.join("NewGame.exe"), b"fixture payload").unwrap();
        let entry = Entry {
            region: Region::Cn,
            biz: "new_cn".into(),
            root: root.clone(),
        };
        let mut records = std::collections::HashMap::new();
        assert!(scan(vec![entry.clone()], |_| true, &records).is_empty());
        records.insert(
            "new_cn".into(),
            record("new_cn", &root, Some("NewGame.exe")),
        );
        let games = scan(vec![entry.clone()], |_| true, &records);
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].id, "new_cn");
        assert_eq!(games[0].name, "new_cn");
        assert!(games[0].state.installed);
        // A record for another directory does not describe this installation.
        let other = tempfile::tempdir().unwrap();
        records.insert(
            "new_cn".into(),
            record("new_cn", other.path(), Some("NewGame.exe")),
        );
        assert!(scan(vec![entry], |_| true, &records).is_empty());
    }

    #[test]
    fn invalid_launcher_executable_names_are_ignored() {
        for exe in [
            "",
            r"..\NewGame.exe",
            "sub/NewGame.exe",
            "C:NewGame.exe",
            "NewGame.dll",
            ".exe",
        ] {
            assert!(!manifest::plain_exe(exe), "{exe}");
        }
        assert!(!manifest::plain_exe(&format!("{}.exe", "a".repeat(252))));
        assert!(manifest::plain_exe("NewGame.EXE"));
        let (_dir, entry) = fixture("nap_cn", INSTALLED, true);
        let mut odd = entry.clone();
        odd.biz = "odd_cn".into();
        let mut records = std::collections::HashMap::new();
        records.insert(
            "odd_cn".into(),
            record("odd_cn", &odd.root, Some(r"..\x.exe")),
        );
        let games = scan(vec![odd, entry], |_| true, &records);
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].id, "nap_cn");
    }

    #[test]
    fn catalog_executable_wins_over_launcher_record() {
        let (_dir, entry) = fixture("nap_cn", INSTALLED, true);
        let mut records = std::collections::HashMap::new();
        records.insert(
            "nap_cn".into(),
            record("nap_cn", &entry.root, Some("Missing.exe")),
        );
        let games = scan(vec![entry], |_| true, &records);
        assert_eq!(games.len(), 1);
        assert!(games[0].state.installed);
    }

    #[test]
    fn rejects_configured_path_traversal() {
        let (_dir, entry) = fixture("nap_cn", "", false);
        assert!(manifest::installed(&entry.root, "../other.exe", &["1"]).is_err());
        assert!(manifest::installed(&entry.root, "", &["1"]).is_err());
    }

    #[test]
    fn global_catalog_is_the_official_snapshot() {
        let ids: Vec<_> = catalog::GLOBAL_GAMES.iter().map(|(id, _)| *id).collect();
        assert_eq!(
            ids,
            [
                "hk4e_global",
                "hkrpg_global",
                "nap_global",
                "bh3_global",
                "hyg_global",
                "abc_global"
            ]
        );
        for (id, config) in &catalog::GLOBAL_GAMES {
            assert!(valid_biz(id));
            assert!(manifest::plain_exe(config.exe), "{id}");
        }
        assert_eq!(
            catalog::find(Region::Global, "hk4e_global").unwrap().exe,
            "GenshinImpact.exe"
        );
        // Each region only resolves its own snapshot.
        assert!(catalog::find(Region::Cn, "hk4e_global").is_none());
        assert!(catalog::find(Region::Global, "hk4e_cn").is_none());
    }

    // Synthetic: no global installation has been sampled on a real machine.
    #[test]
    fn global_games_accept_sub_channel_zero_but_cn_does_not() {
        const GLOBAL: &str = "[General]\ngame_version=5.2.0\nchannel=1\nsub_channel=0";
        let (_a, genshin) = fixture("hk4e_global", GLOBAL, true);
        let (_b, cn) = fixture("hk4e_cn", GLOBAL, true);
        let games = scan(vec![genshin, cn], |_| true, &Default::default());
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].id, "hk4e_global");
        assert_eq!(games[0].name, "Genshin Impact");
        assert!(games[0].state.installed);
        for ini in [
            "[General]\ngame_version=5.2.0\nchannel=2\nsub_channel=0",
            "[General]\ngame_version=\nchannel=1\nsub_channel=0",
        ] {
            let (_dir, entry) = fixture("hk4e_global", ini, true);
            assert!(scan(vec![entry], |_| true, &Default::default()).is_empty());
        }
    }

    #[test]
    fn cn_and_global_installations_are_separate_games() {
        let (_a, cn) = fixture("bh3_cn", INSTALLED, true);
        let (_b, global) = fixture("bh3_global", INSTALLED, true);
        let ids: Vec<_> = scan(vec![global, cn], |_| true, &Default::default())
            .into_iter()
            .map(|g| g.id)
            .collect();
        assert_eq!(ids, ["bh3_cn", "bh3_global"]);
    }
}
