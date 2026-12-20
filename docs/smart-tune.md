# Smart Tune

Windows settings for gaming, chosen for your hardware. Each one is read back from Windows so you see what is really set.

## Apply all recommended

**What it does:** Turns on the low-risk settings recommended for this PC. The list is shown before anything changes.

**What it does not do:** Leaves out network, fullscreen, timer, background-app and privacy settings. Those stay your choice.

**Undo:** Revert all.

[See the code](https://github.com/infernoxc/ixc-pc-ready/tree/v2.0.0/src)

## Best optimize (one click)

**What it does:** Applies the settings with a measured or well-documented effect for this kind of PC: timer requests, scheduling, power plan and throttling (desktops), Game DVR off, network-card power saving off, quieter background services, browsers that fully close, and memory settings for 16 GB or more. Each one is checked afterwards.

**What it does not do:** Nothing that trades away security (no Defender, Firewall, UAC, VBS or anti-cheat changes), no HPET or page-file tricks that measure worse, and nothing that needs judging per PC (those stay as optional switches).

**Undo:** Switch any setting off, or Revert all.

**Exact change:**

```
See each setting's own entry
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/tree/v2.0.0/src)

## DNS speed test

**What it does:** Times Cloudflare, Google, Quad9, OpenDNS and your current DNS from your connection, and can switch to the one you pick.

**What it does not do:** Does not lower in-game ping or raise download speed. Nothing changes until you choose a server.

**Undo:** Put back restores your previous DNS.

**Exact change:**

```
Network adapter DNS server list, set through Windows (Win32_NetworkAdapterConfiguration.SetDNSServerSearchOrder), then the DNS cache is cleared.
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/tree/v2.0.0/src)

## For your hardware (manual steps)

**What it does:** Advice that only the BIOS or a driver can do.

**What it does not do:** The app does not change any of these.

[See the code](https://github.com/infernoxc/ixc-pc-ready/tree/v2.0.0/src)

## History

**What it does:** Every change this app has made, newest first.

**What it does not do:** It is a record only.

[See the code](https://github.com/infernoxc/ixc-pc-ready/tree/v2.0.0/src)

## Profiles

**What it does:** One click turns on a set of settings: Safe, Balanced, Gaming, Streaming, Competitive, Heavy games, Low-end PC or Laptop.

**What it does not do:** A profile does not include anything this app marks as your choice only, and does not overclock.

**Undo:** Revert all.

[See the code](https://github.com/infernoxc/ixc-pc-ready/tree/v2.0.0/src)

## Virtual memory

**What it does:** Sets the size of the Windows page file. A table shows the suggested size for each amount of RAM. Fill in only types the numbers; Apply these sizes, Use recommended and Let Windows manage save them and tell you the result.

**What it does not do:** Does not add FPS and is not a replacement for RAM. It helps avoid out-of-memory crashes. Needs a restart.

**Undo:** Reset, or choose Let Windows manage.

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management
    PagingFiles = C:\pagefile.sys <start MB> <maximum MB>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/tree/v2.0.0/src)

## No old 8.3 short file names on new files

**What it does:** NTFS still creates a second DOS-style name (PROGRA~1) for every new file. Nothing modern needs it; turning it off makes creating files, such as shader caches and game updates, a little faster. Existing short names are kept.

**What it does not do:** Does not remove short names that already exist. Very old 16-bit installers may need them.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Control\FileSystem
    NtfsDisable8dot3NameCreation = 1 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L448)

## Turn off activity history upload

**What it does:** Stops Windows recording the apps and files you open and syncing that history to Microsoft.

**What it does not do:** Does not delete history already stored in your Microsoft account.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SOFTWARE\Policies\Microsoft\Windows\System
    PublishUserActivities = 0 (DWORD)
HKLM\SOFTWARE\Policies\Microsoft\Windows\System
    UploadUserActivities = 0 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L485)

## Turn off the advertising ID

