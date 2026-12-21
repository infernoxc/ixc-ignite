<a href="https://github.com/infernoxc/ixc-ignite/releases/latest/download/IXC-Ignite.exe"><img src="https://raw.githubusercontent.com/infernoxc/ixc-ignite/main/docs/download.svg" width="360" alt="Download IXC Ignite"></a>

## IXC Ignite 2.0.2

A native **Rust** application: one file, no .NET, no Electron.

- **New home:** the project is now `github.com/infernoxc/ixc-ignite`. Old `ixc-pc-ready` links and 1.x auto-updates keep working (GitHub forwards them).
- **2.0.1:** updating from 1.x also removes the old *IXC PC Ready* icon from your own Desktop and Start Menu.

### What 2.0 brings

**IXC PC Ready is now IXC Ignite**, rebuilt from scratch in Rust: one fast native program, about 0.1% CPU and 110 MB RAM while open.

**Download:** [IXC-Ignite.exe](https://github.com/infernoxc/ixc-ignite/releases/latest/download/IXC-Ignite.exe) (one file, Windows 10 and 11, 64-bit). Double-click it, click **Yes** to install.

Already on 1.x? Press **Check for update**: it updates itself to IXC Ignite, keeps all your settings and backups, and replaces the old icons. (`IXC-PC-Ready.exe` in this release is the same program under the old name, so 1.x can update itself.)

**New**
- **Quick Setup**: pick how you use the PC, tick what you want, press Apply.
- **Game Boost** (was Game Mode): best mode per game (26 game profiles), finest system timer while you play, network priority (DSCP 46) for the game, high-performance GPU, standby-memory cleaner when RAM runs low, and one-click best in-game settings for PUBG, Fortnite and VALORANT, each with Reset.
- **Smart Tune**: 40 settings with real effect sizes, one-click **Best optimize** and an optimization score.
- **Game Overlays**: each overlay in its own box with what stops working if you block it. RivaTuner, OBS capture and the Steam shader cache are locked on.
- **Install Apps**: 58 apps gamers need in one click, through winget.
- Clean, Debloat, Startup, Installed Apps (with leftover finder), Updates, Taskbar and Crash Center rebuilt.
- **Restore points are your choice** and only for tuning changes (ask, always or never). Cleaning, Game Boost and installs never make one.
- Every option explains what it does, what it does not do, how to undo it and links to its exact line of code.

**Tested** on every change on two clean Windows machines: unit tests, a click test of every page at four window sizes (including snapped to half the screen), three rounds of the functional test and two rounds of the apply-everything-then-reset clean-machine test.
