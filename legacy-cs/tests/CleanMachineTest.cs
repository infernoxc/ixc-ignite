using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Security.AccessControl;
using System.Text;
using System.Threading;
using Microsoft.Win32;

namespace InfernoXC
{
    /// <summary>
    /// "Does it leave the PC as it found it?" Applies every change the app can make, resets it, and compares
    /// Windows before and after. It changes real settings, so it only runs on a throw-away GitHub test machine.
    /// It is not part of the released program.
    /// </summary>
    public static class CleanMachineTest
    {
        static int pass, fail, skip;
        static readonly StringBuilder R = new StringBuilder();

        static void Check(string name, bool ok, string detail)
        {
            if (ok) pass++; else fail++;
            Line((ok ? "PASS  " : "FAIL  ") + name + (string.IsNullOrEmpty(detail) ? "" : "  -  " + detail));
        }
        static void Skip(string name, string why) { skip++; Line("SKIP  " + name + "  -  " + why); }
        static void Line(string s) { R.AppendLine(s); Console.WriteLine(s); }
        static void Step(string title, Action a)
        {
            Line(""); Line("== " + title);
            try { a(); }
            catch (Exception ex) { fail++; Line("FAIL  " + title + " threw " + ex.GetType().Name + ": " + ex.Message); Line(ex.StackTrace); }
        }

        // ------------------------------------------------------------- snapshots

        static RegistryKey Root(string hive) { return hive == "HKLM" ? Registry.LocalMachine : Registry.CurrentUser; }

        static string Val(string hive, string sub, string name)
        {
            using (RegistryKey k = Root(hive).OpenSubKey(sub))
            {
                object v = k == null ? null : k.GetValue(name, null, RegistryValueOptions.DoNotExpandEnvironmentNames);
                if (v == null) return "(absent)";
                string[] many = v as string[];
                return k.GetValueKind(name) + ":" + (many != null ? string.Join("|", many) : Convert.ToString(v));
            }
        }

        static void Seed(string hive, string sub, string name, object value, RegistryValueKind kind)
        {
            using (RegistryKey k = Root(hive).CreateSubKey(sub)) k.SetValue(name, value, kind);
        }

        static string Svc(string name)
        {
            string key = @"SYSTEM\CurrentControlSet\Services\" + name;
            return Val("HKLM", key, "Start") + " " + Val("HKLM", key, "DelayedAutostart").Replace("DWord:0", "(absent)");
        }

        static string Out(string exe, string args) { Util.RunResult r = Util.Run(exe, args, 60000); return (r.Out ?? "").Trim(); }
        static string ActivePlan() { return Out("powercfg.exe", "/getactivescheme"); }

        static List<string> Differences(Dictionary<string, string> before, Func<string, string> now)
        {
            return before.Where(kv => now(kv.Key) != kv.Value).Select(kv => kv.Key + ": was " + kv.Value + ", now " + now(kv.Key)).ToList();
        }

        static Dictionary<string, RegEntry> TuneEntries(List<Tweak> t)
        {
            Dictionary<string, RegEntry> d = new Dictionary<string, RegEntry>();
            foreach (Tweak x in t) if (x.Entries != null) foreach (RegEntry e in x.Entries) d[e.Hive + "\\" + e.Sub + "\\" + e.Name] = e;
            return d;
        }

        // ------------------------------------------------------------- main

