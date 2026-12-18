//! Standalone probe for Neverness To Everness (异环 / Perfect World).

use crate::error::{Error, ErrorKind, Result};
use crate::prelude::{Game, GameCommands, GameState, GameType};
use crate::utils::uninstall::{self, UninstallKey};
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

pub const ID: &str = "perfectworld.1289";
const EXPECTED_GAME_ID: &str = "1289";
const DISPLAY_NAME: &str = "异环";
const FILE_LIMIT: u64 = 65_536;

struct LauncherConfig {
    game_id_matches: bool,
    res_root: String,
}

fn read_limited(path: &Path) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(FILE_LIMIT + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > FILE_LIMIT {
        return Err(Error::new(
            ErrorKind::InvalidManifest,
            format!("NTE config exceeds 64 KiB: {}", path.display()),
        ));
    }
    Ok(bytes)
}

fn parse_config_ini(bytes: &[u8]) -> Result<LauncherConfig> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| Error::new(ErrorKind::InvalidManifest, "Invalid NTE Config.ini encoding"))?;
    let mut game_id_matches = false;
    let mut res_root: Option<String> = None;

    for raw_line in text.trim_start_matches('\u{feff}').lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') || line.starts_with('[')
        {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let value = v.trim();
        if (key.eq_ignore_ascii_case("GameID") || key.eq_ignore_ascii_case("OneAppId"))
            && value == EXPECTED_GAME_ID
        {
            game_id_matches = true;
        } else if key.eq_ignore_ascii_case("ResRoot") && !value.is_empty() {
            res_root = Some(value.to_string());
        }
    }

    Ok(LauncherConfig {
        game_id_matches,
        res_root: res_root.unwrap_or_else(|| "/../Client".to_string()),
    })
}

fn parse_res_version(bytes: &[u8]) -> Result<Option<String>> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| Error::new(ErrorKind::InvalidManifest, "Invalid NTE config.xml encoding"))?;
    let mut reader = Reader::from_str(text);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut in_res_version = false;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                if e.name().as_ref() == b"ResVersion" {
                    in_res_version = true;
                }
            }
            Ok(Event::End(e)) => {
                if e.name().as_ref() == b"ResVersion" {
                    in_res_version = false;
                }
            }
            Ok(Event::Text(t)) if in_res_version => {
                let raw = t.decode().map_err(|_| {
                    Error::new(ErrorKind::InvalidManifest, "Malformed NTE config.xml text")
                })?;
                let version = raw.trim();
                if version.len() > 128 || version.chars().any(char::is_control) {
                    return Err(Error::new(
                        ErrorKind::InvalidManifest,
                        "Invalid NTE ResVersion",
                    ));
                }
                if version.is_empty() || version == "0" || version == "0.0" {
                    return Ok(None);
                }
                return Ok(Some(version.to_string()));
            }
            Ok(Event::Eof) => break,
            Err(_) => {
                return Err(Error::new(
                    ErrorKind::InvalidManifest,
                    "Malformed NTE config.xml",
                ));
            }
            _ => {}
        }
        buf.clear();
    }
    Ok(None)
}

/// Resolves a `ResRoot` string (observed: `/../Client`) relative to
/// `<install_root>\NTELauncher` without touching the filesystem.
fn resolve_res_root(launcher_dir: &Path, res_root: &str) -> Option<PathBuf> {
    if res_root.starts_with(r"\\") || res_root.starts_with("//") {
        return None;
    }
    let normalized = res_root.replace('/', "\\");
    let raw_path = Path::new(&normalized);
    if uninstall::drive_path(raw_path) {
        return Some(raw_path.to_path_buf());
    }
    let trimmed = normalized.trim_start_matches('\\');
    let mut out = launcher_dir.to_path_buf();
    for comp in Path::new(trimmed).components() {
        match comp {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    return None;
                }
            }
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    uninstall::drive_path(&out).then_some(out)
}

fn verify_install(install_root: &Path) -> Option<PathBuf> {
    if !uninstall::drive_path(install_root) {
        return None;
    }
    let launcher_dir = install_root.join("NTELauncher");
    let config_ini = launcher_dir.join("Config").join("Config.ini");
    let ini_bytes = read_limited(&config_ini).ok()?;
    let config = parse_config_ini(&ini_bytes).ok()?;
    if !config.game_id_matches {
        return None;
    }

    let config_xml = launcher_dir
        .join("UserData")
        .join("Patcher")
        .join("PatcherSDK")
        .join("config.xml");
    let xml_bytes = read_limited(&config_xml).ok()?;
    parse_res_version(&xml_bytes).ok()??;

    let res_root = resolve_res_root(&launcher_dir, &config.res_root)?;
    let game_root = res_root.join("WindowsNoEditor");
    let canonical_root = game_root.canonicalize().ok()?;

    let exe = game_root
        .join("HT")
        .join("Binaries")
        .join("Win64")
        .join("HTGame.exe");
    let canonical_exe = exe.canonicalize().ok()?;
    if !canonical_exe.starts_with(&canonical_root) {
        return None;
    }
    let meta = fs::metadata(&canonical_exe).ok()?;
    if !meta.is_file() || meta.len() == 0 {
        return None;
    }

    let paks = game_root.join("HT").join("Content").join("Paks");
    if !paks.is_dir() {
        return None;
    }

    Some(game_root)
}

