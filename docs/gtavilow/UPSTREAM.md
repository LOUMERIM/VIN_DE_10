# Triagem do upstream

Fontes: mirrors Forgejo de `Belobug/VIctory-Belobug-AMD` (branch `rx9070xt`) e
`avatarmanz/VIctory-7900XTX` (`main`) em gf.openbay.app. São mirrors read-only dos repos
privados do GitHub.
Totais em 2026-11-27: Belobug com 191 issues e 475 PRs; avatarmanz com 166 issues e 305 PRs.

**Os PRs estão todos locais** (`git fetch belobug avatarmanz` → `refs/pr/<fork>/<N>`). O índice
completo, gerado e classificado, está em [UPSTREAM-INDEX.md](UPSTREAM-INDEX.md): 780 PRs, 53 já na base,
727 abertos (191 sobre a linha antiga `belobug/main`). As issues foram lidas só na primeira página.

**Mais fontes (2026-11-28):** `dexnom` (github.com/DexNom/VIctory) e `nvidia` (github.com/trustno1-coder/VIctory-NVIDIA),
com os PRs locais em `refs/pr/dexnom/*` (178) e `refs/pr/nvidia/*` (604). O que cada uma tem e como procurar
está em [FONTES.md](FONTES.md).

Estados: `importar-P1`, `importar-P2`, `avaliar`, `descartar`, `importado <commit>`.
Classes: **mem** (baixa memória), **polaris** (sem mesh/Win10/lanes), **visual**, **perf**, **rt-high**, **disco**.

## Já mesclado
- `belobug/a-publier` (`4eb6cfdf`, 49 commits; PRs revisados pelo Belobug, entre eles #288 e #290,
  que vieram do teste na RX 580) → merge `df50554d` na `fase/1-unificacao`.

## Importados (cherry-pick -x, autor original preservado)

| PR | Commit(s) na GTAVILOW | Nota |
|---|---|---|
| avatarmanz#459 | `b327e392` | Agility (SM 6.7 na RX 580), mesh→compute, sampler spaces; ajustes em `4b27a6fe` |
| belobug#527 | `603b2e58` | avisa quando falta SM 6.6 |
| belobug#345 | → `10157780` | máscaras com lanes fora do EXEC (onda inteira) |
| belobug#268 | → `f3f43da4` | nomeia o programa wave64 que o host não roda |
| belobug#650 | `ea2ab15b` | lane do v_writelane |
| belobug#647 | `7e08664f` | saídas de loop escalares em wave32 |
| ~~avatarmanz#81~~ | revertido em `459a5604` | **quebrado no upstream**: `branches_around` devolve `(Vec, bool)` com `unsafe_loop` nunca atribuído, e os testes do próprio PR não compilam. É de hosts de 32 lanes; reimportar quando corrigirem |
| avatarmanz#277 | `f76e08e7` | testes: memória nova não herda o watch do endereço antigo |
| avatarmanz#342 | `1f3db64e` | testes: uma submissão por vez na suíte |

Conflitaram (ficam para resolver à mão): belobug#363 (`wave64_tests.rs`), belobug#366 (`lower.rs`,
`mod.rs`, `wave64_tests.rs`); os dois são de hosts de 32 lanes. Também avatarmanz#126 e #303.

### Lote B, memória (2026-11-28)

Limpos (cherry-pick direto): avatarmanz#271 `b5cd5850`, #255 `c6cec670`, #281 `8fa32946`, #285 `914dafa6`,
#198 `63b80ed1`, #327 `816e5662`, #293 `8ea01854`, #297 `515cf025`, #473 `bc9796c5` (membench),
#164 `db352287`, #421 → `e6bb2cc4` (`-LowMemory`) · belobug#373 `ce9cca17`, #374 `3dc3691a`, #394 `69540dda`,
#407 `7e5ab1b4`, #413 `4530a661`, #626 `1f95d768`, #537 `7525bb45`, #625 → `78a5b254`.

Mesclados à mão (o motivo está na mensagem de cada commit):
- belobug#372 `6dd1aaf1`: a struct `Pool` e o corte por tempo (`VICTORY_LIST_IDLE_TRIM_S`) sobre o
  `idle_most()` dinâmico da base (`VICTORY_LIST_POOL_MOST`); o `VICTORY_LIST_IDLE_MOST` do PR foi descartado.
- belobug#386 `da4d9679`: `room(memory, host_pressure)` preservando o `VICTORY_POOL_RECLAIM` e o `#285`.
- avatarmanz#468 `7109357e`: teste ao lado do #293.
- avatarmanz#476 `738a8f76`: faixa de RAM Calm/Watch/High + `let_go_idle` sobre a `Pool` do #372.
- Correções nossas: `08a1222d` (clippy em `pool.rs`), `23954cb4` (membench: memória privada pode cair).

Não importados: avatarmanz#119 (duplica o #285, que é opcional); belobug#512 (redefine
`card_bytes` como `backing_bytes` sobre o #468 e conflita com o `sweep_batch`; **precisa de rebase**);
avatarmanz#391 (conflito em `shadow.rs`); belobug#319 e #335 (pool de listas: sobreposição com
#372, #476 e #255; o comentário da base cita o #335 como causa de frames de 34 → 74–83 ms).

### Dos forks do GitHub (2026-11-28)
- nvidia `50c15a14` (readmet3xt-lab, "Write-combined title memory"): cherry-pick com três conflitos resolvidos à mão.
  Em `host.rs`, a linha de medição foi para o `meter_lines` da nossa base; em `watch.rs` e `xmem.rs` ficaram os dois
  blocos. Os switches vêm desligados.
- nvidia issue #1146 (cgz12345): o fallback de barycentrics, reescrito a partir da descrição (o código não está no
  `main` deles), com teste.
