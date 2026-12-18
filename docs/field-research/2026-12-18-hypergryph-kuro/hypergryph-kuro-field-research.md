# 鹰角启动器与库洛启动器的本机只读调研

2026-12-18 · Windows 国服样本 · [库洛结构化证据](kurogames-evidence.json) · [鹰角结构化证据](hypergryph-evidence.json) · [小文件夹具](fixtures/)

**实测｜鸣潮。** 游戏根目录的 `LocalGameResources.json` 列出 924 个不同路径，磁盘上 924 项均存在且大小相符。`kr_game_temp.bin` 中 HD、SD、UHD 共用同一路径，但 SD、UHD 清单各自的 104 个目标均未命中。**同一路径下的三条资源记录不能当作三份安装。**

**实测｜明日方舟：终末地。** D、E 两盘都有 `Endfield.exe` 和内容为 `Hypergryph`、`Endfield` 两行的 `Endfield_Data\app.info`。`games.log` 第 2240–2241、4952–4953 行给出两组路径与版本，游戏 appcode 同为 `6LL0KJuqHBVz33WK`。当前卸载项、协议和桌面快捷方式均指向 E 盘。

**未验证｜当前状态。** 用户报告两款游戏的状态均为「未知」，并确认只采集现状和已有日志。没有观察启动器界面或切换状态，也没有启动、退出、连接游戏。磁盘文件、历史事件与现场状态分开记录。D 盘副本是否仍受管理、两款游戏当前能否直接启动均无现场结论。

## 1. 环境与取证范围

| 项目 | 证据等级 | 本机记录和来源 |
|---|---|---|
| 机器 | 实测 | `Win32_ComputerSystem` 返回 `Micro-Star International Co., Ltd. / MS-7D42 / x64-based PC`，未导出主机名、序列号或设备标识 |
| 系统 | 实测 | `Win32_OperatingSystem` 返回 Windows 11 专业版 64 位、`10.0.26300`。`HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion` 的 `DisplayVersion=26H2`、`UBR=10251` |
| 采集时间 | 实测 | 本机 `Get-Date`，2026-12-18 13:58:15 至 14:10:22，Asia/Shanghai，UTC+08:00。关键文件快照为 14:00:52。JSON 内保留各批时间 |
| 库洛 | 实测 | `E:\Wuthering Waves\launcher.exe` 的文件版本及卸载项均为 `3.1.0.1`，显示名「鸣潮」。游戏目录和 SDK 指向国内 PC 版鸣潮 |
| 鹰角 | 实测 | `E:\Hypergryph Launcher\Launcher.exe` 为 `1.6.0.1604`，另见 `D:\终末地\Hypergryph Launcher\Launcher.exe` 为 `1.5.0.1504`。两处 `games` 下均只有 `Arknights Endfield` |
| 运行现场 | 实测 | 13:58:15 和 14:07:18 两次按进程名查看，均未见匹配项，详见两份 JSON 的 `states[0].process_name_observations` |
| 取证边界 | 实测 | 查找范围包括固定盘 C、D、E 的根目录和常见安装目录、桌面、开始菜单、指定用户数据目录及注册表。文件内容以只读、仅共享读方式打开，遇写入占用须先复制到临时目录。本次读取未发生复制回退。没有执行修复、校验、卸载、更新或网络请求，没有破解加密或改写源文件和注册表 |

**实测｜注册表覆盖。** 枚举 `HKLM`、`HKCU` 的 64 位与 32 位视图。按 handoff 的游戏名和厂商名匹配卸载项键名、显示名、发布者、图标、路径和卸载命令，另查全部字符串字段。协议要求键含 `URL Protocol`，同时核对打开命令和图标。以下数字来自两份 JSON 的 `states[0].registry.views`，共享视图不重复计作安装。

| 视图（实测） | 卸载项总数 | 命中 | URL 协议总数 | 命中 |
|---|---:|---:|---:|---:|
| HKLM 64 位 | 75 | 1 | 122 | 2 |
| HKLM 32 位 | 72 | 2 | 122 | 2 |
| HKCU 64 位 | 6 | 0 | 99 | 0 |
| HKCU 32 位 | 6 | 0 | 99 | 0 |