fn matches_uninstall_entry(entry: &UninstallKey) -> bool {
    if !entry.name.eq_ignore_ascii_case("YH") {
        return false;
    }
    let publisher_ok = uninstall::value(&entry.key, "Publisher")
        .map(|v| v.to_string_lossy().to_ascii_lowercase().contains("perfect world"))
        .unwrap_or(false);
    let display_name_ok = uninstall::value(&entry.key, "DisplayName")
        .map(|v| v.to_string_lossy().trim() == DISPLAY_NAME)
        .unwrap_or(false);
    let icon_ok = uninstall::value(&entry.key, "DisplayIcon")
        .map(|v| v.to_string_lossy().to_ascii_lowercase().contains("ntelauncher.exe"))
        .unwrap_or(false);
    publisher_ok || display_name_ok || icon_ok
}

fn candidate_roots(keys: &[UninstallKey]) -> Vec<PathBuf> {
    let mut ranked: Vec<(u8, PathBuf)> = Vec::new();
    for entry in keys {
        if !matches_uninstall_entry(entry) {
            continue;
        }
        if let Some(loc) = uninstall::value(&entry.key, "InstallLocation") {
            let path = PathBuf::from(loc);
            if uninstall::drive_path(&path) && path.is_dir() {
                ranked.push((entry.priority, path));
                continue;
            }
        }
        if let Some(icon) = uninstall::value(&entry.key, "DisplayIcon")
            .and_then(|v| uninstall::icon_path(&v))
        {
            if let Some(parent) = icon.parent() {
                ranked.push((entry.priority, parent.to_path_buf()));
                continue;
            }
        }
        if let Some(cmd) = uninstall::value(&entry.key, "UninstallString")
            .and_then(|v| uninstall::command_path(&v))
        {
            if let Some(parent) = cmd.parent() {
                ranked.push((entry.priority, parent.to_path_buf()));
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
    for root in candidate_roots(keys) {
        if let Some(game_root) = verify_install(&root) {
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

    fn make_valid_tree(root: &Path, res_version: &str, game_id: &str) {
        let launcher = root.join("NTELauncher");
        fs::create_dir_all(launcher.join("Config")).unwrap();
        fs::write(
            launcher.join("Config/Config.ini"),
            format!(
                "[General]\r\nGameID={game_id}\r\nOneAppId={game_id}\r\nResRoot=/../Client\r\n"
            ),
        )
        .unwrap();

        let sdk = launcher.join("UserData/Patcher/PatcherSDK");
        fs::create_dir_all(&sdk).unwrap();
        fs::write(
            sdk.join("config.xml"),
            format!(
                "<?xml version=\"1.0\"?>\n<Config>\n<LocalBranch>PC_160_FHD</LocalBranch>\n<ResVersion>{res_version}</ResVersion>\n<UpdateResVersion>0.0</UpdateResVersion>\n</Config>\n"
            ),
        )
        .unwrap();

        let game = root.join("Client/WindowsNoEditor");
        fs::create_dir_all(game.join("HT/Binaries/Win64")).unwrap();
        fs::create_dir_all(game.join("HT/Content/Paks")).unwrap();
        fs::write(game.join("HT/Binaries/Win64/HTGame.exe"), b"MZ").unwrap();
    }

    #[test]
    fn installed_nte_is_detected() {
        let dir = tempfile::tempdir().unwrap();
        make_valid_tree(dir.path(), "1.6.7", "1289");
        let detected = verify_install(dir.path()).expect("should detect valid NTE install");
        assert_eq!(detected, dir.path().join("Client").join("WindowsNoEditor"));
    }

    #[test]
    fn zero_or_empty_res_version_is_rejected() {
        for ver in ["", "0", "0.0"] {
            let dir = tempfile::tempdir().unwrap();
            make_valid_tree(dir.path(), ver, "1289");
            assert!(verify_install(dir.path()).is_none(), "version={ver}");
        }
    }

    #[test]
    fn wrong_game_id_or_missing_exe_or_paks_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        make_valid_tree(dir.path(), "1.6.7", "9999");
        assert!(verify_install(dir.path()).is_none());

        let dir = tempfile::tempdir().unwrap();
        make_valid_tree(dir.path(), "1.6.7", "1289");
        fs::write(
            dir.path()
                .join("Client/WindowsNoEditor/HT/Binaries/Win64/HTGame.exe"),
            b"",
        )
        .unwrap();
        assert!(verify_install(dir.path()).is_none());

        let dir = tempfile::tempdir().unwrap();
        make_valid_tree(dir.path(), "1.6.7", "1289");
        fs::remove_dir(dir.path().join("Client/WindowsNoEditor/HT/Content/Paks")).unwrap();
        assert!(verify_install(dir.path()).is_none());
    }

    #[test]
    fn unc_res_root_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        make_valid_tree(dir.path(), "1.6.7", "1289");
        fs::write(
            dir.path().join("NTELauncher/Config/Config.ini"),
            "GameID=1289\nResRoot=\\\\server\\share\\Client\n",
        )
        .unwrap();
        assert!(verify_install(dir.path()).is_none());
    }
}
