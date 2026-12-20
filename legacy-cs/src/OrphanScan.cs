using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using Microsoft.Win32;

namespace InfernoXC
{
    /// <summary>
    /// Finds leftovers of programs that are no longer on the PC, without needing to know their names.
    /// Only three things count: Apps and features entries whose files are gone, shortcuts that point to nothing,
    /// and program folders that contain no program. Anything holding files is listed but never ticked.
    /// </summary>
    public static class OrphanScan
    {
        static readonly string[] SystemFolders = new string[] {
            "windows", "microsoft", "common files", "windowsapps", "modifiablewindowsapps", "internet explorer", "dotnet", "iis", "msbuild",
            "reference assemblies", "uninstall information", "windowspowershell", "package", "nvidia", "amd", "intel", "realtek", "gigabyte",
            "battleye", "easyanticheat", "riot", "steam", "epic games", "installshield information", "common" };

        public static List<LeftoverItem> Run()
        {
            List<LeftoverItem> res = new List<LeftoverItem>();
            List<AppRow> installed = AppReader.ReadInstalled();
            DeadEntries(res);
            DeadShortcuts(res);
            Folders(res, installed);
            return res;
        }

        /// <summary>The program file inside an uninstall command, or null when it cannot be told apart safely.</summary>
        public static string ExeOf(string cmd)
        {
            if (string.IsNullOrEmpty(cmd)) return null;
            string c = Environment.ExpandEnvironmentVariables(cmd.Trim());
            if (c.StartsWith("\"")) { int e = c.IndexOf('"', 1); return e > 1 ? c.Substring(1, e - 1) : null; }
            int x = c.IndexOf(".exe", StringComparison.OrdinalIgnoreCase);
            return x > 0 ? c.Substring(0, x + 4) : null;
        }

        /// <summary>True only for a path on a fixed drive that is present now and where the file or folder is not.</summary>
        public static bool Gone(string path)
        {
            try
            {
                if (string.IsNullOrEmpty(path) || path.Length < 4 || path[1] != ':' || path[2] != '\\') return false;
                DriveInfo d = new DriveInfo(path.Substring(0, 1));
                if (d.DriveType != DriveType.Fixed || !d.IsReady) return false;
                return !File.Exists(path) && !Directory.Exists(path);
            }
            catch { return false; }
        }

        static void DeadEntries(List<LeftoverItem> res)
        {
            foreach (string up in new string[] { @"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall", @"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall", @"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall" })
            {
                try
                {
                    RegistryKey root = up.StartsWith("HKCU") ? Registry.CurrentUser : Registry.LocalMachine;
                    using (RegistryKey rk = root.OpenSubKey(up.Substring(5)))
                    {
                        if (rk == null) continue;
                        foreach (string sub in rk.GetSubKeyNames())
                        {
                            using (RegistryKey sk = rk.OpenSubKey(sub))
                            {
                                if (sk == null) continue;
                                string name = Convert.ToString(sk.GetValue("DisplayName") ?? "");
                                if (name.Length == 0 || Convert.ToString(sk.GetValue("SystemComponent")) == "1" || Convert.ToString(sk.GetValue("WindowsInstaller")) == "1") continue;
                                string us = Convert.ToString(sk.GetValue("UninstallString") ?? "");
                                if (us.IndexOf("msiexec", StringComparison.OrdinalIgnoreCase) >= 0) continue;
                                string exe = ExeOf(us);
                                string loc = Convert.ToString(sk.GetValue("InstallLocation") ?? "").Trim().Trim('"');
                                // both signs of life must be missing
                                if (exe == null || !Gone(exe) || (loc.Length > 0 && !Gone(loc))) continue;
                                res.Add(new LeftoverItem { Kind = "Registry", Path = up + "\\" + sub, Why = name + ": still listed in Apps, but its files are gone" });
                            }
                        }
                    }
                }
                catch (Exception ex) { Log.Err("orphan entries", ex); }
            }
        }

