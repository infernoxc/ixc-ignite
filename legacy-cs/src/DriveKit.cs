using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.InteropServices;
using System.Text.RegularExpressions;
using Microsoft.Win32.SafeHandles;

namespace InfernoXC
{
    /// <summary>
    /// Asks the drive itself what it is. Needs no Windows storage service, so it also works
    /// on trimmed-down Windows builds where Get-PhysicalDisk returns nothing.
    /// </summary>
    public static class DriveKit
    {
        const uint QueryProperty = 0x002D1400;

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        static extern SafeFileHandle CreateFileW(string name, uint access, uint share, IntPtr security, uint disposition, uint flags, IntPtr template);

        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool DeviceIoControl(SafeFileHandle h, uint code, byte[] input, int inSize, byte[] output, int outSize, out int returned, IntPtr overlapped);

        static byte[] Ask(SafeFileHandle h, int property, int size, int need)
        {
            byte[] q = new byte[12];
            BitConverter.GetBytes(property).CopyTo(q, 0);
            byte[] a = new byte[size];
            int got;
            return DeviceIoControl(h, QueryProperty, q, q.Length, a, a.Length, out got, IntPtr.Zero) && got >= need ? a : null;
        }

        /// <summary>Pure rule, so it can be tested.</summary>
        public static string Classify(int bus, bool? seekPenalty, bool? trim, string model)
        {
            string kind;
            if (bus == 17) kind = "NVMe SSD";
            else if (seekPenalty == false) kind = "SSD";
            else if (seekPenalty == true) kind = "HDD";
            else if (trim == true || Regex.IsMatch(model ?? "", "SSD|NVMe", RegexOptions.IgnoreCase)) kind = "SSD";
            else kind = "Disk";
            return bus == 7 && kind != "Disk" ? "USB " + kind : kind;
        }

        public static bool IsSsd(string kind) { return (kind ?? "").IndexOf("SSD") >= 0; }

        /// <summary>path is \\.\PhysicalDrive0 or \\.\C:</summary>
        public static string KindOf(string path, string model)
        {
            int bus = 0;
            bool? seek = null, trim = null;
            try
            {
                using (SafeFileHandle h = CreateFileW(path, 0, 3, IntPtr.Zero, 3, 0, IntPtr.Zero))
                {
                    if (!h.IsInvalid)
                    {
                        byte[] d = Ask(h, 0, 1024, 32);
                        if (d != null) bus = BitConverter.ToInt32(d, 28);
                        byte[] s = Ask(h, 7, 16, 9);
                        if (s != null) seek = s[8] != 0;
                        byte[] t = Ask(h, 8, 16, 9);
                        if (t != null) trim = t[8] != 0;
                    }
                }
            }
            catch (Exception ex) { Log.Err("drive type", ex); }
            return Classify(bus, seek, trim, model);
        }

        public static List<KeyValuePair<string, string>> FixedVolumes()
        {
            List<KeyValuePair<string, string>> l = new List<KeyValuePair<string, string>>();
            foreach (DriveInfo d in DriveInfo.GetDrives())
            {
                try
                {
                    if (d.DriveType != DriveType.Fixed || !d.IsReady) continue;
                    string letter = d.Name.Substring(0, 2);
                    l.Add(new KeyValuePair<string, string>(letter, KindOf(@"\\.\" + letter, "")));
                }
                catch (Exception ex) { Log.Err("volume list", ex); }
            }
            return l;
        }
    }
}
