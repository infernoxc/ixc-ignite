using System;
using System.Collections.Generic;
using System.Linq;
using Microsoft.Win32;

namespace InfernoXC
{
    /// <summary>The "high DPI scaling override" from a program's Compatibility tab, and the recommended priorities.</summary>
    public static class ProfileExtras
    {
        const string LayerKey = @"Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers";
        static readonly string[] DpiFlags = new string[] { "HIGHDPIAWARE", "DPIUNAWARE", "GDIDPISCALING" };

        public static readonly string[] DpiText = new string[] { "Not set", "Application", "System", "System (Enhanced)" };

        /// <summary>The new Layers value for a mode: other compatibility flags are kept.</summary>
        public static string WithDpi(string current, int mode)
        {
            List<string> t = (current ?? "").Split(new char[] { ' ' }, StringSplitOptions.RemoveEmptyEntries).Where(x => x != "~" && !DpiFlags.Contains(x)).ToList();
            if (mode == 1) t.Add("HIGHDPIAWARE");
            else if (mode == 2) t.Add("DPIUNAWARE");
            else if (mode == 3) { t.Add("GDIDPISCALING"); t.Add("DPIUNAWARE"); }
            return t.Count == 0 ? "" : "~ " + string.Join(" ", t.ToArray());
        }

        public static int DpiMode(string value)
        {
            string[] t = (value ?? "").Split(' ');
            if (t.Contains("HIGHDPIAWARE")) return 1;
            if (t.Contains("GDIDPISCALING")) return 3;
            return t.Contains("DPIUNAWARE") ? 2 : 0;
        }

        public static string ReadLayers(string path)
        {
            try { using (RegistryKey k = Registry.CurrentUser.OpenSubKey(LayerKey)) return k == null ? "" : Convert.ToString(k.GetValue(path) ?? ""); }
            catch { return ""; }
        }

        public static string SetDpi(string path, int mode)
        {
            try
            {
                string cur = ReadLayers(path);
                // remember the first state once, for Reset
                if (Settings.Get("dpi0|" + path, "-") == "-") Settings.Set("dpi0|" + path, DpiMode(cur).ToString());
                string next = WithDpi(cur, mode);
                using (RegistryKey k = Registry.CurrentUser.CreateSubKey(LayerKey))
                {
                    if (next.Length == 0) k.DeleteValue(path, false); else k.SetValue(path, next, RegistryValueKind.String);
                }
                return DpiMode(ReadLayers(path)) == mode ? null : "Windows did not keep the DPI setting.";
            }
            catch (Exception ex) { Log.Err("dpi", ex); return ex.Message; }
        }

        public static string ResetDpi(ProgEntry e)
        {
            string err = null;
            foreach (string p in e.Paths)
            {
                int was;
                if (!int.TryParse(Settings.Get("dpi0|" + p, "-"), out was)) continue;
                string a = SetDpi(p, was); if (a != null) err = a;
            }
            return err;
        }

        // ------------------------------------------------------------- recommended priorities

        public class Advice { public ProgEntry Entry; public int Cpu, Io; public string Why; }

        static readonly string[] Streaming = new string[] { "obs64.exe", "obs32.exe", "streamlabs obs.exe", "wavelink.exe" };
        static readonly string[] Background = new string[] {
            "brave.exe", "chrome.exe", "msedge.exe", "firefox.exe", "opera.exe", "steamwebhelper.exe", "epicgameslauncher.exe", "epicwebhelper.exe",
            "eadesktop.exe", "upc.exe", "battle.net.exe", "galaxyclient.exe", "spotify.exe", "onedrive.exe", "dropbox.exe", "googledrivefs.exe",
            "ms-teams.exe", "teams.exe", "slack.exe", "telegram.exe", "whatsapp.exe", "claude.exe", "node.exe", "qbittorrent.exe", "utorrent.exe",
            "ccxprocess.exe", "adobearm.exe", "acrobat.exe", "winrar.exe" };
        static readonly string[] NotAGame = new string[] { "crash", "report", "launcher", "unins", "setup", "redist", "helper", "updater", "install", "_be", "_zk", "_eac" };

        /// <summary>What to set for one program, or null to leave it as it is. Never touches protected programs.</summary>
        public static Advice For(ProgEntry e)
        {
            string exe = (e.Exe ?? "").ToLowerInvariant();
            if (exe.Length == 0 || ProfileEngine.IsProtected(e.Exe) || ProfileEngine.IfeoBlocked(e.Exe)) return null;
            if (Streaming.Contains(exe)) return new Advice { Entry = e, Cpu = 6, Io = 2, Why = "streaming: Above normal, so it stays smooth without fighting the game" };
            if (exe == "discord.exe") return new Advice { Entry = e, Cpu = 5, Io = 2, Why = "voice chat: Below normal" };
            if (Background.Contains(exe)) return new Advice { Entry = e, Cpu = 5, Io = 1, Why = "background app: Below normal, low disk" };
            if (e.Kind == "Game" && !NotAGame.Any(x => exe.Contains(x))) return new Advice { Entry = e, Cpu = 3, Io = 3, Why = "game: High" };
            return null;
        }

        public static List<Advice> Plan(IEnumerable<ProgEntry> entries)
        {
            return entries.Select(x => For(x)).Where(a => a != null && (a.Entry.St.Cpu != a.Cpu || a.Entry.St.Io != a.Io)).ToList();
        }
    }
}
