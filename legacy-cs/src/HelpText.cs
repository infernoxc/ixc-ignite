using System;
using System.Collections.Generic;
using System.Linq;

namespace InfernoXC
{
    /// <summary>
    /// Every explanation in the app, in plain words. Lists that live elsewhere (tune settings, services, apps)
    /// are read from the same definitions the app runs, so a new item cannot be forgotten: the tests check it.
    /// </summary>
    public static class HelpText
    {
        static HelpEntry P(string key, string page, string title, string does, string not, string undo)
        {
            return Help.Put(key, page, title, does, not, undo);
        }
        static HelpEntry P(string key, string page, string title, string does, string not, string undo, string change)
        {
            HelpEntry e = Help.Put(key, page, title, does, not, undo);
            e.Change = change;
            return e;
        }

        public static void Fill()
        {
            Pages();
            Tune();
            Game();
            Clean();
            Profiles();
            Overlays();
            Taskbar();
            Startup();
            Debloat();
            Apps();
            Updates();
            Other();
        }

        // ------------------------------------------------------------- pages

        static void Pages()
        {
            P("page.Dashboard", "dashboard", "Dashboard", "Shows live CPU, GPU, memory and disk load, temperatures, your hardware and anything that looks wrong.", "It changes nothing. CPU temperature only appears when MSI Afterburner or HWiNFO is running, because Windows does not provide it.", "");
            P("page.Processes", "processes", "Processes", "Lists running apps with their CPU, GPU, memory and video memory use.", "It does not close or change anything by itself.", "");
            P("page.Game Mode", "game-mode", "Game Mode", "Frees up the PC while you play and puts things back when you finish.", "It does not change in-game settings, your FPS cap or anti-cheat, and never closes your game or OBS.", "Press Stop, or let it end when the game closes.");
            P("page.Clean and Optimize", "clean", "Clean and Optimize", "Deletes the temporary files and caches you tick, frees cached memory and runs SSD TRIM.", "It does not touch your documents, pictures, saved games or sign-ins. Deleted files cannot be brought back.", "Not possible for deleted files. They are temporary files that get rebuilt.");
            P("page.Updates", "updates", "Updates", "Finds newer versions of your apps (through winget) and drivers (through Windows Update) and installs the ones you choose.", "It does not update anything until you press a button, unless you switch on the optional schedule.", "An installed update is removed with the app's own uninstaller or a Windows restore point.");
            P("page.Smart Tune", "smart-tune", "Smart Tune", "Windows settings for gaming, chosen for your hardware. Each one is read back from Windows so you see what is really set.", "It does not overclock, and it does not turn off Defender, Firewall, UAC or anti-cheat.", "Switch a setting off, or press Revert all. The original value is restored.");
            P("page.App Profiles", "app-profiles", "App Profiles", "Sets priority, graphics card, fullscreen and DPI behaviour per program. Windows itself applies them, even when this app is closed.", "It does not inject into or modify any program file. Anti-cheat and core Windows programs are never changed.", "Reset to original, per program.");
            P("page.Game Overlays", "game-overlays", "Game Overlays", "Stops chosen launcher overlays from loading into games.", "It does not touch game files, anti-cheat, RTSS or OBS capture.", "Allow all again.");
            P("page.Taskbar", "taskbar", "Taskbar", "Changes the taskbar settings that Windows itself has, one by one or as a ready-made style.", "It does not inject anything into Explorer or replace system files, so it cannot move the taskbar to the top or bring back the old Start menu.", "Reset on a setting, a section, or Reset all taskbar changes.");
            P("page.Installed Apps", "installed-apps", "Installed Apps", "Lists installed programs, uninstalls them with their own uninstaller and finds what they leave behind.", "It does not remove a leftover without your tick and confirmation.", "Files go to the Recycle Bin and registry keys are exported first.");
            P("page.Startup and Services", "startup", "Startup and Services", "Chooses what starts with Windows.", "It never deletes a startup item or service. Security, graphics, audio, network and anti-cheat entries are locked.", "Switch the item on again.");
            P("page.Debloat", "debloat", "Debloat", "Removes Store apps and disables services you do not need.", "It does not remove the Microsoft Store, drivers, security parts or system frameworks.", "Services: switch off again. Apps: reinstall from the Microsoft Store.");
            P("page.Crash Center", "crash-center", "Crash Center", "Reads the last 30 days of Windows logs and explains crashes in plain words.", "It changes nothing and sends nothing anywhere.", "");
            P("page.About and Settings", "settings", "About and Settings", "App settings, updating the app itself, and backup of your choices.", "It does not collect or send data about you.", "");
        }

        // ------------------------------------------------------------- Smart Tune

