# Runs the game several times in a row while nobody is at the PC: you start it, it goes on alone.
#
#   scripts\batch.ps1 -Exe <game_scarlett_master.exe> [-Hours 8] [-Minutes 12] [-CardCheck <test exe>]
#
# Each run is scripts\play.ps1 -Profile low -MemWatch 1 with the settings of the next entry of the
# plan (.local\batch-plan.psd1, read again before every run, so entries can be added while it runs),
# Enter pressed at the menu (VICTORY_KEYS), and the game closed after -Minutes if it has not ended.
# Every run folder gets a batch.txt with the entry's name and settings. The batch stops when the
# plan has nothing left for an hour, after -Hours, if the card is in an error state (a hang can
# leave its driver down until the PC restarts), or if C: has less than 15 GB free.
#
# The plan is data, never code: Import-PowerShellDataFile reads it, and only VICTORY_* settings
# with plain values are taken. An entry looks like
#   @{ Name = 'skip-c3878'; More = @{ VICTORY_SKIP_PIPELINES = 'c3878e7eee5ae6e5' } }
# Entries done are listed in .local\batch-done.txt (delete a line to run that entry again).
# A run the batch had to close that never reached the world in time to be measured (no 4 minutes
# from 4 to 8 after the load; the menu took no key, 3 of 9 runs on 2026-12-07) runs once more.
param(
    [Parameter(Mandatory)][string]$Exe,
    [ValidateRange(1, 24)][int]$Hours = 8,
    [ValidateRange(2, 60)][int]$Minutes = 12,
    # The keys pressed, in seconds after input starts. Since 2026-12-07 (evening) the title's start
    # takes, by the user: Enter six times, Down, 5 s, Down, Enter, Enter, Down, Enter, Down, Enter,
    # and again Enter, Down, Enter, Down, Enter. Frames saved of a run (VICTORY_CAPTURE) showed the
    # screens: the account picker (to ~41 s; Enter), a picture (43-52 s), the setup pages (59-76 s),
    # "finish setting up?" (77-90 s), then legal notices with three items (copyright, the
    # photosensitivity warning, "advance": Enter, Down, Enter, Down, Enter), and from ~111 s the terms (two boxes and
    # Confirm: Enter, Down, Enter, Down, Enter), which take no key before ~125 s (keys at 116 and 122 s were lost).
    # (2026-12-05 to 07: 40:Enter,50:Enter,75:Enter,79:Down,83:Enter,87:Down,91:Enter,105:Enter,
    # 120:Enter; every run of the evening of 12-07 stayed in the menu with it. Presses near the boot
    # ended runs elsewhere: mandy#2578.)
    [string]$Keys = '40:Enter,50:Enter,60:Enter,65:Enter,70:Enter,75:Enter,80:Down,85:Down,89:Enter,93:Enter,97:Down,101:Enter,105:Down,109:Enter,132:Enter,138:Down,143:Enter,149:Down,154:Enter',
    # The unit tests' program of victory-gpu, by whose picture check (crates\victory-gpu\src\cardcheck.rs)
    # the card is looked at before the first run and after each one, for a few seconds. On this PC's
    # RX 580 the card has three times come to draw wrong pixels, in every program (2026-12-24): what
    # such a run shows is not ours. The card is then left to rest with the screen off
    # (scripts\card-rest.ps1, which cleared it that day) and the entry runs once more; if it still
    # draws wrong, or does so again after that run, the batch stops.
    [string]$CardCheck = '',
    [switch]$DryRun
)
$ErrorActionPreference = 'Stop'
# A path that is not the game (a placeholder copied as it is, say) would end every run at once and
# mark the whole plan done.
if (-not (Test-Path -LiteralPath $Exe -PathType Leaf)) {
    Write-Host "batch stops: no file at -Exe `"$Exe`" (give the full path of your copy's game_scarlett_master.exe)"
    exit 1
}
$repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$planFile = Join-Path $repo '.local\batch-plan.psd1'
$doneFile = Join-Path $repo '.local\batch-done.txt'
$play = Join-Path $PSScriptRoot 'play.ps1'
$runsRoot = 'D:\gtavilow-data\runs'
$until = (Get-Date).AddHours($Hours)
$idleSince = $null
# Entries run again in this batch because the world did not load in time.
$again = @{}
$shown = @()

# Seconds from the start of a run to the world's load (the shared memory past 3 GB, as
# .local\analysis\world.py has it); $null if it never came, -1 if there is no memory watch.
function Get-WorldLoad($dir) {
    $csv = Join-Path $dir 'memwatch.csv'
    if (-not (Test-Path $csv)) { return -1 }
    $row = Import-Csv $csv | Where-Object { [double]$_.card_shared_used_mb -gt 3000 } | Select-Object -First 1
    if ($row) { [double]$row.seconds } else { $null }
}

function Read-Plan {
    if (-not (Test-Path $planFile)) { return @() }
    $data = Import-PowerShellDataFile $planFile
    $entries = @()
    foreach ($e in @($data.Runs)) {
        $name = "$($e.Name)"
        if ($name -notmatch '^[A-Za-z0-9._-]{1,60}$') { Write-Host "plan: entry without a plain name left out"; continue }
        $more = @{}
        $ok = $true
        foreach ($k in @($e.More.Keys)) {
            $v = "$($e.More[$k])"
            # Plain values, or a folder under D:\gtavilow-data (VICTORY_RECORD), maybe after plain values
            # and a comma (VICTORY_PROFILE=<from>,<to>,<ms>,<file>): no other paths.
            $plain = $v -match '^[A-Za-z0-9 .,:;=_+\-]*$'
            $data = $v -match '^([A-Za-z0-9 .:=_+\-]*,)*D:\\gtavilow-data(\\[A-Za-z0-9_\-]+(\.[A-Za-z0-9_\-]+)*)+$'
            if ($k -notmatch '^VICTORY_[A-Z0-9_]+$' -or -not ($plain -or $data)) { $ok = $false; break }
            $more[$k] = $v
        }
        if (-not $ok) { Write-Host "plan: entry $name left out (only VICTORY_* settings with plain values)"; continue }
        $entries += [pscustomobject]@{ Name = $name; More = $more }
    }
    $entries
}

function Get-Done { if (Test-Path $doneFile) { @(Get-Content $doneFile | Where-Object { $_ }) } else { @() } }

# A line for the run's batch.txt. Something that reads the file at that instant holds it: tried again,
# and given up rather than ending the batch (2026-12-25: it ended there, with the card stuck and no rest).
function Add-Note([string]$dir, [string]$line) {
    for ($i = 0; $i -lt 10; $i++) {
        try { Add-Content -Path (Join-Path $dir 'batch.txt') -Value $line -ErrorAction Stop; return } catch { Start-Sleep -Milliseconds 300 }
    }
    Write-Host "not noted in batch.txt: $line"
}

function Test-Card {
    $card = Get-CimInstance Win32_VideoController | Where-Object { $_.Name -like '*RX 580*' } | Select-Object -First 1
    if (-not $card) { return 'no RX 580 found' }
    if ($card.ConfigManagerErrorCode -ne 0) { return "the RX 580 is in error $($card.ConfigManagerErrorCode) (restart the PC)" }
    $null
}

# What the picture check says: $null if the card draws right (or nothing was asked for), else a line.
function Test-Pictures {
    if (-not $CardCheck) { return $null }
    $out = [IO.Path]::GetTempFileName()
    $p = Start-Process -FilePath $CardCheck -ArgumentList 'the_cards_render', '--ignored', '--nocapture' `
        -WindowStyle Hidden -PassThru -RedirectStandardOutput $out -RedirectStandardError "$out.err"
    if (-not $p.WaitForExit(60000)) { Stop-Process -Id $p.Id -Force -Confirm:$false; return 'the picture check of the card did not end in a minute' }
    $line = Get-Content $out, "$out.err" | Where-Object { $_ -match '(\d+) pixels differed in all' } | Select-Object -Last 1
    Remove-Item $out, "$out.err" -ErrorAction SilentlyContinue -Confirm:$false
    if (-not $line) { return 'the picture check of the card gave no answer' }
    if ($line -match '(^|\D)0 pixels differed in all') { return $null }
    "the card draws wrong ($($line.Trim()))"
}

