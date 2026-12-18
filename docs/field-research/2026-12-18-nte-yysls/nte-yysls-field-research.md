# 异环、燕云十六声 · Windows 真机只读调研

**采集日期为 2026-12-18，时间均为本机 UTC+08:00。** 本报告只描述这台机器的记录。用户说明两款游戏均已安装，未提供界面状态。以下「实测」涵盖文件、注册表、系统清单与日志原文，「推测」仅说明可能含义，「未验证」表示证据不足。历史事件按其自身时间标注。

| 关键问题 | 异环 | 燕云十六声 |
|---|---|---|
| 实测 · 游戏目录 | `E:\Neverness To Everness\Client\WindowsNoEditor`，见 A1、A2 | `E:\yysls_medium`，与 C 盘启动器分离，见 B1 |
| 实测 · 离线标识 | `GameID=1289`、`OneAppId=1289`、`appId="1289"`，见 A2 | `project=h72` 和两份 `dump.config` 首行，见 B2 |
| 实测 · 现场变化 | 本地资源 `1.5.14 → 1.6.7`，下载 100% 后约 156 秒才记录更新结束，见 A3、A4 | 五个分包新增，最后 `jiangnan` 有取消记录且仍在下载列表，见 B3、B4 |
| 实测 · 进程证据 | 历史记录有 `HTGame.exe`，现场有启动器进程 `NTEGame.exe`，见 A5 | 有两个 `yysls.exe` 文件，现场未取到其运行记录，见 B5 |
| 未验证 | GM 标识、当前构建运行树、UI 暂停与残留 | GM 标识、实际启动分支、取消原因与 UI 暂停 |

## 1. 环境与取样边界

- **实测**　从 16:24:39 至 17:01:48。`Win32_ComputerSystem` 记录 Micro-Star International Co., Ltd. / MS-7D42 / x64。`Win32_OperatingSystem` 与 `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion` 给出 Windows 11 专业版 26H2、10.0.26300.10251。PowerShell 7.6.9，固定盘 C、D、E。见两份 JSON 的 `environment`、`dates` 和 `final_check`。
- **实测**　异环入口 EXE 文件版本 `1.0.0.1`，静态启动器配置为 `1.0.7.1102`。燕云入口 EXE 文件版本 `1.9.71`。两款卸载项的 `DisplayVersion` 都为 `1.0.0`。路径、大小、摘要和版本来源见 A1、B1 及 `launcher_executables`。
- **实测**　检查了 HKLM、HKCU 下 `Software\Microsoft\Windows\CurrentVersion\Uninstall`、`Software\Classes` 的 32 位和 64 位视图。按 HKLM 64、HKLM 32、HKCU 64、HKCU 32 的顺序，各见 75、72、6、6 个卸载子键及 122、122、99、99 个 URL 协议。两个用户视图可能读到同一登记，数量不可相加。此次检索未找到指向两款启动器的协议，也未找到各自独立于下述登记的第二条游戏卸载项。厂商名命中的 `uu`、`uu-agent` 对应其他程序，已排除。检索范围、完整相关值和类型见 `registry`。
- **实测**　访问限于已有文件、注册表、快捷方式、Windows 进程清单和历史事件。活跃日志与写入中的配置取临时副本，其他无写入占用的文件仅以共享读方式打开。采集期间现场已有程序自行写入，分批快照不保证同一瞬间。未操作启动器，未启动、连接或退出游戏，未触发下载、暂停、更新、修复、校验或卸载。未联网查询、抓包或解密，未改动原件和注册表，未开发识别代码。
- **未验证**　没有独立的 UI 空闲、用户按下暂停、卸载残留、完整运行链、跨机器重装或跨区服样本。字段 `null` 代表未证实，空进程数组只表示没有可归属的现场记录。日志中的远端版本只代表当时已有记录。

## 2. 异环

### A1　启动器定位与版本

