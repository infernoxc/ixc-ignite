# Game Boost

One switch before you play. Finds your game the moment it starts, picks the best mode for it, frees the PC, holds a finer system timer, cleans standby memory when RAM runs low and marks the game's network traffic as high priority. Every step is written to the live log.

## Game settings preset (highest frame rate)

**What it does:** Writes the lowest quality settings into the game's own settings file while the game is closed, keeping the render scale at 100% so players stay sharp.

**What it does not do:** Changes how the game looks. Only offered for games whose settings file is a plain text file. The game can still save your own choices afterwards.

**Undo:** Reset preset puts the original file back (kept in the app's data folder).

**Exact change:**

```
The [ScalabilityGroups] section of the game's GameUserSettings.ini
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/boost.rs#L342)

## Best settings for this game

**What it does:** Applies the per-program settings that suit the game: CPU and disk priority High (skipped for Vanguard, Ricochet, EAC and BattlEye games), High performance graphics, fullscreen optimizations off, and network priority.

**What it does not do:** Windows applies them every time the game starts, even when this app is closed. Nothing inside the game folder is touched.

**Undo:** Reset on the same game.

**Exact change:**

```
Image File Execution Options\<game>.exe\PerfOptions, DirectX UserGpuPreferences, AppCompatFlags Layers, QoS policy
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/boost.rs#L411)

## Finer system timer while you play

**What it does:** Asks Windows for its finest timer (0.5 ms instead of 15.6 ms) for the length of the session. Measured to make frame pacing and input more even.

**What it does not do:** On Windows 11 a game only benefits when Smart Tune's 'Honour game timer requests' is on. Uses a little more power while it is held.

**Undo:** Released automatically when Game Boost ends or the app closes.

**Exact change:**

```
NtSetTimerResolution(5000, TRUE) at start, (…, FALSE) at the end
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/boost.rs#L93)

## Refresh-rate check

**What it does:** Warns when your main screen runs below the highest refresh rate it offers at its resolution.

**What it does not do:** Does not change the display mode itself.

**Exact change:**

```
EnumDisplaySettings (read only)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/boost.rs#L215)

## Network priority for games (DSCP 46)

**What it does:** Adds a Windows QoS policy that marks the game's packets 'expedited'. Routers that honour DSCP (most gaming routers and many ISP boxes with QoS on) send them before downloads and streams.

**What it does not do:** Does not lower ping to the server and does nothing on routers that ignore DSCP. It never slows anything down.

**Undo:** Reset network priority on the Game Boost page, or Reset everything.

**Exact change:**

```
HKLM\SOFTWARE\Policies\Microsoft\Windows\QoS\IXC Ignite <game>
    Application Name = <game>.exe, DSCP Value = 46, Throttle Rate = -1
HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\QoS
    Do not use NLA = 1   (needed outside a company domain)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/boost.rs#L163)

## Standby-memory cleaner

**What it does:** While Game Boost is on, if free RAM drops under the threshold, Windows' cached (standby) memory is released so the game does not stutter while Windows frees it at a bad moment. At most once a minute; never while OBS runs.

**What it does not do:** Open apps keep their memory. It does nothing on PCs with plenty of free RAM.

**Undo:** Switch it off in the Game Boost options.

**Exact change:**

```
NtSetSystemInformation(SystemMemoryListInformation, MemoryPurgeStandbyList)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/boost.rs#L130)

## End automatically when the game closes

**What it does:** Restores services and notifications shortly after the game exits.

**What it does not do:** Does not reopen apps that were closed.

**Undo:** Switch it off.

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L364)

## Start automatically when a game is detected

**What it does:** Starts the chosen mode when a known game opens.

**What it does not do:** Does not close apps when started this way unless the next switch is also on.

**Undo:** Switch it off.

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L417)

## Close apps when auto-started

**What it does:** Lets an automatic start also close the apps in your list.

**What it does not do:** Does not save your work in those apps.

**Undo:** Switch it off.

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L646)

## Prefer the high-performance GPU

**What it does:** Writes the Windows graphics preference 'High performance' for the game.

**What it does not do:** Does not overclock or change driver settings. Only matters with two graphics chips.

**Undo:** App Profiles: set Graphics card back to Not set.

**Exact change:**

