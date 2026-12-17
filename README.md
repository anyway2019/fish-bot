<div align="center">
  <img src="assets/autofish-256.png" alt="AutoFish Native icon" width="112" />
  <h1>AutoFish Native</h1>
  <p><strong>魔兽世界自动钓鱼脚本 · World of Warcraft Fishing Bot</strong></p>
  <p>原生 Rust · 多窗口独立钓鱼区域 · 单文件便携运行</p>
  <p>
    <a href="https://github.com/anyway2019/fish-bot/releases/latest">
      <img src="https://img.shields.io/badge/Download-Latest%20Release-F36B5B?style=for-the-badge&logo=github&logoColor=white" alt="Download latest release" />
    </a>
  </p>
  <p>
    <a href="https://github.com/anyway2019/fish-bot/releases/latest"><img src="https://img.shields.io/github/v/release/anyway2019/fish-bot?display_name=tag&sort=semver" alt="Latest release" /></a>
    <a href="https://github.com/anyway2019/fish-bot/actions/workflows/release.yml"><img src="https://img.shields.io/github/actions/workflow/status/anyway2019/fish-bot/release.yml?branch=release&label=release%20build" alt="Release build" /></a>
    <img src="https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0078D4?logo=windows11&logoColor=white" alt="Windows 10 and 11 x64" />
    <img src="https://img.shields.io/badge/Rust-native-1F6F43?logo=rust&logoColor=white" alt="Pure Rust" />
    <img src="https://img.shields.io/badge/Multi--window-supported-5CD19A" alt="Multi-window" />
    <img src="https://img.shields.io/badge/License-MIT-4C6EF5" alt="MIT License" />
  </p>
  <p><a href="#中文">中文</a> · <a href="#english">English</a></p>
</div>

---

## 中文

### 简介

**AutoFish Native 是为《魔兽世界》打造的 Windows 自动钓鱼脚本。** 它使用纯 Rust 和原生 Win32/GDI 实现，把抛竿、鱼漂识别、咬钩确认、延迟 1 秒右键收鱼和自动重抛串成完整循环。程序只有一个 `autofish-native.exe`，不使用 JavaScript、Electron、Node、WebView 或 nut.js，也不会启动其他 AutoFish 程序。

### 功能亮点

- **多窗口同时钓鱼**：可同时选择多个 `Wow.exe` 客户端，为每个窗口维护独立的抛竿、检测、咬钩和收鱼状态。
- **每个窗口独立的 Fishing Zone**：框选后自动按区域中心绑定到所属游戏窗口，不需要手动辨认 PID 对应哪块屏幕。
- **精准只影响上钩窗口**：某个区域检测到咬钩后，只聚焦并右击该区域绑定的窗口，不会向所有客户端重复发送右键。
- **完整连续循环**：自动抛竿、定位最红鱼漂像素、学习正常抖动基线、连续帧确认咬钩、等待 1 秒后收鱼，并自动进入下一轮。
- **原生且轻量**：纯 Rust + Win32，不加载网页、不依赖浏览器内核，双击即用。
- **隐私优先**：不联网、不上传截图，不包含 Premium、Donate、YouTube 等内置引流入口。
- **友好界面**：Material 3 风格界面、中英文一键切换，首次运行直接进入主界面；窗口标题每次启动随机生成。

### 系统要求

- 64 位 Windows 10 或 Windows 11
- 《魔兽世界》使用窗口化或无边框窗口模式
- 独占全屏如果阻止 GDI 截图，则无法使用

### 下载与安装

AutoFish Native 是绿色便携版，不需要安装器，也不需要 JavaScript 运行环境。

