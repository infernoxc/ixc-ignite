using System;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Effects;
using System.Windows.Shapes;

namespace InfernoXC
{
    /// <summary>Icon badges, page banners and dashboard tiles. One place for the app's visual identity.</summary>
    public static class Look
    {
        // keyword, glyph, colour A, colour B. First match wins.
        static readonly string[][] Map = new string[][] {
            new[]{"taskbar","\uE90E","22E4FF","8B5CF6"}, new[]{"dashboard","","22E4FF","3DFFB0"}, new[]{"overlay","","FF5FD2","8B5CF6"},
            new[]{"process","","22E4FF","2F7BFF"}, new[]{"game","","FF5FD2","8B5CF6"},
            new[]{"profile","","B38CFF","6E5BFF"}, new[]{"leftover","","FFD05A","FF7A45"},
            new[]{"clean","","3DFFB0","12B8C6"}, new[]{"debloat","","FF8FA3","FF5FD2"},
            new[]{"driver","","22E4FF","3DFFB0"}, new[]{"update","","22E4FF","2F7BFF"},
            new[]{"startup","","FFD05A","FF7A45"}, new[]{"service","","FFD05A","FF7A45"},
            new[]{"crash","","FF8FA3","FF7A45"}, new[]{"installed","","B38CFF","2F7BFF"},
            new[]{"tune","","3DFFB0","22E4FF"}, new[]{"about","","B8C7E0","7F95C0"},
            new[]{"setting","","B8C7E0","7F95C0"}, new[]{"dns","","22E4FF","2F7BFF"},
            new[]{"network","","22E4FF","2F7BFF"}, new[]{"video memory","","FF5FD2","8B5CF6"},
            new[]{"memory","","B38CFF","6E5BFF"}, new[]{"disk","","FFD05A","FF7A45"},
            new[]{"drive","","FFD05A","FF7A45"}, new[]{"power","","FFD05A","FF7A45"},
            new[]{"hardware","","22E4FF","2F7BFF"}, new[]{"health","","3DFFB0","12B8C6"},
            new[]{"heaviest","","FF8FA3","FF5FD2"}, new[]{"app","","B38CFF","2F7BFF"},
            new[]{"privacy","","3DFFB0","12B8C6"}, new[]{"history","","B8C7E0","7F95C0"},
            new[]{"graphic","","FF5FD2","8B5CF6"}, new[]{"option","","B8C7E0","7F95C0"}
        };

        static string[] Find(string title)
        {
            string t = (title ?? "").ToLowerInvariant();
            foreach (string[] m in Map) if (t.Contains(m[0])) return m;
            return new[] { "", "", "22E4FF", "3DFFB0" };
        }

        public static Color Hex(string rgb, byte a)
        {
            return Color.FromArgb(a, Convert.ToByte(rgb.Substring(0, 2), 16), Convert.ToByte(rgb.Substring(2, 2), 16), Convert.ToByte(rgb.Substring(4, 2), 16));
        }

        static LinearGradientBrush Grad(string a, string b, byte alphaA, byte alphaB)
        {
            return new LinearGradientBrush(Hex(a, alphaA), Hex(b, alphaB), new Point(0, 0), new Point(1, 1));
        }

        static Color Blend(string rgb, double amount)
        {
            Color c = Hex(rgb, 255), d = Hex("141927", 255);
            return Color.FromRgb((byte)(d.R + (c.R - d.R) * amount), (byte)(d.G + (c.G - d.G) * amount), (byte)(d.B + (c.B - d.B) * amount));
        }

        public static Border Badge(string title, double size)
        {
            string[] m = Find(title);
            TextBlock g = new TextBlock { Text = m[1], FontFamily = new FontFamily("Segoe MDL2 Assets"), FontSize = size * 0.48, Foreground = new SolidColorBrush(Hex("06111C", 255)), HorizontalAlignment = HorizontalAlignment.Center, VerticalAlignment = VerticalAlignment.Center };
            Border b = new Border { Width = size, Height = size, CornerRadius = new CornerRadius(size * 0.3), Background = Grad(m[2], m[3], 255, 255), Child = g, VerticalAlignment = VerticalAlignment.Center };
            b.Effect = new DropShadowEffect { Color = Hex(m[2], 255), BlurRadius = 14, ShadowDepth = 0, Opacity = 0.45 };
            return b;
        }

        /// <summary>Badge and content side by side.</summary>
        public static Grid WithBadge(string title, UIElement content, double size)
        {
            Grid g = new Grid();
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            Border b = Badge(title, size);
            b.Margin = new Thickness(0, 0, 12, 0);
            g.Children.Add(b);
            FrameworkElement fe = content as FrameworkElement;
            if (fe != null) fe.VerticalAlignment = VerticalAlignment.Center;
            Grid.SetColumn(content, 1);
            g.Children.Add(content);
            return g;
        }

