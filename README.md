<div align="center">

<img src="src-tauri/icons/app-icon.svg" width="96" height="96" alt="Simple Task Manager icon">

# Simple Task Manager

**A lightweight replacement for the Windows Task Manager.**

[![Latest release](https://img.shields.io/github/v/release/Azmekk/simple-task-manager?label=download&color=ff9a4d&cacheSeconds=3600)](https://github.com/Azmekk/simple-task-manager/releases/latest)
[![CI](https://github.com/Azmekk/simple-task-manager/actions/workflows/ci.yml/badge.svg)](https://github.com/Azmekk/simple-task-manager/actions/workflows/ci.yml)
![Windows 11 · x64 · ARM64](https://img.shields.io/badge/Windows%2011-x64%20%7C%20ARM64-0078d4)

[**Download**](https://github.com/Azmekk/simple-task-manager/releases/latest) · [Features](#features) · [FAQ](#faq) · [Development](#development)

<img src="docs/screenshots/processes-dark.webp" alt="The list of running apps with their CPU, memory, disk and network use" width="900">

</div>

Press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Esc</kbd> like you always do. Simple Task Manager (STM) opens in about half a second and shows what's running. You can still open the Windows one from inside the app.

## Features

<table>
<tr>
<td width="50%" valign="top">

### 📋 Processes
See what's running and how much it uses. Search, sort, and close what you don't need.

### 📈 Performance
Live graphs for CPU, memory, disk, network and GPU.

### 🌗 Light and dark mode
Uses your Windows setting, or you can choose.

</td>
<td width="50%" valign="top">

### ⏺️ Recordings
Press record before a game or a video export. Stop when you're done and see the highest CPU, GPU and memory use. You can also follow a single app.

### 🔍 Everything else
Startup apps, process details and Windows services.

</td>
</tr>
</table>

<table>
<tr>
<td width="50%"><img src="docs/screenshots/recording-dark.webp" alt="A finished recording with graphs for CPU, GPU, memory, disk and network"></td>
<td width="50%"><img src="docs/screenshots/performance-dark.webp" alt="The memory graph"></td>
</tr>
</table>

## Download

Get it from the [**Releases page**](https://github.com/Azmekk/simple-task-manager/releases/latest):

| File | For |
|---|---|
| `SimpleTaskManager-x64-setup.exe` | Most PCs (Intel and AMD) |
| `SimpleTaskManager-arm64-setup.exe` | Windows on ARM, like Snapdragon laptops |

The installer asks if you want it for everyone on the PC or just for you. Pick **everyone** if you want STM to always run as administrator. Pick **just you** if you don't have admin rights.

After installing, turn on **Start with Windows** in the settings so the shortcut always works. STM sits in the system tray, where you can open or quit it.

## FAQ

<details>
<summary><b>Windows says "Windows protected your PC"</b></summary>

The installer isn't signed yet, so Windows doesn't know it. Click **More info**, then **Run anyway**. If Smart App Control is on, Windows 11 can block it completely.

The installers are built on GitHub from the code in this repo. You can check that with the [GitHub CLI](https://cli.github.com):

```bash
gh attestation verify SimpleTaskManager-x64-setup.exe -R Azmekk/simple-task-manager
```
</details>

<details>
<summary><b>Why is the Network column empty?</b></summary>

Windows only shows network use per app to administrators. Click **Restart as administrator** in the settings to see it, or turn on **Always run as administrator**.
</details>

<details>
<summary><b>Why does the Windows Task Manager still open sometimes?</b></summary>

Either STM isn't running, or the app you're in runs as administrator. Windows hides the shortcut from STM in that case, unless STM runs as administrator too.
</details>

<details>
<summary><b>How do I go back to the Windows Task Manager?</b></summary>

Turn off **Open with Ctrl+Shift+Esc** in the settings, or uninstall STM.
</details>

<details>
<summary><b>Does it slow down my PC?</b></summary>

Barely. When the window is closed it uses about 10 MB of memory and next to no CPU.
</details>

<details>
<summary><b>Does it send anything online?</b></summary>

No. The only thing it does online is ask GitHub if there's a new version when you open it, and you can turn that off in the settings. Your settings and recordings stay on your PC, in `%APPDATA%\com.vexbyte.simpletaskmanager` and `%LOCALAPPDATA%\com.vexbyte.simpletaskmanager`.
</details>

## Development

You need [Rust](https://rustup.rs/), [Bun](https://bun.sh) and the [Visual Studio C++ Build Tools](https://v2.tauri.app/start/prerequisites/).

```bash
bun install
bun run tauri dev      # run the app
bun run tauri build    # make an installer
```

`bun run dev` opens just the interface in a browser, with fake data. The code rules and project layout are in [CLAUDE.md](CLAUDE.md).

To release, change the version in `Cargo.toml` and push a matching tag, like `v0.2.0`. GitHub builds and publishes the rest.

## License

Free to use, also at work. You can read the code, build it and change it for yourself. You can't sell it, share your own version of it or use the code in other projects without asking first. The full terms are in [LICENSE](LICENSE).