        static void Tune()
        {
            Dictionary<string, string> not = new Dictionary<string, string>
            {
                { "prio", "Does not overclock and does not set any one app to High. The gain is small and mostly felt when the CPU is busy." },
                { "sysresp", "Does not stop music or video playing in the background. Gain is small." },
                { "netthr", "Does not lower your ping to the game server. On some PCs it can cause audio crackle, so it is not part of Apply all recommended." },
                { "gamestask", "Only affects games that register with the Windows multimedia scheduler. Does not guarantee more FPS." },
                { "pthrottle", "Does not raise the CPU's maximum speed. Skipped on laptops because it uses more battery." },
                { "startdelay", "Does not make games faster. It only changes how soon startup apps open after sign-in." },
                { "gamemode", "Does not close apps or change game settings." },
                { "dvr", "Does not affect OBS or other recorders. You lose the Windows 'record last 30 seconds' feature." },
                { "bgapps", "Does not close desktop programs such as Discord or Steam. Some Store apps will stop sending notifications, so it is your choice." },
                { "faststart", "Does not delete anything. Start-up from a full shutdown can take a few seconds longer." },
                { "mouse", "Does not change your mouse DPI or in-game sensitivity. Games with raw input already ignore Windows acceleration." },
                { "visualfx", "Does not change your wallpaper, theme colour or game graphics. The gain is only noticeable on weak PCs." },
                { "plan", "Does not overclock. It uses more power at idle. Skipped on laptops." },
                { "gamebar", "Does not uninstall the Game Bar. Win+G still opens it." },
                { "fso", "Does not change resolution or refresh rate. Alt+Tab can be slower, so it is your choice and not part of Apply all recommended." },
                { "timer", "Does not force a faster timer by itself, it only lets games ask for one. Uses a little more power." },
                { "nagle", "Does not affect UDP traffic, which most shooters use, so do not expect lower ping in them." },
                { "copilot", "Does not uninstall the Copilot app (use Debloat for that). No effect on game performance worth counting." },
                { "recall", "Does not delete anything on your disk. No FPS effect." },
                { "bingsearch", "Does not stop your browser from searching the web. No FPS effect." },
                { "adid", "Does not block ads. It only stops apps sharing one tracking ID. No FPS effect." },
                { "suggest", "Does not remove apps already installed. No FPS effect." },
                { "consumer", "Does not remove apps already installed. No FPS effect." },
                { "widgets", "Does not uninstall the Widgets package." },
                { "activity", "Does not delete history already stored in your Microsoft account." },
                { "tailored", "Does not turn off diagnostic data itself." }
            };

            foreach (Tweak t in TuneKit.Build(new HardwareInfo()))
            {
                string n;
                if (!not.TryGetValue(t.Id, out n)) continue;
                string change = "";
                if (t.Id == "plan")
                    change = "powercfg /duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61   (only if the plan is missing)\npowercfg /setactive <the Ultimate Performance plan>";
                else if (t.Entries != null)
                    change = string.Join("\n", t.Entries.Select(x => x.Hive + "\\" + (t.Id == "nagle" ? @"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\<your adapter>" : x.Sub) + "\n    " + x.Name + " = " + (x.Kind == "dword" && Convert.ToInt64(x.Want) == -1 ? "0xffffffff" : Convert.ToString(x.Want)) + "  (" + (x.Kind == "dword" ? "DWORD" : "text") + ")").Distinct().ToArray());
                P("tune." + t.Id, "smart-tune", t.Title, t.Why, n,
                    t.Id == "plan" ? "Switch it off: the plan you had before is made active again." : "Switch it off: the value you had before is written back (or removed if there was none).", change);
            }

            P("sec.Profiles", "smart-tune", "Profiles", "One click turns on a set of settings: Safe, Balanced, Gaming, Streaming, Competitive, Heavy games, Low-end PC or Laptop.", "A profile does not include anything this app marks as your choice only, and does not overclock.", "Revert all.");
            P("btn.applyall", "smart-tune", "Apply all recommended", "Turns on the low-risk settings recommended for this PC. The list is shown before anything changes.", "Leaves out network, fullscreen, timer, background-app and privacy settings. Those stay your choice.", "Revert all.");
            P("sec.DNS speed test", "smart-tune", "DNS speed test", "Times Cloudflare, Google, Quad9, OpenDNS and your current DNS from your connection, and can switch to the one you pick.", "Does not lower in-game ping or raise download speed. Nothing changes until you choose a server.", "Put back restores your previous DNS.", "Network adapter DNS server list, set through Windows (Win32_NetworkAdapterConfiguration.SetDNSServerSearchOrder), then the DNS cache is cleared.");
            P("sec.Virtual memory", "smart-tune", "Virtual memory", "Sets the size of the Windows page file. A table shows the suggested size for each amount of RAM. Fill in only types the numbers; Apply these sizes, Use recommended and Let Windows manage save them and tell you the result.", "Does not add FPS and is not a replacement for RAM. It helps avoid out-of-memory crashes. Needs a restart.", "Reset, or choose Let Windows manage.", "HKLM\\SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Memory Management\n    PagingFiles = C:\\pagefile.sys <start MB> <maximum MB>");
            P("sec.For your hardware (manual steps)", "smart-tune", "For your hardware (manual steps)", "Advice that only the BIOS or a driver can do.", "The app does not change any of these.", "");
            P("sec.History", "smart-tune", "History", "Every change this app has made, newest first.", "It is a record only.", "");
        }