**实测｜快捷方式复核。** 14:14:51 复核 Windows 公共桌面和当前用户桌面。`%PUBLIC%\Desktop` 有 `鸣潮.lnk`、`鹰角启动器.lnk`、`明日方舟：终末地.lnk`，三项的 SHA-256、目标和参数均与采集记录一致。`%USERPROFILE%\Desktop` 未命中。下文快捷方式来源均为公共桌面。

**实测｜下文路径简写。** 下文文件名和行号均相对于下表指定路径。卸载项的全部值和类型见 `registry.uninstall`，协议见 `registry.protocols`。`games.log` 行号从 1 起，原文只有月日时分秒的地方保留原样。

| 简写 | 路径 |
|---|---|
| U | `HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall` |
| K | `E:\Wuthering Waves` |
| W | `E:\Wuthering Waves\Wuthering Waves Game` |
| H | `E:\Hypergryph Launcher` |
| D | `D:\终末地\Hypergryph Launcher` |
| E 游戏根 | `E:\Hypergryph Launcher\games\Arknights Endfield` |
| D 游戏根 | `D:\终末地\Hypergryph Launcher\games\Arknights Endfield` |
| L | `%USERPROFILE%\AppData\LocalLow\Hypergryph\33a0a6296a20400d503c59ac0fd6341e\logs` |
| S | `%USERPROFILE%\AppData\LocalLow\Hypergryph\Endfield\sdklogs` |

## 2. 库洛与鸣潮

### 2.1 定位、游戏列表与安装路径

- **实测。** `U\KRInstall Wuthering Waves` 的 `DisplayName=鸣潮`，`InstallPath` 和 `LauncherPath` 均为 `E:\Wuthering Waves`，`DisplayIcon=E:\Wuthering Waves\launcher.exe`，没有 `InstallLocation` 字段。`UninstallString` 指向同目录 `uninst.exe`。本机未命中 handoff 另一台电脑的 `KRInstall KuroGames Launcher`。
- **实测。** `HKLM\SOFTWARE\Classes\KuroLauncher.10003\shell\open\command` 的默认值是 `"E:\Wuthering Waves\launcher.exe" "%1"`。`%PUBLIC%\Desktop\鸣潮.lnk` 指向同一 EXE，参数为 `--game Aki`。
- **实测。** 64 位 `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\AntiCheatExpert` 的 `DisplayIcon` 在 `W\Client\Binaries\Win64\AntiCheatExpert\ACE-Setup64.exe`，但 `DisplayName=AntiCheatExpert`、`InstallLocation=C:\Program Files\AntiCheatExpert`。未见另一个把 `W` 登记为游戏根的卸载项。
- **实测。** `K\3.1.0.1\Assets\KRApp.conf` 的 `games` 只有一项，`gameName.zh-Hans=鸣潮`、`serverCode=official`、`gameDirName=Wuthering Waves Game`、`gameExeName=Wuthering Waves.exe`，未见 `reservationGames`。`K\kr_game_cache` 只有 `G152` 一个子目录，内有 `Extend_command_cache.json`、`KRDownloadRecordCache.json` 和 `RHI_cache.json`。根层还包括 `migration_v3.marker`、`kr_cps_pkgid.json`、`webview_config.json` 以及下面两份 bin。
- **实测。** 仅对 `KRApp.conf`、`K\kr_game_cache\kr_game_temp.bin` 和 `K\kr_game_cache\platform_ui_state.bin` 用 handoff 已知格式解码，依次为 Base64、逐字节 XOR `0x63`、UTF-8 JSON。三份完整脱敏对象见 `decoded_files`。`kr_game_temp.bin.resources` 原为 JSON 字符串，二次解析后如下。

| 来源（实测） | resId | bundleName | installDirPath |
|---|---|---|---|
| resources[0] | 10003 | HD | `E:\Wuthering Waves\Wuthering Waves Game` |
| resources[1] | 10003 | UHD | `E:\Wuthering Waves\Wuthering Waves Game` |
| resources[2] | 10003 | SD | `E:\Wuthering Waves\Wuthering Waves Game` |

**实测。** 三条路径均等于磁盘上的 `W`。`platform_ui_state.bin` 有 `activeGameScope={"gameIdentity":"Aki","gameId":"G152","bundleName":"HD"}`，`recentGames.Aki` 也是 HD。`KRApp.conf` 的三种启动参数为 `-krqlv=uhd`、`-krqlv=hd`、`-krqlv=sd`。`resources`、最近使用记录与下节的实际落盘情况不同。

