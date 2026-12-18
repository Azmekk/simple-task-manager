<div align="center">

<img src="src-tauri/icons/app-icon.svg" width="96" height="96" alt="Simple Task Manager icon">

# Simple Task Manager

**The Windows Task Manager, but fast. Press Ctrl+Shift+Esc and it's there.**

[![CI](https://github.com/Azmekk/simple-task-manager/actions/workflows/ci.yml/badge.svg)](https://github.com/Azmekk/simple-task-manager/actions/workflows/ci.yml)
![Windows 11 · x64](https://img.shields.io/badge/Windows%2011-x64-0078d4)
![Built with Tauri 2, Rust and React](https://img.shields.io/badge/Tauri%202-Rust%20%2B%20React-555)

[Features](#features) · [Why it's fast](#why-its-fast) · [Getting it](#getting-it) · [FAQ](#faq) · [Development](#development)

<img src="docs/screenshots/processes-dark.webp" alt="The Processes screen: apps with their CPU, memory, disk and network use, with one app opened to show its processes" width="900">

</div>

**STM** takes over Ctrl+Shift+Esc and opens in about half a second with a list you can use right away. It covers what you open a task manager for: seeing what's slowing your PC down, and ending it. For everything else, the original is one click away.

> [!NOTE]
> **Early version.** It works day to day, but there's no installer to download yet. For now you build it yourself.

## Features

<table>
<tr>
<td width="50%" valign="top">

### 📋 Processes

Grouped by app, with search, sorting and one-click **End**. Cells get warmer as usage rises, and rows hold still while you point at them, so you don't end the wrong app.

### 📈 Performance

CPU, memory, disk, network and GPU over the last minute. Memory always shows how much you have, and network speeds show KB/s and MB/s when you hover. Drag the graphs into any order.

</td>
<td width="50%" valign="top">

### ⏺️ Recordings

Start one before you game or edit, then see how CPU, GPU and memory peaked. Press **Monitor** on an app to follow it too. Recording goes on with the window closed.

### 🌗 Day and night

Follows Windows, or stays on the one you pick.

### 🔍 The rest

Startup apps, every process with its PID, and Windows services.

</td>
</tr>
</table>

<table>
<tr>
<td width="50%"><img src="docs/screenshots/recording-dark.webp" alt="A finished recording with the peak and average use of CPU, GPU, memory, disk, network and one monitored app"><div align="center"><sub>A recorded gaming session</sub></div></td>
<td width="50%"><img src="docs/screenshots/performance-dark.webp" alt="The memory graph with used and total memory and details below"><div align="center"><sub>Memory, with the total always in view</sub></div></td>
</tr>
</table>

<div align="center">
<img src="docs/screenshots/processes-light.webp" alt="The Processes screen in day mode" width="900">
<br><sub>Day mode</sub>
</div>

## Why it's fast

A small background process waits for the shortcut. The interface only exists while the window is open, and nothing is measured in the meantime unless you're recording.

Measured on the development laptop with about 500 processes running:

|                              |              |
| ---------------------------- | ------------ |
| Shortcut to usable list      | 0.5 to 0.7 s |
| Reading every process        | about 15 ms  |
| CPU use with the window open | 0.3%         |
| Memory while closed          | 6 to 14 MB   |

On a PC that's at 100% CPU it usually opens within 2 seconds, but it can take longer.

## Getting it

There are no downloads yet, so build it from source. You need [Rust](https://rustup.rs/), [Bun](https://bun.sh) and the [Visual Studio C++ Build Tools](https://v2.tauri.app/start/prerequisites/).

```bash
bun install
bun run tauri build
```

The installer ends up in `target/release/bundle/nsis`. It installs for your user only and needs no admin rights.

Then turn on **Settings → Start with Windows**, so the shortcut always works.

### Keyboard shortcuts

| Key                                             | Action                          |
| ----------------------------------------------- | ------------------------------- |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Esc</kbd> | Open STM from anywhere          |
| <kbd>Ctrl</kbd>+<kbd>F</kbd>                    | Search                          |
| <kbd>Delete</kbd>                               | End the selected app or process |
| <kbd>Esc</kbd>                                  | Clear the selection             |

## Safety

- **It won't end processes Windows needs to run**, even as administrator.
- **Startup apps and services are view-only.**
- **Nothing leaves your PC.** There's no account, no telemetry and no network access.

## FAQ

<details>
<summary><b>Why is the Network column empty?</b></summary>

Windows only shares network use per app with administrators. Use **Settings → Restart as administrator** to see it. Your total network use works either way.
</details>

<details>
<summary><b>Why does Ctrl+Shift+Esc sometimes open the old Task Manager?</b></summary>

Windows doesn't let a normal app see key presses while an administrator app is in front. Running STM as administrator fixes that. It also happens when STM isn't running.
</details>

<details>
<summary><b>How do I get the Windows Task Manager back?</b></summary>

Turn off **Settings → Open with Ctrl+Shift+Esc**, or quit STM from the same screen. STM changes nothing in Windows itself.
</details>

<details>
<summary><b>Why does an app's disk use look higher than in Task Manager?</b></summary>

STM counts everything an app reads and writes, including data that doesn't come from a disk. The total at the top only counts your disks.
</details>

<details>
<summary><b>Where are my settings and recordings stored?</b></summary>

Settings are in `%APPDATA%\com.vexbyte.simpletaskmanager`, recordings in `%LOCALAPPDATA%\com.vexbyte.simpletaskmanager\recordings`.
</details>

## Development

```bash
bun install
bun run tauri dev      # run the app with hot reload
```

- `bun run dev` runs just the interface in a browser with made-up data. Add `?theme=dark` or `?theme=light` to the address to pick a theme.
- Checks: `bun run check`, `bun run typecheck` and `bun run test`, plus `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
- `cargo run --release -p system_monitor --example measure_sampling` shows how fast sampling is on your PC.
- [CLAUDE.md](CLAUDE.md) has the code rules and the project layout.

## License

Free to use, including at work: install it, use it, build it from source and modify it for yourself. Selling it, offering it as a service, redistributing it or reusing its code in other projects is not allowed without written permission. The source is public so you can see how it works and send improvements. It isn't open source. See [LICENSE](LICENSE) for the full terms.

## Credits

Built with [Tauri](https://tauri.app/), [React](https://react.dev/) and [TanStack](https://tanstack.com/).
