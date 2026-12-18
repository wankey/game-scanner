//! Windows uninstall-registry access shared by launcher modules: enumerating
//! uninstall keys across hives and WOW64 views, and turning registry command /
//! icon strings into local executable paths.
use crate::error::{print_error, Error, ErrorKind, Result};
use std::{
    ffi::{OsStr, OsString},
    io,
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
};
use winreg::{enums::*, RegKey, HKEY};

pub const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
pub const VIEWS: [u32; 2] = [KEY_WOW64_32KEY, KEY_WOW64_64KEY];

/// Hives in lookup order with their priority (lower wins): user before machine.
pub fn scopes() -> [(HKEY, u8); 2] {
    [(HKEY_CURRENT_USER, 0), (HKEY_LOCAL_MACHINE, 1)]
}

/// One subkey of an `Uninstall` registry key.
pub struct UninstallKey {
    pub priority: u8,
    pub name: String,
    pub key: RegKey,
}

/// Enumerates every uninstall subkey in HKCU/HKLM, both registry views.
/// Missing parents are normal; the call fails only when no source could be read.
pub fn uninstall_keys() -> Result<Vec<UninstallKey>> {
    let mut out = Vec::new();
    let mut successes = 0;
    let mut failure = None;
    for (hive, priority) in scopes() {
        for view in VIEWS {
            let parent =
                match RegKey::predef(hive).open_subkey_with_flags(UNINSTALL, KEY_READ | view) {
                    Ok(key) => key,
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {
                        successes += 1;
                        continue;
                    }
                    Err(error) => {
                        failure = Some(error);
                        continue;
                    }
                };
            let mut source_failed = false;
            for name in parent.enum_keys() {
                let name = match name {
                    Ok(name) => name,
                    Err(error) => {
                        source_failed = true;
                        failure = Some(error);
                        continue;
                    }
                };
                match parent.open_subkey_with_flags(&name, KEY_READ | view) {
                    Ok(key) => out.push(UninstallKey {
                        priority,
                        name,
                        key,
                    }),
                    Err(error) => print_error(&Error::new(ErrorKind::WinReg, error)),
                }
            }
            if !source_failed {
                successes += 1;
            }
        }
    }
    if let Some(error) = failure {
        let error = Error::new(ErrorKind::WinReg, error);
        if successes == 0 {
            return Err(error);
        }
        print_error(&error);
    }
    Ok(out)
}

/// Reads a string value, expanding `REG_EXPAND_SZ` environment references.
pub fn value(key: &RegKey, name: &str) -> Option<OsString> {
    let raw = key.get_raw_value(name).ok()?;
    let value: OsString = key.get_value(name).ok()?;
    Some(if raw.vtype == REG_EXPAND_SZ {
        expand(&value)
    } else {
        value
    })
}

