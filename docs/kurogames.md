# KuroGames / 库洛游戏 (Windows)

Supports installed games of registered CN KuroGames launchers. Use
`kurogames::games()`, `kurogames::find("G152")` and `kurogames::executable()`.
Node exposes the same three methods as `scanner.kurogames`; errors throw.
C bindings accept `"kurogames"` in the existing list/find/executable functions.

## Discovery

1. **Launchers**: user/machine uninstall entries in both registry views whose
   key name starts with `KRInstall ` — observed `KRInstall KuroGames Launcher`
   (platform launcher 「库洛游戏」) and `KRInstall Wuthering Waves`
   (single-game launcher 「鸣潮」). The launcher directory is `InstallPath`, else
   the `DisplayIcon` parent, else the uninstaller parent, and must contain
   `launcher.exe`. `executable()` returns the first such `launcher.exe`.
2. **Catalog**: `<launcher>\<version>\Assets\KRApp.conf` from the highest
   version directory. The file is base64 text; decoded bytes XOR `0x63` give
   JSON. `games[]` provides `gameId`, `resId`, `gameName`, `gameDirName`,
   `gameExeName` and `keyFileCheckList`; `reservationGames[]` is ignored.
3. **Install directories**: `<launcher>\kr_game_cache\kr_game_temp.bin` (same
   encoding). Its `resources` field is a JSON string of
   `[{resId, bundleName, installDirPath}]`, matched to catalog games by
   `resId`. `<launcher>\<gameDirName>` is always tried as a fallback. Quality
   bundles (UHD/HD/SD) sharing one directory are one installation.
4. **Installed**: every `keyFileCheckList` entry (or `gameExeName` when the list
   is empty) is a non-empty regular file under the directory. Paths escaping the
   directory and UNC directories are rejected.

## Game mapping

```text
_type = "kurogames"
id    = gameId, e.g. "G152" (Wuthering Waves CN), "G148" (Punishing: Gray Raven CN)
name  = gameName["zh-Hans"] > any non-empty name > gameId
path  = install directory as recorded
state.installed = true; downloading / needs_update = false; byte counts None
commands = None, match_identity = None
```

IDs must match `^[A-Za-z0-9_-]{1,64}$` (same rule as the GM `KUROGAMES`
platform identity). Duplicate IDs (e.g. the same game seen by two launchers)
select one installation by stable canonical path order.

## Limitations

- Download, pause and update detection are unsupported; `downloading=false` is
  a compatibility default. A download whose key files already exist would be
  reported as installed; real-machine evidence shows key files absent during an
  early 3.2.0.2 download.
- Installed layout evidence is from launcher 3.1.0.1 only (Wuthering Waves HD
  3.8.0). Launcher 3.2.0.2 was observed only while downloading; there the
  download config lives in `launcherDownload\launcherDownloadConfig.json`
  instead of the game root.
- Global launchers, other channels and Punishing: Gray Raven installs have not
  been observed.
- Process names (for consumers): Wuthering Waves runs as
  `Client-Win64-Shipping.exe`, started by the entry `Wuthering Waves.exe`.

Evidence: [field research 2026-12-18](./field-research/2026-12-18-hypergryph-kuro/hypergryph-kuro-field-research.md),
design: [spec](./superpowers/specs/2026-12-18-hypergryph-kurogames-support-design.md).
Run `cargo run --example kurogames` for a read-only local scan.

Adding `GameType::KuroGames` requires downstream exhaustive matches to add an arm.
