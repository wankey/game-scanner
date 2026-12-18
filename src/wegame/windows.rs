use super::Entry;
use crate::error::{Error, ErrorKind, Result};
use crate::utils::uninstall::{
    command_path, drive_path, icon_path, local_file, scopes, uninstall_keys, value, UNINSTALL,
    VIEWS,
};
use std::path::PathBuf;
use winreg::{enums::*, RegKey};

pub(super) fn entries() -> Result<Vec<Entry>> {
    let mut out = Vec::new();
    for item in uninstall_keys()? {
        let key = &item.key;
        let uninstaller = value(key, "UninstallString").and_then(|value| command_path(&value));
        let mut roots = Vec::new();
        if let Some(location) = value(key, "InstallLocation") {
            let path = PathBuf::from(location);
            if drive_path(&path) {
                roots.push(path);
            }
        }
        if let Some(path) = uninstaller.as_ref().and_then(|p| p.parent()) {
            roots.push(path.into());
        }
        if let Some(path) = value(key, "DisplayIcon").and_then(|value| icon_path(&value)) {
            if let Some(parent) = path.parent() {
                roots.push(parent.into());
            }
        }
        if !roots.is_empty() {
            out.push(Entry {
                priority: item.priority,
                key: item.name,
                name: key.get_value("DisplayName").unwrap_or_default(),
                roots,
                uninstaller,
            });
        }
    }
    Ok(out)
}

pub(super) fn executable() -> Result<PathBuf> {
    for (hive, _) in scopes() {
        for view in VIEWS {
            let root = RegKey::predef(hive);
            if let Ok(key) = root.open_subkey_with_flags(
                r"Software\Classes\wegame\shell\open\command",
                KEY_READ | view,
            ) {
                if let Some(path) = value(&key, "").and_then(|v| command_path(&v)) {
                    return Ok(path);
                }
            }
            if let Ok(key) =
                root.open_subkey_with_flags(format!(r"{UNINSTALL}\WeGame"), KEY_READ | view)
            {
                if let Some(path) = value(&key, "DisplayIcon").and_then(|v| icon_path(&v)) {
                    return Ok(path);
                }
                if let Some(path) = value(&key, "UninstallString").and_then(|v| command_path(&v)) {
                    if let Some(parent) = path.parent() {
                        let exe = parent.join("wegame.exe");
                        if local_file(&exe) {
                            return Ok(exe);
                        }
                    }
                }
            }
        }
    }
    Err(Error::new(
        ErrorKind::LauncherNotFound,
        "WeGame executable not found",
    ))
}