**What it does:** Stops apps using one ID to track you for ads.

**What it does not do:** Does not block ads. It only stops apps sharing one tracking ID. No FPS effect.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo
    Enabled = 0 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L473)

## Stop Store apps running in the background

**What it does:** Frees RAM and CPU used by apps you are not looking at.

**What it does not do:** Does not close desktop programs such as Discord or Steam. Some Store apps will stop sending notifications, so it is your choice.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications
    GlobalUserDisabled = 1 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L369)

## No web results in Start search

**What it does:** Start search stops sending what you type to Bing. It only searches your PC and apps.

**What it does not do:** Does not stop your browser from searching the web. No FPS effect.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKCU\Software\Policies\Microsoft\Windows\Explorer
    DisableSearchBoxSuggestions = 1 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L472)

## Browsers close completely when you close them

**What it does:** Brave, Chrome and Edge keep running in the background after you close the last window (and Edge pre-loads itself at sign-in). This uses the browsers' official policies so they fully exit and free their RAM before you play. Your browser may say 'managed by your organization' because of this policy; that only means a policy is set.

**What it does not do:** Does not change your browser settings, tabs or sign-ins. The browser may show 'managed by your organization'.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SOFTWARE\Policies\BraveSoftware\Brave
    BackgroundModeEnabled = 0 (DWORD)
HKLM\SOFTWARE\Policies\Google\Chrome
    BackgroundModeEnabled = 0 (DWORD)
HKLM\SOFTWARE\Policies\Microsoft\Edge
    BackgroundModeEnabled = 0 (DWORD)
HKLM\SOFTWARE\Policies\Microsoft\Edge
    StartupBoostEnabled = 0 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L427)

## Stop Windows installing sponsored apps

**What it does:** Blocks the consumer experience that adds Candy Crush and similar apps after updates and for new accounts.

**What it does not do:** Does not remove apps already installed. No FPS effect.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SOFTWARE\Policies\Microsoft\Windows\CloudContent
    DisableWindowsConsumerFeatures = 1 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L483)

## Turn off Windows Copilot

**What it does:** Hides the Copilot button and stops it opening. Remove the app itself on the Debloat page.

**What it does not do:** Does not uninstall the Copilot app (use Debloat for that). No effect on game performance worth counting.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKCU\Software\Policies\Microsoft\Windows\WindowsCopilot
    TurnOffWindowsCopilot = 1 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L470)

## Higher priority for the input and window system (CSRSS)

**What it does:** CSRSS is the Windows process that handles mouse, keyboard and window messages for every app. Giving it high CPU and I/O priority keeps input handling ahead of background work when the CPU is busy. Windows protects the process itself, so this uses the documented per-program priority setting (Image File Execution Options) that Windows reads when CSRSS starts.

**What it does not do:** Does not touch the CSRSS process directly (Windows protects it) and does not raise any game's priority. The gain shows mostly when the CPU is fully busy.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\csrss.exe\PerfOptions
    CpuPriorityClass = 4 (DWORD)
HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\csrss.exe\PerfOptions
    IoPriority = 3 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L410)

## Turn off Xbox Game Bar background capture

**What it does:** Stops the hidden recorder that costs frames. OBS is not affected.

**What it does not do:** Does not affect OBS or other recorders. You lose the Windows 'record last 30 seconds' feature.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKCU\System\GameConfigStore
    GameDVR_Enabled = 0 (DWORD)
HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR
    AppCaptureEnabled = 0 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L365)

## Full shutdown instead of Fast Startup

**What it does:** Fast Startup keeps stale driver state between sessions, a known source of odd crashes. A real shutdown starts clean.

**What it does not do:** Does not delete anything. Start-up from a full shutdown can take a few seconds longer.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power
    HiberbootEnabled = 0 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L370)

## Fullscreen optimizations off (all games)

**What it does:** Makes games use true fullscreen instead of Windows' windowed trick, which can add a little input delay. Set per game on the App Profiles page too.

