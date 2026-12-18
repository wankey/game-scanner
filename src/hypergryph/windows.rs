use crate::error::Result;
use crate::utils::uninstall::{drive_path, icon_path, local_file, scopes, uninstall_keys, value, VIEWS};
use std::{collections::HashSet, path::PathBuf};
use winreg::{enums::*, RegKey};

pub(super) const LAUNCHER_EXE: &str = "Launcher.exe";
const DISPLAY_NAME: &str = "鹰角启动器";
const PUBLISHER: &str = "Hypergryph";
const USER_KEY: &str = r"Software\Hypergryph\Launcher";

fn registered_dirs() -> Result<Vec<PathBuf>> {
    let mut keys = uninstall_keys()?;
    keys.sort_by(|a, b| (a.priority, &a.name).cmp(&(b.priority, &b.name)));
    let mut out = Vec::new();
    for item in keys {
        let key = &item.key;
        let name: String = key.get_value("DisplayName").unwrap_or_default();
        let publisher: String = key.get_value("Publisher").unwrap_or_default();
        if name.trim() != DISPLAY_NAME && !publisher.contains(PUBLISHER) {
            continue;
        }
        if let Some(path) = value(key, "InstallLocation").map(PathBuf::from) {
            out.push(path);
        }
        if let Some(path) = value(key, "DisplayIcon")
            .and_then(|icon| icon_path(&icon))
            .and_then(|path| path.parent().map(PathBuf::from))
        {
            out.push(path);
        }
    }
    // Fallback written by the launcher itself: <id>\install_path.
    for (hive, _) in scopes() {
        for view in VIEWS {
            let Ok(root) = RegKey::predef(hive).open_subkey_with_flags(USER_KEY, KEY_READ | view)
            else {
                continue;
            };
            for name in root.enum_keys().flatten() {
                if let Some(path) = root
                    .open_subkey_with_flags(&name, KEY_READ | view)
                    .ok()
                    .and_then(|key| value(&key, "install_path"))
                {
                    out.push(PathBuf::from(path));
                }
            }
        }
    }
    Ok(out)
}

/// Launcher directories that still contain `Launcher.exe`.
pub(super) fn launchers() -> Result<Vec<PathBuf>> {
    let mut seen = HashSet::new();
    Ok(registered_dirs()?
        .into_iter()
        .filter(|dir| drive_path(dir) && local_file(&dir.join(LAUNCHER_EXE)))
        .filter(|dir| seen.insert(dir.canonicalize().unwrap_or_else(|_| dir.clone())))
        .collect())
}