**实测**　`HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\YH` 的 `DisplayName=异环`、`Publisher=Perfect World`、`InstallLocation=E:\Neverness To Everness\`。以下用 `R` 表示这个根目录，`L` 表示 `R\NTELauncher`，`G` 表示 `R\Client\WindowsNoEditor`。缩写只用于阅读，证据文件中保存完整脱敏路径。

| 实测来源 | 片段与核对 |
|---|---|
| 上述卸载项 `DisplayIcon`、`C:\ProgramData\Microsoft\Windows\Start Menu\Programs\异环\启动异环.lnk` | 均指向 `R\NTELauncher.exe` |
| `C:\Users\<user>\Desktop\异环.lnk` | 目标 `L\NTELauncher.exe`，工作目录为 `R`，参数为空 |
| 两份入口的文件属性及 SHA-256 | 各 557,664 字节、文件版本 `1.0.0.1`，摘要相同，前 16 位 `cea74cce2a63e2dd` |
| `L\Config\Config.ini` 第 41 行、`L\UserData\Config\Config.ini` 更新后第 15 行 | `Version=1.0.7.1102`、`LastVer=1.0.7.1102` |
| `L\lupdatetemp\NewVer.txt` 第 2 行 | `Version=1.0.7.1216`。**未验证** 该值是否已安装，静态配置及入口文件的版本另见上行 |

### A2　游戏列表、路径与 Game.id 候选

- **实测**　`L\ResFilesM\` 与 `L\UserData\Config\game\zh_cn\` 的一级目录均只见 `1289`。`L\Config\Config.ini` 第 9、11、12、13 行分别为 `GameID=1289`、`OneAppId=1289`、`PackageName=com.hottagames.yh`、`channelAppId=10392`。用户配置 `L\UserData\Config\Config.ini` 第 8–10 行为 `OneAppId=1289`、`PackageName=10518`、`channelAppId=10518`。两个同名渠道字段有差异。
- **实测**　`L\Config\Config.ini` 第 60–63 行有 `configPath=/ResFilesM/1289/PatcherConfig/`、`dataPath=/UserData`、`patcher=Patcher/PatcherSDK`、`ResRoot=/../Client`。按本机目录关系，游戏内容在 `R\Client`。`L\ResFilesM\1289\PatcherConfig\PatcherPath.json` 给出 `ResRoot="../.."` 以及 `Client/WindowsNoEditor/HT/Content/` 下的 `Paks`、`PatchPaks`、`TagPatchPaks` 三个检查目录。[查看原样路径配置](fixtures/nte/NTELauncher/ResFilesM/1289/PatcherConfig/PatcherPath.json)。
- **实测**　`L\UserData\Log\Patcher\log\PC_150.log`（下称「异环补丁日志」）第 9399 行有 `resPath: E:/Neverness To Everness`，第 5528、15283 行有 `E:/Neverness To Everness/Client/WindowsNoEditor/HT/Binaries/Win64/HTGame.exe`。`G\HT\Binaries\Win64\GameLauncher.config` 唯一一行是 `E:/Neverness To Everness/NTELauncher/WPGameClientSDK_64.dll`，目标存在。[查看回指文件](fixtures/nte/Client/WindowsNoEditor/HT/Binaries/Win64/GameLauncher.config)。
- **实测**　`L\ResFilesM\1289\PatcherConfig\PatcherConfig.json` 和 `G\PatcherConfig\Patch_Windows.json` 均有 `"appId":"1289"`、`"branchName":"PC_150"`。更新前后四次所取内容摘要均以 `5512f299ed83152f` 开头且完整值一致。新版本 XML 已转到 `PC_160_FHD`。因此这里的 `branchName` 没有跟随本次资源版本切换。
- **实测**　静态 INI 第 27 行声明 `platformGameVersionFile=/WindowsNoEditor/version.txt`，更新前后均未见 `G\version.txt`。`L\UserData\Config\Config.ini` 的 `dataPath=C:\Users\<user>\AppData\Local\HT\Saved` 对应本机日志和设置目录。
- **推测**　`1289` 是本机多个来源一致的游戏标识候选。**未验证** 它与 GM 的 `platformGameId` 逐字相同，也没有证据把 `YH`、包名、渠道号或资源分支视作等价标识。未找到覆盖多个游戏的独立总表，无法确认移动后路径的写回规则。

### A3　版本与磁盘文件对照

**实测**　`L\UserData\Patcher\PatcherSDK\config.xml` 第 3–11 行含 `LocalBranch`、`ResVersion`、`Tag=baseTag`、`ResCount`、`ResSize` 和额外的 `Tag="pakchunk101"`。对 `G` 的两次递归清单按相同规则汇总，原始逐项元数据见 [异环证据](nte-evidence.json) 的 `disk_checks.before_after`。

| 实测时点 | XML 分支 / 版本 | XML 基础文件数 / 字节 | 目录基础文件数 / 字节 | 额外分组数 / 字节 |
|---|---|---:|---:|---:|
| 16:46:39，本轮下载已开始，原资源仍在 | `PC_150 / 1.5.14` | 334 / 84,820,370,047 | 334 / 84,820,370,047 | 8 / 1,989,634,531 |
| 16:56:18，更新结束后 | `PC_160_FHD / 1.6.7` | 335 / 56,506,655,790 | 335 / 56,506,655,790 | 8 / 1,989,634,531 |

**实测**　两次分别有 346、347 个文件。把 `HT\Content\TagPatchPaks` 的 8 项单列，再排除 `PxCrashSDK` 的两份日志、59 字节 `GameLauncher.config` 与 475 字节 `Patch_Windows.json`，所得计数及字节数均吻合。额外分组与 XML 的 `pakchunk101` 也分别一致。含脱敏路径的 7 条只参与各自汇总。路径可见的条目中，284 个同名同大小、55 个同名但大小改变，后一次新增 `HT\Content\PatchPaks\resconfig.data`（74,048 字节）。**未验证** 该分组对其他版本是否成立，也未逐文件核验游戏内容。

### A4　下载、文件处理与更新结束

**实测**　以下为异环补丁日志的行号与摘录。12 月 10 日两行来自历史记录，其余为 12 月 18 日。`states` 保留 12 个现场采样对象，`historical_evidence.patch_log` 保留更细的事件及日志副本摘要。

| 时间 | 行号 | 实测片段 |
|---|---:|---|
| 12-10 13:22:22 → 18:07:03 | 267、9268 | `LocalVersion=0 / RemoteVersion=1.5.14` → 两边均为 `1.5.14` |
| 16:20:14、16:45:59 | 10331、12280 | `LocalBranch=PC_150 / LocalVersion=1.5.14`，`RemoteBranch=PC_160_FHD / RemoteVersion=1.6.7` |
| 16:46:00–16:46:01 | 12454、12783 | `totalsize = 43540219841`，随后 `43540219841 progress 0% 8778421 8785105` |
| 16:47:46、16:49:49、16:53:03 | 13489、14133、15143 | `DownloadCallback` 依次为 `23%`、`51%`、`95%` |
| 16:53:25.563 | 15215 | `43540219841 progress 100% 99531131 99531131` |
| 16:53:26–16:53:27 | 15268、15269、15283 | `onFixResourceFileStartWrapper` 出现 `HTGame.exe` 与 `progress 0%`，随后日志记录文件落地。现场 EXE 已由 282,329,696 变为 293,757,536 字节，XML 仍是 `1.5.14` |
| 16:55:02–16:55:29 | 15800、快照 11 | 文件处理回调到 `progress 50%`，随后采样时已到 `61%`，XML 仍为旧版 |
| 16:56:01.129–16:56:01.439 | 16129、16148、16150、16151 | XML 的 mtime 为 `16:56:01.1299870`。文件处理到 `100%`，`onFinish` 原文为 `Update finsihed with err = 0`，`GetLocalResversion` 返回 `1.6.7` |
| 16:56:02、17:00:07 | 16358、16519 | `"Local":"1.6.7","Remote":"1.6.7"`，复查 XML 摘要保持一致 |

- **实测**　下载回调 0% 到 100% 共 101 条。第 15215 行到第 16150 行间隔 155.876 秒。`L\UserData\Config\Config.ini` 在资源切换前、后都能读到 `[Game] Version_=1.6.7` 和 `[UPDATER] NeedUpdate=1`。`config.xml` 第 6 行的 `UpdateResVersion` 在两端都为 `0.0`。上述值无法独立区分这两个实测状态。
- **实测**　第 16358 行的 `RemoteAllSize=85696085448`、`RemoteBaseSize=56506655789` 与本次 `totalsize=43540219841` 口径有别，后者也不同于磁盘基础文件总长。`RemoteBaseSize` 比新版 XML 的 `ResSize` 少 1 字节。第 15143 行 95% 时的末两列为 `104169472 104176156`，第 15215 行两列都下降。23% 时 `PatcherSDK\tmp` 下 6 个 `.cb` 的逻辑长度已合计 41,642,814,872 字节，95% 时仅余 1 个，长度 14,829,502,163 字节。
- **推测**　临时文件可能存在预分配或分段清理。**未验证** 两列的精确定义、整包 `total_bytes`、累计 `received_bytes`、状态码枚举、暂停与断点恢复。不能将下载 100% 当成安装结束，也不能把历史远端值当作此刻的在线结果。

### A5　进程名

**实测**　`Win32_Process` 在 16:41:43 记录 `NTEGame.exe (33004) → NTEBrowser.exe (33288) → NTEWebBooster.exe (32828、27064、33400、32364)`。更早采样时 33004 的父 PID 17228 已不在场。现场可执行路径、命令行不可见。`L\NTEGame.exe` 文件描述为「异环启动器」，`L\Config\Config.ini` 第 48–49 行是 `LaunchFilePath=NTEGame.exe` 和 `LaunchCmdLine=/launcher`。这是配置片段，未作为现场命令行回填。

**实测（历史）**　Windows `Application` 日志中 `Windows Error Reporting` 事件 1001、记录 2869、12 月 10 日 16:01:36 有 `HTGame.exe`。`G\PxCrashSDK\<redacted>\logs\2026-12-10#CrashReporter.log` 第 9、48、87 行有 `appname: HTGame.exe, appver: 1.0.0.94028`。对应磁盘文件为 `G\HT\Binaries\Win64\HTGame.exe`。

