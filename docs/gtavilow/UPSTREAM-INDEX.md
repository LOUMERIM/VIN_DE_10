# Ãndice de PRs do upstream (gerado)

Gerado em 2026-11-27 23:16 contra `fase/1-unificacao df50554d`. Refs locais: `refs/pr/<fork>/<N>` (`git fetch belobug avatarmanz`).
Classe automÃ¡tica pelo assunto do Ãºltimo commit; a triagem manual fica em UPSTREAM.md.
`+N` = commits do PR que faltam na base. **Base antiga** = PR aberto sobre `belobug/main` (linha anterior ao rx9070xt), que precisa de rebase manual.

Total: 780 Â· jÃ¡ na base: 53 Â· abertos com commits: 727

## polaris (33)

| Fork | PR | +N | Data | Autor | Assunto | Tamanho |
|---|---|---|---|---|---|---|
| avatarmanz | 18 | +1 | 2026-11-26 | gomeaw | Assign disjoint thread IDs to tiled wave32 compute groups | 3f, 366+, 92- |
| avatarmanz | 20 | +5 | 2026-11-26 | Abdellah Khanani | RDNA1: fix mesh fallback pipeline limits | 14f, 2779+, 80- |
| avatarmanz | 81 | +4 | 2026-11-26 | Pavel | wave64: a block index the structure does not know is not a block some lanes leave out | 2f, 233+, 19- |
| avatarmanz | 103 | +1 | 2026-11-26 | rivaldodev | NVIDIA & wave32 improvements ported from rivaldodev/VItoriaBr | 16f, 1388+, 40- |
| avatarmanz | 142 | +2 | 2026-11-26 | gomeaw | Invalidate cached shader translations after the first-lane change | 43f, 4774+, 441- |
| avatarmanz | 152 | +1 | 2026-11-26 | gomeaw | Reuse the wave32 group barrier across consecutive LDS reads | 4f, 120+, 9- |
| avatarmanz | 165 | +1 | 2026-11-26 | Calvix2k | GPU: the executable exports the Agility runtime, so Windows 10 gets shader model 6.6 | 3f, 47+ |
| avatarmanz | 209 | +1 | 2026-11-26 | YOGESH9139 | emit: wave64 programs with LDS in lane branches run in waves of 32 on 32-lane hosts (VICTORY_LDS_REGION_RACE) | 1f, 23+ |
| avatarmanz | 268 | +1 | 2026-11-26 | Amine El Mahouti | ir::build: no unspill work without parked lanes; no Vec per VALU name | 2f, 17+, 3- |
| avatarmanz | 286 | +1 | 2026-11-26 | sharan104 | Wave64 own bits: a loop whose bits still to visit are joined in an SGPR is refused when that join leaves the loop | 1f, 36+, 1- |
| avatarmanz | 296 | +1 | 2026-11-26 | sharan104 | Whole-wave sections: a v_permlanex16 reads a disabled lane only with fetch-inactive | 1f, 48+, 2- |
| avatarmanz | 308 | +1 | 2026-11-26 | compaccount1-coder | Shaders: a select on a lane mask held as a number keeps the console's lanes | 2f, 33+ |
| avatarmanz | 354 | +2 | 2026-11-26 | Serph91P | Killed lanes going on with their quad: programs that then meet a constant lane mask are translated as before (13 of the title's); translator version 2 | 5f, 125+, 7- |
| avatarmanz | 355 | +1 | 2026-11-26 | Serph91P | Replay: --pixel reads a depth texture's texels from the copy of its depth plane in that plane's format | 1f, 14+, 2- |
| avatarmanz | 404 | +2 | 2026-11-27 | simbaui4life | Shaders: a constant lane past the wave is its lane modulo the wave before unspill too | 3f, 65+, 5- |
| avatarmanz | 426 | +2 | 2026-11-26 | victory-local | Agility SDK: the system's runtime when there is no .\D3D12\D3D12Core.dll beside the executable (fork PR #856) | 3f, 119+ |
| avatarmanz | 459 | +1 | 2026-11-27 | bbing13 | Win10 + RDNA1: Agility SDK, mesh->compute fallback, per-stage sampler spaces | 20f, 3201+, 84- |
| avatarmanz | 469 | +17 | 2026-11-27 | Giovanni | Shader translator version 2: helper-lane readfirstlane, constant float compares, g16 gradients, local annotateHandle, export target 16 | 18f, 571+, 54- |
| belobug | 71 | +1 | 2026-11-26 | romainhedouin | Comments and docs say what the code does now (mesh pipelines, three XMA subframe sizes, BCPack and XMA no longer planned, fences moved by the host GPU) and s... | 10f, 26+, 21- |
| belobug | 268 | +6 | 2026-11-27 | redlight-06 | pipeline: name a wave64 compute program the host cannot run (#9) | 12f, 1021+, 2- |
| belobug | 345 | +3 | 2026-11-27 | MamaLeVrai | Read masks with lanes outside EXEC on hosts that run the console wave whole | 4f, 178+, 3- |
| belobug | 360 | +2 | 2026-11-26 | Aerodymeus | Merge branch 'a-publier' into win10 | 16f, 593+, 7- |
| belobug | 363 | +2 | 2026-11-26 | TinkerBell-90 | Shaders: ds_bpermute_b32 reads within the lane's 32-lane half | 3f, 94+, 24- |
| belobug | 366 | +1 | 2026-11-26 | fladit123 | Preserve divergent-loop scalar results across Wave32 halves | 3f, 573+ |
| belobug | 384 | +2 | 2026-11-26 | adrianmjim | GPU: a refused title root signature warns once per flags; one shader model 6.6 block in the test | 2f, 104+, 24- |
| belobug | 388 | +2 | 2026-11-27 | hussainmussa | Replay: --retranslate asks this PC's card before it takes 64-lane RDNA | 2f, 139+, 7- |
| belobug | 492 | +45 | 2026-11-27 | valoudd | docs: record DS swizzle wave32 coverage | 7f, 217+, 11- |
| belobug | 517 | +37 | 2026-11-27 | Michael Flynn | Intel: mesh-output strict off again, unattended settings sweep, -SkipFsr4, wave size in the refusal line | 22f, 1578+, 46- |
| belobug | 527 | +1 | 2026-11-27 | rustnoob-dev | GPU: say once when the host adapter lacks shader model 6.6 | 2f, 39+, 4- |
| belobug | 628 | +1 | 2026-11-27 | gomeaw | Reuse the wave32 group barrier across consecutive LDS reads | 4f, 120+, 9- |
| belobug | 647 | +1 | 2026-11-27 | IronMan | Shader: preserve scalar loop exits for conservative native wave32 compute | 4f, 407+, 1- |
| belobug | 650 | +1 | 2026-11-27 | Claude (XboxCompat) | Shaders: v_writelane_b32 takes its lane from S1[4:0] (wave32) or S1[5:0] (wave64) | 3f, 31+, 1- |
| belobug | 658 | +1 | 2026-11-27 | hajduzsolt | fix(gpu): select the D3D12 depth and stencil SRV planes | 1f, 89+, 1- |

## mem (80)

| Fork | PR | +N | Data | Autor | Assunto | Tamanho |
|---|---|---|---|---|---|---|
| avatarmanz | 72 | +1 | 2026-11-26 | godfathermixtape | victory-gpu: opt-in 90%/85% LRU VRAM GC, upload pool, and #256 retry-on-evict | 9f, 2028+, 64- |
| avatarmanz | 92 | +2 | 2026-11-26 | TheHoracio | Texture room back to 90 %, list reset tried again on out-of-memory, idle-list memory logged | 4f, 406+, 12- |
| avatarmanz | 105 | +1 | 2026-11-25 | Diogo Sousa | Card steps: read fills through placed copies, gather reads, bound the pool | 2f, 733+, 45- |
| avatarmanz | 119 | +1 | 2026-11-26 | ESAT | GPU: scale texture pool spares() by remaining DXGI VRAM headroom (#94) | 1f, 26+, 9- |
| avatarmanz | 126 | +1 | 2026-11-26 | ESAT | GPU: allow memory fault budget to recover per frame and exempt title buffers (#102) | 1f, 41+, 3- |
| avatarmanz | 158 | +8 | 2026-11-27 | Claude | play.ps1 writes down the title's pipelines so warm --used has some (#61); -Safe also waits for title memory before textures (#51) | 7f, 232+, 10- |
| avatarmanz | 164 | +1 | 2026-11-27 | Joseph Yang | Pipeline workers: opt-in low-memory mode keeps the slow-build limit at first use (#56) | 2f, 296+, 28- |
| avatarmanz | 180 | +1 | 2026-11-27 | Vladimir | victory-gpu: size-tiered card-buffer headroom and fence-safe LRU demotion | 7f, 2063+, 174- |
| avatarmanz | 198 | +1 | 2026-11-26 | feanorsun | Restart the idle texture sweep when its cursor passes the last texture | 1f, 27+, 1- |
| avatarmanz | 205 | +1 | 2026-11-26 | Vladimir | perf(gpu): reduce host RAM footprint via VM decommit and pool/shader trimming | 12f, 3350+, 252- |
| avatarmanz | 206 | +16 | 2026-11-27 | kripotker | Series X: fewer stalls and less RAM; stall stacks and a memory census | 27f, 1719+, 220- |
| avatarmanz | 211 | +1 | 2026-11-26 | YOGESH9139 | play.ps1: -SeriesS, and -Light for laptops and 8 GB cards | 1f, 15+, 1- |
| avatarmanz | 212 | +3 | 2026-11-27 | Vladimir | victory-gpu: yield superseded kept views under pressure and add recency-guarded heap eviction | 8f, 6304+, 1995- |
| avatarmanz | 225 | +1 | 2026-11-26 | Zayfway | Card buffers on 10-12 GB cards: every title buffer, 1536 MiB (was 16 MiB and up, 512 MiB) | 1f, 50+, 29- |
| avatarmanz | 236 | +1 | 2026-11-26 | feanorsun | Preserve full guest addresses when deduplicating BVH builder memory operations | 2f, 89+, 2- |
| avatarmanz | 241 | +1 | 2026-11-26 | sharan104 | title_memory_remapped hands the guards to open() by shared reference | 1f, 1+, 1- |
| avatarmanz | 243 | +1 | 2026-11-26 | sharan104 | Builder memory: a dword made ready to be written, or to come back, keyed by every bit of its address (addresses 8 GiB apart were one key) | 1f, 27+, 2- |
| avatarmanz | 248 | +1 | 2026-11-26 | sharan104 | Audio heap: a block freed while the decoder holds a slice of it stays in memory until the slice is let go | 1f, 71+, 3- |
| avatarmanz | 255 | +1 | 2026-11-26 | Zayfway | Idle host lists sized by the PC's memory shared with the card; a refused upload buffer lets go of what is kept and is tried again | 4f, 132+, 3- |
| avatarmanz | 271 | +1 | 2026-11-26 | Douglas Sposito | Freed copies are not kept 300 s once the process nears the PC's RAM (#234) | 1f, 49+, 2- |
| avatarmanz | 276 | +1 | 2026-11-26 | sharan104 | Replay: --dump writes what it can of a pipeline whose code was not recorded; shader code is checked against shaders.bin before room is made for it | 1f, 71+, 6- |
| avatarmanz | 277 | +1 | 2026-11-26 | Guillaume | Tests: memory the suite makes anew tells the watch nothing of the old at its address | 2f, 60+ |
| avatarmanz | 281 | +1 | 2026-11-26 | Zayfway | Windows on the card with their CPU side in plain memory (VICTORY_WINDOW_PLAIN=1, off by default) | 2f, 85+, 12- |
| avatarmanz | 285 | +1 | 2026-11-26 | Guillaume | Pool: empty blocks kept follow the card's headroom below 85% (VICTORY_SPARES_BY_HEADROOM=1, off by default) (#94) | 1f, 53+, 3- |
| avatarmanz | 293 | +1 | 2026-11-26 | Ludovic Tourniquet | Textures the card had no memory for are made again later (#256) | 4f, 111+, 7- |
| avatarmanz | 297 | +1 | 2026-11-26 | GUILHERME THEILACKER | gpu: exclude reserved and resting texture pieces from reusable memory | 1f, 76+, 9- |
| avatarmanz | 303 | +1 | 2026-11-26 | Joni Silva-Bungum | Pipelines: a wait budget per pipeline over all frames; a panic while making one is a refusal (#73) | 2f, 106+, 3- |
| avatarmanz | 324 | +1 | 2026-11-26 | illuminatedfellow | title_memory_remapped hands the guards to open() by shared reference | 1f, 1+, 1- |
| avatarmanz | 327 | +1 | 2026-11-26 | finegorko | Texture pool: sweep empty 64 MiB blocks on budget tick without residency | 1f, 43+, 1- |
| avatarmanz | 328 | +1 | 2026-11-26 | frosella | Watch: what was put in beside a guard goes with the memory (part of #321) | 1f, 55+, 2- |
| avatarmanz | 342 | +1 | 2026-11-26 | frosella | Tests: one submission at a time across the suite, not per module (no_write_is_lost_with_port_7 failed beside refreshed_ranges_hold_title_memory) | 2f, 14+, 3- |
| avatarmanz | 347 | +4 | 2026-11-27 | ending3729 | watch: let open() invalidate aliased views before clearing BESIDE in title_memory_freed (#321) | 3f, 289+, 19- |
| avatarmanz | 349 | +22 | 2026-11-26 | michael04flynn-sketch | Lower VRAM use: smaller texture room, floor, card caps, bake cap, idle blocks | 28f, 6854+, 884- |
| avatarmanz | 364 | +1 | 2026-11-26 | Robin Snyders | Memory: track private BVH arena writes | 4f, 128+, 20- |
| avatarmanz | 391 | +1 | 2026-11-26 | tightfall | Windows in mapped card memory: how full the card may be (VICTORY_WINDOWS_BAR_PCT) | 1f, 18+, 2- |
| avatarmanz | 408 | +2 | 2026-11-27 | Jesper-Andersson | Diagnostics: fingerprint port 1's memory the card reads, and count changes while its flight runs (#379) | 3f, 318+ |
| avatarmanz | 421 | +2 | 2026-11-27 | Matt1x | scripts/play.ps1: add -Console and -LowMemory presets (no change to default) | 1f, 12+, 1- |
| avatarmanz | 432 | +1 | 2026-11-27 | feanorsun | Identify residency and mapping waits by allocation kind | 4f, 184+, 42- |
| avatarmanz | 433 | +2 | 2026-11-27 | SharpMan | A 32 GB PC with a 12 GB card: shared buffers used again, play.ps1 -Low | 4f, 197+, 7- |
| avatarmanz | 436 | +1 | 2026-11-27 | victory-local | gpu: fills of upload memory behind a copy at its place take its bytes (VICTORY_FILL_FORWARD=1, off by default) | 2f, 204+ |
| avatarmanz | 466 | +2 | 2026-11-27 | illuminatedfellow | XAsync pool: idle workers end, bursts stop at a cap, delayed callbacks share one timer thread (rest of #228) | 1f, 688+, 56- |
| avatarmanz | 468 | +1 | 2026-11-27 | Mauro Alvarez | fix(victory): count mapped tile bytes for levels-on-demand VRAM accounting and eviction | 1f, 76+, 11- |
| avatarmanz | 473 | +1 | 2026-11-27 | simbaui4life | GPU tests: a memory bench that drives the layer through the title's interface (membench) | 5f, 840+, 4- |
| avatarmanz | 476 | +2 | 2026-11-27 | simbaui4life | GPU: under memory pressure the sweep lets idle scratch chunks and pooled lists go | 5f, 922+, 14- |
| belobug | 223 | +2 | 2026-11-27 | CK | GPU: align default texture room_percent with soft eviction start and count skipped sweeps | 3f, 1328+, 150- |
| belobug | 247 | +3 | 2026-11-26 | nil0ft | What the system says of a placeholder apart from what is taken for one; a commit into a reservation of the ordinary kind is found, told or not (test) | 5f, 411+, 57- |
| belobug | 270 | +11 | 2026-11-26 | Adika713 | gpu: report scratch pool and prelude attribution | 9f, 646+, 68- |
| belobug | 287 | +1 | 2026-11-26 | Ludovic Tourniquet | Textures the card had no memory for are made again later (avatarmanz/VIctory-7900XTX#256) | 4f, 111+, 7- |
| belobug | 306 | +2 | 2026-11-26 | KelvinSilvaDev | README, play.ps1: the list pool was needed on the RX 6600M, not the only cause | 2f, 43+, 1- |
| belobug | 319 | +1 | 2026-11-26 | mynzjerko | gpu: lazily attach host command lists on reset and trim idle list/send pools under memory pressure | 4f, 292+, 52- |
| belobug | 335 | +1 | 2026-11-26 | Galaxia |  victory-gpu: Lazy host list reset allocator retirement and bounded/trimmed pools | 7f, 135+, 42- |
| belobug | 372 | +1 | 2026-11-26 | Esteban Viera | Lists: idle host lists none took are let go after a while (VICTORY_LIST_IDLE_TRIM_S, off by default) | 1f, 126+, 11- |
| belobug | 373 | +1 | 2026-11-26 | Esteban Viera | Upload memory: switches for the spare scratch chunks and send buffers kept (VICTORY_SCRATCH_SPARE_MB, VICTORY_SEND_SPARE_MB; unset as before) | 2f, 82+, 6- |
| belobug | 374 | +1 | 2026-11-26 | Esteban Viera | Memory switches: idle times for staging and windows, and the most a read buffer keeps (VICTORY_STAGING_IDLE_MS, VICTORY_WINDOW_IDLE_MS, VICTORY_READ_KEEP_MB;... | 2f, 89+, 3- |
| belobug | 382 | +1 | 2026-11-26 | frosella | Tests: one submission at a time across the suite, not per module (no_write_is_lost_with_port_7 failed beside refreshed_ranges_hold_title_memory) | 2f, 14+, 3- |
| belobug | 386 | +1 | 2026-11-26 | CauaHenriqueM | Reclaim idle upload memory under host pressure | 3f, 50+, 51- |
| belobug | 394 | +1 | 2026-11-26 | JFIREonFIRE | Memory switches for 32 GB PCs, all off by default | 4f, 165+, 18- |
| belobug | 404 | +1 | 2026-11-26 | Esteban Viera | Texture store: switches for the most its queue and memory hold (VICTORY_TEXTURE_STORE_QUEUE_MB, VICTORY_TEXTURE_STORE_KEPT_MB; unset as before) | 1f, 75+, 8- |
| belobug | 407 | +1 | 2026-11-26 | Esteban Viera | XMem: say how much of the commit limit the physical page pool needs, and how much it has committed | 1f, 82+, 2- |
| belobug | 413 | +1 | 2026-11-26 | Esteban Viera | Title memory reads zero only the bytes no run covers, not the whole buffer first | 1f, 30+, 1- |
| belobug | 427 | +1 | 2026-11-27 | VIREX | Texture store: serialize resident cache admission and byte accounting | 1f, 76+, 14- |
| belobug | 444 | +1 | 2026-11-26 | Wesney | shadow: 12 GB cards keep title buffers of 1 MiB and more on the card (1024 MiB) | 1f, 20+, 7- |
| belobug | 451 | +1 | 2026-11-26 | BE29ZZ | GPU: pool and recycle shadow::exact() buffers with GPU quarantine (#346) | 2f, 642+, 50- |
| belobug | 454 | +1 | 2026-11-26 | mat | fix(gpu): close upload-ahead races and defer new pool flips | 2f, 187+, 47- |
| belobug | 477 | +7 | 2026-11-27 | icecreammule277-dot | VICTORY_WC_NO_BACK: only copies in the card's memory known to be watched keep shaders' writes | 8f, 939+, 2- |
| belobug | 478 | +1 | 2026-11-26 | Christian Thackston | GPU: the write guard makes only view memory read-only, and leaves other memory that lies in a guarded range | 1f, 281+, 16- |
| belobug | 480 | +1 | 2026-11-27 | Blair | perf(gpu,loader): adaptive RAM/VRAM budgets, upload pooling, and faster submit prep | 10f, 580+, 103- |
| belobug | 503 | +1 | 2026-11-27 | 0xkn0wh3r3 | xmem: large graphics blocks get write-watched memory of their own | 1f, 67+, 1- |
| belobug | 507 | +3 | 2026-11-27 | 0xkn0wh3r3 | Shaders: the decode table has room for a short program at once | 1f, 138+ |
| belobug | 512 | +2 | 2026-11-27 | Surendher R | Reject overflowing texture budget settings | 2f, 152+, 26- |
| belobug | 537 | +1 | 2026-11-27 | hajduzsolt | perf(gpu): bound idle thin recording buffers by bytes | 1f, 67+, 9- |
| belobug | 550 | +2 | 2026-11-27 | adrianmjim | Replay test: its committed resources are made as the host makes them | 2f, 46+, 4- |
| belobug | 569 | +1 | 2026-11-27 | BlueDragonReal | inplace, port: verify host heap coherency before enabling in-place memory | 2f, 206+ |
| belobug | 611 | +1 | 2026-11-27 | tmart06 | NVIDIA 8 GB: faster view copies, mouth and skin fixes, upstream ports | 29f, 3059+, 192- |
| belobug | 614 | +1 | 2026-11-27 | Mauro Alvarez | fix(victory): count mapped tile bytes for levels-on-demand VRAM accounting and eviction | 1f, 76+, 11- |
| belobug | 620 | +2 | 2026-11-27 | icdmkg2 | -Rdna2: keep 256 idle host lists (ceiling 1,600): busy scenes about 9 to about 18 fps | 5f, 176+, 15- |
| belobug | 625 | +3 | 2026-11-27 | Claude (XboxCompat) | Texture store: bound the kept levels by free commit, not free RAM | 1f, 343+, 16- |
| belobug | 626 | +1 | 2026-11-27 | Esteban Viera | Lists: idle host lists go while an aperture segment of the card's memory is near full (VICTORY_LIST_TIGHT, off by default) | 3f, 139+ |
| belobug | 631 | +1 | 2026-11-27 | Muhammad Salman Barkat | victory-gpu: release placed heaps in test before dropping backing memory | 1f, 5+ |
| belobug | 661 | +1 | 2026-11-27 | hajduzsolt | fix(gpu): preserve indirect budget after a refused record | 2f, 103+, 62- |

## crash (47)

| Fork | PR | +N | Data | Autor | Assunto | Tamanho |
|---|---|---|---|---|---|---|
| avatarmanz | 68 | +2 | 2026-11-26 | zocram4cc | GPU: VICTORY_GUARD_RUNS off by default | 3f, 585+, 49- |
| avatarmanz | 98 | +3 | 2026-11-26 | Joly0 | Streaming copies off by default (VICTORY_STREAM_COPY=1, VICTORY_STREAM_REFRESH=1 turn them on) | 3f, 306+, 7- |
| avatarmanz | 100 | +1 | 2026-11-26 | ZHANG DAWEI | Keep the window small by default | 1f, 23+ |
| avatarmanz | 125 | +1 | 2026-11-26 | ESAT | GPU: cap cumulative wait per pipeline across frames and guard worker panics (#73) | 1f, 111+, 23- |
| avatarmanz | 148 | +1 | 2026-11-26 | gomeaw | Check overlapping copy-queue readback by default | 2f, 10+, 9- |
| avatarmanz | 153 | +1 | 2026-11-26 | mavis140 | Input: the mouse as the stand-in pad's right stick and triggers, with a PC key layout (VICTORY_MOUSE=1, off by default) | 3f, 374+, 17- |
| avatarmanz | 167 | +2 | 2026-11-26 | Ammar Zubair | GPU: lock all pipeline library calls on AMD by default and pin workers in Safe mode | 3f, 31+, 5- |
| avatarmanz | 170 | +1 | 2026-11-26 | Amine El Mahouti | Runs leave out the pipelines `victory warm` found to crash the driver (#60) | 2f, 62+ |
| avatarmanz | 179 | +1 | 2026-11-26 | Ammar Zubair | GPU: RDNA4 hosts leave the reuse clean-up pass out by default (amdxc64.dll fault at startup) | 2f, 59+, 14- |
| avatarmanz | 185 | +1 | 2026-11-26 | Willian Massao | victory-gpu: guard against AMD driver 0xc0000005 and default to Series S profile | 10f, 108+, 9- |
| avatarmanz | 229 | +12 | 2026-11-26 | Claude | XMem: XMemMapPhysicalPages refuses a page count whose range wraps the address space | 12f, 279+, 48- |
| avatarmanz | 247 | +1 | 2026-11-26 | ending3729 | xmem: check n * PAGE and base + len overflow in XMemMapPhysicalPages (#224) | 1f, 21+, 2- |
| avatarmanz | 259 | +1 | 2026-11-26 | sharan104 | Loader: the illegal-instruction emulation reads no byte past the faulting page | 1f, 72+, 27- |
| avatarmanz | 278 | +1 | 2026-11-26 | sharan104 | Shaders: a vertex input whose channels run past v255 is refused, not wrapped | 1f, 42+, 1- |
| avatarmanz | 291 | +1 | 2026-11-26 | spook40 | HLE net: allow private LAN subnets when VICTORY_NET_LAN=1 (off by default) | 2f, 69+, 9- |
| avatarmanz | 306 | +2 | 2026-11-26 | zocram4cc | host: VICTORY_REFRESH_ONCE=1 keeps what a flush brought up to date until a write of ours there (off by default) | 4f, 596+, 3- |
| avatarmanz | 310 | +1 | 2026-11-26 | dxseba | Catch the AMD compiler crashing on RX 9070 XT instead of dying | 1f, 300+, 41- |
| avatarmanz | 315 | +1 | 2026-11-26 | compaccount1-coder | Tests: what_the_title_puts_in_beside_a_guard_is_told fails after 30 s of Cannot instead of hanging the suite | 1f, 20+, 6- |
| avatarmanz | 357 | +1 | 2026-11-26 | DTsordas | RDNA 4: a raw view's size asked through a handle of its own (amdxc64.dll+0x861b9f) | 6f, 99+, 4- |
| avatarmanz | 398 | +1 | 2026-11-27 | motioncsgo | cores: VICTORY_CCD places our threads on symmetric multi-CCD CPUs (far: off the title's cache; near: critical beside it, list translators away); off by defau... | 2f, 252+, 12- |
| avatarmanz | 410 | +3 | 2026-11-27 | Yoshi-233 | Invalidate shader translations after the operandless VOP1 decode change | 3f, 33+, 3- |
| avatarmanz | 414 | +1 | 2026-11-26 | Jake | Stand-in for missed reflection rays: the sky probe's light bounded by the light around (VICTORY_AMBIENT_REFLECT=<multiple>, off by default) | 2f, 85+, 3- |
| avatarmanz | 430 | +1 | 2026-11-26 | Jake | warm-bad.txt: a crash holds for the translation and driver it happened under; under another the pipeline is tried again | 3f, 69+, 14- |
| avatarmanz | 431 | +3 | 2026-11-27 | victory-local | Shaders: TRANSLATOR_VERSION 2 (v_nop/v_pipeflush/v_clrexcp no longer take a literal: translations change) | 4f, 22+, 7- |
| avatarmanz | 438 | +1 | 2026-11-27 | hal-9000 | Renderer port 1 ordering: a run of in-place indirect executions with nothing but state between them clamped in one pass (VICTORY_PORT_CONSTANTS_ORDER_BATCH=1... | 2f, 379+, 16- |
| avatarmanz | 444 | +1 | 2026-11-27 | borntofrag | FSR profiles: the output size VICTORY_OUTPUT names (3840x2160 without it, as before), a preset native, and VICTORY_FSR_VERSION for another upscaler than 4.1.... | 5f, 111+, 23- |
| avatarmanz | 447 | +1 | 2026-11-27 | Jesper-Andersson | xmem: physical pages can be kept in our working set (VICTORY_KEEP_PAGES=1, off by default) | 1f, 186+, 5- |
| avatarmanz | 452 | +1 | 2026-11-27 | Jesper-Andersson | gpu: long frames one by one (VICTORY_LONG_FRAMES=<ms>, off by default) | 4f, 357+, 1- |
| belobug | 66 | +1 | 2026-11-26 | romainhedouin | The store's failed-result slots share one function, the stack dump reuses the crash handler's aligned context, and the unused XMA channels() is gone (one def... | 3f, 18+, 48- |
| belobug | 70 | +1 | 2026-11-26 | romainhedouin | The shader lowering no longer carries the half-conversion arms valu_op never reaches (valu16 takes both names first), no-op bindings or the unused parameter ... | 1f, 4+, 26- |
| belobug | 248 | +4 | 2026-11-26 | nil0ft | play.sh: the caller's paths are made whole before the folder changes (a relative executable was looked for in the repository) | 7f, 592+, 50- |
| belobug | 371 | +1 | 2026-11-26 | Esteban Viera | Pipeline library: a pipeline made during a save is handed out at once and stored after it (VICTORY_LIBRARY_STORE_LATER=1, off by default); VICTORY_LIBRARY=0 ... | 1f, 181+, 9- |
| belobug | 378 | +1 | 2026-11-27 | Oğuz Akın | A crash through a bad function pointer keeps its caller in the checked stack walk | 1f, 35+, 15- |
| belobug | 379 | +1 | 2026-11-27 | Ahmet Sina Arslan | Series S: refuse VICTORY_OUTPUT other than 1920x1080 before the run | 3f, 59+, 1- |
| belobug | 391 | +1 | 2026-11-27 | motioncsgo | cores: VICTORY_CCD places our threads on symmetric multi-CCD CPUs (far: off the title's cache; near: critical beside it, list translators away); off by defau... | 2f, 252+, 12- |
| belobug | 396 | +1 | 2026-11-27 | iliyabeacon | GPU: keep rechecking heap textures known to change in place | 2f, 112+, 48- |
| belobug | 418 | +1 | 2026-11-27 | VIREX | Tests: identify native compute PSO crashes before HRESULT handling | 1f, 21+, 1- |
| belobug | 422 | +1 | 2026-11-27 | Gooshy | Shaders: a buffer's size query has a handle of its own (AMD's compiler crashes on RDNA4) | 2f, 36+, 4- |
| belobug | 475 | +1 | 2026-11-27 | booomxd | Fuzz the parsers inside cargo test; a damaged shader operand no longer panics | 11f, 747+, 1- |
| belobug | 496 | +1 | 2026-11-27 | Ingenioeren | A panic while a pipeline is made refuses it, the worker goes on | 1f, 35+, 5- |
| belobug | 530 | +2 | 2026-11-27 | hajduzsolt | fix(pr-530): track lifetime totals for descriptor tail changes | 4f, 205+, 57- |
| belobug | 576 | +1 | 2026-11-27 | lgtlgt0015-code | fix(config): ignore empty environment variables for default paths | 1f, 37+, 4- |
| belobug | 578 | +6 | 2026-11-27 | pr0vId3nce | Shaders: translator version 3 (the 16-bit halves change translations) | 19f, 1282+, 41- |
| belobug | 586 | +2 | 2026-11-27 | Gustavo Kissel | Loader: test the nested fault; locate an address below its module bare | 1f, 94+, 1- |
| belobug | 616 | +1 | 2026-11-27 | Cxyder | Stop WAV capture before the RIFF size overflows | 2f, 62+, 8- |
| belobug | 618 | +2 | 2026-11-27 | Muhammad Salman Barkat | victory-shader: guard LDS byte-offset addition against u32 wrap | 2f, 177+, 22- |
| belobug | 652 | +1 | 2026-11-27 | Mohamed Mahmoud | policy: scan staged file type changes | 1f, 2+, 1- |

## visual (42)

| Fork | PR | +N | Data | Autor | Assunto | Tamanho |
|---|---|---|---|---|---|---|
| avatarmanz | 42 | +3 | 2026-11-26 | gomeaw | Keep render and depth descriptor scratch private to each recording thread | 5f, 242+, 94- |
| avatarmanz | 107 | +1 | 2026-11-25 | Diogo Sousa | Read placed R9G9B9E5 views from the R32_UINT texture itself | 5f, 552+, 2- |
| avatarmanz | 134 | +4 | 2026-11-26 | YOGESH9139 | ambient: VICTORY_AMBIENT_FLOOR, the least fill light; -Light sets 1.0 | 7f, 477+, 6- |
| avatarmanz | 150 | +1 | 2026-11-26 | gomeaw | Keep texture readback destinations pending until their flight lands | 2f, 65+, 12- |
| avatarmanz | 169 | +2 | 2026-11-26 | Amine El Mahouti | Depth bounds test: depth test on and always passing, so WARP applies the bounds | 2f, 7+, 4- |
| avatarmanz | 195 | +1 | 2026-11-26 | stritphatographir | GPU: skip radiance estimates for constant ambient light | 1f, 35+, 9- |
| avatarmanz | 197 | +5 | 2026-11-26 | IANSYT | Merge main (renderer ports 6 and 7, pop-in fixes) into barriers | 26f, 7276+, 14- |
| avatarmanz | 199 | +1 | 2026-11-26 | feanorsun | Keep texture recheck deadlines after card space recovers | 1f, 39+, 3- |
| avatarmanz | 219 | +1 | 2026-11-26 | feanorsun | Document the reported RTX 3070 black-scene workaround | 1f, 14+ |
| avatarmanz | 283 | +4 | 2026-11-26 | sharan104 | VICTORY_TEXTURE_STORE keeps no store inside a source tree | 8f, 58+, 4- |
| avatarmanz | 288 | +1 | 2026-11-26 | sharan104 | Texture store: at most 8 textures wait for its thread | 1f, 51+, 4- |
| avatarmanz | 313 | +1 | 2026-11-26 | Serph91P | Replay: --flow-draws names each draw's blending, depth and stencil, rasterizer state and sample mask | 1f, 96+ |
| avatarmanz | 314 | +1 | 2026-11-26 | Serph91P | Light stand-in holds the traced reflections to the light around (VICTORY_AMBIENT_REFLECT, unset = 1, 0 = the title's own): eyes, glasses and window panes no ... | 7f, 410+, 11- |
| avatarmanz | 335 | +3 | 2026-11-27 | brainbudt | Merge pull request #1 from UwUCammie/perf/write-texture-blocks | 1f, 353+, 61- |
| avatarmanz | 338 | +1 | 2026-11-26 | Gustaw MATUSZEWSKI | wine/vkd3d compatibility for the built-in shaders: the ladder that lights the world on linux | 13f, 481+, 43- |
| avatarmanz | 353 | +1 | 2026-11-26 | Serph91P | A pixel program the console tests depth before (DB_SHADER_CONTROL.DEPTH_BEFORE_SHADER) is declared [earlydepthstencil]: the glass pre-pass no longer marks th... | 4f, 24+, 2- |
| avatarmanz | 380 | +19 | 2026-11-26 | Giovanni | docs: the Wine black world with PORT_CONSTANTS confirmed, and its cause | 19f, 1027+, 61- |
| avatarmanz | 383 | +1 | 2026-11-27 | Muhammad Salman Barkat | victory-gpu: record texture copy-back ranges as card-steps writers | 1f, 43+ |
| avatarmanz | 390 | +1 | 2026-11-27 | Ahmet Dedeler | GPU: keep textures the title rewrites in place in step (TV and phone video) | 3f, 160+, 14- |
| avatarmanz | 412 | +1 | 2026-11-27 | Jesper-Andersson | Formats/BCPack: BC7 channel rotation only in modes 4 and 5 (port of Marvisak/VIctory#3111) | 1f, 107+, 2- |
| avatarmanz | 417 | +1 | 2026-11-27 | feanorsun | Show a directory path for the texture store setting | 1f, 1+, 1- |
| avatarmanz | 419 | +2 | 2026-11-27 | feanorsun | Require a completed staging conversion before uploading a texture | 3f, 492+, 153- |
| avatarmanz | 435 | +1 | 2026-11-27 | victory-local | shader: early depth for pixel programs the console tests before they run | 4f, 102+, 1- |
| avatarmanz | 449 | +2 | 2026-11-27 | Mekamb_ | Character skin baked at the title's loading rate (VICTORY_LOAD_FPS) | 9f, 280+, 4- |
| avatarmanz | 475 | +2 | 2026-11-27 | Srajner Ferenc | Linux under Wine: written pages asked of the kernel directly (PAGEMAP_SCAN), fewer Wine askings | 8f, 508+, 8- |
| belobug | 32 | +1 | 2026-11-26 | romainhedouin | Check a texture for writes without building lists | 2f, 62+, 13- |
| belobug | 235 | +1 | 2026-11-27 | loyodea | Shaders: validate LOD queries across five texture shapes | 1f, 76+, 1- |
| belobug | 393 | +1 | 2026-11-26 | karthik765 | Formats: reuse row runs when copying tiled texture mips | 2f, 206+, 13- |
| belobug | 406 | +1 | 2026-11-26 | Esteban Viera | Diagnostics: count texture staging buffers detiled while an upload from them is in the air | 2f, 52+, 3- |
| belobug | 409 | +1 | 2026-11-26 | Esteban Viera | GPU: placed texture sizes leave out the filler words; the twin count is diagnostics-only and capped | 2f, 97+, 37- |
| belobug | 414 | +1 | 2026-11-26 | Esteban Viera | Draws look at the early texture pass's frame before swapping it | 1f, 4+, 1- |
| belobug | 421 | +4 | 2026-11-27 | Tymon3310 | Wine HLSL: no GetDimensions on writable textures, no Load4 on a writable byte buffer | 18f, 620+, 55- |
| belobug | 452 | +2 | 2026-11-26 | Enjoythis2026 | Support writable placed textures and integrate Radeon renderer fixes | 15f, 995+, 189- |
| belobug | 453 | +2 | 2026-11-26 | Enjoythis2026 | Support writable placed textures and integrate Radeon renderer fixes | 15f, 995+, 189- |
| belobug | 470 | +2 | 2026-11-27 | remembering7896 | gpu: a failed texture detile is retried instead of remembered as a cache hit | 4f, 422+, 145- |
| belobug | 539 | +1 | 2026-11-27 | jptorres96 | Tests that stand a submission's asking take one shared lock (#534) | 2f, 14+, 3- |
| belobug | 548 | +1 | 2026-11-27 | hajduzsolt | perf(gpu): select only the indexed-texture batch due this pass | 1f, 48+, 18- |
| belobug | 551 | +2 | 2026-11-27 | adrianmjim | Replay: a report without a run's picture reads the card once for it | 3f, 94+, 38- |
| belobug | 555 | +2 | 2026-11-27 | hajduzsolt | fix(gpu): publish texture-cache blobs through private staging files | 4f, 112+, 20- |
| belobug | 566 | +1 | 2026-11-27 | Ion | bcpack: decode a payload symbol without branching on bucket 0 | 1f, 46+, 22- |
| belobug | 609 | +1 | 2026-11-27 | lgtlgt0015-code | perf(replay): queue each texture once for submission-end decay | 1f, 33+, 3- |
| belobug | 637 | +9 | 2026-11-27 | moreweb | chore(victory-gpu): remove dead_code warnings in watch::Notes and Shadow::note_landings | 24f, 1506+, 535- |

## perf (20)

| Fork | PR | +N | Data | Autor | Assunto | Tamanho |
|---|---|---|---|---|---|---|
| avatarmanz | 141 | +1 | 2026-11-26 | lars.schwarzhofner | release: thin LTO and one codegen unit for the compute-bound translator | 1f, 6+ |
| avatarmanz | 242 | +1 | 2026-11-26 | feanorsun | Close profiler thread handles when report writing fails | 1f, 67+, 4- |
| avatarmanz | 246 | +1 | 2026-11-26 | feanorsun | Bound per-thread shader census records and drain them when output is unavailable | 2f, 156+, 16- |
| avatarmanz | 272 | +1 | 2026-11-26 | Ammar Zubair | Frame meter: per-frame times every 5 s (median, p95, p99, longest, over 50/100 ms) | 1f, 42+ |
| avatarmanz | 304 | +3 | 2026-11-26 | zocram4cc | Merge pull request #2 from UwUCammie/perf/lazy-map-ranges | 8f, 432+, 23- |
| avatarmanz | 334 | +1 | 2026-11-26 | brainbudt | perf(shader): speed up DXBC container hashing | 1f, 259+, 52- |
| avatarmanz | 379 | +1 | 2026-11-26 | Jesper-Andersson | play.ps1: VICTORY_SUBMIT_FRAMES=2, the title records the next frame while ours sends this one | 1f, 2+ |
| avatarmanz | 386 | +1 | 2026-11-26 | LofisMusk | Linux under Wine: pipeline workers' stack, thread names in the log, a scripted pad; docs/linux-wine.md | 4f, 74+ |
| belobug | 23 | +1 | 2026-11-26 | romainhedouin | The XMA decoder locks only the voices that are enabled and sleeps until woken while none is, instead of locking every context's voice every 2 ms | 1f, 30+, 9- |
| belobug | 88 | +1 | 2026-11-26 | romainhedouin | Descriptor loads look up the instructions reading a value in a list built once per shader, and the descriptors' loaded sources are listed once, instead of sc... | 1f, 120+, 47- |
| belobug | 320 | +1 | 2026-11-26 | Spetrius | Frame rate: a VICTORY_TITLE_FPS that cannot be used is said so (#281) | 2f, 19+, 1- |
| belobug | 426 | +1 | 2026-11-27 | finegorko | Audio: raise XMA decoder thread priority to prevent CPU-load crackle | 1f, 11+ |
| belobug | 442 | +1 | 2026-11-27 | TinkerBell-90 | Shaders: console threads of 2-D and 3-D groups come from the wave counter | 2f, 111+, 11- |
| belobug | 464 | +33 | 2026-11-27 | michael04flynn-sketch | Merge pull request #9 from michael04flynn-sketch/intel-cpu-balance | 21f, 1161+, 45- |
| belobug | 495 | +1 | 2026-11-27 | 0xkn0wh3r3 | Audio: XMA decoding keeps up while frames are slow (MMCSS thread, the mixer never waits for a decode) | 1f, 237+, 79- |
| belobug | 497 | +1 | 2026-11-27 | 0xkn0wh3r3 | Audio: XMA decoding keeps up while frames are slow (MMCSS thread, the mixer never waits for a decode) | 1f, 237+, 79- |
| belobug | 508 | +1 | 2026-11-27 | Surendher R | Speed up XMA frames contained in one packet | 1f, 73+, 9- |
| belobug | 560 | +1 | 2026-11-27 | hajduzsolt | perf(gpu): reuse matching copy-queue upload buffers | 1f, 40+, 1- |
| belobug | 602 | +1 | 2026-11-27 | lgtlgt0015-code | fix(profile): close sampled thread handles when writing fails | 1f, 44+, 4- |
| belobug | 615 | +1 | 2026-11-27 | lgtlgt0015-code | Speed up XMA variable-length code decoding | 1f, 228+, 4- |

## rt (7)

| Fork | PR | +N | Data | Autor | Assunto | Tamanho |
|---|---|---|---|---|---|---|
| avatarmanz | 28 | +1 | 2026-11-25 | SAZLEIB | ambient: add VICTORY_AMBIENT_MIN floor for dark interiors without ray tracing | 3f, 81+, 13- |
| avatarmanz | 87 | +1 | 2026-11-25 | swarm | Use only spatial coordinates for array texture LOD queries | 2f, 102+, 3- |
| avatarmanz | 317 | +1 | 2026-11-27 | Kyhan | feat(rt): AMD hardware BVH ray-node intersection via IntersectBvhNode (VICTORY_HW_BVH=1) | 11f, 868+, 32- |
| avatarmanz | 348 | +1 | 2026-11-26 | yefan911 | PE: reject unterminated TLS callback arrays | 1f, 96+, 2- |
| belobug | 397 | +1 | 2026-11-27 | zhu1025960209-web | RT: add opt-in AMD RDNA 2+ hardware BVH4 intersection (VICTORY_HW_BVH=1) | 11f, 1121+, 17- |
| belobug | 469 | +4 | 2026-11-27 | Fran-co-F | victory-gpu/hle: port VICTORY_BVH_SIZES_BOUND compacted-size bound fix | 17f, 5850+, 2- |
| belobug | 540 | +1 | 2026-11-27 | hajduzsolt | fix(gpu): keep ambient fallback from preparing BVH pipelines (#385) | 2f, 55+, 7- |

## tooling (93)

| Fork | PR | +N | Data | Autor | Assunto | Tamanho |
|---|---|---|---|---|---|---|
| avatarmanz | 2 | +1 | 2026-11-25 | Heperkoo | Revise README for project clarity and updates | 1f, 63+, 97- |
| avatarmanz | 93 | +1 | 2026-11-26 | Luis Filipe | RTX 4070: a start script with a 1080p display mode and the log in a file; counters of the dynamic descriptor slots | 5f, 214+, 5- |
| avatarmanz | 97 | +3 | 2026-11-26 | ZHANG DAWEI | Merge pull request #1 from UwUCammie/fix/bounded-placed-view-diagnostics | 5f, 219+, 25- |
| avatarmanz | 114 | +3 | 2026-11-25 | secure-silicon | Merge branch 'avatarmanz:main' into faces-and-replay-bytes | 7f, 129+, 7- |
| avatarmanz | 129 | +15 | 2026-11-26 | Beqren | Docs: the six pipelines are fixed in this tree; VICTORY_PIPELINE_WAIT_MS=0 is for builds without the fix | 19f, 1659+, 59- |
| avatarmanz | 155 | +2 | 2026-11-26 | Shivam Patsariya | Document RTX 3060 hybrid test configuration and observed progress | 2f, 90+, 9- |
| avatarmanz | 157 | +1 | 2026-11-26 | Mustafaiq1998x | test(gpu): validate descriptor copies through shader execution | 1f, 74+, 7- |
| avatarmanz | 160 | +1 | 2026-11-26 | Shivam Patsariya | Document RTX 3060 hybrid test configuration and observed progress | 1f, 39+, 8- |
| avatarmanz | 161 | +3 | 2026-11-26 | Shivam Patsariya | Merge remote-tracking branch 'origin/main' into upstream-sync-test | 2f, 90+, 9- |
| avatarmanz | 166 | +9 | 2026-11-27 | Beqren | Docs: the compute wait holds a frame at most half a second and keeps a worker for the pipeline waited for; what was measured with it | 6f, 612+, 19- |
| avatarmanz | 173 | +3 | 2026-11-26 | Claude | Loader test: the transmutes written as #169 writes them, so that the two merge in either order | 6f, 269+, 191- |
| avatarmanz | 176 | +1 | 2026-11-26 | Cursor Agent | Make -Safe use relay stage 1 and no card steps, and warn when DRED lacks diagnostics (#25) | 2f, 53+, 3- |
| avatarmanz | 184 | +4 | 2026-11-26 | Claude | Loader test: the transmutes written as #169 writes them, so that the two merge in either order | 4f, 476+, 29- |
| avatarmanz | 191 | +1 | 2026-11-26 | feanorsun | Test XMem mappings across caller-split placeholders | 1f, 73+ |
| avatarmanz | 192 | +3 | 2026-11-26 | Claude | Loader test: the transmutes written as #169 writes them, so that the two merge in either order | 2f, 47+, 9- |
| avatarmanz | 193 | +3 | 2026-11-26 | Claude | Loader test: the transmutes written as #169 writes them, so that the two merge in either order | 4f, 43+, 8- |
| avatarmanz | 196 | +1 | 2026-11-26 | stritphatographir | GPU: log timing counters for occluded presents | 1f, 14+ |
| avatarmanz | 203 | +3 | 2026-11-26 | YeokiNoewChi | Upscale hook: clippy (is_multiple_of; Upscale::to_words takes self) | 12f, 1053+, 1- |
| avatarmanz | 237 | +5 | 2026-11-26 | Henrique Bueno | Descriptors: Taken::get is read by diagnostics builds only | 5f, 216+, 29- |
| avatarmanz | 249 | +1 | 2026-11-26 | AzusaMyo | Add a reproducible renderer benchmark preset | 4f, 151+, 19- |
| avatarmanz | 275 | +1 | 2026-11-26 | sharan104 | Replay: a capture whose submissions name lists it does not hold is refused when read | 1f, 42+ |
| avatarmanz | 290 | +1 | 2026-11-26 | vaibhavvahbiav | Link CONTRIBUTING.md in main README | 1f, 10+ |
| avatarmanz | 298 | +1 | 2026-11-26 | Ludovic Tourniquet | Test: a copied view is checked against what AMD descriptors are too | 1f, 26+, 3- |
| avatarmanz | 299 | +1 | 2026-11-26 | compaccount1-coder | Tests: views made beside the heap are compared as bytes only where copies are byte copies (RDNA 2) | 1f, 24+, 3- |
| avatarmanz | 305 | +2 | 2026-11-26 | zocram4cc | watch: test that fails with VICTORY_NOTE_WRITES=0 replaces the one that passed with it off | 7f, 143+, 5- |
| avatarmanz | 312 | +1 | 2026-11-26 | Serph91P | Replay: under Wine the recorder sends lists to vkd3d-proton with their own method tables | 2f, 55+, 1- |
| avatarmanz | 319 | +1 | 2026-11-26 | illuminatedfellow | Tidy-ups of #227: replay event, timeline after end, VICTORY_WATCH, validator status | 4f, 28+, 3- |
| avatarmanz | 326 | +1 | 2026-11-26 | Jesper-Andersson | victory warm: workers' warnings go to warm-log.txt instead of nowhere | 1f, 22+, 4- |
| avatarmanz | 331 | +1 | 2026-11-26 | EmiGITs | docs: how to run on Linux (Wine + vkd3d-proton) | 1f, 99+ |
| avatarmanz | 360 | +1 | 2026-11-26 | Jesper-Andersson | Diagnostics: an indirect draw's "prepare failed" names the exit that failed | 1f, 28+, 11- |
| avatarmanz | 361 | +1 | 2026-11-26 | frosella | Upcheck tests: their copies are on the card on every card (VICTORY_CARD_BUFFERS_MIN_MB=1), and the on-the-card ones say so when they are not | 1f, 30+, 14- |
| avatarmanz | 362 | +1 | 2026-11-26 | Kevin Lillemets | Fix the three clippy warnings that fail the diagnostics build | 2f, 2+, 2- |
| avatarmanz | 374 | +2 | 2026-11-26 | DTsordas | Replay: what the breadcrumbs say when the device is lost (--breadcrumbs) | 1f, 115+, 3- |
| avatarmanz | 377 | +4 | 2026-11-26 | Andrea Bugeja | docs: what was learned under Proton on an RX 9070 XT | 2f, 166+, 1- |
| avatarmanz | 385 | +2 | 2026-11-26 | Robin Snyders | Diagnostics: renderer port 2 trace watches a missed record's writers (VICTORY_PORT_DESCRIPTORS_TRACE=1) | 4f, 675+, 29- |
| avatarmanz | 396 | +1 | 2026-11-27 | Aruku448 | docs: building and running this fork on Linux (cross-compile script and notes) | 2f, 232+ |
| avatarmanz | 403 | +1 | 2026-11-27 | simbaui4life | Shader tests: differential fuzzing against an RDNA2 interpreter ("oracle") | 2f, 1848+ |
| avatarmanz | 409 | +1 | 2026-11-27 | NerYtheLonesomeHearthian | Clippy clean again, with and without --all-features (both of CI's clippy steps failed on main) | 3f, 4+, 3- |
| avatarmanz | 456 | +1 | 2026-11-27 | JoeY54 | fix(gpu): resolve five remaining Clippy diagnostics | 5f, 5+, 12- |
| avatarmanz | 457 | +2 | 2026-11-27 | delacor | Reuse completed host lists when materializing thin replays | 3f, 110+, 8- |
| avatarmanz | 478 | +1 | 2026-11-27 | AwkGrep256 | Docs: propose a native Graphics row for FSR 4K presets | 1f, 66+ |
| belobug | 58 | +1 | 2026-11-26 | romainhedouin | The message of an indirect execution whose pipeline is of another kind is built only in diagnostics builds, where it is read (other builds formatted a string... | 1f, 1+ |
| belobug | 225 | +2 | 2026-11-25 | ridgelinewashict-coder | Point README setup commands to the Belobug fork | 5f, 313+, 52- |
| belobug | 231 | +5 | 2026-11-27 | pokces | Merge the upstream Clippy fixes for the rx9070xt base | 3f, 167+, 2- |
| belobug | 234 | +2 | 2026-11-25 | romeawayfromhome-rgb | docs: note play.ps1 should not run as administrator | 5f, 313+, 50- |
| belobug | 261 | +3 | 2026-11-26 | Adika713 | monitor: parse diagnostics frame intervals and tighten world-entry heuristic | 5f, 588+, 50- |
| belobug | 272 | +2 | 2026-11-26 | Adika713 | gpu: log diagnostics frame intervals at present | 5f, 332+, 53- |
| belobug | 289 | +1 | 2026-11-26 | Ludovic Tourniquet | CI: run on pushes to a-publier and rx9070xt too (#278) | 1f, 1+, 1- |
| belobug | 305 | +1 | 2026-11-27 | loyodea | Tests: cover limited warm-up retries of quarantined pipelines | 1f, 15+, 6- |
| belobug | 312 | +1 | 2026-11-26 | mynzjerko | replay --retranslate: honor host wave/RDNA env vars and add CLI flags (#302) | 2f, 231+, 6- |
| belobug | 321 | +1 | 2026-11-26 | Spetrius | Profile: VICTORY_PROFILE windows that overlap are said so, and one that is over makes no file (#284) | 1f, 51+ |
| belobug | 322 | +1 | 2026-11-26 | Arboff | Clippy: annotate the two bare transmutes (#315) | 2f, 2+, 2- |
| belobug | 341 | +1 | 2026-11-26 | Oğuz Akın | Clippy passes on rx9070xt: a temporary lent as shared where it was lent as mutable, the staging buffer's byte count that diagnostics builds kept and never re... | 4f, 3+, 8- |
| belobug | 357 | +2 | 2026-11-26 | MazdakE | diagnostics: add timing metrics for submission overlaps and waiting runs | 3f, 174+, 5- |
| belobug | 359 | +1 | 2026-11-26 | IronMan | Tie HUD upload and display buffers to the GPU submission | 1f, 30+, 38- |
| belobug | 370 | +1 | 2026-11-26 | andreluistrento2006-afk | docs: add Brazilian Portuguese translation of the README (README.pt-BR.md) | 1f, 209+ |
| belobug | 381 | +1 | 2026-11-26 | frosella | Upcheck tests: their copies are on the card on every card (VICTORY_CARD_BUFFERS_MIN_MB=1), and the on-the-card ones say so when they are not | 1f, 30+, 14- |
| belobug | 398 | +1 | 2026-11-27 | hussainmussa | Run: a folder given as the executable is said so; README clones this repository (#395) | 3f, 9+, 2- |
| belobug | 424 | +2 | 2026-11-26 | BE29ZZ | tests(gpu): add D3D12 debug-layer test for place_copy buffer states (#350) | 5f, 837+, 27- |
| belobug | 432 | +1 | 2026-11-27 | loyodea | Add opt-in frame-rate samples for benchmarks | 2f, 115+, 21- |
| belobug | 446 | +1 | 2026-11-27 | MamaLeVrai | watch: keep the coming-and-going test view in a placeholder of its own | 1f, 39+, 3- |
| belobug | 450 | +2 | 2026-11-27 | lvndrpup | Tests: a block that loses its guard fails the put-beside test instead of spinning | 1f, 25+, 4- |
| belobug | 458 | +1 | 2026-11-27 | Jackster | docs: correct stale commands, clone URL and metadata | 7f, 10+, 9- |
| belobug | 462 | +2 | 2026-11-27 | MamaLeVrai | watch: tests that ask as a submission does take turns | 3f, 31+, 5- |
| belobug | 474 | +1 | 2026-11-27 | booomxd | ci: hold the Rust files a pull request adds to rustfmt.toml | 1f, 34+, 3- |
| belobug | 476 | +2 | 2026-11-27 | icecreammule277-dot | Diagnostics (VICTORY_WC_STATS): take the counters every second as the frame line does; card pieces are offsets in their copy | 4f, 206+, 1- |
| belobug | 491 | +1 | 2026-11-27 | 0xkn0wh3r3 | GPU: a debug overlay, Alt+Z, drawn into the presented frame | 4f, 2085+, 1- |
| belobug | 498 | +2 | 2026-11-27 | Surendher R | Test the PowerShell frame-meter summary with a fixture | 4f, 100+ |
| belobug | 504 | +2 | 2026-11-27 | 0xkn0wh3r3 | xmem test: an aligned block is checked non-null, and its whole payload used | 1f, 59+, 14- |
| belobug | 511 | +1 | 2026-11-27 | 0xkn0wh3r3 | GPU: read the host GPU's vendor and capabilities once (host profile) | 6f, 322+, 53- |
| belobug | 521 | +1 | 2026-11-27 | nufu88pa | docs: complete the replay CLI option reference | 1f, 7+, 1- |
| belobug | 526 | +1 | 2026-11-27 | nufu88pa | Enforce the asset policy for replay outputs | 3f, 55+, 6- |
| belobug | 528 | +1 | 2026-11-27 | rustnoob-dev | docs/replay.md: drop the --looks that does not exist, name five switches that do (#513) | 1f, 6+, 1- |
| belobug | 541 | +3 | 2026-11-27 | PikPak | Shaders: a test that a table's typed d16 view asks whether it is an integer one | 10f, 152+, 12- |
| belobug | 553 | +1 | 2026-11-27 | Ion | docs: fix repository clone instructions | 1f, 2+, 2- |
| belobug | 554 | +2 | 2026-11-27 | Muhammad Salman Barkat | victory-gpu: restore doc comment placement on fits | 1f, 136+, 8- |
| belobug | 561 | +1 | 2026-11-27 | diknow | docs: make Windows run examples copyable in PowerShell | 1f, 5+, 3- |
| belobug | 565 | +2 | 2026-11-27 | Lena Różalska | Test straddling global half loads through code constants | 4f, 252+, 3- |
| belobug | 568 | +3 | 2026-11-27 | Cristiano Giannini | Shaders: random programs through every stage of the translator (test) | 5f, 679+, 24- |
| belobug | 570 | +1 | 2026-11-27 | Cristiano Giannini | Build and test the portable crates on other systems again; a Linux CI job | 11f, 86+, 9- |
| belobug | 575 | +1 | 2026-11-27 | lgtlgt0015-code | fix(replay): validate pacing before loading a capture | 2f, 39+, 10- |
| belobug | 588 | +2 | 2026-11-27 | Gustavo Kissel | HLE: test that popup styles drop only the frame | 2f, 74+ |
| belobug | 595 | +1 | 2026-11-27 | AlperShal | docs: align usage and references with current behavior | 8f, 161+, 88- |
| belobug | 601 | +1 | 2026-11-27 | lgtlgt0015-code | fix(profile): cap the sampling sleep at the window deadline | 1f, 23+, 1- |
| belobug | 607 | +1 | 2026-11-27 | lgtlgt0015-code | fix(replay): parse watch ranges without ignoring extra fields | 1f, 32+, 16- |
| belobug | 610 | +1 | 2026-11-27 | lgtlgt0015-code | fix(replay): skip capture entries that do not have a frame file | 1f, 19+, 2- |
| belobug | 622 | +2 | 2026-11-27 | Claude (XboxCompat) | Pipelines: count speculative pipelines used later; test admission under concurrency and requested-first order | 2f, 139+, 10- |
| belobug | 624 | +1 | 2026-11-27 | DM | docs: record RTX 5070 laptop report | 1f, 1+ |
| belobug | 629 | +2 | 2026-11-27 | adrianmjim | Replay: an indirect dispatch on a recorded batch's records ends a batch of ours | 2f, 219+, 15- |
| belobug | 635 | +1 | 2026-11-27 | Cxyder | Check the replay option reference against its CLI declarations | 6f, 144+ |
| belobug | 644 | +1 | 2026-11-27 | IronMan | fix(replay): track writes from unbatched indirect compute | 1f, 103+ |
| belobug | 651 | +1 | 2026-11-27 | Enzo Souza Duarte | Replay: refuse a capture with no resource start state | 1f, 14+ |
| belobug | 653 | +4 | 2026-11-27 | DaniVilla01 | Update the torn pipeline catalog test for fallible key reads | 14f, 384+, 82- |

## outro (214)

| Fork | PR | +N | Data | Autor | Assunto | Tamanho |
|---|---|---|---|---|---|---|
| avatarmanz | 10 | +5 | 2026-11-26 | gomeaw | Key shader and pipeline caches by the dispatch split setting | 7f, 445+, 18- |
| avatarmanz | 47 | +1 | 2026-11-26 | gomeaw | Allocate dynamic descriptor tables from coalesced free ranges | 2f, 172+, 64- |
| avatarmanz | 48 | +1 | 2026-11-26 | gomeaw | Return detached descriptor tables when their GPU fence completes | 5f, 131+, 16- |
| avatarmanz | 53 | +21 | 2026-11-27 | AwkGrep256 | Merge current avatarmanz main and retain host frame generation | 25f, 2432+, 22- |
| avatarmanz | 55 | +2 | 2026-11-26 | Jake | Record counts: a draw's table slots write theirs too (the faces stood still) | 6f, 286+, 24- |
| avatarmanz | 58 | +1 | 2026-11-25 | Lux-Designs | gpu: select direct-heap root-signature flags from shader features | 1f, 113+, 7- |
| avatarmanz | 88 | +1 | 2026-11-26 | sharan104 | Pipeline book: a failed write keeps its batch; flush at the end and on a GPU failure | 3f, 74+, 13- |
| avatarmanz | 96 | +1 | 2026-11-26 | ZHANG DAWEI | Give dynamic slots out from sharded best-fit runs | 3f, 381+, 94- |
| avatarmanz | 108 | +1 | 2026-11-25 | Diogo Sousa | Loop limits of their own for named shaders | 5f, 144+, 3- |
| avatarmanz | 109 | +2 | 2026-11-26 | Rivaldo Freitas de Carvalho | Shaders: automatically guard divergent single-console-wave barriers on narrow-wave GPUs (#34) | 5f, 245+, 15- |
| avatarmanz | 131 | +1 | 2026-11-26 | Zayfway | Take fxceless #1027 (VICTORY_KEYS_LIVE) and render-scale viewports | 4f, 270+, 22- |
| avatarmanz | 149 | +1 | 2026-11-26 | feanorsun | Keep the presenter windowed when Alt+Enter is pressed | 1f, 2+ |
| avatarmanz | 151 | +2 | 2026-11-26 | gomeaw | Verify that the recovered pipeline library can be reopened | 1f, 38+, 3- |
| avatarmanz | 162 | +3 | 2026-11-26 | jtrudeau1530 | Set the retranslated shader's probe role (main's new Shader field) | 5f, 416+, 12- |
| avatarmanz | 171 | +1 | 2026-11-26 | Amine El Mahouti | Warm-up: each shader's "translated now" comes from its own call (#32) | 1f, 53+, 15- |
| avatarmanz | 175 | +1 | 2026-11-26 | Cursor Agent | Count a shader-cache hit from this call's flag, not the shared miss counter (#32) | 1f, 110+, 24- |
| avatarmanz | 177 | +1 | 2026-11-26 | Amine El Mahouti | Trace descriptors under the access's EXEC guard, not just its block | 1f, 64+, 11- |
| avatarmanz | 178 | +1 | 2026-11-26 | stritphatographir | GPU: keep descriptor fallback scans outside marked ranges | 1f, 54+, 4- |
| avatarmanz | 181 | +1 | 2026-11-26 | xy wants to lie flat | Prompt for the executable path in the PowerShell launch example | 1f, 1+, 1- |
| avatarmanz | 183 | +1 | 2026-11-26 | feanorsun | Document slow asset loading from mechanical hard drives | 1f, 6+ |
| avatarmanz | 186 | +1 | 2026-11-26 | GhostRuntime | Warm: wake pipeline worker watchdog immediately on completion | 1f, 13+, 8- |
| avatarmanz | 188 | +1 | 2026-11-26 | GhostRuntime | Translate: stop scanning shader archives at warm-up deadline | 1f, 14+, 2- |
| avatarmanz | 190 | +1 | 2026-11-26 | GhostRuntime | Shaders: opt-in portable fast constant float clamps | 1f, 32+, 2- |
| avatarmanz | 194 | +2 | 2026-11-26 | feanorsun | Check effective save paths using Windows directory naming rules | 5f, 230+, 1- |
| avatarmanz | 200 | +1 | 2026-11-26 | Amine El Mahouti | Known holes under Wine: a placeholder told by VirtualQuery when class 7 is not answered (#59) | 1f, 33+, 1- |
| avatarmanz | 201 | +2 | 2026-11-26 | Amine El Mahouti | LAND_ECHO under Wine: VICTORY_AB naming it still switches it | 1f, 39+ |
| avatarmanz | 204 | +1 | 2026-11-26 | feanorsun | Preserve LDS atomic ordering between divergent half-waves | 1f, 115+, 8- |
| avatarmanz | 210 | +1 | 2026-11-26 | YOGESH9139 | gameinput: DualShock 4 pads read from HID beside XInput | 3f, 358+, 4- |
| avatarmanz | 238 | +1 | 2026-11-26 | meshahid.973 | Validate PE relocation blocks | 1f, 142+, 31- |
| avatarmanz | 239 | +1 | 2026-11-26 | meshahid.973 | Fix prepared image cache publication | 1f, 107+, 16- |
| avatarmanz | 244 | +1 | 2026-11-26 | sharan104 | XAsync: cleanup waits for provider calls under way; XTaskQueueTerminate waits for running callbacks and cancels only its own | 1f, 366+, 26- |
| avatarmanz | 250 | +1 | 2026-11-26 | Java-Learner12 | Create A | 1f, 1+ |
| avatarmanz | 253 | +1 | 2026-11-26 | Java-Learner12 | Create A | 1f, 1+ |
| avatarmanz | 254 | +1 | 2026-11-26 | Andrea Bugeja | Renderer port 1 stays off where the card does not see a section through a heap on a view | 2f, 56+ |
| avatarmanz | 257 | +1 | 2026-11-26 | sharan104 | Media: a share after file://localhost is refused too | 1f, 22+, 6- |
| avatarmanz | 258 | +1 | 2026-11-26 | sharan104 | Files: `..` on a virtual drive stops at its root, in short paths too | 1f, 59+, 1- |
| avatarmanz | 260 | +1 | 2026-11-26 | sharan104 | Loader: an IAT slot is written whole wherever the image puts it | 1f, 39+, 3- |
| avatarmanz | 261 | +1 | 2026-11-26 | sharan104 | RPC: UuidFromString takes only the dashed GUID form, braces paired | 1f, 40+, 9- |
| avatarmanz | 263 | +1 | 2026-11-26 | sharan104 | Shaders found as is end where their header says, not at the end of the file | 1f, 45+, 5- |
| avatarmanz | 264 | +1 | 2026-11-26 | sharan104 | translate refuses every shader dump folder inside the repository | 1f, 43+, 4- |
| avatarmanz | 265 | +1 | 2026-11-26 | brainbudt | fix(gpu): discard pending descriptor flips when a host heap is dropped | 1f, 100+, 21- |
| avatarmanz | 269 | +2 | 2026-11-26 | Amine El Mahouti | Lowering: FxHash for its tables too | 5f, 87+, 79- |
| avatarmanz | 273 | +1 | 2026-11-26 | sharan104 | Renderer port 2: a marked heap that goes takes its fallback pages with it | 1f, 35+ |
| avatarmanz | 274 | +1 | 2026-11-26 | Serph91P | Linux: renderer port 1 opens no region when a heap on a section's view does not show the card its bytes (#163) | 2f, 101+ |
| avatarmanz | 279 | +1 | 2026-11-26 | sharan104 | Shaders: an SGPR destination past exec_hi is refused when the code is decoded | 1f, 41+ |
| avatarmanz | 284 | +1 | 2026-11-26 | sharan104 | The cache records of the processors are read to the last one (VICTORY_CACHE_CORES) | 1f, 88+, 26- |
| avatarmanz | 287 | +1 | 2026-11-26 | vaibhavvahbiav | added a CONTRIBUTING.md | 1f, 8+ |
| avatarmanz | 292 | +1 | 2026-11-26 | GUILHERME THEILACKER | config: fail when resolved paths violate asset policy | 2f, 76+ |
| avatarmanz | 294 | +1 | 2026-11-26 | sharan104 | The title's sound is not recorded or dumped inside a source tree | 4f, 32+, 2- |
| avatarmanz | 295 | +2 | 2026-11-26 | UwUCammie | Composite the native interface over a 720p scene on Series X | 4f, 202+, 2- |
| avatarmanz | 300 | +1 | 2026-11-26 | compaccount1-coder | VICTORY_D3D12_ADAPTER: a model number names its card (6700, 4090), not a DXGI index nothing has | 1f, 65+, 16- |
| avatarmanz | 309 | +1 | 2026-11-26 | compaccount1-coder | Known builds: the one everyone runs (b99f876b), and a warning for any other | 2f, 33+, 3- |
| avatarmanz | 311 | +1 | 2026-11-26 | Robin Snyders | Window: VICTORY_BORDERLESS=1 covers the primary display without border or title bar | 3f, 114+, 12- |
| avatarmanz | 316 | +1 | 2026-11-26 | illuminatedfellow | XMem: physical page numbers freed are given out again before they pass the title's 21 bits (#233) | 1f, 74+, 4- |
| avatarmanz | 322 | +1 | 2026-11-26 | AgonisingBasher | Hash only the declared bytes of embedded DXBC containers | 2f, 38+, 4- |
| avatarmanz | 325 | +1 | 2026-11-26 | illuminatedfellow | ir::build: a scalar code past the registers is not an index past unspill's table | 1f, 20+, 1- |
| avatarmanz | 329 | +10 | 2026-11-27 | Giovanni | GPU: a root view's reach is asked of Windows at every window, not cached | 14f, 895+, 36- |
| avatarmanz | 330 | +1 | 2026-11-26 | EmiGITs | fence: block with WaitOnAddress instead of failing (wake on set) | 1f, 37+, 1- |
| avatarmanz | 332 | +1 | 2026-11-26 | brainbudt | fix(gpu): retire eligible dynamic descriptor resources after fence completion | 4f, 222+, 52- |
| avatarmanz | 333 | +1 | 2026-11-26 | brainbudt | fix(warm): retry refused pipelines and count successful builds | 1f, 67+, 17- |
| avatarmanz | 336 | +1 | 2026-11-26 | DiosET3RN0 | Shaders: LDS accesses past the program's allocation read 0 and drop writes | 4f, 93+, 12- |
| avatarmanz | 337 | +1 | 2026-11-26 | Xavi Fortes | draw: dedup BufferSweep slots and cache per-part spans | 1f, 131+, 24- |
| avatarmanz | 339 | +5 | 2026-11-26 | Xavi Fortes | Keep Ahead::take available to the production write-watch path | 5f, 54+, 23- |
| avatarmanz | 341 | +1 | 2026-11-26 | Robin Snyders | Loader: the simulation's longest step (VICTORY_LONGEST_STEP) | 3f, 230+, 27- |
| avatarmanz | 344 | +1 | 2026-11-26 | Kevin Lillemets | hle: speak the title's lines with the host's voices | 2f, 769+, 74- |
| avatarmanz | 350 | +1 | 2026-11-26 | AgonisingBasher | Improve D3D12 geometry, streaming and graphics controls for RX 6600 XT | 23f, 1902+, 158- |
| avatarmanz | 351 | +1 | 2026-11-26 | Fedalv | card steps: leave out copies outside their buffers instead of recording them | 1f, 24+ |
| avatarmanz | 356 | +1 | 2026-11-26 | Adika713 | xmem: add opt-in lazy/file-backed physical pages | 1f, 267+, 32- |
| avatarmanz | 359 | +1 | 2026-11-26 | Jesper-Andersson | Renderer port 2: tables the title fills whole mark every slot they overlap (#301) | 3f, 444+, 29- |
| avatarmanz | 363 | +1 | 2026-11-26 | Robin Snyders | Renderer port 5: view host copies directly for table constant buffers (VICTORY_PORT_CBV_COPIES=1) | 4f, 164+, 26- |
| avatarmanz | 368 | +1 | 2026-11-26 | DiosET3RN0 | victory warm: a number the pipelines' file does not hold is told as not made | 1f, 36+, 2- |
| avatarmanz | 369 | +1 | 2026-11-26 | DiosET3RN0 | Up-copy check: what is known of copies that are gone is let go | 1f, 35+, 1- |
| avatarmanz | 372 | +1 | 2026-11-26 | Zignixx | GPU: the skipped shaders are looked up in a set, not a list | 1f, 6+, 2- |
| avatarmanz | 375 | +1 | 2026-11-26 | Andrea Bugeja | Stacks stop where a frame's frame register is off the stack | 1f, 26+, 2- |
| avatarmanz | 376 | +2 | 2026-11-26 | Andrea Bugeja | Avoid repeat references on descriptor writes | 2f, 62+, 24- |
| avatarmanz | 384 | +1 | 2026-11-26 | Robin Snyders | Renderer port 2: a copy into a record's later words marks its slot | 1f, 28+, 6- |
| avatarmanz | 387 | +2 | 2026-11-26 | Jesper-Andersson | copystat: the "copied from" lines give the bytes copied beside the bytes looked at (#366) | 3f, 59+, 16- |
| avatarmanz | 393 | +1 | 2026-11-26 | MKmajster | Loader: descriptor and write sites reach their stubs without console_insn | 4f, 118+, 16- |
| avatarmanz | 401 | +1 | 2026-11-27 | Jesper-Andersson | Descriptors: dynamic slots go back only to the heap that took them (#392) | 3f, 68+, 21- |
| avatarmanz | 402 | +1 | 2026-11-27 | Jesper-Andersson | HLE: skip the title's Bink movies on request (VICTORY_SKIP_BINK, play.ps1 -SkipIntro) | 5f, 366+ |
| avatarmanz | 405 | +3 | 2026-11-27 | simbaui4life | Shaders: VICTORY_SCALAR_SPLITS=0 reaches every caller of widen | 5f, 2115+, 5- |
| avatarmanz | 413 | +1 | 2026-11-26 | YeokiNoewChi | Renderer port 5 on NVIDIA: constant buffers in place through views from the 256 bytes below (VICTORY_PORT_CBV=2) | 8f, 265+, 16- |
| avatarmanz | 415 | +1 | 2026-11-27 | feanorsun | Clarify which settings the safe launcher preset keeps | 1f, 4+, 1- |
| avatarmanz | 416 | +1 | 2026-11-27 | feanorsun | Add a runtime bug report template | 1f, 31+ |
| avatarmanz | 420 | +2 | 2026-11-26 | jtrudeau1530 | Placed layer: check the placement features without writing into the caller's records (from UwUCammie dc1d9798) | 9f, 1257+, 9- |
| avatarmanz | 423 | +1 | 2026-11-27 | Jesper-Andersson | Files: a title's read-only opens go through the host file cache (VICTORY_FILE_CACHE=0: unbuffered, as before) | 1f, 67+ |
| avatarmanz | 427 | +1 | 2026-11-26 | lukka | Frame pacing: GetFrameStatisticsX reports when a frame was flipped | 2f, 133+, 6- |
| avatarmanz | 428 | +1 | 2026-11-26 | victory-local | Resolution: a site the loader's hooks already patched as asked is said so, not refused | 1f, 12+ |
| avatarmanz | 429 | +3 | 2026-11-26 | victory-local | Frame line: the card busy a frame by our fence clock, at its end | 6f, 356+, 3- |
| avatarmanz | 434 | +1 | 2026-11-27 | Jake | Card steps: places the title writes after sending are learned, and submissions with a fill there wait (the stretched characters and boat) | 1f, 250+, 2- |
| avatarmanz | 437 | +1 | 2026-11-27 | lloyd | Trees and palms no longer drop out: raw twins of buffer views not on 16 bytes begin at the view's own dword instead of being null views (VICTORY_TWIN_EXACT, ... | 2f, 42+, 4- |
| avatarmanz | 439 | +1 | 2026-11-27 | iceflow | Update Cargo.toml | 1f, 20+, 14- |
| avatarmanz | 443 | +1 | 2026-11-27 | Jesper-Andersson | Pipelines: the slow list counts only compiles; the pipeline library can be read ahead (VICTORY_LIBRARY_PREFETCH=1) | 2f, 329+, 13- |
| avatarmanz | 446 | +1 | 2026-11-27 | UwUCammie | Replace stale descriptors when the title creates a null constant buffer view | 3f, 48+, 5- |
| avatarmanz | 448 | +1 | 2026-11-27 | UwUCammie | Notify only the waiters for a completed pipeline | 1f, 29+, 10- |
| avatarmanz | 450 | +1 | 2026-11-27 | UwUCammie | Compile small screen pipelines at creation when requested | 1f, 51+, 3- |
| avatarmanz | 451 | +1 | 2026-11-27 | victory-local | descriptor: a constant buffer's raw view stops at the buffer's end | 1f, 9+, 3- |
| avatarmanz | 453 | +1 | 2026-11-27 | Jesper-Andersson | gpu: the card's time by kind of list as lists ordinarily go (VICTORY_LIST_STAMPS=1), and what declares the widest shader writes (VICTORY_WRITE_DECLARERS=1) | 3f, 516+ |
| avatarmanz | 454 | +2 | 2026-11-27 | Mekamb_ | Legacy multiply-add as RDNA 2 runs it: fused, sources flushed (faces' lips) | 5f, 118+, 8- |
| avatarmanz | 455 | +5 | 2026-11-27 | Jesper-Andersson | Binds: on foot E presses A and is the key A's prompts show (Enter still does in menus) | 20f, 4350+, 78- |
| avatarmanz | 460 | +14 | 2026-11-27 | davutsimsekk | Shaders: export target 16 is pos4 | 17f, 567+, 53- |
| avatarmanz | 461 | +5 | 2026-11-27 | towiice | HLE: abort xgamesave legacy container migration if any blob read fails | 1f, 166+, 14- |
| avatarmanz | 470 | +5 | 2026-11-27 | towiice | HLE: abort xgamesave legacy container migration if any blob read fails | 1f, 166+, 14- |
| avatarmanz | 474 | +2 | 2026-11-27 | simbaui4life | GPU: a list gives its scratch chunks back when its submission lands, not after the bury lag | 5f, 896+, 4- |
| belobug | 62 | +1 | 2026-11-26 | romainhedouin | A descriptor copy finds its destination heap once per run of slots instead of locking and scanning the heap list for every descriptor, and CopyDescriptors no... | 1f, 63+, 39- |
| belobug | 65 | +1 | 2026-11-26 | romainhedouin | Dead code in victory-gpu is gone (four copy counters that were never incremented, and two leftover no-op statements around the submission loop), so the copie... | 2f, 6+, 16- |
| belobug | 73 | +1 | 2026-11-26 | romainhedouin | The audio decoder reuses one scratch buffer per connection and zeroes only the packet's span, instead of allocating and zeroing 23 to 46 KB for every packet ... | 1f, 85+, 4- |
| belobug | 75 | +1 | 2026-11-26 | romainhedouin | Shader translation walks a block's successors without allocating and dedupes an instruction's reads in a bitset instead of a growing list | 4f, 36+, 20- |
| belobug | 80 | +1 | 2026-11-26 | romainhedouin | The DXIL module's type and constant tables hash with the structurer's Fx (high bits folded down) instead of SipHash, so the i32(), cmp() and dx.op lookups pe... | 2f, 59+, 3- |
| belobug | 226 | +1 | 2026-11-27 | CK | Shaders: index Lower value/descriptor uses and avoid quadratic BDD walks in structure | 2f, 643+, 197- |
| belobug | 230 | +2 | 2026-11-26 | feanorsun | Cache deterministic shader translation refusals across runs | 5f, 432+, 74- |
| belobug | 245 | +4 | 2026-11-26 | simon0302010 | GPU: a large stack for the pipeline workers | 9f, 544+, 83- |
| belobug | 246 | +3 | 2026-11-26 | Oğuz Akın | The lints the GPU code trips are let through in that crate alone, not the whole workspace | 10f, 342+, 56- |
| belobug | 252 | +3 | 2026-11-26 | Oğuz Akın | play.ps1 asks buffers' sizes through a handle of their own | 9f, 470+, 51- |
| belobug | 254 | +2 | 2026-11-27 | loyodea | Flush failed DirectStorage status rows before completion | 1f, 113+, 11- |
| belobug | 267 | +4 | 2026-11-26 | Adika713 | gpu: export report-only pipeline compile stats | 6f, 421+, 64- |
| belobug | 271 | +2 | 2026-11-26 | Adika713 | gpu: shrink descriptor dynamic reserve on heap alloc failure | 4f, 388+, 72- |
| belobug | 277 | +1 | 2026-11-26 | Sálex Leonny | shader: include HRESULT and API context in host D3D12 errors | 1f, 10+, 6- |
| belobug | 308 | +1 | 2026-11-26 | hajduzsolt | Return failure from victory config on path policy violations | 2f, 40+, 1- |
| belobug | 309 | +1 | 2026-11-26 | hajduzsolt | Honor the offline shader warm-up time limit during scanning | 2f, 77+, 17- |
| belobug | 310 | +1 | 2026-11-26 | hajduzsolt | Require a shader cache for offline precompilation | 5f, 91+, 39- |
| belobug | 339 | +3 | 2026-11-26 | Oğuz Akın | play.ps1 asks buffers' sizes through a handle of their own | 5f, 240+, 1- |
| belobug | 342 | +20 | 2026-11-26 | AgonisingBasher | Merge upstream a-publier and preserve RX 6600 XT implementation | 31f, 3007+, 248- |
| belobug | 356 | +2 | 2026-11-27 | IronMan | Merge a-publier into the warm scan deadline branch | 1f, 93+, 46- |
| belobug | 361 | +2 | 2026-11-26 | tightfall | Frame generation: its present may go in a list sent ahead (VICTORY_FRAMEGEN_AHEAD=1) | 7f, 1164+, 1- |
| belobug | 367 | +1 | 2026-11-26 | nouveeeeec | Restore native PS5 DualSense HID fallback in victory-hle | 4f, 530+, 10- |
| belobug | 369 | +1 | 2026-11-26 | MamaLeVrai | Audio: say so when Windows has no audio output (#334) | 2f, 58+ |
| belobug | 375 | +1 | 2026-11-26 | Esteban Viera | DirectStorage: the walls trace's file list kept only with the trace on; compressed bytes freed once inflated | 1f, 8+, 2- |
| belobug | 387 | +1 | 2026-11-27 | BlueDragonReal | pipeline: keep stale warm-bad.txt entries in runtime until warm-done.txt confirms them | 5f, 172+, 47- |
| belobug | 389 | +3 | 2026-11-26 | LucasTraina | Document the QHD laptop launcher options | 3f, 46+, 6- |
| belobug | 401 | +1 | 2026-11-26 | Esteban Viera | GPU: a grown up-queue buffer goes through the bury lag instead of being dropped at once | 1f, 31+, 3- |
| belobug | 402 | +1 | 2026-11-26 | Esteban Viera | DirectStorage: worker count and priority switches (VICTORY_DSTORAGE_WORKERS, VICTORY_DSTORAGE_PRIORITY) | 1f, 34+, 3- |
| belobug | 403 | +3 | 2026-11-27 | Esteban Viera | play.ps1: -Shaders takes an existing name as written and a pattern otherwise, and every failure exits non-zero | 3f, 60+, 6- |
| belobug | 410 | +1 | 2026-11-26 | Esteban Viera | Pipelines: one still being made waits less after its first frame (VICTORY_PIPELINE_WAIT_AGAIN_MS, unset as before) | 1f, 55+, 1- |
| belobug | 412 | +3 | 2026-11-27 | MamaLeVrai | Removal report: fences read u64::MAX once removed: the last value seen | 2f, 129+, 9- |
| belobug | 415 | +1 | 2026-11-26 | Esteban Viera | Lists: the per-draw maps keyed by address use AddressHash, not SipHash | 2f, 5+, 8- |
| belobug | 417 | +1 | 2026-11-27 | Rikkku | Shaders & GPU: support HwStage::Gs geometry shader translation and pipelines | 14f, 1465+, 125- |
| belobug | 419 | +1 | 2026-11-26 | karthik765 | Suspend the title when Windows closes its main window | 3f, 92+, 4- |
| belobug | 420 | +1 | 2026-11-27 | Renzora Engine | Input: read PS5 DualSense pads directly over HID | 5f, 643+, 14- |
| belobug | 423 | +1 | 2026-11-27 | VIREX | Shaders: reject DXBC part offsets into container metadata | 1f, 38+ |
| belobug | 425 | +1 | 2026-11-27 | MamaLeVrai | Copies at their place: their destination back to common (#350) | 1f, 177+, 2- |
| belobug | 428 | +4 | 2026-11-27 | MamaLeVrai | Fetch guard: count which kind of write holds a fetch back | 3f, 463+, 8- |
| belobug | 429 | +1 | 2026-11-27 | Rikkku | Shaders & GPU: support HwStage::Gs geometry shader translation and pipelines | 14f, 1835+, 125- |
| belobug | 430 | +1 | 2026-11-27 | loyodea | Distinguish pipeline-library lookups from store failures | 1f, 101+, 15- |
| belobug | 431 | +1 | 2026-11-27 | loyodea | Report unsupported pixel-shader barycentrics on pipeline refusal | 2f, 80+, 5- |
| belobug | 433 | +1 | 2026-11-27 | Rikkku | Shaders & GPU: support HwStage::Gs geometry shader translation and pipelines | 14f, 1835+, 125- |
| belobug | 434 | +1 | 2026-11-27 | VIREX | GPU uploads: plan long runs and scatter chunks in one scan | 1f, 108+, 23- |
| belobug | 436 | +1 | 2026-11-27 | feanorsun | Report per-shader failure reasons during translate --warm | 1f, 81+, 17- |
| belobug | 437 | +1 | 2026-11-27 | VIREX | GPU card steps: index overlapping dependency levels for large batches | 1f, 139+, 2- |
| belobug | 440 | +1 | 2026-11-27 | VIREX | GPU snapshots: sweep overlapping pending ranges instead of repeated subtraction | 1f, 99+, 18- |
| belobug | 441 | +1 | 2026-11-27 | hussainmussa | Shaders: precompile answers for its own shader, not by the shared miss count (#291) | 1f, 70+, 5- |
| belobug | 443 | +2 | 2026-11-26 | Wesney | xmem: a page asked to show what it shows already is not mapped again | 2f, 119+, 25- |
| belobug | 448 | +1 | 2026-11-27 | vlad441 | Added simple build batch script - make-vi.bat | 1f, 89+ |
| belobug | 449 | +1 | 2026-11-26 | Jorge Chavez | Fix host resource barrier legal states | 1f, 7+, 2- |
| belobug | 456 | +1 | 2026-11-27 | Jackster | warm: create the pipelines folder on a fresh cache | 3f, 37+, 2- |
| belobug | 459 | +1 | 2026-11-27 | Jackster | launcher: propagate the run's exit code and report discarded values | 1f, 25+, 7- |
| belobug | 460 | +1 | 2026-11-27 | Jackster | victory-gpu: two reads that could not fail gracefully | 2f, 57+, 9- |
| belobug | 461 | +1 | 2026-11-27 | Jackster | victory-hle: one definition of each HRESULT | 11f, 44+, 23- |
| belobug | 463 | +1 | 2026-11-27 | Jackster | cli: name the file that could not be read, and warn on a bad VICTORY_LOG | 2f, 62+, 6- |
| belobug | 471 | +20 | 2026-11-26 | AgonisingBasher | Merge upstream a-publier and preserve RX 6600 XT implementation | 31f, 3007+, 248- |
| belobug | 479 | +1 | 2026-11-27 | AgonisingBasher | Translate geometry shaders and streamline shader cache keys | 12f, 991+, 96- |
| belobug | 481 | +7 | 2026-11-27 | akshai000777 | Fix PowerShell stderr NativeCommandError display and flush shader progress live | 28f, 3063+, 285- |
| belobug | 484 | +1 | 2026-11-27 | ammaster10s | Reject translation-only flags with shader cache warm-up | 1f, 16+, 1- |
| belobug | 485 | +1 | 2026-11-27 | ammaster10s | Report unreadable and invalid config paths | 1f, 46+, 17- |
| belobug | 486 | +1 | 2026-11-27 | ammaster10s | Show the resolved FidelityFX path in victory config | 2f, 40+ |
| belobug | 493 | +4 | 2026-11-27 | aarushvan | Walk shader snapshot descriptors in slot order | 6f, 217+, 57- |
| belobug | 502 | +1 | 2026-11-27 | 0xkn0wh3r3 | Shaders: f16 arithmetic in native half on hosts with 16-bit operations | 16f, 826+, 28- |
| belobug | 505 | +1 | 2026-11-27 | 0xkn0wh3r3 | HLE: an unknown gamertag component is an invalid argument | 1f, 23+, 2- |
| belobug | 506 | +1 | 2026-11-27 | 0xkn0wh3r3 | XUser: finding an unknown local id fails with ERROR_NOT_FOUND | 1f, 26+, 1- |
| belobug | 518 | +1 | 2026-11-27 | Surendher R | Keep DirectStorage source files alive for queued reads | 1f, 103+, 20- |
| belobug | 520 | +1 | 2026-11-27 | JohannFaust666 | Warn when the FSR 4K preset overrides resolution settings | 3f, 22+ |
| belobug | 523 | +1 | 2026-11-27 | nufu88pa | Reject derived outputs inside the source tree | 4f, 95+, 3- |
| belobug | 525 | +1 | 2026-11-27 | nufu88pa | Warn about invalid numeric runtime settings | 3f, 47+, 8- |
| belobug | 531 | +1 | 2026-11-27 | Urielbeaupre | Loader: VICTORY_NULL_GUARD gives a start-up callback the null check it leaves out (RTX 4070 Ti) | 6f, 225+ |
| belobug | 532 | +1 | 2026-11-27 | hajduzsolt | fix(victory): allow PC FidelityFX at the title resolution (#438) | 5f, 78+, 13- |
| belobug | 535 | +2 | 2026-11-27 | hajduzsolt | fix(pr-535): reject truncated records before visiting pipeline keys | 1f, 144+, 25- |
| belobug | 536 | +1 | 2026-11-27 | MamaLeVrai | victory-gpu: a list waits for an upload ahead that is still being taken | 1f, 75+, 1- |
| belobug | 547 | +1 | 2026-11-27 | Lena Różalska | GPU: backport learned ordering for late constant-buffer writes | 1f, 250+, 2- |
| belobug | 549 | +1 | 2026-11-27 | Muhammad Salman Barkat | victory-gpu: key dynamic descriptor slot releases by heap id | 5f, 126+, 45- |
| belobug | 552 | +1 | 2026-11-27 | hajduzsolt | fix(gpu): handle device removal in the keep-awake fence | 1f, 45+, 19- |
| belobug | 556 | +1 | 2026-11-27 | hajduzsolt | fix(gpu): keep translated shaders when cache publication fails | 1f, 93+, 42- |
| belobug | 559 | +1 | 2026-11-27 | Muhammad Salman Barkat | victory-gpu: keep source and placed host resources across alias copies | 2f, 96+ |
| belobug | 562 | +1 | 2026-11-27 | Muhammad Salman Barkat | victory-gpu: clear descriptor slot on CreateConstantBufferView null desc | 1f, 22+, 4- |
| belobug | 563 | +1 | 2026-11-27 | diknow | fix(launcher): restore caller environment after play.ps1 | 1f, 25+, 11- |
| belobug | 572 | +1 | 2026-11-27 | lgtlgt0015-code | fix(shader): enforce the scan size limit while reading | 1f, 40+, 3- |
| belobug | 573 | +1 | 2026-11-27 | lgtlgt0015-code | fix(warm): reject successful workers with missing reports | 1f, 26+, 2- |
| belobug | 574 | +1 | 2026-11-27 | lgtlgt0015-code | fix(census): report unreadable files during the PE probe | 1f, 35+, 7- |
| belobug | 577 | +4 | 2026-11-27 | pr0vId3nce | Shaders: a join's first instruction restores EXEC only if it reads both words of the saved mask | 2f, 103+, 2- |
| belobug | 579 | +3 | 2026-11-27 | Muhammad Salman Barkat | victory-hle: run OP_CLEANUP outside the done waiter mutex | 1f, 68+, 9- |
| belobug | 580 | +1 | 2026-11-27 | AccelArch | play.ps1: paths with square brackets are looked up literally | 1f, 4+, 4- |
| belobug | 581 | +3 | 2026-11-27 | Demon12388 | Queue dirty GPU buffers and keep disabled timing out of submission scheduling | 6f, 458+, 137- |
| belobug | 590 | +1 | 2026-11-27 | Muhammad Salman Barkat | victory-hle: set ERROR_PROC_NOT_FOUND on pseudo-module GetProcAddress miss | 1f, 47+ |
| belobug | 593 | +1 | 2026-11-27 | Muhammad Salman Barkat | victory-gpu: read pipeline stream bytecode unaligned with subobject bounds check | 1f, 76+, 3- |
| belobug | 596 | +1 | 2026-11-27 | Mohamed-Leo | warm: report unreadable pipeline status files | 2f, 46+, 7- |
| belobug | 598 | +1 | 2026-11-27 | Muhammad Salman Barkat | victory-shader: seed POPS collision SGPR with wave_id != collision_id | 2f, 113+, 2- |
| belobug | 603 | +1 | 2026-11-27 | lgtlgt0015-code | fix(audio): keep capture timing sane across invalid timestamps | 1f, 44+, 4- |
| belobug | 604 | +1 | 2026-11-27 | lgtlgt0015-code | fix(audio): write capture silence with bounded scratch space | 1f, 46+, 3- |
| belobug | 605 | +1 | 2026-11-27 | lgtlgt0015-code | fix(save): retain the last complete version when a new blob is missing | 1f, 18+, 2- |
| belobug | 606 | +1 | 2026-11-27 | lgtlgt0015-code | fix(save): only clean directories named like staged versions | 1f, 21+, 1- |
| belobug | 608 | +1 | 2026-11-27 | lgtlgt0015-code | feat(capture): dump R9G9B9E5 shared-exponent targets | 1f, 19+, 4- |
| belobug | 612 | +1 | 2026-11-27 | Muhammad Salman Barkat | victory-shader: treat RootType::Constants dword 0 as a dynamic offset | 1f, 41+, 1- |
| belobug | 623 | +1 | 2026-11-27 | Muhammad Salman Barkat | victory-shader: flush denormal inputs in v_cube* instructions | 2f, 75+, 1- |
| belobug | 630 | +1 | 2026-11-27 | CK | victory-gpu: keep heap buffer refresh spans disjoint and guard nested wide jobs | 3f, 1164+, 218- |
| belobug | 633 | +1 | 2026-11-27 | jptorres96 | Shaders: LICM, an opt-in pass that computes once before a loop what it computes the same way on every pass (VICTORY_SHADER_OPT bit 128) | 2f, 480+, 9- |
| belobug | 634 | +1 | 2026-11-27 | Claude (XboxCompat) | Shaders: s_min/s_max set SCC when S0 is chosen, not when the result is non-zero | 3f, 29+, 2- |
| belobug | 636 | +4 | 2026-11-27 | MamaLeVrai | Descriptors: a slot flipped ahead is made only with nothing in the air | 3f, 326+, 19- |
| belobug | 643 | +1 | 2026-11-27 | Theway | victory-gpu: guard port 5 table CBVs on hosts without raw twins | 3f, 129+, 57- |
| belobug | 654 | +1 | 2026-11-27 | VIREX | GPU submission: index placed-copy reader hazards incrementally | 1f, 210+, 9- |
| belobug | 655 | +1 | 2026-11-27 | Mohamed Mahmoud | fix(pe): reject TLS callback addresses outside the image | 1f, 49+, 4- |
| belobug | 657 | +1 | 2026-11-27 | hajduzsolt | fix(gpu): skip tool, noactivate, and child windows in title_window | 1f, 10+, 4- |
| belobug | 659 | +1 | 2026-11-27 | hajduzsolt | fix(gpu): preserve recorded render targets across command-list cuts | 1f, 50+, 19- |
| belobug | 660 | +1 | 2026-11-27 | hajduzsolt | fix(gpu): retry dirty descriptor ranges after incomplete reads | 3f, 55+ |
| belobug | 662 | +1 | 2026-11-27 | Mohamed Mahmoud | fix(gpu): round rectangle half attributes to even and preserve NaNs | 1f, 53+, 4- |
| belobug | 664 | +1 | 2026-11-27 | VIREX | GPU barriers: adaptive inline and hash index for recording hazards | 1f, 182+, 9- |

## base-antiga (191)

| Fork | PR | +N | Data | Autor | Assunto | Tamanho |
|---|---|---|---|---|---|---|
| avatarmanz | 440 | +72 | 2026-11-27 | borntofrag | Merge pull request #15 from the fork | 60f, 7752+, 327- |
| belobug | 3 | +493 | 2026-11-25 | MamaLeVrai | Clippy: victory-shader is clean again with -D warnings (10 lints) | 97f, 43994+, 2866- |
| belobug | 7 | +495 | 2026-11-25 | Lkxex | Formats: drop unmapped console format 191, keep 189-190 | 97f, 44012+, 2857- |
| belobug | 10 | +493 | 2026-11-25 | LICObr | GPU: a submission's write ranges deduplicated through a set, not a scan | 97f, 43980+, 2855- |
| belobug | 12 | +493 | 2026-11-25 | Felipe Saracho | docs: refer to the emulated game generically in comments and docs | 117f, 44091+, 2957- |
| belobug | 14 | +502 | 2026-11-25 | adritoyalser | xmem: enforce 16 MiB minimum and pre-validate pages in map_whole | 97f, 44527+, 2865- |
| belobug | 16 | +502 | 2026-11-25 | Ekabusto | xmem tests take the per-page path again; a reservation shown whole has its own test | 97f, 44548+, 2871- |
| belobug | 17 | +502 | 2026-11-25 | Blitz | Replace game title mention in README.md | 97f, 44483+, 2866- |
| belobug | 18 | +503 | 2026-11-25 | PikPak | Sparse copy-back: one SAFETY comment per unsafe block (clippy undocumented_unsafe_blocks) | 97f, 44594+, 2908- |
| belobug | 21 | +502 | 2026-11-25 | Yoshi-233 | Reject overlapping depth slices in volume texture copies | 97f, 44528+, 2869- |
| belobug | 22 | +502 | 2026-11-25 | vicennpacheco | Shaders: omit unnecessary fixed WaveSize for single-wave LDS compute shaders | 97f, 44655+, 2963- |
| belobug | 24 | +502 | 2026-11-25 | romainhedouin | A root constant buffer not 256-byte aligned is copied into list scratch once for the draws of a list that bind it, until a title copy or run intervenes (up t... | 97f, 44504+, 2868- |
| belobug | 25 | +502 | 2026-11-25 | romainhedouin | A pipeline a list binds again is not named, queried and kept again (one lookup by address instead of two QueryInterface calls, three locks and a name search ... | 97f, 44500+, 2873- |
| belobug | 27 | +502 | 2026-11-25 | romainhedouin | The host heap behind a descriptor heap is returned without taking the pending lock once it is made, since nothing is queued after that | 97f, 44487+, 2865- |
| belobug | 28 | +502 | 2026-11-25 | romainhedouin | Clamps hoisted into one list bind their root signature, pipeline and budget once, not before every clamp (3 fewer D3D12 calls per indirect draw) | 97f, 44497+, 2865- |
| belobug | 29 | +502 | 2026-11-25 | romainhedouin | A range shaders write is declared once until the title next writes memory, and the submission finds the unique ranges with a set, so a list of thousands of d... | 97f, 44492+, 2868- |
| belobug | 30 | +502 | 2026-11-25 | romainhedouin | Buffer-to-texture copies take their staging bytes from the list's pooled scratch chunks instead of creating and mapping a committed upload buffer each, which... | 97f, 44509+, 2882- |
| belobug | 31 | +502 | 2026-11-25 | romainhedouin | A host texture's resource flags are read once when it is made, so moving it to a state and asking if the title fills it make no query and no Arc clone per draw | 97f, 44509+, 2877- |
| belobug | 33 | +502 | 2026-11-25 | romainhedouin | A draw keeps its root constants on the stack, its fresh-table slots in a bit set and the tables it made in a buffer the state reuses, so a draw no longer all... | 97f, 44527+, 2876- |
| belobug | 34 | +502 | 2026-11-25 | romainhedouin | A table made afresh is looked up by a quick hash and its record words are compared, instead of a SipHash over them (a collision now costs a copy, not wrong d... | 97f, 44545+, 2879- |
| belobug | 35 | +502 | 2026-11-25 | romainhedouin | The XMA inverse MDCT reads its sine/cosine twiddles from a per-size table and works in stack buffers, so a subframe no longer computes n sin_cos pairs and al... | 98f, 44551+, 2870- |
| belobug | 36 | +502 | 2026-11-25 | romainhedouin | DirectStorage writes into physical pages look up only the views of their section (kept per section as views come and go), not every view of all physical memo... | 97f, 44519+, 2866- |
| belobug | 37 | +502 | 2026-11-25 | romainhedouin | Detiling and tiling copy rows of equal-length runs (8, 16 or 32 bytes) through a constant length, so each run is a few moves instead of a memcpy call (2 to 3... | 97f, 44515+, 2867- |
| belobug | 38 | +502 | 2026-11-25 | diknow | docs: fix PowerShell launch instructions | 97f, 44483+, 2865- |
| belobug | 39 | +493 | 2026-11-25 | febrah3h3-maker | xmem: keep the space below 4 GiB for the title's 32-bit memory | 97f, 44206+, 2857- |
| belobug | 40 | +493 | 2026-11-25 | febrah3h3-maker | Input: DualSense device paths end in a NUL | 97f, 44003+, 2855- |
| belobug | 41 | +508 | 2026-11-25 | LazyHatGuy | Gate what this fork's newer code leaks on Linux | 114f, 48409+, 3494- |
| belobug | 42 | +604 | 2026-11-26 | LazyHatGuy | Revert "A range shaders write is declared once until the title next writes memory" (bisect variant) | 133f, 56412+, 3770- |
| belobug | 43 | +503 | 2026-11-25 | vicennpacheco | GPU: add regression test for no-op transition barriers after legal_state | 97f, 44682+, 2887- |
| belobug | 44 | +507 | 2026-11-25 | Arvi23 | victory.exe names the Agility runtime only when it was staged at build time | 105f, 45051+, 2868- |
| belobug | 45 | +502 | 2026-11-25 | pgm1207 | GPU: no blending on integer render targets in host pipelines | 97f, 44604+, 2867- |
| belobug | 47 | +503 | 2026-11-25 | diknow | docs: clarify capture selection and GPU timing prerequisites | 97f, 44494+, 2868- |
| belobug | 50 | +502 | 2026-11-25 | jmal423 | dstorage: retry raw file read on ERROR_INVALID_USER_BUFFER | 97f, 44494+, 2865- |
| belobug | 51 | +503 | 2026-11-25 | jmal423 | gpu: add self-CopyResource regression test | 97f, 44561+, 2865- |
| belobug | 52 | +504 | 2026-11-25 | towiice | GPU: victory-gpu is clean with clippy -D warnings | 97f, 44492+, 2855- |
| belobug | 53 | +502 | 2026-11-25 | ntgata1-dotcom | Under Wine, title memory is copied, not used in place | 97f, 44508+, 2865- |
| belobug | 54 | +502 | 2026-11-25 | romainhedouin | The count of a list's draws and dispatches is an atomic, as the count of its writes is, so each draw takes one interlocked add instead of a lock and an unlock | 97f, 44482+, 2865- |
| belobug | 55 | +502 | 2026-11-25 | romainhedouin | The rectangle expansion builds its pipeline and takes its UAV barrier from the argument clamp's code, so one shader builder replaces three copies (85 lines f... | 97f, 44406+, 2874- |
| belobug | 56 | +502 | 2026-11-25 | romainhedouin | A draw whose host pipeline is not made, once the frame's waiting budget is spent, returns without the DONE lock or the clock, and the queued and used flags a... | 97f, 44491+, 2867- |
| belobug | 57 | +502 | 2026-11-25 | romainhedouin | A texture described with no mip levels (the full chain) is counted before its largest mips are skipped, where it panicked in debug builds and wrapped to a fa... | 97f, 44519+, 2865- |
| belobug | 60 | +502 | 2026-11-25 | romainhedouin | A check of a range that starts at a guarded block leaves the blocks the kernel is about to write writable and reports them written, as the first check of a r... | 97f, 44546+, 2862- |
| belobug | 61 | +502 | 2026-11-25 | romainhedouin | Once a frame's texture rechecks are spent, the bindless draws left in it return at the cheap check instead of taking the recording flag, two clock reads and ... | 97f, 44491+, 2865- |
| belobug | 63 | +502 | 2026-11-25 | romainhedouin | A texture refresh no longer zeroes the scratch it then overwrites, and placed_live copies the live set instead of hashing every placed texture into a new one... | 97f, 44495+, 2865- |
| belobug | 64 | +502 | 2026-11-25 | romainhedouin | The container hash reads its round constants from a table and keeps the message words in an array, so a block no longer allocates or calls sin 64 times (abou... | 97f, 44507+, 2873- |
| belobug | 67 | +502 | 2026-11-25 | romainhedouin | A kernel write into title memory looks at the views once for the whole range and drops the pins that ended (a lock and a list for each block, and a pin list ... | 97f, 44497+, 2866- |
| belobug | 68 | +503 | 2026-11-25 | God489 | A capped view heap keeps the title's own slot count | 97f, 44740+, 2858- |
| belobug | 69 | +514 | 2026-11-25 | sil-kong | The sparse-copy choice is a pure function of the switch and the host, tested for both hosts | 97f, 45118+, 2945- |
| belobug | 72 | +552 | 2026-11-26 | Yoshi-233 | Merge current main and keep the shader split documented | 102f, 50383+, 4752- |
| belobug | 76 | +502 | 2026-11-25 | dutch2005 | Pipeline wait is a variable: VICTORY_PIPELINE_WAIT_MS (default 500 ms unchanged) | 97f, 44534+, 2866- |
| belobug | 78 | +502 | 2026-11-25 | Yoshi-233 | Check lane-width refusals on narrow-wave shader test adapters | 97f, 44525+, 2865- |
| belobug | 79 | +502 | 2026-11-25 | dutch2005 | Host adapter: VICTORY_ADAPTER picks a hardware adapter by name (default: fastest) | 97f, 44644+, 2865- |
| belobug | 81 | +502 | 2026-11-25 | alexdeliu | Shaders: 64-bit integer compares on their dwords (AMD orders a shared-dword i64 compare wrong) | 97f, 44678+, 2947- |
| belobug | 83 | +502 | 2026-11-25 | dutch2005 | Shaders: s_cbranch_vccz/vccnz tests raw VCC, not VCC & EXEC | 97f, 44537+, 2871- |
| belobug | 84 | +502 | 2026-11-25 | feanorsun | Extract scalar and vector ALU lowering from lower.rs | 98f, 46865+, 5236- |
| belobug | 85 | +502 | 2026-11-25 | dutch2005 | Shaders: 16-bit integer operations take their neg modifiers | 97f, 44554+, 2865- |
| belobug | 86 | +503 | 2026-11-25 | LukaManstein | translate --warm: --jobs 0 is an error instead of a run that warms nothing (review) | 98f, 44585+, 2865- |
| belobug | 87 | +502 | 2026-11-25 | bgschf | Comments name no game: the title, a title or titles, and no release dates | 116f, 44591+, 2975- |
| belobug | 89 | +502 | 2026-11-25 | dutch2005 | GPU: fix dynamic descriptor cursor wraparound, per-heap walk cap, and capped headroom | 97f, 44602+, 2889- |
| belobug | 90 | +502 | 2026-11-25 | dutch2005 | Shaders: follow EXEC set from a scalar the section made constant | 97f, 44547+, 2868- |
| belobug | 92 | +502 | 2026-11-25 | dutch2005 | Shaders: keep 64-lane waves for wave64 programs on a 64-lane host | 97f, 44610+, 2961- |
| belobug | 93 | +507 | 2026-11-25 | dutch2005 | xmem: restore xtask alias in Cargo config and document safety comment | 98f, 44619+, 2865- |
| belobug | 94 | +502 | 2026-11-25 | dutch2005 | Shaders: give buffer size queries their own bounded heap handle | 98f, 44661+, 2871- |
| belobug | 96 | +502 | 2026-11-25 | Key | build: thin LTO and one codegen unit for the release profile | 98f, 44486+, 2865- |
| belobug | 97 | +503 | 2026-11-25 | dutch2005 | Shaders: default VICTORY_SHADER_OPT off and harden optimizer tests | 99f, 48028+, 2931- |
| belobug | 99 | +551 | 2026-11-26 | ySKELLETONX | xmem: map_alias of no pages changes nothing, next to a reservation shown whole too | 101f, 48667+, 3040- |
| belobug | 100 | +502 | 2026-11-25 | Luniiya | GPU: fix Shadow::sparse_writing tile base for 4 KiB-aligned Map() pointers | 97f, 44487+, 2865- |
| belobug | 103 | +514 | 2026-11-25 | dutch2005 | GPU: harden frame log, card meter, and driver watch unit/GPU tests | 100f, 46901+, 2950- |
| belobug | 104 | +552 | 2026-11-26 | ySKELLETONX | victory system: Wine's made-up driver version is said to be Wine's | 105f, 49223+, 3043- |
| belobug | 108 | +514 | 2026-11-25 | dutch2005 | docs: record mutation exceptions and serial test policy | 100f, 45221+, 2945- |
| belobug | 109 | +513 | 2026-11-25 | Asicalug | Fix memory mapping and shader lowering | 111f, 54301+, 8947- |
| belobug | 110 | +503 | 2026-11-25 | adrianmjim | A divergent loop's scalars read after it ask for the console wave size in wave32 programs too, and not in a group one host wave holds | 97f, 44764+, 2958- |
| belobug | 111 | +513 | 2026-11-25 | Enrique | ci: report all failing test targets | 98f, 45068+, 2946- |
| belobug | 112 | +514 | 2026-11-25 | adritoyalser | watch: cover partial-page remap boundaries in journal regression test | 97f, 45125+, 2945- |
| belobug | 114 | +513 | 2026-11-25 | Andsley Lozano | CI: a Claude Code agent takes an issue labelled claude-ok every 6 hours, fixes it, runs the tests and opens a pull request (never merges) | 99f, 45192+, 2945- |
| belobug | 115 | +551 | 2026-11-26 | ySKELLETONX | watch: the write-watch test counts only the writes since its first asking | 101f, 48673+, 3044- |
| belobug | 117 | +513 | 2026-11-25 | Enrique | refactor(shader): extract vector ALU lowering into its own module | 98f, 46772+, 4645- |
| belobug | 118 | +557 | 2026-11-27 | AwkGrep256 | Merge Belobug main and preserve framegen with the presenter readout | 108f, 50721+, 3050- |
| belobug | 119 | +546 | 2026-11-25 | moreweb. | Merge belobug/main (000ffdd) into PR #119 | 103f, 50417+, 4220- |
| belobug | 120 | +514 | 2026-11-25 | ESAT | GPU: fix FXC non-short-circuiting root-SRV/LDS OOB reads in batched clamp shader | 97f, 46337+, 2949- |
| belobug | 123 | +515 | 2026-11-25 | altuux | GPU: VICTORY_MERGE=legacy/scalar to tell the skipped writes from the AVX2 path | 97f, 45489+, 2945- |
| belobug | 124 | +513 | 2026-11-25 | sil-kong | An empty host pipeline library is made from a null blob: vkd3d-proton refuses a pointer with no bytes, so under Wine no pipeline nor early list was ever kept | 97f, 45083+, 2945- |
| belobug | 126 | +513 | 2026-11-25 | BlueDragonReal | GPU: return the output pointer from GetDesc methods | 97f, 45154+, 2950- |
| belobug | 127 | +513 | 2026-11-25 | Matheus | perf(gpu): cut per-draw and title-memory sync CPU overhead | 97f, 45699+, 3107- |
| belobug | 128 | +507 | 2026-11-25 | God489 | Scalars a divergent branch leaves are the console wave's, on every host | 97f, 46156+, 2894- |
| belobug | 129 | +502 | 2026-11-25 | alexdeliu | Shader tests: a cross-device VALU fuzzer (hardware adapters vs WARP), ignored by default | 98f, 45312+, 2865- |
| belobug | 132 | +513 | 2026-11-25 | adritoyalser | timeline: wait for busy queues to finish before pump/submit returns (#116) | 97f, 45180+, 2945- |
| belobug | 133 | +502 | 2026-11-25 | dutch2005 | Loader: reject garbage relocation sizes, serialise crash-log appends | 98f, 44589+, 2874- |
| belobug | 134 | +502 | 2026-11-25 | dutch2005 | Shaders: recover wave64 masks restored from scalar copies | 97f, 44537+, 2865- |
| belobug | 135 | +513 | 2026-11-25 | alexdeliu | Shaders: f16 results round to nearest even, and min/max/med3 read denormal operands as zeros | 97f, 45370+, 3037- |
| belobug | 138 | +541 | 2026-11-25 | eIBart0 | Pipelines: an over-budget mesh program alone makes no pipeline in translate, and the refusal says what failed | 99f, 46595+, 3016- |
| belobug | 139 | +562 | 2026-11-26 | Zetsukae | Only our writes of GPU results and title copies mark textures rewritten, not memory opened in place | 103f, 49583+, 3058- |
| belobug | 140 | +551 | 2026-11-26 | ySKELLETONX | Shader tests: WARP runs one draw or dispatch at a time | 101f, 48693+, 3040- |
| belobug | 142 | +534 | 2026-11-25 | JFIREonFIRE | GPU: align appended input-element offsets like D3D12 | 103f, 46822+, 3059- |
| belobug | 144 | +514 | 2026-11-25 | ESAT | CLI: preserve Target view_slots and sampler_slots with ..target in translate | 97f, 45383+, 2963- |
| belobug | 145 | +513 | 2026-11-25 | Adika713 | Remove per-command mutex from command list state | 97f, 45122+, 2949- |
| belobug | 146 | +513 | 2026-11-25 | dutch2005 | Shader/GPU: recover wave64 split scalar masks and report GetDeviceRemovedReason | 98f, 45175+, 2945- |
| belobug | 148 | +513 | 2026-11-25 | SPFCChris | A buffer view picked from the resource heap by index is a raw buffer to scalar loads, not a constant buffer (the world's large geometry was culled and the de... | 97f, 45229+, 2941- |
| belobug | 150 | +517 | 2026-11-25 | Lkxex | Use the serialized Belobug upload prelude guard | 98f, 45782+, 2968- |
| belobug | 152 | +513 | 2026-11-25 | Adika713 | Skip empty host-written-texture lock on reads | 97f, 45159+, 2953- |
| belobug | 153 | +513 | 2026-11-25 | Ceracty | Fix physical page mapping and GPU test assumptions | 97f, 45070+, 2946- |
| belobug | 154 | +509 | 2026-11-25 | dutch2005 | Shaders: keep 64-lane waves for wave64 programs on a 64-lane host | 100f, 44774+, 2960- |
| belobug | 155 | +513 | 2026-11-25 | Adika713 | Batch per-draw refresh deferral under one lock | 97f, 45178+, 2953- |
| belobug | 156 | +538 | 2026-11-25 | pjanes22 | HLE: DualSense device paths keep their NUL (CreateFileW read past the copy) | 99f, 45779+, 3020- |
| belobug | 157 | +538 | 2026-11-25 | pjanes22 | HLE: keep address space below 4 GiB for the title's 32-bit graphics memory | 99f, 45873+, 3020- |
| belobug | 158 | +538 | 2026-11-25 | pjanes22 | GPU: VICTORY_COMPILER_GUARD=0 leaves the driver compiler's faults to the driver | 99f, 45794+, 3020- |
| belobug | 159 | +513 | 2026-11-25 | dutch2005 | GPU: isolate unaligned and off-element buffer views in exact shadow copies | 97f, 46055+, 3045- |
| belobug | 161 | +539 | 2026-11-25 | RodrigoTorreao | The in-place share check asks the driver nothing when it is off | 99f, 45822+, 3019- |
| belobug | 162 | +514 | 2026-11-26 | Adika713 | gpu: remove unused mut in deferred host access | 97f, 45121+, 2954- |
| belobug | 164 | +538 | 2026-11-25 | dutch2005 | GPU: prioritize requested and early depth-only pipelines over early draw PSOs | 99f, 45995+, 3037- |
| belobug | 165 | +543 | 2026-11-25 | illuminatedfellow | victory-gpu: the frame rate readout is Windows-only | 101f, 46187+, 3046- |
| belobug | 166 | +538 | 2026-11-25 | illuminatedfellow | GPU: diagnostics builds log the title's asks for frame statistics | 99f, 45819+, 3023- |
| belobug | 167 | +538 | 2026-11-25 | Ceracty | Reuse initialized scratch space for texture reads | 99f, 45773+, 3020- |
| belobug | 169 | +538 | 2026-11-25 | Batuhan Şahin | HLE: harden media source resolver URL and UNC path validation | 100f, 45863+, 3041- |
| belobug | 171 | +538 | 2026-11-25 | dutch2005 | GPU/HLE: add hybrid CPU core preferences and VICTORY_NULL_MAGENTA diagnostic | 100f, 46376+, 3023- |
| belobug | 172 | +555 | 2026-11-26 | adrianmjim | Prune tests: compare the lowering with the clean-up passes off | 102f, 49390+, 3136- |
| belobug | 173 | +541 | 2026-11-25 | alexdeliu | Shaders: v_cmp_f and v_cmp_tru are constants (fcmp false/true removed WARP's device) | 100f, 46198+, 3046- |
| belobug | 175 | +541 | 2026-11-25 | Joost Hebly | GPU: drop overlapping write-watch pins on title_memory_remapped (#174) | 100f, 46284+, 3043- |
| belobug | 176 | +541 | 2026-11-25 | aeagisdev | A frame profiler that says what each frame's budget went to, function by function | 102f, 47810+, 3035- |
| belobug | 178 | +542 | 2026-11-25 | SPFCChris | Offers of calls that are over leave the kept threads' queue before a new call's are added | 100f, 46344+, 3039- |
| belobug | 179 | +543 | 2026-11-25 | SPFCChris | Memory mapped anew bumps its regions' epochs whether or not a guard knew the blocks (ranges stayed known clean over memory mapped since and written without a... | 100f, 46263+, 3042- |
| belobug | 180 | +541 | 2026-11-25 | davutsimsekk | shader: fix source-less VOP1 length and VOP3 CMPX destination | 100f, 46210+, 3048- |
| belobug | 181 | +541 | 2026-11-25 | davutsimsekk | formats: read the first BC7 dictionary entry's 32 indices | 101f, 46187+, 3049- |
| belobug | 182 | +541 | 2026-11-25 | davutsimsekk | runtime: validate config, Device8 IID and query heaps | 102f, 46222+, 3051- |
| belobug | 184 | +541 | 2026-11-25 | lcg007xd-c | Shaders: decode and lower v_dot8_i32_i4 | 100f, 46171+, 3046- |
| belobug | 185 | +541 | 2026-11-25 | adritoyalser | readout: chunk ClearRenderTargetView rects to avoid NVIDIA driver 0xc0000409 (#170) | 100f, 46236+, 3035- |
| belobug | 186 | +541 | 2026-11-25 | CaravelaLabs | Shaders: s_atc_probe's immediate is not a register | 101f, 46266+, 3055- |
| belobug | 187 | +541 | 2026-11-25 | mgunes1311-lab | Shaders: do not parse VS inputs when reading mesh shader stage I/O | 100f, 46193+, 3061- |
| belobug | 188 | +541 | 2026-11-25 | Duff | Shaders: a signed 64-bit operand sign-extends its 32-bit literal | 100f, 46205+, 3046- |
| belobug | 189 | +541 | 2026-11-25 | Calvix2k | Shaders: honor op_sel, omod and clamp on v_interp_p2_f16 | 100f, 46391+, 3131- |
| belobug | 190 | +541 | 2026-11-25 | Duff | Shaders: a normalized buffer format's ends load as exactly 1.0 and -1.0 | 100f, 46211+, 3057- |
| belobug | 191 | +541 | 2026-11-25 | nathanbzrr | Shaders: fix whole-wave EXEC inline constant sign-extension and prefix lane validation | 100f, 46460+, 3068- |
| belobug | 192 | +542 | 2026-11-25 | Luiz Otavio Mello de Campos | Test scalar quadmask lowering on D3D12 | 100f, 46236+, 3042- |
| belobug | 193 | +541 | 2026-11-25 | bartikele | victory-shader: resolve Structured::other and constant masks in v_cndmask_b32 | 100f, 46304+, 3141- |
| belobug | 194 | +541 | 2026-11-25 | eIBart0 | Sparse tile sweep drains in-flight GPU work before unmapping and retires swept tiles behind a fence | 100f, 46390+, 3046- |
| belobug | 195 | +544 | 2026-11-27 | Vladimir | test(formats): add > 2 MiB parallel pool cases to detile/tile parity test | 102f, 49038+, 3059- |
| belobug | 197 | +493 | 2026-11-25 | febrah3h3-maker | GPU: a present waits for its copy before reading the probe and capture | 97f, 44002+, 2855- |
| belobug | 198 | +552 | 2026-11-27 | loyodea | Test a single double from odd root dwords | 101f, 48737+, 3040- |
| belobug | 199 | +554 | 2026-11-27 | Vladimir | test(gpu): evict placed texture fresh before each side in bench_bindless_plan_85k | 101f, 51777+, 3747- |
| belobug | 200 | +543 | 2026-11-25 | lcg007xd-c | Shaders: run the normalized quotient's emitted arithmetic on every code | 100f, 46631+, 3146- |
| belobug | 201 | +551 | 2026-11-25 | pushkarreddyy | GPU: extend dynamic descriptor wraparound scan to prevent false exhaustion | 101f, 48695+, 3049- |
| belobug | 202 | +551 | 2026-11-25 | loyodea | Shaders: emit the valid DXIL intrinsic for f64 FMA | 101f, 48691+, 3040- |
| belobug | 203 | +552 | 2026-11-26 | Lux-Designs | test: cover async prewarm across coalesced disjoint refreshes | 102f, 48912+, 3037- |
| belobug | 204 | +551 | 2026-11-25 | TobiasFornell | Native wave64 compute shaders declare WaveSize(64) where the host runs 64 lanes | 101f, 48840+, 3144- |
| belobug | 205 | +551 | 2026-11-25 | TobiasFornell | Textures that shaders write and the title reads back are copied into title memory (VICTORY_TEXTURE_BACK) | 102f, 49126+, 3045- |
| belobug | 206 | +552 | 2026-11-26 | Lkxex | Keep RDNA2 backward permutes within each half-wave | 101f, 48699+, 3036- |
| belobug | 207 | +551 | 2026-11-25 | SPFCChris | A HID device path is handed to CreateFileW with its NUL (now and then the process died in wcslen, an access violation at the end of the heap's memory) | 101f, 48678+, 3040- |
| belobug | 208 | +551 | 2026-11-25 | Ingenioeren | Explain why a host pipeline is left out after a compiler crash | 101f, 48683+, 3040- |
| belobug | 210 | +551 | 2026-11-26 | MamaLeVrai | list test: the memory its waits read is atomics (it failed every release run) | 101f, 48660+, 3040- |
| belobug | 212 | +551 | 2026-11-26 | Ingenioeren | End clamp runs after draws that store | 101f, 48727+, 3069- |
| belobug | 213 | +551 | 2026-11-26 | MamaLeVrai | Diagnostics: copystat's per-frame figures divide by the frames of their own interval | 101f, 48667+, 3040- |
| belobug | 214 | +552 | 2026-11-27 | MamaLeVrai | DRED: the report near a fault leaves out a table this thread holds | 101f, 48730+, 3051- |
| belobug | 215 | +551 | 2026-11-26 | SPFCChris | A submission is prepared while the one before still runs: title fences signalled when the host GPU is done, fills and the bindless plan made ahead of the wai... | 101f, 49100+, 3042- |
| belobug | 219 | +551 | 2026-11-26 | Ingenioeren | A panic while a pipeline is made refuses it, the worker goes on | 101f, 48689+, 3040- |
| belobug | 220 | +551 | 2026-11-26 | KernelSmoker | Restore write-range bindless plan invalidation | 101f, 48658+, 3040- |
| belobug | 221 | +551 | 2026-11-25 | spook40 | victory-shader: support multi-wave and LDS Wave64 compute shaders on 32-lane hosts (#149) | 101f, 48732+, 3037- |
| belobug | 222 | +551 | 2026-11-26 | SPFCChris | The textures new to a submission are refreshed on several threads | 101f, 48688+, 3041- |
| belobug | 227 | +552 | 2026-11-27 | MamaLeVrai | Hoisted clamps test: past a met wait a piece charges a budget of its own | 102f, 49088+, 3041- |
| belobug | 228 | +551 | 2026-11-26 | Ingenioeren | GPU: copy statistics per frame count the frames since their last line | 101f, 48706+, 3045- |
| belobug | 229 | +551 | 2026-11-26 | ESAT | GPU: cap cumulative wait per pipeline across frames and wake waiters on worker_lost (#217) | 101f, 48747+, 3041- |
| belobug | 232 | +552 | 2026-11-27 | loyodea | Cover the fence event wait when prewarm finishes first | 101f, 48792+, 3040- |
| belobug | 233 | +552 | 2026-11-27 | loyodea | Document the DXC versions tested for the fallback | 101f, 48797+, 3058- |
| belobug | 236 | +553 | 2026-11-27 | loyodea | Assign distinct console IDs to split compute waves | 101f, 49013+, 3142- |
| belobug | 237 | +552 | 2026-11-26 | loyodea | Test overflow after a partial DirectStorage read | 101f, 48865+, 3050- |
| belobug | 238 | +551 | 2026-11-26 | loyodea | GPU: preserve newer CPU writes across copied-buffer overlaps | 101f, 48684+, 3048- |
| belobug | 240 | +551 | 2026-11-26 | MamaLeVrai | gameinput: the keyboard also drives the first connected pad | 101f, 48737+, 3043- |
| belobug | 241 | +552 | 2026-11-26 | MamaLeVrai | Memory: warn while the machine's commit limit is nearly reached | 101f, 48829+, 3040- |
| belobug | 243 | +551 | 2026-11-26 | anonymous | GPU: the argument clamp falls back to DXC when the system compiler refuses | 101f, 48712+, 3043- |
| belobug | 249 | +552 | 2026-11-27 | loyodea | Verify device removal leaves the pending submission queued | 101f, 48755+, 3041- |
| belobug | 250 | +552 | 2026-11-26 | loyodea | Keep fixed frame intervals above zero | 101f, 48715+, 3041- |
| belobug | 251 | +552 | 2026-11-27 | loyodea | Verify the next draw restores the graphics pipeline | 101f, 48733+, 3040- |
| belobug | 253 | +551 | 2026-11-26 | ySKELLETONX | in_parallel runs on kept threads instead of starting new ones on every call | 102f, 48902+, 3040- |
| belobug | 255 | +551 | 2026-11-26 | loyodea | Tests: exercise the opted-in GPU upload heap path | 101f, 48732+, 3046- |
| belobug | 256 | +551 | 2026-11-26 | loyodea | GPU: skip texture liveness scans while the heap is busy | 101f, 48672+, 3039- |
| belobug | 257 | +552 | 2026-11-26 | loyodea | Test dedicated scratch just above the pool limit | 101f, 48864+, 3059- |
| belobug | 258 | +551 | 2026-11-26 | ySKELLETONX | wait_fence waits for the card without holding the submission lock | 101f, 48752+, 3040- |
| belobug | 260 | +551 | 2026-11-26 | Aurelien Chateigner | test: skip hardware adapters that cannot run a wave64 fixture | 101f, 48721+, 3040- |
| belobug | 264 | +551 | 2026-11-26 | ySKELLETONX | A test report form for issues | 103f, 48783+, 3040- |
| belobug | 266 | +551 | 2026-11-26 | ySKELLETONX | Clippy: victory-gpu and victory-hle pass with -D warnings, the diagnostics build too | 101f, 48703+, 3038- |
| belobug | 273 | +551 | 2026-11-26 | Lux-Designs | gpu: refresh shared upload buffers after draining in-flight work | 101f, 48639+, 3040- |
| belobug | 276 | +551 | 2026-11-26 | KernelSmoker | tests: use host wave capabilities for wave64 fixtures | 101f, 48699+, 3040- |
| belobug | 297 | +73 | 2026-11-27 | Adika713 | perf(gpu): hash before detile on write-watch texture refresh | 55f, 3552+, 444- |
| belobug | 299 | +551 | 2026-11-26 | loyodea | Preserve divergent-loop scalars across host waves | 101f, 48726+, 3032- |
| belobug | 317 | +552 | 2026-11-26 | adrianmjim | GPU: the directly indexed heaps test asks only what shader model 6.6 implies | 102f, 48849+, 3057- |
| belobug | 538 | +552 | 2026-11-27 | Ingenioeren | DualSense: read the HID detail path in a helper with synthetic tests | 101f, 48725+, 3040- |
| belobug | 582 | +102 | 2026-11-27 | valoudd | Document race-safe cache publication | 18f, 1121+, 211- |
| belobug | 589 | +551 | 2026-11-27 | Ingenioeren | GetProcAddress says the procedure is missing when a module of ours lacks it | 101f, 48689+, 3040- |
| belobug | 613 | +551 | 2026-11-27 | gugugugagaga123456 | A DualShock 4 is read like a DualSense | 101f, 48680+, 3040- |
| belobug | 641 | +179 | 2026-11-27 | valoudd | README: document DLSS resource-state diagnostics | 26f, 2111+, 231- |
| belobug | 649 | +551 | 2026-11-27 | StarSparkleNova | Build: AVX2 codegen and fat LTO for the CPU-bound layer | 102f, 48674+, 3040- |
| belobug | 656 | +201 | 2026-11-27 | valoudd | Document deterministic temporal jitter generation | 26f, 2725+, 231- |
| belobug | 663 | +202 | 2026-11-27 | valoudd | Document deterministic temporal jitter generation | 26f, 2725+, 231- |

## JÃ¡ na base (53)

avatarmanz#4, avatarmanz#5, avatarmanz#7, avatarmanz#9, avatarmanz#14, avatarmanz#17, avatarmanz#23, avatarmanz#24, avatarmanz#39, avatarmanz#63, avatarmanz#66, avatarmanz#69, avatarmanz#77, avatarmanz#78, avatarmanz#82, avatarmanz#89, avatarmanz#90, avatarmanz#104, avatarmanz#106, avatarmanz#117, avatarmanz#120, avatarmanz#121, avatarmanz#123, avatarmanz#127, avatarmanz#128, avatarmanz#130, avatarmanz#132, avatarmanz#137, avatarmanz#139, avatarmanz#140, avatarmanz#144, avatarmanz#147, belobug#286, belobug#288, belobug#290, belobug#294, belobug#295, belobug#303, belobug#316, belobug#324, belobug#325, belobug#326, belobug#327, belobug#328, belobug#330, belobug#332, belobug#336, belobug#340, belobug#343, belobug#347, belobug#348, belobug#351, belobug#354