### 2.2 Game.id 候选

| 证据等级 | 本机可读值 | 路径与片段 |
|---|---|---|
| 实测 | `gameId=G152` | `KRApp.conf → games[0].gameId`、`platform_ui_state.bin → activeGameScope.gameId`、`K\kr_game_cache\G152`。游戏侧 `W\Client\Binaries\Win64\ThirdParty\KrPcSdk_Mainland\KRSDKRes\KRSDKConfig.json` 也写有 `KR_ProjectId=G152`、`KR_GameName=鸣潮`、`KR_ChannelName=国内PC` |
| 实测 | `gameIdentity=Aki` | `KRApp.conf → games[0].gameIdentity`、`platform_ui_state.bin → activeGameScope.gameIdentity` 和桌面快捷方式 `--game Aki` |
| 实测 | `resId=10003` | `KRApp.conf → games[0].resId`、三条 `resources[].resId`、游戏根配置 `appId="10003"` 及协议 `KuroLauncher.10003` |
| 实测 | 其他编号 | `KRApp.conf → games[0].pkgId=A1381` 与 SDK 的 `KR_ProductId=A1381` 一致。`K\kr_game_cache\kr_cps_pkgid.json` 则为 `{"pkgid":"A1483"}`。`W\Client\Config\Kuro\KuroPlatformSdkConfig.json` 的 PS5 段另有 `projectId=G153` |

**推测。** 本机 `G152` 有启动器和国内 PC 游戏 SDK 两处同名游戏的交叉证据，`10003` 能连接目录条目与资源路径，`Aki` 还出现在快捷方式。**未验证。** 单机、单渠道样本无法给三者的长期稳定性排序，也没有 GM 的 `platformGameId` 对照值。

### 2.3 落盘内容、版本和状态

**实测。** `KRApp.conf → games[0].keyFileCheckList` 的两项都存在。`W\Wuthering Waves.exe` 为 487,112 字节，`W\Client\Binaries\Win64\Client-Win64-Shipping.exe` 为 166,892,824 字节。文件的本机修改时间见 `disk_checks.objects`。

**实测。** `W\launcherDownload` 仍有 `2987e006`、`common`、`hd`、`sd`、`uhd`。`W\launcherDownload\launcherDownloadConfig.json` 未找到。实际文件位于游戏根 `W\launcherDownloadConfig.json`，完整内容如下。

~~~json
{"appId":"10003","version":"","state":"","bundles":{"HD":{"version":"3.8.0","state":"","resourcePacks":["common","hd"]}}}
~~~

**实测。** `W\launcherDownloadConfig\common.json` 和 `hd.json` 均有 `version="3.8.0"`，未见 `sd.json` 或 `uhd.json`。游戏 SDK 的 `KR_GameVersion` 也是 `3.8.0`。`K\kr_game_cache\G152\KRDownloadRecordCache.json` 中 `Records.HD` 的 `TargetVersion="3.8.0"`、`UsingVersion=""`、`Type="download"`、`CostTime=4307858`。**未验证。** 该耗时字段的单位未知。

**实测。** `packageStatePath` 指向 `W\Client\Saved\LauncherBridge\PackageState.json`。文件完整内容如下，字段包括画质、包类型和时间。

~~~json
{"schemaVersion":1,"tiers":{"HD":{"packageType":"max","updatedAtUtc":"2026-12-10T04:36:30.0320961Z"}}}
~~~

**实测。** 对照 `W\LocalGameResources.json` 与 `W\launcherDownload\<包名>\3.8.0\OriginResource.json` 的 `resource[].dest` 和 `size`，只读取目标路径和文件大小。详见 `content_manifest.comparison`。

| 清单（实测） | 声明项数 | 存在且大小相符 | 缺失 | 声明字节合计 |
|---|---:|---:|---:|---:|
| LocalGameResources | 924 | 924 | 0 | 88,388,070,339 |
| common | 820 | 820 | 0 | 42,602,068,827 |
| hd | 104 | 104 | 0 | 45,786,001,512 |
| sd | 104 | 0 | 104 | 21,286,765,082 |
| uhd | 104 | 0 | 104 | 66,870,965,809 |

