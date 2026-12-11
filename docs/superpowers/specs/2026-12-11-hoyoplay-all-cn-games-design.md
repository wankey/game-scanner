# HoYoPlay 覆盖全部国服游戏 · 方案 v0.2

日期：2026-12-11。状态：国服、国际服均已实现（未提交）。国际服由用户在了解影响后明确要求先实现（第 10 节），本机布局未实测。

## 1. 目标与不变量

让 `hoyoplay::games()/find()` 覆盖米哈游启动器（国服 launcher_id `jGHBHlcOq1`）里的全部游戏，而不是只认 `nap_cn` / `hkrpg_cn`。

不变：

- `Game.id` = 注册表 `HYP\1_1\<biz>` 的 GameBiz，`_type = "hoyoplay"`。这是 GM HOYOPLAY 身份的 `platformGameId`、SpaceStation matchBinding（S5）的匹配键。
- 安装判据不放宽：注册表 GameBiz/GameInstallPath → `config.ini` [General] 非空 `game_version` + `channel=1` + `sub_channel=1` → 指定启动文件非空存在 → 前后两次读取一致 → 再核注册表。
- 下载判据不变：gamedata.dat（MMKV v3/v4）当前记录的 `downloading`，且 biz 和规范化路径都要和注册表一致。
- 扫描时不联网，不扫磁盘找 exe，不靠引擎特征（UnityPlayer.dll 等）。

## 2. 现状与证据

| 来源 | 内容 | 出处 |
| --- | --- | --- |
| `catalog.rs` | 写死 nap_cn / hkrpg_cn（名称、exe） | 代码 |
| `windows.rs::entries()` | `catalog::find` 为 None 的 biz 直接跳过 | 代码 |
| `download.rs::decode()` | 同样只解 catalog 里的键 | 代码 |
| 官方 getGameConfigs + getGames（2026-12-11 重新拉取，retcode 0） | 6 款：hyg_cn PetitPlanet.exe（星布谷地，可下载）、abc_cn NexusAnima.exe（崩坏：因缘精灵，**预约中**，现在还不能下）、nap_cn ZenlessZoneZero.exe、hkrpg_cn StarRail.exe、hk4e_cn YuanShen.exe（原神）、bh3_cn BH3.exe（崩坏3） | 官方接口；与 GM 一致 |
| gamedata.dat 记录（2026-10-29 本机样本） | 每个 biz 一条 JSON，含 `gameInstallStatus.gameExeName`：hk4e_cn=YuanShen.exe、bh3_cn=BH3.exe、hkrpg_cn=StarRail.exe、nap_cn=ZenlessZoneZero.exe；**没有中文名字段**；未安装的游戏也有记录（默认路径） | `docs/hoyoplay-downloading-evidence.json` 等 |
| 本机当前 | 启动器已卸载：`HKCU\Software\miHoYo\HYP` 下无 `1_1`，`%APPDATA%\miHoYo\HYP` 为空，F 盘两个游戏目录都不在 | 2026-12-11 只读检查 |

要点：启动器自己的本地数据里就有 exe 名（离线可得），而且和官方接口一致；但只在 4 个 biz 上见过，hyg_cn / abc_cn 没见过记录。

## 3. 选项

### A. 白名单扩到 6 款（静态快照）

- 做法：catalog.rs 加 hk4e_cn / bh3_cn / hyg_cn / abc_cn，名称取 getGames、exe 取 getGameConfigs，注释写快照日期。
- 优点：改动最小；离线、确定；exe 名和 GM 下发的 `exeFileName` 同源。
- 风险：官方以后上新游戏（或改 exe 名）要发版；在那之前新游戏扫不到（漏报，不是误报）。

### B. 去掉白名单，exe 名全部取 gamedata.dat 的 `gameExeName`

- 做法：注册表出现的 biz 都是候选，exe 名从 gamedata 当前记录读。
- 优点：新游戏自动覆盖，不用发版。
- 风险：
  - 安装判定要依赖 gamedata 的一个**未在 hyg/abc 上见过**的字段；字段改名或 gamedata 被清，已安装游戏全部消失（今天 gamedata 缺失时已安装检测照常工作）。
  - gamedata 没有中文名，`Game.name` 只能填 biz。
  - 把 gamedata 从「只管下载状态」升级成「安装判定的必要输入」，变化面更大。

### C. 推荐：A 为主，B 只兜底未知 biz

