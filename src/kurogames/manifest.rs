//! KuroGames launcher data formats: the obfuscated `KRApp.conf` game catalog
//! and `kr_game_cache/kr_game_temp.bin` install records.
//!
//! Both files are base64 text whose decoded bytes are XOR-ed with `0x63`,
//! yielding UTF-8 JSON (observed on launcher 3.1.0.1 and 3.2.0.2).
use crate::error::{Error, ErrorKind, Result};
use serde::{Deserialize, Deserializer};
use std::{collections::BTreeMap, fs, io::Read, path::Path};

const XOR_KEY: u8 = 0x63;
const MAX_FILE: u64 = 1 << 20;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CatalogGame {
    pub game_id: String,
    #[serde(default, deserialize_with = "text")]
    pub res_id: String,
    #[serde(default)]
    pub game_name: BTreeMap<String, String>,
    #[serde(default)]
    pub game_dir_name: String,
    #[serde(default)]
    pub game_exe_name: String,
    #[serde(default)]
    pub key_file_check_list: Vec<String>,
}

impl CatalogGame {
    pub fn display_name(&self) -> String {
        self.game_name
            .get("zh-Hans")
            .filter(|name| !name.trim().is_empty())
            .or_else(|| self.game_name.values().find(|name| !name.trim().is_empty()))
            .cloned()
            .unwrap_or_else(|| self.game_id.clone())
    }

    /// Files that must exist for the game to count as installed.
    pub fn key_files(&self) -> Vec<&str> {
        let listed: Vec<&str> = self
            .key_file_check_list
            .iter()
            .map(|file| file.trim())
            .filter(|file| !file.is_empty())
            .collect();
        if !listed.is_empty() {
            return listed;
        }
        let exe = self.game_exe_name.trim();
        if exe.is_empty() {
            Vec::new()
        } else {
            vec![exe]
        }
    }
}

#[derive(Deserialize)]
struct AppConf {
    #[serde(default)]
    games: Vec<CatalogGame>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(super) struct Resource {
    #[serde(default, deserialize_with = "text")]
    pub res_id: String,
    #[serde(default)]
    pub install_dir_path: String,
}

#[derive(Deserialize)]
struct Settings {
    #[serde(default)]
    resources: Option<serde_json::Value>,
}

/// Accepts a JSON string or number as text.
fn text<'de, D: Deserializer<'de>>(deserializer: D) -> std::result::Result<String, D::Error> {
    Ok(match serde_json::Value::deserialize(deserializer)? {
        serde_json::Value::String(text) => text,
        serde_json::Value::Number(number) => number.to_string(),
        _ => String::new(),
    })
}

fn base64(input: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() / 4 * 3);
    let mut buffer = 0u32;
    let mut bits = 0;
    let mut padding = 0;
    for &byte in input {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => {
                padding += 1;
                continue;
            }
            b' ' | b'\t' | b'\r' | b'\n' => continue,
            _ => return None,
        };
        if padding > 0 {
            return None;
        }
        buffer = (buffer << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
        }
    }
    (padding <= 2).then_some(out)
}

/// Reverses the launcher obfuscation: base64, then XOR every byte.
pub(super) fn decode(text: &[u8]) -> Result<Vec<u8>> {
    let text = text.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(text);
    let mut bytes = base64(text).ok_or_else(|| {
        Error::new(
            ErrorKind::InvalidManifest,
            "KuroGames data is not valid base64",
        )
    })?;
    for byte in &mut bytes {
        *byte ^= XOR_KEY;
    }
    Ok(bytes)
}

fn read_decoded(path: &Path) -> Result<Vec<u8>> {
    let file = fs::File::open(path)?;
    if file.metadata()?.len() > MAX_FILE {
        return Err(Error::new(
            ErrorKind::InvalidManifest,
            format!("{} exceeds 1 MiB", path.display()),
        ));
    }
    let mut text = Vec::new();
    file.take(MAX_FILE + 1).read_to_end(&mut text)?;
    decode(&text)
}

pub(super) fn parse_catalog(json: &[u8]) -> Result<Vec<CatalogGame>> {
    Ok(serde_json::from_slice::<AppConf>(json)?.games)
}

/// `resources` is itself a JSON-encoded string in observed files; a plain
/// array is accepted too.
pub(super) fn parse_resources(json: &[u8]) -> Result<Vec<Resource>> {
    let settings: Settings = serde_json::from_slice(json)?;
    Ok(match settings.resources {
        None | Some(serde_json::Value::Null) => Vec::new(),
        Some(serde_json::Value::String(inner)) if inner.trim().is_empty() => Vec::new(),
        Some(serde_json::Value::String(inner)) => serde_json::from_str(&inner)?,
        Some(value) => serde_json::from_value(value)?,
    })
}

fn version_key(name: &str) -> Option<Vec<u64>> {
    name.split('.').map(|part| part.parse().ok()).collect()
}