**实测。** `common + hd` 与本地清单按路径及大小比较，差异项为 0。HD 清单中有 78 项位于 `Client/Content/HD`，另 26 项位于 `Client/Saved/Resources`。SD、UHD 各自的 `gameResources.json` 仍在，分别与同目录的 `OriginResource.json` 摘要相同。`Client\Content\SD` 和 `Client\Content\UHD` 目录均未找到。

**推测。** 本机鸣潮 HD 3.8.0 的文件已落盘。**未验证。** 未核验资源内容，无法保证游戏可启动。没有实时下载、暂停或待更新样本，空 `state`、缓存中的 `Type=download`、`packageType=max` 和目录存在均缺少独立的状态对照。清单合计是文件体积，当前 `total_bytes`、`received_bytes` 均为 `null`。

### 2.4 进程与其他版本

**实测。** Windows `Application` 日志中 `Windows Error Reporting` 事件 1001、记录 2848（2026-12-10 13:26:34 +08:00）包含 `EventName=RADAR_PRE_LEAK_64`、`P1=Client-Win64-Shipping.exe`。`W\Client\Binaries\Win64\wesight\crashsight_data` 还有同名 EXE 对应的数据库文件名。启动器 `%APPDATA%\KRLauncher\C10003\log` 和客户端 `W\Client\Saved\Logs` 的多份 `App_*.log`、`Client*.log` 未能按普通 UTF-8 日志读取，未解密。

**推测。** `Wuthering Waves.exe` 是配置指定入口，`Client-Win64-Shipping.exe` 是游戏主进程候选。**未验证。** 事件只给出进程名，未取得当时的绝对路径、父 PID 和命令行。

**实测。** `%APPDATA%\KRLauncher` 只有 `C10003` 子目录，在所查目录、卸载项和协议中没有找到独立的战双或国际服样本。**未验证。** 跨区差异与自定义游戏根迁移行为未知。

## 3. 鹰角与明日方舟：终末地

### 3.1 启动器定位、卸载项与用户数据

- **实测。** `U\33a0a6296a20400d503c59ac0fd6341e` 有 `DisplayName=鹰角启动器`、`DisplayVersion=1.6.0.1604`、`InstallLocation=E:\Hypergryph Launcher`、`DisplayIcon=E:\Hypergryph Launcher\Launcher.exe`。未命中独立的终末地、明日方舟或 POPUCOM 卸载项。
- **实测。** `HKLM\SOFTWARE\Classes\hypergryphlauncher-abYeZZ16BPluCFyT\shell\open\command` 为 `"E:\Hypergryph Launcher\Launcher.exe" "%1"`。`%PUBLIC%\Desktop\明日方舟：终末地.lnk` 指向该启动器，参数 `--game=endfield --reason=4`。`L\launcher.log` 第 3 行写有 `main_exe_name:Games.exe`，第 32 行写有 `strVersion:1.6.0`、`strRegion:cn`。
- **实测。** `HKCU\Software\Hypergryph\Launcher` 的两视图结果一致。根键 `device_id=<redacted>`。一个脱敏子键下有 `install_path=E:\Hypergryph Launcher`。子键 `33a0a6296a20400d503c59ac0fd6341e` 下有 `language=zh-cn`、`install_language=zh-cn`、`old_hg_ver=""`、`protocol_ver=0`、`first_exit=0`、`wid=<redacted>`、`downloader_wid=<redacted>`、`REG_GUID=<redacted>`。该树没有列出两条实际游戏路径。完整值及类型见 `registry.launcher_user_tree`。
- **未验证。** handoff 第 2 节的无游戏样本来自另一台机器，版本也不同。本机的 `REG_GUID`、`old_hg_ver`、`protocol_ver` 和 `first_exit` 未在 handoff 的简表中列出。简表没有记录这些字段的有无，无法把字段差异归因于安装游戏。
- **实测。** `%APPDATA%\Hypergryph\33a0a6296a20400d503c59ac0fd6341e\icon` 有 `arknights.ico`、`endfield.ico`、`popucom.ico`。`%LOCALAPPDATA%\Hypergryph\33a0a6296a20400d503c59ac0fd6341e\tmp` 下见下载器 EXE。`L` 有 `games.log`、`launcher.log`、`downloader.log` 和 SDK 日志。`%USERPROFILE%\AppData\LocalLow\Hypergryph\Endfield\Player.log` 第 5 行含 `E:/Hypergryph Launcher/games/Arknights Endfield/Endfield_Data/UnitySubsystems`。

