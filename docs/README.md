# What IXC Ignite does to your PC

Every option in the app has a **What exactly does this do?** box. It says what the option does, what it does not do, how to undo it, the exact change (registry values, commands), and links to the line of code that does it. These pages are generated from the same text (`IXC-Ignite.exe --helpdump docs`).

| Page in the app | |
|---|---|
| [Dashboard](dashboard.md) | |
| [Game Boost](game-boost.md) | modes, options and the services it pauses |
| [Smart Tune](smart-tune.md) | every setting with its exact change |
| [App Profiles](app-profiles.md) | |
| [Game Overlays](game-overlays.md) | |
| [Processes](processes.md) | |
| [Clean and Optimize](clean.md) | every item |
| [Debloat](debloat.md) | every app and service |
| [Startup and Services](startup.md) | |
| [Taskbar](taskbar.md) | |
| [Crash Center](crash-center.md) | |
| [Install Apps](install.md) | |
| [Updates](updates.md) | |
| [Installed Apps](installed-apps.md) | |
| [Settings and About](settings.md) | |

## Safety net

- Every setting the app changes is saved first. The **Reset** buttons write the saved value back.
- **Restore points are your choice.** Before the first tuning change of a session (Smart Tune, App Profiles, Debloat, Startup, page file, DNS) the app asks whether to make one, or always / never makes one, as you set in Settings. Cleaning, Game Boost, overlays, the taskbar and app installs never make one.
- A reset cannot bring back deleted temporary files, reinstall a removed app by itself, or undo an installed update.

## How this is tested

On every change GitHub builds the app on two clean Windows machines and runs the unit tests, a headless click test of every page at four window sizes, three rounds of the functional test and two rounds of the clean-machine test (turn everything on, reset it, compare Windows before and after) ([the runs](https://github.com/infernoxc/ixc-pc-ready/actions)). A test machine is not your PC: hardware, drivers and Windows editions differ.