        static void DeadShortcuts(List<LeftoverItem> res)
        {
            Type t = Type.GetTypeFromProgID("WScript.Shell");
            if (t == null) return;
            object shell = Activator.CreateInstance(t);
            string[] roots = new string[] {
                Environment.GetFolderPath(Environment.SpecialFolder.StartMenu), Environment.GetFolderPath(Environment.SpecialFolder.CommonStartMenu),
                Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory), Environment.GetFolderPath(Environment.SpecialFolder.CommonDesktopDirectory) };
            foreach (string root in roots.Distinct())
            {
                foreach (string lnk in Files(root, "*.lnk", 4))
                {
                    try
                    {
                        object sc = t.InvokeMember("CreateShortcut", BindingFlags.InvokeMethod, null, shell, new object[] { lnk });
                        string target = Convert.ToString(sc.GetType().InvokeMember("TargetPath", BindingFlags.GetProperty, null, sc, null));
                        if (string.IsNullOrEmpty(target) || target.IndexOf(@"\Windows\", StringComparison.OrdinalIgnoreCase) >= 0) continue;
                        // a 32-bit style target can hide a 64-bit folder: check both before calling it gone
                        string other = target.Replace("Program Files (x86)", "Program Files");
                        if (Gone(target) && (other == target || Gone(other)))
                            res.Add(new LeftoverItem { Kind = "Shortcut", Path = lnk, Why = "Shortcut to a program that is gone: " + target });
                    }
                    catch { }
                }
            }
        }

        static IEnumerable<string> Files(string dir, string pattern, int depth)
        {
            List<string> found = new List<string>();
            try
            {
                if (string.IsNullOrEmpty(dir) || !Directory.Exists(dir)) return found;
                found.AddRange(Directory.GetFiles(dir, pattern));
                if (depth > 0) foreach (string d in Directory.GetDirectories(dir)) if ((File.GetAttributes(d) & FileAttributes.ReparsePoint) == 0) found.AddRange(Files(d, pattern, depth - 1));
            }
            catch { }
            return found;
        }

        /// <summary>0 = nothing inside, 1 = files but no program, 2 = holds a program or could not be fully read.</summary>
        public static int Inspect(string dir)
        {
            int files = 0, seen = 0;
            Stack<string> todo = new Stack<string>();
            todo.Push(dir);
            try
            {
                while (todo.Count > 0)
                {
                    string d = todo.Pop();
                    if ((File.GetAttributes(d) & FileAttributes.ReparsePoint) != 0) return 2;
                    foreach (string f in Directory.EnumerateFiles(d))
                    {
                        string e = Path.GetExtension(f).ToLowerInvariant();
                        if (e == ".exe" || e == ".dll" || e == ".sys" || e == ".msi" || e == ".bat" || e == ".cmd" || e == ".jar" || e == ".node" || e == ".pyd") return 2;
                        files++;
                        if (++seen > 4000) return 2;
                    }
                    foreach (string s in Directory.EnumerateDirectories(d)) { todo.Push(s); if (++seen > 4000) return 2; }
                }
            }
            catch { return 2; }
            return files == 0 ? 0 : 1;
        }

        static void Folders(List<LeftoverItem> res, List<AppRow> installed)
        {
            string local = Environment.GetEnvironmentVariable("LOCALAPPDATA") ?? "";
            string[] bases = new string[] { Environment.GetEnvironmentVariable("ProgramW6432"), Environment.GetEnvironmentVariable("ProgramFiles(x86)"), local.Length > 0 ? Path.Combine(local, "Programs") : null };
            List<string> known = new List<string>();
            foreach (AppRow a in installed)
            {
                if (a.LocLower != null) known.Add(a.LocLower);
                if (!string.IsNullOrEmpty(a.Name)) known.Add("name:" + a.Name.ToLowerInvariant());
                if (!string.IsNullOrEmpty(a.Publisher)) known.Add("name:" + a.Publisher.ToLowerInvariant());
            }
            foreach (string b in bases.Where(x => !string.IsNullOrEmpty(x)).Distinct(StringComparer.OrdinalIgnoreCase))
            {
                string[] dirs;
                try { dirs = Directory.GetDirectories(b); } catch { continue; }
                foreach (string dir in dirs)
                {
                    string n = Path.GetFileName(dir).ToLowerInvariant();
                    if (SystemFolders.Any(s => n.Contains(s))) continue;
                    string low = dir.ToLowerInvariant() + "\\";
                    if (known.Any(k => k.StartsWith("name:") ? (k.Length > 8 && (k.Substring(5).Contains(n) || n.Contains(k.Substring(5)))) : (k.StartsWith(low) || low.StartsWith(k)))) continue;
                    int what = Inspect(dir);
                    if (what == 2) continue;
                    res.Add(new LeftoverItem { Kind = "Folder", Path = dir, Selected = what == 0,
                        Why = what == 0 ? "Empty program folder" : "No program inside, only files. Open it and look before ticking",
                        Size = what == 0 ? 0 : CleanKit.DirSize(dir) });
                }
            }
        }
    }
}
