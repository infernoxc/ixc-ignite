using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using Microsoft.Win32;

namespace InfernoXC
{
    /// <summary>The "leave this one alone" lists, the choice rules and the update options.</summary>
    public static class UpdatePicks
    {
        public const string Apps = "upd_skip_apps";
        public const string Drivers = "upd_skip_drivers";

        static string Clean(string id) { return (id ?? "").Replace(";", ",").Replace("\r", " ").Replace("\n", " ").Trim(); }

        public static HashSet<string> Skipped(string list)
        {
            return new HashSet<string>(Settings.Get(list, "").Split(new[] { ';' }, StringSplitOptions.RemoveEmptyEntries), StringComparer.OrdinalIgnoreCase);
        }
        public static bool IsSkipped(string list, string id) { return Skipped(list).Contains(Clean(id)); }
        public static void Skip(string list, string id, bool skip)
        {
            HashSet<string> s = Skipped(list);
            if (skip) s.Add(Clean(id)); else s.Remove(Clean(id));
            Settings.Set(list, string.Join(";", s.ToArray()));
        }
        public static void ClearSkips(string list) { Settings.Set(list, ""); }

        public static List<AppUpdate> AllApps(IEnumerable<AppUpdate> apps, HashSet<string> skip)
        {
            return apps.Where(a => a.Status == "update" && !skip.Contains(Clean(a.Id))).ToList();
        }
        public static List<AppUpdate> ChosenApps(IEnumerable<AppUpdate> apps, HashSet<string> skip)
        {
            return AllApps(apps, skip).Where(a => a.Selected).ToList();
        }

        public static string DriverKey(WuDriver d) { return Clean(string.IsNullOrEmpty(d.Model) ? d.Title : d.Cls + " " + d.Model); }
        public static List<WuDriver> AllDrivers(IEnumerable<WuDriver> list, HashSet<string> skip)
        {
            return list.Where(d => !d.Done && !skip.Contains(DriverKey(d))).ToList();
        }
        public static List<WuDriver> ChosenDrivers(IEnumerable<WuDriver> list, HashSet<string> skip)
        {
            return AllDrivers(list, skip).Where(d => d.Selected).ToList();
        }

        /// <summary>Runs an update; tries once more if it failed for a reason that was not a deliberate skip.</summary>
        public static string WithRetry(Func<string> attempt, bool retry, Action<string> say)
        {
            string e = attempt();
            if (e == null || !retry || e.StartsWith("Skipped")) return e;
            if (say != null) say("That failed. Trying once more...");
            return attempt();
        }

        /// <summary>Returns a plain sentence; ok is false only when no usable restore point exists.</summary>
        public static string RestorePoint(out bool ok) { return RestorePoint("IXC PC Ready before updates", out ok); }

        public static string RestorePoint(string name, out bool ok)
        {
            ok = false;
            string script = "$ErrorActionPreference='Stop'; try { $b=@(Get-ComputerRestorePoint).Count; $l=@(Get-ComputerRestorePoint | Select-Object -Last 1).SequenceNumber; Checkpoint-Computer -Description '" + name + "' -RestorePointType APPLICATION_INSTALL -WarningAction SilentlyContinue; $n=@(Get-ComputerRestorePoint | Select-Object -Last 1).SequenceNumber; if($n -ne $l){'NEW'} elseif($b -gt 0){'RECENT'} else {'NONE'} } catch { 'ERR ' + $_.Exception.Message }";
            Util.RunResult r = Util.Run("powershell.exe", "-NoProfile -ExecutionPolicy Bypass -Command \"" + script + "\"", 180000);
            string o = (r.Out ?? "").Trim();
            if (o.EndsWith("NEW")) { ok = true; return "Restore point created."; }
            if (o.EndsWith("RECENT")) { ok = true; return "Windows already has a recent restore point, so it did not add another."; }
            return "Could not make a restore point" + (o.StartsWith("ERR ") ? ": " + o.Substring(4) : ".");
        }

        public static UIElement Options()
        {
            StackPanel p = new StackPanel();
            p.Children.Add(Option("upd_restore", true, "Restore point before updating", "Makes a Windows restore point first, so system changes can be rolled back.", false));
            p.Children.Add(Option("upd_retry", true, "Retry a failed app once", "A second try fixes most download hiccups.", false));
            p.Children.Add(Option("upd_leaveopen", false, "Leave open apps alone", "Apps that are running are passed over without asking, so Update all never closes your work.", true));
            return p;
        }

        static UIElement Option(string key, bool def, string title, string detail, bool last)
        {
            ToggleButton sw = UK.Sw(Settings.GetBool(key, def));
            sw.Click += delegate { Settings.SetBool(key, sw.IsChecked == true); };
            return Safety.WithReset(Help.Mark(UK.Row(title, detail, null, sw, last), "upd." + key), "Back to the default", delegate { Settings.SetBool(key, def); sw.IsChecked = def; });
        }
    }
}