### 3.2 两处游戏目录与 Game.id 候选

**实测。** `L\games.log` 的 `PrintConfig`、`ReadGameConfig` 和 `create game process` 可以交叉核对。下表版本均取自历史日志，EXE 大小与修改时间来自当前磁盘。

| 项目（实测） | D 游戏根 | E 游戏根 |
|---|---|---|
| 路径记录 | 第 1212、2240 行 `strGameInstallPath:D:\终末地\Hypergryph Launcher\games\Arknights Endfield`（分隔符有两种） | 第 3920、4952 行 `strGameInstallPath:E:\Hypergryph Launcher\games\Arknights Endfield` |
| 相邻读取结果 | 第 1213、2241 行 `strGameVer:1.4.4` | 第 3921、4953 行 `strGameVer:1.7.2` |
| 两处共同字段 | `strEntry:Endfield.exe`、`strAppCode:6LL0KJuqHBVz33WK` | `strEntry:Endfield.exe`、`strAppCode:6LL0KJuqHBVz33WK` |
| 当前 EXE | 827,448 字节，2026-07-10 22:11:12 +08:00 | 827,448 字节，2026-11-13 04:41:08 +08:00 |
| 其他文件 | `UnityPlayer.dll`、`Endfield_Data\app.info`、`Endfield_Data\globalgamemanagers`，`launcher_tmp` 内 0 个文件 | 同名三项均存在，`launcher_tmp` 内 0 个文件 |

**实测。** `L\games.log` 第 25994 行同时出现 `strMainAppCode:abYeZZ16BPluCFyT`、`strLauncherVer:1.6.0`、`strGameVer:1.7.2`、`strGameAppCode:6LL0KJuqHBVz33WK`。第 4、4504 行均有 `strProjectName: endfield` 和相同游戏 appcode，日志的 `strSubChannel` 分别为 1、840。

**实测。** 第 4503–4505 行另有 `arknights → GzD1CpaWgmSq1wew` 和 `popucom → Vp2jukCCSUGztqli`。第 4870 行的 `download_game` 对应 arknights，4913–4914 行还出现其临时下载路径。当前两处 `games` 目录下均未找到 `Arknights` 或 `POPUCOM` 子目录。图标、目录条目和历史临时路径都可能在缺少对应游戏目录时出现。

**推测。** E 盘副本与当前登记、快捷方式和较晚的历史启动记录一致。D 盘可能是旧副本。**未验证。** 两个游戏根都位于各自启动器下的 `games\Arknights Endfield`，无法由此确定默认路径策略、是否手动迁移或重装、D 盘是否残留、清空日志后如何定位自定义目录，以及 appcode 在跨机器、跨区或重装后是否稳定。

### 3.3 配置、完整性与状态

**实测。** E、D 两处鹰角启动器和两个终末地游戏根均显示 `Directory`，未显示链接目标，详见 `disk_checks.directory_attributes`。

**实测。** 两处游戏根都有 256 字节的 `config.ini`，未读出普通 UTF-8 或带 BOM 的文本。`Endfield_Data\Persistent`、`StreamingAssets` 下存在 `index_initial.json`、`index_main.json` 等文件，其中查到的不透明文本未进一步解码。`Endfield_Data\app.info` 可直接读出产品名。`H\1.6.0\eld_Games.db` 和 `D\1.5.0\eld_Games.db` 未见标准 SQLite 文件头，未进一步解析。

**实测。** 两处 `Cache\Config\Config` 只记录大小、修改时间和 SHA-256，原始字节未导出。

| 相对位置（实测） | 字节 | 修改时间（UTC+08:00） | SHA-256 |
|---|---:|---|---|
| `E:\Hypergryph Launcher\Cache\Config\Config` | 4096 | 2026-12-10 12:27:37 | `a85d2d411d0660db3b298fa4e3173188f36d29dad4a3656ccc01339fa38df0c6` |
| `D:\终末地\Hypergryph Launcher\Cache\Config\Config` | 4096 | 2026-08-21 16:13:29 | `fa17ab0bcef99779afe4ce6a73d87490c7daa177938f94b67d0ec10cca0da685` |