**推测**　`HTGame.exe` 是游戏本体进程候选。**未验证** 1.6.7 实际游玩进程树、父进程及启动参数。现场的 `NTEGame.exe` 自身不能证明用户正在游玩。

## 3. 燕云十六声

### B1　启动器定位与跨盘游戏路径

**实测**　`HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\yysls_launcher_uninstall` 在两个用户视图均可见，值相同。`DisplayName=燕云十六声`、`Publisher=Netease`、`DisplayVersion=1.0.0`、`DisplayIcon=C:\Program Files\yysls\Win32\deploy\launcher.exe`，没有 `InstallLocation` 字段。`HKCU\Software\Netease\yysls` 的 `installpath=C:\Program Files\yysls`。当前用户桌面、开始菜单和启动器根目录的三个快捷方式都指向该 `launcher.exe`，文件版本为 `1.9.71`。

**实测**　`C:\Program Files\yysls\Win32\deploy\setting.ini` 第 6、7 行给出 `InstallPath=E:/yysls_medium`、`PackageLevel=1`。记 `Y=E:\yysls_medium`、`D=Y\LocalData`、`B=D\Patch\BinPatch`。`Y` 下有 `Resources.mpk`、`Resources.mpkinfo` 和 `LocalData`。`Y\Resources.mpkinfo` 与 `Win32\deploy\Resources.mpkinfo` 均为 14,444 字节、SHA-256 相同。补丁日志 1 第 21 行为 `PatchPatcher:open_db init_open=false E:/yysls_medium/LocalData/Patch/Patch.mpkdb`。启动器的注册表目录和实际游戏根位于两块不同的盘。