- 已知 6 款：名称、exe 都取静态快照（和 GM 同源），不看 gamedata 的 exe 名。gamedata 缺失 / 被清不影响这 6 款。
- 未知 biz（注册表有、快照里没有）：只有当 gamedata 当前记录里 `gameExeName` 存在、且是一个纯文件名（无路径分隔符、无 `..`、以 `.exe` 结尾、长度有限）时才作为候选，`name` 填 biz；其余判据和已知游戏完全相同。没有 exe 名就跳过（和今天一样）。
- 冲突：已知 biz 的本地 exe 名和快照不同时，以快照为准、不报错（理由：GM 下发的 exeFileName 也是快照来源；对不上的情况再按证据修快照）。
- 为什么不联网：scanner 是离线库，引擎每 5 分钟后台扫一次，联网会带来超时、代理、失败语义、隐私（请求带 launcher_id 无妨，但引入网络栈本身就是新依赖）；而本地已有等价数据（快照 + gamedata）。不主张联网。

如果你觉得兜底没必要（未知游戏等发版即可），就选 A，第 5 节相应删掉兜底部分。

## 4. 未在本机验证的 biz 如何不误报

误报的前提是：注册表 `HYP\1_1\<biz>` 存在 + config.ini 已提交非空版本 + channel/sub_channel 都是 1 + 指定 exe 非空存在。这四条同时满足基本就是「启动器认为装好了」，所以主要风险方向是**漏报**（比如崩坏3 的 config.ini 渠道值不是 1/1，就扫不到），不是误报。具体：

- 不为新游戏放宽任何判据，也不加 per-game 特例。
- 下载中的游戏（game_version 为空、exe 不存在）不会算已安装，和绝区零 / 星铁样本一致。
- 未知 biz 兜底只多一个 exe 名来源，其他判据不变；exe 名做纯文件名校验，复用 manifest 里已有的越界检查。
- 文档里把 hk4e_cn / bh3_cn / hyg_cn / abc_cn 标成「按同一判据支持，未实机验证」，不宣称已覆盖。

需要的本机证据（每款至少一次「已安装」，最好再加一次「首次下载中」）：

1. `HKCU\Software\miHoYo\HYP\1_1\<biz>` 的 GameBiz、GameInstallPath。
2. 游戏目录 `config.ini` 的 [General]（game_version、channel、sub_channel）。
3. 指定 exe 是否存在、大小。
4. gamedata.dat 当前记录（脱敏）：gameBiz、installPath、downloading、gameInstallStatus.gameExeName。
5. 实测 `hoyoplay::games()` 输出。

本机启动器已卸载，我这边采不到；如果能在测试机 / 你的机器装原神或崩坏3，我写一个只读采样脚本（同 10-29 证据格式）。abc_cn 现在是预约状态，没法验证。

**待定 Q1**：实现是否等证据（至少原神一款）到了再合入，还是先按同一判据合入、证据后补？我建议先合入（漏报方向安全），文档写明未验证。

## 5. 改动范围（选 C 时）

| 文件 | 改动 |
| --- | --- |
| `src/hoyoplay/catalog.rs` | 6 款快照（biz、中文名、exe），注释改为 2026-12-11 快照及来源 |
| `src/hoyoplay/download.rs` | `Download` 改名 `Record`（它不再只表示下载）：多一个可选字段 `gameInstallStatus.gameExeName`；`decode` 不再用 `catalog::find` 过滤键，改为由调用方传入「要解的 biz 集合」（注册表候选），其余键不解析 |
| `src/hoyoplay/windows.rs` | `entries()` 去掉 `catalog::find` 过滤，只校验 GameBiz 与键名一致、biz 格式合法（与 `find` 的 ID 规则相同）；`downloads()` 接收 biz 集合 |
| `src/hoyoplay/mod.rs` | `scan` 里解析 exe：快照优先，否则用本地 `gameExeName`，都没有就跳过；`name` 快照优先否则 biz；模块文档注释更新 |
| `docs/hoyoplay.md` | 覆盖范围、exe 来源、未验证清单 |
| `docs/hoyoplay-official-sources-research.md` | 补 2026-12-11 复核（abc_cn 为预约状态） |

不动：FFI（`game-scanner-ffi`）、头文件、Node、GUI、`Game` 结构、`find` 的 ID 校验、manifest 判据。

## 6. 对 FFI / 引擎的契约影响

