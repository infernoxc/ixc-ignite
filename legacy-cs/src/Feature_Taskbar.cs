using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using Microsoft.Win32;

namespace InfernoXC
{
    /// <summary>One taskbar setting: a per-user registry value (or auto-hide) with a short list of choices.</summary>
    public class TbItem
    {
        public string Id, Group, Title, Detail, Sub, Name;
        public string[] Labels;
        public int[] Values;
        public int Default;          // what Windows uses when the value is not there
        public int MinBuild;         // 0 = Windows 10 and 11
        public bool AutoHide;        // set through the Windows taskbar call, not the registry
    }

    /// <summary>
    /// The taskbar settings Windows itself has. The value found before the first change is saved, so Reset puts it back
    /// (or removes the value if there was none). Nothing is injected into Explorer and no system file is changed.
    /// </summary>
    public static class TaskbarKit
    {
        const string Adv = @"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
        const string Themes = @"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

        public static readonly TbItem[] Items = new TbItem[]
        {
            Item("align", "Layout", "Icon position", "Where Start and your app icons sit.", Adv, "TaskbarAl", 1, 22000, new[] { "Left", "Centre" }, new[] { 0, 1 }),
            Item("search", "Layout", "Search", "The search box next to Start.", @"Software\Microsoft\Windows\CurrentVersion\Search", "SearchboxTaskbarMode", 2, 0, new[] { "Hidden", "Icon only", "Search box" }, new[] { 0, 1, 2 }),
            Item("taskview", "Layout", "Task view button", "The button that shows all open windows and desktops.", Adv, "ShowTaskViewButton", 1, 0, new[] { "Hide", "Show" }, new[] { 0, 1 }),
            new TbItem { Id = "autohide", Group = "Layout", Title = "Hide the taskbar automatically", Detail = "It slides away until you move the pointer to the screen edge.", AutoHide = true, Labels = new[] { "Off", "On" }, Values = new[] { 0, 1 }, Default = 0 },

            Item("combine", "Buttons", "Group the buttons of one app", "Whether several windows of an app share one button.", Adv, "TaskbarGlomLevel", 0, 22621, new[] { "Always", "When full", "Never" }, new[] { 0, 1, 2 }),
            Item("badges", "Buttons", "Unread badges on buttons", "The small counters, for example on chat apps.", Adv, "TaskbarBadges", 1, 0, new[] { "Off", "On" }, new[] { 0, 1 }),
            Item("flash", "Buttons", "Flashing buttons", "An app may flash its button to ask for attention.", Adv, "TaskbarFlashing", 1, 22000, new[] { "Off", "On" }, new[] { 0, 1 }),
            Item("endtask", "Buttons", "End task in the right-click menu", "Close a frozen app straight from its taskbar button.", Adv + @"\TaskbarDeveloperSettings", "TaskbarEndTask", 0, 22631, new[] { "Off", "On" }, new[] { 0, 1 }),
            Item("animations", "Buttons", "Taskbar animations", "The small movements when buttons open and close.", Adv, "TaskbarAnimations", 1, 0, new[] { "Off", "On" }, new[] { 0, 1 }),

            Item("seconds", "Clock and corner", "Seconds in the clock", "Shows 12:30:45 instead of 12:30. Uses a little more power.", Adv, "ShowSecondsInSystemClock", 0, 22621, new[] { "Off", "On" }, new[] { 0, 1 }),
            Item("desktopcorner", "Clock and corner", "Show desktop corner", "Click the far corner of the taskbar to see the desktop.", Adv, "TaskbarSd", 1, 22000, new[] { "Off", "On" }, new[] { 0, 1 }),

            Item("monitors", "Second screen", "Taskbar on every screen", "A taskbar on your other monitors too.", Adv, "MMTaskbarEnabled", 1, 0, new[] { "Main only", "Every screen" }, new[] { 0, 1 }),
            Item("monitorapps", "Second screen", "Where app buttons appear", "With a taskbar on every screen.", Adv, "MMTaskbarMode", 0, 0, new[] { "All taskbars", "Main and its screen", "Its screen only" }, new[] { 0, 1, 2 }),

            Item("colour", "Colour", "Taskbar and Start colour", "Windows mode: changes the taskbar and Start, not your apps.", Themes, "SystemUsesLightTheme", 1, 0, new[] { "Dark", "Light" }, new[] { 0, 1 }),
            Item("accent", "Colour", "Accent colour on the taskbar", "Paints the taskbar in your Windows accent colour. Needs the dark colour.", Themes, "ColorPrevalence", 0, 0, new[] { "Off", "On" }, new[] { 0, 1 }),
            Item("transparency", "Colour", "See-through effects", "Transparency of the taskbar, Start and menus.", Themes, "EnableTransparency", 1, 0, new[] { "Off", "On" }, new[] { 0, 1 }),
        };