```
HKCU\Software\Microsoft\DirectX\UserGpuPreferences
    <game .exe path> = GpuPreference=2;
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L99)

## Let Process Lasso handle priorities

**What it does:** Leaves CPU priorities alone when Process Lasso is running.

**What it does not do:** Does not change Process Lasso.

**Undo:** Switch it off.

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L191)

## Use Streaming mode when OBS is open

**What it does:** Switches Competitive and Heavy to the gentler Streaming mode if OBS is running.

**What it does not do:** Does not change any OBS setting.

**Undo:** Switch it off.

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L188)

## Raise the game's CPU priority

**What it does:** Sets the running game to High priority.

**What it does not do:** Never Realtime, and never touches anti-cheat. Lasts only while the game runs.

**Undo:** Switch it off.

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L100)

## Free memory when starting

**What it does:** Releases cached (standby) memory, only when free RAM is under 2 GB.

**What it does not do:** Does not empty the memory of open apps. Skipped while OBS runs. Usually does nothing on 16 GB or more.

**Undo:** Nothing to undo.

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L98)

## Auto (best per game)

**What it does:** Uses the profile of the game that starts: Competitive for shooters and esports, Heavy games for big open worlds, Streaming when OBS is open.

**What it does not do:** Unknown games get Competitive.

**Undo:** Pick another mode.

**Exact change:**

```
Profiles: see the list in boost.rs
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L70)

## Background Intelligent Transfer

**What it does:** Stops background downloads that compete with your game's network traffic.

**What it does not do:** Only stops it while Game Boost is on. Its start type is not changed and it is never deleted. Services that depend on it may stop with it.

**Undo:** Stop Game Boost, or restart the PC.

**Exact change:**

```
Service Control Manager: stop "BITS" (when the session starts), start "BITS" (when it ends)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L61)

## Connected User Experiences and Telemetry

**What it does:** Stops telemetry uploads.

**What it does not do:** Only stops it while Game Boost is on. Its start type is not changed and it is never deleted. Services that depend on it may stop with it.

**Undo:** Stop Game Boost, or restart the PC.

**Exact change:**

```
Service Control Manager: stop "DiagTrack" (when the session starts), start "DiagTrack" (when it ends)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L47)

## Delivery Optimization

**What it does:** Stops Windows sharing update files over your network.

**What it does not do:** Only stops it while Game Boost is on. Its start type is not changed and it is never deleted. Services that depend on it may stop with it.

**Undo:** Stop Game Boost, or restart the PC.

**Exact change:**

```
Service Control Manager: stop "DoSvc" (when the session starts), start "DoSvc" (when it ends)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L47)

## Downloaded Maps Manager

**What it does:** Rarely needed; stops map updates.

**What it does not do:** Only stops it while Game Boost is on. Its start type is not changed and it is never deleted. Services that depend on it may stop with it.

**Undo:** Stop Game Boost, or restart the PC.

**Exact change:**

```
Service Control Manager: stop "MapsBroker" (when the session starts), start "MapsBroker" (when it ends)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L47)

## Print Spooler

**What it does:** Only pause this if you are not printing.

**What it does not do:** Only stops it while Game Boost is on. Its start type is not changed and it is never deleted. Services that depend on it may stop with it.

**Undo:** Stop Game Boost, or restart the PC.

**Exact change:**

```
Service Control Manager: stop "Spooler" (when the session starts), start "Spooler" (when it ends)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L65)

## SysMain (Superfetch)

**What it does:** Stops background memory prefetching.

**What it does not do:** Only stops it while Game Boost is on. Its start type is not changed and it is never deleted. Services that depend on it may stop with it.

**Undo:** Stop Game Boost, or restart the PC.

**Exact change:**

```
Service Control Manager: stop "SysMain" (when the session starts), start "SysMain" (when it ends)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L58)

## Windows Search indexer

**What it does:** Stops file indexing (disk and CPU use) while you play.

**What it does not do:** Only stops it while Game Boost is on. Its start type is not changed and it is never deleted. Services that depend on it may stop with it.

**Undo:** Stop Game Boost, or restart the PC.

**Exact change:**

```
Service Control Manager: stop "WSearch" (when the session starts), start "WSearch" (when it ends)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L57)

## Windows Error Reporting

**What it does:** Stops crash-report uploads during play.

**What it does not do:** Only stops it while Game Boost is on. Its start type is not changed and it is never deleted. Services that depend on it may stop with it.

**Undo:** Stop Game Boost, or restart the PC.

**Exact change:**

```
Service Control Manager: stop "WerSvc" (when the session starts), start "WerSvc" (when it ends)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L47)

## Windows Update

**What it does:** Pauses update downloads until the session ends (it is started again afterwards).

**What it does not do:** Only stops it while Game Boost is on. Its start type is not changed and it is never deleted. Services that depend on it may stop with it.

**Undo:** Stop Game Boost, or restart the PC.

**Exact change:**

```
Service Control Manager: stop "wuauserv" (when the session starts), start "wuauserv" (when it ends)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/game.rs#L62)