**What it does not do:** Does not change resolution or refresh rate. Alt+Tab can be slower, so it is your choice and not part of Apply all recommended.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKCU\System\GameConfigStore
    GameDVR_FSEBehaviorMode = 2 (DWORD)
HKCU\System\GameConfigStore
    GameDVR_HonorUserFSEBehaviorMode = 1 (DWORD)
HKCU\System\GameConfigStore
    GameDVR_DXGIHonorFSEWindowsCompatible = 1 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L395)

## No Game Bar pop-ups

**What it does:** Stops the Game Bar start-up panel and the controller button from opening the overlay in the middle of a match.

**What it does not do:** Does not uninstall the Game Bar. Win+G still opens it.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKCU\Software\Microsoft\GameBar
    ShowStartupPanel = 0 (DWORD)
HKCU\Software\Microsoft\GameBar
    UseNexusForGameBarEnabled = 0 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L391)

## Windows Game Mode on

**What it does:** Lets Windows focus resources on the running game and pause driver and update installs.

**What it does not do:** Does not close apps or change game settings.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKCU\Software\Microsoft\GameBar
    AutoGameModeEnabled = 1 (DWORD)
HKCU\Software\Microsoft\GameBar
    AllowAutoGameMode = 1 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L361)

## Games get high scheduling priority

**What it does:** Tells the multimedia scheduler to give games top GPU and CPU priority.

**What it does not do:** Only affects games that register with the Windows multimedia scheduler. Does not guarantee more FPS.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games
    GPU Priority = 8 (DWORD)
HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games
    Priority = 6 (DWORD)
HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games
    Scheduling Category = "High" (text)
HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games
    SFIO Priority = "High" (text)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L348)

## Hardware-accelerated GPU scheduling on

**What it does:** Lets the graphics card manage its own work queue instead of the CPU. On recent cards it can lower latency a little and is needed for frame generation; on some driver versions it causes stutter. Test your games after turning it on. Takes effect after a restart.

**What it does not do:** Does not change your driver. Some driver versions stutter with it: switch it off again if that happens.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers
    HwSchMode = 2 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L451)

## Smaller mouse and keyboard input buffers

**What it does:** Windows keeps room for 100 queued mouse and keyboard events by default. A smaller buffer (32) means events are handed over sooner. 32 still has room for 8000 Hz mice. Takes effect after a restart.

**What it does not do:** Does not change mouse DPI, polling rate or sensitivity. Takes effect after a restart.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Services\mouclass\Parameters
    MouseDataQueueSize = 32 (DWORD)
HKLM\SYSTEM\CurrentControlSet\Services\kbdclass\Parameters
    KeyboardDataQueueSize = 32 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L416)

## Stop writing 'last opened' times to files

**What it does:** Every time a file is read, NTFS also writes the time it was opened. Games read thousands of files; this skips that extra write (Windows' own 'system managed, off' setting).

**What it does not do:** Does not change file contents or dates you see as 'modified'. Some backup tools that rely on 'last opened' lose that information.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Control\FileSystem
    NtfsDisableLastAccessUpdate = -2147483647 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L447)

## Turn off Automatic Maintenance

**What it does:** Windows runs disk checks, defrag/TRIM and update work when it thinks the PC is idle, which can start in the middle of a game while you stand still. If you turn this off, run the SSD TRIM item on the Clean page now and then (or schedule the routine clean).

**What it does not do:** Does not stop Windows Update by itself. Automatic TRIM and defrag stop too, so run SSD TRIM on the Clean page now and then.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Schedule\Maintenance
    MaintenanceDisabled = 1 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L426)

## Mouse acceleration off

**What it does:** Makes aim consistent: the same hand movement always moves the cursor the same distance. Applies after you sign out and in.

**What it does not do:** Does not change your mouse DPI or in-game sensitivity. Games with raw input already ignore Windows acceleration.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKCU\Control Panel\Mouse
    MouseSpeed = "0" (text)