/// Catalog from the newest `<launcher>/<version>/Assets/KRApp.conf`.
pub(super) fn catalog(launcher: &Path) -> Result<Vec<CatalogGame>> {
    let mut newest: Option<(Vec<u64>, std::path::PathBuf)> = None;
    for item in fs::read_dir(launcher)? {
        let item = item?;
        let name = item.file_name().to_string_lossy().into_owned();
        let Some(version) = version_key(&name) else {
            continue;
        };
        let conf = item.path().join("Assets").join("KRApp.conf");
        if conf.is_file() && newest.as_ref().map_or(true, |(best, _)| version > *best) {
            newest = Some((version, conf));
        }
    }
    let (_, conf) = newest.ok_or_else(|| {
        Error::new(
            ErrorKind::InvalidManifest,
            format!("No KRApp.conf under {}", launcher.display()),
        )
    })?;
    parse_catalog(&read_decoded(&conf)?)
}

/// Install records; a missing file means the launcher has none yet.
pub(super) fn resources(launcher: &Path) -> Result<Vec<Resource>> {
    let path = launcher.join("kr_game_cache").join("kr_game_temp.bin");
    if !path.try_exists()? {
        return Ok(Vec::new());
    }
    parse_resources(&read_decoded(&path)?)
}

#[cfg(test)]
pub(super) fn encode(json: &str) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes: Vec<u8> = json.bytes().map(|b| b ^ XOR_KEY).collect();
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |acc, (i, b)| acc | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_observed_launcher_prefix() {
        // First bytes of a real KRApp.conf: "{\r\n    \"" pretty-printed JSON.
        assert_eq!(decode(b"GG5pQ0NDQ0E=").unwrap(), b"{\r\n    \"");
    }

    #[test]
    fn round_trips_and_rejects_garbage() {
        for json in ["{}", "{\"a\":1}", "{\"鸣潮\":true}"] {
            assert_eq!(decode(encode(json).as_bytes()).unwrap(), json.as_bytes());
        }
        assert!(decode(b"not base64!").is_err());
    }

    #[test]
    fn parses_catalog_fields_with_numeric_res_id_and_unknown_fields() {
        let games = parse_catalog(
            r#"{"appId":"10003","games":[{"gameId":"G152","resId":10003,"gameName":{"zh-Hans":"鸣潮"},
            "gameDirName":"Wuthering Waves Game","gameExeName":"Wuthering Waves.exe",
            "keyFileCheckList":["Client/Binaries/Win64/Client-Win64-Shipping.exe","Wuthering Waves.exe"],
            "bundles":[]}],"reservationGames":[{"gameId":"G290"}]}"#
                .as_bytes(),
        )
        .unwrap();
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].game_id, "G152");
        assert_eq!(games[0].res_id, "10003");
        assert_eq!(games[0].display_name(), "鸣潮");
        assert_eq!(games[0].key_files().len(), 2);
    }

    #[test]
    fn key_files_fall_back_to_exe_and_name_falls_back_to_id() {
        let games = parse_catalog(br#"{"games":[{"gameId":"G148","gameExeName":"PGR.exe"}]}"#).unwrap();
        assert_eq!(games[0].key_files(), vec!["PGR.exe"]);
        assert_eq!(games[0].display_name(), "G148");
    }

    #[test]
    fn parses_string_encoded_and_plain_resources() {
        let observed = br#"{"exit":"true","resources":"[{\"resId\":\"10003\",\"bundleName\":\"HD\",\"installDirPath\":\"E:\\\\Wuthering Waves\\\\Wuthering Waves Game\"}]"}"#;
        assert_eq!(
            parse_resources(observed).unwrap(),
            vec![Resource {
                res_id: "10003".into(),
                install_dir_path: r"E:\Wuthering Waves\Wuthering Waves Game".into(),
            }]
        );
        let plain = br#"{"resources":[{"resId":10012,"installDirPath":"D:\\PGR"}]}"#;
        assert_eq!(parse_resources(plain).unwrap()[0].res_id, "10012");
        assert!(parse_resources(br#"{"speedLimit":"0"}"#).unwrap().is_empty());
        assert!(parse_resources(br#"{"resources":""}"#).unwrap().is_empty());
    }

    #[test]
    fn picks_newest_versioned_catalog() {
        let dir = tempfile::tempdir().unwrap();
        for (version, id) in [("3.1.0.1", "OLD"), ("3.10.0.0", "NEW"), ("3.2.0.2", "MID")] {
            let assets = dir.path().join(version).join("Assets");
            fs::create_dir_all(&assets).unwrap();
            fs::write(
                assets.join("KRApp.conf"),
                encode(&format!(r#"{{"games":[{{"gameId":"{id}"}}]}}"#)),
            )
            .unwrap();
        }
        fs::create_dir_all(dir.path().join("kr_game_cache")).unwrap();
        assert_eq!(catalog(dir.path()).unwrap()[0].game_id, "NEW");
        assert!(resources(dir.path()).unwrap().is_empty());
    }
}
