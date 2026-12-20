using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using Microsoft.Win32;

namespace InfernoXC
{
    /// <summary>Virtual memory (page file) with sizes that fit the installed RAM. The old setting is kept for undo.</summary>
    public static class PagefileKit
    {
        const string Key = @"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management";
        public const string Managed = @"?:\pagefile.sys";

        public class RamRow
        {
            public int Gb, Min, Max;
            public string Label;
        }

        /// <summary>Suggested start and maximum size (MB) for each amount of RAM. Rules of thumb, not a law.</summary>
        public static readonly RamRow[] Table = new RamRow[]
        {
            new RamRow { Gb = 4, Min = 6144, Max = 12288, Label = "4 GB" },
            new RamRow { Gb = 8, Min = 8192, Max = 16384, Label = "8 GB" },
            new RamRow { Gb = 12, Min = 8192, Max = 16384, Label = "12 GB" },
            new RamRow { Gb = 16, Min = 8192, Max = 16384, Label = "16 GB" },
            new RamRow { Gb = 24, Min = 4096, Max = 16384, Label = "24 GB" },
            new RamRow { Gb = 32, Min = 4096, Max = 16384, Label = "32 GB" },
            new RamRow { Gb = 48, Min = 4096, Max = 8192, Label = "48 GB" },
            new RamRow { Gb = 64, Min = 4096, Max = 8192, Label = "64 GB or more" },
        };

        /// <summary>The table row for this PC. Windows reports a little less than the installed amount, so allow for that.</summary>
        public static RamRow RowFor(double ramGb)
        {
            foreach (RamRow r in Table) if (ramGb <= r.Gb + 1.5) return r;
            return Table[Table.Length - 1];
        }

        public static void Recommend(double ramGb, out int min, out int max)
        {
            RamRow r = RowFor(ramGb);
            min = r.Min; max = r.Max;
        }

        /// <summary>Null when the sizes can be used, otherwise why not. Sizes are in MB.</summary>
        public static string Check(int min, int max, double freeGb, int currentMb)
        {
            if (min < 1024) return "The starting size must be at least 1024 MB. Smaller can stop crash dumps and some games.";
            if (max < min) return "The maximum cannot be smaller than the starting size.";
            if (max > 65536) return "More than 65536 MB gives nothing on a gaming PC.";
            double need = (max - currentMb) / 1024.0 + 10;
            if (freeGb < need) return "Not enough free space on the Windows drive: " + freeGb.ToString("0") + " GB free, " + need.ToString("0") + " GB needed.";
            return null;
        }

        public static string[] Read()
        {
            using (RegistryKey k = Registry.LocalMachine.OpenSubKey(Key))
                return (k == null ? null : k.GetValue("PagingFiles") as string[]) ?? new string[0];
        }

        public static string Describe(string[] v)
        {
            if (v.Length == 0 || v.All(x => x.Trim().Length == 0)) return "No page file";
            if (v.Any(x => x.StartsWith("?:"))) return "Managed by Windows";
            return string.Join(", ", v.Where(x => x.Trim().Length > 0).Select(x =>
            {
                string[] p = x.Split(' ');
                if (p.Length < 3) return x;
                return p[0].Substring(p[0].IndexOf('\\') >= 4 ? p[0].IndexOf('\\') - 2 : 0, 2) + (p[1] == "0" ? " size chosen by Windows" : " " + p[1] + " to " + p[2] + " MB");
            }).ToArray());
        }

        static void Write(string[] v)
        {
            using (RegistryKey k = Registry.LocalMachine.OpenSubKey(Key, true)) k.SetValue("PagingFiles", v, RegistryValueKind.MultiString);
            if (!Read().SequenceEqual(v)) throw new InvalidOperationException("Windows did not keep the setting.");
        }

        public static string Apply(string[] v)
        {
            try
            {
                if (Settings.Get("pagefile_backup", "") == "") Settings.Set("pagefile_backup", string.Join("|", Read()));
                Write(v);
                TuneKit.Record("Virtual memory: " + Describe(v));
                return null;
            }
            catch (Exception ex) { Log.Err("pagefile", ex); return ex.Message; }
        }

        public static string Undo()
        {
            try
            {
                string b = Settings.Get("pagefile_backup", "");
                if (b == "") return "Nothing to undo: this app has not changed it.";
                Write(b.Split('|'));
                Settings.Set("pagefile_backup", "");
                TuneKit.Record("Virtual memory put back");
                return null;
            }
            catch (Exception ex) { Log.Err("pagefile undo", ex); return ex.Message; }
        }

        public static string SystemDrive { get { return Path.GetPathRoot(Environment.SystemDirectory); } }

        [DllImport("kernel32.dll")]
        static extern ulong GetTickCount64();