        // ------------------------------------------------------------- Game Mode

        static void Game()
        {
            P("sec.Mode", "game-mode", "Mode", "Competitive: closes your chosen apps, pauses services, High priority for the game. Streaming: protects OBS. Heavy games: closes and pauses more, including Windows Update. Silent / battery: gentle, closes nothing. Custom: your own choices.", "No mode changes game settings, FPS caps or anti-cheat. Apps that do not close when asked are force-closed after about 2 seconds, so save your work first.", "Stop Game Mode: paused services start again and notifications come back. Closed apps are not reopened.");
            P("sec.What Game Mode is doing", "game-mode", "What Game Mode is doing", "A live log of every action with the time.", "It is a record only.", "");
            P("sec.Automatic", "game-mode", "Automatic", "Rules for starting and stopping Game Mode by itself.", "Nothing starts automatically unless you switch it on.", "");
            P("sec.Custom choices", "game-mode", "Custom choices", "Which apps to close, which services to pause and which extras to use.", "Protected programs (Windows, anti-cheat, OBS, Discord, audio tools) cannot be closed.", "");
            P("sec.Games on this PC", "game-mode", "Games on this PC", "Games found from your launchers, plus any you add by program name.", "It does not scan or change game files.", "");

            string game = "game-mode";
            P("gm.gm_autostart", game, "Start automatically when a game is detected", "Starts the chosen mode when a known game opens.", "Does not close apps when started this way unless the next switch is also on.", "Switch it off.");
            P("gm.gm_autostart_close", game, "Close apps when auto-started", "Lets an automatic start also close the apps in your list.", "Does not save your work in those apps.", "Switch it off.");
            P("gm.gm_auto", game, "End automatically when the game closes", "Restores services and notifications shortly after the game exits.", "Does not reopen apps that were closed.", "Switch it off.");
            P("gm.gm_obs_stream", game, "Use Streaming mode when OBS is open", "Switches Competitive and Heavy to the gentler Streaming mode if OBS is running.", "Does not change any OBS setting.", "Switch it off.");
            P("gm.gm_lasso_defer", game, "Let Process Lasso handle priorities", "Leaves CPU priorities alone when Process Lasso is running.", "Does not change Process Lasso.", "Switch it off.");
            P("gm.gm_purge", game, "Free memory when starting", "Releases cached (standby) memory, only when free RAM is under 2 GB.", "Does not empty the memory of open apps. Skipped while OBS runs. Usually does nothing on 16 GB or more.", "Nothing to undo.");
            P("gm.gm_prio", game, "Raise the game's CPU priority", "Sets the running game to High priority.", "Never Realtime, and never touches anti-cheat. Lasts only while the game runs.", "Switch it off.");
            P("gm.gm_gpu", game, "Prefer the high-performance GPU", "Writes the Windows graphics preference 'High performance' for the game.", "Does not overclock or change driver settings. Only matters with two graphics chips.", "App Profiles: set Graphics card back to Not set.", "HKCU\\Software\\Microsoft\\DirectX\\UserGpuPreferences\n    <game .exe path> = GpuPreference=2;");

            foreach (GameMode.SvcInfo s in GameMode.Services)
                P("gmsvc." + s.Name, game, s.Title, s.Why, "Only stops it while Game Mode is on. Its start type is not changed and it is never deleted. Services that depend on it may stop with it.", "Stop Game Mode, or restart the PC.", "net stop \"" + s.Name + "\" /y    (when the session starts)\nnet start \"" + s.Name + "\"      (when it ends)");
        }

        // ------------------------------------------------------------- Clean and Optimize

        static void C(string id, string title, string does, string not, string change)
        {
            P("clean." + id, "clean", title, does, not, "Deleted files cannot be restored. Windows or the app creates new ones when needed.", change);
        }