**未验证。** 两份文件来自不同目录和版本。没有同一文件跨状态快照，无法说明摘要差异由何引起，也无法据此判断安装完整性。

**实测｜历史状态。** `L\games.log` 的 `OnMainBtnStateInfoChanged` 可按同一段 `PrintConfig` 的游戏 UUID 对应到产品。原始标识已脱敏，JSON 保留对应行号。以下各行均对应 endfield。

| 日志行（实测） | 原始月日时间 | eDownloadBtnState | strState |
|---|---|---:|---|
| 2970 | 12-10 12:28:01.514 | 2 | `download_game` |
| 3304 | 12-10 12:28:07.772 | 5 | `downloading` |
| 3570 | 12-10 13:08:41.255 | 6 | `checking_download_zip` |
| 3732 | 12-10 13:09:39.382 | 7 | `installing` |
| 3942 | 12-10 13:15:59.890 | 3 | `update_game` |
| 4012 | 12-10 13:15:59.915 | 1 | `start_game` |
| 4626 | 12-11 17:40:37.209 | 2 | `download_game` |
| 4698 | 12-11 17:40:37.266 | 1 | `start_game` |
| 5017 | 12-11 17:40:44.075 | 31 | `in_game` |

- **实测。** 第 3326、3556 行分别为 `OnDownloadStart` 与 `OnDownloadFinish … bRet=true`。第 3796 行有 `OnDecompressFinished … bNormal:true … strGameVer:1.7.2`，第 3929 行有 `OnGameFileCopyFinish … bRet=true`。第 3942 至 4012 行相隔 25 毫秒，第 4626 至 4698 行相隔 57 毫秒。日志中的 `update_game` 和 `download_game` 都有短暂出现的样本。
- **实测。** 第 429、3320 行 `strDownloadFiles` 分别列出 50、63 个压缩分卷，`size` 合计为 53,361,381,464 和 66,702,449,825 字节。后者首卷 `1073741824` 字节、末卷 `130456737` 字节。第 26007 行 `lastestLauncherInfo` 中有 `request_version="1.6.0"`、`version="1.7.3"`，字段属于启动器更新信息。
- **实测。** 另一个文件 `S\HGDownloadLog.log` 第 10032 行记录 `version:12286495-6_update`、`total_size:2595506261`、`downloaded_size:1685368737`、`remaining_size:910137524`。第 15791 行同版本同总量，`downloaded_size:2595506261`、`remaining_size:0`。这是游戏 SDK 目录内的历史记录。
- **未验证。** 没有把分卷声明量或游戏 SDK 记录填入启动器实时进度。现状没有可核对的暂停、持续待更新或残留对照，也未证明 `eDownloadBtnState` 跨版本稳定。

### 3.4 进程证据

**实测。** `L\games.log` 第 2142 行（08-25 10:59:43.915）记录 D 游戏根下 `Endfield.exe`、`bRet:1`、`dwProcessId:15928`。第 5005 行（12-11 17:40:44.074）给出下列脱敏片段。Windows `Application` 日志 `Windows Error Reporting` 事件 1001、记录 3138（2026-12-11 17:43:58 +08:00）亦有 `P1=Endfield.exe`。

~~~text
strCmdLine:"E:\Hypergryph Launcher\games\Arknights Endfield\Endfield.exe"  -launcher_lang=zh-cn   -tracking_code="<redacted>" -launcher_sub_channel=840 , bRet:1, dwProcessId:2396, dwError:0
~~~

**实测。** 文件和日志分别记录了启动器入口 `Launcher.exe`、启动器组件 `Games.exe` 和游戏进程 `Endfield.exe`。**未验证。** 没有现场父 PID、完整子进程和全部命令行。未把日志线程号当作父 PID。明日方舟 PC 版和 Gryphline 缺少本机安装或运行样本。

## 4. 建议识别规则

以下只列本机可复核的证据关系，未确定实现、优先级、最终 ID 或状态映射。

### 已实测可用

