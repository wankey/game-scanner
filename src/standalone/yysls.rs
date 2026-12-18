//! Standalone probe for Where Winds Meet (燕云十六声 / NetEase h72).

use crate::error::{Error, ErrorKind, Result};
use crate::prelude::{Game, GameCommands, GameState, GameType};
use crate::utils::uninstall::{self, UninstallKey};
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use winreg::{enums::*, RegKey};

pub const ID: &str = "netease.h72";
const DISPLAY_NAME: &str = "燕云十六声";
const FILE_LIMIT: u64 = 65_536;

fn read_limited(path: &Path) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(FILE_LIMIT + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > FILE_LIMIT {
        return Err(Error::new(
            ErrorKind::InvalidManifest,
            format!("YYSLS config exceeds 64 KiB: {}", path.display()),
        ));
    }
    Ok(bytes)
}

fn parse_setting_ini(bytes: &[u8]) -> Result<Option<PathBuf>> {
    let text = std::str::from_utf8(bytes).map_err(|_| {
        Error::new(
            ErrorKind::InvalidManifest,
            "Invalid YYSLS setting.ini encoding",
        )
    })?;
    for raw_line in text.trim_start_matches('\u{feff}').lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') || line.starts_with('[')
        {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if k.trim().eq_ignore_ascii_case("InstallPath") {
            let value = v.trim();
            if value.is_empty() {
                return Ok(None);
            }
            let normalized = value.replace('/', "\\");
            let path = PathBuf::from(normalized);
            return Ok(uninstall::drive_path(&path).then_some(path));
        }
    }
    Ok(None)
}

fn has_base_package(bytes: &[u8]) -> bool {
    let Ok(Value::Object(map)) = serde_json::from_slice::<Value>(bytes) else {
        return false;
    };
    let Some(Value::Array(list)) = map.get("pkg_name_list") else {
        return false;
    };
    list.iter().any(|item| item.as_str() == Some("pkg"))
}

fn has_valid_executable(game_root: &Path, canonical_root: &Path) -> bool {
    for subdir in ["Win64r", "Win64rh"] {
        let exe = game_root
            .join("LocalData")
            .join("Patch")
            .join("BinPatch")
            .join("Engine")
            .join("Binaries")
            .join(subdir)
            .join("yysls.exe");
        let Ok(canonical_exe) = exe.canonicalize() else {
            continue;
        };
        if !canonical_exe.starts_with(canonical_root) {
            continue;
        }
        if let Ok(meta) = fs::metadata(&canonical_exe) {
            if meta.is_file() && meta.len() > 0 {
                return true;
            }
        }
    }
    false
}

fn verify_game_root(game_root: &Path) -> Option<PathBuf> {
    if !uninstall::drive_path(game_root) {
        return None;
    }
    let canonical_root = game_root.canonicalize().ok()?;

    let pkg_info = game_root.join("LocalData").join("package_info.txt");
    let pkg_info_bytes = read_limited(&pkg_info).ok()?;
    if !matches!(serde_json::from_slice::<Value>(&pkg_info_bytes), Ok(Value::Object(_))) {
        return None;
    }

    let version_ini = game_root
        .join("LocalData")
        .join("Patch")
        .join("BinPatch")
        .join("version.ini");
    let ver_meta = fs::metadata(&version_ini).ok()?;
    if !ver_meta.is_file() || ver_meta.len() == 0 {
        return None;
    }

    let patch_conf = game_root.join("LocalData").join("patch_conf.json");
    let patch_conf_bytes = read_limited(&patch_conf).ok()?;
    if !has_base_package(&patch_conf_bytes) {
        return None;
    }

    if !has_valid_executable(game_root, &canonical_root) {
        return None;
    }

    Some(game_root.to_path_buf())
}

fn verify_launcher_root(launcher_root: &Path) -> Option<PathBuf> {
    let setting_ini = launcher_root
        .join("Win32")
        .join("deploy")
        .join("setting.ini");
    let bytes = read_limited(&setting_ini).ok()?;
    let game_root = parse_setting_ini(&bytes).ok()??;
    verify_game_root(&game_root)
}

fn matches_uninstall_entry(entry: &UninstallKey) -> bool {
    if !entry.name.eq_ignore_ascii_case("yysls_launcher_uninstall") {
        return false;
    }
    let publisher_ok = uninstall::value(&entry.key, "Publisher")
        .map(|v| v.to_string_lossy().to_ascii_lowercase().contains("netease"))
        .unwrap_or(false);
    let display_name_ok = uninstall::value(&entry.key, "DisplayName")
        .map(|v| v.to_string_lossy().trim() == DISPLAY_NAME)
        .unwrap_or(false);
    publisher_ok || display_name_ok
}

fn launcher_root_from_exe(exe: &Path) -> Option<PathBuf> {
    let mut cur = exe.parent();
    for _ in 0..4 {
        let dir = cur?;
        if dir.join("Win32").join("deploy").join("setting.ini").is_file() {
            return Some(dir.to_path_buf());
        }
        cur = dir.parent();
    }
    None
}

fn candidate_launcher_roots(keys: &[UninstallKey]) -> Vec<PathBuf> {
    let mut ranked: Vec<(u8, PathBuf)> = Vec::new();
    for entry in keys {
        if !matches_uninstall_entry(entry) {
            continue;
        }
        if let Some(icon) = uninstall::value(&entry.key, "DisplayIcon")
            .and_then(|v| uninstall::icon_path(&v))
        {
            if let Some(root) = launcher_root_from_exe(&icon) {
                ranked.push((entry.priority, root));
                continue;
            }
        }
        if let Some(cmd) = uninstall::value(&entry.key, "UninstallString")
            .and_then(|v| uninstall::command_path(&v))
        {
            if let Some(parent) = cmd.parent() {
                ranked.push((entry.priority, parent.to_path_buf()));
                continue;
            }
        }
        if let Some(loc) = uninstall::value(&entry.key, "InstallLocation") {
            let path = PathBuf::from(loc);
            if uninstall::drive_path(&path) && path.is_dir() {
                ranked.push((entry.priority, path));
            }
        }
    }

    // Fallback: HKCU\Software\Netease\yysls -> installpath
    for view in uninstall::VIEWS {
        if let Ok(key) =
            RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(r"Software\Netease\yysls", KEY_READ | view)
        {
            if let Some(raw) = uninstall::value(&key, "installpath") {
                let path = PathBuf::from(raw);
                if uninstall::drive_path(&path) && path.is_dir() {
                    ranked.push((2, path));
                }
            }
        }
    }

    ranked.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (_, path) in ranked {
        let norm = path.to_string_lossy().to_ascii_lowercase();
        if seen.insert(norm) {
            out.push(path);
        }
    }
    out
}

pub fn detect(keys: &[UninstallKey]) -> Result<Option<Game>> {
    for launcher_root in candidate_launcher_roots(keys) {
        if let Some(game_root) = verify_launcher_root(&launcher_root) {
            return Ok(Some(Game {
                _type: GameType::Standalone.to_string(),
                id: ID.to_string(),
                match_identity: None,
                name: DISPLAY_NAME.to_string(),
                path: Some(game_root),
                commands: GameCommands::default(),
                state: GameState {
                    installed: true,
                    needs_update: false,
                    downloading: false,
                    total_bytes: None,
                    received_bytes: None,
                },
            }));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_valid_game(game_root: &Path, patch_conf: &str, exe_subdir: &str) {
        let local = game_root.join("LocalData");
        fs::create_dir_all(&local).unwrap();
        fs::write(
            local.join("package_info.txt"),
            r#"{"publish_type":"formal","branch":"publish"}"#,
        )
        .unwrap();
        fs::write(local.join("patch_conf.json"), patch_conf).unwrap();

        let binpatch = local.join("Patch/BinPatch");
        fs::create_dir_all(&binpatch).unwrap();
        fs::write(binpatch.join("version.ini"), b"Engine\\Binaries\\Win64r\\yysls.exe abc 123\n")
            .unwrap();

        let bin = binpatch.join("Engine/Binaries").join(exe_subdir);
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join("yysls.exe"), b"MZ").unwrap();
    }

    #[test]
    fn cross_drive_install_with_pending_subpackage_queue_is_detected() {
        let launcher_dir = tempfile::tempdir().unwrap();
        let game_dir = tempfile::tempdir().unwrap();

        let deploy = launcher_dir.path().join("Win32/deploy");
        fs::create_dir_all(&deploy).unwrap();
        let forward_path = game_dir.path().to_string_lossy().replace('\\', "/");
        fs::write(
            deploy.join("setting.ini"),
            format!("[Setting]\r\nInstallPath={forward_path}\r\nPackageLevel=1\r\n"),
        )
        .unwrap();

        // Observed 06-patch_conf.json: downloading_list still holds cancelled "jiangnan".
        let patch_conf = r#"{
            "pkg_name_list": ["pkg", "cutscene", "waiguan", "kaifeng", "hexi", "bjs", "qingzhou"],
            "downloading_list": ["jiangnan"],
            "waiting_list": ["pvp", "pve", "wyc"]
        }"#;
        make_valid_game(game_dir.path(), patch_conf, "Win64rh");

        let detected = verify_launcher_root(launcher_dir.path())
            .expect("should detect valid YYSLS install even with non-empty downloading_list");
        assert_eq!(detected, game_dir.path());
    }

    #[test]
    fn missing_base_pkg_or_invalid_package_info_is_rejected() {
        let game_dir = tempfile::tempdir().unwrap();
        make_valid_game(
            game_dir.path(),
            r#"{"pkg_name_list":["cutscene"],"downloading_list":["pkg"]}"#,
            "Win64r",
        );
        assert!(verify_game_root(game_dir.path()).is_none());

        let game_dir = tempfile::tempdir().unwrap();
        make_valid_game(game_dir.path(), r#"{"pkg_name_list":["pkg"]}"#, "Win64r");
        fs::write(game_dir.path().join("LocalData/package_info.txt"), b"not json").unwrap();
        assert!(verify_game_root(game_dir.path()).is_none());
    }

    #[test]
    fn unc_install_path_in_setting_ini_is_rejected() {
        let parsed = parse_setting_ini(b"InstallPath=\\\\server\\share\\yysls\n").unwrap();
        assert!(parsed.is_none());
    }
}
