# Standalone Launchers (Windows)

`game_scanner::standalone` detects Windows PC games that ship with single-game
launchers rather than a shared multi-game platform.

## Supported Games

| Game | `Game._type` | `Game.id` | `Game.name` |
|---|---|---|---|
| Neverness To Everness (异环) | `standalone` | `perfectworld.1289` | `异环` |
| Where Winds Meet (燕云十六声) | `standalone` | `netease.h72` | `燕云十六声` |

`Game.id` uses lowercase dot-separated `<vendor>.<game_key>` to match GM's
`STANDALONE` platform identity constraint (`^[a-z0-9][a-z0-9._-]{0,127}$`).

## Detection Rules

### Neverness To Everness (`perfectworld.1289`)

1. Discover launcher root `R` from Windows Uninstall registry (`YH` with
   `Publisher` containing `Perfect World`, `DisplayName == "异环"`, or
   `DisplayIcon` pointing to `NTELauncher.exe`).
2. Read `R\NTELauncher\Config\Config.ini` (<= 64 KiB): verify `GameID=1289` or
   `OneAppId=1289` and resolve `ResRoot` (default `/../Client`) + `WindowsNoEditor`
   into local drive path `G`.
3. Read `R\NTELauncher\UserData\Patcher\PatcherSDK\config.xml` (<= 64 KiB):
   require non-empty `<ResVersion>` other than `0` / `0.0`.
4. Verify `G\HT\Binaries\Win64\HTGame.exe` is a non-empty file inside `G` and
   `G\HT\Content\Paks` is a directory.

### Where Winds Meet (`netease.h72`)

1. Discover launcher directory from `Uninstall\yysls_launcher_uninstall`
   (fallback `HKCU\Software\Netease\yysls` `installpath`).
2. Read `Win32\deploy\setting.ini` (<= 64 KiB) and extract `InstallPath` as a
   local drive path `Y` (launcher and game may reside on different drives).
3. Verify:
   - `Y\LocalData\package_info.txt` is valid JSON;
   - `Y\LocalData\Patch\BinPatch\version.ini` is non-empty;
   - `Y\LocalData\patch_conf.json` has `"pkg"` in `pkg_name_list` (pending or
     cancelled subpackages in `downloading_list` / `waiting_list` are ignored);
   - `Y\LocalData\Patch\BinPatch\Engine\Binaries\Win64r\yysls.exe` or
     `Win64rh\yysls.exe` is a non-empty file inside `Y`.

## Scope & Limitations

- Only `games()` and `find(id)` are supported.
- `executable()` returns `LauncherNotFound` because standalone games do not
  share a single launcher executable.
- `needs_update`, `downloading`, `total_bytes`, `received_bytes`, and manager
  commands (`install`/`launch`/`uninstall`/`processes`/`close`) are not
  supported.