        static void Clean()
        {
            C("temp-user", "User temporary files", "Deletes leftovers of installers and apps in your temp folder.", "Keeps files used in the last 30 minutes and files in use.", "%TEMP%\\*");
            C("temp-win", "Windows temporary files", "Deletes system-wide temporary files.", "Keeps files used in the last 30 minutes and files in use.", "C:\\Windows\\Temp\\*");
            C("thumbs", "Thumbnail and icon cache", "Deletes Explorer's picture previews cache.", "Does not delete your pictures. Folders redraw previews once.", "%LOCALAPPDATA%\\Microsoft\\Windows\\Explorer\\*cache_*.db");
            C("wlogs", "Windows logs", "Deletes old servicing logs.", "Keeps logs newer than 7 days and does not touch Event Viewer.", "C:\\Windows\\Logs\\CBS and \\DISM, older than 7 days");
            C("dumps", "Crash dumps and error reports", "Deletes memory dumps and error reports.", "Do not use it while you are still investigating a crash. Not ticked by default.", "C:\\Windows\\Minidump, MEMORY.DMP, %LOCALAPPDATA%\\CrashDumps, ProgramData\\Microsoft\\Windows\\WER\\Report*");
            C("recycle", "Recycle Bin", "Empties the Recycle Bin for good.", "This is the one item that holds your own files. Not ticked by default.", "SHEmptyRecycleBin (Windows function)");
            C("prefetch", "Prefetch", "Deletes Windows launch hints.", "Does not speed anything up. Apps start a little slower until rebuilt. Not ticked by default.", "C:\\Windows\\Prefetch\\*");
            C("sh-amd", "AMD shader cache", "Deletes compiled shaders, for graphics glitches or after a driver problem.", "Not routine cleaning: games stutter until the cache is rebuilt. Skipped while a known game runs.", "AMD DxCache, DxcCache, GLCache, VkCache folders under %LOCALAPPDATA% and LocalLow");
            C("sh-nv", "NVIDIA shader cache", "Deletes compiled shaders, for graphics glitches or after a driver problem.", "Not routine cleaning: games stutter until rebuilt. Skipped while a known game runs.", "NVIDIA DXCache, GLCache and NV_Cache folders");
            C("sh-intel", "Intel graphics cache", "Deletes compiled shaders for Intel graphics.", "Not routine cleaning: games stutter until rebuilt. Skipped while a known game runs.", "%LOCALAPPDATA%\\Intel\\ShaderCache and GPUCache");
            C("sh-d3d", "DirectX shader cache", "Deletes Windows' own shader cache.", "Not routine cleaning: games stutter until rebuilt. Skipped while a known game runs.", "%LOCALAPPDATA%\\D3DSCache");
            C("glogs", "Game logs and crash folders", "Deletes PUBG and VALORANT logs and crash folders.", "Does not touch settings, saves or game files.", "%LOCALAPPDATA%\\TslGame\\Saved\\Logs and \\Crashes, VALORANT\\Saved\\Logs and \\Crashes");
            C("appcache", "App caches (Discord, Steam browser, Teams)", "Deletes web caches these apps rebuild.", "Does not sign you out or delete messages. Files in use are skipped.", "%APPDATA%\\discord\\Cache, Code Cache, GPUCache; %LOCALAPPDATA%\\Steam\\htmlcache; Teams\\Cache");
            C("browser", "Browser caches", "Deletes the page cache of Chrome, Edge, Brave and Firefox.", "Does not delete passwords, cookies, history or bookmarks.", "Cache, Code Cache and GPUCache folders of each browser profile (Firefox: cache2)");
            C("wu", "Windows Update download cache", "Deletes downloaded update files that are already installed.", "Does not uninstall updates. The update service is stopped for a moment and started again.", "net stop wuauserv, bits; delete C:\\Windows\\SoftwareDistribution\\Download\\*; net start");
            C("do", "Delivery Optimization cache", "Deletes update pieces kept for sharing with other PCs.", "Does not uninstall anything.", "...\\NetworkService\\AppData\\Local\\Microsoft\\Windows\\DeliveryOptimization\\Cache");
            C("dism", "Windows component store cleanup", "Removes superseded Windows system files.", "After it, older versions of those updates can no longer be rolled back. Not ticked by default.", "dism /Online /Cleanup-Image /StartComponentCleanup");
            C("events", "Event logs", "Clears all Event Viewer logs.", "Does not improve performance, and erases the history the Crash Center reads. Not ticked by default.", "wevtutil el, then wevtutil cl <each log>");
            P("clean.ram", "clean", "Free memory now", "Writes out modified pages and releases Windows' cached (standby) memory.", "Does not close apps or add RAM. Skipped while a game or OBS runs. The effect is temporary.", "Nothing to undo.", "NtSetSystemInformation: flush modified list, purge standby list");
            P("clean.trim", "clean", "SSD TRIM", "Tells your SSDs which blocks are free so they keep their speed.", "Does not defragment and does not delete files. Hard disks are skipped.", "Nothing to undo.", "defrag <drive> /L");

            P("sec.Scheduled cleanup", "clean", "Scheduled cleanup", "Optionally runs the routine items weekly or monthly.", "Never cleans shader caches or the Recycle Bin on a schedule. Off by default.", "Choose Off.", "Task Scheduler task 'IXC PC Ready Cleanup' running IXC-PC-Ready.exe --cleanup");
            P("sec.Detailed log", "clean", "Detailed log", "Every step, skipped file and error.", "It is a record only.", "");
            P("sec.Graphics caches (troubleshooting only)", "clean", "Graphics caches", "Shader caches, for fixing glitches.", "Cleaning them does not make games faster.", "");
        }

        // ------------------------------------------------------------- App Profiles

