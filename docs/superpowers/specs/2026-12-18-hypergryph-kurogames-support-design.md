# 鹰角启动器 / 库洛游戏启动器 识别方案

日期：2026-12-18。状态：**已通过并实现**（2026-12-18 用户定「两个平台一起做，包括 GM 侧」；§9 其余各项按推荐执行，见 §10）。

依据：
- [真机调研报告（核验版）](../../field-research/2026-12-18-hypergryph-kuro/hypergryph-kuro-field-research.md) 及其中两份证据 JSON 和夹具。样本机器：库洛单游戏启动器 3.1.0.1，已装鸣潮 HD 3.8.0；鹰角启动器 1.6.0，已装终末地 1.7.2，另有一份 D 盘旧副本（启动器 1.5.0、游戏 1.4.4）。
- 本机样本（只装了启动器）：库洛平台启动器 3.2.0.2，鸣潮下载中约 70 MB；鹰角启动器 1.7.4，未装游戏。

以下规则都是根据实测得出的工程决策，不是厂商承诺的协议。

---

## 1. 范围

| | 库洛（`kurogames`） | 鹰角（`hypergryph`） |
|---|---|---|
| 首版覆盖 | 国服：平台启动器（「库洛游戏」）和单游戏启动器（「鸣潮」） | 国服鹰角启动器 |
| 接口 | `executable()` / `games()` / `find(id)` | 同左 |
| 状态 | 只识别**已安装**，`downloading` / `needs_update` 固定为 false（含义是「不支持检测」，和 WeGame 一样） | 同左 |
| 不做 | 下载进度、待更新、国际服、启动 / 卸载命令 | 同左，另外不解析日志、不破解加密配置 |

只做已安装的理由：两份样本都没有「下载中 / 暂停 / 待更新」的现场对照，而且库洛下载配置文件的位置在 3.1 和 3.2 两个版本之间不一样（见 §3.4）。HoYoPlay 那次的教训是：状态规则必须有现场证据才能定。

---

## 2. 对外接口与 `Game` 映射

和 WeGame 一样：不新增扫描报告类型，`Game` 结构不变。

```text
_type        = "kurogames" | "hypergryph"
id           = 见 §3.2 / §4.2
name         = 游戏名
path         = 游戏安装目录
commands     = 全部 None
state        = { installed: true, downloading: false, needs_update: false, total_bytes: None, received_bytes: None }
match_identity = None
```

- `games()`：没找到游戏时返回空集合，不要求先找到启动器。
- `find(id)`：id 格式非法返回 `InvalidGame`，没找到返回 `GameNotFound`。
- `executable()`：找不到启动器返回 `LauncherNotFound`。
- 非 Windows 平台一律返回 `LauncherNotFound`。

---

## 3. 库洛

### 3.1 找到启动器（已实测两种形态）

依次查 `HKLM` / `HKCU` 下 `Software\Microsoft\Windows\CurrentVersion\Uninstall` 的 32 位和 64 位视图，找键名以 `KRInstall ` 开头的项：

| 形态 | 键名 | 显示名 | 实测机器 |
|---|---|---|---|
| 平台启动器 | `KRInstall KuroGames Launcher` | 库洛游戏 | 本机 3.2.0.2 |
| 单游戏启动器 | `KRInstall Wuthering Waves` | 鸣潮 | 样本机 3.1.0.1 |

启动器目录按以下顺序取，取到第一个就停：
1. `InstallPath` 值（样本机有）；
2. `DisplayIcon` 指向文件所在的目录；
3. `UninstallString` 中 exe 所在的目录。

取到后要求 `<目录>\launcher.exe` 确实存在。

`executable()` 返回第一个有效的 `launcher.exe`。

### 3.2 游戏目录与 Game.id

