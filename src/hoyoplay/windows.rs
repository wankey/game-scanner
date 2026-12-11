use super::{Entry, Region};
use crate::error::{print_error, Error, ErrorKind, Result};
use std::{
    ffi::{OsStr, OsString},
    io,
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Component, Path, PathBuf},
};
use winreg::{enums::*, RegKey};

struct Layout {
    /// Per-game keys under HKCU.
    root: &'static str,
    uninstall: &'static str,
    /// gamedata.dat relative to %APPDATA%.
    data: &'static str,
}

/// CN: verified on a real machine (docs/hoyoplay-install-detection-research.md).
/// Global: registry root and uninstall key from Starward GameRegistry.cs; the data path mirrors
/// CN and is unverified. See docs/superpowers/specs/2026-12-11-hoyoplay-all-cn-games-design.md.
fn layout(region: Region) -> Layout {
    match region {
        Region::Cn => Layout {
            root: r"Software\miHoYo\HYP\1_1",
            uninstall: r"Software\Microsoft\Windows\CurrentVersion\Uninstall\HYP_1_1_cn",
            data: "miHoYo/HYP/1_1/data/gamedata.dat",
        },
        Region::Global => Layout {
            root: r"Software\Cognosphere\HYP\1_0",
            uninstall: r"Software\Microsoft\Windows\CurrentVersion\Uninstall\HYP_1_0_global",
            data: "Cognosphere/HYP/1_0/data/gamedata.dat",
        },
    }
}

fn path_value(key: &RegKey, name: &str) -> io::Result<PathBuf> {
    let raw = key.get_raw_value(name)?;
    if !matches!(raw.vtype, REG_SZ | REG_EXPAND_SZ) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Expected REG_SZ path",
        ));
    }
    let value: OsString = key.get_value(name)?;
    let path = PathBuf::from(if raw.vtype == REG_EXPAND_SZ {
        expand(&value)
    } else {
        value
    });
    if !local_path(&path) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Expected local absolute path",
        ));
    }
    Ok(path)
}

fn expand(value: &OsStr) -> OsString {
    let input: Vec<u16> = value.encode_wide().collect();
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < input.len() {
        if input[pos] == b'%' as u16 {
            if let Some(end) = input[pos + 1..].iter().position(|c| *c == b'%' as u16) {
                let end = pos + 1 + end;
                let name = OsString::from_wide(&input[pos + 1..end]);
                if let Some(replacement) = std::env::var_os(&name) {
                    out.extend(replacement.encode_wide());
                    pos = end + 1;
                    continue;
                }
            }
        }
        out.push(input[pos]);
        pos += 1;
    }
    OsString::from_wide(&out)
}

fn local_path(path: &Path) -> bool {
    path.is_absolute()
        && matches!(path.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), std::path::Prefix::Disk(_)))
}

fn open_root(region: Region, view: u32) -> io::Result<RegKey> {
    RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(layout(region).root, KEY_READ | view)
}

/// Registered games of every region. Fails only if no region's registry root is readable.
pub(super) fn entries() -> Result<Vec<Entry>> {
    let mut out = Vec::new();
    let mut failure = None;
    let mut any = false;
    for region in Region::ALL {
        match region_entries(region) {
            Ok(entries) => {
                any = true;
                out.extend(entries);
            }
            Err(error) => failure = Some(error),
        }
    }
    match failure {
        Some(error) if !any => Err(error),
        Some(error) => {
            print_error(&error);
            Ok(out)
        }
        None => Ok(out),
    }
}

fn region_entries(region: Region) -> Result<Vec<Entry>> {
    let mut out = Vec::new();
    let mut readable = false;
    let mut failure = None;
    for view in [KEY_WOW64_32KEY, KEY_WOW64_64KEY] {
        let root = match open_root(region, view) {
            Ok(root) => {
                readable = true;
                root
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                readable = true;
                continue;
            }
            Err(e) => {
                failure = Some(e);
                continue;
            }
        };
        for name in root.enum_keys() {
            let result = (|| -> io::Result<Option<Entry>> {
                let name = name?;
                if !super::valid_biz(&name) {
                    return Ok(None);
                }
                let key = root.open_subkey_with_flags(&name, KEY_READ | view)?;
                let biz: String = key.get_value("GameBiz")?;
                if biz != name {
                    return Ok(None);
                }
                Ok(Some(Entry {
                    region,
                    biz,
                    root: path_value(&key, "GameInstallPath")?,
                }))
            })();
            match result {
                Ok(Some(entry)) => out.push(entry),
                Ok(None) => {}
                Err(error) => print_error(&Error::new(ErrorKind::WinReg, error)),
            }
        }
    }
    if let Some(error) = failure {
        let error = Error::new(ErrorKind::WinReg, error);
        if !readable {
            return Err(error);
        }
        print_error(&error);
    }
    Ok(out)
}

pub(super) fn still_registered(entry: &Entry) -> bool {
    [KEY_WOW64_32KEY, KEY_WOW64_64KEY].into_iter().any(|view| {
        let Ok(root) = open_root(entry.region, view) else {
            return false;
        };
        let Ok(key) = root.open_subkey_with_flags(&entry.biz, KEY_READ | view) else {
            return false;
        };
        key.get_value::<String, _>("GameBiz").ok().as_deref() == Some(entry.biz.as_str())
            && path_value(&key, "GameInstallPath").ok().as_ref() == Some(&entry.root)
    })
}

/// The first launcher found, CN before global.
pub(super) fn executable() -> Result<PathBuf> {
    for region in Region::ALL {
        if let Some(exe) = region_executable(region) {
            return Ok(exe);
        }
    }
    Err(Error::new(
        ErrorKind::LauncherNotFound,
        "miHoYo Launcher / HoYoPlay not found",
    ))
}

fn region_executable(region: Region) -> Option<PathBuf> {
    for view in [KEY_WOW64_32KEY, KEY_WOW64_64KEY] {
        if let Ok(key) = open_root(region, view) {
            if let Ok(path) = path_value(&key, "InstallPath") {
                let exe = path.join("launcher.exe");
                if exe.is_file() {
                    return Some(exe);
                }
            }
        }
        for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
            if let Ok(key) = RegKey::predef(hive)
                .open_subkey_with_flags(layout(region).uninstall, KEY_READ | view)
            {
                if let Ok(path) = path_value(&key, "InstallLocation") {
                    let exe = path.join("launcher.exe");
                    if exe.is_file() {
                        return Some(exe);
                    }
                }
                if let Ok(path) = path_value(&key, "DisplayIcon") {
                    if path.is_file() {
                        return Some(path);
                    }
                }
            }
        }
    }
    None
}

/// Launcher records for the registered games of one region.
pub(super) fn records(
    region: Region,
    wanted: &std::collections::HashSet<String>,
) -> Result<std::collections::HashMap<String, super::download::Record>> {
    let Some(base) = directories::BaseDirs::new() else {
        return Err(Error::new(
            ErrorKind::IO,
            "Cannot locate HoYoPlay application data",
        ));
    };
    let path = base.data_dir().join(layout(region).data);
    if !path.try_exists()? {
        return Ok(Default::default());
    }
    super::download::load(&path, wanted)
}
