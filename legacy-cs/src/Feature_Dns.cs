using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Management;
using System.Net;
using System.Net.NetworkInformation;
using System.Net.Sockets;
using System.Runtime.InteropServices;
using System.Text;
using System.Windows;
using System.Windows.Controls;
using Microsoft.Win32;

namespace InfernoXC
{
    public class DnsChoice
    {
        public string Name;
        public string[] Servers;
        public double Ms = -1;   // median reply time, -1 = no reliable answer
        public int Answered, Sent;
    }

    public static class DnsKit
    {
        static readonly string[] Domains = { "google.com", "youtube.com", "steampowered.com", "kick.com", "twitch.tv", "discord.com", "microsoft.com", "pubg.com" };

        [DllImport("dnsapi.dll")] static extern uint DnsFlushResolverCache();

        public static NetworkInterface ActiveNic()
        {
            foreach (NetworkInterface n in NetworkInterface.GetAllNetworkInterfaces())
            {
                if (n.OperationalStatus != OperationalStatus.Up) continue;
                if (n.NetworkInterfaceType != NetworkInterfaceType.Ethernet && n.NetworkInterfaceType != NetworkInterfaceType.Wireless80211) continue;
                if (n.GetIPProperties().GatewayAddresses.Any(g => g.Address.AddressFamily == AddressFamily.InterNetwork && g.Address.ToString() != "0.0.0.0")) return n;
            }
            return null;
        }

        public static string[] Current(NetworkInterface n)
        {
            return n.GetIPProperties().DnsAddresses.Where(a => a.AddressFamily == AddressFamily.InterNetwork).Select(a => a.ToString()).ToArray();
        }

        public static byte[] Query(ushort id, string host)
        {
            List<byte> q = new List<byte> { (byte)(id >> 8), (byte)id, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0 };
            foreach (string part in host.Split('.')) { q.Add((byte)part.Length); q.AddRange(Encoding.ASCII.GetBytes(part)); }
            q.AddRange(new byte[] { 0, 0, 1, 0, 1 });
            return q.ToArray();
        }

        // one UDP lookup; returns milliseconds or -1
        public static double Ask(string server, string host, ushort id)
        {
            try
            {
                using (UdpClient u = new UdpClient())
                {
                    u.Client.ReceiveTimeout = 1200;
                    u.Connect(IPAddress.Parse(server), 53);
                    byte[] q = Query(id, host);
                    Stopwatch w = Stopwatch.StartNew();
                    u.Send(q, q.Length);
                    IPEndPoint from = null;
                    byte[] a = u.Receive(ref from);
                    w.Stop();
                    if (a.Length < 12 || a[0] != q[0] || a[1] != q[1] || (a[3] & 15) != 0) return -1;
                    return w.Elapsed.TotalMilliseconds;
                }
            }
            catch { return -1; }
        }

        public static void Measure(DnsChoice c)
        {
            List<double> ok = new List<double>();
            ushort id = 1000;
            c.Sent = 0;
            for (int round = 0; round < 3; round++)
                foreach (string d in Domains)
                {
                    c.Sent++;
                    double ms = Ask(c.Servers[0], d, id++);
                    if (ms >= 0) ok.Add(ms);
                }
            c.Answered = ok.Count;
            ok.Sort();
            c.Ms = ok.Count >= c.Sent * 3 / 4 ? ok[ok.Count / 2] : -1;
        }

        public static List<DnsChoice> Choices(NetworkInterface n)
        {
            List<DnsChoice> l = new List<DnsChoice>();
            string[] cur = n == null ? new string[0] : Current(n);
            if (cur.Length > 0) l.Add(new DnsChoice { Name = "Your current DNS", Servers = cur });
            l.Add(new DnsChoice { Name = "Cloudflare", Servers = new[] { "1.1.1.1", "1.0.0.1" } });
            l.Add(new DnsChoice { Name = "Google", Servers = new[] { "8.8.8.8", "8.8.4.4" } });
            l.Add(new DnsChoice { Name = "Quad9", Servers = new[] { "9.9.9.9", "149.112.112.112" } });
            l.Add(new DnsChoice { Name = "OpenDNS", Servers = new[] { "208.67.222.222", "208.67.220.220" } });
            return l;
        }

        // Suggest a change only when the gain is real: at least 5 ms and 20 percent.
        public static DnsChoice Better(List<DnsChoice> l)
        {
            DnsChoice cur = l.FirstOrDefault(x => x.Name == "Your current DNS");
            DnsChoice best = l.Where(x => x != cur && x.Ms >= 0).OrderBy(x => x.Ms).FirstOrDefault();
            if (best == null) return null;
            if (cur == null || cur.Ms < 0) return best;
            if (cur.Servers[0] == best.Servers[0]) return null;
            return (cur.Ms - best.Ms >= 5 && best.Ms <= cur.Ms * 0.8) ? best : null;
        }

