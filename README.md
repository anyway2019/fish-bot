# AutoFish Native

纯 Rust 的 Windows 自动钓鱼工具，参考原版 AutoFish 的行为重新实现。不使用 JavaScript、Electron、Node、WebView 或 nut.js，也不会启动原版 AutoFish。

[中文](#中文) | [English](#english)

发布分支：推送到 `release` 分支会自动构建并发布 GitHub Release。

Release branch: pushing to `release` automatically builds and publishes a GitHub Release.

---

## 中文

### 简介

AutoFish Native 使用原生 Windows 组件实现：

- Win32 原生窗口
- Material 3 风格界面
- GDI 屏幕截图
- Win32 `SendInput` 键鼠输入
- 多窗口目标选择与独立 Bot 调度
- Fishing Zone 框选
- 连续抛竿、咬钩判断、右键收鱼和自动重抛
- 中英文语言包
- 每次启动随机生成应用名称

### 系统要求

- Windows 10 或 Windows 11，64 位
- 游戏建议使用窗口化或无边框窗口模式
- 不支持无法正常截图的独占全屏模式

### 安装

AutoFish Native 是便携程序，不需要安装器。

1. 打开 [target/release/autofish-native.exe](target/release/autofish-native.exe)。
2. 将 `autofish-native.exe` 放在任意可写目录。
3. 双击运行。程序不需要 JavaScript 运行环境。

如果使用源码：

```powershell
cargo build --release
```

输出文件：

```text
target\release\autofish-native.exe
```

### 快速使用

1. 先启动游戏，并确认游戏使用窗口化或无边框窗口模式。
2. 双击 `autofish-native.exe`。
3. 点击 `高级设置`。
4. 在 `目标游戏进程` 下拉框中勾选一个或多个游戏窗口。
5. 返回主界面。程序会显示“已设置区域 0/4”，不需要知道 PID 对应哪个窗口。
6. 对每个可见游戏窗口各点击一次 `选择区域`，在鱼漂附近拖动框选并点击 `确认`。程序会根据区域中心所在的窗口自动关联进程；松开鼠标后选框会保留，点击 `取消` 或按 `Esc` 会放弃本次选择。
7. 设置 `钓鱼按键`，通常为 `1`。
8. 设置 `停止按键`。默认是 `2` 或 `Delete`，以界面显示为准。
9. 点击 `开始`。
10. 需要停止时，按已设置的停止按键，或点击 `停止`。

### 推荐设置步骤

建议按界面从上到下完成：

```text
游戏窗口
  -> 钓鱼区域
  -> 钓鱼按键和停止按键
  -> 开始
```

`游戏版本` 只影响最大等待时间、拾取延迟和 Vanilla 的 Shift+右键行为，不影响能否启动，因此可以在高级设置中按需选择。

### 连续钓鱼流程

程序会循环执行：

```text
抛竿
  -> 等待鱼漂
  -> 锁定最红鱼漂像素
  -> 采集正常抖动基线
  -> 连续检测咬钩
  -> 等待 1 秒
  -> 右键收鱼
  -> 等待拾取动画
  -> 再次抛竿
```

如果连续找不到鱼漂，会进行有限次重试和随机退避。运行一段时间后还会随机休息，降低机械重复。

选择多个窗口时，每个窗口都有独立的抛竿、咬钩和收鱼状态。框选确认后，程序会自动将区域绑定到区域中心所在的已选游戏窗口，无需手动判断 PID。Windows 同一时间只有一个前台窗口，因此程序会轮流聚焦各目标窗口并串行执行输入。上钩时只会对该区域所属窗口发送右键，不会向所有进程重复发送。请避免游戏窗口互相重叠，否则同一个屏幕点可能对应多个窗口，无法可靠判断点击目标。

### 多窗口模式

多窗口模式适合同时运行多个 WoW 客户端。程序会为每个已选进程维护独立的抛竿、检测、咬钩和收鱼状态，但键盘与鼠标输入仍按顺序执行，因为 Windows 同一时间只有一个前台窗口。

#### 使用步骤

1. 先启动全部 WoW 客户端，全部使用窗口化或无边框窗口模式。
2. 打开 `高级设置`，在 `目标游戏进程` 中勾选所有需要自动钓鱼的 `Wow.exe` 进程。不要选择启动器、聊天软件或其他窗口。
3. 返回主界面，确认显示“已选择 N 个游戏窗口”和“已设置区域 0/N”。
4. 将游戏窗口并排或错开放置，确保任意两个游戏窗口都不互相覆盖。
5. 点击 `选择区域`，在第一个窗口中框选鱼漂附近区域并点击 `确认`。程序会根据区域中心所在的窗口自动识别 PID，不需要你判断进程对应哪个窗口。
6. 对其余每个已选窗口重复框选一次。每成功保存一个区域，计数会增加，例如 `1/4`、`2/4`、`3/4`、`4/4`。
7. 所有窗口必须使用相同的钓鱼键和停止键。设置完成后点击 `开始`。
8. 程序会分别检测每个区域。某个区域上钩时，程序只聚焦该区域所属窗口并发送右键收鱼，不会向四个窗口同时发送右键。

#### 多窗口注意事项

- 已设置区域必须达到 `N/N` 才能启动；部分区域缺失时程序会拒绝开始。
- 游戏窗口不能重叠。重叠区域会被判定为“多个窗口命中”，程序会保留框选界面并要求重新选择。
- 每个窗口只需成功框选一次。重复框选同一个窗口会覆盖该窗口原区域，区域计数不会增加。
- 移动窗口不会破坏区域绑定，因为区域按窗口客户区比例保存；修改窗口大小、分辨率或游戏 UI 缩放后应重新框选。
- 每个窗口的 Bot 状态相互独立，但钓鱼按键、停止按键和 `Game Profile` 是所有窗口共享的设置。
- 如果游戏重启导致 PID 变化，需要重新选择对应进程和区域。

### 语言切换

- 点击右上角语言下拉框选择 `中文` 或 `English`
- 也可以按 `F2` 切换
- 语言选择会自动保存

### 配置文件

设置保存在：

```text
%APPDATA%\AutoFishNative\settings.ini
```

保存内容包括语言、游戏版本、按键，以及每个窗口各自的 Fishing Zone。已选进程不会在下次启动时自动恢复；重新选择同一个 PID 和标题的窗口后，会恢复该窗口之前保存的区域。如果游戏重启导致 PID 变化，需要重新选择区域。

### 常见问题

#### 找不到游戏进程

- 先启动游戏
- 确认程序和游戏运行在相同权限级别
- 如果游戏以管理员身份运行，AutoFish Native 也需要相同权限

#### 鼠标无法点击鱼漂

- 使用窗口化或无边框窗口模式
- 不要把 Fishing Zone 选得过大
- 确认目标进程选择正确

#### 鱼漂位置不准

- 重新选择 Fishing Zone
- 让区域内只包含水面和鱼漂，尽量减少角色、UI 和其他红色物体

#### 第一次运行需要选择游戏版本吗

不需要。程序会直接进入主界面。游戏版本在高级设置中按需调整。

### 隐私与网络

- 不联网
- 不上传截图
- 不包含 Premium、Donate、YouTube 等引流链接
- 不加载网页或 JavaScript

### 开发者信息

项目结构：

```text
src/main.rs       Win32 程序入口和消息循环
src/app.rs        UI、设置、语言、进程选择和钓鱼状态机
src/capture.rs    GDI 截图、最红像素定位和画面差分
src/input.rs      Win32 SendInput 键鼠输入
src/win32.rs      最小 Win32/GDI 绑定
src/i18n.rs       中英文语言包
assets/            钓鱼图标和 Windows 图标资源
```

---

## English

### Overview

AutoFish Native is a pure-Rust Windows fishing bot inspired by the behavior of the original AutoFish project. It does not use JavaScript, Electron, Node, WebView, or nut.js, and it does not launch the original AutoFish application.

Built with native Windows components:

- Native Win32 window
- Material 3-inspired interface
- GDI screen capture
- Win32 `SendInput` keyboard and mouse input
- Single game-process selection
- Drag-to-select Fishing Zone
- Continuous cast, bite detection, right-click collection, and recast
- Chinese/English language pack
- A new random application name on every launch

### Requirements

- 64-bit Windows 10 or Windows 11
- Windowed or borderless-windowed game mode
- Exclusive fullscreen is not supported if it prevents screen capture

### Installation

AutoFish Native is portable and does not require an installer.

1. Open [target/release/autofish-native.exe](target/release/autofish-native.exe).
2. Place `autofish-native.exe` in any writable directory.
3. Double-click it to run. No JavaScript runtime is required.

Build from source:

```powershell
cargo build --release
```

Output:

```text
target\release\autofish-native.exe
```

### Quick Guide

1. Start the game and use Windowed or Borderless Windowed mode.
2. Double-click `autofish-native.exe`.
3. Open `Advanced Settings`.
4. Select one or more game windows from the `Target Game Process` dropdown.
5. Return to the main screen. The app shows `Zones set 0/4`; you do not need to know which PID belongs to which window.
6. Click `Select Zone` once for each visible game window, drag a tight rectangle around its bobber, and click `Confirm`. The app automatically associates the zone with the selected window containing its center. The box stays visible after release; click `Cancel` / `Esc` to discard it.
7. Set the `Fishing Key`, usually `1`.
8. Set the `Stop Key`. The current value is shown in the field.
9. Click `Start`.
10. Press the configured Stop Key or click `Stop` when finished.

### Recommended Configuration Order

Follow the UI from top to bottom:

```text
Game Window
  -> Fishing Zone
  -> Fishing Key and Stop Key
  -> Start
```

`Game Profile` only affects maximum wait time, loot delay, and Vanilla Shift+right-click behavior. It is optional and does not block startup.

### Continuous Fishing Loop

```text
Cast
  -> Find the bobber
  -> Lock the strongest red bobber pixel
  -> Learn the normal wobble baseline
  -> Confirm the bite over consecutive frames
  -> Wait one second
  -> Right-click to collect
  -> Wait for the loot delay
  -> Cast again
```

Failed bobber searches retry a limited number of times with randomized backoff. The app also performs occasional random rest breaks.

When multiple windows are selected, each keeps an independent cast, bite, and collection state. After a zone is confirmed, it is automatically bound to the selected window containing the zone center. Input remains serialized because Windows exposes only one foreground window at a time. When a bite is detected, only that zone's bound window receives the right-click. Keep game windows non-overlapping so a screen point maps to exactly one window.

### Multi-Window Mode

Multi-window mode is intended for running several WoW clients at once. Each selected process keeps its own cast, detection, bite, and collection state. Keyboard and mouse input are still serialized because Windows allows only one foreground window at a time.

#### How To Use

1. Start every WoW client and use Windowed or Borderless Windowed mode.
2. Open `Advanced Settings` and select every `Wow.exe` process that should fish automatically. Do not select launchers, chat apps, or unrelated windows.
3. Return to the main screen and confirm that it shows `N game windows selected` and `Zones set 0/N`.
4. Arrange the game windows so that no two game windows overlap.
5. Click `Select Zone`, draw a tight box around the bobber in the first window, and click `Confirm`. The app automatically identifies the PID from the window containing the zone center; you do not need to know which PID belongs to which window.
6. Repeat once for every selected window. The counter increases after each successful save, for example `1/4`, `2/4`, `3/4`, and `4/4`.
7. All windows must use the same Fishing Key and Stop Key. Click `Start` after all zones are configured.
8. The app monitors each zone independently. When one zone detects a bite, only its bound window is focused and right-clicked; the click is not sent to all four clients.

#### Multi-Window Notes

- Start is blocked until every selected process has its own zone (`N/N`).
- Game windows must not overlap. A zone that matches multiple windows is rejected and the selection overlay stays open for another attempt.
- Configure each window only once. Selecting the same window again replaces that window's zone and does not increase the counter.
- Moving a window does not break its binding because zones are stored as client-area ratios. Re-select affected zones after changing window size, resolution, or game UI scale.
- Bot state is independent per window, but Fishing Key, Stop Key, and Game Profile are shared by all windows.
- If a game restarts and its PID changes, select the new process and configure its zone again.

### Language

- Use the language dropdown in the top-right corner
- Select `中文` or `English`
- You can also press `F2`
- The selection is saved automatically

### Settings File

```text
%APPDATA%\AutoFishNative\settings.ini
```

The file stores the language, game profile, key bindings, and one Fishing Zone per window. Selected processes are cleared on every launch. Selecting the same PID and title again restores that window's saved zone; a changed PID requires selecting the zone again.

### Troubleshooting

#### The game process is missing

- Start the game first
- Run both applications at the same privilege level
- If the game runs as Administrator, run AutoFish Native as Administrator too

#### The mouse does not click the bobber

- Use Windowed or Borderless Windowed mode
- Keep the Fishing Zone tight
- Confirm that the selected target process is correct

#### Bobber detection is inaccurate

- Select the Fishing Zone again
- Keep UI elements, the character, and other red objects outside the zone

#### Is a first-run Game Profile dialog required?

No. The app opens directly on the main screen. Game Profile is optional and available in Advanced Settings.

### Privacy and Network Access

- No network requests
- No screenshot uploads
- No Premium, Donate, YouTube, or external help links
- No web pages or JavaScript are loaded

### Project Layout

```text
src/main.rs       Win32 entry point and message loop
src/app.rs        UI, settings, language, process selection, and bot state machine
src/capture.rs    GDI capture, strongest-red-pixel detection, and frame difference
src/input.rs      Win32 SendInput keyboard and mouse events
src/win32.rs      Minimal Win32/GDI bindings
src/i18n.rs       Chinese/English language pack
assets/            Fishing icon and Windows icon resources
```