        static TbItem Item(string id, string group, string title, string detail, string sub, string name, int def, int minBuild, string[] labels, int[] values)
        {
            return new TbItem { Id = id, Group = group, Title = title, Detail = detail, Sub = sub, Name = name, Default = def, MinBuild = minBuild, Labels = labels, Values = values };
        }

        /// <summary>Ready-made looks: setting id and value. Anything not listed is left as it is.</summary>
        public static readonly Dictionary<string, string> Styles = new Dictionary<string, string>
        {
            { "Windows 11", "align=1 search=2 taskview=1 combine=0 badges=1 flash=1 seconds=0 desktopcorner=1 autohide=0" },
            { "Classic", "align=0 search=1 taskview=1 combine=2 badges=1 flash=1 seconds=1 desktopcorner=1 autohide=0" },
            { "Clean", "align=1 search=0 taskview=0 combine=0 badges=0 flash=1 seconds=0 desktopcorner=1" },
            { "Gaming", "align=0 search=0 taskview=0 combine=1 badges=0 flash=0 endtask=1" },
        };

        public static string StyleText(string name)
        {
            if (name == "Windows 11") return "Centred icons, search box, one button per app: how Windows 11 comes.";
            if (name == "Classic") return "Icons on the left, a button for every window, clock with seconds.";
            if (name == "Clean") return "Centred and quiet: no search, no Task view, no badges.";
            return "Left, no search or Task view, nothing flashing during a match, End task on right-click.";
        }

        public static IEnumerable<KeyValuePair<string, int>> StyleValues(string name)
        {
            return Styles[name].Split(' ').Select(p => new KeyValuePair<string, int>(p.Substring(0, p.IndexOf('=')), int.Parse(p.Substring(p.IndexOf('=') + 1))));
        }

        public static TbItem Get(string id) { return Items.First(i => i.Id == id); }

        public static int Build
        {
            get
            {
                int b;
                using (RegistryKey k = Registry.LocalMachine.OpenSubKey(@"SOFTWARE\Microsoft\Windows NT\CurrentVersion"))
                    return k != null && int.TryParse(Convert.ToString(k.GetValue("CurrentBuildNumber")), out b) ? b : 0;
            }
        }

        public static bool Supported(TbItem i) { return i.MinBuild == 0 || Build >= i.MinBuild; }

        // ------------------------------------------------------------- auto-hide, through the documented taskbar call

        [StructLayout(LayoutKind.Sequential)]
        struct AppBarData
        {
            public int cbSize;
            public IntPtr hWnd;
            public uint uCallbackMessage, uEdge;
            public int left, top, right, bottom;
            public IntPtr lParam;
        }

        [DllImport("shell32.dll")]
        static extern UIntPtr SHAppBarMessage(uint message, ref AppBarData data);

        [DllImport("user32.dll", CharSet = CharSet.Unicode)]
        static extern IntPtr FindWindow(string cls, string name);

        [DllImport("user32.dll", CharSet = CharSet.Unicode)]
        static extern IntPtr SendMessageTimeout(IntPtr hwnd, uint msg, IntPtr wParam, string lParam, uint flags, uint timeout, out IntPtr result);

        static AppBarData Bar()
        {
            AppBarData d = new AppBarData();
            d.cbSize = Marshal.SizeOf(typeof(AppBarData));
            d.hWnd = FindWindow("Shell_TrayWnd", null);
            return d;
        }