- `gs_list("hoyoplay")` / `gs_find` 的 JSON 字段不变，`id` 仍是 biz；只是多返回记录。
- 未知 biz 的 `name` 会是 biz 本身（例如 `xxx_cn`）——这是新出现的取值形态，调用方都没有用 name 匹配。
- Audio2VCMEngine `InstalledGameDiscovery`：只用 `id/path/installed`，并枚举 `path` 下的 exe，**无需改代码**。新增效果：`hoyoplay:hk4e_cn` 等 platformId 能命中，原神目录下的 exe 进入可执行集合。引擎要用上需要替换 `third_party/game-scanner` 的 DLL（不在本任务范围，需另行安排）。
- GM / SpaceStation：id 规则不变，S5 可以按 biz 直接匹配；scanner 的 exe 名与 GM `platformMeta.exeFileName` 对已知 6 款同源。

## 7. 测试计划

单元测试（全部用 tempdir 构造，**合成样本不算实机证据**，测试名和注释写明）：

1. 快照包含 6 款且 biz 唯一、exe 是纯文件名。
2. hk4e_cn / bh3_cn 按同一判据：已提交 → 返回 installed；下载中 → 不算已安装。
3. 未知 biz + 本地 `gameExeName` → 返回，name=biz；未知 biz 无本地 exe 名 → 不返回（替代现有 `unknown_cn` 用例的后半段）。
4. 本地 exe 名非法（`..\x.exe`、`a/b.exe`、空、非 .exe、超长）→ 不返回、不影响其他游戏。
5. 已知 biz 的本地 exe 名与快照不同 → 用快照。
6. `decode` 只解析传入集合里的键；其他键（包括非 JSON 值）忽略；`gameExeName` 缺失时仍能读下载状态。
7. gamedata 缺失时已知 6 款照常检测。
8. 现有用例全部保留并通过。

命令：`cargo test --workspace`、`cargo clippy --workspace --all-targets`（按 CI test.yml 习惯）。实机：本机没有启动器，只能跑到「启动器不存在」路径；实机验证等第 4 节证据。

## 8. 耦合体检

- **职责边界**：
  - `catalog`：官方快照数据（只因官方上新 / 改名而变）。
  - `download`（MMKV 读取 + 记录结构）：只因 gamedata 格式变而变；不再知道 catalog——之前「解码器按白名单过滤」是把业务规则塞进了格式层，这次去掉。
  - `windows`：注册表 / 文件系统 IO，只产出候选与原始记录。
  - `mod::scan`：唯一的组装点，决定 exe 名来源优先级和返回规则。
  - `manifest`：安装提交判据，不改。
- **依赖方向**：`mod → {catalog, download, manifest, windows}`；`windows → download`（只用于 IO 读取后的解码）。去掉 `download → catalog` 后没有横向依赖，无循环。
- **对外接口**：`games/find/executable` 签名不变；FFI、Node、GUI 不感知。
- **共用代码归属**：biz 格式校验目前在 `find` 里，`entries()` 也要用 → 提成 `mod.rs` 内一个私有函数，两处共用，不新建模块。exe 纯文件名校验放 `manifest`（它已经负责「启动文件路径不得越界」）。
- **取舍**：`Download` 改名 `Record` 是为了让名字和职责一致（现在它还带 exe 名）；不为「exe 名来源」单独抽 trait / 策略对象——只有两个来源、一条优先级，抽象属于过度设计。
- **验收**：无新跨层依赖、无循环、`download` 不再引用 `catalog`。

## 9. 待你拍板

- **Q0**：~~选 C（推荐）还是 A~~ → 用户 2026-12-11 定：**C**。
- **Q1**：是否等实机证据再合入 → 用户「通过」，按建议先合入，文档写明未验证。
- **Q2**：abc_cn 放进快照 → 按建议放。

确认后回复「通过」（可附调整），我再开始实现。

## 10. 国际服（用户 2026-12-11 要求先实现，已实现，未实测）

用户 2026-12-11 问能否一次性支持国际服。官方接口证据见 `docs/hoyoplay-official-sources-research.md`「2026-12-11 复核」：6 款 `*_global` biz，exe 名除原神是 `GenshinImpact.exe` 外与国服相同；`bh3_global` 一个 biz 有 5 个区服配置。

**缺的是本机证据，不是代码量。** 以下都只是社区资料 / 记忆，没有一手样本，按仓库「不猜」原则不能直接写进判据：

