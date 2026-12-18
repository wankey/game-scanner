# Handoff：鹰角启动器 / 库洛游戏启动器 —— 已安装游戏的真机调研

日期：2026-12-18。发起方：game-scanner（Rust 游戏扫描库）。用途：在**已装有游戏**的电脑上采集一手证据，回来后再决定识别方案。

本次**只调研、只读**，不写任何识别代码，不修改启动器、游戏和注册表。

---

## 1. 背景：game-scanner 要做什么

game-scanner 对每个启动器提供三个接口，输出统一的 `Game` 结构：

```text
executable() -> 启动器主程序路径
games()      -> 本机该启动器的全部游戏
find(id)     -> 按 id 查一款
```

```text
Game {
  _type: "hypergryph" | "kurogames"
  id:    稳定的游戏标识（要与 GM 后台的 platformGameId 逐字相等）
  name:  游戏名
  path:  游戏安装目录
  state: { installed, downloading, needs_update, total_bytes, received_bytes }
}
```

已有的同类实现可作参考：WeGame 只识别「已安装」；HoYoPlay（米哈游启动器）还识别「下载中」和下载进度。识别必须**离线、只读、不需要启动器在运行、不需要管理员权限**。

本次调研要回答：

1. 怎么**找到启动器**？
2. 怎么**列出启动器管理的游戏**，以及每款游戏的**安装目录**？
3. 用什么做 **`Game.id`**？它在不同电脑、不同安装路径下是否稳定？
4. 怎么区分**已安装 / 下载中（含暂停）/ 待更新 / 残留**？能否拿到下载的总字节和已下载字节？
5. 游戏运行时的**真实进程名**（GM 后台要录入进程名）。

---

## 2. 已知事实（来自另一台只装了启动器的电脑）

### 2.1 库洛游戏启动器（国服 3.2.0.2）

