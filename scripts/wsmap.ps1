# GTAVILOW: where a running victory.exe's memory is, read-only (docs/gtavilow/MEASUREMENTS.md).
#   scripts\wsmap.ps1                 the running victory.exe
#   scripts\wsmap.ps1 -ProcessId 1234
# Committed and resident (working set) bytes by kind: private / mapped / image, write-combined or not,
# and where (the title's address range, our heaps, DLLs); then the write-combined private allocations
# by size. Reads the process's memory map and working set only (VirtualQueryEx, QueryWorkingSet).
param([int]$ProcessId = 0)
if ($ProcessId -eq 0) { $ProcessId = (Get-Process victory -ErrorAction Stop | Select-Object -First 1).Id }
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class WsMap {
    [StructLayout(LayoutKind.Sequential)]
    public struct MBI { public ulong Base; public ulong AllocBase; public uint AllocProtect; public uint pad1; public ulong Size; public uint State; public uint Protect; public uint Type; public uint pad2; }
    [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint access, bool inherit, int pid);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32.dll")] static extern UIntPtr VirtualQueryEx(IntPtr h, UIntPtr addr, out MBI info, UIntPtr len);
    [DllImport("psapi.dll")] static extern bool QueryWorkingSet(IntPtr h, IntPtr buf, uint size);
    public static string Run(int pid) {
        IntPtr h = OpenProcess(0x0400 | 0x0010, false, pid); // QUERY_INFORMATION | VM_READ
        if (h == IntPtr.Zero) return "open failed";
        var regions = new List<MBI>();
        ulong a = 0;
        MBI m;
        while (VirtualQueryEx(h, (UIntPtr)a, out m, (UIntPtr)Marshal.SizeOf(typeof(MBI))) != UIntPtr.Zero) {
            if (m.State == 0x1000) regions.Add(m);
            ulong next = m.Base + m.Size;
            if (next <= a) break;
            a = next;
        }
        // Working set entries: one ulong count, then one ulong per page.
        uint size = 64u << 20;
        IntPtr buf = Marshal.AllocHGlobal((int)size);
        if (!QueryWorkingSet(h, buf, size)) { CloseHandle(h); return "QueryWorkingSet failed " + Marshal.GetLastWin32Error(); }
        long n = Marshal.ReadInt64(buf);
        var pages = new ulong[n];
        for (long i = 0; i < n; i++) pages[i] = ((ulong)Marshal.ReadInt64(buf, (int)(8 + i * 8))) & ~0xFFFUL;
        Marshal.FreeHGlobal(buf);
        CloseHandle(h);
        Array.Sort(pages);
        var committed = new Dictionary<string, ulong>();
        var resident = new Dictionary<string, ulong>();
        int p = 0;
        foreach (var r in regions) {
            string kind = Kind(r);
            ulong end = r.Base + r.Size;
            if (!committed.ContainsKey(kind)) { committed[kind] = 0; resident[kind] = 0; }
            committed[kind] += r.Size;
            while (p < pages.Length && pages[p] < r.Base) p++;
            int q = p;
            while (q < pages.Length && pages[q] < end) { resident[kind] += 4096; q++; }
        }
        var sb = new System.Text.StringBuilder();
        sb.AppendLine(string.Format("working set pages: {0} ({1} MB)", n, n * 4096 / (1 << 20)));
        var keys = new List<string>(committed.Keys);
        keys.Sort((x, y) => resident[y].CompareTo(resident[x]));
        foreach (var k in keys)
            sb.AppendLine(string.Format("{0,-44} committed {1,8} MB   resident {2,8} MB", k, committed[k] >> 20, resident[k] >> 20));
        return sb.ToString();
    }
    static string Kind(MBI r) {
        string type = r.Type == 0x1000000 ? "image" : r.Type == 0x40000 ? "mapped" : "private";
        bool wc = (r.Protect & 0x400) != 0;
        bool title = r.Base >= 0x800000000UL && r.Base < 0x10000000000UL;
        string where = title ? "title range (2^35..2^40)" : (r.Base >= 0x7FF000000000UL ? "high (dlls, runtime)" : "host heaps/ours");
        return type + (wc ? " WC" : "") + " | " + where;
    }
}
"@
[WsMap]::Run($ProcessId)

Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class WcSizes {
    [StructLayout(LayoutKind.Sequential)]
    public struct MBI { public ulong Base; public ulong AllocBase; public uint AllocProtect; public uint pad1; public ulong Size; public uint State; public uint Protect; public uint Type; public uint pad2; }
    [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint access, bool inherit, int pid);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32.dll")] static extern UIntPtr VirtualQueryEx(IntPtr h, UIntPtr addr, out MBI info, UIntPtr len);
    [DllImport("psapi.dll")] static extern bool QueryWorkingSet(IntPtr h, IntPtr buf, uint size);
    public static string Run(int pid) {
        IntPtr h = OpenProcess(0x0400 | 0x0010, false, pid);
        if (h == IntPtr.Zero) return "open failed";
        // allocation base -> (bytes committed WC, regions)
        var allocs = new Dictionary<ulong, ulong>();
        var spans = new List<Tuple<ulong, ulong, ulong>>(); // base, end, allocBase
        ulong a = 0; MBI m;
        while (VirtualQueryEx(h, (UIntPtr)a, out m, (UIntPtr)Marshal.SizeOf(typeof(MBI))) != UIntPtr.Zero) {
            if (m.State == 0x1000 && m.Type == 0x20000 && (m.Protect & 0x400) != 0) {
                ulong cur; allocs.TryGetValue(m.AllocBase, out cur); allocs[m.AllocBase] = cur + m.Size;
                spans.Add(Tuple.Create(m.Base, m.Base + m.Size, m.AllocBase));
            }
            ulong next = m.Base + m.Size; if (next <= a) break; a = next;
        }
        uint size = 64u << 20; IntPtr buf = Marshal.AllocHGlobal((int)size);
        if (!QueryWorkingSet(h, buf, size)) { CloseHandle(h); return "QueryWorkingSet failed"; }
        long n = Marshal.ReadInt64(buf); var pages = new ulong[n];
        for (long i = 0; i < n; i++) pages[i] = ((ulong)Marshal.ReadInt64(buf, (int)(8 + i * 8))) & ~0xFFFUL;
        Marshal.FreeHGlobal(buf); CloseHandle(h); Array.Sort(pages);
        var resident = new Dictionary<ulong, ulong>();
        int p = 0;
        foreach (var s in spans) {
            while (p < pages.Length && pages[p] < s.Item1) p++;
            int q = p; ulong r = 0;
            while (q < pages.Length && pages[q] < s.Item2) { r += 4096; q++; }
            ulong cur; resident.TryGetValue(s.Item3, out cur); resident[s.Item3] = cur + r;
        }
        // Bucket allocations by size.
        var count = new SortedDictionary<ulong, int>(); var bytes = new SortedDictionary<ulong, ulong>(); var res = new SortedDictionary<ulong, ulong>();
        foreach (var kv in allocs) {
            ulong b = 1; while (b < kv.Value) b <<= 1; // round up to power of two
            int c; count.TryGetValue(b, out c); count[b] = c + 1;
            ulong x; bytes.TryGetValue(b, out x); bytes[b] = x + kv.Value;
            ulong y; res.TryGetValue(b, out y); ulong rr; resident.TryGetValue(kv.Key, out rr); res[b] = y + rr;
        }
        var sb = new System.Text.StringBuilder();
        sb.AppendLine(string.Format("WC private allocations: {0}", allocs.Count));
        foreach (var kv in count)
            sb.AppendLine(string.Format("size <= {0,10} KB: {1,6} allocations, committed {2,7} MB, resident {3,7} MB", kv.Key >> 10, kv.Value, bytes[kv.Key] >> 20, res[kv.Key] >> 20));
        return sb.ToString();
    }
}
"@
[WcSizes]::Run($ProcessId)