        static void Profiles()
        {
            string pg = "app-profiles";
            P("prof.CPU priority", pg, "CPU priority", "How much processor time the program gets against others. Options: Not set, Low, Below normal, Normal, Above normal, High. Windows applies it every time the program starts.", "Does not make the CPU faster and never uses Realtime. Anti-cheat and core Windows programs cannot be changed.", "Choose Not set, or Reset to original.", "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Image File Execution Options\\<program.exe>\\PerfOptions\n    CpuPriorityClass = 1 Low, 5 Below normal, 2 Normal, 6 Above normal, 3 High");
            P("prof.Disk priority (I/O)", pg, "Disk priority (I/O)", "Which program the drive serves first when it is busy.", "Does not make the drive faster.", "Choose Not set, or Reset to original.", "...\\Image File Execution Options\\<program.exe>\\PerfOptions\n    IoPriority = 1 Low, 2 Normal, 3 High");
            P("prof.Graphics card", pg, "Graphics card", "Which GPU Windows uses for the program.", "Does not change driver settings. With one graphics card it makes no difference.", "Choose Not set.", "HKCU\\Software\\Microsoft\\DirectX\\UserGpuPreferences\n    <program path> = GpuPreference=1; (power saving) or 2; (high performance)");
            P("prof.Fullscreen optimizations", pg, "Fullscreen optimizations", "Turning them off makes the game use classic exclusive fullscreen.", "Does not change resolution or refresh rate. Alt+Tab can be slower. The effect differs per game.", "Set it back to on, or Reset to original.", "HKCU\\Software\\Microsoft\\Windows NT\\CurrentVersion\\AppCompatFlags\\Layers\n    <program path> = ~ DISABLEDXMAXIMIZEDWINDOWEDMODE");
            P("prof.High DPI scaling override", pg, "High DPI scaling override", "The Compatibility tab setting 'Override high DPI scaling behaviour'. Application: the program scales itself. System: Windows stretches it. System (Enhanced): Windows redraws text sharper.", "Does nothing visible when Windows display scaling is 100%. Does not change in-game resolution.", "Choose Not set, or Reset to original.", "HKCU\\...\\AppCompatFlags\\Layers\n    <program path> = ~ HIGHDPIAWARE (Application), DPIUNAWARE (System), GDIDPISCALING DPIUNAWARE (Enhanced)");
            P("btn.setupgames", pg, "Set up all my games", "For every detected game: CPU and disk priority High, graphics High performance, fullscreen optimizations off, DPI by application.", "Does not change programs that are not games. Protected and anti-cheat programs are skipped.", "Reset to original, per program.");
            P("btn.recprio", pg, "Recommended priorities", "Games High; OBS and Wave Link Above normal; Discord, browsers, launchers and background apps Below normal.", "Does not use Low or Realtime, and leaves unknown programs alone. The list is shown before anything changes.", "Reset to original, per program.");
        }

        // ------------------------------------------------------------- Taskbar

        static void Taskbar()
        {
            string pg = "taskbar";
            Dictionary<string, string> not = new Dictionary<string, string>
            {
                { "align", "Does not move the taskbar to another edge of the screen. Windows 11 only." },
                { "search", "Search still works from Start and with Win+S." },
                { "taskview", "Win+Tab still works." },
                { "autohide", "Does not remove the taskbar." },
                { "combine", "Does not close or reorder windows. Needs Windows 11 version 22H2 or newer with this option." },
                { "badges", "Does not turn off notifications." },
                { "flash", "Does not turn off notifications or sounds." },
                { "endtask", "Ending a task loses unsaved work in that app. Needs a recent Windows 11." },
                { "animations", "No measurable FPS change." },
                { "seconds", "Does not change the time or date format." },
                { "desktopcorner", "Win+D still works." },
                { "monitors", "Does nothing with one screen." },
                { "monitorapps", "Does nothing with one screen, or with Main only." },
                { "colour", "Does not change the colour of your apps." },
                { "accent", "Does not pick the accent colour itself; choose that in Windows Settings." },
                { "transparency", "Also affects menus and Start. No real FPS change." },
            };
            foreach (TbItem t in TaskbarKit.Items)
            {
                string n;
                if (!not.TryGetValue(t.Id, out n)) continue;
                string change = t.AutoHide
                    ? "The Windows taskbar call SHAppBarMessage(ABM_SETSTATE) with ABS_AUTOHIDE."
                    : "HKCU\\" + t.Sub + "\n    " + t.Name + " (DWORD): " + string.Join(", ", t.Values.Select((v, i) => v + " = " + t.Labels[i]).ToArray());
                P("tb." + t.Id, pg, t.Title, t.Detail, n, "Reset writes back the value you had, or removes it if there was none.", change);
            }
            foreach (string name in TaskbarKit.Styles.Keys)
                P("tbstyle." + name, pg, name + " style", TaskbarKit.StyleText(name), "Settings that are not part of this style stay as they are.", "Reset all taskbar changes.",
                    string.Join("\n", TaskbarKit.StyleValues(name).Select(v => TaskbarKit.Get(v.Key).Title + " = " + TaskbarKit.Label(TaskbarKit.Get(v.Key), v.Value)).ToArray()));
            P("btn.tbrestart", pg, "Restart taskbar", "Closes Explorer so Windows starts it again and every taskbar setting is read fresh.", "Does not restart the PC or close your apps and games. Open File Explorer windows close.", "Nothing to undo.");
            P("btn.startallback", pg, "Open StartAllBack settings", "Opens the settings window of StartAllBack, a separate program already on this PC.", "This app does not change StartAllBack's own settings, install it or license it.", "Nothing to undo.");
        }

