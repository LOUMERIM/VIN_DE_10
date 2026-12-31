# Starts the title with the settings this fork is played with (README.md, "How to run it").
#   scripts\play.ps1 -Exe <path of your own copy's executable>
# -Console      console profile (series-x or series-s)
# -Safe         without the newer, faster ways (the first thing to try when something is wrong)
# -LowMemory    for 8 GB VRAM cards (disables texture pool, caps stage at 64 MB; the low profile keeps the pool)
# -RayTracing   the title's own ray-traced indirect light: lit interiors, about a third slower
# -Fsr4K        PC FidelityFX at 3840x2160 (quality, balanced or performance): FSR 4.1.2 where AMD's SDK offers it for the card, FSR 3.1 otherwise
# -Build        target\diag (the default, the build all measurements are of) or target\release
#               Light DRED is requested by default for diag (not with -Profile low) and requires --features diagnostics.
# -More         other settings: -More @{VICTORY_PANEL='1'}
# GTAVILOW (docs/gtavilow/PHASES.md):
# -Profile      low  (target\diag\victory.exe doctor says which fits): Series S, -LowMemory, the
#                    no-mesh-shader path's settings (docs/WIN10-RDNA1.md) and the memory trims
#                    imported for 16 GB PCs (docs/gtavilow/UPSTREAM.md)
#               high: Series X, -RayTracing, -Fsr4K quality
# -MemWatch     a CSV of memory every N seconds (1 by default) under D:\gtavilow-data\runs\<time>\
#               (the temp folder without a D: drive); scripts\memwatch-report.ps1 reads it
# The Agility SDK (shader model 6.6 on Windows 10): VICTORY_D3D12_AGILITY is kept from the window,
# else the newest folder below 1.620 under .local\agility (see Find-Agility) is used.
# Run it from a normal window, not as administrator: the driver then keeps its shader cache elsewhere.
param(
    [Parameter(Mandatory)][string]$Exe,
    [ValidateSet('series-x', 'series-s')][string]$Console,
    [switch]$Safe,
    [switch]$LowMemory,
    [switch]$RayTracing,
    [ValidateSet('quality', 'balanced', 'performance')][string]$Fsr4K,
    [ValidateSet('diag', 'release')][string]$Build = 'diag',
    [ValidateSet('low', 'high')][string]$Profile,
    [ValidateRange(0, 3600)][int]$MemWatch = 0,
    # The D3D12 debug layer (diag builds): a refused command is named in the console. Slow.
    [switch]$D3D12Debug,
    [hashtable]$More = @{},
    # Prints the settings and the command, and starts nothing.
    [switch]$DryRun
)
# The newest Agility SDK folder holding D3D12Core.dll, named for its version: in the repository's
# .local\agility first (machine-local, git-ignored), then %LOCALAPPDATA%\gtavilow\agility.
# Versions from 1.620 on are passed over: with them the AMD driver on Windows 10 keeps no shader
# cache (1.616.1 and 1.618.5 do), so every run compiles every pipeline again (D-035).
# VICTORY_D3D12_AGILITY set in the window still picks any folder.
function Find-Agility {
    @((Join-Path $PSScriptRoot '..\.local\agility'), (Join-Path $env:LOCALAPPDATA 'gtavilow\agility')) |
        ForEach-Object {
            Get-ChildItem $_ -Directory -ErrorAction SilentlyContinue |
                Where-Object { $_.Name -as [version] -and ($_.Name -as [version]) -lt [version]'1.620' } |
                Sort-Object { $_.Name -as [version] } -Descending
        } |
        Where-Object { Test-Path (Join-Path $_.FullName 'D3D12Core.dll') } |
        Select-Object -First 1 -ExpandProperty FullName
}
if ($Profile -eq 'low') {
    if (-not $Console) { $Console = 'series-s' }
    $LowMemory = $true
} elseif ($Profile -eq 'high') {
    if (-not $Console) { $Console = 'series-x' }
    $RayTracing = $true
    if (-not $Fsr4K) { $Fsr4K = 'quality' }
}
$settings = @{
    VICTORY_TEXTURE_NO_WAIT = '1'; VICTORY_RELAY = '2'; VICTORY_WIDE_BACK = '1'; VICTORY_CARD_REHASH_RUNS = '1'
    VICTORY_JOIN_COPIES = '1'; VICTORY_INDIRECT_WINDOW = '1'; VICTORY_RELAY_COPY = '1'; VICTORY_CARD_STEPS = '2'
    VICTORY_INDIRECT_BATCH = '2'; VICTORY_MAP_THREADS = '1'; VICTORY_TITLE_PRIORITIES = '0'; VICTORY_CARD_AWAKE = '1'
    VICTORY_SHOW_AFTER = '1'; VICTORY_AMBIENT = '0.8'
}
# (Not in the low profile since 2026-12-22, D-074: it notes every command of every list and took about 1 fps.
# After a device loss: -More @{VICTORY_D3D12_DRED='light'}.)
if ($Build -eq 'diag' -and $Profile -ne 'low') { $settings.VICTORY_D3D12_DRED = 'light' }
if ($Safe) {
    $settings.VICTORY_UNDER_WIDE = '0'; $settings.VICTORY_LAND_ECHO = '0'
} else {
    $settings.VICTORY_THIN = '1'; $settings.VICTORY_JOIN_PARTS = '8'; $settings.VICTORY_UPLOAD_AHEAD = '1'
}
if ($LowMemory) {
    $settings.VICTORY_TEXTURE_POOL = '0'
    $settings.VICTORY_TEXTURE_STAGE_MB = '64'
}
if ($Profile -eq 'low') {
    # No mesh shaders (Polaris, RDNA 1): the title's own upscaler, as docs/WIN10-RDNA1.md ran it.
    # Textures' levels on demand (VICTORY_LEVELS_ON_DEMAND=1, also from that doc) are off since
    # 2026-12-10 (D-050): host copies of the held levels instead, so that a texture with no room on
    # the card is shown from its small levels (VICTORY_SMALL_WHEN_FULL) rather than black. In the
    # corridor and common room after the cell, levels on demand left faces and arms black or white
    # (a level without memory reads zeros, a texture with no room waits); without them every face
    # and model was drawn, the card at ~6.5 GB and the PC's memory shared with it 4.3 GB against 5.6.
    $settings.VICTORY_UPSCALER = '6'
    $settings.VICTORY_LEVELS_ON_DEMAND = '0'
    # Textures cut from blocks after all, small ones too (-LowMemory above keeps them out), and the CPU side of buffers
    # that have a copy on the card in plain memory, which Windows can page out (D-100, 2026-12-28). It is the setting the
    # card's hang was shown gone in: 120 minutes in three runs; without the blocks it hung after 392 s on 2026-12-27,
    # before the last two protections. A texture with memory of its own took ~1 ms to make: at the office's arrival 14.2
    # real fps against 5.7 (pool2-k); with the plain CPU side as well, 5.1 GB of PC memory shared with the card against
    # 7.1 (pool3-k). The card is ~780 MB fuller.
    # -More @{VICTORY_TEXTURE_POOL='0'; VICTORY_POOL_SMALL='0'; VICTORY_BUFFER_PLAIN='0'}: as before.
    $settings.VICTORY_TEXTURE_POOL = '1'
    $settings.VICTORY_POOL_SMALL = '1'
    $settings.VICTORY_BUFFER_PLAIN = '1'
    # The world drawn at 0.4 of the screen and scaled up by the title's upscaler (D-071, the user's
    # choice on 2026-12-20, not to be revisited): 14.14/14.19 fps against 13.38 at 0.5 (rs40-k).
    $settings.VICTORY_RENDER_SCALE = '0.4'
    # 16 GB of RAM: windows' CPU side in plain memory (avatarmanz#281), empty texture blocks by the
    # card's headroom (#285), idle host lists none took let go after 10 s (belobug#372), long driver
    # compiles bounded at first use too (avatarmanz#164). The RAM-band trims (#476) are on by default.
    $settings.VICTORY_WINDOW_PLAIN = '1'
    $settings.VICTORY_SPARES_BY_HEADROOM = '1'
    $settings.VICTORY_LIST_IDLE_TRIM_S = '10'
    $settings.VICTORY_PIPELINE_LOW_MEMORY = '1'
    # Series S levels its render targets off near 1.3 GB, so the default 3072 MB kept for them is never
    # given back (~1.75 GB of the card held for the whole run); 1536 is released within a minute
    # (trustno1-coder/VIctory-NVIDIA#196, Aggjeau).
    $settings.VICTORY_CARD_ROOM_FOR_TARGETS_MB = '1536'
    # Windows of title memory outside buffers on the card, with title memory itself as their CPU
    # side: in the world's load they came to 3.5 GB of the PC memory shared with the card, whose
    # budget (half the RAM, 7.46 GB) ran out (0x8007000E, run of 2026-11-28 12:29) while 2.8 GB of
    # the card were free. Windows go there while the card is under 80% of its budget; the rest stay
    # in shared memory as before. (VICTORY_WINDOW_PLAIN above only counts for windows on the card.)
    # At most 896 MB of them (D-073, 2026-12-22; 3584 before): how many went there changed from run to run, and with
    # 1.9 GB the card ended over its 7.37 GB budget and the same build gave 9-15 fps instead of 17 (1280 left it at the
    # edge once the textures came in all their levels: 7.35 GB and ~10 fps, ab-front-k; 896: 6.5 GB and 18, ab-fs-k).
    $settings.VICTORY_CARD_WINDOWS_MB = '896'
    $settings.VICTORY_WINDOW_IN_TITLE = '1'
    # Every title buffer's copy on the card (not only those of 16 MiB or more, the default under 12 GB):
    # shaders read them from the card's memory and the card, not the CPU, looks for what they wrote.
    # The CPU snapshotted ~217 MB of copies a frame for that (25 ms of the submitting thread); with
    # them on the card, 6.50 and 6.57 fps in the world against 5.15-5.56 (2026-12-05, D-037), the card
    # ~70 MB fuller. As the other forks run it (fxceless c36971b2).
    $settings.VICTORY_CARD_BUFFERS_MIN_KB = '64'
    $settings.VICTORY_CARD_BUFFERS_MB = '1024'
    # Mesh dispatches run as compute (no mesh shaders here: ~3,000 indirect and ~350 direct a frame in
    # the world, ~1.2 groups each) held in runs while the title only sets pipelines and roots between
    # them: the conversion passes, one wait, the compute passes, one wait, the draws, one wait. Alone,
    # each call made the card wait three times. 6.94 and 6.72 fps in the world against 4.71 and 4.72
    # (2026-12-05, D-039).
    $settings.VICTORY_MESH_RUN = '1'
    # Textures' staging buffers cut from 64 MiB blocks used again, though -LowMemory keeps textures
    # out of blocks: one upload buffer per texture made 26,711 in the world's load (14.2 GB), which
    # the driver cuts from 32 MB chunks of its own that it keeps (4.5 GB of write-combined pages,
    # 2.8 GB of them in RAM), and the title's memory was paged out (runs of 2026-11-28 13:39, 15:28).
    $settings.VICTORY_STAGING_POOL = '1'
    # Host lists that have run, and objects let go, wait 16 submissions instead of 64 before they are
    # reset or dropped (what the upstream's residency mode picks for PCs of 32 GB or less): ~1,050
    # lists alive in the world's load instead of ~1,740, and their allocators live in the PC's memory
    # shared with the card. With 64 that memory went past its budget, 7,671 of 7,463 MB, and a host
    # list could not close for want of memory (0x8007000E, run of 2026-11-28 21:32). (The device hangs
    # of 20:16 and 20:53 came with 16 and with 64 alike, at one draw: not this setting.)
    # 8 from 2026-11-29: batch runs with the profile as it is, frames in the first 8 minutes of the world's
    # load, 16 gave 790 and 820, 8 gave 1,107 and 1,089, no device loss in two runs of 12 minutes. If a device
    # loss with a page fault comes back (as on 2026-11-25), -More @{VICTORY_BURY_LAG='16'}.
    $settings.VICTORY_BURY_LAG = '8'
    # (VICTORY_LIST_POOL_MOST=512, the idle pool kept from shrinking as the PC's memory shared with the
    # card fills, was tried in the run of 2026-11-28 21:20: that memory went past its budget, 7,708 of
    # 7,463 MB, and a host list could not close for want of memory (0x8007000E) three minutes in. The
    # pool's shrinking is what keeps the load alive; the churn of lists made anew is its price.)
    # A title list gives its host list up when it is submitted and takes one from the pool when it records
    # again, instead of keeping one (with its allocators' memory) all the time. Tried 2026-11-28 with the
    # pool shrunk (lists made doubled); with the pool at 256 where the world runs (D-042), 2026-12-06:
    # ~950 host lists alive instead of ~1,250, the shared memory ~5.2-5.3 GB instead of ~5.85, RAM free
    # ~1.85-2.0 GB instead of ~1.1 (late256-k at the base, fps the same; late-cut-k at the best cut, 9.99 fps).
    # -More @{VICTORY_LIST_HOST_LATE='0'} keeps a host list on every title list again.
    $settings.VICTORY_LIST_HOST_LATE = '1'
    # The title's 6.1 GiB of physical pages in sections of 16 MiB, not one section with views by the
    # hundred thousand: what moves a section's pages (trimming, which a 16 GB PC does all the time)
    # walks its views under the section's lock. ProjectLeonida/mandy's launcher sets 16 (mapping holds
    # 43 -> 9 ms a frame there); here the load spent 9.7 s of kernel time a frame (run of 2026-11-28 18:16).
    # 256 MiB since 2026-12-01 (D-030): frames in the first 8 minutes of the world's load 1,210 and 1,168
    # against 1,054-1,180 with 16 MiB, 1,101 with 64, 1,046 with 512 (with the write-combined switch below);
    # the same size victory-amd#48 found best on an RX 7900 XTX.
    $settings.VICTORY_SECTION_MB = '256'
    # What shaders write into copies of write-combined title memory stays on the card, not copied back
    # (D-031): the title's CPU writes that memory and does not read it. Batch of 2026-12-01: 3.50 and 4.23
    # fps in the world alone, 3.42 / 4.43 / 3.50 with 256 MiB sections, against 3.16 for the baseline and
    # 3.3-3.4 before; victory-amd#12: copy-back 41 -> 10 ms a frame. Risk: a CPU reader of those bytes sees
    # older ones (look for wrong pictures). -More @{VICTORY_WC_NO_BACK=''} copies them back again.
    $settings.VICTORY_WC_NO_BACK = '1'
    # ...except writes declared on ranges under 64 KiB (D-040): a page the CPU writes goes up whole and took
    # back a small value shaders wrote beside it, and one of the two scene textures came out black in ~10 %
    # of its frames (the black blink). Copied back: 0 black of 1,191 and 7.09 fps (wcsmall-pop-k) against
    # 0 of 1,010 and 6.16 with the whole copy-back; ~800 ranges, ~13 MB a frame. Without the pop watch, 7.15
    # fps against 7.01 before and 6.57 with the whole copy-back (wcsmall-k, wc-base-k, wcback-k).
    $settings.VICTORY_WC_BACK_BELOW = '64'
    # A host list whose Close fails (an invalid command; the intermittent fault of STATE item 47, three of ~30 runs
    # on 2026-12-06, at the world's first frames) is left out of its submission and the game goes on, instead of
    # ending. A frame (or a texture it wrote) may come out wrong. -More @{VICTORY_SURVIVE_BAD_LISTS='0'}: ends again.
    $settings.VICTORY_SURVIVE_BAD_LISTS = '1'
    # 64 MB of send memory kept spare between submissions (write-combined, in the PC's memory shared with
    # the card). On 2026-11-28/29, with the shared memory at its edge, none was kept (768 gave 291-446
    # frames in the first 8 minutes of the world's load and one run out of memory, 256 gave 535 and 473,
    # none 773 and 756). On 2026-12-06 the late host lists gave ~0.6 GB of it back, and send buffers are
    # made from 1 MiB (8 before): made anew each time, 77 MB a frame of new pages took the submitting
    # thread ~20 ms a frame; with 64 MB spare it takes 2.5 ms, 9.99 -> 11.29 fps at the best cut
    # (late-cut-k, spare64-cut-k), the shared memory the same. -More @{VICTORY_SEND_SPARE_MB='0'}: none.
    # 192 since 2026-12-22: at 17 fps the sends in the air pass 64 MB, and ~2 buffers a frame (17 MB) were made anew: -0.7 to
    # -1.0 ms a frame, measured inside one run (ab-fs-k); the shared memory stays at ~5.2 of 7.46 GB.
    $settings.VICTORY_SEND_SPARE_MB = '192'
    # A full-screen pass (three vertices, one instance) whose pixel shader hangs the RX 580 a minute or two
    # after it first draws, device hung (887A0006) with no page fault, in every run that reached it on
    # 2026-11-28; with it skipped, or with a stub pixel shader in its place, runs went 9 minutes on. It reads
    # three textures, a constant buffer and two samplers it picks from the heap by indices the title gives.
    # It was skipped from then (some effect missing meanwhile); diagnostics builds only.
    # With TdrDelay at 10 s (2026-12-01) one run drew it 9.5 minutes with no hang, the next hung 48 s in
    # (887A0006 again): not only Windows' 2 s timeout, a real hang now and then.
    # Drawn again since 2026-12-07 (D-044): it drew 8 to 9.5 minutes with no hang in each of five runs at
    # 960x540 and four at 1920x1080, three of those at the base's frame rate (8.40-8.73 against
    # 8.45-8.76 fps); the fourth ran at 6.45 with 145 more draws a frame and the card's memory at its
    # budget, which no run with it skipped has shown. -More @{VICTORY_SKIP_PIPELINES='c3878e7eee5ae6e5'}
    # skips it again.
    # Five compute pipelines the intro binds together (dc33a831d92addd1, 6c4160eab4a573bb, 13dfdd3b1136e407,
    # b68f0931f1f47e61, 95988cc1e16f1d89): the frame of their first use ended the run with "a host command
    # list did not close" (0x80004005) when they were ready by then, 2 of 3 runs on 2026-12-05, and they were
    # skipped (D-036). Drawn again since 2026-12-07 (D-045): eight runs drew them (five at 960x540, three at
    # 1920x1080) and every one reached the world with no "did not close", the base at 8.67-8.77 fps.
    # Passes of the title left out (diagnostics builds, as the release's; 2026-12-15/16, chosen by the user): the
    # clouds and volumetric fog with what lights them, the 'fog' group of oldwolf's RX 580 lists (rx580/skip/
    # skip_fog.txt, 533901a4a by bymsec, GPL-3.0-or-later: "All clouds and fog. Off: clear sky, big fps gain"),
    # and the screen probes' rays ('sprays' and 'sptrace': "Off: picture looks the same"). At the cut, with the
    # hair's shadow masks out too: 12.00/11.88 fps (fog) and 12.21/12.84 (fog and rays) against 11.60/11.60. The
    # hair's masks (0a5ecfee6b79e13b) stay: without them dark tiles sat on the back around the hair. Not the
    # screen probes' resolve (34fb51b8a0312e82): the ambient light hangs on it. -More @{VICTORY_SKIP_PIPELINES=''}
    # draws them all again; -More @{VICTORY_SKIP_PIPELINES='<16-digit hashes, comma-separated>'} skips others.
    $skipFog = @(
        '0184869d6e47e5fa', '022eb4531da1421b', '037ba4fa5aecbf89', '04be1ad677ff1627', '06796b9a23b4a7b1', '06efbac74337f1f9', '08055d95e9ee79c0',
        '0903802745985664', '0908c3a85098c08c', '0a4eca09cad151c0', '0d6e8ac93ccea91b', '103169cc282057de', '136986812880cead', '13f18b271bfdaca6',
        '14dab98c0164d04f', '1a90e86251be0059', '1ac5f63486c4698b', '1f69e52b2cb228b9', '20ab5ea44cad8dca', '26cf79a814c4a7c8', '2862e80ae0bfbd1f',
        '2c2075d881142585', '2d1a812e23c2b70f', '2dc1a06791036e46', '308ea2eba12a6cdb', '349b369241a4a2c0', '34d88edf583f3778', '3ba43788837929e2',
        '481d8caa494c661c', '4a88a9732b2f30c4', '4c97c2ac777ebc3c', '4c9cd93d98b9347f', '4ceef06fab7b49dc', '4e65e4280be47b4b', '4edee813f2d43b22',
        '4fed4bf6248dbea2', '542917a7b1af4dcd', '57618bcd8cc9101e', '577248728544d74b', '5aaa5696da08522b', '5b2ce592c3a5dd09', '5b919f378a79b1a1',
        '5d31643ffcd84085', '5e197ce95da2d6ad', '6336cb3769fc53d7', '6697dff15287e544', '68029c67dca01425', '690e2883f9dd25d8', '6a00f3f2f3518924',
        '731a39171b568298', '738d38d6515d3176', '7398df71d31fc190', '73f5ecacf7b91cad', '756fa3f4e4b4e935', '776d835da5ffa646', '782e8e19cfa21ce1',
        '7a071f906f98311b', '7c1419b5888b6d38', '7ddd1b511732d145', '7ec32976ba4a1227', '80bdad8d1c7d2579', '84eafa50504bc9ef', '85f8e9aba7fde2a6',
        '87df99711607dd60', '8885c63bf7de1242', '89106710b9d623ca', '8a7b68076089f7a8', '8b9483919d8d5e99', '8bbcbda6008eaa37', '8d0899ce5fcf72a7',
        '90f66a7ce8cd6085', '914e86141fa3b37f', '915ed81ea580a276', '919bafe017d59512', '9381f54ec01b7adb', '95233550c259a69e', '962a7cfc5520cf4f',
        '982f3cccd5c04294', '9938c251a313fe28', '9c15f00bc28065f6', '9c6637ef8c1f1d96', 'a1bf269d5b19f025', 'a3d1a26ad0c8c2cd', 'a64f464c720ebaed',
        'a76402b7158613cf', 'a9983f75e1e974a1', 'ab8bd5a9904baf76', 'b2711644ca5566cc', 'b3077d23eaff71b8', 'b461734931c923ed', 'b4939788e50c1ed7',
        'b7de1a805fbbac3c', 'b90ad53ea8b086b0', 'b92705a8d54e0bdc', 'bba90b2f0ff2eada', 'bc6ca78d5425c179', 'bf59ac28a62312e6', 'c33149466b5352ed',
        'c5c4a7e31b5aa399', 'c646797e77de849a', 'c7feccae4e01e454', 'cc0d865a1beb449c', 'ce2378e5e8711aad', 'ce30cb330ef34306', 'cf7a9d328289d2a8',
        'd1934235b4c1a802', 'd864923596f7bf27', 'd9978c76c746d809', 'dafaedf3b3cf3c09', 'db18772fff8e2c62', 'db967f7b25eba39a', 'dd1a1a8167ae636e',
        'df3aef23e6df0b24', 'e10bafd88a7467ad', 'e1a4af1d3785a7ab', 'e3d5f313df8f0bd0', 'e5008781a83e9e6d', 'e510f34f4e2abadb', 'e71c92f2a86c8760',
        'e9f044cc2135ac16', 'eac3d51050d9cc0c', 'ede59e0c382bd4d9', 'ef05293f6107fc99', 'f1bebc473f4923fc', 'f42a5dca3107b08e', 'f4ec8e2b4d2439f8',
        'f9f99e5e42f9181b', 'fb251bdc3c450bd3', 'fd3c748e840337a9'
    )
    $skipProbeRays = @(
        '2809db6c31de483d', '39f0e9aeb156a61c', '66d8f8f6a74feddb', '76fdb58dbf701cbe', 'cb6adcc6da2613ff', 'df93b9fe80e2b9c2', 'f22a76fcb967ee59',
        'ffdb43445541c981'
    )
    $settings.VICTORY_SKIP_PIPELINES = ($skipFog + $skipProbeRays) -join ','
    # The shading of what rays hit, 140 dispatches a frame in the cell: without -RayTracing no structure is built, so none hits
    # anything (D-079). Pictures with and without it, 10 s each in turns, are the same. -More @{VICTORY_SKIP_NAMED=''}: drawn.
    if (-not $RayTracing) { $settings.VICTORY_SKIP_NAMED = 'CS_RaytracingResolve_' }
    # With the title's passes lighter the card waits for our submitting thread (~12 ms a frame, 2026-12-16), and
    # 6-8 ms of that thread went waiting for the heaps' records. VICTORY_PORT_JOURNAL (renderer port #7, off by
    # default) asks for the heaps' round at the title's submit, so it runs while the submission waits in line, and
    # keeps the write journal's notes under locks of their own (D-059): that wait 2.3-3.5 ms, and in four alternated
    # pairs at the cut 12.48/12.66/12.52/12.56 fps against 12.47/12.33/12.48/12.29 (+1.3 %, each pair won).
    # -More @{VICTORY_PORT_JOURNAL=''}: as before.
    $settings.VICTORY_PORT_JOURNAL = '1'
    # The console's float forms in the cheaper exact ones of the RDNA hosts (D-046): the legacy product
    # (0 times anything is 0) with one comparison instead of two and an `or`, the host's maximum and
    # minimum, med3 of constants as a minimum of a maximum; exact but for the sign of a zero. -1 to -28 %
    # of the instructions of the heaviest compute programs (22f49712 -28 %, 512416d9 -11 %); in the game
    # 9.24-9.40 fps against 8.67-8.77 (2026-12-08, four runs each). On 2026-12-06 it moved nothing, while
    # the card's time went to 7a071f90's and 39f0e9ae's spills (D-043 fixed them). A new translation key:
    # the first run after a change translates and compiles again. -More @{VICTORY_GCN_FLOAT='0'}: as before.
    # And the legacy product as a plain one (bit 16, D-049, chosen by the user on 2026-12-09): not exact,
    # NaN where the console gives 0 (one factor an infinity or NaN, the other 0), +7 % in the world (10.00
    # fps against 9.33 from the same saves, 2026-12-08), the same frames with no black spots or flashes.
    # -More @{VICTORY_GCN_FLOAT='7'}: the exact form (if something on screen goes black or flickers).
    # And the sine and cosine of turns without the checks for -0 and the exact zeros (bit 64, TRIG,
    # D-063): the console's one instruction was ~10 here; the world's heaviest pass (22f49712) 6.11 ->
    # 5.84-5.87 ms on the card (2026-12-18, stamps alternated). The first run after it translates and
    # compiles every shader again. -More @{VICTORY_GCN_FLOAT='23'}: as before.
    $settings.VICTORY_GCN_FLOAT = '87'
    # The card's compare of the title's 174 MB heap (declared written whole by a table view) looks only where it
    # changed lately plus a sixteenth in turn (D-064, 2026-12-19: the compare 1.5 ms of the card's against 3.0, the
    # same pieces fetched, none found late). -More @{VICTORY_HOT_COMPARE=''}: the whole heap, as before.
    $settings.VICTORY_HOT_COMPARE = '1'
    # A small fill of upload memory goes on without waiting for flights where no shader wrote the page in 600 frames
    # (D-064: the title's ring of constants, 0x180 bytes a frame in that heap; 13.70/13.70 fps against 13.28/13.54).
    # -More @{VICTORY_FILL_TITLE=''}: it waits, as before.
    $settings.VICTORY_FILL_TITLE = '2'
    # Our lists' allocators are reset on a thread of their own when they come back (D-065, 2026-12-20: the card idle
    # behind the submitting thread 6.6/7.0 ms a frame against 9.8/10.1, 13.94/13.85 fps against 13.72/13.65).
    # -More @{VICTORY_RESET_ASIDE=''}: reset where they are taken, as before.
    $settings.VICTORY_RESET_ASIDE = '1'
    # Only texture blocks and textures wait until the card has mapped them; buffers are named only by lists recorded
    # after they exist (D-065: the waits 12-14 s a run against 42-46). -More @{VICTORY_WAIT_RESIDENT=''}: all wait.
    $settings.VICTORY_WAIT_RESIDENT = 'textures'
    # The write guards' lock is shared by faults and refreshes, with a claim per 64 KiB block (renderer port #6, D-066,
    # 2026-12-20: the waits for it 20 ms a frame over all threads against 100, the title's own 18-19 against 81-86; the
    # refreshes 14.8-16.4 ms against 18.4-20.4; fps the same with the card 87-90 % busy, 12.47 against 12.41 by day).
    # -More @{VICTORY_PORT_GUARD=''}: one lock taken whole, as before.
    $settings.VICTORY_PORT_GUARD = '1'
    # The night of 2026-12-22 (D-072 to D-074), each measured inside one run, on against off (docs/gtavilow/MEASUREMENTS.md).
    # The title is told a frame early that the card is done, so it records its next frame while the card draws: 58-59 ms a
    # frame against 65-68, up to a frame more between the pad and the screen. While the card's bytes of a frame told early
    # have not landed, what the title wrote since then stays (ahead/newer.rs). -More @{VICTORY_TELL_AHEAD=''}: told when done.
    $settings.VICTORY_QUIET_WAIT = '1'
    $settings.VICTORY_TELL_FIRST = '1'
    $settings.VICTORY_TELL_AHEAD = '1'
    # What the title writes in its descriptor heaps after such a telling is shown when the card is done with the frame told
    # early. Without it shaders found a buffer's descriptor where a texture's was, and the card hung (D-094). Never 0 while
    # VICTORY_TELL_AHEAD is 1.
    $settings.VICTORY_SLOTS_LATER = '1'
    # Compute programs of the title's 32-lane waves run two waves in one of the card's 64 lanes where the translator can
    # (lamp shadows and others; the idea and part of the code from avatarmanz PR 363): -2.4 ms a frame.
    $settings.VICTORY_WAVE_PAIRS = '1'
    # The lists go to the card from a thread of their own, the present and the uploads too: -1.8 to -2.9, -3.2, -4.7 ms.
    $settings.VICTORY_SEND_ASIDE = '1'
    $settings.VICTORY_PRESENT_ASIDE = '1'
    $settings.VICTORY_UP_QUEUE = '1'
    # Constants read in the card's copies; barriers joined; stores and copies beside the guards: -1.0, -0.2, -1.6, -0.5 ms.
    $settings.VICTORY_PORT_CBV = '1'
    $settings.VICTORY_PORT_CBV_COPIES = '1'
    $settings.VICTORY_JOIN_BARRIERS = '1'
    $settings.VICTORY_STORE_BESIDE = '1'
    $settings.VICTORY_COPY_BESIDE = '1'
    # A table's descriptors copied in one call; what draws read looked at again only when a texture changed: -1.5, -2.9 ms.
    $settings.VICTORY_TABLE_BATCH = '1'
    $settings.VICTORY_READY_KEYS = '1'
    # Part of the same set in the 12-minute runs without a crash (tl26-k, w1280-k), not measured each alone.
    $settings.VICTORY_LIST_PLAN = '1'
    $settings.VICTORY_JOIN_REFRESH = '1'
    $settings.VICTORY_TABLE_QUICK = '1'
    $settings.VICTORY_LISTS_ASIDE = '1'
    # 16 host lists record into one allocator, one after another (D-081): each allocator takes 1 MB of the PC's memory
    # shared with the card whatever is in it, and the world keeps ~1,500 lists alive. That memory 5,982 -> 4,671 MB, and
    # no crash for want of it once the camera moves (mov58-k died of it at 500 s). The fps standing still is the same.
    # -More @{VICTORY_SHARED_ALLOCATORS=''}: one each, as before.
    $settings.VICTORY_SHARED_ALLOCATORS = '16'
    # Each held mesh call gets a slice of output of the size its program needs (D-082), instead of 32 MB for every call of
    # a run with one large program in it, six a run: 274 -> 184 runs a frame, -1.3 ms, more the longer the game runs.
    $settings.VICTORY_MESH_OWN_SLICES = '1'
    # The threads the submitting one shares its work with run above the normal priority, as it does (D-083): with every
    # processor thread taken they stood milliseconds before they began. Refreshes 14-15 -> 9-10 ms a frame, -0.8 ms.
    $settings.VICTORY_HELPERS_ABOVE = '1'
    # The submitting thread goes once, not three times, through the copies of a submission's lists, and a title copy has only
    # the textures it wrote into looked at again, not all of them (D-083): -0.4 (+-0.3) and -1.1 ms (+-0.3).
    $settings.VICTORY_PLAN_UNION = '1'
    $settings.VICTORY_TEXTURES_KEPT = '1'
    # The buffers that lists' copies go through are kept for the next copy (D-084): made anew, five a frame held the threads
    # that translate lists 26-31 ms. -1.6 ms a frame (+-0.2, the median). And a buffer view of the heap that shows something is
    # looked at again for no write after 64 frames, not 16: -1.0 ms (+-0.2).
    $settings.VICTORY_KEEP_COPY_BUFFERS = '1'
    $settings.VICTORY_HEAP_ROUND = '64'
    # Of a table made for a draw, the slots its shader's code never reads (some 20,000 of 52,000 a frame) are not made
    # (D-086): -0.4 ms a frame (+-0.2, the median).
    $settings.VICTORY_NAMED_SLOTS = '1'
    # One preparation takes parts of all the title's queues together, and behind a step only what it wrote is brought up to
    # date again (D-076): -2.4 and -2.3 ms a frame. The three after them: -0.6, -0.7 and -0.3, about what can be measured.
    $settings.VICTORY_JOIN_QUEUES = '1'
    $settings.VICTORY_FRONT_ALL = '1'
    $settings.VICTORY_WRITTEN_ONLY = '1'
    $settings.VICTORY_UNDER_ASIDE = '1'
    $settings.VICTORY_LATE_WAIT_LISTS = '512'
    $settings.VICTORY_SWEEP_EVERY = '6000'
    # Told early, the title gives back or takes anew memory the card has not written yet: the card's bytes stay out of what
    # it wrote since, though it be as it was before. Without it the title now and then ended in its own page allocator (D-077).
    $settings.VICTORY_LATE_KEEP = '1'
    # And of the memory it gives out anew every frame, a block of 64 KiB it wrote in since is its own, whole: where it wrote
    # what was there before (a matrix's zeros), nothing else tells. Without it the world seen through a window was garbage
    # for a frame, in some two of a hundred (D-088).
    $settings.VICTORY_LATE_BLOCK = '1'
    # The same for what the title copies in beside the guard, which leaves the block closed: without it Lucia's hair burst
    # and polygons as large as the room stood for a frame, 21 times in 8.5 minutes; with it never in 17 (D-106).
    $settings.VICTORY_LATE_MARKS = '1'
    # What the title copies on the card is known by the bytes, not by the block: older bytes no longer go up over what a shader
    # wrote beside them. Without it the skin of a face, or a whole character, was gone or burst for a frame (D-092). ~0.7 ms.
    $settings.VICTORY_COPY_RECORDS = '1'
    # (On by default in every profile since 2026-11-29, ported from foxhound: VICTORY_PRELUDE_POOL, host
    # lists give their prelude back at reset; VICTORY_ROOM_REAL, no new textures with the card's memory
    # within 256 MB of its budget. -More @{VICTORY_PRELUDE_POOL='0'} or @{VICTORY_ROOM_REAL='0'}: as before.)
    # (VICTORY_TEXTURE_MAX=512 was tried here in the run of 2026-11-28 16:23: host textures stayed at
    # 3.0 GB, ~180 KB each, since most of the title's are small already. Left at its default.)
    # (VICTORY_ALLOCATOR_TRIM was tried here in the run of 2026-11-28 13:39: 9,086 allocators taken
    # anew and the write-combined pages did not move, so they are not the allocators'. Left off.)
    # The title's hang watchdog (a thread of its own) ends the run with a write to address 0 at
    # title+0x23cf683 when its main loop has not ticked for 30 s, which the world's load does on a
    # 16 GB PC (runs of 2026-11-28 11:25 and 11:30, docs/gtavilow/MEASUREMENTS.md). The tick is the
    # byte at title+0x71b6331 (the watchdog tests bit 0, starts its 30 s again and clears it);
    # VICTORY_POKE sets it twice a second. For this executable's image only (v1.0.2.1, image hash
    # b99f876b...): another build has it elsewhere. -More @{VICTORY_POKE=''} turns it off.
    $settings.VICTORY_POKE = '71b6331:01'
}
if ($D3D12Debug) { $settings.VICTORY_D3D12_DEBUG = '1' }
if ($RayTracing) { $settings.VICTORY_BVH_BUILDER = '1' }
if ($Fsr4K) { $settings.VICTORY_FSR_4K = $Fsr4K.ToLowerInvariant() }
# Every run gets a folder: its console (console.txt) and, with -MemWatch, its memory.
$root = if (Test-Path 'D:\') { 'D:\gtavilow-data\runs' } else { Join-Path $env:TEMP 'gtavilow-runs' }
$runDir = Join-Path $root (Get-Date -Format 'yyyyMMdd-HHmmss')
if (-not $DryRun) { New-Item -ItemType Directory -Force $runDir | Out-Null }
if ($MemWatch -gt 0) {
    $settings.VICTORY_MEMWATCH = "$MemWatch"
    $settings.VICTORY_MEMWATCH_FILE = Join-Path $runDir 'memwatch.csv'
    Write-Host "Memory watch: $($settings.VICTORY_MEMWATCH_FILE)"
}
foreach ($k in $More.Keys) { $settings[$k] = $More[$k] }
# An empty value in -More removes the setting (VICTORY_POKE='' leaves the title's watchdog alone).
foreach ($k in @($settings.Keys)) { if ($settings[$k] -eq '') { $settings.Remove($k) } }

# -More @{VICTORY_BUILD_DIR='<name>'} runs target\<name>\victory.exe instead of -Build's: an A/B of two
# builds from a batch plan, which sets only VICTORY_* values (a copy of the other build put there).
$buildDir = $Build
if ($settings.ContainsKey('VICTORY_BUILD_DIR')) {
    if ($settings.VICTORY_BUILD_DIR -notmatch '^[a-z0-9-]{1,40}$') { Write-Host "VICTORY_BUILD_DIR: a folder name under target\, letters, digits and '-'"; exit 1 }
    $buildDir = $settings.VICTORY_BUILD_DIR
    $settings.Remove('VICTORY_BUILD_DIR')
}
$victory = Join-Path $PSScriptRoot "..\target\$buildDir\victory.exe"
# -More @{VICTORY_SAVES_FROM='<folder>'} puts the title's saves back to a copy before the run. Since the saves
# work (D-047) each run goes on from the last one's autosave (the Player container is written every run), so
# the world a run starts in can drift; runs to compare start from the same saves. The folder is a copy of the
# saves root taken between runs (D:\gtavilow-data\saves-*, outside the repository). The saves as they were go
# to D:\gtavilow-data\saves-last\<this run's folder name> first, the last 20 kept: with one copy replaced each
# time, a run started twice in a row (a batch stopped and started again) copied the restored saves over the
# player's own and they were lost (2026-12-09).
if ($settings.ContainsKey('VICTORY_SAVES_FROM')) {
    $from = $settings.VICTORY_SAVES_FROM
    $settings.Remove('VICTORY_SAVES_FROM')
    $saves = Join-Path $env:LOCALAPPDATA 'victory\data\7952987A\saves'
    if (-not (Test-Path (Join-Path $from '0009000000000001'))) { Write-Host "VICTORY_SAVES_FROM: no saves in $from"; exit 1 }
    $aside = Join-Path 'D:\gtavilow-data\saves-last' (Split-Path $runDir -Leaf)
    if ($DryRun) {
        "saves: $from -> $saves (the old ones to $aside)"
    } else {
        robocopy $saves $aside /MIR /NFL /NDL /NJH /NJS /NP | Out-Null
        if ($LASTEXITCODE -ge 8) { Write-Host "VICTORY_SAVES_FROM: the saves were not copied aside ($LASTEXITCODE)"; exit 1 }
        Get-ChildItem 'D:\gtavilow-data\saves-last' -Directory | Where-Object Name -match '^\d{8}-\d{6}$' |
            Sort-Object Name -Descending | Select-Object -Skip 20 | Remove-Item -Recurse -Force
        robocopy $from $saves /MIR /NFL /NDL /NJH /NJS /NP | Out-Null
        if ($LASTEXITCODE -ge 8) { Write-Host "VICTORY_SAVES_FROM: the saves were not put back ($LASTEXITCODE)"; exit 1 }
        Write-Host "Saves from $from"
    }
}
if ($DryRun) {
    $settings.GetEnumerator() | Sort-Object Name | ForEach-Object { "{0}={1}" -f $_.Name, $_.Value }
    $agilityDir = if ($env:VICTORY_D3D12_AGILITY) { $env:VICTORY_D3D12_AGILITY } else { Find-Agility }
    "VICTORY_D3D12_AGILITY=$agilityDir"
    $consoleArg = if ($Console) { " --console $($Console.ToLowerInvariant())" } else { '' }
    "$victory run $Exe$consoleArg --execute"
    exit 0
}
if (-not (Test-Path $victory)) { Write-Host "No $victory. Build it first (README.md)."; exit 1 }
if (-not (Test-Path $Exe)) { Write-Host "No $Exe."; exit 1 }
# (Other settings left over in this window go; where your files are stays.)
$paths = 'VICTORY_CONFIG', 'VICTORY_GAME_DIR', 'VICTORY_CACHE_DIR', 'VICTORY_DATA_DIR', 'VICTORY_FIDELITYFX_DIR', 'VICTORY_D3D12_AGILITY'
if (-not $env:VICTORY_D3D12_AGILITY) { $env:VICTORY_D3D12_AGILITY = Find-Agility }
if ($env:VICTORY_D3D12_AGILITY) {
    Write-Host "Agility SDK: $env:VICTORY_D3D12_AGILITY"
} else {
    Write-Host "No Agility SDK found (.local\agility\<version>\D3D12Core.dll): on Windows 10 the title gets shader model 6.5 and cannot run."
}
$inherited = @(Get-ChildItem Env:VICTORY_* | Where-Object { $_.Name -notin $paths })
foreach ($entry in $inherited) { Remove-Item "Env:$($entry.Name)" }
foreach ($k in $settings.Keys) { Set-Item "Env:$k" $settings[$k] }
$discarded = $inherited | Where-Object {
    $_.Name -notin $More.Keys -and -not $_.Value.Equals([Environment]::GetEnvironmentVariable($_.Name))
} | Sort-Object Name
if ($discarded) {
    Write-Host "Discarded inherited values for $($discarded.Name -join ', '). Use -More to pass them explicitly."
}
$Exe = (Resolve-Path $Exe).Path
$runArgs = @('run', $Exe)
if ($Console) { $runArgs += @('--console', $Console.ToLowerInvariant()) }
$runArgs += '--execute'
Push-Location (Join-Path $PSScriptRoot '..')   # victory.toml is looked for here
# (Not $console: PowerShell names are case-blind, and -Console allows only series-x or series-s.)
$consoleLog = Join-Path $runDir 'console.txt'
Write-Host "Console: $consoleLog"
# PowerShell 5.1 hands native stderr lines over as error records: kept as their text, and a
# profile's $ErrorActionPreference = 'Stop' does not end the capture.
$ErrorActionPreference = 'Continue'
try {
    & $victory @runArgs 2>&1 |
        ForEach-Object { if ($_ -is [System.Management.Automation.ErrorRecord]) { $_.Exception.Message } else { "$_" } } |
        Tee-Object -FilePath $consoleLog
} finally { Pop-Location }
Write-Host "Run folder: $runDir (send it to Claude)"
