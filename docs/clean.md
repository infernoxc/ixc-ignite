# Clean and Optimize

Deletes the temporary files and caches you tick, frees cached memory and runs SSD TRIM.

## App caches (Discord, Steam browser, Teams)

**What it does:** Deletes web caches these apps rebuild.

**What it does not do:** Does not sign you out or delete messages. Files in use are skipped.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
%APPDATA%\discord\Cache, Code Cache, GPUCache; %LOCALAPPDATA%\Steam\htmlcache; Teams\Cache
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L579)

## Browser caches

**What it does:** Deletes the page cache of Chrome, Edge, Brave and Firefox.

**What it does not do:** Does not delete passwords, cookies, history or bookmarks.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
Cache, Code Cache and GPUCache folders of each browser profile (Firefox: cache2)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L586)

## Windows component store cleanup

**What it does:** Removes superseded Windows system files.

**What it does not do:** After it, older versions of those updates can no longer be rolled back. Not ticked by default.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
dism /Online /Cleanup-Image /StartComponentCleanup
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L598)

## Delivery Optimization cache

**What it does:** Deletes update pieces kept for sharing with other PCs.

**What it does not do:** Does not uninstall anything.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
...\NetworkService\AppData\Local\Microsoft\Windows\DeliveryOptimization\Cache
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L596)

## Crash dumps and error reports

**What it does:** Deletes memory dumps and error reports.

**What it does not do:** Do not use it while you are still investigating a crash. Not ticked by default.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
C:\Windows\Minidump, MEMORY.DMP, %LOCALAPPDATA%\CrashDumps, ProgramData\Microsoft\Windows\WER\Report*
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L548)

## Event logs

**What it does:** Clears all Event Viewer logs.

**What it does not do:** Does not improve performance, and erases the history the Crash Center reads. Not ticked by default.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
wevtutil el, then wevtutil cl <each log>
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L599)

## Game logs and crash folders

**What it does:** Deletes PUBG and VALORANT logs and crash folders.

**What it does not do:** Does not touch settings, saves or game files.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
%LOCALAPPDATA%\TslGame\Saved\Logs and \Crashes, VALORANT\Saved\Logs and \Crashes
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L572)

## Prefetch

**What it does:** Deletes Windows launch hints.

**What it does not do:** Does not speed anything up. Apps start a little slower until rebuilt. Not ticked by default.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
C:\Windows\Prefetch\*
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L553)

## Free memory now

**What it does:** Writes out modified pages and releases Windows' cached (standby) memory.

**What it does not do:** Does not close apps or add RAM. Skipped while a game or OBS runs. The effect is temporary.

**Undo:** Nothing to undo.

**Exact change:**

```
NtSetSystemInformation: flush modified list, purge standby list
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L600)

## Recycle Bin

**What it does:** Empties the Recycle Bin for good.

**What it does not do:** This is the one item that holds your own files. Not ticked by default.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
SHEmptyRecycleBin (Windows function)
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L550)

## AMD shader cache

**What it does:** Deletes compiled shaders, for graphics glitches or after a driver problem.

**What it does not do:** Not routine cleaning: games stutter until the cache is rebuilt. Skipped while a known game runs.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
AMD DxCache, DxcCache, GLCache, VkCache folders under %LOCALAPPDATA% and LocalLow
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L564)

## DirectX shader cache

**What it does:** Deletes Windows' own shader cache.

**What it does not do:** Not routine cleaning: games stutter until rebuilt. Skipped while a known game runs.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
%LOCALAPPDATA%\D3DSCache
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L567)

## Intel graphics cache

**What it does:** Deletes compiled shaders for Intel graphics.

**What it does not do:** Not routine cleaning: games stutter until rebuilt. Skipped while a known game runs.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
%LOCALAPPDATA%\Intel\ShaderCache and GPUCache
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L566)

## NVIDIA shader cache

**What it does:** Deletes compiled shaders, for graphics glitches or after a driver problem.

**What it does not do:** Not routine cleaning: games stutter until rebuilt. Skipped while a known game runs.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
NVIDIA DXCache, GLCache and NV_Cache folders
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L565)

## User temporary files

**What it does:** Deletes leftovers of installers and apps in your temp folder.

**What it does not do:** Keeps files used in the last 30 minutes and files in use.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
%TEMP%\*
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L528)

## Windows temporary files

**What it does:** Deletes system-wide temporary files.

**What it does not do:** Keeps files used in the last 30 minutes and files in use.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
C:\Windows\Temp\*
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L532)

## Thumbnail and icon cache

**What it does:** Deletes Explorer's picture previews cache.

**What it does not do:** Does not delete your pictures. Folders redraw previews once.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
%LOCALAPPDATA%\Microsoft\Windows\Explorer\*cache_*.db
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L537)

## SSD TRIM

**What it does:** Tells your SSDs which blocks are free so they keep their speed.

**What it does not do:** Does not defragment and does not delete files. Hard disks are skipped.

**Undo:** Nothing to undo.

**Exact change:**

```
defrag <drive> /L
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L601)

## Windows logs

**What it does:** Deletes old servicing logs.

**What it does not do:** Keeps logs newer than 7 days and does not touch Event Viewer.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
C:\Windows\Logs\CBS and \DISM, older than 7 days
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L542)

## Windows Update download cache

**What it does:** Deletes downloaded update files that are already installed.

**What it does not do:** Does not uninstall updates. The update service is stopped for a moment and started again.

**Undo:** Deleted files cannot be restored. Windows or the app creates new ones when needed.

**Exact change:**

```
net stop wuauserv, bits; delete C:\Windows\SoftwareDistribution\Download\*; net start
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/blob/v2.0.0/src/clean.rs#L591)

## Detailed log

**What it does:** Every step, skipped file and error.

**What it does not do:** It is a record only.

[See the code](https://github.com/infernoxc/ixc-pc-ready/tree/v2.0.0/src)

## Graphics caches

**What it does:** Shader caches, for fixing glitches.

**What it does not do:** Cleaning them does not make games faster.

[See the code](https://github.com/infernoxc/ixc-pc-ready/tree/v2.0.0/src)

## Scheduled cleanup

**What it does:** Optionally runs the routine items weekly or monthly.

**What it does not do:** Never cleans shader caches or the Recycle Bin on a schedule. Off by default.

**Undo:** Choose Off.

**Exact change:**

```
Task Scheduler task 'IXC Ignite Cleanup' running IXC-Ignite.exe --cleanup
```

[See the code](https://github.com/infernoxc/ixc-pc-ready/tree/v2.0.0/src)

