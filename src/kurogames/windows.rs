use crate::error::Result;
use crate::utils::uninstall::{command_path, drive_path, icon_path, local_file, uninstall_keys, value};
use std::{collections::HashSet, path::PathBuf};

/// Uninstall keys of both observed launcher kinds share this prefix:
/// `KRInstall KuroGames Launcher` (platform) and `KRInstall Wuthering Waves`
/// (single-game launcher).
const KEY_PREFIX: &str = "KRInstall ";
pub(super) const LAUNCHER_EXE: &str = "launcher.exe";

/// Launcher directories that still contain `launcher.exe`, user hive first.
pub(super) fn launchers() -> Result<Vec<PathBuf>> {
    let mut keys = uninstall_keys()?;
    keys.sort_by(|a, b| (a.priority, &a.name).cmp(&(b.priority, &b.name)));
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for item in keys {
        if !item.name.starts_with(KEY_PREFIX) {
            continue;
        }
        let key = &item.key;
        let candidates = [
            value(key, "InstallPath")
                .map(PathBuf::from)
                .filter(|path| drive_path(path)),
            value(key, "DisplayIcon")
                .and_then(|icon| icon_path(&icon))
                .and_then(|path| path.parent().map(PathBuf::from)),
            value(key, "UninstallString")
                .and_then(|command| command_path(&command))
                .and_then(|path| path.parent().map(PathBuf::from)),
        ];
        for dir in candidates.into_iter().flatten() {
            if local_file(&dir.join(LAUNCHER_EXE)) {
                if seen.insert(dir.canonicalize().unwrap_or_else(|_| dir.clone())) {
                    out.push(dir);
                }
                break;
            }
        }
    }
    Ok(out)
}