        [STAThread]
        public static int Main()
        {
            if (Environment.GetEnvironmentVariable("GITHUB_ACTIONS") != "true")
            {
                Console.WriteLine("This test changes Windows settings. It only runs on a GitHub test machine.");
                return 2;
            }
            HardwareInfo hw = HardwareInfo.Read();
            Line("Machine: " + hw.Os + " " + hw.OsBuild);

            Step("Smart Tune: apply every setting, reset, compare (3 rounds)", delegate
            {
                for (int round = 1; round <= 3; round++)
                {
                    if (round == 2)
                    {
                        // values a real PC might already have: they must come back exactly
                        Seed("HKLM", @"SYSTEM\CurrentControlSet\Control\PriorityControl", "Win32PrioritySeparation", 2, RegistryValueKind.DWord);
                        Seed("HKLM", @"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile", "NetworkThrottlingIndex", -1, RegistryValueKind.DWord);
                        Seed("HKCU", @"Control Panel\Mouse", "MouseSpeed", "2", RegistryValueKind.String);
                        Seed("HKCU", @"Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize", "StartupDelayInMSec", 1234, RegistryValueKind.DWord);
                    }
                    List<Tweak> all = TuneKit.Build(hw).Where(x => x.Entries != null && x.Skip == null).ToList();
                    Dictionary<string, RegEntry> keys = TuneEntries(all);
                    Dictionary<string, string> before = keys.ToDictionary(k => k.Key, k => Val(k.Value.Hive, k.Value.Sub, k.Value.Name));
                    foreach (Tweak t in all) t.On();
                    List<string> off = all.Where(t => !t.IsOn()).Select(t => t.Id).ToList();
                    Check("round " + round + ": all " + all.Count + " settings apply", off.Count == 0, string.Join(",", off.ToArray()));
                    foreach (Tweak t in all) t.On();     // applying twice must not overwrite the saved original
                    foreach (Tweak t in all) t.Off();
                    List<string> diff = Differences(before, k => Val(keys[k].Hive, keys[k].Sub, keys[k].Name));
                    Check("round " + round + ": reset restores all " + before.Count + " values exactly", diff.Count == 0, string.Join("; ", diff.ToArray()));
                    foreach (Tweak t in all) t.Off();    // a second reset must change nothing
                    Check("round " + round + ": resetting again changes nothing", Differences(before, k => Val(keys[k].Hive, keys[k].Sub, keys[k].Name)).Count == 0, "");
                }
                Tweak plan = TuneKit.Build(hw).First(x => x.Id == "plan");
                string was = ActivePlan();
                try { plan.On(); plan.Off(); Check("power plan goes back to the one that was active", ActivePlan() == was, was + " -> " + ActivePlan()); }
                catch (InvalidOperationException ex) { Skip("Ultimate Performance plan", ex.Message); Check("a refused plan change leaves the plan alone", ActivePlan() == was, ""); }
            });

            Step("Debloat services: disable, reset, compare", delegate
            {
                List<SvcEntry> l = SvcKit.Catalog(); SvcKit.Read(l);
                int n = 0; List<string> bad = new List<string>();
                foreach (SvcEntry s in l.Where(x => x.Exists))
                {
                    string was = Svc(s.Name);
                    SvcKit.Disable(s); SvcKit.Read(new List<SvcEntry> { s });
                    SvcKit.Disable(s);
                    if (SvcKit.Changed(s)) { n++; SvcKit.Restore(s); }
                    if (Svc(s.Name) != was) bad.Add(s.Name + ": " + was + " -> " + Svc(s.Name));
                }
                Check("every disabled service has its start type back (" + n + " tried)", bad.Count == 0, string.Join("; ", bad.ToArray()));
            });

            Step("Startup and services: switch off, on, reset, compare", delegate
            {
                Seed("HKCU", @"Software\Microsoft\Windows\CurrentVersion\Run", "ixc-clean-test", "notepad.exe", RegistryValueKind.String);
                StartItem it = StartMgr.RunItems().FirstOrDefault(x => x.ValueName == "ixc-clean-test" || x.Name == "ixc-clean-test");
                Check("a startup entry is listed", it != null && it.Enabled, "");
                if (it != null)
                {
                    StartMgr.SetEnabled(it, false); StartMgr.SetEnabled(it, true); StartMgr.SetEnabled(it, false);
                    StartMgr.Reset(it);
                    StartItem again = StartMgr.RunItems().First(x => x.ValueName == it.ValueName);
                    Check("reset leaves it enabled, as it was", again.Enabled, "");
                    Check("the entry itself was never removed", Val("HKCU", @"Software\Microsoft\Windows\CurrentVersion\Run", "ixc-clean-test") == "String:notepad.exe", "");
                }
                int n = 0; List<string> bad = new List<string>();
                foreach (StartItem s in StartMgr.OptionalWindowsItems().Concat(StartMgr.ServiceItems(true)).Where(x => !x.Protected && x.SvcName != null))
                {
                    string was = Svc(s.SvcName);
                    try { StartMgr.SetEnabled(s, false); StartMgr.SetEnabled(s, true); StartMgr.SetEnabled(s, false); n++; } catch (InvalidOperationException) { }
                    try { StartMgr.Reset(s); } catch (InvalidOperationException ex) { bad.Add(s.SvcName + ": " + ex.Message); }
                    if (Svc(s.SvcName) != was) bad.Add(s.SvcName + ": " + was + " -> " + Svc(s.SvcName));
                }
                Check("every switched service is back to its start type (" + n + " tried)", bad.Count == 0, string.Join("; ", bad.ToArray()));
            });

            string dir = Path.Combine(Path.GetTempPath(), "ixc-clean-machine");
            Directory.CreateDirectory(dir);
            string exe = Path.Combine(dir, "ixc-clean-game.exe");
            File.Copy(Path.Combine(Environment.SystemDirectory, "ping.exe"), exe, true);
            string ifeo = ProfileEngine.IfeoRoot + @"\ixc-clean-game.exe\PerfOptions";
            string gpu = @"Software\Microsoft\DirectX\UserGpuPreferences";
            string layers = @"Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers";

            Step("App profiles: existing values survive apply and reset", delegate
            {
                Seed("HKLM", ifeo, "CpuPriorityClass", 2, RegistryValueKind.DWord);
                Seed("HKCU", gpu, exe, "SwapEffectUpgradeEnable=1;", RegistryValueKind.String);
                Seed("HKCU", layers, exe, "~ WIN8RTM", RegistryValueKind.String);
                Seed("HKLM", layers, exe, "~ DISABLEDXMAXIMIZEDWINDOWEDMODE", RegistryValueKind.String);
                Func<string> snap = delegate { return Val("HKLM", ifeo, "CpuPriorityClass") + " / " + Val("HKLM", ifeo, "IoPriority") + " / " + Val("HKCU", gpu, exe) + " / " + Val("HKCU", layers, exe) + " / " + Val("HKLM", layers, exe); };
                string was = snap();
                for (int round = 1; round <= 3; round++)
                {
                    ProgEntry e = new ProgEntry(); e.Exe = "ixc-clean-game.exe"; e.Paths.Add(exe);
                    ProfileEngine.ReadStates(new List<ProgEntry> { e });
                    List<string> errs = ProfileEngine.Apply(e, 3, 3, 2, true, true, true);
                    string d = ProfileExtras.SetDpi(exe, 1); if (d != null) errs.Add(d);
                    Check("round " + round + ": game setup is written", errs.Count == 0, string.Join("; ", errs.ToArray()));
                    ProfileEngine.ResetAll();
                    Check("round " + round + ": reset gives the same values as before", snap() == was, "was " + was + " | now " + snap());
                }
            });

            Step("Overlays and Vulkan layers: block, reset, compare", delegate
            {
                string dll = Path.Combine(dir, "ixc-overlay.dll");
                File.Copy(Path.Combine(Environment.SystemDirectory, "version.dll"), dll, true);
                Func<string> acl = delegate { return File.GetAccessControl(dll).GetSecurityDescriptorSddlForm(AccessControlSections.Access); };
                string was = acl();
                OverlayKit.SetBlocked(dll, true);
                Check("file is blocked", OverlayKit.IsBlocked(dll), "");
                OverlayKit.SetBlocked(dll, false);
                // Windows adds the "AI" bookkeeping mark when a permission list is saved again; the permissions themselves must match
                Check("permissions are the same as before", acl().Replace("D:AI(", "D:(") == was.Replace("D:AI(", "D:("), was + " | " + acl());

                string vk = @"SOFTWARE\Khronos\Vulkan\ImplicitLayers";
                string steam = @"C:\ixc\SteamOverlayVulkanLayer64.json", obs = @"C:\ixc\obs-vulkan64.json";
                Seed("HKLM", vk, steam, 0, RegistryValueKind.DWord);
                Seed("HKLM", vk, obs, 1, RegistryValueKind.DWord);
                VkLayer a = OverlayKit.Layers().First(x => x.Json == steam), b = OverlayKit.Layers().First(x => x.Json == obs);
                OverlayKit.SetLayer(a, false); OverlayKit.SetLayer(b, true);
                Check("overlay layer blocked, OBS layer allowed again", Val("HKLM", vk, steam) == "DWord:1" && Val("HKLM", vk, obs) == "DWord:0", "");
                Check("OBS layer cannot be blocked", OverlayKit.SetLayer(b, false) != null, "");
                OverlayKit.ResetLayer(a); OverlayKit.ResetLayer(b);
                Check("both layers are back", Val("HKLM", vk, steam) == "DWord:0" && Val("HKLM", vk, obs) == "DWord:1", "");
                using (RegistryKey k = Registry.LocalMachine.OpenSubKey(vk, true)) { k.DeleteValue(steam, false); k.DeleteValue(obs, false); }
            });

            Step("Taskbar: every setting and style, reset, compare", delegate
            {
                List<TbItem> items = TaskbarKit.Items.Where(i => !i.AutoHide && TaskbarKit.Supported(i)).ToList();
                Func<TbItem, string> val = i => Val("HKCU", i.Sub, i.Name);
                // seed one value that already exists, so "put back" is checked for both a value and a missing value
                Seed("HKCU", items[0].Sub, items[0].Name, items[0].Values[0], RegistryValueKind.DWord);
                for (int round = 1; round <= 2; round++)
                {
                    Dictionary<string, string> was = items.ToDictionary(i => i.Id, val);
                    List<string> failed = new List<string>();
                    foreach (TbItem i in items)
                    {
                        int other = i.Values.First(v => v != TaskbarKit.Current(i));
                        string err = TaskbarKit.Set(i, other);
                        if (err != null || TaskbarKit.Current(i) != other) failed.Add(i.Id + " " + err);
                    }
                    Check("round " + round + ": every setting can be changed", failed.Count == 0, string.Join("; ", failed.ToArray()));
                    TaskbarKit.ResetAll();
                    List<string> diff = Differences(was, id => val(TaskbarKit.Get(id)));
                    Check("round " + round + ": reset gives the same values as before", diff.Count == 0, string.Join("; ", diff.ToArray()));
                }
                Dictionary<string, string> before = items.ToDictionary(i => i.Id, val);
                foreach (string name in TaskbarKit.Styles.Keys)
                    foreach (KeyValuePair<string, int> v in TaskbarKit.StyleValues(name))
                    {
                        TbItem i = TaskbarKit.Get(v.Key);
                        if (!i.AutoHide && TaskbarKit.Supported(i)) TaskbarKit.Set(i, v.Value);
                    }
                foreach (string line in Safety.ResetEverything()) Line("      " + line);
                List<string> left = Differences(before, id => val(TaskbarKit.Get(id)));
                Check("after all four styles, Reset everything puts the taskbar back", left.Count == 0, string.Join("; ", left.ToArray()));
            });

            string mm = @"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management";
            Step("Virtual memory: change twice, reset", delegate
            {
                string was = Val("HKLM", mm, "PagingFiles");
                string a = PagefileKit.Apply(new string[] { @"C:\pagefile.sys 4096 8192" });
                string b = PagefileKit.Apply(new string[] { @"C:\pagefile.sys 2048 4096" });
                Check("page file size written", a == null && b == null, a ?? b);
                string u = PagefileKit.Undo();
                Check("page file setting is back", u == null && Val("HKLM", mm, "PagingFiles") == was, was + " -> " + Val("HKLM", mm, "PagingFiles"));
            });

            Step("DNS: change, reset", delegate
            {
                string q = "-NoProfile -Command \"Get-DnsClientServerAddress -AddressFamily IPv4 | Where-Object { $_.ServerAddresses } | ForEach-Object { $_.InterfaceAlias + '=' + ($_.ServerAddresses -join ',') }\"";
                string was = Out("powershell.exe", q);
                string a = DnsKit.Apply(new string[] { "1.1.1.1", "1.0.0.1" });
                if (a != null) { Skip("DNS change", a); return; }
                string r = DnsKit.Restore();
                Thread.Sleep(3000);
                Check("DNS servers are back", r == null && Out("powershell.exe", q) == was, was.Replace("\r\n", " ") + " -> " + Out("powershell.exe", q).Replace("\r\n", " "));
            });

            Step("Reset everything this app changed", delegate
            {
                List<Tweak> all = TuneKit.Build(hw).Where(x => x.Entries != null && x.Skip == null).ToList();
                Dictionary<string, RegEntry> keys = TuneEntries(all);
                Dictionary<string, string> before = keys.ToDictionary(k => k.Key, k => Val(k.Value.Hive, k.Value.Sub, k.Value.Name));
                List<SvcEntry> l = SvcKit.Catalog(); SvcKit.Read(l);
                Dictionary<string, string> svc = l.Where(x => x.Exists).ToDictionary(x => x.Name, x => Svc(x.Name));
                string page = Val("HKLM", mm, "PagingFiles");

                foreach (Tweak t in all) t.On();
                foreach (SvcEntry s in l.Where(x => x.Exists && x.Risk == "Low")) SvcKit.Disable(s);
                PagefileKit.Apply(new string[] { @"C:\pagefile.sys 4096 8192" });
                foreach (string line in Safety.ResetEverything()) Line("      " + line);

                List<string> diff = Differences(before, k => Val(keys[k].Hive, keys[k].Sub, keys[k].Name));
                diff.AddRange(Differences(svc, Svc));
                if (Val("HKLM", mm, "PagingFiles") != page) diff.Add("page file");
                Check("one button puts all of it back", diff.Count == 0, string.Join("; ", diff.ToArray()));
            });

            Step("Game Mode: start and stop twice", delegate
            {
                Dictionary<string, string> running = GameMode.Services.ToDictionary(s => s.Name, s => GameMode.SvcRunning(s.Name) ? "running" : "stopped");
                Dictionary<string, string> start = GameMode.Services.ToDictionary(s => s.Name, s => Svc(s.Name));
                for (int round = 1; round <= 2; round++)
                {
                    GameMode.Start();
                    Thread.Sleep(3000);
                    GameMode.End();
                    Thread.Sleep(8000);
                    List<string> stopped = running.Where(kv => kv.Value == "running" && !GameMode.SvcRunning(kv.Key)).Select(kv => kv.Key).ToList();
                    Check("round " + round + ": services that were running run again", stopped.Count == 0, string.Join(",", stopped.ToArray()));
                    // Windows itself switches BITS between manual and delayed start, depending on whether downloads are queued
                    // (learn.microsoft.com/windows/win32/bits/bits-startup-type). Game Mode never writes a start type.
                    List<string> changed = Differences(start, Svc).Where(d => !(d.StartsWith("BITS:") && !d.Contains("DWord:4"))).ToList();
                    foreach (string d in Differences(start, Svc).Except(changed)) Line("      note, changed by Windows itself: " + d);
                    Check("round " + round + ": no start type changed", changed.Count == 0, string.Join("; ", changed.ToArray()));
                }
            });

            Step("Cleaning never touches personal files or sign-ins", delegate
            {
                string home = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
                string local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
                List<string> keep = new List<string>();
                foreach (string f in new string[] { "Documents", "Desktop", "Downloads", "Pictures", "Videos", "Music", "Saved Games" })
                    keep.Add(Path.Combine(home, f, "ixc-keep-me.txt"));
                foreach (string f in new string[] { "Login Data", "Cookies", "History", "Bookmarks", @"Network\Cookies" })
                    keep.Add(Path.Combine(local, @"Google\Chrome\User Data\Default", f));
                keep.Add(Path.Combine(local, @"TslGame\Saved\Config\WindowsNoEditor\GameUserSettings.ini"));
                foreach (string f in keep) { Directory.CreateDirectory(Path.GetDirectoryName(f)); File.WriteAllText(f, "keep"); File.SetLastWriteTime(f, DateTime.Now.AddDays(-30)); }

                CleanJob job = new CleanJob();
                List<string> ran = new List<string>();
                foreach (CleanItem c in CleanKit.Build())
                {
                    if (c.Id == "dism" || c.Id == "recycle") continue;
                    CleanKit.RunItem(c, job); ran.Add(c.Id);
                }
                List<string> gone = keep.Where(f => !File.Exists(f) || File.ReadAllText(f) != "keep").ToList();
                Check("every protected file is still there after " + ran.Count + " cleaning items", gone.Count == 0, string.Join("; ", gone.ToArray()));
                Line("      errors reported by cleaning: " + job.Errors + (job.Errors > 0 ? " (" + string.Join(" | ", job.ErrorLines.Take(4).ToArray()) + ")" : ""));
            });

            Step("Restore point on a PC where System Restore is not available", delegate
            {
                bool ok; string m = UpdatePicks.RestorePoint("IXC clean machine test", out ok);
                Check("it answers in plain words instead of failing", !string.IsNullOrEmpty(m), "ok=" + ok + ": " + m);
            });

            Line("");
            Line("RESULT: " + pass + " passed, " + fail + " failed, " + skip + " skipped");
            File.WriteAllText("clean-machine.txt", R.ToString(), Encoding.UTF8);
            return fail == 0 ? 0 : 1;
        }
    }
}