        /// <summary>True when the page file was changed after Windows last started, so it is not in use yet.</summary>
        static bool WaitingForRestart()
        {
            long ticks;
            if (!long.TryParse(Settings.Get("pagefile_changed", ""), out ticks)) return false;
            return new DateTime(ticks) > DateTime.UtcNow - TimeSpan.FromMilliseconds(GetTickCount64());
        }

        static int FileMb()
        {
            try { return (int)(new FileInfo(Path.Combine(SystemDrive, "pagefile.sys")).Length / 1048576); }
            catch { return 0; }
        }

        /// <summary>True when the file on disk does not fit the saved custom size, so Windows has not started using it yet.</summary>
        public static bool OutsideSaved(string[] saved, int fileMb)
        {
            if (saved == null || saved.Length != 1 || fileMb <= 0) return false;
            string[] p = saved[0].Split(new char[] { ' ' }, StringSplitOptions.RemoveEmptyEntries);
            int lo, hi;
            if (p.Length < 3 || !int.TryParse(p[p.Length - 2], out lo) || !int.TryParse(p[p.Length - 1], out hi) || lo <= 0 || hi <= 0) return false;
            return fileMb < lo || fileMb > hi;
        }

        /// <summary>What to tell the person after saving <paramref name="after"/> over <paramref name="before"/>.</summary>
        public static string SavedMessage(string[] before, string[] after)
        {
            if (before.SequenceEqual(after)) return "Already set to " + Describe(after) + ". Nothing needed to change.";
            return "Applied and checked: Windows now has " + Describe(after) + " saved. Restart the PC to start using it.";
        }

        /// <summary>Checks the sizes, saves them and reads them back. Returns whether it worked and what to say.</summary>
        static string Save(int lo, int hi, out bool ok)
        {
            ok = false;
            string drive = SystemDrive;
            string bad = Check(lo, hi, new DriveInfo(drive).AvailableFreeSpace / 1073741824.0, FileMb());
            if (bad != null) return "Not applied. " + bad;
            return Write(new string[] { Path.Combine(drive, "pagefile.sys") + " " + lo + " " + hi }, out ok);
        }

        static string Write(string[] v, out bool ok)
        {
            string[] before = Read();
            string err = Apply(v);
            ok = err == null;
            if (!ok) return "Not applied. " + err;
            if (!before.SequenceEqual(v)) Settings.Set("pagefile_changed", DateTime.UtcNow.Ticks.ToString());
            return SavedMessage(before, v);
        }