        /// <summary>Replaces the first child (a heading TextBlock) of a panel with badge and heading.</summary>
        public static void Decorate(Panel p)
        {
            if (p == null || p.Children.Count == 0) return;
            TextBlock t = p.Children[0] as TextBlock;
            if (t == null) return;
            double below = Math.Max(8, t.Margin.Bottom);
            p.Children.RemoveAt(0);
            t.Margin = new Thickness(0);
            Grid g = WithBadge(t.Text, t, 30);
            g.Margin = new Thickness(0, 0, 0, below);
            p.Children.Insert(0, g);
        }

        static Canvas Art(string a, string b)
        {
            Canvas c = new Canvas { Width = 210, Height = 120, HorizontalAlignment = HorizontalAlignment.Right, VerticalAlignment = VerticalAlignment.Center, IsHitTestVisible = false };
            for (int i = 0; i < 11; i++)
            {
                double s = 30 + i * 13;
                Rectangle r = new Rectangle { Width = s, Height = s, Stroke = new SolidColorBrush(Hex(i % 2 == 0 ? a : b, (byte)(150 - i * 11))), StrokeThickness = 1 };
                r.RenderTransformOrigin = new Point(0.5, 0.5);
                r.RenderTransform = new RotateTransform(i * 8);
                Canvas.SetLeft(r, 115 - s / 2);
                Canvas.SetTop(r, 60 - s / 2);
                c.Children.Add(r);
            }
            return c;
        }

        /// <summary>The coloured banner at the top of every page. Extra content (status, buttons) goes under the text.</summary>
        public static Border Hero(string key, string title, TextBlock sub, UIElement extra)
        {
            string[] m = Find(key);
            Grid root = new Grid { ClipToBounds = true, MinHeight = 92 };
            root.Children.Add(Art(m[2], m[3]));
            StackPanel text = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
            TextBlock h = UK.T(title, "H1");
            h.FontSize = 26;
            text.Children.Add(h);
            if (sub != null)
            {
                sub.Margin = new Thickness(0, 4, 0, 0);
                sub.Foreground = new SolidColorBrush(Hex("DCE8FF", 255));
                sub.MaxWidth = 640;
                sub.HorizontalAlignment = HorizontalAlignment.Left;
                text.Children.Add(sub);
            }
            if (extra != null) text.Children.Add(extra);
            Grid row = WithBadge(key, text, 52);
            row.Margin = new Thickness(20, 16, 20, 16);
            root.Children.Add(row);
            Border card = new Border { CornerRadius = new CornerRadius(18), BorderThickness = new Thickness(1), Child = root, Margin = new Thickness(0, 0, 0, 16) };
            LinearGradientBrush bg = new LinearGradientBrush { StartPoint = new Point(0, 0), EndPoint = new Point(1, 0.6) };
            bg.GradientStops.Add(new GradientStop(Hex("161D2E", 255), 0));
            bg.GradientStops.Add(new GradientStop(Hex("141927", 255), 0.45));
            bg.GradientStops.Add(new GradientStop(Blend(m[3], 0.38), 1));
            card.Background = bg;
            card.BorderBrush = Grad(m[2], m[3], 170, 90);
            return card;
        }

        public static StackPanel Status(string label, Brush dot)
        {
            StackPanel sp = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, 4, 18, 0) };
            sp.Children.Add(new Ellipse { Width = 9, Height = 9, Fill = dot, Margin = new Thickness(0, 0, 8, 0), VerticalAlignment = VerticalAlignment.Center });
            TextBlock v = UK.T(label, "Body");
            v.TextWrapping = TextWrapping.NoWrap;
            sp.Children.Add(v);
            return sp;
        }

        /// <summary>A dashboard shortcut box: icon, name, what it does and a button.</summary>
        public static Border Tile(string title, string what, string button, Action open)
        {
            string[] m = Find(title);
            StackPanel sp = new StackPanel();
            Border badge = Badge(title, 40);
            badge.HorizontalAlignment = HorizontalAlignment.Left;
            sp.Children.Add(badge);
            TextBlock h = UK.T(title, "H2");
            h.FontSize = 17;
            h.Margin = new Thickness(0, 12, 0, 2);
            sp.Children.Add(h);
            TextBlock w = UK.T(what, "Muted");
            w.MinHeight = 34;
            w.Margin = new Thickness(0, 0, 0, 10);
            sp.Children.Add(w);
            Button b = UK.Btn(button, false, delegate { open(); });
            b.HorizontalAlignment = HorizontalAlignment.Left;
            sp.Children.Add(b);
            Border card = new Border { Style = UK.S("Card"), Child = sp };
            card.Background = new LinearGradientBrush(Blend(m[3], 0.24), Hex("121724", 255), new Point(1, 0), new Point(0.25, 1));
            card.BorderBrush = Grad(m[2], m[3], 150, 40);
            return card;
        }
    }
}