        static string StaticDns(string id)
        {
            using (RegistryKey k = Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\" + id))
                return k == null ? "" : Convert.ToString(k.GetValue("NameServer", ""));
        }

        static string SetOrder(string id, string[] servers)
        {
            using (ManagementObjectSearcher s = new ManagementObjectSearcher("SELECT * FROM Win32_NetworkAdapterConfiguration WHERE SettingID='" + id + "'"))
                foreach (ManagementObject mo in s.Get())
                {
                    ManagementBaseObject p = mo.GetMethodParameters("SetDNSServerSearchOrder");
                    p["DNSServerSearchOrder"] = servers;
                    uint rc = Convert.ToUInt32(mo.InvokeMethod("SetDNSServerSearchOrder", p, null)["ReturnValue"]);
                    DnsFlushResolverCache();
                    return rc <= 1 ? null : "Windows returned error " + rc;
                }
            return "Network adapter not found";
        }

        public static bool HasBackup() { return Settings.Get("dns_backup", "").Length > 0; }

        public static string Apply(string[] servers)
        {
            NetworkInterface n = ActiveNic();
            if (n == null) return "No active network adapter";
            if (!HasBackup()) Settings.Set("dns_backup", n.Id + "|" + StaticDns(n.Id));
            string err = SetOrder(n.Id, servers);
            if (err == null) TuneKit.Record("DNS set to " + string.Join(", ", servers));
            return err;
        }

        public static string Restore()
        {
            string[] b = Settings.Get("dns_backup", "").Split('|');
            if (b.Length != 2) return "Nothing to restore";
            string[] old = b[1].Split(new[] { ',', ' ' }, StringSplitOptions.RemoveEmptyEntries);
            string err = SetOrder(b[0], old.Length == 0 ? null : old);
            if (err == null) { Settings.Set("dns_backup", ""); TuneKit.Record("DNS put back to " + (old.Length == 0 ? "automatic" : string.Join(", ", old))); }
            return err;
        }

        public static UIElement Panel()
        {
            StackPanel p = new StackPanel();
            p.Children.Add(UK.T("Times how fast each DNS service answers from your connection. A faster one can make sites and logins start quicker. It does not lower in-game ping.", "Muted"));
            TextBlock result = UK.T("", "Body"); result.Margin = new Thickness(0, 10, 0, 10);
            WrapPanel buttons = new WrapPanel();
            DnsChoice pick = null;
            Button use = null, undo = null, test = null;
            test = UK.Btn("Test DNS speed", true, delegate
            {
                test.IsEnabled = false; use.IsEnabled = false;
                result.Text = "Testing, about 10 seconds...";
                UK.Bg(delegate
                {
                    List<DnsChoice> l = Choices(ActiveNic());
                    foreach (DnsChoice c in l) Measure(c);
                    return l;
                }, delegate (object o)
                {
                    test.IsEnabled = true;
                    List<DnsChoice> l = o as List<DnsChoice>;
                    if (l == null) { result.Text = "The test could not run."; return; }
                    StringBuilder sb = new StringBuilder();
                    foreach (DnsChoice c in l) sb.AppendLine(c.Name + " (" + c.Servers[0] + "):  " + (c.Ms < 0 ? "no reliable answer" : c.Ms.ToString("0") + " ms") + "   " + c.Answered + "/" + c.Sent);
                    pick = Better(l);
                    sb.Append(pick == null ? "Keep your current DNS. No other one is clearly faster." : pick.Name + " is clearly faster.");
                    result.Text = sb.ToString();
                    use.IsEnabled = pick != null;
                });
            });
            use = UK.Btn("Use the faster DNS", false, delegate
            {
                if (pick == null) return;
                if (!Safety.Ready()) return;
                string err = Apply(pick.Servers);
                result.Text = err ?? ("Now using " + pick.Name + ".");
                use.IsEnabled = false; undo.IsEnabled = HasBackup();
            });
            undo = UK.Btn("Reset my DNS", false, delegate
            {
                string err = Restore();
                result.Text = err ?? "Your previous DNS is back.";
                undo.IsEnabled = HasBackup();
            });
            use.IsEnabled = false; undo.IsEnabled = HasBackup();
            buttons.Children.Add(test); buttons.Children.Add(use); buttons.Children.Add(undo);
            p.Children.Add(result); p.Children.Add(buttons);
            return p;
        }
    }
}