        static int ReadAutoHide()
        {
            AppBarData d = Bar();
            return ((ulong)SHAppBarMessage(4, ref d) & 1) != 0 ? 1 : 0;      // ABM_GETSTATE, ABS_AUTOHIDE
        }

        static void WriteAutoHide(int on)
        {
            AppBarData d = Bar();
            ulong state = (ulong)SHAppBarMessage(4, ref d);
            d.lParam = (IntPtr)(long)(on == 1 ? state | 1UL : state & ~1UL);
            SHAppBarMessage(10, ref d);                                      // ABM_SETSTATE
        }

        // ------------------------------------------------------------- read, write, reset

        /// <summary>The value in Windows now, or null when it is not there.</summary>
        public static int? Stored(TbItem i)
        {
            if (i.AutoHide) return ReadAutoHide();
            using (RegistryKey k = Registry.CurrentUser.OpenSubKey(i.Sub))
            {
                object v = k == null ? null : k.GetValue(i.Name);
                return v is int ? (int?)(int)v : null;
            }
        }

        public static int Current(TbItem i) { int? v = Stored(i); return v.HasValue ? v.Value : i.Default; }

        static string BackupKey(TbItem i) { return "tb0|" + i.Id; }

        public static bool Changed(TbItem i) { return Settings.Get(BackupKey(i), "").Length > 0; }

        static void Put(TbItem i, int? value)
        {
            if (i.AutoHide) { WriteAutoHide(value ?? 0); return; }
            using (RegistryKey k = Registry.CurrentUser.CreateSubKey(i.Sub))
            {
                if (value.HasValue) k.SetValue(i.Name, value.Value, RegistryValueKind.DWord);
                else k.DeleteValue(i.Name, false);
            }
        }

        /// <summary>Tells Explorer and apps to read their settings again.</summary>
        public static void Notify()
        {
            IntPtr r;
            foreach (string what in new string[] { "TraySettings", "ImmersiveColorSet" })
                SendMessageTimeout((IntPtr)0xFFFF, 0x1A, IntPtr.Zero, what, 2, 2000, out r);   // WM_SETTINGCHANGE
        }

        /// <summary>Sets one value, saving what was there first. Null when Windows kept it.</summary>
        public static string Set(TbItem i, int value)
        {
            try
            {
                if (!Changed(i)) { int? was = Stored(i); Settings.Set(BackupKey(i), was.HasValue ? was.Value.ToString() : "none"); }
                Put(i, value);
                if (i.AutoHide) Thread.Sleep(150);
                if (Current(i) != value) return "Windows did not keep the change.";
                TuneKit.Record("Taskbar: " + i.Title + " = " + Label(i, value));
                return null;
            }
            catch (UnauthorizedAccessException) { return "Windows protects this setting on your version. Change it in Settings > Personalisation > Taskbar."; }
            catch (Exception ex) { Log.Err("taskbar " + i.Id, ex); return ex.Message; }
        }

        /// <summary>Puts one setting back to what it was before this app. False when there was nothing to put back.</summary>
        public static bool Reset(TbItem i)
        {
            string was = Settings.Get(BackupKey(i), "");
            if (was.Length == 0) return false;
            try
            {
                int v;
                Put(i, int.TryParse(was, out v) ? (int?)v : null);
                Settings.Set(BackupKey(i), "");
                TuneKit.Record("Taskbar: " + i.Title + " put back");
                return true;
            }
            catch (Exception ex) { Log.Err("taskbar reset " + i.Id, ex); return false; }
        }

        public static int ResetAll()
        {
            int n = 0;
            foreach (TbItem i in Items) if (Reset(i)) n++;
            if (n > 0) Notify();
            return n;
        }

        public static string Label(TbItem i, int value)
        {
            int at = Array.IndexOf(i.Values, value);
            return at >= 0 ? i.Labels[at] : value.ToString();
        }

        // ------------------------------------------------------------- StartAllBack