- 卸载项：`HKLM\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\KRInstall KuroGames Launcher`。`DisplayName` 是「库洛游戏」，`DisplayIcon` 指向 `<启动器目录>\launcher.exe`，`InstallLocation` 为空。
- 启动器目录结构：`launcher.exe`、`uninst.exe`、`<版本号>\`（例如 `3.2.0.2\`）、`kr_game_cache\`，以及游戏目录（默认装在启动器目录下，例如 `Wuthering Waves Game\`）。
- **混淆格式**：下面两个文件的内容是 base64 文本。先 base64 解码，再把每个字节和 `0x63` 做异或，就得到 UTF-8 JSON。
  - `<版本号>\Assets\KRApp.conf`：游戏目录。`games[]` 每项有 `gameId`（如 `G152` 鸣潮、`G148` 战双帕弥什）、`gameIdentity`（`Aki` / `Haru`）、`resId`（`10003` / `10012`）、`pkgId`、`serverCode`、`gameDirName`、`gameExeName`（`Wuthering Waves.exe` / `PGR.exe`）、`keyFileCheckList`、`packageStatePath`（鸣潮是 `Client/Saved/LauncherBridge/PackageState.json`）、`bundles[]`（UHD / HD / SD 三档画质，带启动参数 `-krqlv=...`）。另有 `reservationGames[]`，即预约中的游戏。
  - `kr_game_cache\kr_game_temp.bin`：启动器设置。`resources` 字段是一个 JSON 字符串，里面是 `[{resId, bundleName, installDirPath}]`。
  - `kr_game_cache\platform_ui_state.bin` 用同样格式，记录最近玩过、当前选中的游戏。
- 解码脚本（PowerShell）：

  ```powershell
  function Decode-Kr($p) { $b=[Convert]::FromBase64String((Get-Content -Raw $p).Trim()); for($i=0;$i -lt $b.Length;$i++){ $b[$i] = $b[$i] -bxor 0x63 }; [Text.Encoding]::UTF8.GetString($b) }
  ```

- 下载期间，游戏目录里有 `launcherDownload\launcherDownloadConfig.json`。实测内容：`{"version":"3.8.0","state":"","appId":"10003","packStates":{"common":{...},"sd":{...}},"bundleStates":{"SD":{...}}}`。另有 `launcherDownload\<pack>\<版本>\gameResources.json`，是 `{resource:[{dest, md5, size}]}` 形式的文件清单。
- `%APPDATA%\KRLauncher\C<appId>\` 下有图标缓存和埋点数据库，暂时认为与识别无关。
- **未知**：下载完成后哪些文件会出现或消失；`launcherDownloadConfig.json` 是否还在、`state` 取什么值；`PackageState.json` 的内容；游戏有没有自己的卸载项；是否存在国际服启动器。

### 2.2 鹰角启动器（国服 1.7.4）

- 卸载项：`HKLM\Software\WOW6432Node\...\Uninstall\33a0a6296a20400d503c59ac0fd6341e`。`DisplayName` 是「鹰角启动器」，`InstallLocation` 是启动器目录，`DisplayIcon` 是 `<目录>\Launcher.exe`。
- 注册表 `HKCU\Software\Hypergryph\Launcher\` 下：`device_id`；`<uuid>\install_path`（启动器目录）；`<uuid>\{language, wid, downloader_wid, install_language}`。**没装游戏时，这里看不到游戏路径。**
- 启动器目录：`Launcher.exe`、`Uninstall.exe`、`<版本号>\`（含 `Games.exe`、`Patch.exe`、`hgdownloadsdk.dll`、Qt WebEngine），以及 `Cache\Config\Config`（二进制，看起来是加密的）。
- 用户数据目录：`%APPDATA%\Hypergryph\<uuid>\`（图标）、`%LOCALAPPDATA%\Hypergryph\<uuid>\tmp\`、`%USERPROFILE%\AppData\LocalLow\Hypergryph\<uuid>\logs\`（日志，含 `downloader.log`、`sdklogs\HGEventLog.log`）。
- 日志里出现过 `app_code: abYeZZ16BPluCFyT, channel:1, sub_channel:840, region:cn`，这是启动器的 app_code，不是游戏的。
- `Games.exe` 里有这些符号名：`GetGameInstallPath`、`CGameVersion::CreateGameInstallPath`、`CCheckGameComplete`、`CLogUploadHelper::FindInstalledGamePath`。说明启动器内部记录了游戏安装路径，但还不知道存在哪里。
- **全部未知**：游戏装在哪、游戏目录里有什么、游戏的 id 是什么（appcode？）、怎么区分下载中和已安装、进程名。

---

## 3. 调研任务

### 3.0 通用要求

- **只读**。不改、不删、不移动任何文件或注册表项；不点击启动器的「修复 / 校验 / 卸载 / 更新」。读取正在被写入的文件时，先复制到临时目录再读。
- **脱敏**：账号 ID、手机号、token、appKey、公钥、设备 ID、`auth_key` 等签名 URL 参数，一律写成 `<redacted>`。用户名路径可以保留形如 `C:\Users\<user>\...` 的结构。
- 每条结论都要标注来源：**实测**（文件路径 + 片段）、**推测**，或**未验证**。不要猜。
- 记下启动器版本号、Windows 版本、采集时间（带时区）。
- 不要提交大文件。游戏程序、pak、chunk 只记文件名、大小和修改时间。

### 3.1 两个启动器都要做

1. **启动器定位**：
   - 列出所有相关卸载项，HKLM 和 HKCU 都查，包括 32 位和 64 位视图。匹配 `Hypergryph|鹰角|Gryphline|Kuro|库洛|鸣潮|Wuthering|战双|Punishing|Arknights|方舟|终末地|Endfield`，记下全部字段。
   - 列出相关的协议注册：`HKCU\Software\Classes` 和 `HKLM\Software\Classes` 下与启动器相关的 URL 协议（例如库洛的 `KuroLauncher`）。
   - 启动器目录结构，只列配置和数据文件，不列 dll 和资源。
2. **游戏级卸载项**：每款游戏是否有独立的卸载项？如果有，记下 `InstallLocation`、`DisplayName`、`DisplayVersion`。
3. **游戏目录**：
   - 根目录 + 两层以内的全部非大文件，记下文件名、大小、修改时间；
   - 所有小文本文件（`*.json`、`*.ini`、`*.txt`、`*.cfg`、`*.xml`、`*.dat`、`*.bin` 等，小于 64 KiB）的完整内容，必要时尝试按 2.1 的格式解码；
   - 找出能当作「版本号」和「完整性」依据的文件。
4. **安装路径从哪里来**：启动器记录游戏安装路径的位置（注册表、配置文件或日志），要可以离线读取。
5. **状态对比**（尽量做到，做不到就说明原因）：
   - **已安装（空闲）**：采集一次。
   - **下载中 / 暂停**：如果能触发（例如另一款游戏、预下载、或者开一个新下载后暂停），采集一次，并和已安装的状态对比：哪些文件或字段不同，能否得到 `total_bytes` 和 `received_bytes`。
   - **待更新**：如果启动器显示有更新，记录有哪些标记。
   - 不要为了制造状态去卸载或破坏已有的游戏。
6. **进程**：启动游戏，记录完整进程树：进程名、可执行路径、父进程、命令行（参数里的 token 要脱敏）。区分「启动器包装进程」和「真正的游戏进程」。记录完就退出游戏。
7. **移动或自定义路径**：如果游戏不装在默认位置，路径是记在哪里的？

### 3.2 库洛专项

- 用 2.1 的脚本解码 `KRApp.conf`、`kr_game_temp.bin`、`platform_ui_state.bin`，记下解码后的内容（注意脱敏）。确认 `resources[].installDirPath` 是否就是游戏的实际目录。
- 装好的游戏：
  - `keyFileCheckList` 里的文件是否都存在；
  - `launcherDownload\` 目录还在不在，`launcherDownloadConfig.json` 的内容；
  - `packageStatePath` 指向的 `PackageState.json` 的完整内容；
  - 游戏根目录下的版本文件。
- `gameId`（`G152`）、`gameIdentity`、`resId` 中，哪个能直接从磁盘可靠拿到？哪个最稳定？
- `kr_game_cache\` 下每个子目录（`G152\` 等）里有什么。
- 如果这台电脑装了**国际服**鸣潮或战双启动器，同样采集一份，并对比国服和国际服的 `gameId`、`resId`、目录结构有什么区别。

### 3.3 鹰角专项

- 游戏装在哪（默认是在启动器目录下，还是单独选的目录）？游戏目录里有没有类似 `config.ini`、版本文件、文件清单、`*.json` 的东西？
- 装了游戏以后，`HKCU\Software\Hypergryph\Launcher\` 下面的所有子键和值（`wid` 之类的 ID 要脱敏），以及和没装游戏时的差别。
- `Cache\Config\Config` 是否随状态变化？只记录大小、修改时间和 SHA256，**不要尝试破解加密**。
- 在 `%APPDATA%`、`%LOCALAPPDATA%`、`LocalLow` 的 `Hypergryph\` 目录里找游戏相关的文件和日志，特别是含安装路径、游戏 appcode、版本号的行。
- **游戏的标识**：每款游戏的 appcode（或其他 ID）是什么？在磁盘上的哪个位置可以离线读到？换路径或重装后会不会变？
- 进程名：终末地和明日方舟 PC 版（装了哪个就测哪个）。
- 如果这台电脑装了 Gryphline（国际服）启动器，同样采集一份。

---

## 4. 交付物

把以下文件放到同一个文件夹，带回原电脑：

1. `hypergryph-kuro-field-research.md`：调研报告，中文。结构如下：
   - 环境：机器、系统、启动器版本、装了哪些游戏、采集时间；
   - 库洛：定位 / 游戏列表 / 安装路径 / Game.id 候选 / 状态区分 / 进程名；
   - 鹰角：同上；
   - 「建议识别规则」：分「已实测可用」和「仍不确定」两部分；
   - 「仍未解决的问题」。
2. `kurogames-evidence.json` 和 `hypergryph-evidence.json`：结构化证据。每个状态一个对象，包含 `captured_at`、`state_reported_by_user`、`launcher_version`、注册表项、关键文件列表（路径 / 大小 / mtime / sha256）、解码后的关键 JSON 片段（已脱敏）、`process_tree`。
3. （可选）小于 64 KiB 的、已脱敏的关键配置文件原样副本，作为单测夹具。

---

## 5. 不在本次范围

- 不写 game-scanner 代码，不改 GM，不做设计决策。识别方案等证据回来后再定，并交用户审核。
- 不破解加密文件，不抓包，不调用需要登录的接口。可以记下启动器公开的、匿名的 HTTP 接口地址，但别批量请求。
