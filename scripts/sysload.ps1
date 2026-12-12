# Samples how the machine is used while the game runs, beside memwatch.csv:
#   scripts\sysload.ps1 [-Every 5] [-WaitMinutes 30] [-Running]
# Waits for victory.exe to start (-Running: takes one already running), then every -Every seconds until it exits writes, into the newest folder of
# D:\gtavilow-data\runs (the run's own, made by play.ps1 at its start):
# - sysload.csv: CPU per logical core and in all, the game's CPU (in cores), its threads, working set
#   and private bytes, the GPU engines' use by the game (3D, compute, copy) and the card's memory
#   (dedicated and shared) from the Windows performance counters;
# - threads.csv: each of the game's threads per sample, by name (ours are named, the title's mostly
#   not), its CPU in percent of one core, state and priority.
# Read-only: it opens the game's threads to read their names and times, nothing else.
param(
    [ValidateRange(1, 60)][int]$Every = 5,
    [ValidateRange(1, 240)][int]$WaitMinutes = 30,
    [switch]$Running
)
$ErrorActionPreference = 'Stop'
# Numbers with a dot whatever the PC's language (a comma splits the columns).
[System.Threading.Thread]::CurrentThread.CurrentCulture = [System.Globalization.CultureInfo]::InvariantCulture
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class SysloadThreadNames {
    [DllImport("kernel32.dll", SetLastError = true)] static extern IntPtr OpenThread(uint access, bool inherit, uint id);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32.dll")] static extern int GetThreadDescription(IntPtr h, out IntPtr text);
    [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr p);
    public static string Name(uint id) {
        IntPtr h = OpenThread(0x0040, false, id); // THREAD_QUERY_INFORMATION (the limited right is refused)
        if (h == IntPtr.Zero) return "";
        try {
            IntPtr p;
            if (GetThreadDescription(h, out p) < 0 || p == IntPtr.Zero) return "";
            string s = Marshal.PtrToStringUni(p);
            LocalFree(p);
            return s ?? "";
        } finally { CloseHandle(h); }
    }
}
'@

$begun = Get-Date
$until = $begun.AddMinutes($WaitMinutes)
$proc = $null
while (-not $proc -and (Get-Date) -lt $until) {
    # (Not one that was already running: the game a batch is closing.)
    $proc = Get-Process victory -ErrorAction SilentlyContinue | Where-Object { $Running -or $_.StartTime -gt $begun } |
        Select-Object -First 1
    if (-not $proc) { Start-Sleep -Seconds 2 }
}
if (-not $proc) { Write-Host 'sysload: no game started'; exit 1 }
# Read now: a victory.exe that ends at once (a test's, a `victory` command) has no start time later.
$started = $proc.StartTime
Start-Sleep -Seconds 3
if ($proc.HasExited -or -not $started) { Write-Host "sysload: victory $($proc.Id) ended at once (not a game)"; exit 0 }
$runs = 'D:\gtavilow-data\runs'
$dir = Get-ChildItem $runs -Directory | Where-Object { $_.CreationTime -ge $started.AddSeconds(-30) } |
    Sort-Object CreationTime | Select-Object -Last 1
if (-not $dir) { Write-Host 'sysload: no run folder for this game'; exit 1 }
$gamePid = $proc.Id
$logical = [Environment]::ProcessorCount
$coreNames = 0..($logical - 1)
$header = @('seconds', 'cpu_all') + ($coreNames | ForEach-Object { "core$_" }) + @(
    'game_cores', 'game_threads', 'game_working_mb', 'game_private_mb',
    'gpu_3d', 'gpu_compute', 'gpu_copy', 'gpu_other', 'gpu_3d_all_processes', 'card_dedicated_mb', 'card_shared_mb')