- **游戏目录表**：在启动器目录下找所有含 `Assets\KRApp.conf` 的版本子目录，取版本号最大的一个。解码方法：base64 解码 → 每个字节异或 `0x63` → UTF-8 JSON。读取 `games[]` 中每一项的这些字段：`gameId`、`resId`、`gameName`、`gameDirName`、`gameExeName`、`keyFileCheckList`。`reservationGames[]`（预约中的游戏）一律忽略。
- **Game.id = `gameId`**，例如 `G152`。证据：
  - 启动器配置、UI 状态、`kr_game_cache\G152\` 目录名、游戏 SDK 的 `KR_ProjectId=G152`，四处一致；
  - GM 方案（`xhaptics_game_manager/docs/hypergryph-kuro-platform-identity.md` §4.3）也已建议用 `gameId`。

  `resId`（`10003`）不用作 id：它是资源和应用编号，平台启动器本身也叫 10003，有歧义。
- **id 格式校验**：`^[A-Za-z0-9_-]{1,64}$`，与 GM 拟定的规则一致。
- **游戏名**：取 `gameName["zh-Hans"]`；没有就取任意一个非空语言；再没有就用 `gameId`。

### 3.3 安装目录

1. 解码 `<启动器目录>\kr_game_cache\kr_game_temp.bin`，取 `resources` 字段。它本身是一个 JSON 字符串，要再解析一次，得到 `[{resId, bundleName, installDirPath}]`。按 `resId` 关联到对应游戏，相同路径去重。
   实测：同一个目录下会有 HD / SD / UHD 三条记录，它们**是同一份安装**，只输出一个 `Game`。
2. 第 1 步取不到时，回退到 `<启动器目录>\<gameDirName>`。

### 3.4 判定「已安装」

只有以下条件**全部**满足才算已安装：

1. 目录存在，并且不是 UNC 网络路径。
2. `keyFileCheckList` 中每一项都是存在且非空的普通文件。
   - 实测：鸣潮 HD 装好后 2/2 存在；本机下载中时 0/2。
3. **配置里的版本号不为空**：`<游戏目录>\launcherDownloadConfig.json`（3.1 的位置）中至少有一个 bundle 的 `version` 非空，且该 bundle 的 `state` 为空。
   - 实测：已安装样本是 `bundles.HD.version="3.8.0"`、`state=""`。
   - 本机 3.2.0.2 正在下载时，这个文件在 `launcherDownload\launcherDownloadConfig.json`，而且没有 `bundles.*.version`。
   - **待审核的取舍**：3.2 版装好后这个文件在哪里还没实测到。有两种做法：
     - **(A，推荐)** 只用第 2 条（关键文件全部存在）判定，第 3 条只用于记日志，不拦截。
     - **(B)** 第 3 条也必须满足，先只支持 3.1 的文件布局，3.2 等实测后再放开。

     A 的风险：下载到一半时关键文件恰好已经出现，会被误报为已安装。但 UE 游戏的主程序通常在最后的安装阶段才写入，所以这个风险可以接受。B 的风险：3.2 版本已安装的游戏全部漏报。
4. 同一个 `gameId` 对应多个有效目录时，按规范化后的路径排序取第一个，其余记日志。

画质（HD / SD / UHD）不放进 `Game`。

---

## 4. 鹰角

### 4.1 找到启动器

- 卸载项：键名是 32 位十六进制字符串；匹配条件是 `Publisher` 包含 `Hypergryph`，或 `DisplayName` 等于「鹰角启动器」。启动器目录取 `InstallLocation`，取不到就用 `DisplayIcon` 所在目录。
- 备用来源：`HKCU\Software\Hypergryph\Launcher\*\install_path`。
- 要求 `<目录>\Launcher.exe` 确实存在，`executable()` 返回它。

### 4.2 游戏目录与 Game.id

**问题**：鹰角没有可以离线读取的「已装游戏列表」。
- `Cache\Config`、游戏根目录的 `config.ini`、`eld_Games.db` 都是不透明的二进制，不破解。
- 注册表里没有游戏路径。
- 只有 `games.log` 记录了路径和 appcode，但日志会轮转、会被清空，而且里面混着旧副本的记录（样本机的 D 盘）。

**做法**：内置一张游戏目录表，扫描**已登记启动器**的 `<启动器目录>\games\*` 子目录：

| 项目名 | appcode（来源：游戏日志） | 目录名 | 启动文件 | `*_Data\app.info` 第二行 | 证据 |
|---|---|---|---|---|---|
| endfield | `6LL0KJuqHBVz33WK` | `Arknights Endfield` | `Endfield.exe` | `Endfield` | 实测已安装 |
| arknights | `GzD1CpaWgmSq1wew` | 待实测 | 待实测 | 待实测 | 只有日志里的 appcode |
| popucom | `Vp2jukCCSUGztqli` | 待实测 | 待实测 | 待实测 | 只有日志里的 appcode |

- **只对实测过的游戏启用识别**：首版表里只启用 endfield，另外两行先作为注释留在表中，补齐实测后再开启。
- **匹配规则**：
  - 子目录里 `<启动文件>` 存在且非空；
  - `<名>_Data\app.info` 第一行是 `Hypergryph`，第二行等于表中的产品名；
  - `<名>_Data\globalgamemanagers` 存在（Unity 构建产物，用来排除只剩启动文件的空壳）。

  目录名只用来加速查找，不作为判定依据。也就是说，用户把目录改名后，只要 `app.info` 能匹配上仍然认。
- **Game.id 二选一（需要你拍板）**：
  - **(A，推荐)** 用 appcode，如 `6LL0KJuqHBVz33WK`。它是启动器接口和日志里使用的官方游戏标识，国服和国际服很可能不同，不会互相冲突。缺点是不好读，而且目前只在日志里见过，靠内置表维护。
  - **(B)** 用项目名，如 `endfield`。好读，桌面快捷方式参数 `--game=endfield` 和图标文件名 `endfield.ico` 里都出现过。缺点是国服和国际服很可能同名，以后要加后缀区分。

  GM 方案 §4.3 暂定的是 AppCode。选 A 两边就对齐了。
- **范围外（会漏报）**：
  - 自定义目录（不在 `<启动器目录>\games\` 下）的游戏；
  - 未登记启动器目录下的副本，比如样本机的 D 盘。D 盘副本被排除，这个结果是对的。

  如果以后要支持自定义目录，可选做法是解析 `games.log` 里每个 appcode 最后一条 `strGameInstallPath`。日志不稳定，所以首版不做，只在文档里说明。

### 4.3 判定「已安装」

满足 §4.2 的匹配规则，目录存在且不是 UNC 路径，并且 `<游戏目录>\launcher_tmp` 里没有非空文件（两份样本里都只有一个空的任务子目录 `launcher_tmp\<32 位十六进制>\`；首版误写成「目录必须为空」，样本机实测漏报后于 2026-12-18 修正）。

**风险**：下载或解压过程中，启动文件可能已经落盘，从而误报为已安装。目前缺少现场对照，文档里要写明。

---

## 5. 模块组织

```text
src/kurogames/
  mod.rs        # 三个接口、候选筛选、去重、生成 Game
  manifest.rs   # KRApp.conf / kr_game_temp.bin 解码与解析，launcherDownloadConfig 解析（纯函数，非 Windows 也能测）
  windows.rs    # KRInstall 卸载项 → 启动器目录（cfg(windows)）