        // ------------------------------------------------------------- Game Overlays

        static void Overlays()
        {
            string pg = "game-overlays";
            string deny = "Deny 'execute' on the overlay's DLL files for signed-in users:\nicacls \"<file>.dll\" /deny *S-1-5-4:(X)     undo: icacls \"<file>.dll\" /remove:d *S-1-5-4";
            P("over.Steam overlay", pg, "Steam overlay", "Stops Steam's in-game menu loading into games.", "Also stops in-game purchases that open through Steam. Does not touch Steam games or your account. A Steam update can undo the block.", "Switch it off, or Allow all again.", deny);
            P("over.Discord overlay", pg, "Discord overlay", "Stops Discord's in-game bubbles loading.", "Voice chat and messages keep working. A Discord update can undo the block.", "Switch it off.", deny);
            P("over.EA app overlay", pg, "EA app overlay", "Stops the EA in-game menu loading.", "Some EA games may expect it. A launcher update can undo the block.", "Switch it off.", deny);
            P("over.Epic overlay", pg, "Epic overlay", "Stops the Epic Games in-game menu loading.", "Friends and purchases inside the overlay stop working.", "Switch it off.", deny);
            P("over.Ubisoft overlay", pg, "Ubisoft overlay", "Stops the Ubisoft Connect in-game menu loading.", "Some Ubisoft games may expect it.", "Switch it off.", deny);
            P("sec.Vulkan layers", pg, "Vulkan layers", "Add-ons Windows loads into Vulkan games. Switch on means blocked. Overlay layers can be blocked.", "RTSS, OBS capture and graphics-driver layers cannot be blocked here, because your frame cap, stream capture or games would break. If one is already blocked, you can allow it again.", "Switch it back.", "HKLM or HKCU\\SOFTWARE\\Khronos\\Vulkan\\ImplicitLayers\n    <layer .json> = 1 (blocked) or 0 (allowed)");
            string reg = "HKLM or HKCU\\SOFTWARE\\Khronos\\Vulkan\\ImplicitLayers (also WOW6432Node)\n    <this layer's .json> = 1 (blocked) or 0 (allowed)";
            string back = "Switch it off, or Reset.";
            string game = "Does not change DirectX games, and does not uninstall or sign out of anything.";
            P("vk.steam", pg, "Vulkan: Steam overlay", "Draws Steam's in-game menu and chat inside Vulkan games.", game + " Blocked, the Steam menu does not open in Vulkan games.", back, reg);
            P("vk.steamshaders", pg, "Vulkan: Steam shader cache (Fossilize)", "Records shaders so Steam can prepare them ahead of time and Vulkan games stutter less.", "It is not an overlay. Blocking it can add stutter, so Block all leaves it alone.", back, reg);
            P("vk.epic", pg, "Vulkan: Epic overlay", "Draws the Epic Games in-game menu inside Vulkan games.", game, back, reg);
            P("vk.discord", pg, "Vulkan: Discord overlay", "Draws Discord's in-game bubbles inside Vulkan games.", game + " Voice chat keeps working.", back, reg);
            P("vk.gog", pg, "Vulkan: GOG Galaxy overlay", "Draws the GOG Galaxy in-game menu inside Vulkan games.", game, back, reg);
            P("vk.overwolf", pg, "Vulkan: Overwolf overlay", "Lets Overwolf apps draw inside Vulkan games.", game + " Overwolf apps will not show in those games.", back, reg);
            P("vk.medal", pg, "Vulkan: Medal recorder", "Lets Medal capture clips from Vulkan games.", game + " Medal may not record those games while it is blocked.", back, reg);
            P("vk.ubisoft", pg, "Vulkan: Ubisoft overlay", "Draws the Ubisoft Connect menu inside Vulkan games.", game, back, reg);
            P("vk.rockstar", pg, "Vulkan: Rockstar overlay", "Draws the Rockstar menu inside Vulkan games.", game, back, reg);
            P("vk.obs", pg, "Vulkan: OBS game capture", "Lets OBS 'Game Capture' record Vulkan games.", "This app never blocks it. If something else switched it off, you can allow it again here. It does not affect DirectX capture.", "Reset puts back what it was before this app.", reg);
            P("vk.rtss", pg, "Vulkan: RivaTuner", "Lets RivaTuner cap frames and show stats in Vulkan games.", "This app never blocks it, so a frame cap is not lost by mistake.", "Nothing to undo.", reg);
            P("vk.driver", pg, "Vulkan: graphics driver add-on", "Installed by your graphics driver.", "This app does not change it.", "Nothing to undo.");
            P("vk.other", pg, "Vulkan: other add-on", "An add-on this app does not recognise.", "This app does not change it.", "Nothing to undo.");
            P("btn.blockall", pg, "Block all overlays", "Blocks every overlay listed on this page after you confirm.", "RTSS, OBS, the Steam shader cache and driver layers stay as they are.", "Allow all again.");
        }