- nvidia PR #196 (Aggjeau): só o valor `VICTORY_CARD_ROOM_FOR_TARGETS_MB=1536` no perfil low; o código
  (`TEXTURE_SKIP_LEVELS`) ficou para avaliar.

## Fila de importação P1 (nesta ordem, um PR por commit, testes a cada lote)

**Lote A, Win10 + Polaris (caminho crítico):**
avatarmanz#165 (Agility exportado) → avatarmanz#426 (runtime do sistema sem D3D12Core.dll) →
belobug#527 (avisa quando falta SM 6.6) → avatarmanz#459 (Win10 + RDNA1: Agility, mesh→compute,
sampler spaces por estágio; confere a sobreposição com #20) → belobug#345 (máscaras com lanes fora do
EXEC em hosts que rodam a onda inteira: é o caso da RX 580, que roda wave64) → belobug#268 (nomeia o
programa wave64 que o host não roda) → belobug#650, #647, #363, #366 e avatarmanz#81 (correções wave32/wave64).

**Lote B, memória (pequenos e com switch primeiro):**
avatarmanz#271, #255, #281, #285, #119, #198, #327, #293 (= belobug#287), #297, #468 (= belobug#614),
#126, #303 · belobug#372, #373, #374, #386, #394, #407, #413, #626, #537, #625, #512 · avatarmanz#473
(membench) + #476 (pressure trim) · avatarmanz#164, #421, #391 · belobug#319/#335 (alocadores de listas sob demanda).

**Lote C, grandes (avaliar um por um, com medição):** belobug#480 (orçamentos adaptativos
de RAM/VRAM), avatarmanz#72, #180, #205, #212, #349 (VRAM e decommit; 2–7 mil linhas cada).

## Prioridade 1 (para o low)

| Fork | # | Título curto | Classe | Estado |
|---|---|---|---|---|
| avatarmanz | PR 476 | pressure trim: faixa de RAM (Calm/Watch/High), libera scratch e listas ociosas | mem | importar-P1 (tem conflitos) |
| avatarmanz | PR 474/473 | memory bench (546 → 0 MB) | mem | importar-P1 |
| avatarmanz | PR 421 | preset `-LowMemory` no launcher | mem | importar-P1 |
| avatarmanz | PR 281 | `VICTORY_WINDOW_PLAIN`: 7,7 → 6,1 GB compartilhados em 16 GB | mem | importar-P1 |
| avatarmanz | PR 255 / 271 | listas ociosas pela RAM; cópias liberadas não ficam 300 s | mem | importar-P1 |
| avatarmanz | PR 356 | páginas físicas sob demanda/em arquivo | mem | avaliar |
| avatarmanz | PR 72 / 349 / 468 | GC de VRAM por LRU; menos VRAM; contabilidade de texturas | mem | importar-P1 |
| avatarmanz | PR 20 / 459 / 165 | mesh→compute; Win10 + Agility SDK (SM 6.6) | polaris | importar-P1 |
| avatarmanz | issue 407 | reserva fixa de 3072 MB para render targets esconde texturas | mem | implementar (reserva proporcional) |
| avatarmanz | issue 458 | RX 5700 sem mesh: mundo falha com 0x80070057 | polaris | investigar na Fase 3 |
| avatarmanz | issue 465 | 16 GB: commit de 21,4 GB não basta; pagefile ≥ 40 GB resolve | mem | coberto por D-007 |
| Belobug | PR 386 / 394 / 372 | reclaim de upload sob pressão; switches para 32 GB; trim de listas ociosas | mem | importar-P1 |
| Belobug | PR 297 / 267 / 241 | páginas em arquivo; limitar workers com commit baixo; log de memória | mem | importar-P1 |
| Belobug | PR 223 / 161 | evicção de VRAM e fragmentação; cópia acima de metade do orçamento | mem | importar-P1 |
| Belobug | PR 306 | `-Vram8GB` (RDNA2 de 8 GB) | mem | avaliar (base para `-Vram4GB`) |
| Belobug | PR 44 / 360 | Agility SDK no Win10 | polaris | importar-P1 |
| Belobug | issue 632 | `-LowVram`: teto de 85 % do orçamento (RTX 3050 8 GB, 16 GB) | mem | avaliar |
| Belobug | issue 304 | RX 580: SM 6.7, sem mesh, 64 lanes; testes passam | polaris | referência |
| Belobug | issue 600 | 16 GB + RX 7700 XT: OOM 0x8007000E, 0,6 fps | mem | referência |

## Prioridade 2

| Fork | # | Título curto | Classe | Estado |
|---|---|---|---|---|
| avatarmanz | issue 422 | cache de arquivos dos pacotes (boot de 35 → 22 s) | disco | avaliar (custa RAM) |
| avatarmanz | issue 411 | BCPack BC7: rotação de canal errada | visual | importar-P2 |
| avatarmanz | issue 424 / Belobug PR 647 | programas de 32 lanes e saídas de loop wave32 | polaris/visual | importar-P2 |
| Belobug | issue 445 | sol preto (HDR/NaN), tom rosa com TEXTURE_NO_WAIT | visual | investigar |
| Belobug | PR 649 | build AVX2/fat-LTO | perf | avaliar |
| Belobug | PR 664 / 654 | barreiras de GPU; hazards de cópias placed | visual | avaliar |
| avatarmanz | issue 445 | RX 6800 XT: TDR 0x887A0007 em 1–8 min | estabilidade | acompanhar |

## Ainda não lido
Todas as páginas ≥ 2 das listas. Itens anotados para abrir: avatarmanz #467, #464, #418, #411,
#406, #400, #424, #425, #442, #462/#471/#477 ("All Crashes Fix"); Belobug #639, #640, #592, #597,
#594, #648, #665, #627/#645 (guias).
