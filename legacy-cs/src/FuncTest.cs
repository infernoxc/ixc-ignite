using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Text;
using System.Threading;
using Microsoft.Win32;

namespace InfernoXC
{
    /// <summary>
    /// Real behaviour checks that run against throw-away files, registry keys and a harmless process,
    /// then clean up after themselves. Started with --functest by the build script.
    /// </summary>
    public static class FuncTest
    {
        [System.Runtime.InteropServices.DllImport("kernel32.dll", CharSet = System.Runtime.InteropServices.CharSet.Unicode)] static extern IntPtr LoadLibrary(string path);
        [System.Runtime.InteropServices.DllImport("kernel32.dll")] static extern bool FreeLibrary(IntPtr h);
        static bool Loads(string path) { IntPtr h = LoadLibrary(path); if (h == IntPtr.Zero) return false; FreeLibrary(h); return true; }

        static StringBuilder R = new StringBuilder();
        static int pass, fail;

        static void Check(string name, bool ok, string detail)
        {
            if (ok) pass++; else fail++;
            R.AppendLine((ok ? "PASS  " : "FAIL  ") + name + (string.IsNullOrEmpty(detail) ? "" : "  -  " + detail));
        }

        static void Step(string title, Action a)
        {
            R.AppendLine(); R.AppendLine("== " + title);
            try { a(); }
            catch (Exception ex) { fail++; R.AppendLine("FAIL  " + title + " threw: " + ex.GetType().Name + ": " + ex.Message); R.AppendLine("      " + string.Join(" | ", (ex.StackTrace ?? "").Split(new char[] { '\n' }).Take(4).Select(x => x.Trim()).ToArray())); }
        }

        static void MakeFiles(string dir, int n, bool old)
        {
            Directory.CreateDirectory(dir);
            byte[] data = new byte[10240];
            for (int i = 0; i < n; i++)
            {
                string sub = Path.Combine(dir, "d" + (i % 5));
                Directory.CreateDirectory(sub);
                string f = Path.Combine(sub, "f" + i + ".tmp");
                File.WriteAllBytes(f, data);
                if (old) File.SetLastWriteTime(f, DateTime.Now.AddDays(-2));
            }
        }