        public static Expander Panel(double ramGb)
        {
            StackPanel sp = new StackPanel();
            RamRow mine = RowFor(ramGb);

            TextBlock now = UK.T("", "H2");
            TextBlock state = UK.T("", "Muted");
            state.Margin = new Thickness(0, 4, 0, 10);
            Action refresh = delegate
            {
                now.Text = "Saved setting: " + Describe(Read());
                int mb = FileMb();
                state.Text = (WaitingForRestart() || OutsideSaved(Read(), mb) ? "Restart needed: Windows still uses the old size until you restart. " : "")
                    + (mb > 0 ? "Page file on disk right now: " + mb + " MB." : "");
            };
            refresh();
            sp.Children.Add(now); sp.Children.Add(state);

            TextBox min = new TextBox { Style = UK.S("Box"), Width = 120, Height = 34, Text = mine.Min.ToString(), Margin = new Thickness(0, 0, 14, 8) };
            TextBox max = new TextBox { Style = UK.S("Box"), Width = 120, Height = 34, Text = mine.Max.ToString(), Margin = new Thickness(0, 0, 8, 8) };

            TextBlock msg = UK.T("", "Body");
            msg.TextWrapping = TextWrapping.Wrap;
            Border banner = new Border { CornerRadius = new CornerRadius(8), BorderThickness = new Thickness(1), Padding = new Thickness(12, 8, 12, 8), Margin = new Thickness(0, 10, 0, 0), Child = msg, Visibility = Visibility.Collapsed };
            Action<string, string> say = delegate(string text, string level)
            {
                SolidColorBrush c = (SolidColorBrush)UK.Br(level == "Good" ? "GoodBrush" : level == "Bad" ? "WarnBrush" : "MutedBrush");
                banner.Background = new SolidColorBrush(Color.FromArgb(36, c.Color.R, c.Color.G, c.Color.B));
                banner.BorderBrush = c;
                msg.Text = text;
                banner.Visibility = Visibility.Visible;
                refresh();
                banner.BringIntoView();
            };

            sp.Children.Add(UK.T("Suggested size for each amount of RAM", "Body"));
            Grid table = new Grid { Margin = new Thickness(0, 6, 0, 4), HorizontalAlignment = HorizontalAlignment.Left };
            foreach (double w in new double[] { 150, 90, 90, 90 }) table.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(w) });
            Action<int, int, string, bool> cell = delegate(int row, int col, string text, bool strong)
            {
                TextBlock t = UK.T(text, strong ? "Body" : "Muted");
                if (strong) t.FontWeight = FontWeights.SemiBold;
                t.VerticalAlignment = VerticalAlignment.Center;
                t.Margin = new Thickness(8, 3, 0, 3);
                Grid.SetRow(t, row); Grid.SetColumn(t, col);
                table.Children.Add(t);
            };
            table.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            cell(0, 0, "Your RAM", false); cell(0, 1, "Start (MB)", false); cell(0, 2, "Max (MB)", false);
            int n = 1;
            foreach (RamRow r in Table)
            {
                RamRow row = r;
                bool own = r == mine;
                table.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
                if (own)
                {
                    Border hi = new Border { Background = new SolidColorBrush(Color.FromArgb(45, 0x22, 0xE4, 0xFF)), CornerRadius = new CornerRadius(6) };
                    Grid.SetRow(hi, n); Grid.SetColumnSpan(hi, 4);
                    table.Children.Add(hi);
                }
                cell(n, 0, r.Label + (own ? "  (this PC)" : ""), own);
                cell(n, 1, r.Min.ToString(), own); cell(n, 2, r.Max.ToString(), own);
                Button fill = UK.Btn("Fill in", false, delegate
                {
                    min.Text = row.Min.ToString(); max.Text = row.Max.ToString();
                    say("Filled in " + row.Min + " and " + row.Max + " MB. Nothing is saved yet: press Apply these sizes.", "Info");
                });
                fill.Style = UK.S("MiniBtn");
                fill.Margin = new Thickness(8, 2, 8, 2);
                fill.HorizontalAlignment = HorizontalAlignment.Left;
                Grid.SetRow(fill, n); Grid.SetColumn(fill, 3);
                table.Children.Add(fill);
                n++;
            }
            sp.Children.Add(table);
            TextBlock note = UK.T("These are rules of thumb. A page file helps avoid out-of-memory crashes; it does not add FPS. Letting Windows manage it is also fine.", "Muted");
            note.TextWrapping = TextWrapping.Wrap;
            note.Margin = new Thickness(0, 0, 0, 12);
            sp.Children.Add(note);

            WrapPanel inputs = new WrapPanel();
            TextBlock a = UK.T("Start (MB)  ", "Body"), b = UK.T("Maximum (MB)  ", "Body");
            a.VerticalAlignment = b.VerticalAlignment = VerticalAlignment.Center;
            a.Margin = b.Margin = new Thickness(0, 0, 0, 8);
            inputs.Children.Add(a); inputs.Children.Add(min); inputs.Children.Add(b); inputs.Children.Add(max);
            sp.Children.Add(inputs);

            Action<int, int> save = delegate(int lo, int hi)
            {
                if (!Safety.Ready()) { say("Not applied: you chose not to go on without a restore point.", "Bad"); return; }
                bool ok;
                string text = Save(lo, hi, out ok);
                say(text, ok ? "Good" : "Bad");
            };
            WrapPanel btns = new WrapPanel();
            btns.Children.Add(UK.Btn("Apply these sizes", true, delegate
            {
                int lo, hi;
                if (!int.TryParse(min.Text.Trim(), out lo) || !int.TryParse(max.Text.Trim(), out hi)) { say("Not applied. Type whole numbers in MB.", "Bad"); return; }
                save(lo, hi);
            }));
            btns.Children.Add(UK.Btn("Use recommended (" + mine.Min + " / " + mine.Max + ")", false, delegate
            {
                min.Text = mine.Min.ToString(); max.Text = mine.Max.ToString();
                save(mine.Min, mine.Max);
            }));
            btns.Children.Add(UK.Btn("Let Windows manage", false, delegate
            {
                if (!Safety.Ready()) { say("Not applied: you chose not to go on without a restore point.", "Bad"); return; }
                bool ok;
                string text = Write(new string[] { Managed }, out ok);
                say(text, ok ? "Good" : "Bad");
            }));
            btns.Children.Add(UK.Btn("Reset", false, delegate
            {
                string[] before = Read();
                string err = Undo();
                if (err == null && !before.SequenceEqual(Read())) Settings.Set("pagefile_changed", DateTime.UtcNow.Ticks.ToString());
                say(err == null ? "Put back to " + Describe(Read()) + ", the setting from before this app. Restart to apply." : err, err == null ? "Good" : "Info");
            }));
            sp.Children.Add(btns);
            sp.Children.Add(banner);
            return UK.Section("Virtual memory", "Page file size that suits your RAM", sp, false, null);
        }
    }
}