HKCU\Control Panel\Mouse
    MouseThreshold1 = "0" (text)
HKCU\Control Panel\Mouse
    MouseThreshold2 = "0" (text)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L372)

## Message-signalled interrupts for the graphics card and network adapter

**What it does:** Devices can signal the CPU with old shared interrupt lines or with MSI messages. MSI has less overhead and no sharing, which lowers DPC latency. Most modern cards already use MSI; this switches on any that support it but are not using it. Takes effect after a restart.

**What it does not do:** Does not change devices that do not support MSI. Restart needed. If a device misbehaves afterwards, switch it off.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L455)

## TCP no-delay on your active network adapter

**What it does:** Sends small TCP packets immediately instead of waiting to bundle them. Helps TCP traffic such as game lobbies and voice chat. Games that use UDP (most shooters) are not affected, so the gain is small.

**What it does not do:** Does not affect UDP traffic, which most shooters use, so do not expect lower ping in them.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L402)

## Remove network throttling

**What it does:** Stops Windows limiting network packets while media plays, which keeps ping steadier.

**What it does not do:** Does not lower your ping to the game server. On some PCs it can cause audio crackle, so it is not part of Apply all recommended.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile
    NetworkThrottlingIndex = -1 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L346)

## Turn off network adapter power saving

**What it does:** Energy Efficient Ethernet and Green Ethernet let the network card nap between packets; waking it up adds small latency spikes. This also stops Windows switching the adapter off to save power. The adapter restarts its connection for a second when you apply it.

**What it does not do:** Does not change your connection speed or IP settings. The adapter reconnects for a second.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L463)

## Keep Windows' own code in RAM

**What it does:** Tells Windows not to move its kernel and drivers out to the page file. With 16 GB or more there is room for it, and it removes rare hitches when Windows has to read its own code back from disk. Takes effect after a restart.

**What it does not do:** Does not turn off the page file. Uses a little more RAM. Restart needed.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management
    DisablePagingExecutive = 1 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L435)

## Turn off the Program Compatibility Assistant

**What it does:** Stops the background service that watches every program you start for old-Windows problems and shows 'this program might not have installed correctly' pop-ups.

**What it does not do:** Does not block old programs from running. You lose the 'run with recommended settings' pop-up.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SOFTWARE\Policies\Microsoft\Windows\AppCompat
    DisablePCA = 1 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L425)

## Ultimate Performance power plan

**What it does:** Keeps the CPU from down-clocking between frames. Best for a desktop that stays plugged in.

**What it does not do:** Does not overclock. It uses more power at idle. Skipped on laptops.

**Undo:** Switch it off: the plan you had before is made active again.

**Exact change:**