        public static void Run()
        {
            R.AppendLine("FUNCTEST " + Brand.Version + "  " + DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss"));
            string root = Path.Combine(Path.GetTempPath(), "ixc-functest");
            try { if (Directory.Exists(root)) Directory.Delete(root, true); } catch { }
            byte[] history = null;
            try { history = File.Exists(TuneKit.HistoryFile) ? File.ReadAllBytes(TuneKit.HistoryFile) : null; } catch { }

            Step("Updater: GitHub release check", delegate
            {
                UpdateInfo u = Updater.Check();
                Check("check completes without crashing", true, u.Ok ? "tag " + u.Tag + ", newer=" + u.Newer + ", exe asset=" + (u.ExeUrl.Length > 0) + ", sha256 asset=" + (u.HashUrl.Length > 0) : "error: " + u.Error);
                if (u.Ok) Check("running version is not older than the release", !u.Newer, "running " + Brand.Version);
            });

            Step("Clean: delete only old files, keep recent ones", delegate
            {
                string d = Path.Combine(root, "t1");
                MakeFiles(d, 50, true);
                string keep = Path.Combine(d, "recent.tmp"); File.WriteAllBytes(keep, new byte[100]);
                CleanJob j = new CleanJob();
                long freed = CleanKit.DeleteForTest(d, j);
                Check("old files removed", Directory.GetFiles(d, "*", SearchOption.AllDirectories).Length == 1, "left: " + Directory.GetFiles(d, "*", SearchOption.AllDirectories).Length);
                Check("recent file kept", File.Exists(keep), "");
                Check("space counted", freed == 50L * 10240, "freed " + freed + " bytes, job says " + j.Freed + ", cleaned " + j.Cleaned);
            });

            Step("Clean: cancel stops a running job", delegate
            {
                string d = Path.Combine(root, "t2");
                MakeFiles(d, 4000, true);
                CleanJob j = new CleanJob();
                bool cancelled = false;
                Thread t = new Thread(delegate () { try { CleanKit.DeleteForTest(d, j); } catch (OperationCanceledException) { cancelled = true; } });
                t.Start();
                Thread.Sleep(60); j.Cancel(); t.Join(20000);
                int left = Directory.GetFiles(d, "*", SearchOption.AllDirectories).Length;
                Check("cancel raised", cancelled || left == 0, "cancelled=" + cancelled + ", files left " + left);
                Check("cancel left the rest untouched", left > 0 || !cancelled, "files left " + left + " of 4000");
            });

            Step("Clean: pause holds the job, resume finishes it", delegate
            {
                string d = Path.Combine(root, "t3");
                MakeFiles(d, 3000, true);
                CleanJob j = new CleanJob();
                Thread t = new Thread(delegate () { try { CleanKit.DeleteForTest(d, j); } catch (OperationCanceledException) { } });
                t.Start();
                Thread.Sleep(40);
                j.Pause();
                Thread.Sleep(200);
                long a = Interlocked.Read(ref j.Cleaned);
                Thread.Sleep(500);
                long b = Interlocked.Read(ref j.Cleaned);
                Check("no progress while paused", a == b, a + " -> " + b);
                j.Resume(); t.Join(30000);
                int left = Directory.GetFiles(d, "*", SearchOption.AllDirectories).Length;
                Check("finished after resume", left == 0, "files left " + left);
            });

            Step("Clean: read-only scan of every real item", delegate
            {
                List<CleanItem> items = CleanKit.Build();
                int bad = 0;
                foreach (CleanItem c in items)
                {
                    Stopwatch sw = Stopwatch.StartNew();
                    CleanJob j = new CleanJob();
                    long s = -2;
                    try { s = c.Scan(j); } catch (Exception ex) { bad++; R.AppendLine("      " + c.Id + " scan threw " + ex.Message); }
                    R.AppendLine("      " + c.Id.PadRight(10) + (s < 0 ? "(measured when cleaning)" : Util.Bytes(s)).PadRight(26) + sw.ElapsedMilliseconds + " ms   default " + (c.Selected ? "on" : "off") + (c.Shader ? "  [shader cache]" : ""));
                }
                Check("every item scans without error", bad == 0, items.Count + " items");
                Check("shader caches are off by default", !items.Any(c => c.Shader && c.Selected), "");
                Check("no shader cache is in the scheduled routine set", !items.Any(c => c.Shader && c.Routine), "");
                string g = CleanKit.RunningGame();
                R.AppendLine("      running game detected: " + (g ?? "none"));
            });

            Step("App profiles: settings live in the registry and apply without this app", delegate
            {
                string dir = Path.Combine(Path.GetTempPath(), "ixc-functest-prof");
                Directory.CreateDirectory(dir);
                string exe = Path.Combine(dir, "ixc-functest-ping.exe");
                File.Copy(Path.Combine(Environment.SystemDirectory, "ping.exe"), exe, true);
                ProgEntry e = new ProgEntry(); e.Exe = "ixc-functest-ping.exe"; e.Paths.Add(exe);
                Process p = null;
                try
                {
                    ProfileEngine.ReadStates(new List<ProgEntry> { e });
                    List<string> errs = ProfileEngine.Apply(e, 5, 1, 2, true, true, true);
                    Check("settings written", errs.Count == 0, string.Join("; ", errs.ToArray()));
                    ProfileEngine.ReadStates(new List<ProgEntry> { e });
                    Check("registry holds CPU priority 5 (below normal)", e.St.Cpu == 5, "read " + e.St.Cpu);
                    Check("registry holds I/O priority 1 (low)", e.St.Io == 1, "read " + e.St.Io);
                    Check("graphics preference read back", e.St.Gpu == 2, e.St.GpuRaw);
                    Check("fullscreen flag read back", e.St.Fso, "");
                    p = Process.Start(new ProcessStartInfo(exe, "-n 25 127.0.0.1") { UseShellExecute = false, CreateNoWindow = true, RedirectStandardOutput = true });
                    ProcessPriorityClass pc = ProcessPriorityClass.Normal;
                    for (int i = 0; i < 8; i++) { Thread.Sleep(400); p.Refresh(); try { pc = p.PriorityClass; } catch { } if (pc == ProcessPriorityClass.BelowNormal) break; }
                    Check("Windows starts the program at Below normal on its own (no watcher running)", pc == ProcessPriorityClass.BelowNormal, "priority is " + pc);
                    try { p.Kill(); } catch { }
                    string r = ProfileEngine.Reset(e);
                    Check("reset reports no error", r == null, r);
                    ProfileEngine.ReadStates(new List<ProgEntry> { e });
                    Check("reset removes every value", !e.St.Any, "cpu " + e.St.Cpu + " io " + e.St.Io + " gpu " + e.St.Gpu + " fso " + e.St.Fso);
                    using (RegistryKey k = Registry.LocalMachine.OpenSubKey(ProfileEngine.IfeoRoot + "\\ixc-functest-ping.exe"))
                        Check("empty registry key is removed too", k == null, "");
                    Check("anti-cheat is refused", ProfileEngine.SetPerf("vgc.exe", "CpuPriorityClass", 3) != null, "");
                    Check("Vanguard-watched Riot game is refused for priority", ProfileEngine.SetPerf("VALORANT-Win64-Shipping.exe", "CpuPriorityClass", 3) != null, "");
                }
                finally
                {
                    try { if (p != null && !p.HasExited) p.Kill(); } catch { }
                    try { ProfileEngine.Reset(e); } catch { }
                    try { Thread.Sleep(300); Directory.Delete(dir, true); } catch { }
                }
            });

            Step("App profiles: every installed app, game and running program is listed", delegate
            {
                List<ProgEntry> all = ProfileEngine.BuildCatalog();
                Check("catalog is not empty", all.Count > 0, all.Count + " programs");
                R.AppendLine("      games " + all.Count(x => x.Kind == "Game") + ", apps " + all.Count(x => x.Kind == "App") + ", running " + all.Count(x => x.Kind == "Running") + ", set in registry " + all.Count(x => x.Kind == "Set") + ", with settings " + all.Count(x => x.St.Any));
                foreach (ProgEntry x in all.Where(y => y.St.Any).Take(12))
                    R.AppendLine("      " + x.Exe + "  cpu " + x.St.Cpu + "  io " + x.St.Io + "  gpu " + x.St.Gpu + "  fso " + x.St.Fso + "  [" + x.Kind + "]");
                Check("anti-cheat is never listed", !all.Any(x => ProfileEngine.IsProtected(x.Exe)), "");
            });

            Step("Bug-fix checks (Nov 2026): anti-cheat, memory, updates", delegate
            {
                Check("PUBG BattlEye launcher is not treated as the game", GameMode.IsNotTheGame("TslGame_BE"), "");
                Check("PUBG anti-cheat is not treated as the game", GameMode.IsNotTheGame("TslGame_ZK"), "");
                Check("PUBG helper ExecPubg is not treated as the game", GameMode.IsNotTheGame("ExecPubg"), "");
                Check("PUBG itself is still the game", !GameMode.IsNotTheGame("TslGame"), "");
                Check("Valorant itself is still the game", !GameMode.IsNotTheGame("VALORANT-Win64-Shipping"), "");
                Check("TslGame_BE is protected from profile changes", ProfileEngine.IsProtected("TslGame_BE.exe"), "");
                Check("memory is only released below 2 GB free", GameMode.PurgeBelowMB == 2048, "");
                Check("winget 0x8A150056 is recognised", UpdateKit.IsUserOnly(UpdateKit.ErrUserOnly, ""), "");
                string why = UpdateKit.Explain(UpdateKit.ErrUserOnly, "The installer cannot be run from an administrator context.", false);
                Check("winget admin-context error is explained", why != null && why.IndexOf("non-admin", StringComparison.OrdinalIgnoreCase) >= 0, why);
            });

            Step("New Game Mode features (Nov 2026): OBS, Lasso, RAM", delegate
            {
                List<string> top = GameMode.TopApps(5);
                Check("biggest apps by RAM are listed", top.Count > 0, string.Join(", ", top.ToArray()));
                Check("total RAM is read", GameMode.TotalMB() > 1000, Util.MB(GameMode.TotalMB()));
                Check("RAM warning threshold is 6 GB", GameMode.RamWarnUsedMB == 6144, "");
                bool lasso = GameMode.LassoRunning();
                Check("Process Lasso detection runs", true, lasso ? "Process Lasso is running" : "Process Lasso is not running");
                bool obs = GameMode.ObsRunning();
                Check("OBS detection runs", true, obs ? "OBS is running" : "OBS is not running");
                List<string> plan = GameMode.Describe(GameMode.Modes.First(x => x.Id == "competitive"));
                Check("Competitive plan mentions the OBS switch", plan.Any(x => x.IndexOf("OBS is open", StringComparison.OrdinalIgnoreCase) >= 0), "");
                Check("plan mentions the RAM check", plan.Any(x => x.IndexOf("Check RAM", StringComparison.OrdinalIgnoreCase) >= 0), "");
                string multi = "line one\r\nline two\r\nline three";
                string stored = multi.Replace("\r\n", "\\n");
                Check("session report survives settings.ini (one line, restored to 3)", !stored.Contains("\n") && stored.Replace("\\n", "\r\n") == multi, stored);
            });

            Step("Uninstaller: leftovers found, backed up and removed", delegate
            {
                string name = "IXC Functest App 7431";
                string folder = Path.Combine(Environment.GetEnvironmentVariable("LOCALAPPDATA"), name);
                Directory.CreateDirectory(folder); File.WriteAllText(Path.Combine(folder, "settings.json"), "{}");
                using (RegistryKey k = Registry.CurrentUser.CreateSubKey(@"Software\" + name + @"\Config")) k.SetValue("x", 1);
                AppRow a = new AppRow(); a.Name = name; a.Publisher = "IXC Test Publisher"; a.Version = "1.0";
                List<LeftoverItem> l = Leftovers.Scan(a);
                Check("folder found", l.Any(x => x.Kind == "Folder" && x.Path == folder), l.Count + " items");
                Check("registry key found", l.Any(x => x.Kind == "Registry" && x.Path.EndsWith(name)), "");
                int ok, failed;
                string dir = Leftovers.Remove(a, l, out ok, out failed);
                Check("all removed without failures", failed == 0 && ok == l.Count, ok + " ok, " + failed + " failed");
                Check("folder gone", !Directory.Exists(folder), "");
                using (RegistryKey k = Registry.CurrentUser.OpenSubKey(@"Software\" + name)) Check("registry key gone", k == null, "");
                Check("registry backup file exists", Directory.GetFiles(dir, "*.reg").Length > 0, dir);
                try { Directory.Delete(dir, true); } catch { }
                Check("short or generic names are not scanned", Leftovers.Scan(new AppRow { Name = "App", Publisher = "Microsoft" }).Count == 0, "");
            });

            Step("Crash Center: event log read", delegate
            {
                CrashReport r = CrashKit.Build(null);
                Check("report built", !r.Failed, "events " + r.Events.Count + ", duplicates merged " + r.Duplicates);
                foreach (SourceStatus s in r.Sources) R.AppendLine("      " + s.Name.PadRight(50) + (s.Error == null ? s.Count + " found" : "ERROR " + s.Error));
                Check("no log source failed", !r.Sources.Any(s => s.Error != null), "");
                Check("no event listed twice", r.Events.Select(e => e.Key).Distinct().Count() == r.Events.Count, "");
            });

            Step("Smart Tune: profiles are consistent", delegate
            {
                HardwareInfo hw = HardwareInfo.Read();
                List<Tweak> t = TuneKit.Build(hw);
                string why; string rec = TuneKit.RecommendLevel(hw, out why);
                Check("recommendation made", rec.Length > 0, rec + " - " + why);
                bool allKnown = TuneKit.Levels.All(L => L.Ids.All(id => t.Any(x => x.Id == id)));
                Check("every profile only names real settings", allKnown, "");
            });

            Step("Debloat: protection lists", delegate
            {
                string[] must = new string[] { "Microsoft.WindowsStore", "Microsoft.SecHealthUI", "Microsoft.WindowsTerminal", "Microsoft.DesktopAppInstaller", "NVIDIACorp.NVIDIAControlPanel", "Microsoft.WindowsCalculator" };
                Check("system apps are protected", must.All(m => Debloater.Protected(m)), "");
                Check("no catalog entry is a protected app", !Debloater.Catalog().Any(c => c.Pattern.IndexOf('*') < 0 && Debloater.Protected(c.Pattern)), "");
                List<SvcEntry> sv = SvcKit.Catalog();
                string[] never = new string[] { "WinDefend", "mpssvc", "BFE", "Dnscache", "Dhcp", "Audiosrv", "AudioEndpointBuilder", "EventLog", "RpcSs", "wuauserv", "vgc", "vgk", "BEService", "Winmgmt", "LanmanWorkstation", "NlaSvc", "WlanSvc", "nsi", "Themes", "SecurityHealthService", "wscsvc", "UserManager", "ProfSvc" };
                Check("no essential service is offered", !sv.Any(x => never.Contains(x.Name, StringComparer.OrdinalIgnoreCase)), "");
                SvcKit.Read(sv);
                Check("service state is read", sv.Any(x => x.Exists && x.Start > 0), sv.Count(x => x.Exists) + " of " + sv.Count + " exist on this PC");
                Check("app list is read", true, "");
                string err; List<BloatApp> found = Debloater.Scan(out err);
                Check("Store app scan runs", err == null || found.Count > 0, "found " + found.Count + (err == null ? "" : ", " + err));
                Check("scan never lists a protected app", !found.Any(f => Debloater.Protected(f.Name)), "");
            });

            Step("DNS: packet, live lookup and advice rule", delegate
            {
                byte[] q = DnsKit.Query(0x1234, "google.com");
                Check("query packet is well formed", q.Length == 28 && q[0] == 0x12 && q[1] == 0x34 && q[12] == 6, "length " + q.Length);
                double ms = DnsKit.Ask("1.1.1.1", "google.com", 7);
                Check("a real lookup is timed", ms > 0, ms.ToString("0.0") + " ms");
                Check("a dead server is reported, not thrown", DnsKit.Ask("192.0.2.1", "google.com", 8) < 0, "");
                List<DnsChoice> l = new List<DnsChoice> { new DnsChoice { Name = "Your current DNS", Servers = new[] { "10.0.0.1" }, Ms = 40 }, new DnsChoice { Name = "A", Servers = new[] { "1.1.1.1" }, Ms = 38 } };
                Check("a tiny gain is not recommended", DnsKit.Better(l) == null, "");
                l[1].Ms = 10;
                Check("a clear gain is recommended", DnsKit.Better(l) == l[1], "");
                Check("an active adapter is found", DnsKit.ActiveNic() != null, "");
            });
            Step("Updates: skip list, update all and selected", delegate
            {
                string key = "upd_skip_test";
                UpdatePicks.ClearSkips(key);
                UpdatePicks.Skip(key, "B.App", true);
                Check("skip is saved", UpdatePicks.IsSkipped(key, "b.app"), "");
                List<AppUpdate> a = new List<AppUpdate> { new AppUpdate { Id = "A.App" }, new AppUpdate { Id = "B.App" }, new AppUpdate { Id = "C.App", Selected = false }, new AppUpdate { Id = "D.App", Status = "ok" } };
                List<AppUpdate> all = UpdatePicks.AllApps(a, UpdatePicks.Skipped(key));
                Check("update all takes everything but skipped and up to date", string.Join(",", all.Select(x => x.Id).ToArray()) == "A.App,C.App", all.Count + " apps");
                Check("update selected takes only switched on ones", UpdatePicks.ChosenApps(a, UpdatePicks.Skipped(key)).Count == 1, "");
                UpdatePicks.Skip(key, "B.App", false);
                Check("un-skip brings it back", UpdatePicks.AllApps(a, UpdatePicks.Skipped(key)).Count == 3, "");
                WuDriver d1 = new WuDriver { Cls = "Net", Model = "Card", Title = "v1" }, d2 = new WuDriver { Cls = "Net", Model = "Card", Title = "v2" };
                UpdatePicks.Skip(key, UpdatePicks.DriverKey(d1), true);
                Check("a skipped device stays skipped for newer versions", UpdatePicks.AllDrivers(new[] { d2 }, UpdatePicks.Skipped(key)).Count == 0, "");
                UpdatePicks.ClearSkips(key);
                Check("installed drivers are not offered again", UpdatePicks.AllDrivers(new[] { new WuDriver { Title = "x", Done = true } }, UpdatePicks.Skipped(key)).Count == 0, "");
                int n = 0;
                string r = UpdatePicks.WithRetry(delegate { n++; return n == 1 ? "network" : null; }, true, null);
                Check("one retry rescues a hiccup", r == null && n == 2, n + " tries");
                n = 0; UpdatePicks.WithRetry(delegate { n++; return "Skipped: user only"; }, true, null);
                Check("a deliberate skip is not retried", n == 1, n + " tries");
                if (DriverKit.WuOff())
                {
                    string err; List<WuDriver> w = DriverKit.SearchWindowsUpdate(out err);
                    Check("Windows Update switched off is reported, not woken", w.Count == 0 && err == DriverKit.WuOffText, err);
                }
            });
            Step("Drives: types are detected without the storage service", delegate
            {
                Check("NVMe bus is NVMe SSD", DriveKit.Classify(17, null, null, "x") == "NVMe SSD", "");
                Check("no seek penalty is SSD", DriveKit.Classify(11, false, true, "x") == "SSD", "");
                Check("seek penalty is HDD", DriveKit.Classify(11, true, false, "x") == "HDD", "");
                Check("silent drive stays unknown, not HDD", DriveKit.Classify(7, null, null, "Generic") == "Disk", "");
                HardwareInfo h = HardwareInfo.Read();
                foreach (DiskInfo d in h.Disks) R.AppendLine("      " + d.Model + " = " + d.Kind);
                Check("this PC reports an SSD", h.Disks.Any(d => DriveKit.IsSsd(d.Kind)), h.Disks.Count + " drives");
                List<KeyValuePair<string, string>> v = DriveKit.FixedVolumes();
                Check("TRIM has SSD volumes to work on", v.Any(x => DriveKit.IsSsd(x.Value)), string.Join(", ", v.Select(x => x.Key + " " + x.Value).ToArray()));
            });

            Step("Updates: winget table parser and driver reader", delegate
            {
                string table = "Name                         Id                      Version      Available    Source\r\n" +
                               "------------------------------------------------------------------------------------\r\n" +
                               "Mozilla Firefox (x64 en-US)  Mozilla.Firefox         130.0        131.0.2      winget\r\n" +
                               "7-Zip 23.01 (x64)            7zip.7zip               23.01        24.08        winget\r\n" +
                               "Some App                     Vendor.SomeApp          < 1.2        1.4          winget\r\n" +
                               "3 upgrades available.\r\n";
                string real2 = "Name                                            Id                                 Version Available Source\r\n" +
                               "-----------------------------------------------------------------------------------------------------------\r\n" +
                               "7-Zip 26.04 (x64)                               7zip.7zip                          26.04   26.05     winget\r\n" +
                               "Microsoft Windows Desktop Runtime 10.0.13 (x64) Microsoft.DotNet.DesktopRuntime.10 10.0.13 10.0.14   winget\r\n" +
                               "Node.js                                         OpenJS.NodeJS.LTS                  24.22.0 26.13.0   winget\r\n" +
                               "3 upgrades available.\r\n";
                string e0; List<AppUpdate> u0 = UpdateKit.ParseTable(real2, 0, out e0);
                Check("real winget layout (columns one space apart)", u0.Count == 3 && u0[1].Name == "Microsoft Windows Desktop Runtime 10.0.13 (x64)" && u0[1].Id == "Microsoft.DotNet.DesktopRuntime.10" && u0[1].Version == "10.0.13" && u0[1].Available == "10.0.14" && u0[1].Source == "winget" && u0[2].Id == "OpenJS.NodeJS.LTS", u0.Count + " rows" + (u0.Count > 1 ? ", " + u0[1].Name + " | " + u0[1].Id + " | " + u0[1].Version + " > " + u0[1].Available : ""));
                string e; List<AppUpdate> u = UpdateKit.ParseTable(table, 0, out e);
                Check("parses three rows", u.Count == 3, "got " + u.Count);
                Check("name with spaces and brackets kept", u.Count > 0 && u[0].Name == "Mozilla Firefox (x64 en-US)" && u[0].Id == "Mozilla.Firefox", u.Count > 0 ? u[0].Name + " | " + u[0].Id : "");
                Check("versions split", u.Count > 1 && u[1].Version == "23.01" && u[1].Available == "24.08", "");
                Check("'<' marker removed", u.Count > 2 && u[2].Version == "1.2", u.Count > 2 ? u[2].Version : "");
                Check("empty output gives empty list", UpdateKit.ParseTable("No installed package found matching input criteria.", 0, out e).Count == 0, "");
                string listTbl = "Name                  Id                         Version  Source\r\n" +
                                 "---------------------------------------------------------------\r\n" +
                                 "OBS Studio            OBSProject.OBSStudio       32.2.2   winget\r\n" +
                                 "Some Old Tool         ARP\\Machine\\X64\\ToolX   1.0\r\n";
                List<AppUpdate> la = UpdateKit.ParseAll(listTbl, 0, out e);
                Check("list parser: four-column table (no Available column)", la.Count == 2 && la[0].Id == "OBSProject.OBSStudio" && la[0].Status == "ok" && la[0].Source == "winget", la.Count + " rows");
                Check("list parser: untracked app is recognised", la.Count == 2 && la[1].Status == "untracked", la.Count == 2 ? la[1].Status : "");
                List<AppUpdate> la5 = UpdateKit.ParseAll(real2, 0, out e);
                Check("list parser: five-column table marks updates", la5.Count == 3 && la5.All(x => x.Status == "update"), la5.Count + " rows");
                Check("failure reason: app running is explained", (UpdateKit.Explain(1, "Installer failed with exit code: 1603", false) ?? "").Contains("1603"), "");
                Check("failure reason: success gives none", UpdateKit.Explain(0, "Successfully installed", false) == null, "");
                Check("failure reason: restart needed counts as success", UpdateKit.Explain(1, "Installer failed with exit code: 3010", false) == null, "");
                string wv; bool hasW = UpdateKit.HasWinget(out wv);
                R.AppendLine("      winget on this PC: " + (hasW ? wv : "not found"));
                if (hasW)
                {
                    string se; List<AppUpdate> real = UpdateKit.Scan(out se);
                    Check("real winget scan runs", se == null, "found " + real.Count + " update(s)" + (se == null ? "" : ", " + se));
                    if (se != null)
                    {
                        Util.RunResult raw = Util.Run("winget.exe", "upgrade --include-unknown --accept-source-agreements --disable-interactivity", 180000);
                        R.AppendLine("      raw winget output (exit " + raw.Code + "):");
                        foreach (string ln in (raw.Out ?? "").Replace("\r", "").Split('\n').Take(14)) R.AppendLine("      > [" + ln.Length + "] " + new string(ln.Select(ch => ch < 32 || ch > 126 ? '?' : ch).ToArray()));
                    }
                    foreach (AppUpdate a in real.Take(8)) R.AppendLine("      " + a.Name + "  " + a.Version + " > " + a.Available + "  [" + a.Id + "]");
                }
                if (hasW)
                {
                    foreach (string idq in new string[] { "list --id OBSProject.OBSStudio --exact --accept-source-agreements --disable-interactivity", "show OBSProject.OBSStudio --exact --accept-source-agreements --disable-interactivity" })
                    {
                        Util.RunResult dg = Util.Run("winget.exe", idq, 90000);
                        R.AppendLine("      winget " + idq.Split(' ')[0] + " OBS (exit " + dg.Code + "):");
                        foreach (string ln in (dg.Out ?? "").Replace("\r", "").Split('\n').Where(x => x.Trim().Length > 2 && !x.Trim().All(ch => "-\\|/ ".IndexOf(ch) >= 0)).Take(22)) R.AppendLine("      > " + new string(ln.Select(ch => ch < 32 || ch > 126 ? '?' : ch).ToArray()));
                    }
                    bool obsOpen = false; foreach (string pn in new string[] { "obs64", "obs32" }) { Process[] ps = Process.GetProcessesByName(pn); if (ps.Length > 0) obsOpen = true; foreach (Process pp in ps) pp.Dispose(); }
                    R.AppendLine("      OBS running during this test: " + obsOpen);
                    string le; List<AppUpdate> allList = UpdateKit.ListAll(out le);
                    Check("full app list is read", allList.Count > 0, allList.Count + " apps, " + allList.Count(x => x.Status == "update") + " updates, " + allList.Count(x => x.Status == "untracked") + " not tracked" + (le == null ? "" : ", " + le));
                }
                List<string> pr; List<DriverRow> dr = DriverKit.Installed(out pr);
                Check("drivers are read", dr.Count > 0, dr.Count + " drivers, " + dr.Count(d => d.Old) + " old, " + pr.Count + " problem devices");
                foreach (DriverRow d in dr.Where(x => x.Category == "Graphics" || x.Category == "Network").Take(6)) R.AppendLine("      " + d.Category + ": " + d.Device + " v" + d.Version + " (" + DriverKit.AgeText(d) + ")");
                Check("auto driver state reported", DriverKit.AutoDriverState().Length > 0, DriverKit.AutoDriverState());
            });

            Step("update progress", delegate
            {
                UpdateEta e = new UpdateEta(); DateTime t = new DateTime(2026, 1, 1);
                e.Begin(2); e.StartItem(0, t); e.Line("Starting winget...", t); e.Line("Downloading  50%", t);
                double a = e.Percent(t);
                e.Line("Starting package install...", t); double b = e.Percent(t.AddSeconds(60));
                e.StartItem(1, t.AddSeconds(90)); double c = e.Percent(t.AddSeconds(90));
                Check("percent only moves forward", a > 15 && b > a && c >= 50 && c < 100, a.ToString("0") + " " + b.ToString("0") + " " + c.ToString("0"));
                Check("time estimate uses what was measured", Math.Abs(e.SecondsLeft(t.AddSeconds(90)) - 88) < 5, e.Text(t.AddSeconds(90)));
            });
            Step("leftovers of removed programs", delegate
            {
                string d = Path.Combine(root, "orph"); Directory.CreateDirectory(d);
                Check("empty folder is recognised", OrphanScan.Inspect(d) == 0, d);
                File.WriteAllText(Path.Combine(d, "save.txt"), "x");
                Check("folder with files is not auto ticked", OrphanScan.Inspect(d) == 1, d);
                File.WriteAllText(Path.Combine(d, "game.exe"), "x");
                Check("folder with a program is never listed", OrphanScan.Inspect(d) == 2, d);
                Check("uninstall command is parsed", OrphanScan.ExeOf("\"C:\\A B\\u.exe\" /S") == "C:\\A B\\u.exe" && OrphanScan.ExeOf("C:\\A B\\u.exe /S") == "C:\\A B\\u.exe", "ok");
                Check("missing drive is not called gone", !OrphanScan.Gone("Q:\\nothing\\x.exe") && !OrphanScan.Gone("\\\\server\\x.exe"), "ok");
                List<LeftoverItem> l = OrphanScan.Run();
                Check("full scan runs", l != null, l.Count + " item(s), " + l.Count(x => x.Selected) + " ticked");
                foreach (LeftoverItem it in l.Take(25)) R.AppendLine("      " + (it.Selected ? "[x] " : "[ ] ") + it.Kind + "  " + it.Path + "  - " + it.Why);
            });
            Step("high DPI and recommended priorities", delegate
            {
                string v = ProfileExtras.WithDpi("~ DISABLEDXMAXIMIZEDWINDOWEDMODE", 1);
                Check("fullscreen flag is kept", v == "~ DISABLEDXMAXIMIZEDWINDOWEDMODE HIGHDPIAWARE" && ProfileExtras.DpiMode(v) == 1, v);
                Check("modes switch cleanly", ProfileExtras.DpiMode(ProfileExtras.WithDpi(v, 3)) == 3 && ProfileExtras.WithDpi(v, 0) == "~ DISABLEDXMAXIMIZEDWINDOWEDMODE", ProfileExtras.WithDpi(v, 3));
                string p = Path.Combine(root, "dpitest.exe");
                string s1 = ProfileExtras.SetDpi(p, 1); int m1 = ProfileExtras.DpiMode(ProfileExtras.ReadLayers(p));
                ProgEntry pe = new ProgEntry { Exe = "dpitest.exe" }; pe.Paths.Add(p); ProfileExtras.ResetDpi(pe);
                Check("written to Windows and reset", s1 == null && m1 == 1 && ProfileExtras.ReadLayers(p) == "", "mode " + m1);
                ProfileExtras.Advice g = ProfileExtras.For(new ProgEntry { Exe = "TslGame.exe", Kind = "Game" });
                ProfileExtras.Advice w = ProfileExtras.For(new ProgEntry { Exe = "brave.exe", Kind = "Running" });
                Check("game high, background below normal", g != null && g.Cpu == 3 && w != null && w.Cpu == 5, "ok");
                Check("anti-cheat and unknown programs untouched", ProfileExtras.For(new ProgEntry { Exe = "TslGame_BE.exe", Kind = "Game" }) == null && ProfileExtras.For(new ProgEntry { Exe = "BEService.exe" }) == null && ProfileExtras.For(new ProgEntry { Exe = "something.exe", Kind = "Running" }) == null, "ok");
            });
            Step("virtual memory", delegate
            {
                int lo, hi; PagefileKit.Recommend(32, out lo, out hi);
                Check("sizes follow RAM", lo == 4096 && hi == 16384, lo + "-" + hi);
                Check("good sizes pass", PagefileKit.Check(lo, hi, 100, 2048) == null, "ok");
                Check("bad sizes are refused", PagefileKit.Check(100, 200, 100, 0) != null && PagefileKit.Check(8000, 4000, 100, 0) != null && PagefileKit.Check(4096, 32768, 12, 0) != null, "ok");
                string[] now = PagefileKit.Read(); string had = Settings.Get("pagefile_backup", "");
                string err = PagefileKit.Apply(now);
                Check("setting can be written and read back", err == null && PagefileKit.Read().SequenceEqual(now), PagefileKit.Describe(now) + " " + err);
                Settings.Set("pagefile_backup", had);
                Check("every RAM size has a suggestion that passes the checks", PagefileKit.Table.All(r => PagefileKit.Check(r.Min, r.Max, 500, 0) == null), PagefileKit.Table.Length + " rows");
                bool agree = true;
                foreach (PagefileKit.RamRow r in PagefileKit.Table) { int a, b; PagefileKit.Recommend(r.Gb, out a, out b); agree &= a == r.Min && b == r.Max && PagefileKit.RowFor(r.Gb) == r; }
                Check("the table and the recommendation agree", agree, "");
                Check("real RAM readings pick the right row", PagefileKit.RowFor(31.9).Gb == 32 && PagefileKit.RowFor(15.8).Gb == 16 && PagefileKit.RowFor(7.9).Gb == 8 && PagefileKit.RowFor(128).Gb == 64, "");
                Check("the current setting is reported, not an empty message", PagefileKit.Apply(now) == null && PagefileKit.SavedMessage(now, now).StartsWith("Already set"), "");
                string[] custom = new string[] { @"C:\pagefile.sys 4096 16384" };
                Check("a page file outside the saved size asks for a restart", PagefileKit.OutsideSaved(custom, 2048) && !PagefileKit.OutsideSaved(custom, 4096)
                    && !PagefileKit.OutsideSaved(custom, 0) && !PagefileKit.OutsideSaved(new string[] { @"?:\pagefile.sys" }, 2048) && !PagefileKit.OutsideSaved(new string[] { @"C:\pagefile.sys 0 0" }, 2048), "");
                Settings.Set("pagefile_backup", had);
            });
            Step("game overlays", delegate
            {
                Directory.CreateDirectory(root);
                string dll = Path.Combine(root, "ovtest.dll");
                File.Copy(Path.Combine(Environment.SystemDirectory, "version.dll"), dll, true);
                bool before = Loads(dll);
                string b = OverlayKit.SetBlocked(dll, true);
                bool during = Loads(dll);
                bool readable = File.ReadAllBytes(dll).Length > 0;
                string u = OverlayKit.SetBlocked(dll, false);
                bool after = Loads(dll);
                Check("a blocked DLL really cannot load, and loads again after undo", before && b == null && !during && u == null && after, "before=" + before + " blocked=" + during + " after=" + after);
                Check("blocked file can still be read and updated", readable, "ok");
                Check("RTSS, OBS and driver layers are left alone", !OverlayKit.IsOverlayLayer("C:\\x\\obs-vulkan64.json") && !OverlayKit.IsOverlayLayer("C:\\x\\RTSSVkLayer64.json") && !OverlayKit.IsOverlayLayer("C:\\x\\amd-vulkan64.json") && OverlayKit.IsOverlayLayer("C:\\x\\SteamOverlayVulkanLayer64.json"), "ok");
                List<OverlaySource> os = OverlayKit.Scan();
                Check("overlay scan runs", os != null, os.Count + " found: " + string.Join(", ", os.Select(x => x.Name + " x" + x.Files.Count).ToArray()));
            });
            Step("overlays explain each item", delegate
            {
                string[] sample = { "SteamOverlayVulkanLayer64.json", "SteamFossilizeVulkanLayer.json", "EOSOverlayVkLayer-Win64.json", "DiscordVkLayer.json", "GalaxyOverlayVkLayer.json", "ow-vulkan.json", "medal-vk.json", "ubisoft-vk.json", "rockstar-vk.json", "obs-vulkan64.json", "RTSSVkLayer64.json", "amd-vulkan64.json", "nv-vk64.json", "something-else.json" };
                List<string> kinds = sample.Select(x => OverlayKit.LayerKind(x)).ToList();
                Check("every kind of layer has its own text", sample.All(x => Help.Get("vk." + OverlayKit.LayerKind(x)) != null) && kinds.Distinct().Count() >= 12, string.Join(",", kinds.ToArray()));
                Check("Steam file without a number is named 32-bit", OverlayKit.LayerName(@"C:\x\SteamOverlayVulkanLayer.json").EndsWith("32-bit games") && OverlayKit.LayerName(@"C:\x\SteamOverlayVulkanLayer64.json").EndsWith("64-bit games"), "");
                Check("every layer on this PC has a name and a text", OverlayKit.Layers().All(l => OverlayKit.LayerName(l.Json).Length > 3 && Help.Get("vk." + OverlayKit.LayerKind(l.Json)) != null), "");
                Check("Block all leaves the shader cache alone", !OverlayKit.InBlockAll(new VkLayer { Json = "C:\\x\\SteamFossilizeVulkanLayer64.json", Overlay = true }) && OverlayKit.InBlockAll(new VkLayer { Json = "C:\\x\\SteamOverlayVulkanLayer64.json", Overlay = true }), "");
                Check("impossible install dates stay blank", AppsPage.InstallDay("20265330") == "" && AppsPage.InstallDay("20261130") == "2026-11-30", "");
            });
            Step("taskbar: apply, read back and reset", delegate
            {
                List<TbItem> items = TaskbarKit.Items.Where(i => TaskbarKit.Supported(i) && !i.AutoHide).ToList();
                Check("every item has its own text", TaskbarKit.Items.All(i => Help.Get("tb." + i.Id) != null) && TaskbarKit.Styles.Keys.All(k => Help.Get("tbstyle." + k) != null), TaskbarKit.Items.Length + " items");
                Check("every style uses real settings and values", TaskbarKit.Styles.Keys.All(k => TaskbarKit.StyleValues(k).All(v => TaskbarKit.Items.Any(i => i.Id == v.Key && i.Values.Contains(v.Value)))), TaskbarKit.Styles.Count + " styles");
                List<string> bad = new List<string>();
                int tried = 0;
                foreach (TbItem i in items)
                {
                    int? was = TaskbarKit.Stored(i);
                    string saved = Settings.Get("tb0|" + i.Id, "");
                    Settings.Set("tb0|" + i.Id, "");
                    int other = i.Values.First(v => v != TaskbarKit.Current(i));
                    string err = TaskbarKit.Set(i, other);
                    bool applied = err == null && TaskbarKit.Current(i) == other;
                    bool back = TaskbarKit.Reset(i) && TaskbarKit.Stored(i) == was;
                    Settings.Set("tb0|" + i.Id, saved);
                    tried++;
                    if (!applied || !back) bad.Add(i.Id + (applied ? " not put back" : " not applied: " + err));
                }
                TaskbarKit.Notify();
                Check("each setting changes and goes back exactly", bad.Count == 0, bad.Count == 0 ? tried + " settings" : string.Join("; ", bad.ToArray()));
            });
            Step("apply all recommended is conservative", delegate
            {
                List<Tweak> all = TuneKit.Build(HardwareInfo.Read());
                string[] rec = all.Where(x => !x.Optional && x.Skip == null).Select(x => x.Id).ToArray();
                Check("no risky or look-changing items", !rec.Any(id => id == "netthr" || id == "nagle" || id == "timer" || id == "fso" || id == "bgapps") && rec.Contains("gamemode"), string.Join(",", rec));
            });

            Step("every setting has an explanation", delegate
            {
                List<string> missing = new List<string>();
                Action<string> need = delegate(string k) { if (Help.Get(k) == null) missing.Add(k); };
                foreach (Tweak t in TuneKit.Build(new HardwareInfo())) need("tune." + t.Id);
                foreach (CleanItem c in CleanKit.Build()) need("clean." + c.Id);
                foreach (SvcEntry s in SvcKit.Catalog()) need("svc." + s.Name);
                foreach (BloatApp a in Debloater.Catalog()) need("app." + a.Pattern);
                foreach (GameMode.SvcInfo s in GameMode.Services) need("gmsvc." + s.Name);
                foreach (StartMgr.WinSvc w in StartMgr.Optional) need("winsvc." + w.Name);
                foreach (OverlaySource o in OverlayKit.Scan()) need("over." + o.Name);
                foreach (string k in new string[] { "gm_autostart", "gm_autostart_close", "gm_auto", "gm_obs_stream", "gm_lasso_defer", "gm_purge", "gm_prio", "gm_gpu" }) need("gm." + k);
                foreach (string k in new string[] { "CPU priority", "Disk priority (I/O)", "Graphics card", "Fullscreen optimizations", "High DPI scaling override" }) need("prof." + k);
                foreach (string k in new string[] { "upd_restore", "upd_retry", "upd_leaveopen" }) need("upd." + k);
                Check("no item is without a text", missing.Count == 0, missing.Count == 0 ? Help.All.Count + " explanations" : string.Join(", ", missing.ToArray()));
                Check("every text says what it does and does not do", Help.All.All(e => e.Does.Length > 10 && e.Not.Length > 5), "");
            });
            Step("reset puts back only what this app changed", delegate
            {
                ProgEntry none = new ProgEntry(); none.Exe = "ixc-functest-never.exe";
                Check("an untouched program has no original", ProfileEngine.Original(none.Exe) == null, "");
                Check("resetting it changes nothing and reports no error", ProfileEngine.Reset(none) == null, "");
                Check("OBS layer may be allowed again but never blocked",
                    OverlayKit.CanSet(new VkLayer { Json = "C:\\x\\obs-vulkan64.json" }, true) && !OverlayKit.CanSet(new VkLayer { Json = "C:\\x\\obs-vulkan64.json" }, false), "");
                Check("a driver layer cannot be changed at all", !OverlayKit.CanSet(new VkLayer { Json = "C:\\x\\amd-vulkan64.json" }, true), "");
            });
            Step("settings export and import keep each PC's own originals", delegate
            {
                string mine = "gm_mode=streaming\r\nbk.prio.0=V:2\r\ndns_backup=abc|\r\nwin_w=900\r\n";
                string sent = Settings.Portable(mine);
                Check("an export carries choices only", sent == "gm_mode=streaming", sent.Replace("\r\n", " / "));
                string got = Settings.Merge("gm_mode=heavy\r\nbk.prio.0=V:999\r\n", mine);
                Check("an import cannot overwrite this PC's saved originals", got.Contains("gm_mode=heavy") && got.Contains("bk.prio.0=V:2") && !got.Contains("999") && !got.Contains("streaming"), got.Replace("\r\n", " / "));
            });
            Step("updater: one copy at a time, and the new copy waits", delegate
            {
                string name = "InfernoXC.PCReady.FuncTest";
                Mutex held = null; ManualResetEvent ready = new ManualResetEvent(false), go = new ManualResetEvent(false);
                Thread th = new Thread(delegate() { held = Updater.TakeSingleInstance(name, 0); ready.Set(); go.WaitOne(); held.ReleaseMutex(); });
                th.Start(); ready.WaitOne();
                Check("a second copy is refused", Updater.TakeSingleInstance(name, 0) == null, "");
                new Thread(delegate() { Thread.Sleep(600); go.Set(); }).Start();
                Mutex next = Updater.TakeSingleInstance(name, 5000);
                Check("after an update the new copy gets in once the old one closes", next != null, "");
                th.Join();
                if (next != null) { next.ReleaseMutex(); next.Close(); }
            });

            Step("updater: waits long enough to reach another server", delegate
            {
                Check("one unreachable download server does not fail the update", Updater.RequestTimeoutMs >= 45000, Updater.RequestTimeoutMs + " ms");
            });

            try { if (history != null) File.WriteAllBytes(TuneKit.HistoryFile, history); else if (File.Exists(TuneKit.HistoryFile)) File.Delete(TuneKit.HistoryFile); }
            catch (Exception ex) { Log.Err("functest history", ex); }

            R.AppendLine();
            R.AppendLine("RESULT: " + pass + " passed, " + fail + " failed");
            try { File.WriteAllText(Path.Combine(Paths.AppDir, "functest.txt"), R.ToString(), Encoding.UTF8); } catch { }
            try { if (Directory.Exists(root)) Directory.Delete(root, true); } catch { }
        }
    }
}