**未验证**　仅见当前 `InstallPath` 指向的一份游戏安装，未证实存在多游戏目录表、路径移动后的更新方式或 `PackageLevel=1` 在其他版本的含义。`D\patch_conf.json` 中的列表是分包上下文，未据此枚举多款游戏。

### B2　标识、版本和二进制清单

**实测**　下文日志 1、2 均位于 `D\patch_log\patch_log_<redacted>.txt`，按创建时间先后区分，分别为 `16:19:23.701` 和 `16:19:25.766`。完整文件摘要与摘录见 [燕云证据](yysls-evidence.json) 的 `historical_evidence.patch_logs`。

| 实测来源 | 片段及范围 |
|---|---|
| 日志 1 第 7 行、日志 2 第 1 行，`B\Engine\Binaries\Win64r\dump.config` 和 `Win64rh\dump.config` 第 1 行 | 两份日志均有 `"project":"h72"`、`"type":"PatchDownload"`，两份配置首行均为 `h72` |
| `D\package_info.txt` 和日志 1 第 10 行 | `"publish_type":"formal","branch":"publish"`、`publish.win64.o.formal.usual.20261218025015.44.21` |
| `D\Patch\patching_version.txt`、`D\patch_conf.json` 的 `patch_update_start_version`、日志 2 第 944 行 | 三处均见 `20261218025015`，日志原文含 `patchmd5=20261218025015`。六份队列样本中此值相同 |
| `B\version.ini` 第 65 行 | `Engine\Binaries\Win64r\yysls.exe <redacted> 61805048`，同目录 `Built.version` 为 `2026-12-12/r67283` |
| `B\version.ini` 第 278 行 | `Engine\Binaries\Win64rh\yysls.exe <redacted> 62771704`，同目录 `Built.version` 为 `2026-12-13/r67308` |
| `B\Engine\Config\Built.version` | `2026-05-13/r57851`，与两个程序目录中的值不同 |

