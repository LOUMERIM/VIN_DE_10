# Reads a memory watch CSV (scripts\play.ps1 -MemWatch, VICTORY_MEMWATCH) and says, column by
# column, what rose after the warm-up (GTAVILOW phase 2, docs/gtavilow/PHASES.md).
#   scripts\memwatch-report.ps1 -Csv D:\gtavilow-data\runs\<time>\memwatch.csv
# -WarmupSeconds  the first seconds left out (title start, first world load): 120 by default
# -GrowthPct      a column whose fitted line rises more than this percent of its mean every
#                 10 minutes is suspected (1 by default)...
# -RateMb         ...or, for _mb columns, more than this many MiB every 10 minutes (8 by default:
#                 1 % of a 6 GB process is 60 MB, 360 MB an hour, too lax on a 16 GB PC alone)
# -FloorMb        ...and by more than this many MiB over the run, for _mb columns (16 by default);
#                 counts need a rise of 16
# Exit code: 0 nothing suspected, 1 something suspected, 2 too few lines to tell.
param(
    [Parameter(Mandatory)][string]$Csv,
    [int]$WarmupSeconds = 120,
    [double]$GrowthPct = 1.0,
    [double]$RateMb = 8,
    [double]$FloorMb = 16
)
$rows = @(Import-Csv $Csv)
if ($rows.Count -eq 0) { Write-Host "No lines in $Csv."; exit 2 }
$kept = @($rows | Where-Object { [double]$_.seconds -ge $WarmupSeconds })
if ($kept.Count -lt 10) {
    Write-Host "Only $($kept.Count) lines after $WarmupSeconds s of warm-up (of $($rows.Count)): too few to tell."
    exit 2
}
# Columns that only ever count up (made since the start) say how fast, not whether memory is held.
$cumulative = 'made_upload_mb', 'made_shared_mb', 'made_card_mb'
$skip = 'unix_ms', 'seconds', 'frame', 'ram_band', 'ram_free_mb', 'commit_free_mb', 'card_own_budget_mb', 'card_shared_budget_mb'
$columns = $rows[0].PSObject.Properties.Name | Where-Object { $_ -notin $skip }
$x = $kept | ForEach-Object { [double]$_.seconds }
$n = $x.Count
$mx = ($x | Measure-Object -Average).Average
$sxx = ($x | ForEach-Object { ($_ - $mx) * ($_ - $mx) } | Measure-Object -Sum).Sum
$span = $x[-1] - $x[0]
$suspects = @()
$report = foreach ($c in $columns) {
    $y = $kept | ForEach-Object { [double]$_.$c }
    $my = ($y | Measure-Object -Average).Average
    $sxy = 0.0
    for ($i = 0; $i -lt $n; $i++) { $sxy += ($x[$i] - $mx) * ($y[$i] - $my) }
    $slope = if ($sxx -gt 0) { $sxy / $sxx } else { 0 }          # per second
    $per10 = $slope * 600
    $pct = if ($my -ne 0) { 100 * $per10 / [math]::Abs($my) } else { 0 }
    $rise = $slope * $span
    $mb = $c -like '*_mb'
    $floor = if ($mb) { $FloorMb } else { 16 }
    $fast = $pct -gt $GrowthPct -or ($mb -and $per10 -gt $RateMb)
    $verdict = if ($c -in $cumulative) {
        if ($per10 -gt 0) { 'rate' } else { '' }
    } elseif ($fast -and $rise -gt $floor) {
        $suspects += $c; 'RISES'
    } else { '' }
    [pscustomobject]@{
        column    = $c
        first     = $y[0]
        last      = $y[-1]
        min       = ($y | Measure-Object -Minimum).Minimum
        max       = ($y | Measure-Object -Maximum).Maximum
        'per 10m' = [math]::Round($per10, 2)
        '% 10m'   = [math]::Round($pct, 2)
        verdict   = $verdict
    }
}
$minutes = [math]::Round($span / 60, 1)
Write-Host "$Csv : $($rows.Count) lines, $n after $WarmupSeconds s of warm-up, $minutes min measured, frames $($kept[0].frame) to $($kept[-1].frame)"
$report | Format-Table -AutoSize | Out-String -Width 200 | Write-Host
$bands = $kept | Group-Object ram_band | ForEach-Object { "{0}: {1}" -f @('calm', 'watch', 'high')[[int]$_.Name], $_.Count }
Write-Host "RAM band lines: $($bands -join ', ')"
if ($suspects) {
    Write-Host "Suspected (rise > $GrowthPct % of the mean or > $RateMb MiB every 10 min, and > the floor): $($suspects -join ', ')"
    exit 1
}
Write-Host "Nothing rose past the bounds."
exit 0