1. 打开 [GitHub Releases](https://github.com/anyway2019/fish-bot/releases/latest)。
2. 下载最新的 `autofish-native-windows-x64.zip` 并解压。
3. 将 `autofish-native.exe` 放到任意可写目录，双击运行。

从源码构建：

```powershell
cargo build --release --locked
```

输出文件位于 `target\release\autofish-native.exe`。

### 界面预览

<table>
  <tr>
    <td width="50%" align="center"><img src="docs/screenshots/main-zh.png" alt="AutoFish Native 中文主界面" /></td>
    <td width="50%" align="center"><img src="docs/screenshots/advanced-zh.png" alt="AutoFish Native 中文高级设置" /></td>
  </tr>
  <tr>
    <td align="center">主界面：按 1 → 2 → 3 的顺序完成设置</td>
    <td align="center">高级设置：选择游戏版本与目标进程</td>
  </tr>
</table>

### 快速使用

1. **启动全部游戏客户端**，设置为窗口化或无边框窗口模式，并把窗口错开放置，确保彼此不重叠。
2. **双击 `autofish-native.exe`**。程序直接打开主界面，不会在第一次运行时强制弹出 Game Profile 选择框。
3. 点击主界面第一项的 **`高级设置`**。
4. 在 **`目标游戏进程`** 下拉列表中选中所有需要自动钓鱼的 `Wow.exe` 窗口，然后点击 **`返回`**。
5. 回到主界面，确认显示“已选择 N 个游戏窗口”和“已设置区域 0/N”。
6. 点击 **`选择区域`**，在任意一个游戏窗口中围绕鱼漂拖动框选。松开鼠标后选区会继续显示，点击 **`确认`** 保存；点击 **`取消`** 或按 `Esc` 会放弃本次选择。
7. 对其余游戏窗口重复第 6 步。每保存一个区域，计数会增加，直到达到 `N/N`。
8. 设置 **`钓鱼按键`**（通常为 `1`）和 **`停止按键`**（以输入框当前值为准）。所有窗口共用这两个按键。
9. 点击 **`开始`**。需要结束时按停止键，或点击界面上的 **`停止`**。

推荐始终按照界面从上到下的顺序设置：

```text
游戏窗口 -> 钓鱼区域 -> 钓鱼按键和停止按键 -> 开始
```

`游戏版本` 只会调整最大等待时间、拾取延迟以及 Vanilla 的 Shift+右键行为，属于可选设置，不影响程序启动。

### 设置流程截图

以下截图使用四个已去除私人信息的模拟 `Wow.exe` 窗口，完整演示程序启动后的实际设置顺序。

#### 1. 选择目标游戏进程

<p align="center"><img src="docs/screenshots/setup-processes-zh.png" alt="在高级设置中选择四个 Wow.exe 进程" width="366" /></p>

展开 `目标游戏进程` 下拉列表，选中所有需要自动钓鱼的 `Wow.exe` 窗口；已选项会以高亮背景显示。这里选中了 4 个窗口，然后点击下方 `返回`。

#### 2. 框选并确认钓鱼区域

![框选鱼漂后保留选区并显示确认和取消按钮](docs/screenshots/setup-zone-confirm-zh.png)

在第一个游戏窗口中围绕鱼漂拖动框选。松开鼠标后，选区不会立即消失，程序会同时在选区下方显示 `确认` 和 `取消`：点击 `确认` 保存，点击 `取消` 或按 `Esc` 放弃。对其余三个窗口重复操作，直到计数变为 `4/4`。

#### 3. 所有区域就绪后开始

<p align="center"><img src="docs/screenshots/setup-ready-zh.png" alt="四个游戏窗口和四个钓鱼区域全部设置完成" width="366" /></p>

当主界面显示“已选择 4 个游戏窗口”“已设置区域 4/4”和“已就绪”时，四个窗口及其独立区域已经全部绑定完成，此时即可点击 `开始`。

### 多窗口模式

多窗口模式适合同时运行多个《魔兽世界》客户端。程序并不是读取画面后随便点一次鼠标，而是让每个已选窗口拥有自己的区域和状态。

![四窗口钓鱼区域示意图](docs/screenshots/multi-window-wow.png)

> 示意图取自参考视频中的四个客户端画面，并裁剪为仅含水面与鱼漂区域的风格化图片；角色名、聊天框、任务追踪、小地图、技能栏及其他私人界面信息均已排除。

#### 工作方式

1. 在高级设置中选中 N 个游戏窗口。
2. 每个窗口各框选一次鱼漂附近区域，直到主界面显示 `N/N`。
3. 程序按框选区域中心落在哪个已选窗口内，自动把该区域与该窗口的 PID 绑定。你只需“对着屏幕框选”，不需要把 PID 和窗口一一对应。
4. 调度器分别检查每个区域；检测到咬钩后，只聚焦该区域所属窗口并发送右键收鱼，然后等待拾取并重新抛竿。

#### 多窗口注意事项

- 必须为所有已选窗口设置区域，达到 `N/N` 后才能开始；缺失任一区域时程序会拒绝启动。
- 游戏窗口不能互相覆盖。若一个区域同时命中多个窗口，程序会拒绝该选区并让你重新框选。
- 同一个窗口重复框选会替换旧区域，不会把计数重复增加。
- 移动窗口不会破坏绑定，因为区域按窗口客户区比例保存；改变窗口大小、游戏分辨率或 UI 缩放后应重新框选。
- 每个窗口的钓鱼状态独立，但钓鱼按键、停止按键和 `Game Profile` 为所有窗口共享。
- 游戏重启导致 PID 变化后，应重新选择新进程并框选区域。

### 连续钓鱼循环

```text
抛竿
  -> 等待并寻找鱼漂
  -> 锁定最红鱼漂像素
  -> 采集正常抖动基线
  -> 连续检测咬钩
  -> 等待约 1 秒确认上钩
  -> 聚焦所属窗口并右键收鱼
  -> 等待拾取
  -> 自动再次抛竿
```

找不到鱼漂时会进行有限次数重试和随机退避；运行一段时间后还会随机休息，避免机械重复。

### 语言与配置文件

点击右上角语言下拉框可切换 `中文` / `English`，也可以按 `F2`。语言选择会自动保存。

设置文件位于：

```text
%APPDATA%\AutoFishNative\settings.ini
```

程序保存语言、游戏版本、按键以及每个窗口各自的 Fishing Zone。**已选进程会在每次启动时清空**；如果重新选中的窗口 PID 和标题与历史记录一致，其已保存区域会自动恢复。

### 常见问题

#### 找不到 `Wow.exe`

- 先启动游戏，再打开 AutoFish Native。
- 确认程序和游戏运行在相同权限级别；游戏以管理员身份运行时，AutoFish Native 也需要相同权限。

#### 鼠标没有点击鱼漂

- 确认游戏使用窗口化或无边框窗口模式。
- 缩小 Fishing Zone，尽量只框住水面和鱼漂。
- 在高级设置中确认选中的是真正的 `Wow.exe` 窗口。

#### 鱼漂识别不准

- 重新框选该窗口的 Fishing Zone。
- 不要把角色、聊天框、任务追踪、小地图或其他红色物体框进区域内。

#### 第一次启动需要设置 Game Profile 吗

不需要。程序会直接进入主界面，`游戏版本` 可以在高级设置中按需调整。

### 隐私与使用声明

- 程序不发起网络请求，不上传截图或运行数据。
- 不包含 Premium、Donate、YouTube 等外部引流入口。
- 不加载网页、不执行 JavaScript、不依赖 nut.js。
- 请遵守《魔兽世界》的用户协议和第三方工具规则。自动化脚本可能违反游戏规则，仅用于个人测试与学习，使用风险由使用者自行承担。

### 开发

```powershell
cargo fmt --check
cargo test --locked
cargo build --release --locked
```

项目结构：

```text
src/main.rs       Win32 程序入口与消息循环
src/app.rs        UI、设置、语言、进程选择与钓鱼状态机
src/capture.rs    GDI 截图、最红像素定位与画面差分
src/input.rs      Win32 SendInput 键鼠输入
src/win32.rs      最小 Win32/GDI 绑定
src/i18n.rs       中英文语言包
assets/           钓鱼图标与 Windows 图标资源
docs/screenshots/ README 展示图片
```

Release 由 `release` 分支的 GitHub Actions 工作流构建并发布。许可证：[MIT](LICENSE)。

---

## English

### Overview

**AutoFish Native is a Windows auto-fishing bot built for World of Warcraft.** It is implemented in pure Rust with native Win32/GDI APIs and runs a complete loop: cast, locate the bobber, confirm the bite, wait one second, right-click to collect, and cast again. The application ships as a single `autofish-native.exe` and does not use JavaScript, Electron, Node, WebView, or nut.js.

### Highlights

- **True multi-window fishing**: Select multiple `Wow.exe` clients and keep independent cast, detection, bite, and collection state for every window.
- **Independent Fishing Zone per window**: Each confirmed zone is bound automatically to the selected client containing its center, so you do not need to map PIDs to screens yourself.
- **Bite affects only the right client**: When a zone detects a bite, only its bound window is focused and right-clicked. The click is never broadcast to every game window.
- **Complete fishing loop**: Automatic cast, strongest-red bobber detection, normal-wobble baseline learning, multi-frame bite confirmation, a one-second wait, collection, and recast.
- **Native and lightweight**: Pure Rust + Win32, no embedded browser, no web runtime, and no installer.
- **Privacy first**: No network requests and no screenshot uploads. No built-in Premium, Donate, YouTube, or other traffic links.
- **Friendly desktop UI**: Material 3-inspired interface with Chinese/English switching, no mandatory first-run profile popup, and a randomized window title on each launch.

### Requirements

- 64-bit Windows 10 or Windows 11
- World of Warcraft running in Windowed or Borderless Windowed mode
- Exclusive fullscreen is unsupported when it prevents GDI screen capture

### Download and Install

AutoFish Native is portable and requires no installer or JavaScript runtime.

1. Open [GitHub Releases](https://github.com/anyway2019/fish-bot/releases/latest).
2. Download and extract the latest `autofish-native-windows-x64.zip`.
3. Place `autofish-native.exe` in any writable directory and double-click it.

Build from source:

```powershell
cargo build --release --locked
```

The executable is written to `target\release\autofish-native.exe`.

### Interface Preview

<table>
  <tr>
    <td width="50%" align="center"><img src="docs/screenshots/main-en.png" alt="AutoFish Native main window in English" /></td>
    <td width="50%" align="center"><img src="docs/screenshots/advanced-en.png" alt="AutoFish Native Advanced Settings in English" /></td>
  </tr>
  <tr>
    <td align="center">Main screen: complete steps 1 → 2 → 3</td>
    <td align="center">Advanced Settings: game profile and target processes</td>
  </tr>
</table>

### Quick Start

1. **Start all WoW clients** in Windowed or Borderless Windowed mode and arrange them without overlap.
2. **Double-click `autofish-native.exe`**. The app opens directly on the main screen with no mandatory Game Profile dialog.
3. Open **`Advanced Settings`** from the first panel.
4. Select every `Wow.exe` window you want to automate under **`Target Game Process`**, then click **`Back`**.
5. Confirm that the main screen shows `N game windows selected` and `Zones set 0/N`.
6. Click **`Select Zone`**, drag a tight rectangle around the bobber in one game window, and release the mouse. The box remains visible until you click **`Confirm`** to save it or **`Cancel`** / press `Esc` to discard it.
7. Repeat step 6 for every selected window until the counter reaches `N/N`.
8. Set the **`Fishing Key`** (usually `1`) and **`Stop Key`** shown in the fields. All windows share these two keys.
9. Click **`Start`**. Press the configured Stop Key or click **`Stop`** when finished.

Follow the interface from top to bottom:

```text
Game Window -> Fishing Zone -> Fishing Key and Stop Key -> Start
```

`Game Profile` only changes the maximum wait time, loot delay, and Vanilla Shift+right-click behavior. It is optional and never blocks startup.

### Setup Walkthrough Screenshots

These screenshots use four privacy-cleaned mock `Wow.exe` windows and show the actual setup order after launching the application.

#### 1. Select Target Game Processes

<p align="center"><img src="docs/screenshots/setup-processes-en.png" alt="Selecting four Wow.exe processes in Advanced Settings" width="366" /></p>

Open the `Target Game Process` dropdown and select every `Wow.exe` window you want to automate. Selected rows are highlighted. Four windows are selected here; click `Back` after selection.

#### 2. Draw and Confirm Fishing Zones

![Fishing zone remains visible with Confirm and Cancel buttons after release](docs/screenshots/setup-zone-confirm-en.png)

Drag a tight rectangle around the bobber in the first game window and release the mouse. The selection stays visible and shows `Confirm` and `Cancel`: click `Confirm` to save it, or click `Cancel` / press `Esc` to discard it. Repeat for the other three windows until the counter reaches `4/4`.

#### 3. Start Only After N/N Zones Are Ready

<p align="center"><img src="docs/screenshots/setup-ready-en.png" alt="Four game windows and four fishing zones configured" width="366" /></p>

When the main screen shows `4 game windows selected`, `Zones set 4/4`, and `Ready`, all four windows and their independent zones are bound and ready. You can now click `Start`.

### Multi-Window Mode

Multi-window mode is built for running several World of Warcraft clients at once. Every selected window owns its own Fishing Zone and fishing state.

![Four-window fishing zone overview](docs/screenshots/multi-window-wow.png)

> This stylized overview uses four client crops from the reference video and contains only water and bobber regions. Character names, chat, quest tracker, minimap, action bars, and other private game UI were excluded.

#### How It Works

1. Select N game windows in Advanced Settings.
2. Confirm one bobber zone per window until the main screen shows `N/N`.
3. The app checks which selected client contains each zone center and binds that zone to the matching PID. You only select what you see on screen; no manual PID-to-window mapping is required.
4. The scheduler checks every zone independently. When a bite is detected, it focuses only that zone's client, sends the right-click, waits for collection, and casts again.

#### Multi-Window Notes

- Start is blocked until every selected window has a zone (`N/N`).
- Game windows must not overlap. A zone matching multiple windows is rejected and must be drawn again.
- Selecting the same window again replaces its existing zone without increasing the counter twice.
- Moving a window preserves the binding because zones are stored as client-area ratios. Re-select affected zones after changing window size, resolution, or UI scale.
- Fishing state is independent per window, while Fishing Key, Stop Key, and Game Profile are shared.
- Select a new process and zone again if a game restart changes its PID.

### Continuous Fishing Loop

```text
Cast
  -> Search for the bobber
  -> Lock the strongest red bobber pixel
  -> Learn the normal wobble baseline
  -> Confirm the bite over consecutive frames
  -> Wait about one second
  -> Focus the bound client and right-click to collect
  -> Wait for the loot delay
  -> Cast again automatically
```

Failed searches retry a limited number of times with randomized backoff, and the app takes occasional random breaks.

### Language and Settings

Use the language dropdown in the top-right corner to choose `中文` or `English`, or press `F2`. The choice is saved automatically.

Settings are stored at:

```text
%APPDATA%\AutoFishNative\settings.ini
```

The file stores language, game profile, key bindings, and one Fishing Zone per window. **Selected processes are cleared on every launch.** Selecting a window again with the same PID and title restores its previously saved zone.

### Troubleshooting

#### `Wow.exe` is missing

- Start the game before opening AutoFish Native.
- Run both applications at the same privilege level. If the game runs as Administrator, run AutoFish Native as Administrator too.

#### The mouse does not click the bobber

- Use Windowed or Borderless Windowed mode.
- Keep the Fishing Zone tight around the water and bobber.
- Confirm that the correct `Wow.exe` window is selected.

#### Bobber detection is inaccurate

- Select that window's Fishing Zone again.
- Keep the character, chat, quest tracker, minimap, and other red objects outside the zone.

#### Is a first-run Game Profile required?

No. The app opens directly on the main screen. Game Profile is optional and available in Advanced Settings.

### Privacy and Responsible Use

- No network requests and no screenshot or runtime data uploads.
- No built-in Premium, Donate, YouTube, or other external traffic links.
- No web pages, JavaScript, or nut.js.
- Follow the World of Warcraft Terms of Service and third-party tool rules. Automation may violate game rules; use it only for personal testing and learning at your own risk.

### Development

```powershell
cargo fmt --check
cargo test --locked
cargo build --release --locked
```

Project layout:

```text
src/main.rs       Win32 entry point and message loop
src/app.rs        UI, settings, language, process selection, and bot state machine
src/capture.rs    GDI capture, strongest-red-pixel detection, and frame difference
src/input.rs      Win32 SendInput keyboard and mouse events
src/win32.rs      Minimal Win32/GDI bindings
src/i18n.rs       Chinese/English language pack
assets/           Fishing icon and Windows icon resources
docs/screenshots/ README presentation images
```

Releases are built and published by the GitHub Actions workflow on the `release` branch. License: [MIT](LICENSE).