**实测**　16:35:04 将 `B\version.ini` 的 491 条非空记录逐条按 `B` 下的相对路径和末列大小核对，491 条均存在且长度相等，共 2,405,642,430 字节。`Win64r`、`Win64rh` 各 213 条，`Fashao` 7 条，其余 58 条。复查清单摘要未变。核对没有读取大型游戏程序或资源包的内容。**未验证** 该二进制清单之外的全部资源完整性和可启动性。

**推测**　`h72` 与 `yysls` 分别有项目字段、键名和程序名依据，均可保留为离线标识候选。**未验证** 哪个等于 GM 的 `platformGameId`，以及跨渠道、安装路径和机器的一致性。

### B3　分包队列和实际文件

**实测**　`D\patch_conf.json` 取得 6 份 SHA-256 不同的内容。采样时间为批次时间，mtime 来自源文件。下表按出现次序列出 `pkg_name_list` 的新增项，最后一列为日志 2 中 `StageLauncherDownload:pkg_download_finished` 的行号。点击编号可查看对应原样快照。

| 编号 | 采样时间 | mtime | 已登记列表变化 | downloading_list | waiting_list 数 | 完成行 |
|---|---|---|---|---|---:|---:|
| [01](fixtures/yysls/queue/01-patch_conf.json) | 16:26:12 | 16:20:27.682 | pkg、cutscene | waiguan、kaifeng | 7 | 初始样本 |
| [02](fixtures/yysls/queue/02-patch_conf.json) | 16:33:09 | 16:29:25.878 | +waiguan（共 3） | kaifeng、hexi | 6 | 1141 |
| [03](fixtures/yysls/queue/03-patch_conf.json) | 16:38:25 | 16:35:59.092 | +kaifeng（共 4） | hexi、bjs | 5 | 1163 |
| [04](fixtures/yysls/queue/04-patch_conf.json) | 16:40:42 | 16:38:56.494 | +hexi（共 5） | bjs、qingzhou | 4 | 1179 |
| [05](fixtures/yysls/queue/05-patch_conf.json) | 16:43:44 | 16:42:54.535 | +bjs（共 6） | qingzhou、jiangnan | 3 | 1195 |
| [06](fixtures/yysls/queue/06-patch_conf.json) | 16:45:07 | 16:44:11.496 | +qingzhou（共 7） | jiangnan | 3 | 1210 |