| 项目 | 国服（已验证） | 国际服（待核实的推测） |
| --- | --- | --- |
| 注册表根 | HKCU Software/miHoYo/HYP/1_1 | HKCU Software/Cognosphere/HYP/1_0 |
| gamedata.dat | %APPDATA%/miHoYo/HYP/1_1/data | %APPDATA%/Cognosphere/HYP/1_0/data |
| 卸载项 | HYP_1_1_cn | HYP_1_0_global |
| config.ini channel / sub_channel | 1 / 1 | 未知（原神国际服可能是 1 / 0） |
| 同 biz 多区服 | 无 | bh3_global 有 5 个，注册表是否按 biz 一个键未知 |

设计草案（证据到位后再定稿）：

- 把「区域」做成数据而不是分支：`Region { 注册表根, gamedata 目录, 卸载项, 快照, 期望 channel/sub_channel }`，CN / GLOBAL 两个常量；`windows` 逐区域读，`scan` 不变，`catalog` 按区域各一张表。不抽 trait。
- `Game.id` 仍是 biz（`hk4e_global` 等天然不和国服撞）；`_type` 仍是 `hoyoplay`，FFI 不变。
- 待定：`executable()` 现在只返回一个启动器路径，两个都装时返回哪个（建议国服优先，或按 biz 后缀选）；bh3_global 多区服如果注册表能同时有多份，id 要不要带区服。
- GM 侧：HOYOPLAY 绑定现在只拿国服 getGameConfigs 核验，国际服 biz 要 GM 也接 `VYTpXlbWo8`。

需要的证据：一台装了国际服 HoYoPlay 的机器，至少一款已安装（最好原神，exe 名不同）和一款下载中，采集项同第 4 节，外加注册表根下的完整键名列表和卸载项。本机可以装国际服启动器的话，我来写只读采样脚本。

**用户决定（2026-12-11）**：「如果对你影响不大，可以先实现国际服的支持；GM 侧通知对方线程进行分析」。GM 线程 mxioyebbuu1oirbudap 已收到分析请求（候选接国际服 launcher_id、bh3_global 去重与 installationDir、国服/国际服 exe 同名、多条绑定）。

### 10.1 实现记录

- 新证据：[Starward GameRegistry.cs](https://raw.githubusercontent.com/Scighost/Starward/main/src/Starward.Core/GameRegistry.cs) 里的常量 `GamePath_HYP_os = HKCU\SOFTWARE\Cognosphere\HYP\1_0`、`LauncherPath_HYP_os = HKLM\...\Uninstall\HYP_1_0_global`，和国服 `miHoYo\HYP\1_1`、`HYP_1_1_cn` 是对称的两组。值名 GameBiz / GameInstallPath 与 gamedata 路径没有找到出处，按国服对称推测。
- `mod.rs`：新增 `Region { Cn, Global }`（只在 crate 内部，不进 `Game`），`Entry` 带 region；`sub_channels()`：国服 `["1"]`，国际服 `["0","1"]`（社区样本是 0，1 作兜底）。各区域的 gamedata 按本区域 biz 集合分别解码；国际服读取失败只打日志。
- `windows.rs`：`Layout { root, uninstall, data }` 按区域给常量；`entries()` 按区域读取，只有全部区域都不可读才报错；`executable()` 先国服后国际服。
- `catalog.rs`：新增 `GLOBAL_GAMES`（6 款，名称取官方 getGames zh-cn），`find(region, biz)` 只查本区域。
- `manifest.rs`：`installed` / `committed` 接收允许的 sub_channel 列表。
- 合成测试 +3：国际服快照、国际服接受 sub_channel=0 而国服不接受、国服与国际服同款是两条记录。
- 判据风险：如果国际服实际的注册表值名或渠道值和推测不一样，结果只会是扫不到（漏报），不会把没装的报成已装。

### 10.2 耦合体检（国际服增量）

- 区域布局（注册表 / 卸载项 / 数据目录）是 IO 细节，放在 `windows`；区域的业务规则（接受哪些渠道值）放在 `mod.rs` 的 `Region`；官方快照放在 `catalog`。三者各自只因一种原因而变。
- 依赖方向：`catalog`、`windows` 依赖父模块的 `Region` 类型，`mod` 依赖它们的函数，没有平级模块互相依赖，没有循环。
- 没有为区域抽 trait 或策略对象：只有两个区域，差别全在数据，用 `match` 返回常量最直接。
