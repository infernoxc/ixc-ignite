using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Text;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Threading;

namespace InfernoXC
{
    /// <summary>One explanation: shown when the pointer rests on a "?" mark, and written into docs/ for GitHub.</summary>
    public class HelpEntry
    {
        public string Key, Page, Title, Does, Not, Undo, Change = "";
    }

    public static class Help
    {
        public static string DocsBase { get { return Brand.RepoUrl + "/blob/main/docs/"; } }

        static List<HelpEntry> _all;
        static Dictionary<string, HelpEntry> _map;

        public static List<HelpEntry> All { get { Load(); return _all; } }

        public static HelpEntry Get(string key)
        {
            Load();
            HelpEntry e;
            return key != null && _map.TryGetValue(key, out e) ? e : null;
        }

        public static string Anchor(string key)
        {
            StringBuilder b = new StringBuilder();
            foreach (char c in key.ToLowerInvariant()) b.Append(char.IsLetterOrDigit(c) ? c : '-');
            return b.ToString().Trim('-');
        }

        public static string Url(HelpEntry e) { return DocsBase + e.Page + ".md" + (e.Key.StartsWith("page.") ? "" : "#" + Anchor(e.Key)); }

        static void Load()
        {
            if (_map != null) return;
            _all = new List<HelpEntry>();
            _map = new Dictionary<string, HelpEntry>();
            HelpText.Fill();
        }

        internal static HelpEntry Put(string key, string page, string title, string does, string not, string undo)
        {
            HelpEntry e = new HelpEntry { Key = key, Page = page, Title = title, Does = does, Not = not, Undo = undo };
            HelpEntry old;
            if (_map.TryGetValue(key, out old)) _all.Remove(old);
            _map[key] = e;
            _all.Add(e);
            return e;
        }

        /// <summary>Writes every explanation to a file, one per line, fields separated by tabs.</summary>
        public static void Dump(string file)
        {
            Func<string, string> f = delegate(string s) { return (s ?? "").Replace("\\", "\\\\").Replace("\r", "").Replace("\n", "\\n").Replace("\t", " "); };
            StringBuilder b = new StringBuilder();
            foreach (HelpEntry e in All)
                b.Append(string.Join("\t", new string[] { e.Key, e.Page, f(e.Title), f(e.Does), f(e.Not), f(e.Undo), f(e.Change) })).Append("\n");
            System.IO.File.WriteAllText(file, b.ToString(), new UTF8Encoding(false));
        }

        // ------------------------------------------------------------- the "?" mark

        static Popup _open;

        /// <summary>A small round "?". Rest the pointer on it to read; the box has a link to the full text on GitHub. Null when there is no text for the key.</summary>
        public static FrameworkElement Dot(string key) { return Dot(key, null); }

        /// <summary>The "?" that follows a button in a row of buttons.</summary>
        public static FrameworkElement AfterButton(string key)
        {
            FrameworkElement d = Dot(key);
            if (d != null) d.Margin = new Thickness(-2, 0, 14, 0);
            return d;
        }

        /// <summary>As above; resting on <paramref name="title"/> for a moment opens the same box.</summary>
        public static FrameworkElement Dot(string key, FrameworkElement title) { return Dot(key, title, null); }