        // ------------------------------------------------------------- Startup and Services

        static void Startup()
        {
            string pg = "startup";
            P("sec.Startup apps", pg, "Startup apps", "Programs that open when you sign in. Switch off to stop one opening by itself.", "Does not uninstall or delete it. You can still open it yourself.", "Switch it on.", "Explorer\\StartupApproved (the same switch Task Manager uses)");
            P("sec.Scheduled tasks at sign-in", pg, "Scheduled tasks at sign-in", "Background tasks installed by apps.", "Windows' own tasks are hidden and never changed. Nothing is deleted.", "Switch it on.", "Task Scheduler: task Enabled = false");
            P("sec.Background services from installed apps", pg, "Background services from installed apps", "Helpers that run all the time. Off sets them to start only when needed.", "Does not delete the service. Hardware, audio, network, security and anti-cheat services are locked.", "Switch it on.", "sc config \"<service>\" start= demand   (on: start= auto)");
            P("sec.Optional Windows services", pg, "Optional Windows services", "Built-in services that can safely start only when needed.", "Does not disable or delete them.", "Switch it on.", "sc config \"<service>\" start= demand   (on: start= auto)");
            foreach (StartMgr.WinSvc w in StartMgr.Optional)
                P("winsvc." + w.Name, pg, w.Title, w.Why, "Sets it to Manual, not Disabled, so Windows can still start it when something needs it. Nothing is deleted.", "Switch it on (automatic).", "sc config \"" + w.Name + "\" start= demand   (on: start= auto)");
        }

        // ------------------------------------------------------------- Debloat

        static void Debloat()
        {
            string pg = "debloat";
            foreach (BloatApp a in Debloater.Catalog())
                P("app." + a.Pattern, pg, a.Title, "Removes this Store app. " + a.Why, "Removes it for your Windows account only. Never touches the Store, drivers, security parts or frameworks." + (a.Risk == "Medium" ? " Read the note first: you may still need it." : ""), "Reinstall free from the Microsoft Store ('Removed by this app' list).", "Remove-AppxPackage -Package <full name of " + a.Pattern + ">");
            P("app.other", pg, "Other Store apps", "Removes a Store app that is not on the recommended list.", "The app cannot know whether you need it. Never ticked for you.", "Reinstall from the Microsoft Store.", "Remove-AppxPackage -Package <full package name>");
            foreach (SvcEntry s in SvcKit.Catalog())
                P("svc." + s.Name, pg, s.Title, "Disables the service. " + s.Why, "Does not delete the service or its files." + (s.Risk == "Low" ? "" : " Do not disable it if you use that feature."), "Switch it off: the previous start type is restored. Restart to be sure.", "HKLM\\SYSTEM\\CurrentControlSet\\Services\\" + s.Name + "\n    Start = 4 (Disabled), then: sc stop \"" + s.Name + "\"");
        }

        // ------------------------------------------------------------- Installed Apps

        static void Apps()
        {
            string pg = "installed-apps";
            P("btn.leftovers", pg, "Find all leftovers", "Finds entries for programs that are gone: dead uninstall entries, broken shortcuts and program folders with no program in them.", "Does not remove anything by itself. It can miss things, and a folder with files in it is never ticked for you.", "Files: Recycle Bin. Registry: double-click the saved .reg file.");
            P("left.Registry", pg, "Registry leftover", "A registry key left behind by a removed program.", "Removed only if ticked. It is exported to a .reg file first, and left alone if that export fails.", "Double-click the saved .reg file.");
            P("left.Folder", pg, "Folder leftover", "A folder left behind by a removed program.", "Removed only if ticked. Look inside first if it has files.", "Restore it from the Recycle Bin.");
            P("left.Shortcut", pg, "Shortcut leftover", "A shortcut pointing to something that no longer exists.", "Does not touch any program.", "Restore it from the Recycle Bin.");
        }

        // ------------------------------------------------------------- Updates