- **实测**　五次新增后分别紧跟 `update_local_patchlist`，见日志 2 第 1142、1164、1180、1196、1211 行。最后一例为 `sub_patchlist_mid_qingzhou.txt -> patchlist_mid_qingzhou.txt`。末次现场 `D\Patch\patchlist_mid_*.txt` 共 7 份，名称与 `pkg_name_list` 的 7 项一致。`sub_patchlist_mid_jiangnan.txt` 已存在，未见对应的 `patchlist_mid_jiangnan.txt`。`waiting_list` 末次为 `["pvp","pve","wyc"]`。
- **实测**　六份样本的 `patch_level` 和 `pkg_patch_level` 都是 `mid`。将 `update_time` 按 Unix 秒换算后，与各自文件 mtime 比对到毫秒，差值绝对值均不超过 1 毫秒。三次成对采样中，`patch_conf.json.bak` 与主文件的 SHA-256 均相同。**未验证** 其他版本或中断写入期间备份的语义。
- **实测**　`D\launcher_install.tag`、`D\launcher_start.tag`、`D\Patch\winpatch.lock`、`D\Patch\repair` 在有分包活动时同时存在，均为 0 字节。`D\Patch\Patch.mpkdb` 的临时副本具有 SQLite 标准文件头，`info0`、`info1`、`pak` 的列名为 `v0` 等，`meta` 的 `key/val` 为 BLOB。只读查看主库副本的表结构及计数，未合并 WAL，未解释二进制内容。详见 `disk_checks.database`。
- **推测**　`pkg_name_list` 可反映分包登记变化，`downloading_list` 和 `waiting_list` 可反映排队情况。仅见标记文件、清单或队列，无法确认游戏已全部下载或正在传输。

### B4　进度、取消与空间检查

**实测**　日志 2 第 1098–1119 行中，有 10 条 `StageDownload:tick_fetch downloading` 含 `pct` 与 `out/in`。10 条的商四舍五入保留两位均等于 `pct`。第 1098 行为 `0/2910586113`、`pct=0.00`，第 1119 行为 `2632388263/2910586113`、`pct=0.90`。`D\Patch\fenbao_sizes.tag` 中 `pkg` 数值为 `101637153917.6`，包含小数。**未验证** 这些字段能否代表全局总字节和已收字节。

**实测**　日志 2 末尾保留以下连续记录，时间来自日志原文或文件元数据。第 1217 行为快照最后一个非空行。

| 行号 | 日志片段 |
|---|---|
| 1212、1214 | `prepare_swap_done pkg=jiangnan #download_list=1164`，`prepare_optimize_done pkg=jiangnan #task=1211` |
| 1215 | `OrbitDownloader:start_download:1797583451.5727` |
| 1216 | `StageLauncherDownload:_check_fenbao_space needed=10660874.853516KB available=8296376KB` |
| 1217 | `OrbitDownloader:cancel_download` |

**实测**　第 1216 行的可用数值低于所需数值，下一行是取消。16:44:11 形成的队列仍含 `jiangnan`。17:01:16 复查时队列和日志 2 的摘要均未变化。更早的第 1126–1128 行也出现过空间检查、取消和再检查，此后仍有其他分包完成。16:57:53 独立查询 `Win32_LogicalDisk` 得 E 盘可用 196,963,348,480 字节，时间与日志检查相隔十余分钟，启动器的可用空间计算口径未知。

**推测**　日志末尾的取消可能与当次空间检查有关。**未验证** 触发方、取消原因、当时的 UI 状态或是否人为暂停。不能据此断言 E 盘当前空间不足，也不能凭 `downloading_list` 非空断言正在下载。

### B5　进程名

**实测**　`B\Engine\Binaries\Win64r\yysls.exe` 与 `B\Engine\Binaries\Win64rh\yysls.exe` 均在盘。`Win32_Process` 采样见通用名称 `launcher.exe`，PID 7772、父 PID 12484，未取得可执行路径和命令行，未将其归属燕云。没有拿到 `yysls.exe` 的现场进程树。

**推测**　`yysls.exe` 是游戏进程名候选。**未验证** 实际使用哪个目录、是否存在其他包装层或游戏子进程、真实参数与父子关系。

## 4. 识别规则与剩余问题

### 已实测可用

下表每项仅限本机已观察到的结果，不作接口或方案决策。

