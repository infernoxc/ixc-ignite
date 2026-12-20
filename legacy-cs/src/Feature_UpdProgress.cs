using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Threading;

namespace InfernoXC
{
    /// <summary>Turns winget's messages into a percentage and a time estimate. Safe to feed from any thread.</summary>
    public class UpdateEta
    {
        readonly object _lock = new object();
        readonly List<double> _took = new List<double>();
        int _total = 1, _index = -1;
        double _frac;
        bool _ran;
        DateTime _itemStart, _installStart = DateTime.MinValue;

        public void Begin(int total)
        {
            lock (_lock) { _total = Math.Max(1, total); _index = -1; _frac = 0; _ran = false; _took.Clear(); _installStart = DateTime.MinValue; }
        }

        public void StartItem(int index, DateTime now)
        {
            lock (_lock)
            {
                if (_index >= 0 && _ran) _took.Add(Math.Max(5, (now - _itemStart).TotalSeconds));
                _index = index; _frac = 0.02; _ran = false; _itemStart = now; _installStart = DateTime.MinValue;
            }
        }

        public void Line(string line, DateTime now)
        {
            if (string.IsNullOrEmpty(line)) return;
            lock (_lock)
            {
                Match m = Regex.Match(line, @"Downloading\s+(\d+)\s*%");
                if (line.IndexOf("Starting winget", StringComparison.OrdinalIgnoreCase) >= 0) { _ran = true; Raise(0.05); }
                else if (m.Success) Raise(0.1 + 0.6 * Math.Min(100, int.Parse(m.Groups[1].Value)) / 100.0);
                else if (line.IndexOf("verified installer hash", StringComparison.OrdinalIgnoreCase) >= 0) Raise(0.72);
                else if (line.IndexOf("Starting package install", StringComparison.OrdinalIgnoreCase) >= 0) { Raise(0.75); _installStart = now; }
                else if (line.IndexOf("Successfully installed", StringComparison.OrdinalIgnoreCase) >= 0) { _frac = 1; _installStart = DateTime.MinValue; }
            }
        }

        void Raise(double v) { if (v > _frac) _frac = v; }

        /// <summary>Installers report no progress of their own, so that part creeps and never reaches the end by itself.</summary>
        double Current(DateTime now)
        {
            if (_installStart == DateTime.MinValue) return _frac;
            return Math.Max(_frac, 0.75 + 0.22 * (1 - Math.Exp(-(now - _installStart).TotalSeconds / 45.0)));
        }

        public double Percent(DateTime now)
        {
            lock (_lock) { return _index < 0 ? 0 : Math.Min(99, 100.0 * (_index + Current(now)) / _total); }
        }

        public double SecondsLeft(DateTime now)
        {
            lock (_lock)
            {
                double each = _took.Count > 0 ? _took.Average() : 60;
                int after = Math.Max(0, _total - Math.Max(0, _index) - 1);
                return each * after + each * (1 - Current(now));
            }
        }

        public static string Time(double seconds)
        {
            if (seconds < 55) return "less than a minute left";
            return "about " + (int)Math.Ceiling(seconds / 60.0) + " min left";
        }

        public string Text(DateTime now)
        {
            int n; lock (_lock) n = Math.Max(0, _index) + 1;
            return (int)Percent(now) + "%   |   " + n + " of " + _total + "   |   " + Time(SecondsLeft(now));
        }
    }

    /// <summary>The progress line shown while something installs.</summary>
    public class ProgressStrip : StackPanel
    {
        public readonly UpdateEta Eta = new UpdateEta();
        readonly ProgressBar _bar;
        readonly TextBlock _text;
        readonly DispatcherTimer _timer;

        public ProgressStrip()
        {
            _bar = new ProgressBar { Style = UK.S("Thin"), Height = 14 };
            _text = UK.T("", "H2");
            _text.Margin = new Thickness(0, 6, 0, 0);
            Children.Add(_bar); Children.Add(_text);
            Margin = new Thickness(0, 4, 0, 12);
            Visibility = Visibility.Collapsed;
            _timer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(500) };
            _timer.Tick += delegate { _bar.Value = Eta.Percent(DateTime.Now); _text.Text = Eta.Text(DateTime.Now); };
        }

        public void Start(int total)
        {
            Eta.Begin(total);
            _bar.Value = 0; _text.Text = "Starting...";
            Visibility = Visibility.Visible;
            _timer.Start();
        }

        public void Finish(int done, int total)
        {
            _timer.Stop();
            _bar.Value = 100;
            _text.Text = "Finished: " + done + " of " + total + " updated";
        }
    }
}
