# Standalone 通用独立启动器后端设计方案（首批：异环、燕云十六声）

日期：2026-12-18　状态：**已通过**  
证据来源：`C:\Users\wanke\Downloads\nte-yysls-field-research\`（`nte-yysls-field-research.md`、`nte-evidence.json`、`yysls-evidence.json` 及 `fixtures/`）

---

## 1. 背景与目标

新增 `standalone` 通用后端，专门用于识别「一游戏一独立启动器、没有统一多游戏总表、配置格式彼此不通用」的官服 PC 游戏，首批接入：

1. **异环**（完美世界 / Hotta Studio）
2. **燕云十六声**（网易）

### 1.1 与现有平台后端的边界划分

- **独立平台后端**（`steam` / `epicgames` / `xbox` / `wegame` / `hoyoplay` / `kurogames` / `hypergryph`）：一套启动器协议或统一清单框架管理多款游戏。HoYoPlay、KuroGames、Hypergryph **保留独立后端，不合并**。
- **`standalone` 通用后端**：一游戏一独立启动器、各游戏配置结构互不通用。内部按游戏拆独立探针模块，对外统一暴露 `_type = "standalone"`。

### 1.2 能力边界

- **支持**：`games()`（枚举已安装的独立启动器游戏）、`find(id)`（按 ID 精确查找单款游戏）。
- **不支持**：
  - 下载 / 更新 / 暂停状态（`downloading = false`、`needs_update = false`、`total_bytes = None`、`received_bytes = None`）。依据：实测异环下载 100% 后仍有 156 秒文件落地且 `NeedUpdate=1` 更新前后不变；燕云在 `jiangnan` 分包因空间检查取消后 `downloading_list` 仍保留该项。
  - `executable()`：多款独立游戏各有独立启动器，不存在单一公共启动器路径；调用时返回 `ErrorKind::LauncherNotFound`（GUI 能力矩阵中仅开放 `List | Find`）。
  - `launch` / `install` / `uninstall` / `processes` / `close`（与 WeGame / HoYoPlay / KuroGames / Hypergryph 一致）。

---

## 2. Game.id 规范与 GM 侧对齐

### 2.1 GM 现状核实（零改动可对齐）

核查 `xhaptics_game_manager` 现有代码确认：
- `packages/shared/src/enums.ts` 已有 `Platform::STANDALONE`；
- `apps/api/src/modules/xhaptics/catalog-projection.ts` 已将其对外投影为 `'standalone'`；
- `packages/shared/src/platform-bind-rules.ts` 已定义 `STANDALONE` 绑定规则：
  ```ts
  export const STANDALONE_ID_PATTERN = /^[a-z0-9][a-z0-9._-]{0,127}$/i; // 保存时统一转小写
  ```
- 注意该正则**不允许冒号 `:`**，允许小写字母、数字、点 `.`、下划线 `_`、连字符 `-`。

### 2.2 统一命名空间格式

`standalone` 后端下 `Game.id` 统一采用 **小写点分隔 `<vendor>.<game_key>`**：

| 游戏 | `Game._type` | `Game.id` | `Game.name` | ID 实测依据 |
|---|---|---|---|---|
| 异环 | `standalone` | `perfectworld.1289` | `异环` | `Config.ini` 的 `GameID=1289`/`OneAppId=1289`、`ResFilesM\1289`、`PatcherConfig.json` 的 `appId="1289"` |
| 燕云十六声 | `standalone` | `netease.h72` | `燕云十六声` | `dump.config` 首行 `h72`、两份补丁日志 `"project":"h72"` |

**收益**：GM 侧**零代码改动、零数据库迁移**，可直接在后台选择「独立平台（`STANDALONE`）」录入 `perfectworld.1289` 和 `netease.h72`（仅 `idHint` 文案可后续顺手补充，非阻塞项）。

---

## 3. 模块架构与探针设计

### 3.1 目录结构

```text
src/standalone/
├── mod.rs      # 公共 API (games / find / executable)、静态探针注册表 PROBES、单次注册表枚举与结果汇总
├── nte.rs      # 异环探针：注册表定位 + Config.ini/config.xml 解析 + 磁盘校验
└── yysls.rs    # 燕云十六声探针：注册表定位 + setting.ini/patch_conf.json 解析 + 跨盘磁盘校验
```

### 3.2 探针注册与编排（`src/standalone/mod.rs`）

不引入多余的 trait object 或动态注册机制，使用编译期静态描述表保持简单与开闭：

```rust
#[cfg(windows)]
struct Probe {
    id: &'static str,
    detect: fn(&[crate::utils::uninstall::UninstallKey]) -> crate::error::Result<Option<Game>>,
}