        /// <summary>The settings program of StartAllBack, or null when it is not installed.</summary>
        public static string StartAllBack
        {
            get
            {
                foreach (string root in new string[] { Environment.GetEnvironmentVariable("ProgramW6432"), Environment.GetEnvironmentVariable("ProgramFiles(x86)"), Environment.GetEnvironmentVariable("LOCALAPPDATA") })
                {
                    if (string.IsNullOrEmpty(root)) continue;
                    string f = Path.Combine(root, @"StartAllBack\StartAllBackCfg.exe");
                    if (File.Exists(f)) return f;
                }
                return null;
            }
        }

        /// <summary>Closes Explorer; Windows starts it again by itself. Returns false if it did not come back.</summary>
        public static bool RestartExplorer()
        {
            int session = Process.GetCurrentProcess().SessionId;
            foreach (Process p in Process.GetProcessesByName("explorer"))
                try { if (p.SessionId == session) p.Kill(); } catch (Exception ex) { Log.Err("explorer", ex); }
            for (int n = 0; n < 32; n++)
            {
                Thread.Sleep(250);
                if (FindWindow("Shell_TrayWnd", null) != IntPtr.Zero) return true;
            }
            return false;
        }
    }

    public class TaskbarPage : PageBase
    {
        readonly TextBlock _msg;
        readonly StackPanel _host;

        public TaskbarPage() : base("Taskbar", "Choose how your taskbar looks and behaves. Every change is saved first and can be put back.")
        {
            StackPanel top = new StackPanel();
            _msg = UK.T("Pick a ready-made style, or set each item below. Changes show at once; a few need the taskbar restarted.", "Body");
            _msg.TextWrapping = TextWrapping.Wrap;
            _msg.Margin = new Thickness(0, 0, 0, 10);
            top.Children.Add(_msg);
            WrapPanel b = new WrapPanel();
            b.Children.Add(UK.Btn("Restart taskbar", false, delegate { Restart(); }));
            b.Children.Add(Help.AfterButton("btn.tbrestart"));
            b.Children.Add(UK.Btn("Reset all taskbar changes", false, delegate
            {
                int n = TaskbarKit.ResetAll();
                Say(n == 0 ? "Nothing to reset: this app has not changed your taskbar." : "Put back " + n + " setting(s) to how they were.");
                Build();
            }));
            top.Children.Add(b);
            Body.Children.Add(UK.Card(top));
            _host = new StackPanel();
            Body.Children.Add(_host);
        }

        public override void Shown() { Build(); }

        void Say(string text) { _msg.Text = text; }

        void Build()
        {
            _host.Children.Clear();
            string sab = TaskbarKit.StartAllBack;
            if (sab != null)
            {
                StackPanel p = new StackPanel();
                TextBlock t = UK.T("StartAllBack is installed on this PC. It can draw the taskbar and Start menu itself, so some settings here may make no visible difference. Its classic style, taskbar position and Start menu are changed in StartAllBack.", "Body");
                t.TextWrapping = TextWrapping.Wrap;
                t.Margin = new Thickness(0, 0, 0, 10);
                p.Children.Add(t);
                WrapPanel w = new WrapPanel();
                w.Children.Add(UK.Btn("Open StartAllBack settings", true, delegate
                {
                    try { Process.Start(new ProcessStartInfo(sab) { UseShellExecute = true }); }
                    catch (Exception ex) { Say("Could not open it: " + ex.Message); }
                }));
                w.Children.Add(Help.AfterButton("btn.startallback"));
                p.Children.Add(w);
                _host.Children.Add(UK.Card(p));
            }

            StackPanel styles = new StackPanel();
            foreach (string name in TaskbarKit.Styles.Keys)
            {
                string style = name;
                bool on = TaskbarKit.StyleValues(name).All(v => { TbItem i = TaskbarKit.Get(v.Key); return !TaskbarKit.Supported(i) || TaskbarKit.Current(i) == v.Value; });
                Button use = UK.Btn(on ? "In use" : "Use this style", !on, delegate { Apply(style); });
                use.Margin = new Thickness(0);
                use.MinWidth = 124;
                Border row = UK.Row(name, TaskbarKit.StyleText(name), null, use, false);
                Help.Mark(row, "tbstyle." + name);
                styles.Children.Add(row);
            }
            _host.Children.Add(UK.Section("Ready-made styles", "One click changes several settings together", styles, true, null));

            foreach (string group in TaskbarKit.Items.Select(i => i.Group).Distinct().ToArray())
            {
                List<TbItem> items = TaskbarKit.Items.Where(i => i.Group == group && TaskbarKit.Supported(i)).ToList();
                if (items.Count == 0) continue;
                StackPanel rows = new StackPanel();
                foreach (TbItem item in items) rows.Children.Add(Row(item));
                Safety.SectionReset(rows, "Reset this section", delegate
                {
                    int n = items.Count(x => TaskbarKit.Reset(x));
                    TaskbarKit.Notify();
                    Say(n == 0 ? "Nothing to reset in that section." : "Put back " + n + " setting(s).");
                    Build();
                });
                _host.Children.Add(UK.Section(group, items.Count + " setting" + (items.Count == 1 ? "" : "s"), rows, true, null));
            }
        }