src/hypergryph/
  mod.rs        # 三个接口、扫描 games\*、生成 Game
  catalog.rs    # 内置游戏目录表（项目名 / appcode / 启动文件 / 产品名）
  windows.rs    # 卸载项与 HKCU 备用来源 → 启动器目录（cfg(windows)）
```

**共用代码（待审核的取舍）**：WeGame 和 HoYoPlay 的 `windows.rs` 已经各写了一份 `expand`（展开环境变量）、命令和图标路径解析、32/64 位视图遍历。新加两个平台后会变成四份。
- **建议**：新建 `src/utils/uninstall.rs`，提供「枚举卸载项（键名 + 原始值）+ 展开环境变量 + 从图标 / 命令中取 exe 路径」。新模块直接使用；WeGame 的同名函数原样搬过去，复用它已有的单测。HoYoPlay 这次不动。
- **反对的理由**：这样要改 WeGame 的老代码。
- **我的判断**：同一段逻辑有四份拷贝，本身就违反「高内聚」。这次搬迁是纯重构，没有行为变化，有现成单测兜底，所以值得做。如果你倾向这次不碰老代码，就在新模块里各自实现，代价是重复代码，后续再统一抽取。

---

## 6. 跨层修改（照 WeGame 那张表）

| 位置 | 修改 |
|---|---|
| `src/lib.rs` | 导出 `kurogames`、`hypergryph` |
| `src/prelude.rs` | `GameType::KuroGames` / `Hypergryph`，加上与字符串的双向映射 |
| FFI `src/lib.rs` + 头文件 | `parse_launcher` / `gs_list` / `gs_find` / `gs_executable` 增加分支，ABI 不变 |
| Tauri `commands.rs` / `capability.rs` | 通用分发增加两个平台，能力只开放 List / Find / Executable |
| GUI `types.ts` 及列表 / 详情 | 增加平台和标签，下载 / 更新两项标「不支持检测」 |
| `README.md`、`docs/kurogames.md`、`docs/hypergryph.md` | 写明范围、发现方式、状态含义、已知漏报 |
| `examples/` | `kurogames.rs`、`hypergryph.rs` |

新增 Rust 枚举成员会影响下游代码里的穷尽 `match`，发布说明里要注明。

---

## 7. 测试与验收

**单测**（用调研带回的夹具 + 临时目录，不提交真实游戏文件）：
1. 库洛解码：用合成的 base64+XOR 样本，以及仓库内脱敏后的 `KRApp.conf` 片段（`appKey` 已替换）；`resources` 字段需要二次解析。
2. 库洛三个画质共用同一目录 → 只输出 1 个 Game；关键文件缺一个 → 不输出；`installDirPath` 缺失时回退到 `<启动器目录>\<gameDirName>`。
3. 库洛本机下载中的布局（关键文件 0/2）→ 不输出。
4. 鹰角 `app.info` 匹配 / 不匹配、启动文件为空文件、缺 `globalgamemanagers`、`launcher_tmp` 非空、目录改名后仍能识别。
5. 注册表：两种 `KRInstall` 键名、缺 `InstallPath`、鹰角 HKCU 备用来源。用伪造的条目列表测，不碰真实注册表。

**真机验收**：
- 本机：两个平台都应返回空集合（鸣潮还在下载、鹰角没装游戏）；`executable()` 能找到两个启动器。
- 样本机（需要你再跑一次）：库洛应返回 `G152 鸣潮 E:\Wuthering Waves\Wuthering Waves Game`；鹰角应返回 `6LL0KJuqHBVz33WK`（或 `endfield`）`E:\Hypergryph Launcher\games\Arknights Endfield`；D 盘副本不出现在结果里。
- 可选：本机把鸣潮下完，补上「3.2 版装好后的布局」实测，用来决定 §3.4 选 A 还是 B。

---

## 8. 耦合体检

- **职责边界**：
  - `manifest.rs` / `catalog.rs`：只管数据格式和静态目录表；
  - `windows.rs`：只管定位启动器；
  - `mod.rs`：只管判定规则和生成 `Game`。

  三者会因不同原因修改（厂商文件格式变化 / 注册表布局变化 / 判定规则变化），按单一职责拆开。
- **依赖方向**：`mod.rs` → `manifest|catalog` + `windows`。所有模块只依赖 `prelude`（`Game`）、`error`、`utils`。两个新模块之间互不引用，也不引用 `wegame`、`hoyoplay`。FFI、Tauri、GUI 只经由三个公开接口调用。
- **循环依赖**：没有。`utils/uninstall.rs` 只依赖 `winreg` 和标准库，不反向依赖任何平台模块。
- **共用代码归属**：
  - 卸载项枚举和路径解析归 `utils`（见 §5 的取舍）；
  - 库洛的 XOR 混淆只有库洛在用，留在 `kurogames/manifest.rs`；
  - 鹰角的游戏目录表只有鹰角在用，留在 `hypergryph/catalog.rs`。
- **没有过度设计**：不引入扫描器框架或平台 trait。各平台的三个函数沿用现有的自由函数风格。

---

## 9. 需要你拍板

1. **库洛判定已安装**：§3.4 选 **A**（只看关键文件）还是 **B**（还要求版本号不为空）？或者先把本机鸣潮下完，补上 3.2 的实测再定？
2. **鹰角 Game.id**：选 **A**（appcode）还是 **B**（项目名）？这一项要和 GM 方案同时定。
3. **共用代码**：是否新建 `utils/uninstall.rs` 并把 WeGame 的同类函数搬过去？
4. **鹰角范围**：首版只启用终末地，明日方舟 PC 版和 POPUCOM 等实测后再开，你是否同意？
5. **实现顺序**：两个平台一起做，还是先做库洛（证据更完整）？

---

## 10. 决定与实现记录（2026-12-18）

**决定**（用户只明确了第 5 项和 GM 侧范围，第 1–4 项按推荐执行）：
1. 库洛判定已安装取 **A**：只看关键文件；版本号检查不做。
2. 鹰角 `Game.id` 取 **A**：appcode。
3. 新建 `src/utils/uninstall.rs`，WeGame 改为使用它，HoYoPlay 不动。
4. 鹰角首版只启用终末地。
5. 两个平台一起做；GM 侧派 Alma 线程同步实现（`docs/hypergryph-kuro-platform-identity.md`）。

**实现**：
- `src/utils/uninstall.rs`：
  - 提供卸载项枚举（HKCU/HKLM × 32/64 位视图，部分失败只记日志）、`value`（展开环境变量）、`drive_path`、`local_file`、`command_path`、`icon_path`；
  - WeGame 的四个对应单测随代码一起搬过来，另外新增一个 UNC 路径的单测。
- `src/wegame/windows.rs`：改为调用上述函数，行为不变，WeGame 原有 9 个单测全部通过。
- `src/kurogames/`：
  - `manifest.rs`：base64 + XOR 0x63 解码（不新增依赖）、`KRApp.conf` 和 `kr_game_temp.bin` 解析、取版本号最大的目录；
  - `windows.rs`：从 `KRInstall *` 卸载项定位启动器；
  - `mod.rs`：判定是否已安装、去重、生成 Game。
- `src/hypergryph/`：
  - `catalog.rs`：内置目录表，目前只有终末地；
  - `windows.rs`：从卸载项和 HKCU 的 `install_path` 定位启动器；
  - `mod.rs`：扫描 `games\*` 并判定。
- `GameType::KuroGames` / `Hypergryph`，接入 FFI（含头文件说明）、Tauri commands / capability、GUI 类型与表格（「不支持」列）、Node 绑定与类型声明、README、`docs/kurogames.md`、`docs/hypergryph.md`、两个 examples。

**验证**：
- `cargo test --workspace` 全部通过，其中 lib 67 个（新增 kurogames 10 个、hypergryph 5 个、uninstall 5 个）、FFI 10 个、Tauri 19 个。
- GUI `svelte-check` 0 错误（5 条警告是原有的），`vite build` 通过；Node `cargo check` 通过；没有新增编译警告。
- 本机真机运行 examples：
  - 两个 `executable()` 都返回正确的启动器路径（`E:\KuroGames Launcher\launcher.exe`、`E:\Hypergryph Launcher\Launcher.exe`）；
  - `games()` 都返回空集合。这是正确结果：鸣潮正在下载，关键文件 0/2；鹰角没装游戏。
- 样本机（已装鸣潮和终末地）的真机验收还没做，等用户在样本机上运行：

  ```text
  cargo run --example kurogames
  cargo run --example hypergryph
  ```
- 没做 Linux / macOS 交叉编译。
