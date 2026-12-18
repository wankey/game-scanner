# Hypergryph / 鹰角启动器 (Windows)

Supports installed catalog games under a registered CN Hypergryph launcher.
Use `hypergryph::games()`, `hypergryph::find("6LL0KJuqHBVz33WK")` and
`hypergryph::executable()`. Node exposes the same three methods as
`scanner.hypergryph`; errors throw. C bindings accept `"hypergryph"` in the
existing list/find/executable functions.

## Discovery

The launcher stores its game list in encrypted files (`Cache\Config\Config`,
`eld_Games.db`, the game root `config.ini`), and the registry holds no game
paths, so games are matched against a built-in catalog.

1. **Launchers**: uninstall entries (user/machine, both views) whose
   `DisplayName` is 「鹰角启动器」 or whose `Publisher` contains `Hypergryph`
   (`InstallLocation`, else the `DisplayIcon` parent), plus
   `HKCU\Software\Hypergryph\Launcher\*\install_path`. The directory must
   contain `Launcher.exe`; `executable()` returns the first one.
2. **Games**: each subdirectory of `<launcher>\games` is matched against the
   catalog. The directory name is not used, so a renamed directory still
   matches.
3. **Installed** when all hold:
   - the launch file exists and is non-empty;
   - `<data_dir>\globalgamemanagers` exists (Unity build output);
   - `<data_dir>\app.info` reads `Hypergryph` / `<product>` (BOM and CRLF tolerated);
   - `launcher_tmp` holds no non-empty file (installed games keep an empty
     per-task subdirectory there).

| id (appcode) | Game | Launch file | data_dir | product |
|---|---|---|---|---|
| `6LL0KJuqHBVz33WK` | 明日方舟：终末地 (CN) | `Endfield.exe` | `Endfield_Data` | `Endfield` |

Arknights (`GzD1CpaWgmSq1wew`) and POPUCOM (`Vp2jukCCSUGztqli`) appcodes are
known only from launcher logs; they are enabled once their install layout has
been observed.

## Game mapping

```text
_type = "hypergryph"
id    = game appcode (matches the GM HYPERGRYPH platform identity)
name  = catalog name
path  = game directory under <launcher>\games
state.installed = true; downloading / needs_update = false; byte counts None
commands = None, match_identity = None
```

IDs must match `^[A-Za-z0-9_-]{1,64}$`. Duplicate IDs select one installation
by stable canonical path order.

## Limitations

- Games installed outside `<launcher>\games` (custom paths) are not found.
  Launcher logs (`games.log`, `strGameInstallPath`) record them but are
  rotated/cleared and also list stale copies, so they are not used.
- Copies under an unregistered launcher directory (e.g. an old drive) are
  ignored by design.
- Download, pause and update detection are unsupported. A download/extraction
  that has already written the launch file and Unity data could be reported as
  installed; no in-progress sample has been observed.
- Evidence: launcher 1.6.0, Endfield 1.7.2 (CN). Gryphline (global) is not covered.
- Process names (for consumers): Endfield runs as `Endfield.exe`, created by
  the launcher component `Games.exe`.

Evidence: [field research 2026-12-18](./field-research/2026-12-18-hypergryph-kuro/hypergryph-kuro-field-research.md),
design: [spec](./superpowers/specs/2026-12-18-hypergryph-kurogames-support-design.md).
Run `cargo run --example hypergryph` for a read-only local scan.

Adding `GameType::Hypergryph` requires downstream exhaustive matches to add an arm.
