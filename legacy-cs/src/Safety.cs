using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Threading;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Threading;

namespace InfernoXC
{
    /// <summary>A restore point before the first change, and the small "Reset" buttons.</summary>
    public static class Safety
    {
        static bool _done;      // a restore point exists for this run, or the person chose to go on without one

        public static bool Auto
        {
            get { return Settings.GetBool("restore_auto", true); }
            set { Settings.SetBool("restore_auto", value); }
        }

        /// <summary>
        /// Call before changing Windows. The first time in a run it makes a restore point and waits for it.
        /// False means the person chose not to go on. Every setting also keeps its own saved original.
        /// </summary>
        public static bool Ready()
        {
            if (_done || !Auto) return true;
            bool ok; string msg = CreateWithWindow(out ok);
            if (ok) { _done = true; TuneKit.Record(msg); return true; }
            MessageBoxResult r = Dlg.Show(msg + "\n\nGo on without a restore point? The app still saves the original value of each setting, so its Reset buttons work.\n\nTo fix restore points: Settings & About > Restore points > Open System Protection.",
                Brand.Name, MessageBoxButton.YesNo, MessageBoxImage.Warning);
            if (r != MessageBoxResult.Yes) return false;
            _done = true;
            return true;
        }

        /// <summary>Makes a restore point now while a small window says so. The window stays responsive.</summary>
        public static string CreateWithWindow(out bool ok)
        {
            Window main = Application.Current.MainWindow;
            TextBlock t = UK.T("Making a Windows restore point first. This can take up to a minute...", "Body");
            t.Margin = new Thickness(22); t.TextWrapping = TextWrapping.Wrap;
            Window w = new Window { Title = Brand.Name, Width = 380, SizeToContent = SizeToContent.Height, ResizeMode = ResizeMode.NoResize, ShowInTaskbar = false, Content = t, Background = UK.Br("Card2Brush"), WindowStyle = WindowStyle.ToolWindow };
            if (main != null && main.IsVisible) { w.Owner = main; w.WindowStartupLocation = WindowStartupLocation.CenterOwner; }
            else w.WindowStartupLocation = WindowStartupLocation.CenterScreen;

            string result = "Could not make a restore point.";
            bool good = false;
            DispatcherFrame frame = new DispatcherFrame();
            Dispatcher d = Dispatcher.CurrentDispatcher;
            ThreadPool.QueueUserWorkItem(delegate
            {
                try { bool g; result = UpdatePicks.RestorePoint("IXC PC Ready before changes", out g); good = g; }
                catch (Exception ex) { result = "Could not make a restore point: " + ex.Message; }
                d.BeginInvoke(new Action(delegate { frame.Continue = false; }));
            });
            bool was = main == null || main.IsEnabled;
            if (main != null) main.IsEnabled = false;
            w.Show();
            Dispatcher.PushFrame(frame);
            w.Close();
            if (main != null) main.IsEnabled = was;
            ok = good;
            if (good) _done = true;
            return result;
        }

        // ------------------------------------------------------------- reset buttons

        /// <summary>A small "Reset" button: puts one thing back to how it was.</summary>
        public static Button ResetButton(string tip, Action reset)
        {
            Button b = UK.Btn("Reset", false, delegate(object s, RoutedEventArgs e)
            {
                e.Handled = true;
                try { reset(); }
                catch (Exception ex) { Log.Err("reset", ex); Dlg.Show("Could not reset: " + ex.Message, Brand.Name, MessageBoxButton.OK, MessageBoxImage.Warning); }
            });
            b.Style = UK.S("MiniBtn");
            b.Margin = new Thickness(8, 0, 0, 0);
            b.VerticalAlignment = VerticalAlignment.Center;
            b.ToolTip = tip;
            b.Tag = "reset";
            return b;
        }

        /// <summary>Adds the Reset button to the title line of a row made by UK.Row.</summary>
        public static Border WithReset(Border row, string tip, Action reset)
        {
            Grid g = row == null ? null : row.Child as Grid;
            StackPanel sp = g == null ? null : g.Children[0] as StackPanel;
            if (sp == null || sp.Children.Count == 0) return row;
            WrapPanel line = sp.Children[0] as WrapPanel;
            if (line == null)
            {
                TextBlock title = sp.Children[0] as TextBlock;
                if (title == null) return row;
                sp.Children.RemoveAt(0);
                title.TextWrapping = TextWrapping.Wrap;
                title.VerticalAlignment = VerticalAlignment.Center;
                line = new WrapPanel();
                line.Children.Add(title);
                sp.Children.Insert(0, line);
            }
            line.Children.Add(ResetButton(tip, reset));
            return row;
        }

        /// <summary>The "Reset this section" button at the top of a category.</summary>
        public static Button SectionReset(Panel content, string label, Action reset)
        {
            Button b = ResetButton("Puts everything in this section back", reset);
            b.Content = label;
            b.FontSize = 12;
            b.HorizontalAlignment = HorizontalAlignment.Right;
            b.Margin = new Thickness(0, 0, 0, 6);
            content.Children.Insert(0, b);
            return b;
        }