        /// <summary>As above, with a last part that lists what is true on this PC.</summary>
        public static FrameworkElement Dot(string key, FrameworkElement title, string here)
        {
            HelpEntry e = Get(key);
            if (e == null) return null;

            TextBlock q = new TextBlock { Text = "?", FontSize = 11, FontWeight = FontWeights.Bold, HorizontalAlignment = HorizontalAlignment.Center, VerticalAlignment = VerticalAlignment.Center };
            q.Foreground = new SolidColorBrush(Color.FromRgb(0x22, 0xE4, 0xFF));
            Border dot = new Border { Width = 18, Height = 18, CornerRadius = new CornerRadius(9), BorderThickness = new Thickness(1), Child = q, Cursor = Cursors.Help, Margin = new Thickness(8, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center };
            dot.BorderBrush = new SolidColorBrush(Color.FromArgb(150, 0x22, 0xE4, 0xFF));
            dot.Background = new SolidColorBrush(Color.FromArgb(30, 0x22, 0xE4, 0xFF));
            dot.Tag = "help:" + key;

            Popup pop = null;
            DispatcherTimer show = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(220) };
            DispatcherTimer hide = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(350) };
            Action openNow = delegate
            {
                show.Stop(); hide.Stop();
                if (pop == null)
                {
                    pop = new Popup { PlacementTarget = dot, Placement = PlacementMode.Bottom, AllowsTransparency = true, StaysOpen = true, VerticalOffset = 2 };
                    Border box = Box(e, here);
                    box.MouseEnter += delegate { hide.Stop(); };
                    box.MouseLeave += delegate { hide.Start(); };
                    pop.Child = box;
                }
                if (_open != null && _open != pop) _open.IsOpen = false;
                _open = pop;
                pop.IsOpen = true;
            };
            show.Tick += delegate { openNow(); };
            hide.Tick += delegate { hide.Stop(); if (pop != null) pop.IsOpen = false; };
            dot.MouseEnter += delegate { hide.Stop(); show.Start(); };
            dot.MouseLeave += delegate { show.Stop(); hide.Start(); };
            if (title != null)
            {
                DispatcherTimer slow = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(650) };
                slow.Tick += delegate { slow.Stop(); openNow(); };
                title.Cursor = Cursors.Help;
                title.MouseEnter += delegate { hide.Stop(); slow.Start(); };
                title.MouseLeave += delegate { slow.Stop(); hide.Start(); };
                title.Unloaded += delegate { slow.Stop(); };
            }
            // a click opens it too, and never reaches the row or the section behind
            dot.MouseLeftButtonDown += delegate(object s, MouseButtonEventArgs a) { a.Handled = true; openNow(); };
            dot.MouseLeftButtonUp += delegate(object s, MouseButtonEventArgs a) { a.Handled = true; };
            dot.Unloaded += delegate { show.Stop(); hide.Stop(); if (pop != null) pop.IsOpen = false; };
            dot.IsVisibleChanged += delegate { if (!dot.IsVisible && pop != null) pop.IsOpen = false; };
            return dot;
        }

        static TextBlock Line(string text, string style, double top)
        {
            TextBlock t = UK.T(text, style);
            t.TextWrapping = TextWrapping.Wrap;
            t.Margin = new Thickness(0, top, 0, 0);
            return t;
        }

        static Border Box(HelpEntry e, string here)
        {
            StackPanel sp = new StackPanel();
            sp.Children.Add(Line(e.Title, "H2", 0));
            sp.Children.Add(Head("What it does"));
            sp.Children.Add(Line(e.Does, "Body", 2));
            sp.Children.Add(Head("What it does not do"));
            sp.Children.Add(Line(e.Not, "Body", 2));
            if (!string.IsNullOrEmpty(e.Undo))
            {
                sp.Children.Add(Head("How to undo"));
                sp.Children.Add(Line(e.Undo, "Body", 2));
            }
            if (!string.IsNullOrEmpty(e.Change))
            {
                sp.Children.Add(Head("Exactly what it changes"));
                TextBlock code = Line(e.Change, "Body", 2);
                code.FontFamily = new FontFamily("Consolas");
                code.FontSize = 11;
                sp.Children.Add(code);
            }
            if (!string.IsNullOrEmpty(here))
            {
                sp.Children.Add(Head("On this PC"));
                TextBlock mine = Line(here, "Body", 2);
                mine.FontFamily = new FontFamily("Consolas");
                mine.FontSize = 11;
                sp.Children.Add(mine);
            }
            Button link = UK.Btn("Full explanation and code on GitHub", true, delegate { Open(Url(e)); });
            link.Margin = new Thickness(0, 12, 0, 0);
            link.HorizontalAlignment = HorizontalAlignment.Left;
            sp.Children.Add(link);
            Border b = new Border { Width = 440, Padding = new Thickness(16, 14, 16, 14), CornerRadius = new CornerRadius(14), BorderThickness = new Thickness(1), Child = sp };
            b.Background = new SolidColorBrush(Color.FromRgb(0x16, 0x1E, 0x30));
            b.BorderBrush = new SolidColorBrush(Color.FromRgb(0x22, 0xE4, 0xFF));
            System.Windows.Documents.TextElement.SetForeground(b, UK.Br("TextBrush"));
            return b;
        }

        static TextBlock Head(string s)
        {
            TextBlock t = Line(s, "Muted", 10);
            t.FontWeight = FontWeights.SemiBold;
            t.Foreground = new SolidColorBrush(Color.FromRgb(0x3D, 0xFF, 0xB0));
            return t;
        }

        static void Open(string url)
        {
            try { Process.Start(new ProcessStartInfo(url) { UseShellExecute = true }); }
            catch (Exception ex) { Log.Err("open help", ex); }
        }

        /// <summary>Puts the "?" right after the title of a row made by UK.Row.</summary>
        public static Border Mark(Border row, string key) { return Mark(row, key, null); }

        public static Border Mark(Border row, string key, string here)
        {
            if (row == null) return row;
            Grid g = row.Child as Grid;
            if (g == null) return row;
            StackPanel sp = g.Children[0] as StackPanel;
            if (sp == null || sp.Children.Count == 0) return row;
            TextBlock title = sp.Children[0] as TextBlock;
            if (title == null) return row;
            FrameworkElement dot = Dot(key, title, here);
            if (dot == null) return row;
            sp.Children.RemoveAt(0);
            sp.Children.Insert(0, Beside(title, dot));
            return row;
        }

        /// <summary>A title with its "?" next to it, wrapping when the window is narrow.</summary>
        public static UIElement Beside(TextBlock title, FrameworkElement dot)
        {
            title.TextWrapping = TextWrapping.Wrap;
            title.VerticalAlignment = VerticalAlignment.Center;
            if (dot == null) return title;
            WrapPanel w = new WrapPanel();
            w.Children.Add(title);
            w.Children.Add(dot);
            return w;
        }

        /// <summary>"How this page works" with its "?", for the banner at the top of a page. Null when the page has no text.</summary>
        public static UIElement PageLink(string pageTitle)
        {
            FrameworkElement dot = Dot("page." + pageTitle);
            if (dot == null) return null;
            TextBlock t = UK.T("How this page works", "Muted");
            StackPanel p = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, 8, 0, 0), HorizontalAlignment = HorizontalAlignment.Left };
            p.Children.Add(t);
            p.Children.Add(dot);
            return p;
        }
    }
}