pub fn expand(value: &OsStr) -> OsString {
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

/// Drive-qualified absolute path (`C:\...`), rejecting UNC and device paths.
/// Does not touch the file system.
pub fn drive_path(path: &Path) -> bool {
    let text = path.as_os_str().encode_wide().collect::<Vec<_>>();
    text.len() >= 3 && text[1] == b':' as u16 && matches!(text[2], 47 | 92) && path.is_absolute()
}

pub fn local_file(path: &Path) -> bool {
    drive_path(path) && path.is_file()
}

fn direct_executable(path: &Path) -> bool {
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    !matches!(
        name.as_str(),
        "msiexec.exe"
            | "rundll32.exe"
            | "cmd.exe"
            | "powershell.exe"
            | "pwsh.exe"
            | "wscript.exe"
            | "cscript.exe"
    ) && local_file(path)
}

/// Executable named by a command line; public hosts (msiexec, cmd, ...) and
/// ambiguous unquoted paths are refused.
pub fn command_path(command: &OsStr) -> Option<PathBuf> {
    let wide: Vec<u16> = command.encode_wide().collect();
    let start = wide.iter().position(|c| !matches!(*c, 9 | 32))?;
    if wide[start] == b'"' as u16 {
        let rest = &wide[start + 1..];
        let end = rest.iter().position(|c| *c == b'"' as u16)?;
        let path = PathBuf::from(OsString::from_wide(&rest[..end]));
        return direct_executable(&path).then_some(path);
    }
    let mut candidates = Vec::new();
    for end in start + 4..=wide.len() {
        let suffix = &wide[end - 4..end];
        if suffix[0] == 46
            && suffix[1] | 32 == 101
            && suffix[2] | 32 == 120
            && suffix[3] | 32 == 101
            && (end == wide.len() || matches!(wide[end], 9 | 32))
        {
            let path = PathBuf::from(OsString::from_wide(&wide[start..end]));
            if direct_executable(&path) {
                candidates.push(path);
            }
        }
    }
    if candidates.len() == 1 {
        candidates.pop()
    } else {
        None
    }
}

/// File named by a `DisplayIcon` value, with an optional `,index` suffix.
pub fn icon_path(icon: &OsStr) -> Option<PathBuf> {
    let wide: Vec<u16> = icon.encode_wide().collect();
    let end = if let Some(comma) = wide.iter().rposition(|c| *c == b',' as u16) {
        let suffix = String::from_utf16_lossy(&wide[comma + 1..]);
        if suffix.trim().parse::<i32>().is_ok() {
            comma
        } else {
            wide.len()
        }
    } else {
        wide.len()
    };
    let mut text = &wide[..end];
    while text.first().is_some_and(|c| matches!(*c, 9 | 32)) {
        text = &text[1..];
    }
    while text.last().is_some_and(|c| matches!(*c, 9 | 32)) {
        text = &text[..text.len() - 1];
    }
    if text.first() == Some(&34) && text.last() == Some(&34) && text.len() >= 2 {
        text = &text[1..text.len() - 1];
    }
    let path = PathBuf::from(OsString::from_wide(text));
    local_file(&path).then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_unicode_unquoted_and_quoted_commands_and_icons() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("崩坏 3 (test).exe");
        std::fs::write(&path, b"test").unwrap();
        assert_eq!(
            command_path(OsStr::new(&format!("{} /uninstall", path.display()))),
            Some(path.clone())
        );
        assert_eq!(
            command_path(OsStr::new(&format!("\"{}\" /uninstall", path.display()))),
            Some(path.clone())
        );
        assert_eq!(
            icon_path(OsStr::new(&format!("\"{}\",0", path.display()))),
            Some(path)
        );
    }

    #[test]
    fn ignores_public_uninstall_hosts_and_missing_files() {
        let dir = tempfile::tempdir().unwrap();
        let host = dir.path().join("msiexec.exe");
        std::fs::write(&host, b"test").unwrap();
        assert!(command_path(host.as_os_str()).is_none());
        assert!(command_path(OsStr::new(r"C:\missing\uninstall.exe")).is_none());
    }

    #[test]
    fn expands_environment_without_changing_unknown_variables() {
        let expected = std::env::var_os("SystemRoot").unwrap();
        assert_eq!(expand(OsStr::new("%SystemRoot%")), expected);
        assert_eq!(
            expand(OsStr::new("%GAME_SCANNER_NONEXISTENT_VARIABLE%")),
            OsString::from("%GAME_SCANNER_NONEXISTENT_VARIABLE%")
        );
    }

    #[test]
    fn refuses_ambiguous_unquoted_executable_paths() {
        let dir = tempfile::tempdir().unwrap();
        let short = dir.path().join("game.exe");
        let long = dir.path().join("game.exe other.exe");
        std::fs::write(&short, b"test").unwrap();
        std::fs::write(&long, b"test").unwrap();
        assert!(command_path(long.as_os_str()).is_none());
        assert_eq!(
            command_path(OsStr::new(&format!("\"{}\"", long.display()))),
            Some(long)
        );
    }

    #[test]
    fn drive_paths_reject_unc_and_relative_paths() {
        assert!(drive_path(Path::new(r"E:\Games")));
        assert!(!drive_path(Path::new(r"\\server\share\Games")));
        assert!(!drive_path(Path::new(r"Games\x")));
    }
}