| 分类 | 本机可核对的规则 | 证据 |
|---|---|---|
| 实测 · 异环位置 | 32 位 `YH` 卸载记录找到入口和根目录，`ResRoot`、补丁日志和 `GameLauncher.config` 可交叉定位游戏 | A1、A2 |
| 实测 · 异环标识与版本 | `1289` 能从静态配置及两处 JSON 读到。`config.xml` 中 `LocalBranch` 和 `ResVersion` 在本次更新后切换，计数与长度两次吻合 | A2、A3 |
| 实测 · 异环更新记录 | 可分别提取下载总量字段、下载百分比、文件处理回调和 `onFinish` 结果，避免把下载完成提前当成安装结束 | A4 |
| 实测 · 燕云位置 | HKCU 卸载项及快捷方式找到启动器，`setting.ini` 第 6 行给出实际跨盘路径 | B1 |
| 实测 · 燕云标识与文件 | `h72` 有两处配置和两份日志印证，`version.ini` 能逐条核对本机二进制文件的路径和大小 | B2 |
| 实测 · 燕云分包 | `patch_conf.json` 的新增项可与完成日志、主清单名交叉核对。队列保留取消项的反例已记录 | B3、B4 |

### 仍不确定

- **推测**　异环 `1289`、燕云 `h72` 或 `yysls` 是 ID 候选。异环 `HTGame.exe` 的依据包括历史运行事件，燕云 `yysls.exe` 的依据主要是磁盘与清单。证据强度不同，详见 A2、A5、B2、B5。
- **推测**　现有资源与下载任务可同时存在。日志里的更新、取消或历史版本差异都需要保留时间信息，不能直接给出现在的 UI 状态。详见 A3、A4、B3、B4。

### 仍未解决的问题

1. **未验证**　两个游戏与 GM 的精确 ID 映射、重装或换路径后的稳定性、跨地区及不同渠道的差异。
2. **未验证**　两款当前构建真实游玩时的完整进程树和脱敏命令行，燕云 `Win64r` 与 `Win64rh` 的选择条件。
3. **未验证**　空闲可玩、用户主动暂停、任务被取消、仅有残留、待更新的通用离线判据。异环更新日志能说明该次变化，燕云的取消记录未给出操作者。
4. **未验证**　整包 `total_bytes` 与精确累计 `received_bytes`，断点重启后的连续性，以及未运行启动器时历史远端版本的时效性。

## 5. 证据索引和复核边界

- [异环结构化证据](nte-evidence.json) 包含 12 个采样对象、两次磁盘清单、下载回调、历史运行证据和最终复查。[燕云结构化证据](yysls-evidence.json) 包含 6 份不同队列、重复采样摘要、491 条清单的路径及大小对照、阶段进度和取消记录。
- **实测**　两份 JSON 的 `states[].registry.ref` 指向各自的 `#/registry`。`key_files` 中 SHA-256 对应当时读取的字节。`process_tree` 记录现场可得部分，`historical_evidence` 另列过往事件。大文件只记路径、时间和大小。`launcher_layout`、`game_directory_inventory` 分别记录启动器配置与游戏根下两级清单。
- **实测**　[原样夹具目录](fixtures/) 含异环 4 份、燕云 4 份静态文件及上表 6 份队列。与各次源字节的 SHA-256 和长度逐份比对。首份队列在摘录阶段被过度遮盖的字段名已按同源样本还原，经源摘要复核。另有[小文本补充包](fixtures/yysls/small-texts.zip)，含 113 份小于 64 KiB 的文本配置、语言 XML 和许可文本。补充包按 UTF-8 导出，链接和邮箱已脱敏，源摘要及导出摘要分别记录。**推测** 两份 `reflex.license.txt` 的字符编码按 Windows-1252 解读。
- **实测**　账号及敏感值用 `<redacted>`，用户目录用 `<user>`。日志只收必要片段，未导出临时副本、账号配置原件、游戏二进制、资源包或数据库。对不透明配置、标识串、非明文小文件只保留元数据或占位，未尝试还原。全程没有写入识别代码或更改 GM。