| 证据等级 | 本机可复核的关系 | 可重查的证据 |
|---|---|---|
| 实测 | 两款启动器均可由卸载项图标与协议打开命令交叉定位 | `U` 下两个启动器项、`HKLM\SOFTWARE\Classes`、`registry.protocols` |
| 实测 | 鸣潮按 `games[].resId` 与 `resources[].resId` 对应可得到实际目录。同一路径下有三个画质条目 | `KRApp.conf`、`kr_game_temp.bin`、`resources_parsed`、两项 `keyFileCheckList` |
| 实测 | 鸣潮本机版本可从 `bundles.HD.version` 取到，分包文件和国内 PC SDK 可相互核对 | `W\launcherDownloadConfig.json`、`launcherDownloadConfig\common.json`、`hd.json`、`KRSDKConfig.json` |
| 实测 | 可区分本次 HD 实际落盘文件和仅留下清单的 SD、UHD | `content_manifest.comparison` 中 924/924、0/104、0/104 |
| 实测 | 终末地历史路径可与版本、入口、游戏 appcode 配对，磁盘可核实文件仍在 | `L\games.log` 第 2240–2241、4952–4953、25994 行和两处 `Endfield_Data\app.info` |
| 实测 | 历史运行名可在 Windows 事件中核对。终末地另有成功创建记录 | `Application` 记录 2848、3138，`L\games.log` 第 2142、5005 行 |

### 仍不确定

- **推测。** 现有证据支持鸣潮 HD 资源已落盘，终末地 E 盘是较近一次记录所指向的副本。当前可玩性、两个启动器的实时管理状态没有现场确认。
- **未验证。** 顶层空状态、单独一条按钮事件、图标、游戏目录或下载缓存均缺少足够对照，无法给出通用的安装、残留、暂停或更新判据。
- **未验证。** handoff 另一台机器的库洛 3.2.0.2、鹰角 1.7.4 与本机版本不同。未在本机复现该机卸载项名、下载配置位置和结构，不把差异归因于某个单一变量。

## 5. 仍未解决的问题

1. **未验证。** 哪个 ID 与 GM 的 `platformGameId` 逐字相等，跨机器、跨区和重装后是否保持不变？
2. **未验证。** 鹰角如何在缺少历史日志时离线列出当前受管游戏及自定义目录，D 盘副本应如何定性？
3. **未验证。** 两款启动器下载中、暂停、持续待更新及残留时，哪些本地字段可靠，能否离线取得启动器级 `total_bytes` 和 `received_bytes`？
4. **未验证。** 鸣潮入口和实际游戏进程的父子关系是什么，两款游戏的完整进程树及实况命令行如何？
5. **未验证。** 战双、明日方舟 PC 版、其他渠道及国际服的目录结构、ID 与状态差异如何？

## 附录 · 证据文件说明

**实测。** 每份 JSON 含一个 `states[0]` 现场对象。`state_reported_by_user` 为「未知」，`runtime_status` 的未知项使用 `null`，`process_tree=[]` 表示未采现场树。历史事件汇总在 `historical_evidence`，没有把历史状态计作现场快照。

| 文件（实测） | 关键文件记录 | 游戏根及下两级文件元数据 | 小文件采集 |
|---|---:|---|---|
| [kurogames-evidence.json](kurogames-evidence.json) | 51 | W 共 16 个文件 | 140 项，其中 103 项为明文 |
| [hypergryph-evidence.json](hypergryph-evidence.json) | 42 | E 游戏根 433 个、D 游戏根 416 个文件 | 157 项，其中 118 项为明文 |

**实测。** `small_files.files` 含常见扩展名的小文本及更深层补充材料，`content` 保留脱敏后的文本。部分 `plugInfo.json` 带 `#` 注释，以文本归档。不透明块用 `<redacted>` 或仅保留元数据。账号、密钥、设备及跟踪标识等敏感值已脱敏，用户目录用 `<user>` 代替。文件大小、mtime 和 SHA-256 指原文件。三份崩溃报告配置的目录标识已隐藏，按 `redacted_path_ordinal` 区分。游戏程序、pak 与 chunk 只记录元数据。

**实测。** [fixtures](fixtures/) 内含鸣潮 6 份配置及终末地 1 份 `app.info`，均小于 64 KiB。经逐项检查，这 7 份原文无须替换敏感字段，导出后与源文件 SHA-256 全部一致。对应相对路径及原路径见各 JSON 的 `fixtures`。含密钥的启动器配置仅在脱敏证据中提供。