```
powercfg /duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61   (only if the plan is missing)
powercfg /setactive <the Ultimate Performance plan>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L385)

## Foreground boost for games

**What it does:** Gives the app you are using longer CPU time slices than background tasks.

**What it does not do:** Does not overclock and does not set any one app to High. The gain is small and mostly felt when the CPU is busy.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Control\PriorityControl
    Win32PrioritySeparation = 38 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L344)

## Turn off power throttling

**What it does:** Stops Windows slowing apps it thinks are in the background, such as OBS while you game.

**What it does not do:** Does not raise the CPU's maximum speed. Skipped on laptops because it uses more battery.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerThrottling
    PowerThrottlingOff = 1 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L354)

## Turn off Recall and AI data analysis

**What it does:** Stops Windows taking snapshots of your screen for AI search. Only exists on newer Windows 11 builds; harmless elsewhere.

**What it does not do:** Does not delete anything on your disk. No FPS effect.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsAI
    DisableAIDataAnalysis = 1 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L471)

## No delay for startup apps

**What it does:** Windows waits about 10 seconds after sign-in before starting your startup apps; this removes the wait.

**What it does not do:** Does not make games faster. It only changes how soon startup apps open after sign-in.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize
    StartupDelayInMSec = 0 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L359)

## No app suggestions, tips or ads in Windows

**What it does:** Stops Start menu suggestions, lock-screen tips, silently installed sponsored apps and the welcome pop-ups.

**What it does not do:** Does not remove apps already installed. No FPS effect.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager
    SystemPaneSuggestionsEnabled = 0 (DWORD)
HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager
    SilentInstalledAppsEnabled = 0 (DWORD)
HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager
    SoftLandingEnabled = 0 (DWORD)
HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager
    SubscribedContent-338388Enabled = 0 (DWORD)
HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager
    SubscribedContent-338389Enabled = 0 (DWORD)
HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager
    SubscribedContent-310093Enabled = 0 (DWORD)
HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager
    SubscribedContent-353698Enabled = 0 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L474)

## Fewer service host processes

**What it does:** Since Windows 10 1703 every service runs in its own svchost process when the PC has more than 3.5 GB of RAM. Setting the split threshold to the amount of RAM in this PC groups them again, which means dozens fewer processes and a little less RAM and CPU overhead. Takes effect after a restart.

**What it does not do:** Does not disable any service. Restart needed.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Control
    SvcHostSplitThresholdInKB = 33554432 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L441)

## Reserve less CPU for background media

**What it does:** Windows holds back 20% of the CPU for background media tasks; this lowers it to 10%.

**What it does not do:** Does not stop music or video playing in the background. Gain is small.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile
    SystemResponsiveness = 10 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L345)

## No tailored experiences from diagnostic data

**What it does:** Stops Windows using your diagnostic data to pick tips and ads for you.

**What it does not do:** Does not turn off diagnostic data itself.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKCU\Software\Microsoft\Windows\CurrentVersion\Privacy
    TailoredExperiencesWithDiagnosticDataEnabled = 0 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L490)

## Lowest diagnostic data (telemetry)

**What it does:** Sets Windows to send only the minimum required diagnostic data. On Pro, Education and Enterprise this is 'Security' (off); on Home Windows treats it as 'Required'.

**What it does not do:** Does not turn off Windows Update or Defender. Some Windows Insider features need more data.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection
    AllowTelemetry = 0 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L489)

## Honour game timer requests

**What it does:** Lets games ask for a finer system timer (0.5 ms) and keep it. Needs Windows 11 build 22621 or newer; harmless on older builds.

**What it does not do:** Does not force a faster timer by itself, it only lets games ask for one. Uses a little more power.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\kernel
    GlobalTimerResolutionRequests = 1 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L400)

## Fewer animations and no transparency

**What it does:** Window animations and taskbar effects cost a little GPU and CPU. Useful on weak PCs and integrated graphics. Takes effect after sign-out.

**What it does not do:** Does not change your wallpaper, theme colour or game graphics. The gain is only noticeable on weak PCs.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKCU\Control Panel\Desktop\WindowMetrics
    MinAnimate = "0" (text)
HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced
    TaskbarAnimations = 0 (DWORD)
HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize
    EnableTransparency = 0 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L377)

## Turn off Windows Error Reporting uploads

**What it does:** Stops Windows collecting and uploading crash reports in the background after a program crashes. The Crash Center still works, because it reads the event log.

**What it does not do:** Does not hide crashes: the Crash Center still reads the event log. You stop sending reports to Microsoft.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SOFTWARE\Microsoft\Windows\Windows Error Reporting
    Disabled = 1 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L424)

## Turn off Widgets and the news feed

**What it does:** Removes the Widgets board that runs web content in the background.

**What it does not do:** Does not uninstall the Widgets package.

**Undo:** Switch it off: the value you had before is written back (or removed if there was none).

**Exact change:**

```
HKLM\SOFTWARE\Policies\Microsoft\Dsh
    AllowNewsAndInterests = 0 (DWORD)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/tune.rs#L484)