#[cfg(windows)]
const PROBES: &[Probe] = &[
    Probe { id: nte::ID, detect: nte::detect },
    Probe { id: yysls::ID, detect: yysls::detect },
];
```

- **`games()`**：
  1. 一次调用 `utils::uninstall::uninstall_keys()` 获取全部 Uninstall 注册表项（非 Windows 平台返回空列表或 `LauncherNotFound`，与其他 Windows-only 后端一致）。
  2. 依次调用 `PROBES` 中每个探针：单个探针读取异常时 `print_error` 记录并跳过，不隐藏其他已安装游戏。
  3. 结果按 `id` 稳定排序返回（即使本机未安装任何独立游戏也返回 `Ok(vec![])`，不把「未装独立游戏」当作扫描错误）。
- **`find(id)`**：
  1. 校验 `id` 格式并先在 `PROBES` 中精确查找对应探针；未注册的 `id` 直接返回 `ErrorKind::GameNotFound`（不触碰注册表和磁盘）。
  2. 仅执行命中的那一个探针，未命中安装返回 `ErrorKind::GameNotFound`。
- **`executable()`**：
  - 直接返回 `Err(Error::new(ErrorKind::LauncherNotFound, "Standalone games do not share a single launcher executable"))`。

---

### 3.3 异环探针（`src/standalone/nte.rs`）

1. **启动器根目录 `R` 定位**：
   - 在传入的 `UninstallKey` 列表中筛选：子键名为 `YH`（不区分大小写），且（`Publisher` 含 `Perfect World` 或 `DisplayName == "异环"` 或 `DisplayIcon` 指向 `NTELauncher.exe`）。
   - 取 `InstallLocation`（若缺则取 `DisplayIcon` 所在目录），要求通过 `utils::uninstall::drive_path` 校验（本地盘符绝对路径，拒绝 UNC）。
   - 确认 `R\NTELauncher\Config\Config.ini` 存在。
2. **配置核验与游戏目录 `G` 定位**：
   - 读取 `R\NTELauncher\Config\Config.ini`（上限 64 KiB）：
     - 核对 `GameID` 或 `OneAppId` 为 `1289`（防止子键名 `YH` 偶发撞名其他软件）；
     - 读取 `ResRoot`（实测为 `/../Client`），基于 `R\NTELauncher` 规范化拼接并检查不越出合理本地盘符路径，再拼接 `WindowsNoEditor` 得到 `G`（实测 `E:\Neverness To Everness\Client\WindowsNoEditor`）。
3. **已安装判据（保守防误报）**：
   - 读取 `R\NTELauncher\UserData\Patcher\PatcherSDK\config.xml`（上限 64 KiB，复用已有 Windows 依赖 `quick-xml`）：
     - 提取 `<ResVersion>` 文本，必须非空、无控制字符、且不为 `"0"` 或 `"0.0"`（实测首次下载前为 `0`，更新完成 `onFinish` 后才提交新版本号）。
   - 检查 `G\HT\Binaries\Win64\HTGame.exe` 存在、为普通文件且 `len > 0`（规范化后须位于 `G` 内，防路径穿越）。
   - 检查 `G\HT\Content\Paks` 为目录。
4. **输出**：
   - `Game { _type: "standalone", id: "perfectworld.1289", name: "异环", path: Some(G), state: GameState { installed: true, .. }, commands: Default::default(), match_identity: None }`。

---

### 3.4 燕云十六声探针（`src/standalone/yysls.rs`）

1. **启动器目录 `L_root` 定位**：
   - 优先从 `UninstallKey` 筛选子键名 `yysls_launcher_uninstall`（不区分大小写，且 `Publisher` 为 `Netease` 或 `DisplayName == "燕云十六声"`）：
     - 从 `DisplayIcon`（`...\Win32\deploy\launcher.exe`）回溯找到包含 `Win32\deploy\setting.ini` 的目录，或从 `UninstallString`（`...\uninstaller.exe`）取父目录。
   - 回退：读取 `HKCU\Software\Netease\yysls` 的 `installpath`（同样要求 `drive_path`）。
   - 多个来源按优先级去重。
2. **跨盘游戏根目录 `Y` 定位**：
   - 读取 `L_root\Win32\deploy\setting.ini`（上限 64 KiB），解析 `InstallPath=`（实测 `E:/yysls_medium`），统一路径分隔符并经 `drive_path` 校验（拒绝 UNC 与相对路径）。
3. **已安装判据（兼容跨盘与分包队列）**：
   - 检查 `Y\LocalData\package_info.txt`（上限 64 KiB）存在且为合法 JSON 对象。
   - 检查 `Y\LocalData\Patch\BinPatch\Engine\Binaries\Win64r\yysls.exe` 或 `Y\LocalData\Patch\BinPatch\Engine\Binaries\Win64rh\yysls.exe` 至少一个存在、为普通文件且 `len > 0`（且位于 `Y` 内）。
   - 检查 `Y\LocalData\Patch\BinPatch\version.ini` 存在且非空。
   - 检查 `Y\LocalData\patch_conf.json`（上限 64 KiB）存在、为合法 JSON 且 `pkg_name_list` 数组包含 `"pkg"`（基础包已落盘）。
   - **明确不要求** `downloading_list` / `waiting_list` 为空（实测分包 `jiangnan` 取消后仍滞留 `downloading_list`，要求为空会造成误漏报）。
4. **输出**：
   - `Game { _type: "standalone", id: "netease.h72", name: "燕云十六声", path: Some(Y), state: GameState { installed: true, .. }, commands: Default::default(), match_identity: None }`。

---

## 4. 跨端与外围接入清单

| 模块 / 文件 | 改动内容 |
|---|---|
| `src/lib.rs`、`src/prelude.rs` | 暴露 `pub mod standalone;`；`GameType` 新增 `Standalone`（字符串 `"standalone"`） |
| `src/standalone/{mod,nte,yysls}.rs` | 新增通用后端与异环、燕云探针及单元测试 |
| `game-scanner-ffi/include/game_scanner.h`、`src/lib.rs` | `parse_launcher` 支持 `"standalone"`；`gs_list`/`gs_find` 分发到 `standalone`；`gs_executable` 返回后端错误 JSON |
| `node/lib/index.d.ts`、`node/src/lib.rs`、`node/src/types/{mod,standalone}.rs` | Node 绑定暴露 `standalone` |
| `gui/src-tauri/src/capability.rs`、`commands.rs`、`gui/src/...` | 能力矩阵：`Standalone` 仅支持 `[List, Find]`（不勾选 `Executable`）；前端下拉新增「独立启动器 / Standalone」 |
| `examples/standalone.rs`、`docs/standalone.md`、`README.md` | 示例、文档与能力矩阵更新 |
| `docs/field-research/2026-12-18-nte-yysls/` | 归档本轮核验版调研报告、证据 JSON 与夹具 |
| **引擎（Audio2VCMEngine）** | **不在本次实现范围**；待本轮验收后统一更新 vendored `game_scanner_ffi.dll` 并将 `kurogames`、`hypergryph`、`standalone` 加入引擎扫描列表 |
| **GM（xhaptics_game_manager）** | **零代码改动、零数据库迁移**；后台直接用已有 `STANDALONE` 绑定 `perfectworld.1289` / `netease.h72` |

---

## 5. 耦合体检

1. **职责边界（单一职责）**：
   - `standalone/mod.rs`：只负责探针调度、公共接口适配、单次注册表读取与结果排序，不了解任何具体游戏的目录或配置文件格式。
   - `standalone/nte.rs`：只负责异环的定位、配置解析与安装校验；异环启动器改版只改这一个文件。
   - `standalone/yysls.rs`：只负责燕云十六声的定位、配置解析与安装校验；网易启动器改版只改这一个文件。
2. **依赖方向（依赖倒置 & 禁止跨层）**：
   - `game-scanner-ffi` / `gui` / `node` → `game_scanner::standalone` → `standalone::{nte, yysls}` → `utils::uninstall` / `prelude` / `error`。
   - 各游戏探针之间**零横向依赖**；`standalone` 不依赖其他启动器模块（不依赖 `wegame` / `hoyoplay` / `kurogames` / `hypergryph`）。
3. **循环依赖检查**：
   - 全程单向依赖，无任何循环依赖。
4. **共用代码归属与防过度设计**：
   - Windows Uninstall 注册表枚举与路径解析直接复用已抽取的 `src/utils/uninstall.rs`；
   - `nte.rs` 的 INI/XML 解析与 `yysls.rs` 的 `setting.ini`/`patch_conf.json` 解析各自仅约 20–30 行，语法细节互不相同，**不抽通用 INI 解析框架**，避免无意义间接层（符合工程规则第 6 条）。
5. **开闭原则验证**：
   - 后续新增第 3 款独立启动器游戏时，只需新建 `src/standalone/<game>.rs` 并在 `PROBES` 表新增 1 行；FFI、Node、GUI、引擎启动器列表与 GM 平台枚举均**零改动**。

---

## 6. 验证与测试计划

1. **单元测试**（`cargo test --workspace`）：
   - **异环**：正常安装（`1.5.14` / `1.6.7`）、`ResVersion=0.0` 或空（拒绝）、缺 `HTGame.exe` 或 0 字节（拒绝）、`GameID` 不匹配（拒绝）、路径穿越 / UNC（拒绝）。
   - **燕云十六声**：正常跨盘安装（配合实测 `06-patch_conf.json`——`downloading_list` 含 `["jiangnan"]` 仍须识别为已安装）、仅 `Win64r` 或仅 `Win64rh` 存在（均可识别）、`pkg_name_list` 缺 `"pkg"`（拒绝）、缺 `package_info.txt` 或非法 JSON（拒绝）、`InstallPath` 为 UNC（拒绝）。
   - **通用编排**：`find("unknown.game")` 不触盘直接返回 `GameNotFound`；单个探针损坏不影响其他游戏返回；`executable()` 返回 `LauncherNotFound`；FFI 与 GUI 能力矩阵测试同步覆盖 `standalone`。
2. **真机验收**：
   - 重新构建 GUI 程序交给用户在样本机运行，选 `Standalone` 确认同时识别出：
     - `perfectworld.1289` 异环 → `E:\Neverness To Everness\Client\WindowsNoEditor`
     - `netease.h72` 燕云十六声 → `E:\yysls_medium`

---

## 7. 待确认拍板项

1. **ID 命名**：采用 `perfectworld.1289`（异环）与 `netease.h72`（燕云十六声），与 GM 现有 `STANDALONE_ID_PATTERN` 零改动兼容，是否确认？
2. **`executable()` 语义**：`standalone` 不支持单一启动器路径，GUI 能力矩阵仅启用 `List | Find`，是否确认？
3. **证据归档**：是否顺手将 `C:\Users\wanke\Downloads\nte-yysls-field-research\` 归档到 `docs/field-research/2026-12-18-nte-yysls/` 随方案一起管理？