        Border Row(TbItem item)
        {
            int now = TaskbarKit.Current(item);
            WrapPanel choices = new WrapPanel { MaxWidth = 340, HorizontalAlignment = HorizontalAlignment.Right };
            for (int n = 0; n < item.Values.Length; n++)
            {
                int value = item.Values[n];
                Button c = UK.Btn(item.Labels[n], value == now, delegate { Change(item, value); });
                c.Margin = new Thickness(4, 2, 0, 2);
                choices.Children.Add(c);
            }
            Border row = UK.Row(item.Title, item.Detail, null, choices, false);
            string here = item.AutoHide ? "Now: " + TaskbarKit.Label(item, now)
                : "HKCU\\" + item.Sub + "\n    " + item.Name + " = " + (TaskbarKit.Stored(item).HasValue ? TaskbarKit.Stored(item).Value.ToString() : "(not set, so Windows uses " + item.Default + ")");
            Help.Mark(row, "tb." + item.Id, here);
            return Safety.WithReset(row, "Back to how it was before this app", delegate
            {
                if (!TaskbarKit.Reset(item)) { Say("Nothing to reset: this app has not changed " + item.Title + "."); return; }
                TaskbarKit.Notify();
                Say(item.Title + " is back to how it was.");
                Build();
            });
        }

        void Change(TbItem item, int value)
        {
            if (TaskbarKit.Current(item) == value) { Say(item.Title + " is already " + TaskbarKit.Label(item, value) + "."); return; }
            if (!Safety.Ready()) return;
            string err = TaskbarKit.Set(item, value);
            TaskbarKit.Notify();
            Say(err ?? "Applied: " + item.Title + " is now " + TaskbarKit.Label(item, value) + ".");
            Build();
        }

        void Apply(string style)
        {
            if (!Safety.Ready()) return;
            int changed = 0;
            List<string> failed = new List<string>();
            foreach (KeyValuePair<string, int> v in TaskbarKit.StyleValues(style))
            {
                TbItem i = TaskbarKit.Get(v.Key);
                if (!TaskbarKit.Supported(i) || TaskbarKit.Current(i) == v.Value) continue;
                if (TaskbarKit.Set(i, v.Value) == null) changed++; else failed.Add(i.Title);
            }
            TaskbarKit.Notify();
            Say("Applied the " + style + " style: " + changed + " setting(s) changed." + (failed.Count > 0 ? " Windows did not allow: " + string.Join(", ", failed.ToArray()) + "." : "") + " If something has not moved, press Restart taskbar.");
            Build();
        }

        void Restart()
        {
            if (Dlg.Show("Restart the taskbar now?\n\nIt disappears for a few seconds. Open File Explorer windows close. Your apps and games keep running.", Brand.Name, MessageBoxButton.YesNo, MessageBoxImage.Question) != MessageBoxResult.Yes) return;
            Say("Restarting the taskbar...");
            UK.Bg(delegate { return TaskbarKit.RestartExplorer(); }, delegate(object o)
            {
                Say(o is bool && (bool)o ? "The taskbar has restarted." : "The taskbar did not come back by itself. Press Ctrl+Shift+Esc, choose Run new task, type explorer and press Enter.");
                Build();
            });
        }
    }
}
