<div align="center">

<img src="docs/logo.png" width="140" alt="IXC Ignite logo">

# IXC Ignite

**A free, open-source game booster and PC toolkit for Windows gamers and streamers, written in Rust.**<br>
Made by [InFerNoxC](https://github.com/infernoxc). Formerly *IXC PC Ready*.

<a href="https://github.com/infernoxc/ixc-ignite/releases/latest"><img src="https://img.shields.io/github/v/release/infernoxc/ixc-ignite?label=newest%20version&color=ff621f" alt="Newest version"></a>
<img src="https://img.shields.io/badge/built%20with-Rust-dea584?logo=rust&logoColor=white" alt="Built with Rust">
<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4?logo=windows&logoColor=white" alt="Windows 10 and 11">
<a href="https://github.com/infernoxc/ixc-ignite/actions"><img src="https://github.com/infernoxc/ixc-ignite/actions/workflows/release.yml/badge.svg?branch=main" alt="Build and test"></a>

<a href="https://github.com/infernoxc/ixc-ignite/releases/latest/download/IXC-Ignite.exe"><img src="docs/download.svg" width="440" alt="Download IXC Ignite"></a>

[All versions and checksums](https://github.com/infernoxc/ixc-ignite/releases) | [Every option explained](docs/README.md)

</div>

## Install in 3 steps

1. Press **Download** above. You get one file, **`IXC-Ignite.exe`** (about 14 MB, nothing else needed).
2. Double-click it and click **Yes** when Windows asks for permission.
3. Click **Yes** on the install question. It goes to `C:\Program Files\InFerNoxC\IXC Ignite` with a Desktop and Start Menu icon.

Already have IXC PC Ready 1.x? It updates itself to IXC Ignite, keeps all your settings and backups, and removes the old icons.

**You need:** Windows 10 or 11, 64-bit.

> **"Windows protected your PC"?** The app is not code-signed yet. Click **More info**, then **Run anyway**. The full source is here and every release has a `.sha256` file to check the download.

## What it does

Start on **Quick Setup**: pick how you use the PC (competitive, gaming and streaming, big open-world games, laptop), tick what you want and press Apply. Everything can be undone later from its own page.

| Page | What it does |
|---|---|
| **Game Boost** | Finds your game the moment it starts and picks the best mode for it (26 games have their own profile). Holds the finest system timer, raises the game's priority and network priority (DSCP 46), sets the high-performance GPU, pauses update services, closes the apps you choose, cleans standby memory when RAM runs low, and logs every step. Everything goes back when the game closes. |
| **Smart Tune** | 40 proven Windows settings in groups, each with its real effect size, risk, the exact registry change and a link to the code. One-click **Best optimize** and levels (Safe, Balanced, Gaming, Streaming, Competitive, Heavy games, Low-end, Laptop). DNS speed test and virtual memory sizing. |
| **Dashboard** | Live CPU, GPU, RAM, VRAM and disk load with a two-minute chart, temperatures (CPU via MSI Afterburner or HWiNFO), an optimization score, your hardware, and findings worth checking. |
| **Game Overlays** | Each overlay in its own box (RivaTuner, OBS capture, Steam, Discord, Epic, EA, Ubisoft, GOG, Overwolf, Medal, Rockstar...) with what stops working if you block it. RTSS, OBS capture and the Steam shader cache are locked so they are never blocked by mistake. |
| **App Profiles** | CPU and disk priority, graphics card and fullscreen optimizations per app, written into Windows so they last without this app. |
| **Clean & Optimize** | Temp files, shader caches, logs, dumps, browser caches, update caches, Recycle Bin, standby memory and SSD TRIM, with sizes first and an optional weekly schedule. |
| **Debloat** | Remove Windows apps most gamers never use and switch off services, each with its risk. Reinstall from the Store any time. |
| **Startup & Services** | Everything that starts with Windows with an on/off switch. Security, drivers, audio, network and anti-cheat entries are locked. |
| **Install Apps** | One-click installs of 58 apps gamers need (runtimes, launchers, game tools, streaming, chat, browsers, utilities) from the publishers' own installers through winget. |
| **Updates** | Every installed app checked through winget, updated with live output; driver ages with links to the makers. |
| **Installed Apps** | Uninstall with the app's own uninstaller, then find the leftovers (moved to the Recycle Bin, registry backed up first). |
| **Taskbar** | Position, search, grouping, clock seconds, auto-hide, colour and ready-made styles. |
| **Crash Center** | 30 days of Windows logs explained in plain words, with a report you can save. |
| **Processes** | Every running program with its own CPU, GPU, RAM and VRAM use. |

## Safety

- **Nothing changes until you press a button or switch on an automatic option.**
- Every change saves the original value first and has a **Reset**; *Settings > Reset everything this app changed* puts it all back.
- **Restore points are your choice:** before the first *tuning* change of a session the app asks (or always / never, as you set). Cleaning, Game Boost, overlays, the taskbar and installs never make one.
- Defender, Firewall, UAC and anti-cheat are never turned off. Priority settings are never written for anti-cheat programs. Your game, OBS and Discord are never closed.
- No account, no telemetry. Network use: the update check against GitHub, winget when you use Install/Updates, and the DNS test when you start it.
- Reset cannot bring back deleted temporary files or reinstall a removed app by itself.

## How it is tested

Every push is built and tested on two clean Windows machines on GitHub ([the runs](https://github.com/infernoxc/ixc-ignite/actions)):

- unit tests, including checks that no two pages ever own the same Windows value;
- a headless click test that opens every page at four window sizes (full, snapped to half the screen, the smallest size and full HD) and presses the safe buttons, and checks that a tuning change asks about a restore point and that *Cancel* changes nothing;
- the functional test, three rounds (apply and revert in a sandbox key, network priority, timer, game settings writer, cleaner);
- the clean-machine test, twice: turns on every Smart Tune setting, disables every listed service and changes every taskbar item, resets them all, and compares Windows before and after.

Run them yourself: `IXC-Ignite.exe --selftest` (read only) and `IXC-Ignite.exe --functest`.

## Built in Rust

IXC Ignite is a native Rust program (egui for the interface, the `windows` crate for Windows APIs): one 14 MB file, no .NET, no Electron, no installer runtime, about 0.1% CPU and 110 MB RAM while open.

## Build from source

Install [Rust](https://rustup.rs) on Windows, then:

```
cargo build --release
```

The program is `target\release\IXC-Ignite.exe`. `cargo test` runs the tests. The old C# 1.x code is kept in `legacy-cs/`.

## Licence

MIT, see [LICENSE](LICENSE). Copyright (c) 2026 InFerNoxC.