        // ------------------------------------------------------------- everything at once

        /// <summary>Puts back every Windows change that has a saved original. Returns one line per area.</summary>
        public static List<string> ResetEverything()
        {
            List<string> done = new List<string>();
            Action<string, Func<string>> step = delegate(string name, Func<string> f)
            {
                try { done.Add(name + ": " + f()); }
                catch (Exception ex) { Log.Err("reset all " + name, ex); done.Add(name + ": FAILED - " + ex.Message); }
            };
            step("Smart Tune", delegate
            {
                int n = 0, bad = 0;
                foreach (Tweak t in TuneKit.Build(new HardwareInfo()))
                {
                    if (t.AppSet == null || !t.AppSet()) continue;
                    try { t.Off(); n++; } catch (Exception ex) { bad++; Log.Err("reset " + t.Id, ex); }
                }
                return n + " setting(s) put back" + (bad > 0 ? ", " + bad + " failed" : "");
            });
            step("App profiles", delegate { return ProfileEngine.ResetAll() + " program(s) put back"; });
            step("Services", delegate
            {
                List<SvcEntry> l = SvcKit.Catalog(); SvcKit.Read(l);
                int n = 0;
                foreach (SvcEntry s in l) if (s.Exists && SvcKit.Changed(s) && SvcKit.Restore(s) == null) n++;
                return n + " restored";
            });
            step("Startup", delegate { return StartMgr.ResetAll() + " item(s) put back"; });
            step("Game overlays", delegate
            {
                int n = 0;
                foreach (OverlaySource s in OverlayKit.Scan())
                    foreach (string f in s.Files) if (OverlayKit.IsBlocked(f) && OverlayKit.SetBlocked(f, false) == null) n++;
                foreach (VkLayer l in OverlayKit.Layers()) if (OverlayKit.ResetLayer(l)) n++;
                return n + " allowed again";
            });
            step("Taskbar", delegate { return TaskbarKit.ResetAll() + " setting(s) put back"; });
            step("DNS", delegate { if (!DnsKit.HasBackup()) return "not changed by this app"; return DnsKit.Restore() ?? "put back"; });
            step("Virtual memory", delegate { if (Settings.Get("pagefile_backup", "") == "") return "not changed by this app"; return PagefileKit.Undo() ?? "put back (restart to apply)"; });
            TuneKit.Record("Reset everything: " + string.Join("; ", done.ToArray()));
            return done;
        }

        /// <summary>Restore point controls for the Settings page.</summary>
        public static UIElement RestorePanel()
        {
            StackPanel p = new StackPanel();
            TextBlock note = UK.T("Before the first change in each session the app makes a Windows restore point. A restore point covers Windows settings, not your documents or deleted files.", "Muted");
            note.TextWrapping = TextWrapping.Wrap;
            p.Children.Add(note);
            System.Windows.Controls.Primitives.ToggleButton sw = UK.Sw(Auto);
            sw.Click += delegate { Auto = sw.IsChecked == true; };
            p.Children.Add(WithReset(Help.Mark(UK.Row("Restore point before changes", "On by default.", null, sw, true), "set.restoreauto"), "Back to on", delegate { Auto = true; sw.IsChecked = true; }));
            TextBlock msg = UK.T("", "Body"); msg.TextWrapping = TextWrapping.Wrap; msg.Margin = new Thickness(0, 8, 0, 0);
            WrapPanel b = new WrapPanel { Margin = new Thickness(0, 8, 0, 0) };
            b.Children.Add(UK.Btn("Create restore point now", true, delegate { bool ok; msg.Text = CreateWithWindow(out ok); if (ok) TuneKit.Record(msg.Text); }));
            b.Children.Add(UK.Btn("Open System Restore", false, delegate { Start("rstrui.exe"); }));
            b.Children.Add(UK.Btn("Open System Protection", false, delegate { Start("SystemPropertiesProtection.exe"); }));
            b.Children.Add(UK.Btn("Reset everything this app changed", false, delegate
            {
                if (Dlg.Show("Put back every Windows change made by this app?\n\nSmart Tune settings, app profiles, services, startup items, overlays, taskbar settings, DNS and virtual memory return to their saved originals. Removed apps and deleted temporary files are not brought back.", Brand.Name, MessageBoxButton.YesNo, MessageBoxImage.Question) != MessageBoxResult.Yes) return;
                msg.Text = string.Join("\n", ResetEverything().ToArray());
            }));
            b.Children.Add(Help.AfterButton("btn.resetall"));
            p.Children.Add(b);
            p.Children.Add(msg);
            return p;
        }

        static void Start(string exe)
        {
            try { Process.Start(new ProcessStartInfo(exe) { UseShellExecute = true }); }
            catch (Exception ex) { Log.Err(ex); }
        }
    }
}