# The card rests with the screen off and is looked at again: $null if it draws right after that.
function Restore-Card([string]$wrong) {
    Write-Host ("[{0:HH:mm}] {1}: it rests with the screen off" -f (Get-Date), $wrong)
    & (Join-Path $PSScriptRoot 'card-rest.ps1') | Out-Null
    $still = Test-Pictures
    if ($still) { return "$still, after a rest too: restart the PC" }
    Write-Host ("[{0:HH:mm}] the card draws right again" -f (Get-Date))
    $null
}

$why = if ($DryRun) { $null } else { Test-Pictures }
if ($why) { $why = Restore-Card $why }
if ($why) { Write-Host "batch stops before its first run: $why"; exit 1 }
while ((Get-Date) -lt $until) {
    $why = Test-Card
    if ($why) { Write-Host "batch stops: $why"; break }
    $free = (Get-PSDrive C).Free / 1GB
    if ($free -lt 15) { Write-Host ("batch stops: C: has {0:N1} GB free (floor 15)" -f $free); break }
    $done = @(Get-Done) + $shown
    $next = Read-Plan | Where-Object { $_.Name -notin $done } | Select-Object -First 1
    if (-not $next) {
        if ($DryRun) { break }
        if (-not $idleSince) { $idleSince = Get-Date; Write-Host "plan done; waiting for new entries in $planFile" }
        if (((Get-Date) - $idleSince).TotalMinutes -ge 60) { Write-Host 'batch stops: nothing new in the plan for an hour'; break }
        Start-Sleep -Seconds 60
        continue
    }
    $idleSince = $null
    $more = @{} + $next.More
    if (-not $more.ContainsKey('VICTORY_KEYS')) { $more.VICTORY_KEYS = $Keys }
    $line = ($more.GetEnumerator() | Sort-Object Name | ForEach-Object { "$($_.Name)=$($_.Value)" }) -join ' '
    Write-Host ("[{0:HH:mm}] run {1}: {2}" -f (Get-Date), $next.Name, $line)
    if ($DryRun) { $shown += $next.Name; continue }
    $before = @(Get-ChildItem $runsRoot -Directory -ErrorAction SilentlyContinue | ForEach-Object Name)
    $job = Start-Job -ScriptBlock {
        param($play, $exe, $more)
        & $play -Exe $exe -Profile low -MemWatch 1 -More $more *> $null
    } -ArgumentList $play, $Exe, $more
    # Its run folder, once play.ps1 has made it.
    $runDir = $null
    for ($i = 0; $i -lt 60 -and -not $runDir; $i++) {
        Start-Sleep -Seconds 1
        $runDir = Get-ChildItem $runsRoot -Directory -ErrorAction SilentlyContinue |
            Where-Object { $_.Name -notin $before } | Sort-Object Name | Select-Object -Last 1
    }
    if ($runDir) { "entry: $($next.Name)`r`nsettings: $line`r`nstarted: $(Get-Date -Format s)" | Set-Content (Join-Path $runDir.FullName 'batch.txt') }
    $deadline = (Get-Date).AddMinutes($Minutes)
    $seen = $false
    while ((Get-Date) -lt $deadline -and $job.State -eq 'Running') {
        Start-Sleep -Seconds 10
        if (Get-Process victory -ErrorAction SilentlyContinue) { $seen = $true }
        elseif ($seen) { break }
    }
    $ended = if (Get-Process victory -ErrorAction SilentlyContinue) { 'closed by the batch' } else { 'ended by itself' }
    Get-Process victory -ErrorAction SilentlyContinue | Stop-Process -Force -Confirm:$false
    Wait-Job $job -Timeout 60 | Out-Null
    Remove-Job $job -Force
    if ($runDir) { Add-Note $runDir.FullName "ended: $(Get-Date -Format s) ($ended)" }
    $wrong = Test-Pictures
    if ($runDir -and $CardCheck) { Add-Note $runDir.FullName "card after it: $(if ($wrong) { $wrong } else { 'draws right' })" }
    # The game never showed up (play.ps1 failed before starting it): the entry is not done, and the
    # next ones would fail the same way.
    if (-not $seen) {
        if ($runDir) { Add-Note $runDir.FullName 'the game never started: the entry is left to run again' }
        Write-Host ("[{0:HH:mm}] batch stops: {1} never started the game (see scripts\play.ps1 -DryRun)" -f (Get-Date), $next.Name)
        break
    }
    # Closed by the batch before 4 minutes from 4 to 8 after the world's load: nothing measured.
    # (A run that ended by itself is a result, a crash say: it is not run again.)
    $load = if ($runDir -and $Minutes -ge 10 -and $ended -eq 'closed by the batch') { Get-WorldLoad $runDir.FullName } else { -1 }
    if (-not $wrong -and $load -ne -1 -and ($null -eq $load -or $load -gt $Minutes * 60 - 480) -and -not $again[$next.Name]) {
        $again[$next.Name] = $true
        $what = if ($null -eq $load) { 'never loaded' } else { "loaded only at $([int]$load) s" }
        Add-Note $runDir.FullName "the world $what`: the entry runs once more"
        Write-Host ("[{0:HH:mm}] {1}: the world {2}; it runs once more" -f (Get-Date), $next.Name, $what)
        Start-Sleep -Seconds 20
        continue
    }
    # (With the card drawing wrong the entry is not done: its pictures and times are the card's.)
    if ($wrong) {
        $still = Restore-Card $wrong
        if (-not $still -and -not $again["card $($next.Name)"]) { $again["card $($next.Name)"] = $true; continue }
        Write-Host ("[{0:HH:mm}] batch stops after {1}: {2}" -f (Get-Date), $next.Name, $(if ($still) { $still } else { 'the card came to draw wrong twice in this entry' }))
        break
    }
    Add-Content $doneFile $next.Name
    Write-Host ("[{0:HH:mm}] {1} {2}" -f (Get-Date), $next.Name, $ended)
    Start-Sleep -Seconds 20
}
Write-Host 'batch over'