$sysCsv = Join-Path $dir.FullName 'sysload.csv'
$thrCsv = Join-Path $dir.FullName 'threads.csv'
($header -join ',') | Set-Content $sysCsv -Encoding ascii
'seconds,tid,name,cpu_pct_of_core,state,priority' | Set-Content $thrCsv -Encoding ascii
Write-Host "sysload: game $gamePid, writing to $($dir.FullName)"

$names = @{}
$lastThreads = @{}
$lastGame = $null
$lastAt = $null
# The first formatted sample of a counter class is often empty: one read to prime them.
$null = Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor
$null = Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine
while ($true) {
    $proc = Get-Process -Id $gamePid -ErrorAction SilentlyContinue
    if (-not $proc -or $proc.HasExited) { break }
    $now = Get-Date
    $seconds = [math]::Round(($now - $started).TotalSeconds, 1)
    $cpu = @{}
    foreach ($c in Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor) { $cpu[$c.Name] = $c.PercentProcessorTime }
    $eng = @{ '3D' = 0.0; 'Compute' = 0.0; 'Copy' = 0.0; 'Other' = 0.0 }
    $all3d = 0.0
    foreach ($e in Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine) {
        $u = [double]$e.UtilizationPercentage
        if ($u -le 0) { continue }
        $type = if ($e.Name -match 'engtype_(.+)$') { $Matches[1] } else { 'Other' }
        if ($type -eq '3D') { $all3d += $u }
        if ($e.Name -notmatch "^pid_$gamePid`_") { continue }
        $key = if ($type -eq '3D') { '3D' } elseif ($type -like 'Compute*') { 'Compute' } elseif ($type -like 'Copy*') { 'Copy' } else { 'Other' }
        $eng[$key] += $u
    }
    $mem = Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUAdapterMemory |
        Sort-Object DedicatedUsage -Descending | Select-Object -First 1
    $gameTime = $proc.TotalProcessorTime.TotalMilliseconds
    $gameCores = if ($lastAt) { ($gameTime - $lastGame) / ($now - $lastAt).TotalMilliseconds } else { 0 }
    $row = @($seconds, $cpu['_Total']) + ($coreNames | ForEach-Object { $cpu["$_"] }) + @(
        [math]::Round($gameCores, 2), $proc.Threads.Count, [math]::Round($proc.WorkingSet64 / 1MB),
        [math]::Round($proc.PrivateMemorySize64 / 1MB), $eng['3D'], $eng['Compute'], $eng['Copy'], $eng['Other'], $all3d,
        [math]::Round($mem.DedicatedUsage / 1MB), [math]::Round($mem.SharedUsage / 1MB))
    ($row -join ',') | Add-Content $sysCsv -Encoding ascii
    $lines = New-Object System.Collections.Generic.List[string]
    $seen = @{}
    foreach ($t in $proc.Threads) {
        try { $time = $t.TotalProcessorTime.TotalMilliseconds } catch { continue }
        $id = [uint32]$t.Id
        $seen[$id] = $time
        # (Asked again while empty: a thread of ours is named once it runs.)
        if (-not $names[$id]) { $names[$id] = ([SysloadThreadNames]::Name($id) -replace '[,\r\n]', ' ') }
        if ($lastAt -and $lastThreads.ContainsKey($id)) {
            $pct = 100 * ($time - $lastThreads[$id]) / ($now - $lastAt).TotalMilliseconds
            if ($pct -ge 0.5) {
                $state = try { $t.ThreadState } catch { '' }
                $prio = try { $t.CurrentPriority } catch { '' }
                $lines.Add("$seconds,$id,$($names[$id]),$([math]::Round($pct, 1)),$state,$prio")
            }
        }
    }
    if ($lines.Count) { $lines | Add-Content $thrCsv -Encoding ascii }
    $lastThreads = $seen
    $lastGame = $gameTime
    $lastAt = $now
    $spent = ((Get-Date) - $now).TotalSeconds
    Start-Sleep -Milliseconds ([math]::Max(200, [int](1000 * ($Every - $spent))))
}
Write-Host "sysload: game ended; $sysCsv"
