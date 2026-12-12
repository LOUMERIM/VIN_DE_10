# Packs the whole project for another agent to carry on: every branch as a git bundle, the docs,
# the scripts, the batch plan and what was done of it (.local, which git ignores), the overview data
# and the small files of the day's runs (the big logs are only listed). Nothing of the game.
#   scripts\export.ps1 [-Out D:\gtavilow-data\export\<date>] [-Day 20261206]
param(
    [string]$Out = "D:\gtavilow-data\export\$(Get-Date -Format 'yyyy-MM-dd')",
    [string]$Day = (Get-Date).AddHours(-12).ToString('yyyyMMdd')
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
if (Test-Path $Out) {
    if (Get-ChildItem $Out -Force | Select-Object -First 1) { $Out = "$Out-$(Get-Date -Format 'HHmm')" }
}
New-Item -ItemType Directory -Force $Out | Out-Null

Push-Location $repo
try {
    $branch = git rev-parse --abbrev-ref HEAD
    $head = git rev-parse --short HEAD
    $dirty = git status --porcelain
    git bundle create (Join-Path $Out 'gtavilow.bundle') --all 2>&1 | Out-Null
    git log --oneline -40 | Set-Content (Join-Path $Out 'git-log.txt') -Encoding utf8
    git remote -v | Set-Content (Join-Path $Out 'git-remotes.txt') -Encoding utf8
    git branch -a -vv | Set-Content (Join-Path $Out 'git-branches.txt') -Encoding utf8
} finally { Pop-Location }

Copy-Item (Join-Path $repo 'docs\gtavilow') (Join-Path $Out 'docs-gtavilow') -Recurse
Copy-Item (Join-Path $repo 'CLAUDE.md') $Out
Copy-Item (Join-Path $repo 'scripts') (Join-Path $Out 'scripts') -Recurse
$local = Join-Path $Out 'local'
New-Item -ItemType Directory -Force $local | Out-Null
foreach ($f in 'batch-plan.psd1', 'batch-done.txt', 'msvc-env.ps1') {
    $p = Join-Path $repo ".local\$f"
    if (Test-Path $p) { Copy-Item $p $local }
}
# The run analysis scripts (Python, which the asset policy keeps out of git), the older tools and the
# chats' history the handoff points to (personal paths and log excerpts: local only, never in the repo).
foreach ($d in 'analysis', 'tools', 'handoff') {
    $p = Join-Path $repo ".local\$d"
    if (Test-Path $p) { Copy-Item $p (Join-Path $local $d) -Recurse }
}
if (Test-Path 'D:\gtavilow-data\overview') { Copy-Item 'D:\gtavilow-data\overview' (Join-Path $Out 'overview') -Recurse }
# The CPU profiles' reports (prof.py); the raw profiles stay in D:\gtavilow-data\prof.
if (Test-Path 'D:\gtavilow-data\prof') {
    New-Item -ItemType Directory -Force (Join-Path $Out 'prof') | Out-Null
    Get-ChildItem 'D:\gtavilow-data\prof' -Filter *.report.txt | Copy-Item -Destination (Join-Path $Out 'prof')
}
if (Test-Path 'D:\gtavilow-data\timeline') {
    New-Item -ItemType Directory -Force (Join-Path $Out 'timeline') | Out-Null
    Get-ChildItem 'D:\gtavilow-data\timeline' -Filter *.txt | Copy-Item -Destination (Join-Path $Out 'timeline')
}
$runsOut = Join-Path $Out 'runs'
New-Item -ItemType Directory -Force $runsOut | Out-Null
$big = New-Object System.Collections.Generic.List[string]
foreach ($d in Get-ChildItem 'D:\gtavilow-data\runs' -Directory | Where-Object { $_.Name -like "$Day-*" -or $_.Name -like "$((Get-Date).ToString('yyyyMMdd'))-*" }) {
    $to = Join-Path $runsOut $d.Name
    New-Item -ItemType Directory -Force $to | Out-Null
    foreach ($f in 'batch.txt', 'sysload.csv', 'threads.csv') {
        $p = Join-Path $d.FullName $f
        if (Test-Path $p) { Copy-Item $p $to }
    }
    foreach ($f in Get-ChildItem $d.FullName -File | Where-Object { $_.Name -in 'console.txt', 'memwatch.csv' }) {
        $big.Add("$($f.FullName)  $([math]::Round($f.Length / 1MB, 1)) MB")
    }
}
$big | Set-Content (Join-Path $runsOut 'logs-grandes-nao-copiados.txt') -Encoding utf8

$readme = @"
# Pacote do GTAVILOW ($(Get-Date -Format 'yyyy-MM-dd HH:mm'))

Para outro agente continuar o trabalho. Branch de trabalho: ``$branch`` em ``$head``$(if ($dirty) { ' (havia mudanças não commitadas, que NÃO estão no bundle)' }).

- ``gtavilow.bundle``: todas as branches e tags. ``git clone gtavilow.bundle GTAVILOW``, depois ``git switch $branch``.
  Remotos do original em ``git-remotes.txt`` (o do usuário é ``vilowka``); últimos commits em ``git-log.txt``.
- ``docs-gtavilow\``: comece por ``HANDOFF.md``, depois ``STATE.md`` (fase, próximo passo), ``VISAO-GERAL.md`` (onde o
  desempenho está e os planos), ``PHASES.md``, ``DECISIONS.md`` e ``MEASUREMENTS.md``.
- ``CLAUDE.md``: as regras fixas (nada do jogo no repo, toolchain sem admin, só enviar ao vilowka o que deu certo numa
  rodada, piso de 15 GB livres no C:).
- ``scripts\``: ``play.ps1`` (uma rodada), ``batch.ps1`` (lotes do plano), ``sysload.ps1`` (CPU por núcleo, threads,
  placa), ``export.ps1`` (este pacote).
- ``local\``: o plano de lotes e o que já rodou dele (``.local`` não vai para o git), o ``msvc-env.ps1`` e
  ``analysis\`` (Python: ``world.py`` fps no mundo, ``overview.py`` visão geral de uma rodada, ``hangs.py`` rodadas que travaram).
- ``overview\``, ``timeline\``: dados da visão geral e resumos do timeline; ``prof\``: relatórios dos perfis de CPU
  (``local\analysis\prof.py``; os perfis brutos ficam em ``D:\gtavilow-data\prof``).
- ``runs\``: ``batch.txt``, ``sysload.csv`` e ``threads.csv`` das rodadas do dia; os logs grandes ficam em
  ``D:\gtavilow-data\runs`` (lista em ``runs\logs-grandes-nao-copiados.txt``).

Nada do jogo (assets, executável, dumps de shader, capturas) está neste pacote.
"@
$readme | Set-Content (Join-Path $Out 'LEIA-ME.md') -Encoding utf8
$size = (Get-ChildItem $Out -Recurse -File | Measure-Object Length -Sum).Sum
Write-Host "export: $Out, $([math]::Round($size / 1MB, 1)) MB, $branch at $head$(if ($dirty) { ' (uncommitted changes left out)' })"