        static void Updates()
        {
            string pg = "updates";
            P("upd.upd_restore", pg, "Restore point before updating", "Makes a Windows restore point first.", "Does not back up your documents. Windows may skip it if a recent one exists.", "Switch it off.", "Checkpoint-Computer -Description 'IXC PC Ready before updates'");
            P("upd.upd_retry", pg, "Retry a failed app once", "Tries a failed app update a second time.", "Does not retry updates you skipped.", "Switch it off.");
            P("upd.upd_leaveopen", pg, "Leave open apps alone", "Skips apps that are running.", "Does not close your apps when on.", "Switch it off.");
            P("sec.Update options", pg, "Update options", "Rules used by Update all and Update selected.", "They do not update anything by themselves.", "");
            P("sec.Automatic app updates", pg, "Automatic app updates", "Optionally updates apps weekly or monthly.", "Open apps and skipped apps are left alone. Off by default.", "Choose Off.", "Task Scheduler task running IXC-PC-Ready.exe --appupdate; each app: winget upgrade --id <id> --exact --silent");
            P("sec.Update output", pg, "Update output", "Exactly what winget says, with the reason when something fails.", "It is a record only.", "");
            P("sec.Driver updates from Windows Update", pg, "Driver updates from Windows Update", "Asks Windows Update for drivers and installs the ones you choose.", "Does not install Windows feature or quality updates from here. Needs the Windows Update service to be allowed on your PC.", "Device Manager > Roll Back Driver.", "Microsoft.Update.Session: search drivers, download, install");
            P("sec.Needs attention", pg, "Needs attention", "Devices that Windows reports as having a problem.", "It does not fix them by itself.", "");
        }

        // ------------------------------------------------------------- settings and crash center

        static void Other()
        {
            string pg = "settings";
            P("set.tray", pg, "Keep running in the tray", "Closing the window hides the app next to the clock.", "Does not start it with Windows.", "Switch it off.");
            P("set.autostart", pg, "Start with Windows", "Opens the app quietly in the tray after you sign in.", "Does not change anything else at start-up. Off by default.", "Switch it off.", "Task Scheduler task 'IXC PC Ready' running IXC-PC-Ready.exe --tray");
            P("set.updatecheck", pg, "Check when the app starts", "Looks on GitHub for a newer version when the app opens.", "Does not download or install without your click. Off by default.", "Switch it off.", "GET https://api.github.com/repos/infernoxc/ixc-pc-ready/releases/latest");
            P("set.interval", pg, "Sensor refresh rate", "How often temperatures and usage are read.", "Nothing is read while the window is hidden unless Game Mode is on.", "Choose another rate.");
            P("sec.Updates", pg, "App updates", "Checks GitHub Releases, downloads the new IXC-PC-Ready.exe, checks its SHA-256 against the published one, replaces the old file and restarts.", "Nothing is installed without your click. The checksum proves the download matches the release; the app is not code-signed.", "Download an older version from the Releases page.");
            P("sec.Behaviour", pg, "Behaviour", "Tray and start-up choices.", "Both are off until you turn them on.", "");
            P("sec.Backup and restore", pg, "Backup and restore", "Saves your settings and app profiles to a file, or loads them.", "Does not back up Windows or your files.", "Importing keeps a backup of the current settings.");
            P("sec.Performance of this app", pg, "Performance of this app", "Makes the app lighter on weak PCs.", "Does not affect your games.", "");
            P("sec.What this app will and will not do", pg, "What this app will and will not do", "The safety rules of the app.", "It is text only.", "");
            P("sec.Files", pg, "Files", "Where the app keeps its settings, backups and log.", "It is text only.", "");

            P("sec.Restore points", pg, "Restore points", "Makes a Windows restore point before the first change in each session, and lets you make one any time.", "Does not back up your documents and does not bring back deleted temporary files. Windows decides how long it keeps old points.", "Open System Restore and pick a point.", "Checkpoint-Computer -Description 'IXC PC Ready before changes'");
            P("set.restoreauto", pg, "Restore point before changes", "On: a restore point is made before the first change in each session.", "Off does not delete existing points.", "Reset turns it on.");
            P("btn.resetall", pg, "Reset everything this app changed", "Puts Smart Tune settings, app profiles, services, startup items, overlays, DNS and virtual memory back to their saved originals.", "Does not reinstall removed apps, bring back deleted files or undo installed updates. Things changed outside this app are left as they are.", "Apply the settings again, or use System Restore.");

            string cr = "crash-center";
            P("sec.Likely causes", cr, "Likely causes", "Ranked guesses from your logs and hardware.", "They are guesses, not proof. Nothing is changed.", "");
            P("sec.What looks mismatched on this PC", cr, "What looks mismatched on this PC", "Hardware or settings worth checking.", "Nothing is changed.", "");
            P("sec.Crashes by app", cr, "Crashes by app", "Crash records grouped by program.", "Nothing is changed.", "");
            P("sec.Events", cr, "Events", "The individual log records.", "Nothing is changed.", "");
            P("sec.Log sources", cr, "Log sources", "Which Windows logs could be read.", "Nothing is changed.", "");
            P("sec.Overlay software running now", cr, "Overlay software running now", "Overlay programs found running.", "Nothing is closed.", "");
        }
    }
}
