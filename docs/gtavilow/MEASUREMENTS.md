# Medições

Uma linha por rodada. Cena padrão: rua da cidade, 270 s (parado → andando → girando a câmera).
Os CSVs brutos do memwatch ficam em `D:\gtavilow-data\runs\<data>-<commit>\`.

## Nossas rodadas (RX 580 8 GB, Ryzen 5 4500, 16 GB)

| Data | Commit | Perfil | Cena | fps méd. | 1% low | p95 ms | CPU sub ms | GPU ms | Privado GB | Commit pico GB | VRAM GB | Obs. |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-28 07:09 | `ef8d1f61` | low | início | – | – | – | – | – | 5,0 | – | 0,2 | **sem Agility** (pasta da sandbox, D-013): 0xC0000005 em `victory-image+0xb5a5f8` após 186 frames |
| 2026-11-28 07:14 | `4bf17ac0` | low | intro/menu → carga do mundo | ~23 | – | ~43 | – | – | 6,5–7,6 → 9,4 | – | 1,2 → 1,9 | 2m45s estável; ao carregar o mundo: "host command list did not close (0x80070057)", igual ao #458 |
| 2026-11-28 07:24 | `fededce2` | low + D3D12Debug | idem | 20–24 → 11 (debug) | – | – | – | – | – | – | – | debug layer nomeou os defeitos abaixo |
| 2026-11-28 11:25 | `5508639f` | low + D3D12Debug | intro/menu → carga do mundo | ~13,7 (debug; 1751 frames em 128 s) | – | – | – | – | 4,2 → 15,3 | – | 3,35 (+5,45 compartilhada) | **"did not close" sumiu.** Crash do título 2m14s depois: escrita em 0x0 em `+0x23cf683` (pilha `+0x2215c35`, `+0x2215eca`), RAM livre 0,4–1 GB |
| 2026-11-28 11:30 | `5508639f` | idem | idem | – (frame 1288) | – | – | – | – | 16,4 | – | 3,5 (+5,6 compartilhada) | **mesmo crash, mesmos registradores**: determinístico. O processo fica "Não respondendo" depois |

| 2026-11-28 12:29 | `82376a34` | low (sem debug), POKE do watchdog | intro → carga do mundo | (frames 2649 → 2699 em 7 min de carga) | – | – | – | – | 4,0 → 19,0 | – | 4,6 (+**7,68 compartilhada, teto 7,46**) | **o watchdog não matou mais**; o fallback de barycentrics derrubou as recusas do fallback de mesh de 106 para 9 (325 recusados no total, quase todos wave32). Morreu aos 9m48s: `no upload buffer 0x8007000E` aos milhares, porque a RAM compartilhada com a placa passou do teto. Janelas 3,48 GB e cópias 4,35 GB, com 2,8 GB da VRAM livres |

| 2026-11-28 13:01 | `4f3e47e4` | low + janelas na VRAM sem cópia | intro → carga do mundo | (frames 2924 → 3018 em 16 min) | – | – | – | – | 4,1 → 20,4 | – | **6,4** (+6,4 compartilhada) | **nenhuma falha de memória, vivo aos 20 min**; 1,82 GB de janelas na VRAM sem cópia (as outras ~1,3 GB não couberam com a placa a 87%). Travado por paginação: 0,2–0,6 GB de RAM livre, o working set chegou a ser despejado. **10,2 GB dos 20 GB privados eram páginas write-combined**, com 1818 listas vivas |

| 2026-11-28 13:39 | `f8816d90` | low + trim de allocators | intro → carga do mundo | (frames 1680 → 1806 em 7,5 min) | – | – | – | – | 4,0 → 20,8 | – | 6,6 (+6,9 compartilhada) | o trim trocou **9086 allocators e o write-combined não mexeu** (11,2 GB): a hipótese dos allocators estava errada. `scripts\wsmap.ps1` com o jogo travado: ver abaixo |

| 2026-11-28 15:28 | `5da7eb25` | low (sem trim), log de quem cria uploads | intro → carga do mundo | (frames 2753 → 2821 em 3 min de carga) | – | – | – | – | 3,8 → 19,5 | – | 6,4 (+5,9 compartilhada) | sem falha nem recusa de upload; travado por paginação de novo (RAM livre 0,3–0,8 GB). **Quem cria os uploads: o staging de cada textura** (`texture.rs:1944`), porque o `-LowMemory` desliga o pool. Ver abaixo |

| 2026-11-28 16:01 | `293fc69a` | low + staging no pool | intro → carga do mundo | (frames 1553 → 1722 em 9 min de carga) | – | – | – | – | 3,8 → 20,6 | – | 6,4 (+6,9 compartilhada) | **o staging por textura sumiu do log** (28 blocos de 64 MB no lugar de 12 820 buffers), mas a carga travou igual: o gargalo não era ele. Ver abaixo |

| 2026-11-28 16:23 | `50930713` | low + texturas de 512 | intro → carga do mundo | (frames 2014 → 2085 em 3 min de carga) | – | – | – | – | 3,8 → 20,0 | – | 6,2 (+6,8 compartilhada) | **o limite de 512 não mudou nada**: texturas do host em 3,06 GB (12 571, ~180 KB cada), como antes. Revertido. Ver abaixo |

| 2026-11-28 16:42 | `b97fe3d7` | low + envio sem dobrar | intro → carga do mundo | (frames ~2580 → 2611 em 1 min de carga; ~7,5 s por frame) | – | – | – | – | 3,8 → 18,6 | – | (+5,9 compartilhada) | memória de envio: 11 buffers e 1,6 GB (antes 5 e 2,3 GB). Wsmap no menu e na carga (abaixo). **~140 mil page faults por frame** na carga |

| 2026-11-28 18:16 | `b97fe3d7` | low + bury lag 16 | intro → carga do mundo | (frames ~1760 → 1900 em 6 min de carga; ~7 s por frame) | – | – | – | – | 4,1 → 19,5 | – | 6,4 (+5,9 compartilhada) | listas: 688 no menu e ~1 250 na carga (eram 824 e 1 627). Blocos de 32 MB: 34 e 196 (eram 39 e 189). **~400 mil page faults por frame.** Sem perda de device |

| 2026-11-28 19:56 | `dcc03a34` | low + seções de 16 MiB + listas do host tardias | intro → carga do mundo | (carga 2,2× mais rápida: 232 frames em 241 s, contra 182 em 420 s; uma janela de 10 fps) | – | – | – | – | 4,1 → 19,0 | – | 6,4 (+5,2 compartilhada) | **kernel por frame 1–3 s (era 4–19 s), page faults 50–160 mil (eram 200–700 mil)**. Listas 1 000–1 100. Sem perda de device nem falha de mapeamento |

| 2026-11-28 20:16 | `3f94da05` | low + seções + listas tardias + bury lag 16 | intro → carga do mundo (14 min) | (frame ~2 900 aos 13 min; 0,4–1,2 fps na carga) | – | – | – | – | 4,1 → 19,2 | – | 6,5 (+5,4 compartilhada) | **cópias do host não são WC** (16 384 buffers, 8,4 GB, nenhum WC). **Perda de device aos 14 min: `887A0006` (DEVICE_HUNG)** numa barreira depois de um draw |

| 2026-11-28 20:53 | `5036360c` | low + seções + listas tardias (bury lag 64) | intro → carga do mundo (5 min) | (frame ~3 130 aos 5 min) | – | – | – | – | 4,1 → 19,5 | – | 6,0 (+6,6 compartilhada) | **a GPU travou de novo, no mesmo ponto** (barreira depois de dois draws, mesmos pipelines). Blocos de 32 MB do driver: 89 % zeros. 4 978 listas criadas em 4 min |

| 2026-11-28 22:11 (lote `base`) | `84bcd0d3` | low | ficou no menu os 12 min (os Enter aos 50–80 s não o iniciaram) | – | – | – | – | – | – | – | – | rodada sem valor; as entradas seguintes apertam Enter de 10 em 10 s dos 40 aos 240 s |
| 2026-11-28 22:23 (lote `skip-b956`) | `84bcd0d3` | low + vertex shader `b95600c5598bb116` pulado | carga do mundo (12 min, fechada pelo lote) | (frame 3 035) | – | – | – | – | – | – | (+6,4 compartilhada) | **8,8 min depois da estreia do pipeline suspeito sem travar**. O pulo descarta o draw inteiro, então não separa vertex de pixel |
| 2026-11-28 22:36 (lote `book-k`) | `84bcd0d3` | low + pixel shader pulado + `VICTORY_PIPELINE_BOOK=1` | carga do mundo (12 min) | (frame 2 492) | – | – | – | – | – | – | (+6,55 compartilhada) | sem travar; gravou `known-shaders.bin` (19 104 shaders, 199 MB, no cache, fora do repo) |
| 2026-11-28 21:58 (lote `skip-c3878`) | `84bcd0d3` | low (bury lag 16, seções) + shader `c3878e7eee5ae6e5` pulado | intro → carga do mundo (12 min, fechada pelo lote) | (frame 2 595 aos 240 s → 2 824 aos 600 s; 0,6–1,3 fps) | – | – | – | – | – | – | 6,1–6,4 (+6,5–6,96 compartilhada) | **9 min depois da estreia do suspeito sem travar a GPU**, sem falta de memória. 25 414 listas do host criadas |
| 2026-11-28 21:32 | `dc7ede4f` | low + seções (bury lag 64, pool padrão) + shader `c3878e7eee5ae6e5` pulado | intro → carga do mundo (5,6 min) | (frame 2 133) | – | – | – | – | – | – | (+7,7 compartilhada, acima do orçamento) | **sem memória de novo** (`0x8007000E`), agora com o pool no padrão: com o bury lag em 64 são ~1 740 listas vivas. O shader pulado: **158 s depois da estreia do suspeito sem travar a GPU** (antes vinha em 47–95 s) |
| 2026-11-28 21:20 | `e6e65a7b` | low + seções + pool de listas fixo em 512 + shader `c3878e7eee5ae6e5` pulado | intro → carga do mundo (3 min) | (frame 1 808) | – | – | – | – | – | – | (+7,7 compartilhada, acima do orçamento de 7,46) | **sem memória:** uma lista não fechou (`0x8007000E`) e não houve lista nova. 2 098 listas criadas. O teste do shader ficou inconclusivo (o jogo morreu 20 s depois de ele estrear) |

### Lote da madrugada de 2026-11-28: testes de memória (todos com o draw suspeito pulado)

Medida: frames que a carga do mundo anda nos seus primeiros 8 min (a carga começa quando a memória compartilhada passa de
3 GB), e a memória compartilhada com a placa nesse trecho (orçamento de 7,46 GB).

| Rodada | Mudança | Frames em 8 min | Compartilhada média / pico | Fim |
|---|---|---|---|---|
| 21:58 `skip-c3878` | controle | 291 | 6,49 / 7,00 GB | fechada pelo lote |
| 22:23 `skip-b956` | controle | 446 | 6,07 / 7,10 GB | fechada pelo lote |
| 22:36 `book-k` | controle (+ livro de pipelines) | 325 | 6,30 / 7,24 GB | fechada pelo lote |
| 23:09 `skip-stage32-k` | staging 64 → 32 MB por frame | 396 | 6,15 / 7,03 GB | fechada pelo lote |
| 22:48 `skip-send256-k` | envio guardado 768 → 256 MB | **535** | 6,06 / **6,75 GB** | fechada pelo lote |
| 23:21 `skip-send256-k2` | idem, repetição | **473** | 6,28 / **6,64 GB** | fechada pelo lote |
| 23:40 `skip-send0-k` | nenhum envio guardado | **773** | **5,75 / 6,44 GB** | fechada pelo lote |
| 23:58 `skip-send0-k2` | idem, repetição | **756** | **5,66 / 6,50 GB** | fechada pelo lote |
| 23:34 `skip-ctrl-k` | controle (envio 768) | – | pico **7,45 GB** | **lista não fechou aos 356 s** (`0x80004005`, memória no limite) |
| 23:03 `skip-pool96-k` | pool de listas fixo em 96 | – | pico 7,16 GB | **sem memória aos 5,5 min** (`0x8007000E`) |

- **Envio guardado:** 768 → 291–446 frames (e um controle sem memória), 256 → 535 e 473, **0 → 773 e 756**, com o pico da
  memória compartilhada caindo de 7,0–7,45 para 6,44–6,50 GB. Sem sobra, cada envio cria o seu buffer (11 423 em 12 min,
  97,6 GB no total), e isso custa menos que paginar. O perfil low fica com `VICTORY_SEND_SPARE_MB=0`.
- **Staging em 32 MB:** dentro da faixa dos controles. Fica no padrão.
- **Pool de listas em 96:** esgota a memória compartilhada, como o de 512. O rodízio de listas é o preço de caber.

### Tarde de 2026-12-01: a varredura na thread que envia, e o cache da AMD visto da sandbox

**A thread que envia, nas rodadas da noite** (linhas "preparing per frame" e "the card's clock per frame" de
`20261201-000509`, `-004233`, `-013225`, no mundo): a placa fica parada 280–350 ms por quadro atrás dela. Nos intervalos do
log sem varredura ela trabalha ~110–120 ms; nos com uma (no máximo uma por segundo; as amostras do memwatch saíram a cada
2–3 s), 340–540 ms, e a parte "the heaps' records and what is swept" vai de 0,1 a 250–420 ms (uma vez 1 252 ms).

**Custo de uma volta de `VirtualQuery` pelo espaço de endereços** (o que a amostra do memwatch faz, fora do jogo, com o
`victory warm` rodando ao lado): 1 658 regiões em 5,6 ms; 11 661 (10 000 views de 64 KiB) em 16–18 ms; 41 661 (40 000
views) em 61 ms, ~1,5 µs por região. O título tem ~36 000 views, além das do driver e do runtime: estimativa de 100–200 ms
por amostra, mais os `HeapSummary`. A linha nova "the sweep since the last line" mede de verdade.

**O cache de shaders da AMD não é gravado por processos da sandbox do agente.** Com `%LOCALAPPDATA%\AMD\DxcCache` vazio
(o usuário apagou), `victory warm --used` fez 2 769 pipelines em 476 s (mediana 272 ms, p90 5,7 s, o mais longo 9,35 s) e a
pasta ficou com 0 arquivos; 35 testes do tradutor na placa também não gravaram nada. A sandbox consegue criar arquivos
nessa pasta, e o driver (31.0.21923.1000, sem o AMD Software, sem valor de cache no registro) não grava. Então o `warm`
feito pelo agente nunca encheu esse cache, e a conclusão de que "o driver da RX 580 compila de novo em cada processo"
(comentário do `--library` no `warm.rs`) pode ter vindo disso. Falta ver se o jogo, fora da sandbox, grava: olhar o
tamanho da pasta depois da primeira rodada.

- O pipeline `0743af21…` passou de novo do limite de 180 s do `warm` (148 s sozinho, mais com 8 processos) e voltou ao
  `warm-bad.txt`, que as rodadas pulam. O limite foi para 600 s e a entrada foi tirada.

### Lote da manhã de 2026-12-01 (06:20–): a imagem 3D, e a fila de compilação

**A cena 3D aparece** desde a primeira rodada (`p256wc-k`, fotos do usuário: o pátio da prisão ao pôr do sol, a árvore, a
dica de jogo), com o passe `c3878e7eee5ae6e5` ainda pulado: a tela preta vinha do pós-processamento recusado (D-034).

| Rodada | O que mudou | Frames em 8 min | fps no mundo (6–11 min) | Fim |
|---|---|---|---|---|
| `p256wc-k` | perfil novo (256 MiB, `WC_NO_BACK`, D-033/D-034) | 423 | 0,90 | fechada pelo lote |
| `bvhskip-k` / `k2` | `VICTORY_BVH_SKIP=1` | 480 / 451 | 0,99 / 0,91 | fechadas pelo lote |
| `simul-k` | `VICTORY_TARGETS_SIMULTANEOUS=1` (passe pulado) | 465 | 0,92 | fechada pelo lote |
| `nowide-k` | `VICTORY_WAVE_WIDE=0` (359 pipelines recusados de novo) | 427 | 0,93 | fechada pelo lote |
| `lod-k` | LOD do título nos globais (`VICTORY_POKE`) | 500 | 1,08 | fechada pelo lote |
| `lod-k2` | o mesmo | – | – | lista não fechou (`0x80004005`) aos 93 s, na introdução |
| `c3878-new-k` | o passe desenhado | – | – | lista não fechou aos ~95 s, na introdução (o passe nem chegou) |
| `simul-c3878-k` | o passe + alvos sem compressão | – | – | GPU travada (`887A0006`) 49 s depois do 1º draw do passe |
| `debug-close-k` | debug layer | 356 | 0,80 | fechada pelo lote, sem falha |
| `simul-c3878-k2` | o passe + alvos sem compressão | – | – | fechada pelo lote: 8 min depois do 1º draw sem travar |
| `skip5-k` / `k2` | 5 compute usados na introdução pulados | 455 / 475 | 0,94 / 0,95 | fechadas pelo lote |

- **Todas a ~1 fps (a noite fez 3,2–4,4), também com a mudança das ondas desligada:** o jogo compila ~1 400 pipelines
  durante cada rodada (~60 por minuto, ~800 ainda na fila aos 12 min, ~600 draws por quadro pulados). O cache de shaders
  da AMD parou de gravar em 30/11 21:13, cheio a 1,69 GB; os pipelines de antes estavam nele, os de hoje (a chave das
  traduções mudou) não. Nem a biblioteca de pipelines evita a compilação neste driver (`warm --library`: 278 carregados
  dela numa segunda passada em 190 s). Remédio: o usuário redefinir o cache de shader no AMD Software.
- O pulo do construtor de BVH, os alvos sem compressão e o LOD ficam na variação enquanto a fila domina.
- **Lista que não fecha na introdução** (~95 s, `0x80004005`, memória compartilhada em 1,4 GB): 2 de 8 rodadas, sem culpado.
  Cinco programas compute usados pela primeira vez logo antes não são a causa sozinhos (outras rodadas os usaram, até
  no mesmo quadro, sem falhar). A debug layer, que deixa tudo mais lento, não a reproduziu; acusou só transições com o
  estado "antes" errado (texturas 1280×720 R8 e 768×768 R16), que parecem antigas.
- **O passe com `TdrDelay=10`:** com e sem alvos sem compressão, metade das rodadas trava ~49 s depois do 1º draw e
  metade passa de 8 min. Não é o DCC.
- O `warm` dava o pipeline de 148 s como travado (limite de 180 s na primeira vez) e as rodadas o pulavam; tirado do
  `warm-bad.txt`.

### `victory warm --used` na RX 580 (2026-12-01, 03:00–04:30): de 407 pipelines recusados a 0

Os 2 745 pipelines que as rodadas já desenharam (o livro de pipelines de 2026-11-28), feitos na placa sem o jogo:

| Build | Sem pipeline do host | Motivos (debug layer) |
|---|---|---|
| antes (e com só o D-033) | 407 | 385 compute wave32 de várias ondas, 21 rasterização conservadora, 1 alvo R8_UINT com blending |
| + rasterização conservadora | 386 | 385 wave32, 1 blending |
| + `Pad` e a largura mínima na chave do cache | 1 | 1 blending |
| + blending em alvo inteiro no mesh emulado | **0** | – |

Com só o D-033, o resultado não mudou: o cache servia as traduções antigas (D-034).

Com o build final, um dos pipelines antes recusados, o 51019 (`compute 39f0e9aeb156a61c`), leva **148 s** no compilador
da AMD (o `warm` o dá como travado aos 180 s na primeira vez). Feito pelo `warm`, ele fica no cache de disco do driver; no
jogo, sem esse cache, o dispatch dele é pulado até ficar pronto, mas o victory-amd#49 viu um compilador travado acabar
em TDR. Antes da primeira rodada com o build novo: `victory shaders` (feito nesta madrugada: 25 761 shaders, 204 s) e
`victory warm --used` (feito).

`victory warm` de todos os 83 560 pipelines do livro (04:21–04:58, 8 processos): 80 809 feitos, 3 sem pipeline do host, e
**6 derrubaram o compilador da AMD** (`0xc0000005`, pipelines 77189–77455; nenhum entre os usados). Eles ficam em
`warm-bad.txt`, que as rodadas leem e pulam enquanto a impressão digital (tradução e driver) for a mesma; nenhum switch do
perfil low entra nela. O C: ficou com 29 GB livres.

### Tradutor como para uma placa só de ondas de 64, testes de GPU na RX 580 (2026-12-01, 02:20)

`VICTORY_TEST_MIN_WAVE=64 cargo test -p victory-shader --lib -- --test-threads=1` (com `VICTORY_D3D12_AGILITY`): antes,
18 testes pulavam a RX 580 porque o programa declarava `WaveSize(32)`. Com grupos de uma onda inteira em `WaveSize(64)` e o
`v_readlane_b32` dando a volta, 13 deles rodam e acertam; sobram 5 pulados (grupos parciais ou de várias ondas, ainda
recusados). Uma versão que alargava também grupos parciais errou uma soma de onda inteira de 4 lanes (11 × 1,25 em vez de
4 × 1,25: lanes ausentes devolvem lixo na GCN) e foi descartada. Linha de base no jogo: 385 programas compute recusados
na `base-k3`.

### Lote da madrugada de 2026-12-01 (23:02–01:48): seções de 256 MiB, `WC_NO_BACK`, o "no lugar" e o passe com `TdrDelay=10`

| Rodada | O que mudou | Frames em 8 min | fps no mundo (6–11 min) | Compartilhada média / pico |
|---|---|---|---|---|
| `base-k3` | perfil de 2026-11-30 (seções de 16 MiB) | 1 070 | 3,16 | 5 469 / 6 445 MB |
| `sec64-k` | seções de 64 MiB | 1 101 | 3,36 | 5 400 / 6 157 MB |
| `sec256-k` / `k2` | seções de 256 MiB | 1 210 / 1 168 | 3,39 / 3,37 | 5 488–5 594 / 6 379–6 468 MB |
| `wcnoback-k` / `k2` | `VICTORY_WC_NO_BACK=1` | 1 139 / 1 361 | 3,50 / 4,23 | 5 140–5 373 / 6 078–6 342 MB |
| `inplace-view-k` / `k2` | `VICTORY_INPLACE=1` + `VICTORY_INPLACE_VIEW=1` | 966 / 851 | 2,74 / 2,59 | 5 613–5 691 / 6 367–6 789 MB |
| `sec256-wc-k` / `k2` / `k3` | 256 MiB + `WC_NO_BACK` | 1 138 / 1 437 / 1 156 | 3,42 / 4,43 / 3,50 | 4 457–5 575 / 5 388–6 776 MB |
| `sec512-wc-k` | 512 MiB + `WC_NO_BACK` | 1 046 | 3,22 | 5 485 / 6 289 MB |
| `tdr10-c3878-k` | o passe desenhado, `TdrDelay=10` | 925 | 3,16 | 5 963 / 7 254 MB |
| `tdr10-c3878-k2` | o mesmo, com 256 MiB + `WC_NO_BACK` | – | – | perda de device (`887A0006`) 48 s depois do 1º draw |

- **Seções de 256 MiB e `WC_NO_BACK` entram no perfil** (D-030, D-031). As duas rodadas mais rápidas (`wcnoback-k2`,
  `sec256-wc-k2`) tiveram a VRAM própria acima do orçamento (7,49–7,58 de 7,37 GB) e a compartilhada mais baixa.
- **O "no lugar" custa ~15–20 %** e a memória de view não entra nele: 0 janelas de view posicionadas (D-032).
- **O passe que trava com `TdrDelay=10`:** uma rodada desenhou o passe por 9,5 min sem perder o device; a seguinte travou
  em 48 s, com o mesmo `887A0006` de antes. Antes (2 s) toda rodada travava em 40 s–2 min. Parte era o limite do Windows,
  mas há uma trava de verdade, intermitente. Próximo teste: `VICTORY_TARGETS_SIMULTANEOUS=1` (alvos sem compressão).
- O lote das 22:39 não rodou (o `-Exe` era um modelo); as entradas voltaram ao plano.

### Memória de view no lugar, na RX 580 sem o jogo (2026-11-30, 22:50)

- `card_view_memory_in_place_through_a_region`: uma seção reservada com uma view do título registrada; dois buffers do
  título posicionados no heap único do trecho (aberto numa view nossa); a placa lê os bytes do título e a escrita dela
  aparece no endereço do título. Depois de o título "mapear outras páginas" ali, a região é esquecida e a view nossa fica
  mapeada até os buffers sumirem; aí é desmapeada.
- Na sonda: **desmapear a nossa view com um heap aberto nela é recusado** (`UnmapViewOfFile`, erro 87). O Windows não a tira
  de baixo da placa, então tentar de novo mais tarde é seguro.

### Sonda do "no lugar" na RX 580, sem o jogo (2026-11-30, noite): a seção reservada abre por uma view

Teste novo `inplace::tests::card_probe` (ignorado; `--ignored --nocapture` com `VICTORY_D3D12_AGILITY` apontando para o
Agility, sem o qual o Windows 10 não tem `ID3D12Device13`). Ele roda a mesma sonda do `VICTORY_INPLACE_PROBE=1` com um caso
novo: uma seção feita com `SEC_RESERVE`, como o `xmem` faz o pool de páginas, com 8 páginas committed pela view do título
num placeholder.
- Pelo handle (`OpenExistingHeapFromFileMapping`) continua recusada (`0x80070057`).
- **Por uma view nossa da seção inteira, só o trecho committed (`OpenExistingHeapFromAddress1`): abre.** A placa lê os
  bytes que o título escreveu e o título lê o que a placa escreveu; com a view do título protegida (a guarda do
  `watch.rs`) a placa escreve igual; com a view do título desmapeada, a escrita da placa aparece na nossa view.
- **A própria view do título também abre.** Um trecho que inclui páginas não committed é recusado (`0x80070057`).
- Custos iguais aos da rodada `inplace-probe-k`: abrir 64 MB leva 8–17 ms, e a placa lê 64 MB em 6,1 ms.

Conclusão: a frente 2 não precisa fazer as seções committed. Basta o estágio 1 (`inplace.rs`) aceitar memória de view
por uma view nossa de cada trecho de seção, como o nvidia PR #2538 faz (`SectionView`, `beside`). Cuidados: um heap por
trecho de uma seção (as cópias que cruzam seções ficam de fora; seções maiores ajudam) e só páginas committed.

### `note-cb-k2` (2026-11-29, 21:54): os samplers do passe que trava são válidos

O pixel shader `c3878e7eee5ae6e5` busca os dois samplers no heap pelos campos `.y` e `.z` da linha 25 do constant buffer
de 448 bytes (os 28 bits de baixo, limitados a 2047; desmontagem em `D:\gtavilow-data\suspect`, fora do repo). Nos três
draws registrados a linha 25 é `0, 5, 0, 0`: **os samplers são os slots 5 e 0, dentro dos 128 do heap do título, e os dois
têm registro válido** (a marca da camada com os registros 0x1a e 0x13). A hipótese do sampler não preenchido ou fora do
heap cai. As texturas vêm do heap de views por `(base + 32/64/96/128) / 32`, e o constant buffer por `+160`. A linha 27
muda a cada quadro (`0, ffffffff, 0x38, 0x1e72`: provavelmente um contador e uma semente) e não é índice. Sobram as
texturas: a 1920×1080 R11G11B10 que é render target lida pelo heap (as texturas lidas por índice não passam pelas
transições de estado da camada; na AMD um alvo comprimido lido sem descompressão é suspeito) e as duas 1×1 e a BC7
4096×512 que são views posicionadas. O DRED não ter visto page fault não prova nada se a Polaris não informa page fault.

### Lote de 2026-11-29, 21:37–21:51: o estágio 1 do "no lugar" cobre pouco

- **`inplace1-k` (`VICTORY_INPLACE=1`):** 79 janelas de memória do título (388 MB) lidas pela placa no lugar, sem cópia,
  refresh nem cópia de volta, e nenhuma recusada pelo host. **1 016 ficaram de fora por serem memória de view** (as seções
  do `xmem`, hoje reservadas, que a sonda mostrou que o host recusa) ou memória privada não committed inteira. 879 frames
  nos primeiros 8 min e 2,48 fps no mundo, dentro da variação (763–1 180; 2,27–3,43). Sem erro. Para o "no lugar" valer
  para a maior parte da memória do título, as seções têm de ser committed.
- **`note-cb-k`:** a janela foi fechada aos 2 min (`window closed`), antes de o passe que trava aparecer. Volta como
  `note-cb-k2`.

### Lotes de 2026-11-29, 20:12–21:34: o pool confirmado, o passe que trava, e a placa lê a memória do título no lugar

| Rodada | O que mudou | Frames em 8 min | fps no mundo (6–11 min) | Compartilhada média / pico |
|---|---|---|---|---|
| `fox-k2` | portes do foxhound (D-029) | 1 054 | 3,32 | 5 338 / 6 096 MB |
| `fox-noroom-k` | só o pool de preludes | 1 049 | 2,92 | 5 322 / 6 684 MB |
| `inplace-probe-k` | a sonda do "no lugar" | 962 | 2,86 | 5 407 / 6 467 MB |
| `amdum5-k` | 5 switches do AMD-UM (`STORE_BESIDE`, `COPY_BESIDE`, `ASK_NORESET`, `PORT_GUARD`, `PORT_JOURNAL`) | 1 107 | 3,25 | 5 182 / 6 373 MB |
| (antes) `profile8-k` / `long30-k` | sem os portes | 1 180 / 922 | 3,43 / 2,94 | 5 664–5 978 / 6 403–6 539 MB |

- **O pool de preludes fica:** fps na mesma faixa, e a compartilhada ~0,4–0,7 GB mais baixa em todas as rodadas com ele.
- **`VICTORY_ROOM_REAL` nunca disparou.** Os 5 switches do AMD-UM rodaram limpos e ficaram dentro da variação.
- **A sonda (`VICTORY_INPLACE_PROBE=1`): a RX 580 no Windows 10 lê e escreve a memória do título no lugar.** O dispositivo
  tem `ID3D12Device3` e `ID3D12Device13`, heap tier 2. A memória privada aberta inteira (`OpenExistingHeapFromAddress`) e
  em parte (`...Address1`) dá certo: a GPU lê o que a CPU escreveu sem chamada nenhuma no meio, e a CPU lê o que a GPU
  escreveu. Uma seção committed (`OpenExistingHeapFromFileMapping`) também dá, mesmo com a view protegida ou desmapeada.
  Uma seção reservada, como o pool de páginas é hoje, é recusada (`0x80070057`). Custo: abrir 64 MB leva 12–22 ms, e a
  placa lê esses 64 MB em 6,3 ms (a mesma coisa que de um buffer compartilhado de hoje). Com o heap aberto, o título não
  pode proteger nem descommitar páginas dentro dele.
- **O passe que trava (`note-heaps-k`, 20:37):** o draw tem um heap de samplers de 128 slots ligado, e o alvo (1920×1080
  f24) não é a textura lida (f26). A placa caiu 43 s depois do primeiro draw e ficou em erro 22 até reiniciar o PC.
- **Com GPU-based validation (`gbv-c3878-k`) o jogo anda devagar demais:** frame 1 207 em 520 s, e o passe vem perto do
  frame 3 000. Ele não foi alcançado. A GBV acusou, em outros draws, um descritor SRV onde o shader espera um CBV (índice 3
  do heap, pixel shader).

### Rodada `fox-k` de 2026-11-29, 19:50: os portes do foxhound (D-029), e o jogo já está no mundo

**O usuário viu a tela nessa rodada:** a cena 3D está preta, mas a interface, o menu de pausa e as marcações de objetos
aparecem. Então o jogo chega ao mundo, e os ~3 fps planos das rodadas longas são de jogo, não de carga. A tela preta vem
do passe de tela cheia pulado (D-027): ele é o que compõe a imagem 3D na tela. A interface vem num plano à parte.

| Do minuto 6 ao 16 | `long30-k` (18:51) | `fox-k` (19:50) |
|---|---|---|
| fps médio | 3,00 | 2,31 |
| Privada média | 20 595 MB | **19 670 MB** |
| Compartilhada média | 5 982 MB | **5 218 MB** |
| VRAM própria média | 7 016 MB | 6 903 MB |
| RAM livre média | 911 MB | **1 362 MB** |
| Preludes | ~13 300 feitos, ~1 por lista | **111 feitos, 94 vivos** |

- O pool de preludes funciona: 111 preludes para 19 600 listas. A memória cai ~0,9 GB na privada e ~0,8 GB na compartilhada.
  O "cresceu enquanto as listas eram feitas" continua em 10,3 GB, então a maior parte desse número não era de preludes.
- `VICTORY_ROOM_REAL` não disparou nenhuma vez.
- O fps caiu (2,31 contra 3,00; 763 frames nos primeiros 8 min de carga, contra 922 e 1 180), mas nessa rodada o usuário
  abriu menus e mexeu no jogo, e a variação entre rodadas já é grande. Falta `fox-k2` para separar.
- O usuário fechou a janela aos 18 min.

### Rodada longa de 2026-11-29, 18:51 (`long30-k`): a carga para em ~3 fps

Perfil low completo (bury lag 8, nenhum envio guardado, passe que trava pulado), lote com `-Minutes 30`. Fechada pelo usuário
aos 16,6 min (o log diz `window closed`); nenhuma perda de device, nenhuma lista que não fechou.

| Minuto | 0 | 1 | 2 | 3–4 | 5 | 6–16 |
|---|---|---|---|---|---|---|
| fps | 20,6 | 10,5 | 1,3 | 0,7 | 1,1 | **2,5–3,3, plano** |
| Compartilhada média (GB) | 1,07 | 1,50 | 3,90 | 6,15–6,22 | 5,90 | 5,95–6,01 |

- 922 frames nos primeiros 8 min de carga (a linha de base `profile8-k` deu 1 180: dentro da variação).
- **Do minuto 6 ao 16, tudo fica parado:** memória compartilhada em ~6,0 GB (pico de 6,54 GB, longe dos 7,46), privada em
  ~20,8 GB, RAM livre entre 0,3 e 1,1 GB, ~1 218 listas vivas. Não há vazamento nessa fase. **A VRAM está cheia**: 7,2 de
  7,37 GB, e o log avisa que texturas buscadas por índice esperam por falta de espaço na placa.
- O frame de ~330 ms se espalha pelo nosso trabalho: tradução das listas 350 ms somados em todas as threads, passe pelas
  views do heap 47 + 29 ms, registros do heap 48 ms (23 ms esperados), cópias de volta 72 ms, snapshots 24 ms, cópias na
  memória da placa 31 ms. A placa fica 48 ms por frame sem nada nosso na fila.

### Lote da madrugada de 2026-11-29: o perfil novo (sem envio guardado, passe que trava pulado)

| Rodada | Mudança | Frames em 8 min | Compartilhada média / pico | Fim |
|---|---|---|---|---|
| 00:41 `profile-k` | linha de base (bury lag 16, seções 16 MiB) | 790 | 6,09 / 6,84 GB | fechada pelo lote |
| 00:59 `profile-k2` | idem | 820 | 5,80 / 6,52 GB | fechada pelo lote |
| 01:12 `sec4-k` | seções de 4 MiB | 916 | 5,91 / 6,60 GB | fechada pelo lote |
| 01:37 `sec4-k2` | idem | 859 | 5,98 / 6,72 GB | fechada pelo lote |
| 01:49 `sec2-k` | seções de 2 MiB | – | 6,30 GB no fim | **lista não fechou aos 324 s** (`0x80004005`) |
| 01:24 `bury8-k` | bury lag 8 | **1 107** | 5,89 / 6,48 GB | fechada pelo lote |
| 01:55 `bury8-k2` | idem | **1 089** | 5,82 / 6,58 GB | fechada pelo lote |
| 02:08 `bury8-sec4-k` | bury lag 8 + seções de 4 MiB | 1 122 | 5,30 / 6,13 GB | fechada pelo lote |
| 02:20 `profile8-k` | **perfil com bury lag 8** (linha de base nova) | **1 180** | 5,63 / 6,40 GB | fechada pelo lote; trechos a 8 fps no fim |
| 02:33 `bury4-k` | bury lag 4 | 981 | 5,77 / 6,49 GB | fechada pelo lote |

- **Bury lag 8:** ~35 % a mais que a linha de base nas duas rodadas, sem perda de device; as listas caem pouco (média 1 160
  contra 1 240), então o ganho vem também dos objetos soltos liberados mais cedo. Vai para o perfil (D-028).
- **Bury lag 4:** 981, abaixo das três rodadas com 8 (1 089–1 180): 8 é o ponto, descer mais não ganha e arrisca mais.
- **Seções de 4 MiB:** média 888 contra 805, perto da variação; o perfil fica em 16. A de 2 MiB acabou numa lista que não
  fechou, com a memória longe do limite: não se usa.

### O draw que trava a RX 580: vertex `b95600c5598bb116` + pixel `c3878e7eee5ae6e5`

- Com ele, a GPU travou duas vezes (47 e 95 s depois da estreia); sem ele, três rodadas passaram de 8 a 9 min depois da
  estreia sem travar (lote `skip-c3878`, `skip-b956`, `book-k`).
- Os dois shaders foram extraídos do `known-shaders.bin` para `D:\gtavilow-data\suspect` (fora do repo) e traduzidos ali
  (`victory translate --validate`, ondas de 64, heap de 2 097 152 views): **os dois traduzem e passam no validador de DXIL**.
- **Nem o código RDNA original nem o DXIL traduzido têm laço**: todos os desvios vão para a frente. O pixel shader tem um
  caminho de descarte (`exp null … done`) e uma exportação comprimida em `mrt0` (com `ExportPatch`). O vertex shader busca os
  vértices de um buffer pelo `SV_VertexID` e exporta `pos1`, que a tradução põe em `SV_ClipDistance` (duas distâncias).
- Sem laço, o travamento vem do draw e não de um shader preso: um `DrawInstanced` (op 3 no DRED) com uma contagem de
  vértices ou instâncias absurda, ou distâncias de corte sem sentido se o `pos1` deste jogo guardar outra coisa.
  `VICTORY_DRAW_NOTE=<hash>` (diag) registra os argumentos dos draws desse pipeline; vai na entrada `base-k` do lote.
- **Lote `base-k` (23:53):** os draws do pipeline são **3 vértices, 1 instância, lista de triângulos**: um triângulo de tela
  cheia. A GPU travou de novo no 7º, no mesmo comando (op 3, lista 151), e de novo sem page fault no DRED (a captura de page
  fault está ligada). A placa voltou sozinha.
- **Lote `stub-c3878-k` (00:25):** com o pixel shader trocado por um que só escreve 0 (`VICTORY_STUB_PIXEL`), os 7 draws
  rodaram e o jogo seguiu 9 min sem travar. **O culpado é o pixel shader `c3878e7eee5ae6e5`.** Ele busca no heap três
  texturas, um constant buffer e um sampler, por índices que vêm do constant buffer da raiz (deslocamentos de 32, 64, 96 e
  160 bytes, ÷32, limitados ao heap), sem laço nem conta que segure a GPU: a suspeita é o que está nesses slots quando o draw
  roda (um descritor de outro tipo, um recurso já solto). O `VICTORY_DRAW_NOTE` agora registra também o que cada draw lê
  (entrada `note-reads-k`).
- **Lote `note-reads-k` (00:53):** travou de novo depois do 2º draw registrado (a placa voltou sozinha). O que ele lê: +8 e
  +32 uma textura 2D de 1×1 (R8G8B8A8), +16 uma textura 2D de 4096×512 em BC7 com layout do console, +24 uma textura de
  1920×1080 R11G11B10 com flag de render target, +40 um constant buffer de 448 bytes. Os tipos batem com o que o shader
  declara. **Os dois samplers que ele busca no heap** (índices do constant buffer, limitados a 2047) não aparecem na lista: a
  primeira hipótese era um sampler não preenchido, mas todo slot do heap de samplers começa com um sampler nulo válido
  (`fill_null`): sobra um sampler do jogo com estado estranho nesse índice, ou o render target de 1920×1080 lido enquanto é
  escrito.
- **Linha de base nova, lote `profile-k` (00:41):** perfil completo (sem envio guardado) com o draw pulado: 790 frames nos
  primeiros 8 min da carga, pico de 6,84 GB de memória compartilhada; aos 12 min a carga ainda anda a 0,7–2,2 fps.

### Rodada das 20:53: o travamento é um draw, e os blocos do driver são quase vazios

- **Blocos de 32 MB do driver (amostra aos 154 s, WC 6,4 GB):** de 2 784 páginas amostradas em 87 blocos, 2 488 (89 %) são zero,
  82 têm código GCN e 4 pacotes PM4; nenhuma tem dados de recurso. Muitos blocos começam com os mesmos 64 bytes de PM4
  (`c0004600 00000019 c0016900 …`, `EVENT_WRITE` e `SET_CONTEXT_REG`): chunks de comando reservados pelo driver e quase
  vazios, não recursos tirados da VRAM.
- **Rodízio de listas do host:** a linha "memory, more" conta as listas criadas desde o início e quanto a memória privada
  cresceu enquanto eram criadas: 16:42 9 636 (12,1 GB); 18:16 6 895 (12,1 GB); 19:56 12 675 (17,2 GB); 20:16 19 718 em 14 min
  (16,6 GB); 20:53 4 978 em 4 min (12,8 GB). O pool de ociosas encolheu 18 vezes nesta rodada (para 96, 32 e 0), porque a
  memória compartilhada com a placa fica entre 86 e 92 % na carga. As listas tardias (D-022) pegam a lista do host desse pool
  a cada gravação, e o rodízio dobrou. Com o bury lag em 64, as listas vivas voltaram a ~1 740.
- **O travamento se repete:** às 00:58, `DEVICE_HUNG` ("a GPU não responderá a mais comandos, muito provavelmente por um
  comando inválido"). DRED: lista 7115, 8 de 15 comandos feitos, parada na barreira (op 15) dos comandos 6 a 9, depois de
  dois draws (op 3), com os mesmos pipelines da rodada das 20:16. O suspeito é o pipeline vertex `b95600c5598bb116` + pixel
  `c3878e7eee5ae6e5`: nas duas rodadas é o último da lista a estrear antes do travamento (47 s antes às 20:16, ~95 s antes
  às 20:53), e os outros já rodavam havia ~10 min. Não é memória nem o bury lag: as seções aceleraram a carga, e o jogo
  agora chega a uma cena que antes não alcançava.

### Rodada das 20:16: as cópias do host não são write-combined; a GPU travou aos 14 min

- O diagnóstico perguntou ao Windows a proteção de cada cópia do host mapeada: 16 384 buffers, 8,4 GB no total, **nenhum
  write-combined**, proteção 0x4. As pequenas ficam dentro de alocações maiores do driver (offsets de até 32 MB), que no
  mapa aparecem como memória "mapped", não nos blocos WC.
- Os blocos WC por tamanho (mapa da rodada das 19:56): 26 de ≤64 MB (1,5 GB, os nossos blocos de staging), 12 de ≤128/256 MB
  (1,6 GB, a memória de envio), 238 de ≤4 MB (0,95 GB, provavelmente os chunks das listas) e **176 de 32 MB (5,4 GB), do
  driver**. Entre 100 e 200 s o WC foi de 2,5 para 9,2 GB enquanto a VRAM em uso ia de 1,6 para 6,1 GB, com as janelas e as
  cópias indo para a placa.
- **Perda de device** às 00:30:15 (14 min, frame ~2 900): `887A0006`, a GPU parou de responder (TDR). O DRED mostra a lista
  19657 com 7 de 14 comandos feitos, parada numa barreira (op 15) depois de um draw (op 3); sem page fault. É a rodada mais
  longa com `VICTORY_BURY_LAG=16`, cujo risco registrado era exatamente memória solta cedo demais. O perfil volta a 64.

### Rodada das 19:56: as seções de 16 MiB tiraram a maior parte do tempo de kernel

Mesmo estágio da carga (minutos 5 a 8 de cada rodada):

| | 18:16 (bury lag 16) | 19:56 (+ seções de 16 MiB, listas tardias) |
|---|---|---|
| kernel por frame (todas as threads) | 4–19 s | 1–3 s (um pico de 16,7 s) |
| page faults por frame | 200–700 mil | 50–160 mil |
| fps na carga | 0,1–0,5 | 0,4–1,3 (uma janela de 10 fps aos 4m40s do relógio) |
| listas vivas | 1 200–1 300 | 1 000–1 100 |
| write-combined | 9,4–10,1 GB | 9,4–9,9 GB |
| memória compartilhada com a placa | 5,5–5,8 GB | 5,0–5,3 GB |

- O console mostra "physical pages: an allocation is made of sections ... mb=16". A junção de placeholders nunca
  precisou agir ("did not fit one placeholder" não aparece).
- **O WC não mudou, e a conta não fecha com os nossos uploads.** Desde o início foram feitos ~4,1 GB de buffers de upload
  (staging 1 984 MB, envio 1 864 MB, outros 271 MB), e o WC está em 9,8 GB. Entre 90 e 95 s o WC subiu 2,8 GB enquanto as
  cópias do host subiram 2,4 GB e as janelas 2,1 GB, com só 36 MB de upload feitos. As cópias do host pedem páginas
  write-back (`shared_buffer`); o build seguinte pergunta ao Windows como elas foram mapeadas
  ("shared buffers mapped so far, and those the system maps write-combined").
- A RAM livre continua em 0,3–1 GB, e a memória do título continua despejada (376 MB de 3 GB privados na RAM).

### Rodada das 18:16: o bury lag em 16 cortou listas, não a memória do driver

| Momento | Listas vivas | Blocos WC de 32 MB | WC comprometido | WC na RAM |
|---|---|---|---|---|
| menu (37 s) | 688 | 34 | 2 196 MB | 1 085 MB |
| carga (5 min) | 1 256 | 196 | 9 691 MB | 3 367 MB |

- **As listas não puxam o write-combined.** Aos 106 s o WC já estava em 5,9 GB (era 2,2 GB no menu) com as listas paradas
  em ~670. Ele sobe junto com os nossos uploads: aos 105 s o staging de texturas foi de 36 MB para 2 072 MB num segundo
  (blocos de staging 2,1 GB; buffers de upload feitos +1,9 GB), e aos 120 s as cópias do host e as janelas foram de 0,2 para
  3,3 GB. Depois, com o staging de volta a ~0,5 GB, o WC fica em 9,5 GB. Isso confirma o D-018 (o trim de allocators também
  não moveu o WC).
- O limite de staging do `-LowMemory` (64 MB) vale **por frame**, e no começo da carga os frames ainda andam rápido: 23
  frames em 10 s dão 1,5 GB.
- **Quem segura as listas:** com `VICTORY_THIN=1`, cada lista do título guarda a sua última gravação até o próximo reset.
  A lista nossa dessa gravação ganhava uma lista do host nova logo depois de cada envio e ficava com ela parada, fora do
  pool (`lists_idle` 4–11 no menu). Correção: `VICTORY_LIST_HOST_LATE=1` (D-022).
- A fila de objetos soltos (`retired`) tem 150–300 mil itens na carga, nas duas rodadas. Quase todos são referências que os
  slots de descritor mostravam (20 mil por frame); a medir quanto disso é memória.
- O título continua despejado: 354 MB na RAM de 3 GB privados, 46 MB de 5,9 GB mapeados.

### Rodada das 16:42: listas vivas e blocos do driver, no menu e na carga

| Momento | Listas vivas | Blocos WC de 16–32 MB | Comprometido | Na RAM | Memória do jogo na RAM |
|---|---|---|---|---|---|
| menu (50 s) | 824 | 39 | 1 231 MB | 741 MB | 822 MB (privada) |
| carga (4m40s) | 1 627 | 189 | 5 539 MB | 2 429 MB | 625 MB |
| carga da rodada das 16:23 (7m20s) | 1 838 | 232 | 6 151 MB | 2 419 MB | 97 MB |

- No menu dá ~1,5 MB de blocos por lista; na carga, ~5 MB por lista a mais. Não é linear: as listas da carga gravam mais
  comandos, ou os shaders compilados na carga (também moram nesses blocos) pesam junto.
- **Por que ~1 700 listas vivas:** as listas de uma submissão que já rodou só são reaproveitadas 64 submissões depois
  (`bury_lag`, `host.rs`), e o mesmo vale para os objetos liberados. Com ~28 submissões por frame na carga, isso segura
  dezenas de listas por submissão. O upstream usa 16 em PCs de até 32 GB, mas só com `VICTORY_RESIDENCY=1`, que o perfil
  não liga. Correção: `VICTORY_BURY_LAG=16` no perfil low (D-021).
- **Thrashing medido:** na carga, `copies per frame` traz ~140 mil page faults por frame (~550 MB) e ~9 000 faixas de
  cópias ligadas a draws (~12 GB por frame, em toda rodada que chegou à carga desde as 12:29). As faixas são conferidas
  pelo write-watch do Windows (5,2 GB em 22 ms, quase tudo sem mudança), então elas não são o custo. O custo são as
  faltas de página: a memória do jogo é despejada e volta do disco a cada frame.

### Rodada das 16:23: as texturas não eram o peso; as listas vivas, talvez

- Texturas do host: 12 571 vivas, 3 059 MB (11 250 enchidas pelo título, ~183 KB em média, igual à rodada das 16:01). A
  maioria das texturas do título já é pequena, então `VICTORY_TEXTURE_MAX=512` quase não corta nada. Saiu do perfil.
- A VRAM (6,1 GB) fecha assim: janelas 1,9 GB + texturas 3,1 GB + render targets 1,0 GB.
- A memória de envio (`send.rs:169`) fez 5 buffers e 2 336 MB: o tamanho dobrava, e um envio de pouco mais de 256 MB
  ganhava 512 MB (e de 512, 1 GB). Agora dobra só até 64 MB e depois cresce de 32 em 32 MB, com teste.
- **Listas vivas:** ~800 já no menu (`lists_alive` 825 aos 30 s, write-combined 2,2 GB) e ~1 700 na carga (write-combined
  10 GB). Quase nunca ficam ociosas (`lists_idle` 0–96), então o `VICTORY_LIST_IDLE_TRIM_S` não pega nada. Os blocos de
  32 MB do driver têm pacotes PM4, e isso combina com a memória de comandos das listas. A medir antes de mexer: o wsmap no
  menu e na carga, para tirar quantos MB cada lista segura.
- Primeiro ponto (carga, 7m20s, 1 838 listas vivas): **232 blocos write-combined de 16–32 MB** (6 151 MB comprometidos,
  2 419 MB na RAM); write-combined total 10,4 GB (4,0 GB na RAM); memória do jogo na RAM: **97 MB**. Falta o ponto do menu.

### Rodada das 16:01: onde a RAM está, contando a memória da placa

- O pool de staging funcionou: `texture.rs:1944` não aparece mais no log de uploads. `pool.rs:493` fez 28 blocos de 64 MB.
- Mas os **~140 blocos write-combined de 32 MB continuaram** (4,3 GB comprometidos, só 0,85 GB na RAM). Lendo amostras
  deles (só leitura, `ReadProcessMemory` de 8 páginas por bloco), eles têm **pacotes PM4** (`c0016900` SET_CONTEXT_REG...),
  **código de shader GCN** (`bf8c007f` s_waitcnt...) ou zeros (172 de 191 quase só zeros). Então são a memória interna do
  driver AMD (listas de comandos e shaders), não nossos buffers de upload. Por estar fora da RAM na maior parte, pesam no
  commit, não na paginação.
- **A conta que fecha a RAM** (16 GB, com o jogo travado): working set do processo 6,2 GB + **memória do PC compartilhada
  com a placa 6,5 GB** + outros processos ~2,7 GB + kernel ~1,3 GB. A memória compartilhada fica fora do working set, e por
  isso o wsmap não a mostrava.
- O que a GPU tem, pelo log da camada aos 5m30s:
  - cópias de memória do título: 4 296 vivas, 4 108 MB, das quais 766 janelas com 3 304 MB (1 940 MB delas na VRAM, sem
    cópia na RAM);
  - texturas do host: 10 452 vivas, 2 996 MB;
  - **7 899 texturas do título ainda sem cópia no host: 6 773 MB**;
  - VRAM: 6 374 de 7 367 MB.
- Conclusão: o que a GPU quer ter (janelas + texturas + render targets) passa dos ~7,4 GB de VRAM, e o resto vai para a RAM
  como memória compartilhada (6,5–6,9 GB). A memória do jogo fica despejada (0,5 GB residentes) e cada acesso dele vira
  falta de página. A hipótese aqui foi o tamanho das texturas; a rodada das 16:23 mostrou que não (D-020).

### Rodada das 15:28: quem cria os buffers de upload

Log "upload buffers made since the start, by who asked" (diag `5da7eb25`), aos 5m50s:

| Ponto de chamada | Buffers | MB | O que é |
|---|---|---|---|
| `texture.rs:1944` | 12 820 | 4 695 | staging de cada textura (um buffer próprio por textura: `VICTORY_TEXTURE_POOL=0` desliga também o pool de staging) |
| `host/send.rs:169` | 12 | 2 392 | memória dos envios por submissão (dobra de tamanho; guarda até 768 MB) |
| `host.rs:2435` | 1 322 | 364 | – |
| `descriptor/host.rs:1721` | 1 | 24 | – |

Aos 2m40s (começo da carga), o `texture.rs:1944` respondia por 2 071 dos 2 124 MB (8 874 buffers, ~233 KB cada).
`scripts\wsmap.ps1` no processo vivo, nesse momento:

| Tipo de memória | Comprometido | Na RAM |
|---|---|---|
| privada write-combined, nossa | 6 243 MB | 2 763 MB |
| privada normal, nossa | 3 153 MB | 3 107 MB |
| mapeada, nossa | 8 538 MB | 1 516 MB |
| privada na faixa do título | 2 964 MB | 1 299 MB |
| mapeada na faixa do título | 5 865 MB | 79 MB |

- O write-combined está quase todo em **153 alocações de 16 a 32 MB** (4 470 MB comprometidos, 1 952 MB na RAM). A hipótese
  aqui foi que o driver cortava delas os buffers de staging; **a rodada das 16:01 mostrou que não**: elas continuaram sem
  o staging por textura e são memória interna do driver (comandos e shaders).
- Correção (D-019): `VICTORY_STAGING_POOL=1` no perfil low. O staging sai de blocos nossos de 64 MB, reaproveitados depois
  de 2,5 s (no máximo 8 de reserva e menos sob pressão de memória), e o pool de texturas continua desligado. O limite de
  64 MB de staging por frame (`VICTORY_TEXTURE_STAGE_MB`) segura quantos blocos ficam em uso.
- Próximo da fila: a memória de envio (`send.rs`), que chega a buffers de centenas de MB.

### Rodada das 13:39: onde está a RAM de verdade (`scripts\wsmap.ps1`, working set do processo)

| Tipo de memória | Comprometido | **Na RAM** |
|---|---|---|
| privada write-combined, nossa (heaps/uploads) | 11 097 MB | **4 694 MB** |
| privada normal, nossa (heap do Rust, buffers compartilhados, ...) | 6 356 MB | **3 914 MB** |
| mapeada, nossa | 8 961 MB | 345 MB |
| privada na faixa do título (2^35..2^40) | 3 072 MB | **302 MB** |
| mapeada na faixa do título (pool de páginas) | 5 883 MB | **57 MB** |
| DLLs | 349 MB | 7 MB |

- Working set: 9,3 GB. O resto da RAM: outros processos ~2,7 GB (o app do Claude 1,3 GB), pools do kernel 1,3 GB, cache 1 GB.
  Commit do sistema: 34,9 de 49 GB.
- **A memória do próprio jogo tinha só ~360 MB na RAM, de ~9 GB.** As nossas páginas write-combined (4,7 GB residentes)
  e privadas (3,9 GB) tomaram o lugar dela, e o Windows despeja o jogo: por isso a carga do mundo para.
- Write-combined é a memória dos heaps de upload. Na carga foram feitos 26 711 buffers de upload (14,2 GB), e os nossos
  vivos são ~1,3 GB. A retenção já medida na Fase 2 (o driver segura o mapeamento de uploads liberados) explica o resto.
- Próximo passo: saber quem pede esses uploads. O build diag agora loga, a cada 30 s, os 8 pontos de chamada que mais
  criaram bytes de upload ("upload buffers made since the start, by who asked"). Depois, trocar a criação e destruição
  em picos por um pool fixo reaproveitado.

### Rodada das 13:01: o que ocupa a RAM agora
- Privado 20,4 GB: **10,2 GB de páginas write-combined** (`private_combined_mb`). Os buffers de upload vivos da camada
  são ~1,3 GB (scratch 160 MB, staging 193 MB, snapshots 173 MB, envios até 768 MB). O resto bate com a memória de
  comandos dos **1818 host lists vivos**: um allocator D3D12 nunca devolve o pico que já gravou, e o driver o mantém
  write-combined. O upstream já tinha medido "allocators das listas 9 GB" numa RX 7900 XTX.
- Correção: `VICTORY_ALLOCATOR_TRIM=1` no perfil low (troca o allocator no reset quando ele tem 30 s), portado da
  "memory stack" do skornuta (via fork NVIDIA `64d4931b`).
- VRAM a 87%: texturas 3,1 GB, janelas 1,8 GB, render targets 1,5 GB. Para caber mais janelas, falta cortar texturas
  (`VICTORY_TEXTURE_SKIP_LEVELS` do nvidia #196) ou priorizar pela classe de memória que o título declara
  (MEMORIA-UNIFICADA.md, flags do GDK).

### Rodada das 12:29: o teto da memória compartilhada
- A RAM compartilhada com a placa (DXGI non-local) tem o teto de metade da RAM, 7463 MB. Na carga do mundo, as cópias foram para
  4,35 GB, das quais 3,48 GB eram janelas. Somadas aos uploads, passaram do teto e todo buffer de upload novo foi recusado.
- Achado: o `VICTORY_WINDOW_PLAIN=1` do perfil low não fazia nada. Ele só vale para janelas com lado na placa, e o
  `VICTORY_CARD_WINDOWS_MB` estava em 0, então todas as janelas eram buffers da memória compartilhada.
- Correção (ver MEMORIA-UNIFICADA.md): `VICTORY_CARD_WINDOWS_MB=3584` + `VICTORY_WINDOW_IN_TITLE=1`. As janelas vão para a
  VRAM (até 80% do orçamento), e o lado de CPU delas passa a ser a própria memória do título: elas saem do teto compartilhado
  e não ocupam RAM extra.

### Rodadas das 11:25 e 11:30: o que restou

- Nenhum "host command list did not close" e nenhum comando inválido do fallback: as correções `790add83`, `6d02156c` e `97ff4a46` resolveram.
- **Crash `+0x23cf683`: é o watchdog de travamento do próprio título** (lido com `dumpbin /disasm` na imagem do cache, sem executar nada):
  - Em `+0x23cf620` há uma rotina de erro fatal que monta uma mensagem cifrada, chama o log e escreve de propósito `0x4D8BD421` no endereço 0.
  - Quem a chama (`+0x2215c33`, `call [title+0x71b6348]`) é uma thread própria do título. A cada 1 s (`Sleep(1000)`) ela mede o tempo com o QPC e testa o byte de "sinal de vida" em `title+0x71b6331`: com o bit 0 ligado, reinicia o contador de 30 (`0x1E`) e apaga o byte; com o contador em zero, chama o erro fatal.
  - Nas duas rodadas, o frame parou (1751 do segundo 99 ao 128; 1288 na das 11:30) por ~30 s durante a carga do mundo, com a RAM a 94% e a debug layer ligada.
  - O fork NVIDIA já tinha visto isso ("the title's own GPU watchdog ends the run about 30 s into the world", `d50f2368`). A camada já trazia a ferramenta `VICTORY_POKE`, cujo comentário cita esse watchdog.
  - **Correção:** o perfil low de `play.ps1` passa a definir `VICTORY_POKE=71b6331:01`, que escreve o sinal de vida duas vezes por segundo. Vale só para esta imagem (v1.0.2.1, hash `b99f876b`). A causa de fundo do travamento de 30 s (paginação e debug layer) continua sendo atacada pela memória.
- **354 pipelines recusados na RX 580** (eram silenciosos antes do debug):
  - 222 compute com `WaveSize(32)`: "Shader wants wave lane count of 32 but minimum wave lane count for device is 64". O Polaris só tem wave64 (Fase 3, item wave32).
  - 137 pixel shaders com **barycentrics** (`SV_Barycentrics`), que o Polaris não suporta. Provavelmente são eles que derrubam os 106 pipelines de fallback de mesh e os 6 vertex/pixel recusados (não conferido pipeline a pipeline).
- Debug layer: 4 avisos de render target em estado de SRV (`texture 2048x2048 f27`) e 5 views de UAV de textura sem espelho ("writes through it are lost").
- **Memória:** na carga do mundo, as cópias para a placa foram de 0,2 para 3,3 GB (janelas: 36 MB → 2,6 GB), **todas na RAM**, com ~3,8 GB da VRAM livres. Ver [MEMORIA-UNIFICADA.md](MEMORIA-UNIFICADA.md).

### O que a debug layer apontou (rodada das 07:24) e o que foi corrigido

| Mensagem (contagem) | Causa | Correção |
|---|---|---|
| `SetComputeRootUnorderedAccessView: RootParameterIndex [4] out of bounds ... 1 root parameters` (fatal) + `Dispatch: Root Signature doesn't match PSO` (71) | `bind_as` gravava os bindings do compute do fallback de mesh no lado **gráfico** (`roots` em vez de `compute`) | `790add83` |
| `CreateGraphicsPipelineState: Root Signature doesn't match Pixel Shader: sampler s0 space 0 not covered` (89 fallback + 12 vertex/pixel) | o #459 deslocou os samplers estáticos `4 × estágio` só na root signature | `6d02156c` |
| `ResourceBarrier: Resources on UPLOAD heaps support only GENERIC_READ` (231) + `Before state COMMON ... does not match UNORDERED_ACCESS` (71) | saídas do fallback em memória de upload, barrier sempre a partir de COMMON | `97ff4a46` (`HostList::mesh_out`, heap DEFAULT por lista) |
| `ExecuteIndirect: A Vertex Shader PSO is set, but the configuration expects a different type` (508) | `DispatchMesh` indireto do título não passa pelo fallback | `5508639f`: **descartados com aviso**, em vez de comando indefinido (a geometria falta); o caminho de verdade é portar o `mesh_indirect.rs` do avatarmanz#20 |

## Benchmarks sem o jogo (rodados pelo Claude)

`cargo test -p victory-gpu --lib membench -- --ignored --nocapture --test-threads=1`: a camada
dirigida pela interface do título com carga sintética, na RX 580 (Agility 1.620.2, Win10).

| Data | Commit | Bench | Resultado |
|---|---|---|---|
| 2026-11-28 | `738a8f76` | pressão (pico de 64 listas × 2000 cópias, depois "1024 MB livres") | listas ociosas 2 → 64 → **2**; scratch reserva 0,5 → 272 → **0,5 MB**; privado 296 → 806 → **696 MB (+400 MB retidos)** |
| 2026-11-28 | `23954cb4` | steady state (60 de aquecimento + 240 frames) | privado 648 → 518 MB (cai; nenhum pool interno se move); passa |

**Achado da Fase 2: a retenção depois de um pico está no driver, não na camada.**
Memwatch com colunas de heap e de tipo de página (`membench-pressure-kinds.csv`, faixa High no fim):

| | pico | fim (pressão) |
|---|---|---|
| memória privada | 805 MB | 721 MB |
| heaps do processo (todos), comprometido | 65 MB | 56 MB |
| páginas privadas **write-combined** | **554 MB** | **488 MB** |
| compartilhada com a placa (WDDM) | 516 MB | 154 MB |
| o que a camada segura: scratch, listas, janelas, cópias | 297 + 72 listas + 32 + 69 MB | 26 + 10 listas + 4 + 41 MB |

A camada solta cerca de 330 MB de recursos de upload e o WDDM os conta como liberados, mas o mapeamento
write-combined do lado da CPU só encolhe 66 MB. Quem retém é o runtime D3D12 ou o driver AMD
(cache de heaps de upload liberados). O heap do Rust ou do Windows não explica (só ~30 MB).
**A testar:** um segundo pico reaproveita esse cache (é limitado) ou cresce (é vazamento do driver)? Se crescer,
a mitigação da Fase 4 é parar de criar e destruir buffers de upload em picos: um heap grande de upload
fixo, com `CreatePlacedResource` dentro dele.

Suítes do CI na RX 580: `test --workspace` 1108 ok (lote A), 1135 ok (B1), 1145 ok (lote B), 1146 ok (correções do fallback, `97ff4a46`), 1148 ok (barycentrics + write-combined, `82376a34`), 1150 ok (staging no pool, D-019), **1155 ok (seções de 16 MiB e listas do host tardias, D-022/D-023)**; diag serial **1209 ok** (`82376a34`);
`--all-features --test-threads=1` 1167 ok (lote A), 1203 ok + 1 instável (lote B), **1207 ok (`97ff4a46`, instável corrigido em `7e3cb6d9`)**.

Testes instáveis conhecidos (passam isolados e em reexecução; falham raramente com a suíte inteira):
- `watch::tests::*` (dois diferentes já falharam em paralelo): endereço reciclado entre testes; o
  avatarmanz#277 reduziu, mas não zerou.
- `descriptor::host::tests::views_off_their_elements_get_a_copy_of_their_bytes` (1 vez na serial
  diag, 0 em 2 reexecuções): a largura veio 4 MiB, ou seja, o endereço caiu numa janela do `shadow`
  deixada por outro teste. Correção indicada: um `title_memory_made_anew` para o `shadow`, como o #277 fez no `watch`.

## Referência do upstream (outras máquinas, para comparar)

| Fonte | Máquina | Config | Resultado | Memória |
|---|---|---|---|---|
| README 7900XTX | i9-12900K, 64 GB, RX 7900 XTX | Series S, RT off, patches 1, 2, 5, 6 e 7 | 43 ms parado / 64 ms andando | 37 GB |
| README 7900XTX | igual | Series X 1080p, RT off | 40 / 43 ms | 42 GB |
| README 7900XTX | igual | Series X 4K←1440p, RT on | 99 / 110 ms | 45 GB |
| Belobug #445 | i9-14900K, 64 GB, RTX 4090 | Series S, intervalo de 8,3 ms | 30 fps travados | 32,7 GB de RAM, 24,3 GB de VRAM |
| avatarmanz #463 | i9-9900K, 32 GB, RTX 5070 Ti | Series X, padrão | 7,4–8,2 fps (14,1 com ajustes NVIDIA) | 31–32 GB privados, 14,8 GB de VRAM |
| avatarmanz #458 | R5 3600, 16 GB, RX 5700 (sem mesh) | mesh→compute, Agility | menu a 30 fps; mundo falha | 7,8 GB privados, 1,9 GB de VRAM |
| Belobug #600 | R5 7600, 16 GB, RX 7700 XT | padrão | OOM, 0,6 fps | 26 GB privados |

## 2026-12-03: o memwatch e a varredura de texturas fora da thread que envia (lote do agente, driver novo)

Driver 31.0.21927.6001 (AMD Software instalado em 03/12, cache de shader ligado), build `6d0cdcf0` + o port do nvidia
`0b68e97e`. Seis rodadas intercaladas A B C C B A (a primeira A morreu aos 2 min na falha da introdução e foi refeita
no fim). A: os padrões novos (as duas voltas do memwatch a cada 10 amostras, a varredura de texturas numa thread
própria). B: `VICTORY_SWEEP_THREAD=0`. C: `VICTORY_MEMWATCH_DEEP=1`. Médias de 6 a 11 min do mundo.

| Rodada | Quadros nos 8 min | fps 6–11 min | Placa parada atrás de nós (ms/quadro) | Nada nosso na fila | Refreshes | Varredura (ms/linha) |
|---|---|---|---|---|---|---|
| A `tex-a-k3` | 1 115 | 2,81 | 39,4 | 223,9 | 27,4 | 0,1 |
| A `tex-a-k2` | 1 299 | 2,87 | 38,5 | 218,4 | 23,9 | 0,1 |
| B `tex-b-k` | 1 189 | 2,62 | 41,7 | 204,9 | 21,7 | 11,0 |
| B `tex-b-k2` | 1 156 | 2,81 | 45,5 | 228,3 | 23,2 | 16,1 |
| C `tex-c-k` | 1 137 | 2,53 | 94,0 | 316,9 | 46,5 | 0,1 |
| C `tex-c-k2` | 1 111 | 2,35 | 64,3 | 301,8 | 47,1 | 18,2 |

- **As duas voltas do memwatch a cada 10 amostras: +16 % de fps** (A 2,84 contra C 2,44), metade dos refreshes (24–27
  contra 47 ms) e metade da placa parada atrás de nós (39 contra 64–94 ms). As faixas não se sobrepõem. A volta pelo
  espaço de endereços segura o lock dele, e a thread que envia (os refreshes andam pelas páginas) espera nele.
- **A varredura de texturas numa thread própria:** a varredura cai de 11–16 ms por linha para 0,1; fps dentro do ruído
  (A 2,84 contra B 2,72).
- Comparado com 01/12 (driver antigo, voltas em toda amostra, texturas na thread que envia: `sweep-aside-k`/`k2`, 2,40
  e 2,27 fps): 2,84 fps, +22 %, com a troca de driver no meio.
- O cache da AMD continua vazio com o Agility no driver novo (STATE item 45).

## 2026-12-04/05: o cache de shaders da AMD e a versão do Agility (D-035)

**Process Monitor** (04/12, o usuário capturou como administrador; o `warm --again --used --limit 30` com o 1.620.2 rodou
sem elevação, num processo principal e um filho com os 30 pipelines): nenhum acesso do `victory.exe` a `AMD\DxcCache`. O
runtime carrega o `D3DSCache.dll` e abre dois caches em `D3DSCache\<hash>\`, um `..._VEN_1002&DEV_6FDF...` (do driver) e um
sem sufixo. Abre os `.idx`/`.val` para leitura e escrita, mas só os `.lock` são escritos, e todo `.val` dessas pastas tem
0 bytes. O driver lê várias opções em `...\Class\{4d36e968...}\0000\UMD` (AntiStuttering, TFQ, VSync) e procura
`UMD\DXC\PAL`, `PAL\GFX6` e `PAL\GFX9` (não existem). Não lê nenhum valor de cache de shader. Todo acesso a `AppData` e ao
registro passa antes pela pasta virtual do pacote do app Claude (`Packages\Claude_...\LocalCache`), mas o teste de fora do
app (abaixo) deu igual. Um `victory.exe` aberto como administrador sai com -1 logo depois de carregar o `D3D12Core.dll`.

**Teste de duas passadas** (`.local\cache-outside.ps1`: `warm --again --used --limit N` duas vezes, cada uma num processo
novo; tamanho do `DxcCache` e dos `.val` antes e depois; driver 31.0.21927.6001):

| Agility | Onde | N | 1ª passada (mediana / p99 / total) | 2ª passada | `DxcCache` |
|---|---|---|---|---|---|
| 1.620.2 | app do agente | 30 | 69,6 ms / 3,7 s / 12 s | 70,0 ms / 3,7 s / 12 s | 93 743 B, não muda |
| 1.620.2 | PowerShell do usuário (menu Iniciar) | 30 | 70,5 ms / 3,8 s / 12 s | 70,5 ms / 3,7 s / 12 s | não muda |
| **1.616.1** | app do agente | 30 | 88,0 ms / 4,0 s / 15 s | **4,2 ms / 256 ms / 1 s** | → 3 293 616 B |
| 1.618.5 | app do agente | 30 (já no cache) | 3,8 ms / 233 ms / 1 s | 4,2 ms / 249 ms / 1 s | não muda |
| 1.620.2 | app do agente | 30 (já no cache) | 74,3 ms / 4,1 s / 13 s | 73,1 ms / 3,8 s / 12 s | não muda |
| **1.618.5** | app do agente | 60 (30 novos) | 14,2 ms / 4,0 s / 21 s | **5,7 ms / 275 ms / 1 s** | → 9 997 520 B |

Os `.val` do `D3DSCache` não mudaram em nenhum caso. Pacotes do nuget.org conferidos (SHA-512 do NuGet, Authenticode da
Microsoft); o 1.618 traz uma DLL a mais (`D3D12StateObjectCompiler.dll`).

**No jogo (05/12, lote do agente, build `cee97fc4`):** `victory warm --used` com o 1.618.5 antes (2 720 pipelines em 508 s;
`DxcCache` de 10 MB para 498 MB), depois duas rodadas com o `play.ps1` escolhendo o 1.618.5.

| Rodada | Quadros nos 8 min | fps 6–11 min | Placa ocupada | Esperando a placa | Cópias na placa | VRAM própria | Fim |
|---|---|---|---|---|---|---|---|
| `agi618-k` | – | – | – | – | – | – | **lista não fechou** aos ~2 min, no 1º uso dos cinco compute (item 47); o fecho vazio também falhou (`0x80004005`) |
| `agi618-k2` | 908 | **1,77** | ~94 % | 55 ms/quadro | 66–80 ms | 8 047 MB | fechada pelo lote |
| (1.620.2) `tex-a-k2`/`k3` | 1 299 / 1 115 | 2,87 / 2,81 | ~44 % | 0 | 24–28 ms | 6 512–6 576 MB | fechadas pelo lote |

- **O jogo ainda compila:** ~1 000 pipelines "being made" aos 10 min (como no 1.620.2), e o `DxcCache` cresceu mais
  207 MB durante as duas rodadas (para 705 MB). O `warm --used` não cobriu boa parte do que o jogo faz.
- **A placa passou a ser o limite:** quase sempre ocupada, a thread que envia esperando por ela, a VRAM no teto (8 GB) e
  a varredura de volta (9 ms por linha, 23 ms em "heaps+sweep"). Os draws por quadro não subiram (862–880 contra
  930–1 028). Uma rodada só: falta separar o que é do 1.618.5 do que é do acaso (A/B intercalado com o 1.620.2).
- **O fecho vazio do `cee97fc4` não serve na AMD:** o `Reset` + `Close` da lista que falhou devolve o mesmo erro. Não vai
  para o `vilowka` (descartado do histórico local).

**A/B intercalado B A A B** (05/12 09:22–10:12, os cinco compute da introdução pulados nas quatro, D-036; A = 1.620.2 de
uma cópia em `D:\gtavilow-data\agility`, B = 1.618.5, a escolha do `play.ps1`). A primeira tentativa (`agiab-b-k`, sem
pular os cinco) morreu de novo na introdução aos 2 min e o lote foi refeito.

| Rodada | Agility | Quadros nos 8 min | fps 6–11 min | Pipelines na fila no fim | Nada nosso na fila (ms/quadro) | Placa parada atrás de nós | VRAM própria |
|---|---|---|---|---|---|---|---|
| `agiab5-b-k` | 1.618.5 | 1 909 | **5,41** | 0 | 74,6 | 30,1 | 6 512 MB |
| `agiab5-a-k` | 1.620.2 | 1 062 | 2,14 | 1 024 | 182,0 | 44,4 | 7 189 MB |
| `agiab5-a-k2` | 1.620.2 | 1 321 | 2,94 | 1 064 | 234,3 | 43,3 | 6 450 MB |
| `agiab5-b-k2` | 1.618.5 | 2 247 | **5,37** | 0 | 46,7 | 30,8 | 6 424 MB |

- **Com o cache do driver: 5,4 fps contra 2,1–2,9 (≈ 2×), e 1,6× os quadros dos 8 primeiros minutos.** As faixas não se
  sobrepõem. Com o 1.618.5 a fila de pipelines chega a 0; com o 1.620.2 ainda tem ~1 000 aos 11 min. O `DxcCache`
  chegou a 919 MB (o jogo grava o que o `warm --used` não fez).
- **Agora a placa é o limite:** "nada nosso na fila" cai de 180–230 para 47–75 ms por quadro (~185 ms um quadro). A thread
  que envia faz por quadro o mesmo que antes (refreshes 19–23, cópias na placa 28 ms).
- A `agi618-k2` (1,77 fps, VRAM a 8 GB, 80 ms de cópias na placa) desenhava os cinco compute; com eles pulados, a VRAM
  fica em 6,4–6,5 GB.

## 2026-12-05 (tarde): cortes de qualidade, com o cache do driver (Agility 1.618.5)

Medido do início da carga do mundo (`world.py`: quadros nos 8 min depois dela, fps de 4 a 8 min depois dela; a janela
fixa de 6–11 min do `compare_runs` erra quando o menu demora). **Teclas novas:** desde ~11:00 o título mostra no
início uma tela de termos que pede Enter, ↓, Enter, ↓, Enter (o usuário); com só Enter, 4 de 5 rodadas ficaram os 12 min
no menu (`q-all-k`, `q-lod-k`, `q-rs-k`, `q-bvh-k`, ~52 draws a 30 fps). O plano usa
`40:Enter,50:Enter,75:Enter,79:Down,83:Enter,87:Down,91:Enter` (os dois primeiros passam a abertura, de 11 draws).

| Rodada | O que muda | Quadros nos 8 min | fps 4–8 min | Draws por quadro |
|---|---|---|---|---|
| `q2-base-k3` / `k2` | – | 2 228 / 2 399 | 5,10 / 5,55 | 1 086 / 1 083 |
| `q2-lod-k` | `VICTORY_POKE` nos globais de LOD (victory-amd#58) | 2 316 | 5,32 | 1 130 |
| `q2-rs-k` / `k2` | `VICTORY_RENDER_SCALE=0.5` (render 960x540 em vez de 1280x720) | 1 600 / 2 486 | 3,85 / 5,91 | 1 098 / 1 027 |
| `q2-bvh-k` / `k2` | `VICTORY_BVH_SKIP=1` | 2 273 / 2 368 | 5,63 / 5,66 | 1 054 / 1 051 |
| `e-base-k` / `k2` | – (build com o port do Hydra, que fica só local) | 2 247 / 2 273 | 5,15 / 5,21 | 1 083 / 1 096 |
| `e-low-k` / `k2` | as configurações do título no mínimo (port do Hydra, 14 patches `Done`) | 2 358 / 2 274 | 5,20 / 5,22 | 1 104 / 1 123 |

`e-low`: sombras 1024 px, 2 cascatas, distância mínima, sem sombras de grama/partículas/translúcidas; volumétricos 128 px e
nível 0; escala de LOD 0,35, corte de objetos pequenos 2,5, distâncias do mundo 0,6; folhagem, árvores e tesselação no
baixo. Saída 1280x720 (`VICTORY_OUTPUT`) ficou no menu, sem medida.

- **Nenhum corte de qualidade muda o fps** (todos em 5,1–5,9, a faixa da base). Nem os draws por quadro mudam com o LOD
  e as cascatas no mínimo. O `VICTORY_POKE` nos globais não chega aos valores que o título deriva deles; o port do Hydra
  chega, e mesmo assim nada muda.
- **O que a placa faz não segue a cena:** "nada nosso na fila" fica em 44–51 ms por quadro (~190 ms) em todas, com o
  render pela metade ou com as sombras no mínimo. O tempo da placa (~140 ms por quadro) é da camada (cópias, refreshes,
  a geometria emulada?), não do desenho do título. A thread que envia: refreshes 16–19, passos das listas 24–28,
  snapshots 26, cópias na placa 29–32 ms por quadro, iguais em todas.
- `VICTORY_BVH_SKIP=1`: +5 % talvez (5,63/5,66 contra 5,10–5,55), dentro do ruído.

**As cópias dos buffers do título na VRAM** (D-037; intercalado c1 base c64 c64 base c1, 16:00–17:15; a linha do log
"shader writes looked for on the CPU" dizia 217 MB snapshotados por quadro, 210 MB em cópias de 1 MiB ou mais):

| Rodada | Buffers com cópia na placa | Quadros nos 8 min | fps 4–8 min | Snapshots | Placa parada atrás de nós | Nada nosso na fila | VRAM própria |
|---|---|---|---|---|---|---|---|
| `e-base-k` / `k2` | ≥ 16 MiB (padrão), teto 512 MB | 2 247 / 2 273 | 5,15 / 5,21 | 26,6 / 25,8 ms | 31,7 / 32,0 | 46,1 / 47,0 | 6 420 MB |
| `cb-base-k` | o mesmo | 2 469 | 5,56 | 26,3 | 38,9 | 53,3 | 6 442 |
| `cb-1-k` / `k2` | ≥ 1 MiB, teto 1024 MB | 2 750 / 2 786 | 6,31 / 6,28 | 3,2 / 3,6 | 22,7 / 25,9 | 35,4 / 37,5 | 6 329 / 6 354 |
| **`cb-64-k` / `k2`** | **todos (≥ 64 KiB), teto 1024 MB** | **2 935 / 2 835** | **6,50 / 6,57** | **0,0** | **12,2 / 14,1** | **25,7 / 26,9** | 6 490 |

- **Todos na VRAM: +20–25 %** (6,5 contra 5,2–5,6), as faixas não se sobrepõem. Refreshes 12 contra 17–19 ms, passos das
  listas 19 contra 26–28, cópias na placa 24 contra 31. A placa fica ~86 % do quadro com trabalho na fila.
- `cb-base-k2` passou da tela de termos e parou numa tela seguinte (34 draws): uma tecla perdida num quadro lento. As
  teclas do lote ganham Enter aos 105 e 120 s.

## 2026-12-05, noite: os dispatches de mesh indireto do fallback (o cenário e as pessoas)

Sem mesh shaders na RX 580, os programas de mesh rodam como compute mais um vertex shader. Os dispatches **indiretos**
(argumentos na placa) eram descartados: ~3 000 por quadro no mundo. Port do avatarmanz#20 (`9596c137`), por partes:

| Rodada | Build / switch | Quadros nos 8 min | fps 4–8 min | Draws/quadro | Observação |
|---|---|---|---|---|---|
| `feed2-k` | antes do port (heap feed) | ~2 800 | 6,92 | – | o mesh indireto descartado |
| `mi-k` | o PR como veio | – | – | – | placa removida ~3,5 min (0x887A0007) |
| `mi-debug-k` | o mesmo, camada de debug | – | – | – | "Kernel memory failure": 32 + 16 MB por lista, ~22 GB em 1 min |
| `mi-k2` | um buffer de cada, compartilhado (`7dfe38e6`) | 1 325 | 3,02 | 1 059 | 12 min sem queda; placa 92–100 % ocupada, 83–175 ms de espera por quadro |
| `one-k` / `one-k2` | assinaturas simples para um registro (D-038) | 2 042 / 2 199 | **4,67 / 5,18** | 1 075 / 920 | placa 95–100 % ocupada |
| `one0-k` | `VICTORY_MESH_INDIRECT_ONE=0` (o jeito do PR, barreiras do fim juntas) | 1 542 | 2,98 | 1 022 | |

- Por quadro, no mundo: 2 650–3 500 dispatches indiretos, **todos de um registro e sem contador**, e 300–400 diretos.
- A assinatura do PR define as root views (`u0`–`u2`, `t0`) a cada registro, e o driver monta esses comandos na placa
  (o fork RX580 mediu ~14 µs por chamada contra ~2). Com assinaturas simples, **+65 %**. Juntar as duas barreiras do fim
  numa só (em `one0-k`) não mudou nada.
- Cada chamada ainda espera a placa três vezes (conversão → argumentos, compute → leitura, desenho → próxima escrita):
  a placa continua 95–100 % ocupada, com picos e vales. A seguir, A/B de `VICTORY_MESH_RUN=1` (chamadas seguradas em
  grupos, três esperas por grupo) e de `VICTORY_MESH_ENHANCED=1`.
- **Chamadas seguradas em grupos** (`VICTORY_MESH_RUN=1`, fatias de 4 MB, até 64 chamadas por grupo; mesma build, 21:44 e
  21:55): `run-k` **6,94 fps** (2 974 quadros) contra `run0-k` 4,71 (2 007), +47 %. Por quadro, 150–194 grupos de ~15
  chamadas, nenhuma sozinha por gravar buffers. As ~3 000 chamadas somam só ~3 700 grupos de mesh por quadro (o maior
  pedido: 469 grupos): ~1,2 grupo por chamada, então o custo fixo de cada chamada era quase tudo. A espera pela placa caiu
  de 60–90 para 18–35 ms por quadro. Repetição: `run-k2` 6,72 (2 768) contra `enh-k` 4,72 (2 263, enhanced barriers
  pedidas mas recusadas, igual ao controle). **+44 %**, faixas sem sobreposição: no perfil low (D-039).
- `pop-k` (22:18): "a host command list did not close" (0x80004005) aos 186 s, no primeiro quadro do mundo (3666: dezenas
  de primeiros binds, dois compute novos), antes de o detector começar (200 s). É a falha intermitente do item 47, 1 em 7
  rodadas desta build.
- **Enhanced barriers: o driver da RX 580 não aceita** (`D3D12_OPTIONS12.EnhancedBarriersSupported` falso com o Agility
  1.618.5; `enh-k`, 22:07, rodou como mais um controle). As esperas só caem juntando as chamadas.
- **As pessoas escuras: o desenho do fallback ligava só o estágio de mesh** (`&p.stages[..1]`, desde `b327e392`); o pixel
  shader rodava sem root arguments e sem tabelas. As imagens de `pop-k2` mostravam o pátio da prisão (prédios, torre, chão)
  com as pessoas como silhuetas escuras e só o cabelo aceso (desenhado por outros pipelines). Com o estágio de pixel ligado
  e os alvos nos seus estados, como faz o `prepare_for` (o avatarmanz#20 desenha com ele; `bb472961`), `bind-pop-k` mostra
  as pessoas com roupa e luz, os detentos de laranja no pátio e os avisos do HUD. `bind-k`: 6,92 fps, igual aos grupos sem
  essa correção (6,94 e 6,72).
- **A piscada preta** (o detector agora lê o quadro composto e anota as texturas mostradas): o título alterna duas
  texturas de cena. Uma sai toda preta (0,0,0) em ~11 % dos quadros dela (`pop-k3` 163 de 1 417; `bind-pop-k` 150 de 1 491),
  e a outra nunca. Com só a cena (`VICTORY_PLANES=0`, `planes0-pop-k`), igual (167 de 1 414): é a cena, não o HUD. São
  quadros isolados, muitas vezes a 12 quadros um do outro. Nenhum present passou à frente de uma espera (`waits not met at a
  present` 0). **Sem as listas finas** (`VICTORY_THIN=0`, `blk-thin0-k`) as duas texturas ficam pretas (128 e 635 de ~1 157),
  contra uma (150 de 1 013, `blk-base-k`): é uma corrida de ordem entre o present e o que desenha a cena.
- **Grupos mais longos não rendem**: com o stencil, a topologia e os buffers mantendo o grupo aberto (o stencil fechava 38
  grupos por quadro), ~31 chamadas por grupo em vez de ~15, e 6,90 e 6,90 fps (`stencil-k`, `stencil-k2`) contra 6,92
  (`bind-k`). Ficou de fora: as esperas já não são o limite, a placa fica 92–100 % ocupada.
- `cap-one-k` (`VICTORY_CAPTURE`, quadros 2400–3900): a tela de termos, a de carregamento (arte 2D) e, no quadro 4096,
  o início do mundo quase todo preto. As capturas ficam em `D:\gtavilow-data\caps` (fora do repositório).

## 2026-12-06, manhã: a piscada preta é a D-031

Rodadas de 11 min com o detector (`VICTORY_POP_WATCH`) no mundo, a mesma cena (o pátio da prisão). "Pretos" são quadros
todos pretos de cada uma das duas texturas de cena que o título alterna.

| Rodada | O que muda | Pretos | fps 4–8 min (com o detector) |
|---|---|---|---|
| `blk-notes-k2` | parâmetros do present anotados | 97 e 173 de 1 151 | 7,00 |
| `blk-into-k` | desenhos e limpezas da textura mostrada contados | 151 de 1 172 (a outra 0) | 6,97 |
| `blk-keep-ab-k` | `VICTORY_KEEP_SHOWN` 2 / 0, em turnos de 20 s | 51 de 657 / 74 de 712 | 6,96 |
| `lag-ab-pop-k` | o present espera a placa rodar o quadro anterior / não, turnos de 30 s | 76 de 671 / 59 de 674 | 6,87 |
| **`wcback-pop-k`** | **`VICTORY_WC_NO_BACK` desligado (tudo copiado de volta)** | **0 e 0 de 1 010** | **6,16** |
| **`wcsmall-pop-k`** | **`VICTORY_WC_BACK_BELOW=64`: só faixas < 64 KiB copiadas de volta** | **0 e 0 de 1 191** | **7,09** |

- `blk-notes-k` (00:27) parou de apresentar aos 220 s, a única das últimas 54 rodadas: as notas liam os parâmetros do
  present por `read_into`. Lidos no lugar (`blk-notes-k2`), a rodada foi inteira, e os parâmetros são iguais em todo
  present (zeros, o token contando). Nada no present distingue o quadro preto; as notas saíram do código.
- Todo quadro, preto ou não, tem **um** desenho na textura mostrada e nenhuma limpeza: o passe final é gravado. O que
  separa os pretos: desde o present anterior o título gravou ~7 800 draws, 5 100 dispatches e 6 600 execuções indiretas,
  contra ~4 100, 2 900 e 3 500 nos outros. Os pretos são os presents que saem atrasados.
- Manter os slots que mudam de textura (`KEEP_SHOWN` 2) tira pouco, e o present que espera a placa não tira nada (o
  switch saiu do código).
- **A causa é a D-031.** Com `VICTORY_WC_NO_BACK=1`, o que os shaders escrevem em cópias de memória write-combined fica
  na placa. Uma página que a CPU escreve sobe inteira da memória do título e leva de volta os bytes velhos de um valor
  pequeno que os shaders escreveram ao lado (uma exposição, por exemplo); o passe final sai preto. Copiar tudo de volta
  zera os pretos e custa ~12 % (6,16 contra ~7). Copiar só as faixas curtas, ~800 por quadro e ~13 MB, zera igual e não
  custa nada: no perfil low (D-040). Não foi medido por que os pretos vêm com os presents atrasados; o provável é que
  seja quando a página da CPU sobe entre a escrita do shader e a leitura.
- fps sem o detector, mesma build (08:46–09:20): `wc-base-k` (o perfil como era) **7,01**, `wcsmall-k` (só as faixas
  curtas) **7,15**, `wcback-k` (tudo de volta) **6,57**. A cópia das faixas curtas não custa nada; a de tudo, ~6 %.

## 2026-12-06, manhã: visão geral (núcleos, threads, placa, memória)

`ov-k` (10:18, o perfil low atual) com o novo `scripts\sysload.ps1` ao lado (contadores do Windows a cada 5 s, 48
amostras de 4 a 8 min depois da carga) e `ov-tl-k` (10:29, `VICTORY_TIMELINE` de 3 quadros aos 420 s). Resumo e planos
em [VISAO-GERAL.md](VISAO-GERAL.md).

| Medida | Valor |
|---|---|
| fps de 4 a 8 min | 6,95 (`wcsmall-k`, mesmo perfil: 7,15) |
| Motor 3D da placa | 89 % de média, p10 77 %, p90 99 % (Compute ~96 %: o `VICTORY_CARD_AWAKE`) |
| CPU da máquina | 58 %; cada núcleo lógico 49–71 % |
| CPU do jogo | 5,6 núcleos; 155 threads; 747 ms de CPU por quadro (676 user + 71 kernel) |
| Por papel (núcleos) | jogo 2,48 (a thread principal 0,74); tradução thin 1,64 (8 × ~0,2); envio 0,45; heap 0,31; wide 0,14; registros 0,13; relay 0,07 |
| Memória | RAM livre 851 MB; privada 19,4 GB, working set 9,8 GB; VRAM 6 367 de 7 367 MB; compartilhada 5 833 de 7 463 MB |
| Medidor, por quadro | 149 ms; envio parado esperando a placa 42 ms (38,5 por um fill de upload em memória que shaders escrevem); 694 esperas de toda escrita de shader anterior; 2 971 mesh indiretos em 209 grupos; 7 018 fills na placa |
| Timeline, por quadro | placa rodando 69,9 ms e parada 54,5 ms entre ~10 submissões; da parada, 15,7 ms esperando a thread de envio |

- Texturas: refresh 5,6 ms e o passe do heap sobre elas 19,3 ms por quadro, ~2 % do tempo das etapas medidas.
- Os nomes das threads exigem `THREAD_QUERY_INFORMATION` (o direito limitado é recusado); o `sysload.ps1` usa esse.

## 2026-12-06, tarde: onde a placa passa o quadro (rumo aos 20 fps, D-041)

**Stamps por tipo de trabalho** (`stamps-k`, 11:07; `VICTORY_RT_STAMPS=1` agora marca todo draw, dispatch, grupo de mesh
e lista de passos na placa; os stamps deixam o quadro em ~210 ms contra ~149): por quadro, **dispatches de compute ~140 ms
em ~4 080**, grupos de mesh 22 ms em 235, draws 6 ms em 392, indiretos 6 ms em 356, passos na placa 1 ms. Uns ~22
pipelines de compute são ~75 % disso; os mais pesados são passes únicos de 2 a 17 ms (`7a071f90` 17, `39f0e9ae` 12,
`22f49712` 9) e `512416d9` (16 ms em 276 dispatches).

| Rodada | O que muda | fps lado A / lado B (mediana) |
|---|---|---|
| `bt-ab-k` | barreiras dos grupos do título fora / dentro (`VICTORY_BARRIER_TEST`, A/B de 30 s) | 6,92 / 6,85 (130 / 136 ms) |
| `skip3-ab-k` | os 3 passes únicos pesados pulados / não | **8,59** / 6,72 (105 / 137 ms) |
| `skip5124-ab-k` | `512416d9` pulado / não | 6,90 / 6,20 (133 / 138 ms) |
| `rs05-k` | render 960x540 (`VICTORY_RENDER_SCALE=0.5`), rodada inteira | **7,96** (contra 7,15 da `wcsmall-k`) |
| `pairs-ab-k2` | dois grupos do console por grupo do host / um (`VICTORY_WAVE_PAIRS`) | 6,18 / 6,06 (148 / 150 ms) |

- **Barreiras não são o custo** (+1 %): o censo mostra 86 % dos grupos de barreira sem escrita de UAV antes (texturas
  entre render target, leitura e "sem acesso", que o host já ordena). `VICTORY_GROUP_WAITS=writes` (deixa de esperar
  nesses) ficou como switch, desligado.
- **Os passes pesados pesam de verdade:** sem os três, +28 %; sem `512416d9`, +11 %. As imagens (`skip3-pics-k`) mostram
  pouca diferença numa cena de corte (o contorno do personagem fica mais borrado sem eles).
- **A resolução ajuda pouco:** 960x540 dá +11 %. O trabalho da placa segue só em parte os pixels.
- **Os shaders traduzidos** (`save-k`, `VICTORY_SHADER_SAVE`, fora do repositório): de 1 123 programas de compute, 573 têm
  grupos de 32 threads sem LDS, que numa onda de 64 deixam metade das lanes paradas (o console roda onda de 32); 444 já
  enchem ondas de 64; 56 têm menos de 32 threads; 26 têm 32 com LDS ou barreiras; 22 são várias ondas do console com
  padding (D-033/D-034).
- **Dois grupos do console por onda** (`VICTORY_WAVE_PAIRS`, novo, desligado por padrão): o tradutor roda dois grupos
  de 32 num grupo de 64 do host e responde por metade às operações de onda (id do grupo e da thread, índice da lane,
  readfirst, leituras entre lanes, reduções, any/all); o que não tem forma por metade (ballot, prefixos) volta ao jeito
  de antes. 9 dos 13 mais pesados saíram em pares, validados e com pipeline na RX 580; no jogo, 154 de 763. **Ganho de
  +2 % só**, e a tradução com pares fica ~14 % abaixo da base nos dois lados (6,14 contra 7,15; todo descritor do heap
  vira não-uniforme por segurança). Os passes pesados não são segurados pelas lanes paradas. Fica desligado.
- `pairs-ab-k` (12:23) não vale: a chave do cache mudou (hits 0, misses 1 942) e a rodada inteira compilou pipelines.

**Cortes de qualidade, rodadas inteiras** (fps de 4 a 8 min):

| Rodada | O que muda | fps |
|---|---|---|
| `wcsmall-k` | o perfil (base) | 7,15 |
| `rs05-k` | render 960x540 | 7,96 |
| `cut-half-k` | 960x540 e os 4 passes pesados (`7a071f90`, `39f0e9ae`, `22f49712`, `512416d9`) em quadros alternados (`VICTORY_HALF_RATE`) | 7,48 |
| **`cut-skip-k`** | **960x540 e os 4 passes pulados** | **9,19** |
| `win95-k` | janelas na VRAM até 95 % (`VICTORY_CARD_WINDOWS_PERCENT=95`) | 6,65 |

- O teto dos cortes medidos é ~9,2 fps (+29 %), com custo de imagem. Os quadros alternados renderam menos que o
  esperado (abaixo de 960x540 sozinho); não está explicado.
- **Janelas até 95 %:** a VRAM foi a 6 982 de 7 367 MB (a meta da D-041), mas a RAM livre quase não mudou (965 contra
  851 MB) e a memória compartilhada também não (5 980 contra 5 833): o lado da CPU de uma janela fica na memória do
  título, que é RAM do mesmo jeito. Não entra no perfil.
- As rodadas da build das 12:22 saíram 5–10 % abaixo das anteriores, com o cache quente (hits 3 191, misses 0);
  `base-k5` diz se é variação ou custo.
- **As formas baratas de float na RX 580** (`VICTORY_GCN_FLOAT=7`, novo: o produto "legacy" com uma comparação ou
  nenhuma, máximo e mínimo do host, med3 como mínimo de máximo; exatas a menos do sinal de um zero): nos 13 programas
  mais pesados o DXIL cai de 1 a 23 % (mediana ~6 %) e as comparações de float de 25 a 40 %. Em `512416d9` só 1 %: os
  fatores não são limitados, e a comparação fica. O bit 16 (`PLAIN`, não exato) torna todo produto legacy simples, para
  medir o teto.
- A chave do cache de traduções do jogo (`shader_cache.rs`) usa uma lista fixa de switches, `host_settings` e a versão do
  tradutor, não a fonte: uma mudança do tradutor só chega às rodadas se mudar `host_settings` (como `VICTORY_GCN_FLOAT`,
  por `host_rdna`) ou com `VICTORY_SHADER_FRESH=1`.
- **A espera da thread de envio** (`placed-ab-k`, 13:50; `VICTORY_PLACED_ORDER=1` corta a submissão atrás da cópia "at
  its place" em vez de recusá-la e esperar os voos, A/B de 30 s): 6,57 contra 6,55 fps; as recusas caem de 0,5 para 0,25
  por quadro (a outra metade tem outro motivo) e os quadros com blips sobem de 24 para 48. Não entra.
- `base-k5` (6,70) rodou junto com os testes do workspace (que também desenham na placa): não vale como base; `base-k6`
  mede a build limpa.
- **O que ainda pesa no código** (os 13 mais pesados juntos, com `VICTORY_GCN_FLOAT=7`, ~115 mil instruções DXIL):
  FMad ~10 500 (trabalho de verdade), seleções 10 %, comparações de float 7 %, ~8 400 FAbs e ~6 000 FMin. Os dois
  últimos são a comparação única de cada produto legacy cujos fatores não se provam finitos: FMin(|a|,|b|) == 0 e uma
  seleção. Na GCN o FAbs é modificador grátis, então essa forma poupa ~1 instrução por produto de 4. O resto é carga e
  amostragem. A tradução não infla muito além disso: o tempo é sobretudo trabalho que a RX 580 faz mais devagar que o
  console.
- **As formas de float em rodada** (chave nova do cache: toda a tradução e os ~3 000 pipelines de novo):
  `gcn7-k` (fria) 2,81 fps; `gcn7-k2` caiu com "a host command list did not close" (0x80004005) no primeiro quadro do
  mundo; `gcn23-k` (fria) 3,04; `gcn23-k2` caiu igual, na introdução; `gcn7-k3` 2,46, ainda compilando (343 misses, 390
  pipelines sendo feitos no fim). **Uma chave nova leva duas ou três rodadas para esquentar**, e as quedas "did not close"
  de hoje vieram todas em rodadas esquentando, com dezenas de primeiros binds por quadro (o item 47).
- **`gcn7-dbg-k`** (14:42, a mesma chave com a debug layer): 5,18 fps, já quente (0 pipelines sendo feitos), sem
  nenhuma mensagem da debug layer e sem "did not close". **`gcn7-k4`** (14:56, quente, 0 sendo feitos): **7,32 fps**,
  contra 7,15 de `wcsmall-k` (a base com o perfil de hoje) e 6,95/7,01 de `ov-k`/`wc-base-k`: +2 a +5 %, perto do ruído
  entre rodadas (~0,2 fps). `gcn7-k5` repete.
- **O cache do driver segura ~1 GB** (`%LOCALAPPDATA%\AMD\DxcCache`: o arquivo maior está em 935 MB, mais 190 MB): um
  conjunto de ~3 000 pipelines de outra chave empurra o anterior para fora. Por isso `gcn7-k3` ainda compilava (rodou
  depois de `gcn23-k`/`gcn23-k2`). Os lotes passam a agrupar as rodadas por chave, e `.local\analysis\world.py` mostra a
  coluna `making` (mediana dos pipelines sendo feitos na janela de 4 a 8 min): uma rodada só vale como medida com ela
  perto de 0.
- **No corte melhor (`cut-skip-k`, 9,19 fps), o limite passa a ser a thread de envio.** Ela trabalha 100,7 ms de cada
  quadro de 112,5 ms (90 %; em `ov-k` 123,6 de 149 ms), e a placa fica 35,8 ms parada por quadro, 29,9 deles enquanto
  essa thread trabalhava ("idle behind us"; em `ov-k` 16,1 e 10,4). O que ela faz por quadro (médias da janela): 28,8 ms
  com as cópias na memória da placa (passes de hash e compare), 27,2 nos passos das listas (17,2 de refreshes, ~10 000
  por quadro, ~9 000 sem nada a copiar), 6,7 perguntando ao write watch, 6,3 planejando os passos na placa, 5,8 pondo os
  bytes do título sob as escritas dos voos, 1,3 enviando. A 20 fps o quadro inteiro tem 50 ms: **o trabalho serial dessa
  thread precisa cair pela metade ou ir para várias threads** (a CPU tem núcleos livres: 63 % no corte).
- `gcn7-k5` (15:19, quente): 6,77 fps. Com `gcn7-k4` (7,32), média 7,05: **as formas de float da GCN não mudam o fps**
  além do ruído entre rodadas (±0,3). `elow-n1` (15:07, as configurações do título no mínimo, chave de sempre): 7,01,
  também nada, como em 05/12.

## 2026-12-11: as ideias do VODKA (skuza-oss/vodka) — threads de lista, tearing, builds

**Threads que traduzem as listas** (`VICTORY_THIN_THREADS`, 8 por padrão e nunca medido; no VODKA, num 6C/12T, 6
ganharam de 10 por 5,4 %), no corte, alternadas (build `diag` das 07:50), estado rápido do `Present`:

| Rodadas | threads | fps | ms de tradução por quadro (todas as threads, no início) |
|---|---|---|---|
| `th8-cut-k` / `k2` | 8 | 11,18 / 11,30 (11,24) | 143 |
| `th6-cut-k` / `k2` | 6 | 11,59 / 11,50 (11,55) | 99 |
| `th10-cut-k` / `k2` | 10 | 10,39 / 11,21 (10,80) | 167 |

Menos threads, um pouco mais de fps (+2,8 % com 6), na mesma direção do VODKA: o trabalho é o mesmo, mas com mais
threads ele custa mais tempo de CPU somado (as threads disputam núcleos com as ~50 do título). 4 threads no lote seguinte.
**`tr1-cut-k`** (`VICTORY_TEARING=1`): a swap chain aceitou o tearing (`tearing=true`, nenhum present recusado), 11,30 fps,
`Present` 0,2–0,5 ms: no estado rápido não há o que ganhar; falta o estado lento (monitor ligado).

**Builds, subnormais, densidade, 4 threads** (lote 2, no corte, alternados; `release` e `relv3` com um aquecimento
cada antes, porque o driver guarda o cache pelo caminho do exe; todos com a feature `diagnostics`):

| Rodadas | o que muda | fps | média |
|---|---|---|---|
| `bd-diag-k` / `k2` | `target\diag` (sem LTO, 16 codegen-units: o de sempre) | 11,29 / 11,22 | 11,26 |
| `bd-rel-k` / `k2` | `target\release` (LTO "thin", 1 codegen-unit) | 11,29 / 11,39 | 11,34 |
| `bd-v3-k` / `k2` | LTO "fat" + `-C target-cpu=x86-64-v3` | 11,40 / 11,41 | 11,41 |
| `fz1-cut-k` / `k2` | `VICTORY_FLUSH_DENORMALS=1` (diag) | 11,33 / 11,46 | 11,40 |
| `pop5-cut-k` / `k2` | `VICTORY_CROWD=0.5`, `VICTORY_TRAFFIC=0.5` (diag) | 11,77 / 11,64 | **11,71** |
| `th4-cut-k` / `k2` | `VICTORY_THIN_THREADS=4` (diag) | 11,57 / 11,32 | 11,45 |

- **O build quase não muda o fps aqui** (+1,3 % no máximo, dentro do ruído de ±0,3): no VODKA o LTO "fat" com PGO deu
  +4,1 fps numa máquina em que a CPU limita; aqui o tempo da cadeia está no driver, no kernel (`Present`, write watch) e
  na placa, não no nosso código Rust. O `diag` segue como o build de medir e de jogar.
- Subnormais zerados: neutro. Ficam desligados (são o comportamento do console, mas não pesam aqui).
- **Densidade 0,5: +4 %** (11,71 contra 11,26), com os 5 getters do título trocados (3 de pessoas, 2 de carros) e ~4 %
  menos draws por quadro; nenhuma queda. É uma troca de qualidade (menos gente e carros na rua).
- 4 threads de lista: 11,45 (a segunda rodada já com a tela ligada pelo usuário), ~ 6 threads (11,55), acima de 8.
  A tradução custa 73 ms de CPU somada por quadro com 4, 99 com 6, 143 com 8.
- `bd-diag-k3` (13:09): o `Present` em 0,2 ms até as 13:15 e ~14 ms dali ao fim (10,59 fps): às 13:16 o usuário
  escreveu no app do Claude, por cima do jogo.

**O estado lento do `Present` é uma janela por cima do jogo** (ou o jogo sem o foco), não a tela desligada: com a tela
ligada e o jogo na frente, sozinho, o `Present` ficou em 0,2 ms (`th4-cut-k2`, `bd-diag-k3` até as 13:15). Com uma
janela nossa sempre por cima, num canto, sem tomar o foco (`ov-*`), ~14 ms desde o primeiro minuto. Aí o DWM compõe a
tela e cada `Present` espera a composição (60 Hz). Quem joga com o jogo sozinho na tela está no estado rápido.

| Rodadas (janela por cima) | o que muda | fps | `Present` | placa parada atrás da thread que envia |
|---|---|---|---|---|
| `ov-base-k` | nada | 10,30 | 13,3 ms | 16,2 ms |
| `ov-tr1-k` | `VICTORY_TEARING=1` | 10,05 | 14,8 ms | 23,4 ms |
| `ov-pa1-k` | `VICTORY_PRESENT_ASIDE=1` | 10,30 | 14,4 ms (noutra thread) | 19,5 ms |
| `ov-base-k2` | nada | 10,15 | 14,7 ms | 16,7 ms |
| `ov-pa1-k2` | `VICTORY_PRESENT_ASIDE=1` | 10,55 | 14,7 ms (noutra thread) | 15,5 ms |

O tearing não ajuda com a tela composta (o Windows só deixa rasgar em flip independente, o jogo sozinho na tela, onde o
`Present` já não custa nada); a segunda rodada dele foi pulada. O `Present` à parte: 10,43 contra 10,23 (+2 %, ruído).
Com uma janela por cima, o jogo perde ~9 % (10,2–10,4 contra 11,26).

`thd-cut-k` (14:37, build com o padrão novo, nada setado): `threads=6` no log; 10,41 fps com o `Present` em 14 ms (o
estado lento, o usuário no PC), contra 10,23 de `ov-base` nesse estado.

**A thread de envio, com 6 threads de lista** (perfil `prof-cut3-k`, 360–420 s; o `Present` lento nessa rodada):
`Present` 27 %, `NtGetWriteWatch` 7,9 %, **a volta por todas as cópias na memória da placa atrás das poucas que mudaram
(`card_dirty`) 6,5 %**, `RtlAllocateHeap` 4,9 %, `Host::submit` 4,3 %, o driver criando descritores (`fn_ee10`) 4,3 %.
A volta virou uma lista que a escrita preenche (`TOUCHED`; `VICTORY_CARD_TOUCHED=0` volta ao de antes), alternado no
corte, três pares (o `Present` em 0,2 ms em todos):

| Rodadas | cópias que mudaram | fps | placa parada atrás da thread que envia |
|---|---|---|---|
| `ct1-cut-k2`, `tq1-cut-k`, `tq1-cut-k2` | da lista | 11,72 / 11,55 / 11,59 (11,62) | 12,8 / 14,7 / 14,1 ms |
| `ct0-cut-k2`, `tq0-cut-k`, `tq0-cut-k2` | volta por todas | 11,48 / 11,59 / 11,51 (11,53) | 13,2 / 13,8 / 14,1 ms |

+0,8 %, ruído: no corte a placa é o outro limite. No perfil depois (`prof-cut4-k`, `Present` 0,25 ms, 11,38 fps) a volta
sumiu da thread de envio; o que fica nela: `NtGetWriteWatch` 12 %, `fn_ee10` 8,5 %, `Host::submit` 7,1 %,
`RtlAllocateHeap` 4,9 %, `stale_under_flights` 3,2 %. (Um perfil se lê com o PDB do exe que rodou: os de agora guardam
uma cópia em `D:\gtavilow-data\prof\<nome>.bin`.)

**O write watch** (73 % do `NtGetWriteWatch` da thread de envio vem do `ask_run`): por quadro, ~217 perguntas ao kernel
sobre ~1,5 GB em 5,0 ms (todas as threads), 207 delas recusadas (um trecho que cruza duas reservas, partido ao meio).
Com o tempo das recusas contado (`rfz-cut-k`, 17:42): **0,86 ms**. O custo está nas ~10 perguntas que andam pelas
páginas, não nas recusas: guardar onde as reservas acabam pouparia pouco. (`rfz-cut-k` fez 13,39 fps com 677 draws por
quadro, contra ~1 100 nas outras: outra cena, provavelmente o jogo mexido; o fps dela não entra em comparação.)
O `VICTORY_JOIN_PARTS` (partes de envio juntadas, que estava no checklist da Fase 3) já é 8 no perfil low.

**Envio por partes** (o `sendprep.rs` do VODKA: um envio grande vai à placa em grupos, para ela rodar o primeiro
enquanto a CPU prepara o seguinte). Primeiro, quantas partes juntar numa preparação (`VICTORY_JOIN_PARTS`), alternado no
corte (lote `jn*`, 17:24–18:39); "placa parada atrás de nós" e "thread esperando a placa" são do relógio da placa, nos
minutos 4 a 8 (`clock.py` no scratchpad):

| Rodadas | partes juntadas | fps | placa parada atrás de nós | thread de envio esperando a placa |
|---|---|---|---|---|
| `jn8-cut-k2` | 8 (o perfil) | 11,50 | 10,5 ms | 15,7 ms |
| `jn1-cut-k`, `jn1-cut-k2` | 1 | 11,51 / 11,49 | 11,0 / 10,1 ms | 2,7 / 3,8 ms |
| `jn4-cut-k` | 4 | 11,62 | 9,6 ms | 15,3 ms |

Fora da conta: `jn8-cut-k` (13,03 fps com 725 draws por quadro, outra cena) e `jn4-cut-k2` (10,45, com o `Present` lento,
13,8 ms). Com uma parte por vez a thread quase não espera a placa, mas o fps é o mesmo: o tempo vai para outro lugar.

Depois, o corte em si (`VICTORY_SPLIT_SEND`, build das 19:5x): `2` corta em dois, na metade do peso (listas, passos e
64 KiB de cópia), o envio que acha a placa parada; `3` corta todo envio de peso ≥ 512, parada ou não, como o VODKA
(lote `ss*`, 18:45–20:52):

| Rodadas | modo | `Present` | fps | envios cortados por quadro (de ~15) | placa parada atrás de nós | thread esperando a placa |
|---|---|---|---|---|---|---|
| `ss3-cut-k` | 3 | rápido (0,3 ms) | 11,46 | 6,2 (171 listas neles) | 11,3 ms | 4,4 ms |
| `ss2-cut-k` | 2 | rápido (0,2 ms) | 11,79 | 0,01 | 7,6 ms | 14,1 ms |
| `ss0-cut-k`, `ss0-cut-k2`, `ss0-cut-k3` | 0 | lento (14,0–14,7 ms) | 10,42 / 10,34 / 10,37 | — | 10,3 / 13,0 / 11,9 ms | 19,4 / 15,2 / 16,1 ms |
| `ss3-cut-k2` | 3 | lento (12,9 ms) | 10,42 | 6,2 | 11,7 ms | 7,4 ms |
| `ss2-cut-k2` | 2 | lento (14,1 ms) | 10,54 | 0,04 | 8,6 ms | 19,0 ms |

Neutro: o modo 3 faz 11,46 contra 11,50 da base com o `Present` rápido e 10,42 contra 10,34/10,37 com ele lento. Corta de
verdade (6 envios por quadro) e a thread espera menos a placa, mas a placa continua parada ~11 ms por quadro atrás de nós.
Só 0,02 a 0,08 dos ~15 envios por quadro acham a placa parada: ela termina o anterior **no meio da preparação** do
seguinte, depois da hora em que o corte olha. O que a deixa esperando é o custo fixo de cada envio (perguntas ao write
watch, as cópias de bytes do título, a atualização na frente), que não diminui com menos listas por vez. (`ss2-cut-k`,
11,79, ficou acima da base sem cortar quase nada: ruído. `ss1` não rodou: com `-Minutes 30` cada rodada levou 30 min.)

## 2026-12-12, madrugada: o custo fixo de cada envio (D-054)

**Onde vai a thread de envio**, pela linha "preparing per frame" (só no `diag`), média dos minutos 4 a 8, base `jn8-cut-k2`
(quadro de ~84 ms; `prep.py` no scratchpad):

| Etapa | ms por quadro |
|---|---|
| esperando voos que o envio lê | 14,3 |
| refreshes (~9 700, 8 800 deles já sabidos sem nada a copiar) | 13,4 |
| esperando, no fim, os registros dos heaps | 10,4 |
| planejando os passos feitos na placa | 8,3 |
| cópias na memória da placa | 8,1 |
| perguntando ao write watch | 6,6 |
| bytes do título sob as escritas dos voos | 6,4 |
| copies e fills | 3,0 |
| mandando as listas | 1,2 |

Com os envios cortados (`jn1`, `ss3`), a espera pelos heaps sobe para 15–16 ms: cada envio pede uma rodada. **Os
registros dos heaps** (a thread `victory-heap-sync`, os descritores que o título escreve direto no heap dele) custam
~32 ms por quadro em ~2 ms por rodada: 11,6 ms perguntando ao write watch, 3,9 lendo e comparando, 11,8 criando ~17 000
views. **Os refreshes**: 22 400 por quadro sobre 18 GB de faixas, 7,5 GB só olhados e achados iguais; 325 perguntas ao
write watch, 16,4 ms (todas as threads).

**Linha do tempo** (`tl-cut2-k`, janelas aos 400 e 470 s, 6 quadros cada, o `Present` lento numa delas): a placa parada
24 e 7 ms por quadro entre os envios, pouco disso atrás dos heaps (0,4 ms na primeira, 1,4 ms "fora dos nossos spans"
na thread dos heaps na segunda). Os 11,6 ms de `victory-under-5` na primeira são um trabalhador parado desde antes da
janela: artefato.

**Renderer port 2** (`VICTORY_PORT_DESCRIPTORS=1`: as escritas do título marcam os slots, sem perguntar ao write watch
pelo heap), alternado: `pd1-cut-k` 11,60, `pd0-cut-k` 11,59, `pd1-cut-k2` 11,66 fps (o `Present` rápido). Neutro, e a
espera pelos heaps no fim do envio sobe (14,5 / 13,2 ms contra 9,3).

**O que esvazia a placa.** A cada 2 ou 3 quadros um envio espera ~50 ms por todos os voos (17–31 ms por quadro): os passos
na placa o recusam (`BEHIND_PLACED`). Um fill de 0x180 bytes no anel de constantes do título (memória de upload, dentro de
0x1bb70000+0xae00000, que uma view de tabela declara escrever) está na mesma lista que uma cópia que escreve nele no meio
da lista. A linha "renderer port RT" conta 0,15–0,31 desses envios por quadro. **`VICTORY_PORT_RT=1`** (a ordem da
`VICTORY_PLACED_ORDER`, o corte atrás da lista da cópia e o fill que tira os bytes da origem da cópia), alternado:
`rt1-cut-k` 11,25, `rt0-cut-k` 11,65, `rt1-cut-k2` 11,44, `rt0-cut-k2` 11,50. O caso é o da cópia na mesma lista
(0,28 / 0,15 por quadro deixados esperando), e o fill nunca foi tirado da origem (0,0 por quadro): os recusados continuam
recusados, e os bytes do título sob os voos custam mais (9,5–11 ms contra 6). Mesmo eliminadas, essas esperas pesam pouco:
depois de cada uma a placa só fica parada o tempo de preparar um envio (~1 ms por quadro).

**O teto deste lado.** A placa trabalha ~86 % do quadro no corte (parada ~12 ms em ~84, ~8 deles atrás da thread de envio).
O custo fixo de cada envio está espalhado por vários mecanismos de poucos ms cada, e nenhum switch pronto o derruba. Sem
preparo nenhum, o ganho máximo no corte seria ~14 %.

## 2026-12-10 (noite): a thread que envia — o `Present`, os buffers da swap chain e onde está a cadeia

**Onde a CPU dela vai** (`prof-cut2-k`, corte 960x540, pilhas a cada 4 ms de 360 a 420 s; relatório em
`D:\gtavilow-data\prof\prof-cut2-k.report.txt`): **32 % das amostras dela no `NtGdiDdDDIPresent`** (~15 ms por quadro),
`NtGetWriteWatch` 8 %, o driver 6 %, o `retain` de `Weak<Shadow>` 6 %, `Host::submit` 5 %. A divisão do trabalho dela por
quadro no corte: passos das listas 21,5–23,7 ms (refreshes 13–15, ~6 000–9 700 deles, 85–90 % sem nada a copiar), cópias
na memória da placa 10,9–13,0, os bytes do título sob as escritas dos voos 7,4–7,8, write watch 6,7–6,8, o plano dos
passos na placa 6,3–6,5; esperas: pelos voos 11,6–13,1, pelos registros dos heaps no fim 11,3–14,1.

**O `Present` espera a placa, mas tem dois estados.** Novo na linha do relógio da placa: quanto o `Present` levou e quanto da
placa parada caiu dentro dele (`swo2-cut-k`): **15,0 ms por quadro, e a placa parada 0,0 ms dele**. Os ~12 ms de placa
parada atrás da thread que envia são outros.

**Três buffers na swap chain** (`VICTORY_SWAP_BUFFERS=3`; eram 2: com flips, o `Present` do quadro n espera o buffer que
o quadro n-2 mostrou), alternados:

| Rodadas | buffers | fps | placa parada atrás da thread que envia | `Present` |
|---|---|---|---|---|
| `sw2-cut-k` / `k2` (corte) | 2 | 10,25 / 10,23 | 14,0 / 12,6 ms | 15,6 / 13,7 ms |
| `sw3-cut-k` / `k2` (corte) | 3 | 10,32 / 10,41 | 9,7 / 10,7 ms | 14,0 / 12,9 ms |
| `sw2-base-k` / `k2` (base) | 2 | 9,20 / 10,17 | 11,9 / 6,8 ms | 13,6 / 0,3 ms |
| `sw3-base-k` / `k2` (base) | 3 | 10,06 / 10,00 | 7,8 / 10,2 ms | 0,2 / 0,2 ms |

**O estado da janela custa ~10 %.** O `Present` fica em ~14 ms por quadro a rodada inteira (já nos menus) ou em ~0,2 ms
a rodada inteira; muda com o horário (todas as rodadas de 16h a 17h20 lentas, as de depois de 17h45 rápidas), não com os
buffers, e o PC não desliga a tela (`powercfg`: nunca) nem tem protetor. Suspeita: o monitor desligado (sem composição do
DWM). No corte, as rodadas lentas fizeram 10,03–10,42 fps e as rápidas **11,20–11,45**; na base, 9,20 contra 10,00–10,17.
Quem joga com a tela ligada está no estado lento.

**O `Present` numa thread própria** (`VICTORY_PRESENT_ASIDE=1`: a próxima apresentação espera por ele antes de tocar na swap
chain; o medidor de quadros conta o status da anterior), no estado rápido: `pa0-cut-k` / `k2` 11,45 / 11,33 fps,
`pa1-cut-k` / `k2` 11,20 / 11,42 — neutro, sem pânico nem falha de apresentação. No estado lento, falta medir.

**A cadeia de um quadro** (`tl-cut-k`, linha do tempo de três quadros a 420 s; a gravação deixa os quadros lentos, 537 ms
em média, então só a ordem vale): no quadro representativo (106 ms), a cadeia até o `Present` passa pelas threads que
traduzem as listas do título ("a long list call" 23,6 ms, "recording: inside our list calls" 8,9 ms). No perfil, essas
threads usam ~2,1 núcleos, e o `draw::State::bind_as` está em 71 % das amostras delas (`execute_indirect` 43 %,
`end_mesh_run` 34 %), com o driver (`amdxc64`) a 15–19 % criando descriptors.

## 2026-12-10 (tarde): os escalares do console em registradores vetoriais (`VICTORY_SGPR_FIRST`)

**A causa:** o console guarda em SGPRs o que as cargas escalares (`s_buffer_load`, `s_load`) trazem: limites de laço,
índices, constantes. A tradução faz delas cargas de buffer (`rawBufferLoad`), que o compilador da AMD responde em VGPRs
e mantém lá, junto com a conta inteira e os contadores de laço que vêm depois. No `8cb27ccf`, `s104` e `s27` (os limites
do laço principal) ficam em `v19` e `v7`, e os contadores vão junto (`v_mov_b32 v110, s51`). O compilador sabe que são
uniformes (desvia por `s_cbranch_vccz`, sem `exec`), só não os põe em registradores escalares.

**A correção:** cada dword que uma carga escalar escreve é lido da primeira lane (`WaveReadLaneFirst`), e o compilador
o guarda num SGPR. Isso só não muda nada quando o valor é igual em todas as lanes da onda do host, o que a tradução não
garante: o valor próprio de um laço de waterfall, ou uma contagem depois de um laço que as lanes deixam em voltas
diferentes. Por isso o experimento levou uma análise de quais valores podem divergir entre lanes (`bitcode/uniform.rs`: as entradas da
própria lane, o que um operando tem, e as junções desde um desvio sobre um valor assim até o pós-dominador mais próximo).
As leituras dos que podem divergir são desfeitas antes da limpeza.

RGA (gfx900, `=23`), os 25 programas dos trechos mais caros, VGPRs / ondas / instruções ISA:

| Programa | antes | só cargas, sem waterfall | todo compute, com a análise |
|---|---|---|---|
| `b48d48f8` | 147 / 1 / 9 584 | 110 / 2 / 11 076 | 112 / 2 / 10 727 |
| `13698681` | 155 / 1 / 1 879 | 127 / 2 / 2 959 | 127 / 2 / 2 959 |
| `5aaa5696` | 45 / 5 / 647 | 36 / 7 / 1 166 | 36 / 7 / 1 166 |
| `aac91f96` | 174 / 1 / 26 025 | (fora) | 145 / 1 / 29 350 |
| `a64f464c` | 191 / 1 / 1 818 | 153 / 1 / 2 625 | 153 / 1 / 2 606 |
| `0a5ecfee` | 240 / 1 / 8 478 | 214 / 1 / 9 189 | 216 / 1 / 8 723 |
| `22f49712` | 113 / 2 / 3 351 | 99 / 2 / 3 570 | 99 / 2 / 3 570 |
| `8cb27ccf` | 158 / 1 / 2 322 | 157 / 1 / 2 365 | 157 / 1 / 2 365 |

- O custo: uma leitura da primeira lane e um `s_cselect` (o compilador dá 0 quando nenhuma lane está ativa) por dword,
  de 2 a 80 % mais instruções; em alguns, SGPRs no teto de 104 e derrame deles em lanes de VGPR (`v_writelane`).
- Ler a lane 0 (`WaveReadLaneAt`) em vez da primeira ativa é pior: o compilador não põe o resultado num SGPR. Fixar também
  todo resultado de ALU escalar deixa o laço do `8cb27ccf` escalar como no console, mas estoura os SGPRs (157 → 150).

**No jogo** (cela, saves de 08/12, as teclas do título só, medidor de trechos; fps de 4 a 8 min depois da carga). Primeiro
todo programa de compute (a correção num exe à parte, `target\sgfa`), depois só os três que o RGA dá com mais ondas
(`13698681`, `5aaa5696`, `b48d48f8`, por hash):

| Rodadas | fps | tempo da placa por quadro | trecho do `13698681` e do `5aaa5696` (38 dispatches) | rodadas de mesh |
|---|---|---|---|---|
| `sgb-k` / `sgb-k2` (base) | 9,80 / 9,95 | 76,0 / 75,3 ms | 4,49 / — ms | 11,6 / 11,2 ms |
| `sgf-k` / `sgf-k2` (todo compute) | 9,79 / 9,74 | 76,9 / 76,2 ms | 4,57 / — ms | 12,3 / 12,0 ms |
| `lsb-k` / `lsb-k2` (base) | 9,64 / 8,78 | 76,2 / 76,5 ms | 4,50 / 4,45 ms | 11,8 / 11,8 ms |
| `lst-k` / `lst-k2` (os três) | 9,81 / 8,86 | 76,0 / 76,4 ms | 4,45 / 4,48 ms | 11,5 / 11,9 ms |

- **Nada muda no jogo.** Os passes de um dispatch ficam iguais a ±0,01 ms (`22f49712` 6,11, `34fb51b8` 4,03, `39f0e9ae`
  4,05, `8cb27ccf` 0,72), o trecho dos três programas também. Com todo compute, as rodadas de mesh perdem ~0,75 ms.
- Uma primeira leitura deu o trecho caindo de 4,56 para 2,28 ms: era o analisador. O conteúdo de um trecho é escrito com
  os nomes numa ordem que muda de rodada para rodada, e a média por nome dividiu o trecho por dois. Comparar trechos rodada
  a rodada (o `segs.py` sozinho, por rodada), não pela média de nomes.
- O RGA compila para gfx900 com o compilador do pacote dele; o driver da RX 580 (gfx803) compila o mesmo DXIL de outro
  jeito, e nada o mostra (D-051). O código ficou no branch local `exp/sgpr-first`.

## 2026-12-10: os passes que o medidor revelou, no RGA

Os 25 programas dos trechos mais caros (`D:\gtavilow-data\seg-test`), traduzidos como no jogo (`=23`, onda de 64), gfx900,
contra os VGPRs que o console usa (o maior `v` do código do console):

| Programa | console | nossos | ondas | instruções ISA |
|---|---|---|---|---|
| `13698681` | 38 | 155 | 1 | 1 879 |
| `8cb27ccf` | 48 | 158 | 1 | 2 322 |
| `39f0e9ae` | 49 | 256 + 2,7 KB de spill | 1 | 96 084 |
| `0a5ecfee` | 74 | 240 | 1 | 8 478 |
| `5cf00dc3` | 87 | 256 | 1 | 9 991 |
| `a64f464c` | 85 | 191 | 1 | 1 818 |
| `a3d1a26a` | 95 | 256 + spill | 1 | 2 403 |
| `aac91f96` / `3d547602` / `3e7e04c0` | 130–131 | 168–174 | 1 | 23–26 mil |
| `22f49712` | 88 | 113 | 2 | 3 351 |
| `34fb51b8` | 63 | 78 | 3 | 1 793 |

- **Os inflados (2–4× os registradores do console) são os de laços e escalarização:** 31–45 `readlane`/`readfirstlane`
  no console, contra 2–3 nos que não incham (`34fb51b8`, `22f49712`). Somam ~10 ms dos 67 dos trechos.
- **No `8cb27ccf` o pico (142 VGPRs) está num filtro de laços aninhados** que carregam 24 acumuladores (24 phis em cada
  cabeça de laço no DXIL). O console fecha esses laços por comparação escalar (`s_cmp` + `s_cbranch_scc`), uniforme;
  o compilador da AMD copia os contadores escalares para VGPRs (`v_mov_b32 v111, s53`): trata o laço como divergente e
  guarda tudo por lane. A condição de dentro do laço (o pixel dentro da imagem) é por lane.
- O `34fb51b8` (4 ms) não incha (78 VGPRs, 3 ondas): o custo dele é o trabalho.
- Em 07/12 o atalho direto (cargas escalares por `WaveReadLaneFirst`) não mudou os registradores. Corrigir isso é fazer o
  compilador ver como uniforme o que o console tem em registradores escalares: trabalho grande no tradutor, para um ganho
  de até ~5 ms por quadro.

## 2026-12-10: o tempo da placa por trechos entre barreiras (VICTORY_RT_STAMPS=3)

Um modo novo de stamps: só onde a placa já espera (os grupos de barreiras do título e o fecho de cada lista), nenhum em
volta de cada draw e dispatch. Cada trecho vai aos pipelines gravados nele, divididos pela quantidade de cada um.
`.local\analysis\segs.py` faz a média de 4 a 8 min. Custo: `seg-k` 11,00 fps contra `g-base-k5` 11,34 (−3 %; o
`=1` dobrava o quadro). Por quadro, `seg-k`: 555 trechos, 66,9 ms neles (de ~91 ms de quadro):

| Pipeline (a sua parte dos trechos) | ms por quadro | por quadro |
|---|---|---|
| rodadas de mesh seguradas | 7,72 | 128 |
| `22f49712` | 6,13 | 1 |
| `34fb51b8` | 3,99 | 1 |
| `39f0e9ae` | 3,78 | 1 |
| `5cf00dc3`, `0a5ecfee` | 1,63 cada | 1 |
| draws `64310162`/`f758c2f8`, `7affbd5b`/`6318f669` | 1,43, 1,33 | 55, 1 |
| `940c2635`, `2dc364df` | 1,07 cada | 1 |
| `512416d9` | **0,29** | 145 |

- **Os stamps de `=1` enganavam nos passes de muitos dispatches pequenos:** o `512416d9` (9,6 ms por eles) custa 0,3; as
  rodadas de mesh, 7,7 e não 22. Os de um dispatch só batem (`22f49712` 6,1 contra 7,4).
- **Aparece um que não estava na lista:** `34fb51b8`, 4 ms num dispatch. E trechos de vários compute juntos:
  `5aaa5696` + `13698681` + `a1bf269d` + `348e1e8c` 4,2 ms; `b48d48f8` + `aac91f96` + … 2,0 ms.
- O que fica fora dos trechos (~24 ms): a placa parada (~8 %), e o nosso trabalho antes da primeira obra de cada lista.

## 2026-12-10: a GPU primeiro — as configurações mínimas e o 22f49712

Alternados (D-048), dos mesmos saves, só as teclas do título (a câmera parada, mas a cena ainda muda: 676–1 127 draws):

| Rodada | fps | placa ocupada | a thread que envia esperando a placa |
|---|---|---|---|
| `g-base-k` / `k2` / `k3` / `k4` | 10,20 / 10,27 / 11,56 / 11,56 | 92–93 % | 36–42 ms por quadro |
| `g-elow-k` / `k2` / `k3` / `k4` (configurações mínimas do título) | 11,49 / 10,42 / 11,81 / 11,56 | 92–93 % | 35–37 ms |
| `g-skip22-k` / `k2` (`22f49712` pulado) | 11,17 / 10,96 | — | — |

- **A base é limitada pela placa** (92 % ocupada, a thread que envia esperando ~38 ms por quadro). O nível muda com o
  período (10,2 → 11,6 na mesma noite, D-048).
- **As configurações mínimas não tiram trabalho da placa na cela** (ocupação igual, +0–2 % no par do mesmo período):
  sombras, LOD, folhagem e árvores pesam fora, não aqui.
- **O `22f49712` é essencial:** pulado, a tela fica toda preta desde o mundo (os +8 % eram o trabalho que deixou de vir
  depois dele).
- O que a placa faz é o trabalho do console; para saber onde a nossa tradução perde, falta medir os passes sem a
  serialização dos stamps (`VICTORY_RT_STAMPS` dobra o quadro).

## 2026-12-10: onde estão os dois limites com o perfil de hoje (rumo aos 30 fps)

Base e corte alternados (D-048), dos mesmos saves, build `78d44425`, perfil low com D-049 e D-050:

| Rodada | fps | placa ocupada | placa parada atrás da thread que envia |
|---|---|---|---|
| `wall-base-k` / `k2` (1920x1080) | 10,21 / 10,09 | 89–93 % | 9,5 / 11,8 ms por quadro |
| `wall-cut-k` / `k2` (960x540) | 11,47 / 11,43 | 90 % | 11,6 / 10,8 ms por quadro |

- **A base subiu para ~10,15 fps** (a D-049). Um quarto dos pixels só dá +13 %: os dois limites estão perto.
- **A thread que envia, no corte, por quadro (~68 ms de um quadro de 87):** passos das listas 19,7 (refreshes 11,9 em
  ~10 300, dos quais 9 400 já se sabe que não copiam nada, ~10 100 em várias threads), cópias na memória da placa 12,2,
  espera pelos registros dos heaps no fim 9,3, os bytes do título sob as escritas dos voos 8,9, o plano dos passos na
  placa 7,3, write watch 6,2, os heaps 2,9, o envio 1,2. Não há um item grande sozinho.
- Para 30 fps (33 ms por quadro) a placa e essa thread precisam ficar ~3× mais rápidas; para 20 fps, 2×.

## 2026-12-10: texturas pequenas em vez de nada (D-050) e o fim dos rostos pretos

**O porte do nvidia `38b983ea2`** (cxchhh, `VICTORY_SMALL_WHEN_FULL`, `e8b6958e`): uma textura sem lugar ganha uma cópia
dos seus níveis pequenos (até 256 KiB de layout do console), mostrada borrada até crescer quando houver lugar. Precisa
das cópias dos níveis guardados (`held_only`), que os níveis sob demanda (`VICTORY_LEVELS_ON_DEMAND=1`, o padrão do
perfil low herdado do `docs/WIN10-RDNA1.md`) desligam. Com eles, um nível sem memória lê zeros e uma textura sem lugar
espera: preto ou branco.

| Rodada (mesma cena dos mesmos saves) | níveis sob demanda | texturas pequenas | placa | compartilhada | imagem |
|---|---|---|---|---|---|
| `book-story-k2` | sim | — | ~6,4 GB | 5,6 GB | guarda com pele; braços brancos, rostos que somem |
| `room95-k` (linha em 95 %) | sim | — | ~6,8 GB | 5,6 GB | mais texturas, ainda trocadas |
| `small-k` | não | 87 150 feitas, 48 054 crescidas | ~6,5 GB | 4,3 GB | rostos, braços e o escritório todos texturizados |

- Também portado: lobomfz `c32962b0a` (Tim-van-Oudheusden, `78d44425`): a regra do primeiro bloco de 4 KiB de uma
  textura colocada não passa do fim dela, e texturas pequenas encostadas numa página não se derrubam mais (lá eram
  prédios e placas pretos).
- Dois "host command list did not close" em `small-k` (00:16 e 00:17): o defeito intermitente de antes (item 47; também
  em `gcn39b-k`, `gcn7-end-k2`, `cap23-k`), que o jogo atravessa.
- **O perfil low como ficou** (D-050: níveis sob demanda desligados; build `78d44425`; `d050-k`, nada forçado): placa
  ~6,4 GB, compartilhada até 5,3 GB, ~25 mil texturas vivas, 39 296 feitas pequenas e 34 726 já crescidas; nenhum erro,
  nenhuma lista que não fechou. O guarda no corredor aparece inteiro (uniforme, pele, cabelo), onde antes era silhueta
  preta; no refeitório as pessoas escuras estão contra a luz da névoa.

## 2026-12-09: os rostos pretos eram a memória da placa (o buffer de mesh de cada lista)

O usuário viu rostos pretos e objetos sem textura na cena depois da cela (o guarda no corredor, o refeitório). Não é
da D-049: a mesma cena com a forma exata (`face7-k`) mostra o mesmo.

- **Na cena do corredor a placa passava do orçamento:** 7,7–8,2 GB (`face7-k`, `d049-k`) e até 9,2 GB (`book-story-k`)
  contra 7,37 GB, e as texturas novas esperavam por lugar (`textures picked by index: the card has no room for more`).
  Na cela, 6,4 GB. Os itens que a linha de memória conta (texturas, cópias, scratch) não mudavam: entre 21:07:40 e
  21:08:25 a placa ganhou 1,5 GB sem nenhum deles.
- **O livro (`VICTORY_BOOK=1`, novo: o que está vivo e o que foi feito, por tipo) no pico:** `mesh fallback output`:
  **359 buffers, 3 072 MB**. Cada lista guardava o seu buffer de saída dos dispatches diretos de mesh, crescido até o
  maior dispatch e mantido de gravação em gravação. Os dispatches indiretos já usavam um buffer compartilhado pelas
  listas (pelo mesmo motivo: 22 GB num minuto com um por lista).
- **Agora um só, compartilhado (`8c16cca0`).** A mesma cena dos mesmos saves (`book-story-k2`): a placa em ~6,4 GB o
  tempo todo, o buffer fora dos maiores, ~14 600 texturas vivas contra ~11 700; o guarda aparece com a pele, não mais
  como silhueta preta.
- **O que sobra:** os braços da personagem ainda brancos, e texturas que vêm e vão (o usuário viu). A linha da fila
  de texturas (`resource::room`: 90 % do orçamento, menos o que se guarda para render targets e cópias de buffers) fica
  em ~6,63 GB, com a placa em ~6,4: as passadas sem lugar crescem (448 → 10 240 em nove minutos) e texturas que nada
  nomeia são soltas e refeitas.
- **A linha em 95 %** (`VICTORY_TEXTURE_ROOM_PERCENT=95`, `room95-k`): a placa em ~6,8 GB (abaixo do orçamento), 15–16
  mil texturas vivas contra 13,8 mil, um rosto em close todo texturizado numa captura; mas as passadas sem lugar e as
  texturas refeitas seguem crescendo: a cena pede mais textura do que cabe. O próximo passo é o das fontes: nvidia
  `38b983ea2` (`VICTORY_SMALL_WHEN_FULL`: os níveis pequenos de uma textura sem lugar, em vez de nada; lá os sintomas
  eram os mesmos, "rostos brancos e verdes, modelos pretos em interiores").

## 2026-12-08, fim da tarde: o produto legacy simples em imagens e em fps

O produto legacy simples (`VICTORY_GCN_FLOAT=23`: NaN onde o console dá 0; inexato) contra o exato (`=7`, o padrão),
todas as rodadas dos mesmos saves (`VICTORY_SAVES_FROM`, a cópia de 08/12) e no mesmo período (D-048), build diag
`3c3ed50d`:

| Rodada | forma | fps | pipelines sendo feitos |
|---|---|---|---|
| `cap7-w` / `cap7-k` / `cap7-k2` / `cap7-k3` | exato | 9,44 / 9,26 / 9,38 / 9,25 (média 9,33) | 0 |
| `cap23-k` / `cap23-k2` / `cap23-k3` | simples | 9,98 / 9,85 / 10,18 (média 10,00) | 0 |

- **+7 % com o produto simples**, o mesmo que na madrugada (`gcn23b`: 10,03–10,11 contra 9,24–9,40).
- **Imagens** (quadros 3000 a 7200 de 300 em 300; `cmp-caps.ps1` no scratchpad monta os pares e conta pixels pretos e
  brancos puros): nenhum ponto preto, nenhum clarão, a mesma luz e a mesma cena dos dois lados; nenhum quadro do simples
  tem mais pixels extremos que o exato. Comparação em `D:\gtavilow-data\captures\cmp-7-23-k3` (fora do repositório).
- Duas armadilhas: o `VICTORY_CAPTURE` não criava a pasta (os quadros de `cap23-k` e `cap7-k` se perderam; agora cria), e
  as teclas tardias do `batch.ps1` caem dentro do mundo com o início novo e mexem a câmera (em `cap*-k2` cada lado olhava
  de outro lugar). Para comparar imagens: só as teclas do título (`40:Enter,50:Enter,60:Enter,65:Enter,70:Enter`).
- Decisão do usuário: o produto simples no perfil low (+7 %, inexato onde um fator é infinito ou NaN e o outro é 0).

## 2026-12-08, tarde: o A/B limpo, e o teto do 39f0e9ae e do 22f49712

**A/B limpo** (D-048: nada pesado no PC; de `target\lod`; fases de 30 s, `abpairs.py` no scratchpad compara cada fase B
com as fases A vizinhas, depois das três primeiras, que ainda carregam):

| Rodada | B contra A vizinhas (fps pela média) | mediana de quadro A / B | `world.py` |
|---|---|---|---|
| `bt-ab3-k` (barreiras dos grupos fora) | +1,7 % (mediana dos pares +4,3 %) | ~100 / ~108 ms | 9,62 |
| `skip5124-ab3-k` (`512416d9` pulado) | +2,7 % (+2,7 %) | ~99 / ~110 ms | 9,62 |
| `bt-ab3-k2` | −1,5 % (+3,9 %) | ~100 / ~111 ms | 9,53 |
| `skip5124-ab3-k2` | +8,3 % (+4,4 %) | ~99 / ~108 ms | 9,66 |

- **O lado B sai sempre com a mediana de quadro ~9 ms maior e o fps pela média 2–4 % maior, o que quer que se ligue**
  (o `bt-ab-k` de 06/12 já tinha esse jeito: 6,92/6,85 com medianas 130/136). É do método, não do switch: o A/B de
  30 s não separa efeitos de poucos por cento.
- **Nem as barreiras nem o `512416d9` escondem um ganho acima disso.** Em 06/12 pular o `512416d9` dava +11 %; hoje,
  não mais que o viés. Os stamps exageram passes de muitos dispatches pequenos: sem eles, os 195 dispatches de 8 grupos
  se sobrepõem a outro trabalho. Passes de um dispatch só (`39f0e9ae`, `22f49712`) os stamps medem melhor.

**`39f0e9ae` (4,2 ms; pulado junto com o `7a071f90`, 4 % em 07/12: o teto).** No console são 61 050 instruções
escalares contra 11 529 vetoriais (os outros doze pesados têm 0,15–0,58 escalares por vetorial). O DXIL tem 23 mil
linhas, 463 `WaveReadLaneFirst` e 4 061 desvios. O ISA (`=7`): 107 752 instruções, 21 700 `v_readfirstlane`, 10 884
leituras de spill e 460 `v_mul_f32`. Os `v_readfirstlane` vêm em sequências de até 12, na entrada de blocos minúsculos:
cada caso de um salto copia os mesmos valores escalares de VGPRs e desvia para uma junção comum. É a forma do controle,
não a conta. Dos 9 997 desvios por lane, 49 dividem lanes (os outros são uniformes). Tomar todos os desvios de máscara
para a onda inteira estoura o limite das condições de lane (2 milhões de nós). Só os 45 cujas regiões têm código
escalar: 99 112 instruções (−8 %), os mesmos `v_readfirstlane`, spill de 2 704 para 2 928 B. Uns 0,3 ms por quadro, abaixo
do ruído entre rodadas: desfeito, sem rodada.

**`22f49712` (7,4 ms; pulado junto com o `512416d9`, +10,5 % em 07/12, quase todo dele).** Grupos de 128 threads,
32 400 por quadro; 4 268 instruções ISA (`=7`): ~27 % são a forma exata do produto legacy (292 `v_min`, 285 comparações,
565 seleções), ~8 % os 45 senos com a redução exata em voltas (cada um ~9 instruções), 72 `v_rcp`. 112 VGPRs dão 2
ondas; no pico, seleções e 17 resultados de textura. Nenhuma alavanca exata grande: o produto simples (inexato) tiraria
21 %, os senos sem a correção da meia volta ~8 % (também inexato).

## 2026-12-08, manhã: os programas de mesh no RGA, o produto legacy "domado", barreiras de novo e o LOD segurado

**Os programas de mesh como compute no RGA** (`victory mesh-compute` com `VICTORY_EMIT_DUMP`, novo: salva o compute e o
vertex shader de cada programa; `VICTORY_GCN_FLOAT=7`, onda de 64; gfx900). Os 11 de mais tempo dentro das rodadas de
mesh (`stamps-mesh-k`), todos de 128 threads, 128 vértices e 128 primitivas por grupo:

| Programa | VGPRs | ondas | instruções ISA (=7) | com o produto simples (=23) | esperas |
|---|---|---|---|---|---|
| `df4b2c77` | 119 | 2 | 6 939 | 5 350 (−23 %) | 247 |
| `a6a6702e` | 84 | 3 | 4 626 | 3 522 (−24 %) | 181 |
| `4ee6e34d` | 84 | 3 | 2 700 | 2 529 | 99 |
| `ef540905` | 102 | 2 | 2 654 | 2 411 (−9 %) | 96 |
| `1c451759` | 113 | 2 | 1 637 | 1 431 | 44 |
| `04b9be37` | 66 | 3 | 1 230 | 1 125 | 53 |
| `b7a81f5b` | 78 | 3 | 955 | 838 | 44 |
| `cf9ea039`, `6016f52c`, `30332cf8`, `db875f50` | 27–29 | 8–9 | 295–358 | 272–358 | 22–31 |

- **São ondas sozinhas na placa:** ~1,2 grupo por chamada (2 ondas de 64), ~15 chamadas por rodada: ~36 ondas em 144
  SIMDs. O tempo é a latência de cada onda, não a ocupação. Na GCN uma instrução vetorial de uma onda de 64 leva 4
  ciclos (na RDNA do console, uma onda de 32 leva 1): o código sequencial roda ~4× mais devagar por instrução.
- O `df4b2c77` tem 88 handles do heap feitos no meio do código (o `s_load_dwordx4` do descritor e logo a leitura
  dele, cada par com sua espera: 178 `lgkmcnt(0)`) e 54 esperas de memória vetorial. O `512416d9` é o mesmo caso: 195
  dispatches de 8 grupos, ~49 µs cada, o tempo de uma onda percorrer ~20 mil instruções a 4 ciclos.
- O `22f49712` é o oposto (32 400 grupos de 512 threads): 112–114 VGPRs dão 2 ondas por SIMD; 3 ondas pedem ≤ 84.
  Nenhum corte barato à vista.

**O produto legacy "domado"** (a ideia do `LARP_SHADER_FAST_LEGACY_MUL` do `larp`, `7ea11af5`: produto simples onde
nenhum fator vem de divisão, raiz, log ou exponencial; experimento, desfeito). Uma passada no módulo pronto marcava os
valores "selvagens" (divisão, `rsqrt`, `sqrt`, `exp`, `log`, trigonométricas inversas e hiperbólicas, e o que se faz
deles, até ponto fixo pelos phis) e trocava os produtos legacy de fatores mansos pelo produto simples:

| Fatores tomados por mansos | `512416d9` | `22f49712` |
|---|---|---|
| só leituras e conversões (a regra) | 224 de 1 810 | 102 de 312 |
| e mais o que vem de `rsqrt`/`sqrt` | 614 | 120 |
| e mais o que vem de divisão | 376 | 243 |
| tudo | 1 810 | 312 |

- ISA: `512416d9` 20 523 → 19 831 (−3,4 %), `22f49712` 4 268 → 3 974 (−7 %), contra 15 147 e 3 351 do produto simples.
- **Quase todo fator desce de uma raiz recíproca ou de uma divisão** (vetores normalizados, quocientes): é exatamente
  onde o `0 × ∞ = 0` do console faz diferença (normalizar um vetor nulo). As leituras não pesam. Sem rodada no jogo:
  o ganho não paga a inexatidão. O resto do teto (~8 %) só vem com o produto simples, inexato (decisão do usuário).

**Barreiras e `512416d9` de novo** (de `target\lat`, cópia da build diag; A/B de 30 s, `abphases.py`). A placa agora é
o limite, e em 06/12 não era (`bt-ab-k`: ~1 %). Mas minhas builds e o RGA rodaram junto com estas (`lat-w`, a base da
cópia, deu 7,17 contra 9,13–9,47; RAM livre mínima de 315 MB):

| Rodada | lado A (nada) | lado B | `world.py` |
|---|---|---|---|
| `bt-ab2-k` (barreiras dos grupos fora) | 6,29 fps, mediana 122 ms | 6,32, 117 ms | 7,48 |
| `skip5124-ab2-k` (`512416d9` pulado) | 7,73, 100 ms | 7,41, 114 ms | 8,67 |
| `bt-ab2-k2` | 7,90, 99 ms | 8,54, 110 ms | 8,75 |

- Sem conclusão: as fases de 30 s se contradizem (média e mediana para lados opostos) e o nível ficou 0,6–1,9 fps
  abaixo da base. No máximo, as barreiras não escondem um ganho grande. **Nada pesado no PC durante uma rodada.**

**O LOD segurado** (`VICTORY_LOD_SCALE`, agora segurado por uma thread: o apply das configurações grava o valor, e
depois o título grava 1,0 na partida do LOD e 0,0 num init; do `larp` `58a733cb`, lugares do VIctory-Hydra). O log
mostra a thread achando 0,0 e depois 1,0 e pondo o valor de volta. De `target\lod`, mesma cena:

| Rodada | escala | fps | draws/quadro |
|---|---|---|---|
| `lodbase-k` / `k2` | do título | 8,46 / 8,42 | 1 125 / 1 126 |
| `lod50-k` / `k2` | 0,5 | 8,49 / 8,47 | 1 117 / 1 119 |
| `lod35-k` | 0,35 | 8,52 | 1 129 |

- **Nada:** a cena de teste é a cela, um interior, onde a distância de LOD não decide nada. O `elow-n1` de 07/12 (0,35)
  não mudou nada pelo mesmo motivo, além do valor que não durava. Vale numa cena de rua.

**O nível caiu de ~9,3 (madrugada) para ~8,45 (manhã), com rodadas que concordam entre si a 0,1 fps:**

| Rodadas | saves | fps |
|---|---|---|
| `savefix-k`..`k4`, `gcn7-end-k2` (04:20–06:10) | os de cada rodada | 9,13–9,47 |
| `lodbase-k`/`k2`, `lod*` (09:46–10:48) | os de cada rodada | 8,42–8,52 |
| `snap-k`/`k2`/`k3` | uma cópia de 10:50 (`VICTORY_SAVES_FROM`, novo no `play.ps1`) | 8,44 / 8,61 / 8,44 |
| `bak0430-k` | os de 04:30 (antes da primeira rodada com o save) | 8,48 |

- **Não é o estado do save:** os de 04:30, que deram 9,13 na madrugada, dão 8,48 agora. O save do `Player` é regravado a
  cada rodada (v48), mas o mundo não muda com ele.
- **A placa está ~93 % ocupada nas duas e a thread que envia faz o mesmo trabalho** (write watch ~5 ms, passos das listas
  ~17 ms): a placa leva ~10 % mais por quadro, com ~4 % mais draws. Resta o exe ou o PC (o calor da placa de dia).

**O exe da madrugada contra o de hoje, alternados** (`a41f06fa` refeito em `target\night` contra `target\lod`,
12:00–12:50): `night-k` 9,40, `lodbase-k3` 9,27, `night-k2` 9,31, `lodbase-k4` 9,38. **Os dois voltaram a ~9,35:** nem o exe nem o
save; o nível muda com o estado do PC ao longo do dia (das 09:00 às 11:40 ficou ~10 % abaixo, com o Firefox e o
Gerenciador de Tarefas abertos; o calor da placa ou o uso dela por outro programa não foram medidos). **Só valem
comparações entre rodadas alternadas no mesmo período (D-048).** O LOD (sem efeito) foi medido contra bases do mesmo período.

## 2026-12-08, madrugada: stamps e corte com a D-046, e o que ainda pesa

**O corte sem pular nada** (`VICTORY_RENDER_SCALE=0.5`, D-046): `cut-gcn7-k` 10,80, `cut-gcn7-k2` 10,85 fps (antes da D-046,
`limx-cut0-k` 10,00). Placa ~93 % ocupada nos dois perfis; a thread que envia espera a placa ~58 ms por quadro na base e
~30 ms no corte: **o limite segue sendo a placa**.

**Stamps** (`stamps-gcn7-k` contra `stamps-limx-k`, ms por quadro com os stamps ligados): todos os dispatches 108 → 96;
`22f49712` 9,6 → 7,4; `512416d9` 10,4 → 9,6; `7a071f90` 2,0 → 1,2; `5b6eed17` 3,4 → 2,9; grupos de mesh 23 → 22. O que
pesa agora: grupos de mesh 22, `512416d9` 9,6 (195 dispatches de 8 grupos), `22f49712` 7,4, `39f0e9ae` 4,2.

**Dentro dos grupos de mesh** (`stamps-mesh-k`, `VICTORY_RT_STAMPS=2`: cada programa com seus stamps, o que serializa o
grupo, 22 → 102 ms; só a ordem vale): os computes de `ef540905` (127 por quadro), `db875f50` (321, sem pixel shader),
`b7a81f5b` (132), `6016f52c` (246) e `30332cf8` (233) e o draw de `ef540905` são os maiores; o custo está espalhado.

**O produto legacy ainda é ~26 % do código dos dois maiores** (ISA no RGA, gfx900, com a D-046): no `22f49712`, 292
`v_min` + 285 `v_cmp_neq` + 565 `v_cndmask` de 4 268 instruções; no `512416d9`, 1 608 + 1 666 + 2 470 de 20 523. A forma
exata não fica mais curta que produto, mínimo dos módulos, comparação e seleção; uma de três (seleção pelo próprio
produto não ser NaN) daria 0 em vez de NaN quando um fator é NaN e o outro não é 0.

**`VICTORY_SHADER_OPT=127`** (mais a leitura de quatro dwords do console numa chamada; RGA: `512416d9` −1,5 %, `39f0e9ae`
−2,6 %): `opt127b-k` ainda compilando (888 pipelines), `k2` 9,22 (118 compilando), `k3` 9,39, `k4` 9,22. **Nada** contra 9,24–9,40
sem ele: fica desligado. A chave nova precisou de duas rodadas para aquecer desta vez.

**O teto do produto legacy** (`VICTORY_GCN_FLOAT=23`: todo produto legacy vira produto comum, NaN onde o console dá 0;
só para medir, nunca padrão): `gcn23b-k` 3,06 (ainda compilando), `k2` 10,03, `k3` 10,03 (a primeira tentativa ficou
na tela de carregamento e rodou de novo), `k4` 10,11 fps. **A forma exata custa ~8 %** contra 9,24–9,40.

**Forma de três operações** (`VICTORY_GCN_FLOAT=39` = 7 + `NAN0`, novo bit 32, experimental: produto, teste de NaN e
seleção; inexata, dá 0 onde o console dá NaN quando um fator é NaN e o outro não é 0). O compilador da AMD faz do teste
um `v_cmp_class` + `s_not` + `v_cndmask`, tanto pedindo "é número" quanto "não é número" (o mesmo ISA). No `22f49712`
saem 288 `v_min` e ~294 operações VALU de 3 449 (~8,5 %), mas entram 291 `s_not` escalares: o total fica igual (4 266);
no `512416d9`, VALU −10 % e +1 600 escalares. No jogo (de `target\nan0`, uma cópia do diag com o bit): `gcn39b-k` 6,70
(ainda compilando; a primeira tentativa parou no save), `k2` 9,51, `k3` 9,23, `k4` 9,30 fps. **Nada** contra 9,24–9,40:
as operações escalares a mais pesam numa onda que roda sozinha. Fica desligado, e o produto exato fica como está.

**A forma antiga `(a==0|b==0)`** (`=5`, sem `LEGACY`): 4 087 VALU no `22f49712` contra 3 449. O driver não reaproveita o
teste de zero de um fator repetido (+440 comparações para ~300 produtos). Descartada de novo.

**De onde vêm os fatores** (`.local\analysis\legacy_factors.py` sobre o DXIL desmontado): no `512416d9`, dos 1 620
produtos exatos de dois fatores não provados finitos, os fatores são leituras de buffer (704), outros produtos legacy
(636), mads (540), phis (376), subtrações (232), rsqrt (160 + 88 numa seleção) e amostras (112); no `22f49712`, divisões
(115), mads (82), produtos legacy (67), leituras (45 + 43 + 31) e `max(x, 0)` (40). Nada disso se prova finito. A
outra saída exata, um fator que nunca é zero (aí basta testar o outro), também não aparece: `max(x, k>0)` nenhuma vez,
`x·x + k` 8 vezes. **Não sobra forma exata mais barata pelos fatores**; o resto do teto só vem com a forma inexata.

**Outros achados no ISA:** o `39f0e9ae` (4,2 ms) tem 95 mil instruções, 5 600 `s_branch`, 21 700 `v_readfirstlane` e
10 884 leituras de spill, uma estrutura de desvios grande: trabalho para outra vez. O `512416d9` tem um laço de waterfall
só (11 instruções, no início) e 774 esperas de memória numa onda que roda sozinha (8 grupos por dispatch). Barreiras já
tinham sido descartadas para ele (`bt-ab-k`, 06/12).

## 2026-12-08, madrugada: as rodadas que paravam eram o save (fxceless, VIctory-NVIDIA)

As rodadas que paravam depois dos termos (~1 de 3) ficavam na tela escura com o círculo de carregamento, a mesma por
que as boas passam de ~147 a ~180 s (quadros de `keyshots-c1/c2/s1` e de `gcn39b-k`: a `s1` muda de tela nos mesmos
quadros da `c2` e não sai do círculo). **Não eram as teclas.** No log, a cada rodada, o módulo de saves avisa
`os error 32` (arquivo em uso) perto de 154 s no `Player` e depois no `SettingsProfileSettings`; numa rodada boa o
segundo aviso vem aos 174 s, numa que para, 0,3 s depois do primeiro.

Causa: cada contêiner guardava uma versão antiga vazia que não saía (`Player`: `v41` ao lado da `v42`, desde 05/12
08:41; `SettingsProfileSettings`: `v3` ao lado da `v4`, desde 07/12 16:37). O `current()` devolvia o erro da remoção,
então a listagem deixava os dois contêineres de fora, as leituras davam `NO_ACCESS` e todo save falhava. **Desde 07/12
16:37 o título não vê as próprias configurações**, o que bate com o início ter virado o de um perfil novo naquela noite
(configuração, avisos e termos a cada rodada). Às 04:13, com o jogo rodando, as pastas abriam para remoção
(`CreateFile` com `DELETE`): quem as segura é passageiro, perto da hora do save.

A correção já existia: fxceless, "a save version that cannot be removed does not fail the container" (`0438a1b7`,
VIctory-NVIDIA PRs 253 e 307, de `fxceless/victory-fork 6a42ed27`), que nossa base não tinha. Portada (`63b0c7f0`); por
cima (`27497dcf`), cada passo que falha diz qual é e em que caminho, e um teste do caso do PC (pasta vazia segurada sem
compartilhamento). Saves copiados antes do teste no jogo para `D:\gtavilow-data\saves-backup-20261208-0430`.

**No jogo** (`gcn7-end-k`, `k2`, build diag `27497dcf`, chave padrão, um quadro a cada 150 até 7 200):
- **Os saves voltaram:** `Player` ganhou `v43` e `v44` (05:08). As versões antigas seguem sem sair (`os error 32` já aos
  13 s, na primeira listagem, e também a `v42`, trocada na rodada anterior); sem o jogo aberto, todas abrem para remoção.
  Quem as segura é o nosso processo enquanto roda; não achei o quê (nada no código abre a pasta de saves). Ficam como
  pastas vazias, que o `current()` ignora.
- **O início mudou:** artes de abertura, a tela-título (~55 s) e o mundo começa a carregar aos 166 e 115 s (antes ~190).
  As teclas de depois disso caem no carregamento e no mundo.
- **O mesmo lugar, desenhado de outro jeito:** a cela com a janela, agora com o vidro fosco e papéis na parede
  (comparando os quadros de `gcn39b-k2` e `gcn7-end-k2`). Provável: o título aplica as configurações gravadas em 07/12
  16:37, o dia em que as configurações do título foram testadas no mínimo (`elow-n1`).
- fps: `gcn7-end-k` 3,04 (compilou tudo de novo, 1 073 na fila: o exe novo ou o cache do driver trocado pelas quatro
  rodadas do NAN0), `k2` 9,13; `savefix-k` 9,47 (mundo aos 142 s), `savefix-k2` 9,32 (aos 85 s; um clippy rodou na
  janela medida), `savefix-k3` 9,38 (aos 93 s), `savefix-k4` 9,18 (aos 88 s). **O mesmo nível de antes (9,24–9,40;
  agora 9,13–9,47, média ~9,3)**, e as seis rodadas com a correção chegaram ao mundo (antes, ~1 de 3 parava).

## 2026-12-08, madrugada: as formas de float da GCN no jogo (D-046)

`VICTORY_GCN_FLOAT=7` (build `87277058`, o perfil padrão sem nada pulado, as teclas novas), `world.py`:

| Rodada | fps | draws/quadro | carga | pipelines sendo feitos |
|---|---|---|---|---|
| `gcn7b-warm-k` (2ª tentativa) | 9,40 | 1 131 | 194 s | 0 |
| `gcn7b-warm-k2` | 9,38 | 1 116 | 200 s | 0 |
| `gcn7b-base-k2` | 9,24 | 1 119 | 218 s | 0 |
| `gcn7b-base-k3` | 9,38 | 1 113 | 201 s | 0 |
| a base: `noskip-base-k`, `k2`, `k3`, `keys3-check-k` | 8,72 / 8,67 / 8,77 / 8,67 | 1 100–1 120 | | 0 |

- **+7,4 %** (média 9,35 contra 8,71). As duas rodadas de aquecimento já não tinham pipeline sendo feito na janela de
  medição: a chave nova compila nos primeiros minutos.
- `gcn7b-warm-k` (1ª tentativa) e as duas do `gcn7b-base-k` não chegaram ao mundo: leram o save (2 linhas `xgamesave`;
  as que chegam têm 4), nenhum dos compute da introdução usado, ~3 draws por quadro no fim. Uma tela depois dos termos,
  que nem sempre aparece.

## 2026-12-07, noite: as telas novas do início do título

- `gcnf-warm-k` … `gcnf-base-k3` (`VICTORY_GCN_FLOAT=7`) e `menu-check-k` (perfil padrão): nenhuma passou dos menus,
  ~19,5 draws por quadro, nenhum save lido (`xgamesave`), os cinco compute da introdução nunca usados. A janela do
  `gcnf-warm-k` foi fechada aos 10 min. O usuário: o início mudou de novo.
- Quadros salvos (`VICTORY_CAPTURE`, um a cada 25 quadros, fora do repositório): seletor de conta até ~41 s (Enter), uma
  imagem de 43 a 52 s, as páginas de configuração de 59 a 76 s, "terminar de configurar?" de 77 a 90 s, avisos legais de
  ~90 s (direitos autorais, fotossensibilidade, Avançar), os termos de ~111 s (duas caixas e Confirmar).
- `keys-check-k` (as teclas do usuário até "Avançar"): parou nos termos. `keys2-check-k` (mais Enter, Baixo, Enter,
  Baixo, Enter aos 116–138 s): as duas primeiras teclas dos termos se perderam (a tela ignora tecla até ~125 s) e o
  cursor parou na segunda caixa. **`keys3-check-k`** (os termos a partir de 132 s): save lido aos ~157 s, mundo aos
  ~190 s, **8,67 fps**, 1 111 draws por quadro (o perfil padrão; `noskip-base-k*` 8,67–8,77).

## 2026-12-07, noite: nada pulado (D-045) e as formas de float da GCN no RGA

**A base sem pular nenhum pipeline** (`VICTORY_SKIP_PIPELINES=''`, build `ffb4a46e`): `noskip-base-k` 8,72,
`noskip-base-k2` 8,67, `noskip-base-k3` 8,77 fps. Nas três os cinco compute da introdução (D-036) tiveram o primeiro
uso (5 "first bind"), sem "did not close", sem travamento. A primeira tentativa do `k2` ficou no menu do título (16 384
quadros, nenhum dos cinco usado) e o `batch.ps1` a repetiu.

**O que pesa agora, olhado no RGA:** o `22f49712` (9,6 ms por quadro) faz 32 400 grupos num dispatch, um por bloco de
8x8 pixels em 1920x1080; não tem laço nenhum (5 920 instruções em linha reta), e mais de mil são `v_cndmask`, com ~500
comparações de float com zero e 308 `s_nor_b64`: o produto "legacy" do console soletrado.
Com `VICTORY_GCN_FLOAT=7` (as formas exatas, menos o sinal de um zero; `emit-gcn7v5`):

| Programa | instruções (antes → `=7`) | VGPRs | derrame por lane |
|---|---|---|---|
| `22f49712` | 5 920 → **4 268 (−28 %)** | 115 → 112 | 0 |
| `512416d9` | 22 936 → 20 523 (−11 %) | 84 | 0 |
| `7a071f90` | 13 200 → 11 032 (−16 %) | 256 | 1 152 → 1 168 B |
| `9c15f00b` | 12 961 → 10 634 (−18 %) | 256 | 0 → 784 B |
| `39f0e9ae` | 97 149 → 95 921 (−1 %) | 256 | 2 720 → 2 704 B |

O contador lido por `WaveReadLaneFirst` (experimento, desfeito) não mudou nada: o compilador já o tinha como uniforme.

## 2026-12-07, noite: o c3878 em A/B e onde a placa passa o quadro agora

Build `ffb4a46e` (tradutor versão 5). A/B alternado, perfil base a 1920x1080 (`world.py`, fps de 4 a 8 min depois da
carga):

| c3878 | Rodadas (fps) | draws/quadro | VRAM usada (MB) |
|---|---|---|---|
| pulado (`limx-base-k2`, `k4`, `k5`) | 8,62 / 8,45 / 8,76 | 1 116–1 126 | 6 276–6 388 |
| desenhado (`c3878-base-k`, `k4`, `k5`, `k6`) | 6,45 / 8,40 / 8,70 / 8,73 | 1 267 / 1 121 / 1 110 / 1 092 | 7 277 / 6 372 / 6 392 / 6 366 |

- Sem o 6,45, a média é a mesma (8,61 contra 8,61). O 6,45 teve 145 draws por quadro a mais e a VRAM no orçamento, o
  que nenhuma rodada com ele pulado mostrou: fica de olho se aparecer de novo.
- Nenhum travamento nem "did not close" nas quatro. Com as cinco a 960x540, são nove rodadas desenhando-o sem travar.
- `c3878-base-k2` e `limx-base-k3` ficaram no menu do título, e `c3878-base-k3` só carregou aos 684 s. Com o `batch.ps1`
  repetindo essas entradas, `stamps-limx-k` (424 s) e `c3878-base-k5` (261 s) rodaram de novo e valeram.

**Stamps por pipeline** (`VICTORY_RT_STAMPS=1`, que deixa o quadro em ~210 ms; `.local\analysis\stamps.py`, média de 4 a
8 min depois da carga), ms por quadro:

| Pipeline | `stamps2-k` (06/12) | `stamps-limx-k` (07/12) | Por quadro |
|---|---|---|---|
| grupos de mesh do fallback | 22,0 | 23,0 | 231 |
| `512416d9` | 9,3 | 10,4 | 199 dispatches |
| `22f49712` | 9,6 | 9,6 | 1 |
| `39f0e9ae` | 10,0 | **4,2** | 1 |
| `919bafe0` | 4,5 | 3,4 | 1 |
| `5b6eed17` | 3,4 | 3,4 | 24 |
| `bba90b2f` | 4,8 | 3,3 | 1 |
| `5cf00dc3` | 3,0 | 2,5 | 1 |
| `7a071f90` | 18,4 | **2,0** | 1 |
| `9c15f00b` | 3,0 | < 0,1 (fora dos 24) | 1 |
| todos os dispatches | 134,4 | 108,0 | |

- O ganho do limite de voltas está onde o RGA dizia: `7a071f90` −89 %, `39f0e9ae` −58 %.
- O que pesa agora: os grupos de mesh do fallback, `512416d9` (84 VGPRs, 3 ondas, sem derrame, 22 936 instruções) e
  `22f49712` (115 VGPRs, 2 ondas, sem derrame, 5 920 instruções: pouco código para 9,6 ms num dispatch só).

## 2026-12-07: os cortes com o limite de voltas corrigido, e o c3878 desenhado

Mesmo build (`b43b2566`, tradutor versão 5), cache aquecido; `world.py`, fps de 4 a 8 min depois da carga. Todas a
960x540 menos a base.

| Rodada | Pulados (`VICTORY_SKIP_PIPELINES` do `-More`) | fps | draws/quadro |
|---|---|---|---|
| `limx-base-k2` (1920x1080) | os do perfil low (c3878 e os cinco da introdução) | 8,62 | 1 122 |
| `limx-cut-k` | `7a071f90`, `39f0e9ae`, `22f49712`, `512416d9` | 11,52 | 1 102 |
| `limx-cut2-k` | `22f49712`, `512416d9` | **11,05** | 1 032 |
| `limx-cut0-k` | nenhum | 10,00 | 1 094 |

- **O `7a071f90` e o `39f0e9ae` juntos agora custam 4 %** (11,52 → 11,05); em 06/12, sem os três passes únicos pesados (`7a071f90`, `39f0e9ae`, `22f49712`; `skip3-ab-k`) era +28 % na base.
  O `22f49712` e o `512416d9` custam ~10 % (11,05 → 10,00).
- Só a meia resolução, sem pular nada: 8,62 → 10,00 (+16 %).
- **O `-More` troca a lista de pulados do perfil low, não soma a ela:** toda entrada de corte (`cut-k9`, `cut-k10`,
  `limx-cut-k`, `limx-cut2-k`, `limx-cut0-k`) desenhou o c3878 e os cinco compute da introdução. O c3878 foi desenhado
  pela primeira vez entre 2 e 3 minutos de rodada e seguiu 8 a 9,5 minutos em cada uma das cinco, **sem travamento
  (887A0006), sem "did not close" e sem pânico**. Em 28/11 e 01/12 ele travava a placa em metade das rodadas (a
  1920x1080; os cortes são a 960x540).

**O c3878 a 1920x1080** (perfil base com o c3878 desenhado, os cinco da introdução ainda pulados):

| Rodada | fps | draws/quadro | VRAM usada / orçamento (MB) | RAM livre (MB, mín.) | working set (MB) |
|---|---|---|---|---|---|
| `limx-base-k2` (c3878 pulado) | 8,62 | 1 122 | 6 388 / 7 367 | 1 192 (1 036) | 8 724 |
| `c3878-base-k` (desenhado) | **6,45** | 1 267 | **7 277** / 7 367 | 685 (198) | 7 697 |
| `c3878-base-k2` | ficou no menu do título (16 384 quadros a ~23 fps): as teclas não pegaram, não conta | | | | |

- **Não travou:** primeiro desenho 2,5 min depois do início, desenhado por 9,5 min, sem 887A0006, sem "did not close".
- **Custou 25 % do fps**, com 145 draws por quadro a mais (o efeito que ele faz parece puxar outros draws) e a VRAM
  ~900 MB acima, encostada no orçamento. A RAM livre também caiu (mínimo 198 MB) com o working set menor: algo fora
  do jogo usava memória, ou o Windows tirou páginas do processo. Uma rodada só: não dá para separar o custo do passe
  do da VRAM cheia.

## 2026-12-07: o retorno de dentro dos laços (o limite de voltas) e o derrame

O pico do `7a071f90` está num laço que abraça quase o programa inteiro: o laço de "escalarização" do console (a onda
pega o valor de uma lane, processa as lanes que o têm e repete), com o contador de 4 096 voltas que o tradutor põe em
todo laço. O laço só carrega ~16 phis, e só 35 valores de antes dele são usados dentro: no DXIL nenhum bloco tem mais de
24 phis. Os ~230 valores vivos aparecem no compilador. O que os cria é o `ret` de dentro do laço: num laço que volta sem
condição, o estouro do contador saía por um bloco de retorno compartilhado por sete laços.

| Tradução (RGA, gfx900), derrame por lane | `7a071f90` | `9c15f00b` | `39f0e9ae` | `919bafe0` | `bba90b2f` | `5cf00dc3` |
|---|---|---|---|---|---|---|
| Antes | 3 936 B | 3 328 B | 5 536 B | 2 368 B | 1 280 B | 304 B |
| Sem nenhum contador (só para medir) | 0 | 0 | 2 624 B | 1 776 B | 1 088 B | 0 |
| Contadores sem o `ret` (só para medir) | 1 152 B | 0 | 2 640 B | 1 776 B | 1 088 B | 0 |
| Um bloco de `ret` por laço | igual a antes | | | | | |
| **A contagem no desvio que leva ao bloco de volta (`VICTORY_LIMIT_EXIT`)** | **1 152 B** | **0** | **2 720 B** | 1 760 B | 1 088 B | **0** |

- Com a mudança, o `7a071f90` tem 13 200 instruções ISA (eram 14 785) e 331 `s_waitcnt` (eram 1 048); o `39f0e9ae`, 97 149
  instruções (eram 142 188). Os VGPRs ficam em 256 nos sete que estavam lá.
- A proteção continua: a lane que passa do limite sai pela saída do laço e segue (antes, retornava). Quando o bloco de
  volta tem outro antecessor além do desvio, fica o `ret` de antes.
- Sem nenhum contador o `7a071f90` não derrama: os contadores juntados às voltas condicionais ainda custam ~1,1 KB ali.

**No jogo** (07/12, build `8accca3f`, tradutor versão 5, que também traz as leituras puras de `5f9c01a7`; `world.py`, fps
de 4 a 8 min depois da carga):

| Rodada | fps | draws/quadro | pipelines ainda compilando | compartilhada (MB) |
|---|---|---|---|---|
| `base-k7` / `k8` / `k9` (06/12, antes) | 6,72 / 6,73 / 6,69 | 1 124 / 1 120 / 1 130 | 0 | 5 390–6 104 |
| `limx-warm-k` (chave nova: traduz e compila tudo) | 2,98 | 894 | 1 124 | 5 338 |
| `limx-base-k` (ainda compilando) | 5,55 | 1 094 | 475 | 5 562 |
| **`limx-base-k2`** | **8,62** | 1 122 | 0 | 5 770 |
| `cut-k9` / `k10` (06/12, antes) | 11,55 / 11,61 | 1 072 / 1 111 | 0 | 5 417–5 582 |
| `limx-cut-k` | 11,52 | 1 102 | 0 | 5 676 |

- **Base: +28 %**, muito fora do espalhamento das três de antes (0,04 fps). Uma rodada de aquecimento não bastou: a
  segunda ainda compilou 475 pipelines.
- O corte não muda: ele pula o `7a071f90` e o `39f0e9ae`, os dois que mais ganharam com a mudança.
- Sem travamento, falha de compilação ou pânico nos quatro logs; os avisos são os de sempre.

## 2026-12-07: hipóteses para a pressão de registradores, medidas com o RGA

Cada linha traduz os 13 de `pairs-test` com uma mudança (`.local\analysis\emit13.ps1`) e compila para gfx900
(`rga13.ps1`). VGPRs / scratch por lane / instruções ISA de três programas:

| Tradução | `7a071f90` | `39f0e9ae` | `512416d9` |
|---|---|---|---|
| Base (`emit-dir`) | 256 / 3 936 B / 14 785 | 256 / 5 536 B / 142 188 | 84 / 0 / 22 936 |
| A mesma, compilada para RDNA 2 (gfx1030) | 256 / 3 936 B / 19 293 | 256 / 5 536 B / 179 499 | 80 / 0 / 22 123 |
| Produto legacy simples (`VICTORY_GCN_FLOAT=23`, não exato) | 256 / 3 936 B / 10 075 | 256 / 5 504 B / 142 833 | 84 / 0 / 15 147 |
| Só código morto e dobras (`VICTORY_SHADER_OPT=3`) | 256 / 3 840 B / 15 931 | 256 / 6 512 B / 167 742 | 84 / 0 / 25 606 |
| Cargas escalares por `WaveReadLaneFirst` (experimento, desfeito) | 256 / 3 840 B / 15 689 | 256 / 5 536 B / 144 321 | 84 / 0 / 25 104 |
| Todo desvio por máscara para a onda inteira (experimento, desfeito) | 256 / 20 992 B / 62 054 | 256 / 4 448 B / 99 947 | 113 / 0 / 36 464 |

- **A inflação está no DXIL que geramos:** o compilador da AMD para RDNA 2, a arquitetura do console, dá os mesmos 256 VGPRs
  e o mesmo derrame onde o console usa ~112 (`7a071f90`) e ~49 (`39f0e9ae`).
- O produto legacy pesa em instruções (−32 % no `7a071f90`, −34 % no `512416d9` com a forma simples), não em registradores.
- O nosso otimizador não é a causa: sem reuso nem fatos, igual ou pior.
- **Desvios para a onda inteira:** as guardas (um `select` por escrita vetorial, que mantém o valor antigo vivo) custam muito
  mais do que poupam, menos no `39f0e9ae` (o programa de waterfalls: 40 419 instruções escalares no console contra 9 691
  vetoriais), onde as instruções caem 30 %.
- Laços por programa (arestas de volta no DXIL): `512416d9` 16 (infla pouco), `7a071f90` e `9c15f00b` 13, `39f0e9ae` 11,
  `919bafe0` 8, `bba90b2f` 7. Laços sozinhos não explicam.
- **No pico do `7a071f90`** (`.local\analysis\livedefs.py`: quem definiu cada VGPR vivo): na linha 2 137 do ISA, 231 dos 241
  vivos acabam de ser recarregados do scratch, num trecho que copia valores derramados de um lugar para dois (cada valor
  indo para dois phis); no fim (linha 17 602), 143 `v_mov` e 92 `v_swap`. É uma junção ou entrada de laço com ~230 phis.

## 2026-12-07: registradores e ocupação dos programas pesados (Radeon GPU Analyzer)

O Radeon GPU Analyzer 2.15 (AMD, MIT, assinado pela AMD; zip em `D:\gtavilow-data\rga`) compila o DXIL que o tradutor
emite com o compilador de shaders da AMD e diz registradores, LDS, scratch e o ISA. O modo DX12 começa na Vega (gfx900,
GCN 5): mesma onda de 64, 256 VGPRs por lane e por SIMD, até 10 ondas por SIMD, como a RX 580 (gfx803, GCN 4); a Vega
tem FP16 empacotado, que a Polaris não tem. A root signature que ele gera usa uma flag que o compilador dele não
conhece; `.local\analysis\rga13.ps1` compila ela com o `dxc` do Windows SDK e passa pronta (`--rs-bin`).

Os 13 de `pairs-test`, traduzidos como para a RX 580 (`emit-dir`; a tradução de antes do porte do dia dá a mesma tabela):

| Programa | VGPRs console (maior registro usado) | VGPRs traduzido | Scratch por lane | Ondas por SIMD | Instruções ISA |
|---|---|---|---|---|---|
| `39f0e9ae` | ~49 | 256 | 5 536 B | 1 | 142 188 |
| `512416d9` | ~64 | 84 | 0 | 3 | 22 936 |
| `7a071f90` | ~112 | 256 | 3 936 B | 1 | 14 785 |
| `9c15f00b` | ~112 | 256 | 3 328 B | 1 | 13 932 |
| `5cf00dc3` | ~87 | 256 | 304 B | 1 | 13 138 |
| `919bafe0` | ~144 | 256 | 2 368 B | 1 | 8 272 |
| `098fc28e` | ~112 | 128 | 0 | 2 | 6 550 |
| `bba90b2f` | ~128 | 256 | 1 280 B | 1 | 6 414 |
| `22f49712` | ~88 | 115 | 0 | 2 | 5 920 |
| `5b6eed17` | ~128 | 147 | 0 | 1 | 4 798 |
| `4a05640e` | ~52 | 64 | 0 | 4 | 3 947 |
| `deec5fb8` | ~56 | 78 | 0 | 3 | 2 253 |
| `1ea7e2db` | ~48 | 71 | 0 | 3 | 961 |

- **7 dos 13 usam os 256 VGPRs e derramam**: uma onda por SIMD, e o derrame põe tráfego de memória lenta no caminho.
  O `7a071f90` (17 ms por quadro, o mais caro) está assim.
- O `39f0e9ae` já tem 74 594 instruções no console. No ISA dele: 57 346 `v_mov`, 20 852 operações de scratch, 11 702
  `v_readlane` e 5 274 `v_writelane` (registradores escalares derramados em lanes de VGPR), 4 745 `v_cmpx` e 6 371
  `s_cbranch_execz` (laços de waterfall: a tradução tem 463 `waveReadLaneFirst`). Nenhum handle do heap é marcado não
  uniforme nos 13.
- O porte do dia (leituras puras das tabelas do host) não muda nada aqui: o compilador da AMD já juntava aquelas cargas.

## 2026-12-07: portes do ReVIctory no código emitido, medidos sem o jogo

Os 13 programas de compute mais pesados (`D:\gtavilow-data\pairs-test`) traduzidos como para a RX 580
(`victory translate --validate`, `VICTORY_HOST_WAVE=64`, `VICTORY_HOST_MIN_WAVE=64`, `VICTORY_EMIT_DUMP`), contados com
`.local\analysis\dxcount.py` (instruções das funções no `dxc -dumpbin`):

| | Instruções DXIL | Cargas | `fcmp` | `select` |
|---|---|---|---|---|
| Antes (`emit-base`) | 129 318 | 3 772 | 12 479 | 15 391 |
| Leituras das tabelas do host puras (`emit-pure`, `emit-dir`) | 129 012 (−0,2 %) | 3 721 (−1,4 %) | 12 479 | 15 391 |

- Por programa, de −1,2 a −2,7 % nos que leem strides de views pelo heap; os quatro mais pesados (`7a071f90`,
  `39f0e9ae`, `22f49712`, `512416d9`) ficam iguais. Nenhum dos 13 lê memória do título por endereço, então marcar o
  diretório `SLOT_MEMORY` não muda nada neles (vale para os programas de ray tracing).
- LDS nos 13: só `39f0e9ae` (32 acessos), `5cf00dc3` (5) e `22f49712` (3). Nenhum `isSpecialFloat`.
- **O que pesa no `512416d9`** (28 290 instruções): 2 786 FMad, **2 704 `fcmp oeq`** (o produto legacy: duas comparações
  com zero por produto), 2 985 `select`, 1 242 `rawBufferLoad` (999 de um dword só, 238 de quatro), 216 FAbs, 193
  conversões de f16. As formas de float da GCN (`VICTORY_GCN_FLOAT`) e as cargas de quatro dwords
  (`VICTORY_SHADER_OPT=127`) já tinham sido medidas sem efeito no fps: a contagem de DXIL não diz onde a placa espera.

## 2026-12-06, tarde: onde a CPU vai (perfil de amostras, `prof-k`)

`prof-k` (15:30, `VICTORY_GCN_FLOAT=7`, `VICTORY_PROFILE=360,420,4,…`: as pilhas das 28 threads mais ocupadas de 360 a
420 s), lido por `.local\analysis\prof.py` (CPU de cada thread espalhada pelas amostras em que ela não esperava; nomes
pelo PDB do `victory.exe` e pelos exports do sistema; o código do título pela tabela `.pdata` da imagem) e
`.local\analysis\callers.py` (quem dos nossos chama uma função quente). O amostrador fez só 750 voltas em 60 s (cada
pilha com as checagens do unwind custa ~3 ms), então os números finos são aproximados.

- **5,2 núcleos no total**: threads do título 2,11 (41 %), os 8 tradutores de listas 1,58 (30 %), a thread de envio
  0,47, o resto pouco.
- **O código do título é 35 % da CPU, e um terço disso é espera:** a função mais quente do processo (10 % de toda a
  CPU) é um laço de `MONITORX`/`MWAITX` (a espera por memória da AMD que o console usa) nas threads de trabalho do
  título. Para o Windows é CPU ocupada.
- **Criar e destruir memória da placa custa caro:** `CreateAllocation`, `DestroyAllocation2`, `MapGpuVirtualAddress` e
  `Lock2` somam ~8 % de toda a CPU, e **~27 % da CPU da thread de envio** (o `ExecuteCommandLists` de listas novas e a
  destruição das listas devolvidas, em `list::recycle`). A causa: **51 listas do host feitas por quadro** (~150 mil numa
  rodada): o pool de listas ociosas guarda 96 com a memória compartilhada entre 70 e 86 %, mas ~190 listas voltam de
  uma vez a cada quadro, e metade é destruída e feita de novo (alocadores, buffers do orçamento de indiretos, e cada
  buffer novo espera seu mapeamento numa fila nossa, `mapped`). Na carga o tamanho do pool ainda alterna entre 96 e 32
  várias vezes por segundo (a memória compartilhada em 86 %, sem histerese). Por quadro também saem 11 buffers de
  upload novos (77 MB), 28 compartilhados e 31 da placa.
- Os tradutores de listas: `bind_as` em 59 % do tempo deles, `execute_indirect` 37 %, o driver (`amdxc64`) 28 %.
- `pool256-k` testa o pool em 256 (`VICTORY_LIST_POOL_MOST=256`).
- **`pool256-k`** (15:53, `VICTORY_LIST_POOL_MOST=256`): **listas feitas por quadro 0,6 (antes ~50)**, 1 310 vivas
  (antes ~1 250), memória compartilhada 5 850 MB em média (máx. 5 959; as rodadas de hoje: 5 520–6 080), RAM livre
  1 083 MB; **fps 6,33 contra 6,36 de `base-k6`** (a base limpa de 15:41). Na base a placa é o limite: a CPU poupada
  não aparece. Onde a thread de envio é o limite (o corte melhor), sim: A/B na mesma rodada a seguir.
- `.local\analysis\world.py` mostra agora também listas feitas por quadro, listas vivas, memória compartilhada (média e
  máximo) e RAM livre (média e mínimo) na janela de 4 a 8 min.
- **`late256-k`** (16:04, `VICTORY_LIST_HOST_LATE=1` com o pool em 256: a lista do título larga a do host ao ser
  submetida e pega outra do pool ao gravar de novo): **987 listas vivas (antes ~1 250), memória compartilhada 5 180 MB
  (antes ~5 850), RAM livre 1 851 MB em média (mín. 1 747)**, 3 listas feitas por quadro; pico da carga 6 358 MB (as
  outras rodadas 6 520–6 784). fps 6,25, a base de sempre (a placa é o limite).
- **`cutpool-ab-k`** (16:20, o corte melhor: 960x540 e os 4 passes pulados; A/B de 30 s, pool 96 contra 256 nas fases
  de `VICTORY_LIST_POOL_BIG`), só as fases do mundo: **pool 96: 8,44–8,50 fps, mediana 98,4 ms; pool 256: 9,80–9,84 fps,
  mediana 87,0 ms (+16 %)**. Onde a thread de envio é o limite, as listas feitas de novo custavam um sexto do fps. Vira o
  padrão (D-042): 256 entre 70 e 86 % da memória compartilhada.
- **`late-cut-k`** (16:31, o corte melhor com o pool novo e `VICTORY_LIST_HOST_LATE=1`): **9,99 fps** (o mesmo corte
  com o pool de antes, `cut-skip-k`: 9,19), 0,7 listas feitas por quadro, 933 vivas, memória compartilhada 5 299 MB,
  **RAM livre 2 003 MB em média (mín. 1 831)**: a meta de 2 GB livres (D-041) no corte. As listas tardias entram no
  perfil low.
- **`spare-late-cut-k`** (16:43, o corte com 256 MB de memória de envio guardada, `VICTORY_SEND_SPARE_MB=256`):
  **10,69 fps** (contra 9,99), "taking" 2,2–2,9 ms por quadro (antes ~21), mas RAM livre 1 583 MB (contra 2 003) e
  memória compartilhada +210 MB. O mínimo de 8 MiB por buffer de envio é o desperdício (~17 MB por quadro em ~10
  submissões): a build das 17:07 faz os buffers a partir de 1 MiB, e `spare64-cut-k`/`spare64-k` medem 64 MB guardados.
- **O corte depois das correções** (`overview.py`): `late-cut-k` 9,99 fps, motor 3D 78 %, placa parada 17,7 ms por
  quadro, 16,0 atrás da thread de envio, que trabalha 106 ms por quadro; `spare-late-cut-k` 10,69 fps, motor 3D 79 %,
  parada 13,0 ms (11,0 atrás da thread de envio), thread de envio 96 ms. A CPU da máquina 61–63 %, 6,8–7,2 núcleos.
- **`prof-cut-k`** (16:54, o perfil no corte com o pool novo e as listas tardias, 120 s): 6,25 núcleos; as chamadas de
  criar e destruir memória caíram de ~10 % para ~4 % da CPU; na thread de envio o `Present` do host aparece com 28 % das
  amostras (deve ser espera no kernel, que o leitor não separa) e o `NtGetWriteWatch` com 9 %. O resto está espalhado
  (o `keep` e o `view_at` dos heaps, o `bind_as` dos tradutores, o driver): sem um ponto quente grande.
- **`spare64-cut-k`** (17:10, build das 17:07: buffers de envio a partir de 1 MiB, 64 MB guardados): **11,29 fps no
  corte** (sem guardar 9,99; 256 MB com o mínimo de 8 MiB 10,69), "taking" 2,5–2,8 ms por quadro, memória
  compartilhada 5 275 MB (a mesma de `late-cut-k`). RAM livre 760 MB, mas o commit do jogo é o mesmo nas três rodadas
  (~18,4 GB): o que muda é quanto dele o Windows deixa na RAM (working set 7,3 / 8,9 / 8,3 GB). **A "RAM livre" oscila
  com o corte que o Windows faz no working set de um commit de 18 GB num PC de 16 GB**, não com estes ajustes; o que
  eles mudam de fato é a memória compartilhada (as listas tardias: −0,6 GB). Para 2 GB livres de verdade, o commit do
  jogo precisa cair.
- `spare64-k` (17:21, a base com 64 MB guardados): 4,49 fps, mas com a VRAM acima do orçamento no meio da rodada (7,7 GB
  aos ~320 s; as outras ~6,3) e o fps entre 3,7 e 6,9 dentro dela; a memória de envio fica na memória do PC, não na da
  placa. `base-k7` e `base-k8` (o perfil novo, limpo) dizem se foi a cena.
- **`base-k7`/`base-k8`** (17:43 e 17:54, o perfil novo: pool 256, listas tardias, 64 MB de envio guardados): **6,72 e
  6,73 fps** (a base de hoje 6,25–7,32), 0,4–0,6 listas feitas por quadro, ~905 vivas, RAM livre 1,9–2,0 GB em média.
  O 4,49 de `spare64-k` foi a cena. O perfil fica assim.
- `awake-turns-k` (18:17, `VICTORY_CARD_AWAKE=turns`): 6,80 fps, a base de sempre. `opt127-k` (fria) 2,88 fps,
  compilando. **`opt127-k2` e `opt127-k3` terminaram sozinhas ~40 s depois da carga**: uma lista não fechou (deixada de
  fora pelo `VICTORY_SURVIVE_BAD_LISTS`, a primeira vez que ele agiu), e 7–10 s depois o `Reset` dessa mesma lista falhou
  (0x80004005), o que ainda encerrava o jogo. Build das 19:08: a lista quebrada é largada em vez de voltar ao pool, e um
  `Reset` que falha numa lista quebrada a deixa quebrada. `opt127-k4`/`-k5` testam.
- **`opt127-k4`** (19:06): uma lista não fechou e o jogo seguiu até o fim (nenhum `Reset` falhou): a correção vale.
  5,72 fps, ainda esquentando (369 pipelines sendo feitos). **`opt127-k5`** (19:18, quente): 6,72 fps, o mesmo da base:
  `VICTORY_SHADER_OPT=127` não muda o fps na RX 580.
- **`cut-k9`** (19:29, o corte melhor com o perfil novo): **11,55 fps** (com `spare64-cut-k` 11,29).
- Stamps a 960x540 (`stamps-rs05-k`, sem pular nada): as rodadas de mesh retidas 19,2 ms por quadro, `7a071f90` 11,1,
  `22f49712` 9,6 (32 400 grupos: não segue a resolução), `512416d9` 8,2, `39f0e9ae` 6,1; depois `919bafe0` 4,2,
  `bba90b2f` 3,5, `5b6eed17` 3,4, `4a05640e` 2,3. `cut6-k` pula também os dois seguintes, para medir o teto dos cortes.
- **`cut-k10`** (19:52, o corte melhor, perfil novo): **11,61 fps**; **`cut6-k`** (19:41, o mesmo e mais `919bafe0` e
  `bba90b2f` pulados): 11,67, nada a mais. `base-k9` (20:03): 6,69. **No corte os dois limites se encontram**: o motor
  3D da placa 87 % ocupado e a thread de envio trabalhando 85 ms de um quadro de ~86 (a placa parada ~10 ms por quadro
  atrás dela). Para passar de ~11,6 fps no corte, os dois precisam cair juntos.

## 2026-12-12, manhã: mesh como vertex shader (`VICTORY_MESH_VS=1`, D-055)

Do fork para RX 580 do Old Wolf (bymsec/victory-rx580 `84b3f22a8`, +20 % lá), que segue o esquema do meshemu (FONTES,
12/12). Sem o jogo (`victory mesh-compute <pasta do jogo>`, `VICTORY_MESH_VS_WHY=1`): **9 124 de 9 282** programas de
mesh se qualificam. Os 158 que não se qualificam: 71 passam dos limites, 44 têm threads que se encontram ou gravam
memória, 42 têm uma operação entre lanes. No primeiro teste, nenhum programa se qualificava, porque o `v_mbcnt` (o
índice da lane) era recusado fora do compute; corrigido. No jogo: 1 198 pipelines de mesh com o modo novo, 8 sem ele,
nenhum recusado. Lote alternado, corte, mesmo build:

| Rodada | modo | fps (4–8 min) | draws/quadro | chamadas de mesh/quadro |
|---|---|---|---|---|
| `mvs1-cut-k` (fria) | ligado | 11,89 | 887 | 2 875 |
| `mvs1-cut-k2` | ligado | 12,96 | 681 | 1 959 |
| `mvs0-cut-k` | desligado | 9,78 | 1 492 | 3 412 |
| `mvs1-cut-k3` | ligado | 11,54 | 752 | 2 249 |
| `rt0-cut-k2` (11/12, base) | desligado | 11,50 | 1 107 | ~3 700 |

- **Com o modo ligado, o jogo desenha bem menos** (681–887 draws contra 1 107–1 492). Por isso o fps não compara: a
  carga mudou.
- **As capturas** (`cap-mvs1-k`, `cap-mvs0-k`, quadro 4 096, em `D:\gtavilow-data\capture`) mostram a cena da cela
  certa nos dois modos: paredes, personagem e pátio. **Com o modo ligado, o vidro fosco da janela some** (a vista lá
  fora fica nítida). Falta pelo menos um draw de mesh, e talvez a culling do jogo reaja ao que falta.
- A seguir: achar quais pipelines de mesh param de desenhar no modo novo. Candidatos: os de vidro e transparência, e os
  que leem o `SV_VertexID`, que agora é o índice do vértice no grupo. Depois, medir de novo com a mesma carga.
## 2026-12-14, noite: teste de profundidade antes do pixel shader (`VICTORY_EARLY_DEPTH`, D-056)

Do `larp` (`85b5b41a9`), como o VODKA mantém (FONTES, 14/12). Sem o jogo (`victory mesh-compute`): dos **12 127**
programas de pixel, o console testa a profundidade antes em **3 023**, e **2 423** desses descartam pixels. Lote alternado,
corte, mesmo build (`9536c64b4`), `Present` rápido em todas:

| Rodada | modo | fps (4–8 min) | draws/quadro |
|---|---|---|---|
| `ed1-cut-k` (fria: 385 pipelines feitos no meio da janela) | ligado | 8,97 | 1 104 |
| `ed0-cut-k` | desligado | 11,56 | 1 111 |
| `ed1-cut-k2` | ligado | 11,42 | 1 120 |
| `ed0-cut-k2` | desligado | 11,46 | 1 091 |
| `ed1-cut-k3` | ligado | 11,61 | 1 134 |

- **Neutro** (ligado 11,42/11,61, desligado 11,56/11,46). Num programa que descarta, o driver da AMD já testa a
  profundidade antes do programa e só grava depois (o "re-Z"), então os pixels escondidos já não eram sombreados. A
  marca muda só quem grava a profundidade, e quando.
- Fica ligado: é o que o console faz, e um programa que escreve em views deixa de escrever por pixels que o teste rejeita.
## 2026-12-14, noite: mesh como vertex shader de novo (D-055)

**O vidro fosco nunca sumiu.** O quadro 4096 não cai no mesmo instante do jogo em todas as rodadas; o personagem estava
em outra pose. Procurando, para cada captura, o quadro da referência (`cap-mvs0-k`, sem o modo) mais parecido na imagem
inteira, a captura com o modo (`cap-mvs1-k`, quadro 4096) bate com o quadro 4259 da referência: diferença média 2,9 nas
células da janela. As duas primeiras rodadas de uma busca por metades (`VICTORY_MESH_VS_PART`) também batem (4,7 e 3,7).
A imagem do modo está certa nessa cena.

Lote alternado, corte, build de 14/12 (teste de profundidade ligado), 1 889 programas de mesh na forma de VS:

| Rodada | modo | fps (4–8 min) | draws/quadro |
|---|---|---|---|
| `mvs1-cut-m` | ligado | 11,32 | 1 111 |
| `mvs0-cut-m` | desligado | 11,57 | 1 106 |
| `mvs1-cut-m2` | ligado | 11,30 | 1 094 |
| `mvs0-cut-m2` | desligado | 11,42 | 1 098 |
| `mvs1-cut-m3` | ligado | 11,56 | 1 116 |
| `mvs0-cut-m3` | desligado | 11,63 | 1 135 |

- **Neutro, um pouco abaixo** (11,39 contra 11,54 de média). Os draws por quadro agora são os mesmos nos dois modos; a
  diferença de 12/12 (681–887 contra 1 492) não se repete.
- O +20 % do fork do Old Wolf não vem para cá. Ali o fallback é outro (o `mesh_emu.rs` da linha `rx580`); no nosso, o
  `VICTORY_MESH_RUN` já junta os computes, e a conta dos vértices não é o que pesa.
- Os ~255 draws por quadro "sem pipeline do host" das linhas de fps são os estágios do construtor de BVH (o RT fica
  desligado no low): esperado.
## 2026-12-14, noite: sombras distantes do sol sem os draws de mesh (`VICTORY_SKIP_SHADOW_MESH=1`, D-057)

Do nomesh patch do darner, como está no PR #381 do VODKA (FONTES, 12/12, item 4). As células 2 e 3 do atlas de sombra
do sol (768×3072 no low, quatro cascatas da mais perto para a mais longe) ficam sem os draws de mesh: ~530–580 chamadas
indiretas de mesh por quadro deixadas de fora na cela. Lote alternado, corte, mesmo build:

| Rodada | modo | fps (4–8 min) | draws/quadro |
|---|---|---|---|
| `ssm1-cut-k` | pula | 11,73 | 1 097 |
| `ssm0-cut-k` | desenha | 11,63 | 1 107 |
| `ssm1-cut-k2` | pula | 11,78 | 1 085 |
| `ssm0-cut-k2` | desenha | 10,93 | 1 113 |

- **+1 a +4 %** (11,76 contra 11,63; a 10,93 parece fora da curva). É do tamanho da densidade de pessoas, trocando as
  sombras distantes do cenário. A captura da cena ficou para depois: a cela mostra pouco das cascatas distantes.
## 2026-12-14/15, noite: o exe do release e o tempo da placa por passe (rumo aos 30 fps)

**O `victory.exe` do release v0.1.0** (compilado da árvore pública, caminhos trocados), corte, mesma cena:
`relcheck-cut-k` 11,84 fps; com pessoas e carros 0,5 e sem as sombras distantes, `best-cut-k` 11,81 e `best-cut-k2` 12,09.
Na cela as trocas não mudam nada (não há multidão nem trânsito).

**Onde está o limite no corte, hoje** (linha do relógio da placa, `relcheck-cut-k`): a placa tem trabalho na fila ~97 %
do quadro, e a thread que envia espera por ela 24,7 ms por quadro. **O limite é a placa.** As threads do jogo esperam
17,7 ms por quadro nos `Present`. O perfil de 11/12 (`prof-cut4-k`) já mostrava a CPU longe do limite: 7,3 de 12
núcleos, a thread de envio em 0,48 núcleo (41 % das amostras esperando), as de lista 78 % esperando.

**O tempo da placa por trechos** (`seg-cut-m`, `VICTORY_RT_STAMPS=3`, 11,51 fps): 557 trechos, **62,7 ms por quadro** de
~87. Os ~22 ms restantes ficam fora dos trechos: o nosso trabalho no começo de cada lista, as esperas entre envios e a
placa parada. Por pipeline, ms por quadro:

| O quê | ms | Nome (das fontes) |
|---|---|---|
| rodadas de mesh seguradas (212) | 10,23 | fallback de mesh |
| `22f49712` | 6,11 | (sem nome; essencial: pulado, a tela fica preta) |
| `34fb51b8` | 3,45 | reflexos (variante `_ReflectiveCaustics`) |
| `756fa3f4` + `5aaa5696` + `13698681` + `a1bf269d` | 3,43 | cadeia de dispersão (`CS_GatherDensityAreaForReadBack`, `CS_SortRayTiles`) |
| `39f0e9ae` | 2,41 | (sem nome; 61 mil instruções escalares no console) |
| draws `64310162`/`f758c2f8` (104) | 2,18 | |
| `0a5ecfee` + `5cf00dc3` | 1,85 | máscaras de sombra do cabelo (`CS_GenerateShadowMasks_HairOnly`) |
| `2dc364df` + `940c2635` | 1,41 | iluminação global (`FinalGather_0_1_1_0`, `FinalGather_1_1_1_0`) |
| `7a071f90` | — | luzes locais por raymarch (`GatherRaymarchedLocalLightsClassified20`) |

**A conta para 30 fps** (33 ms de placa por quadro): só os passes do jogo já somam 62,7 ms no corte. Mesmo zerando os
~22 ms que são nossos, faltaria cortar metade do trabalho do jogo. Para 20 fps (50 ms), seria preciso zerar quase todo o
nosso e cortar ~20 % do jogo.
**Onde vão os ~22 ms da placa fora dos passes** (stamps novos no modo de trechos, commit `2cd2590c4`; corte, por quadro):

| Rodada | trechos (draws e dispatches do jogo) | vãos dentro das listas | começo das listas (49,6 por quadro) | fps |
|---|---|---|---|---|
| `seg-gap-k` | 63,7 ms | 3,7 ms (507) | — | 11,07 |
| `seg-pro-k` | 63,1 ms | 3,7 ms | **14,4 ms** (~0,29 ms por lista) | 11,22 |
| `seg-simul-k` (alvos de cor sem compressão) | 63,7 ms | 3,7 ms | **20,7 ms** | 11,08 |

- **O começo das listas pesa 14,4 ms por quadro**, mas não é só nosso. O medidor só marca draws e dispatches como
  trabalho; as limpezas, cópias e resolves do próprio jogo antes do primeiro draw de cada lista caem nesse começo. Sem
  compressão nos alvos ele sobe 6 ms: as limpezas perdem o "fast clear". Não é a descompressão de DCC (seria o contrário).
- **Os vãos entre um trabalho e outro do jogo são pequenos** (3,7 ms em 507): o que gravamos entre os passes não pesa.
- Próximo passo: contar as cópias, limpezas e resolves do jogo como trabalho nos stamps (`list.rs`: `copy_buffer_region`,
  `copy_resource`, `copy_texture_region`, `resolve`, `clear_rtv`, `clear_dsv`, `copy_memory`, e os de `list/thin.rs`),
  para separar o que é do jogo do que é nosso no começo das listas.
**Com as cópias, limpezas e resolves do jogo contados como trabalho** (`seg-ops-k`, `rtstamps::title_op` em 7 entradas
de `list.rs`; corte, 11,05 fps, por quadro): trechos 64,3 ms (as operações do jogo são 1,7 ms em 83), vãos 3,7 ms, **começo
das listas 23,8 ms em 61,7 listas** (~0,39 ms cada). A soma (91,8) fecha o quadro de ~90,5 ms com a placa cheia.

- **~24 ms por quadro (~26 % da placa) são o nosso preparo no começo das listas**, antes da primeira coisa do jogo. As
  listas que só fazem cópias do jogo agora entram na conta: antes da cópia do jogo vêm as nossas (os refreshes da
  memória do título para as cópias na placa, as transições).
- **É o maior alvo sem tocar na imagem.** Próximo passo: separar dentro desse preparo as cópias (bytes, quantas), as
  transições e o resto. Depois: juntar as cópias num ponto só por envio, ou numa fila de cópia que corra ao lado do
  trabalho gráfico, e não copiar o que não mudou.
## 2026-12-15: passes do jogo fora (cabelo, neblina, raios das sondas) e o tempo de cada lista sozinha

O usuário dispensou as sombras do cabelo, os reflexos e a dispersão. Os nomes vêm das fontes: `0a5ecfee6b79e13b` é
`CS_GenerateShadowMasks_HairOnly` (findings do mandy); a "dispersão" (`13698681`, `5aaa5696`, `a1bf269d`, `756fa3f4`) é o
grupo "fog" do `oldwolf` (`rx580/skip/skip_fog.txt`, 129 hashes, `533901a4a` de bymsec: "All clouds and fog. Off: clear
sky, big fps gain"). **O que eu chamava de reflexos não é:** `34fb51b8a0312e82` é `CS_ScreenProbes_TemporalResolve_ReflectiveCaustics`,
e o `oldwolf` avisa que a luz ambiente depende dele (sem ele, tudo preto de dia). Os reflexos de verdade (grupo "refl",
67 hashes) custam ~0 ms no corte (`oldwolf`: "Off: no fps gain, may smear"). Fora com `VICTORY_SKIP_PIPELINES`
(diagnostics), corte, mesmos saves, alternadas:

| Rodada | Fora | fps |
|---|---|---|
| `hf0-cut-k` / `k2` | nada (base) | 11,60 / 11,60 |
| `hf1-cut-k` / `k2` | cabelo (`0a5ecfee`, `888af37a`) + neblina (129) | 12,00 / 11,88 (+3 %) |
| `hfs-cut-k` / `k2` | os mesmos + raios das sondas de tela (`oldwolf` "sprays" + "sptrace", 8: `39f0e9ae` 2,4 ms) | 12,21 / 12,84 (+5 a +11 %) |

- **A imagem (`cap-hfs-k` contra `cap-mvs0-k`, quadros mais parecidos 4403 e 3123):** a neblina some sem defeito (a vista
  pela janela fica mais limpa, o céu mais azul). **Mas aparecem quadrados escuros em volta do rabo de cavalo**, por cima da
  camisa: os ladrilhos de cabelo que a máscara do cabelo escreveria ficam com o que havia. Quase certo que é o `0a5ecfee`
  (só nos ladrilhos do cabelo); falta a captura de confirmação sem ele (neblina + raios só). Até lá, nada vai ao perfil.
- O `5cf00dc3`, no mesmo trecho do cabelo, é do grupo "shadow" do `oldwolf` (sombras do sol): fica.

**Cada lista sozinha** (`tim-cut-k`, `VICTORY_GPU_TIMING=1`: cada lista enviada e esperada à parte; 4,7 fps, valem as
linhas, não o fps), por quadro: 295 listas, 128 ms do envio ao sinal; as do jogo 210 (106–109 ms); **prelúdios 10,1–10,8
ms em 60**; **comparações de cópias na memória da placa 9,6–9,8 ms em 24-25**; a lista mais curta 65–70 us (o custo fixo
de um envio esperado, não do trabalho).

- **Os prelúdios são 60 por quadro, quase o mesmo número dos começos de lista medidos (61,7).** O prelúdio de cada lista
  (as transições das texturas do estado real para o que a lista espera, as cópias entre profundidade e cor, os uploads;
  `HostList::prelude`) corre logo antes dela: é o primeiro suspeito dos ~24 ms. Sozinhos eles levam ~10 ms (com ~70 us de
  envio cada, ~6 ms de trabalho); no fluxo normal, o que se espera deles cai no começo da lista seguinte.
- **As comparações de cópias (~10 ms em 24 listas) são outra conta nossa** que os trechos não mostravam (devem correr em
  outra fila ou no fim das listas). Próximo: onde correm e se dá para não comparar o que não mudou.
- A hipótese (a), um custo fixo grande por lista no driver, perde força: a lista mais curta leva 65–70 us do envio ao
  sinal, com a espera da CPU incluída.

**16/12, o perfil low com neblina e raios das sondas fora e o cabelo ligado** (D-058): `cap-low-k` (4 524 linhas de
passes pulados no console), quadros 4403 e 4003 contra os mais parecidos da base (3291, 3099; fora da janela 13,0 e 13,4,
como na `cap-hfs-k`: é a neblina que sai). **Sem os ladrilhos escuros nas costas**: eram as máscaras do cabelo. A luz da
cena fica igual à da base. O fps desse conjunto exato não foi medido à parte: o `hfs` (com o cabelo fora também, ~0,9 ms)
deu 12,21 / 12,84 contra 11,60 / 11,60.

## 2026-12-16: o começo das listas some com a neblina fora, e o limite passa à thread de envio

Todas no corte, com o perfil low novo (neblina e raios das sondas fora, D-058), `VICTORY_RT_STAMPS=3`, por quadro:

| Rodada | o que mede | trechos | vãos | começo das listas | outro | fps |
|---|---|---|---|---|---|---|
| `seg-ops-k` (15/12, perfil antigo) | — | 64,3 ms | 3,7 | **23,8** (61,7) | — | 11,05 |
| `seg-pre-k` | prelúdios por parte | 55,2 | 3,2 | **0,0** (59,9) | prelúdios inteiros 0,61 ms (63,6) | 10,84 |
| `seg-drain-k` | o mesmo, cada prelúdio esperado no fim | 54,9 | 3,2 | 0,0 | prelúdios 0,68 ms | 10,81 |
| `seg-cmp-k` | as comparações de cópias, sem stamps nos prelúdios | 55,2 | 3,2 | 0,0 (58,4) | comparações 2,98 ms (14,1 listas, 290 passes) | 11,04 |

- **Os prelúdios não são os ~24 ms:** inteiros custam 0,6–0,7 ms por quadro. As transições deles são 430–460 por quadro,
  quase todas entre `0xc0` (leitura por shaders), `0x8` (escrita por UAV), `0x4` (alvo de cor) e `0x400` (destino de cópia).
- **O começo das listas foi a 0 com a neblina e os raios fora**, com ou sem stamps no prelúdio. Os ~24 ms eram ligados a
  esses passes do jogo, não ao nosso preparo: o mais provável é a lista gráfica esperando, no começo, trabalho deles
  que corre noutra fila ou num ponto que o medidor não marca. A tabela de 15/12 ("~24 ms nossos") estava errada no dono.
- **As comparações de cópias na memória da placa** levam 3,0 ms por quadro no fluxo normal (14 listas), não os ~10 ms
  da rodada de cada lista sozinha (que somava a espera de cada envio).
- **O limite agora é a CPU da thread de envio** (`seg-cmp-k`, média de 4 a 8 min, 220 linhas): a placa ocupada 89 %,
  **parada ~12 ms por quadro atrás da thread de envio**, e a thread esperando a placa só 8,1 ms. A thread trabalha ~80
  dos ~90 ms: refreshes e passos das listas 24,2 ms, espera dos registros dos heaps 11,6, os bytes do título sob as
  escritas dos voos 9,5, cópias na memória da placa 8,3, esperando voos 7,1, planejando passos na placa 7,0, o write
  watch 6,7, heaps 3,0, enviar 1,3. Sem os stamps (`hfs-cut-k`/`k2`, 15/12) o quadro é 78–82 ms; o mesmo quadro de
  passes do jogo menor deixa a placa esperando a CPU.
- A rodada fria do tradutor 6 (`warm6-cut-k`, o `v_mbcnt` de programas wave32, portado do `vodkardna` `c5b65d785`)
  chegou ao mundo sem erro: 10,71 fps com o cache frio. As janelas com faixas não foram conferidas em captura.

**O perfil low de 16/12 contra a base, alternados** (corte, tradutor 6 quente, nada mais mudado):
`base16-cut-k` / `k2` (`VICTORY_SKIP_PIPELINES=''`) 11,62 / 11,77; `low16-cut-k3` / `k4` (neblina e raios fora, cabelo
ligado) 12,37 / 12,55: **+6,5 %**. As duas primeiras do perfil, logo depois da rodada fria (`low16-cut-k` / `k2`), deram
11,08 / 11,17, sem base ao lado: outro período (D-048).

## 2026-12-17: `VICTORY_PORT_JOURNAL=1` com o limite na thread de envio (D-059)

Corte, perfil low de 16/12, alternados, quatro pares: ligado 12,48 / 12,66 / 12,52 / 12,56 fps (média 12,56), desligado
12,47 / 12,33 / 12,48 / 12,29 (12,39): **+1,3 %**, ganhou os quatro. Nos dois primeiros pares (média de 4 a 8 min): a
espera da thread de envio pelos registros dos heaps 2,3 / 3,5 ms contra 8,0 / 6,4; o write watch 8,4 / 7,1 contra 6,8 /
6,8; a placa ocupada 86–87 % contra 85 %, parada atrás da thread de envio 12,2–13,0 ms contra 13,2–15,6. O tempo que a
espera deixa vai em parte para outras etapas da mesma thread (refreshes 24 ms, bytes sob voos 9,5, cópias na placa 8,3).

## 2026-12-17, tarde: o lock do heap do Windows na thread de envio, e o mimalloc (D-060)

**O perfil de amostras da CPU** (`prof-low-k`, corte, perfil low de 17/12, `VICTORY_PROFILE=360,420,4`; 7,8 núcleos no
total): a thread de envio fica na CPU só ~60 % do tempo (0,51 núcleo); no resto espera outras threads. Das amostras dela
(rodando ou esperando), separadas pela chamada debaixo de `Host::submit`: `take_steps` 12,3 %, `refresh_spans` 11,7 %,
`stale_under_flights` 8,6 %, o write watch (`ask_once`) 5,4 %. **16 % das amostras dela estão dentro do heap do Windows**
(`RtlAllocateHeap`/`RtlFreeHeap`): 9,2 % esperando o lock do heap (em `take_steps` e `Held::range`) e 7,1 % alocando. As
outras threads nossas também esperam esse lock: as de lista 8,2 % das amostras (`defer_refresh`, `bind_as`), a dos heaps
7,2 %, aside e relay 5,6 %, a `late-wait` 4,2 %. As alocações do Rust iam todas para o heap do processo (o alocador global
era o `System`, com o contador de diagnóstico em volta), e blocos acima de 16 KB passam pelo lock dele.

**O mimalloc como alocador do Rust** (Microsoft, MIT; o crate `mimalloc` 0.1.52 / `libmimalloc-sys` 0.1.49, como no VODKA
v0.4.0, com as opções de pouca memória do VODKA: purga a 200 ms, páginas confirmadas sob demanda). Corte, perfil low,
alternados; `sys` é o exe de 16/12 22:11 (o do perfil e das rodadas `pj`) copiado para `target\diag-sys`:

| Par | mimalloc (`mim-cut-k*`) | heap do sistema (`sys-cut-k*`) |
|---|---|---|
| 1 | 13,59 | 12,28 |
| 2 | 13,67 | 12,25 |
| 3 | 13,65 | 12,24 |
| 4 | (11,01) | 12,35 |
| 5 | 13,72 | 11,28 |

- **+11,3 %** nos três primeiros pares (média 13,64 contra 12,26), com folga em cada um. **O par 4 não vale:** a janela de 4
  a 8 min do `mim-cut-k4` caiu para ~10 fps entre 17:17 e 17:20 (UTC), justo quando eu rodava ~1 500 processos do `git`
  e um clone na mesma CPU, e voltou a 13–14 depois. O par 5, feito de novo, limpo: 13,72, o mesmo nível dos outros do
  mimalloc; o `sys-cut-k5` (11,28) saiu abaixo dos outros três do sistema.
- **A placa quase não espera mais a thread de envio** (par 1, média de 4 a 8 min): parada atrás dela 4,6 ms por quadro
  contra 15,4; ocupada 93,7 % contra 84,8 %. Na thread de envio caem quase todas as etapas: bytes do título sob os voos
  7,4 contra 9,5 ms, cópias na memória da placa 8,8 contra 11,4, passos das listas 24,5 contra 26,6, planejar 6,7 contra
  7,7, esperando voos 5,4 contra 8,1. **O limite volta a ser a placa.**
- **Memória:** o privado do processo sobe ~200 MB (16,86 contra 16,66 GB no par 1); o heap do sistema cai de 2,8 para
  1,3 GB (as alocações do Rust saem dele). O working set sobe ~1,4 GB (9,7 contra 8,3 GB): a memória do mimalloc fica
  residente, a do heap era em parte despejada. A RAM livre ficou na faixa da base (1,18 / 1,96 / 1,62 GB contra 1,85 /
  1,91 / 1,77 GB, mínimos 0,85–1,67 contra 1,20–1,54): a do par 1 mais baixa, a dos outros igual.

**Com o mimalloc e os stamps de trechos** (`seg-mim-k`, `VICTORY_RT_STAMPS=3`): a placa ocupada 95,4 %, parada atrás da thread
de envio 3,4 ms por quadro, e a thread esperando a placa 5,8 ms. Os trechos do jogo seguem em 54,5 ms (553); as mesmas
fatias do `seg-cmp-k` de 16/12 (rodadas de mesh 11,0 ms em 238).

**O tempo da placa por pipeline no perfil low novo** (`seg-cmp-k`, 16/12, antes do mimalloc; `segs.py`): 54,5 ms por quadro
em 551 trechos. Uma "rodada de mesh segurada" (`draw.rs`, `end_mesh_run`) mede a conversão, o programa de mesh como compute
e os draws da geometria (raster e pixels): os 11 ms são a maior parte do desenho da cena, não só o custo do fallback (o
mesh como vertex shader, sem o compute, não ganhou fps em 14/12). As rodadas de mesh seguradas (o nosso fallback) 10,9 ms em 235 (20 %); `22f49712` 6,1; `34fb51b8` (a
resolução das sondas de tela) 3,5; os draws `64310162`/`f758c2f8` 2,3 em 103; as cópias, limpezas e resolves do jogo 1,7
em 83; `7affbd5b`/`6318f669` 1,3 num draw; `5cf00dc3` e `0a5ecfee` (sombras do sol e do cabelo) 0,9 cada.

## 2026-12-17/18, noite: cortes de imagem com a placa como limite (escala 0,4, configurações do título no mínimo, sombras distantes sem mesh)

O usuário liberou medir cortes que mudam a imagem. Em 05/12 nenhum deles mudou o fps, mas então o limite era a camada; com
o mimalloc a placa ficava ~94 % ocupada. Corte, perfil low, exe da ponta com a escala de render liberada até 0,33 (o
`VICTORY_RENDER_SCALE` aceitava de 0,5 a 1,0; o do FidelityFX segue de 0,5 a 1,0, por já ter travado em 0,5). Duas voltas
alternadas, a segunda na ordem inversa (`lw-*-k`, `lw-*-k2`; `world.py`, fps de 4 a 8 min depois da carga do mundo):

| Rodada | O que muda | Volta 1 | Volta 2 | Média |
|---|---|---|---|---|
| `lw-base` | nada (o corte) | 12,53 | 13,40 | 12,97 (13,59–13,72 no `mim-cut-k*` de 17/12) |
| `lw-rs40` | escala 0,4 (768x432 no 1080p, contra 960x540) | 13,93 | 13,91 | 13,92 |
| `lw-elow` | as configurações do título no mínimo, como o `e-low-k` de 05/12 (sombras 1024 px, 2 cascatas, distância mínima, sem sombras de grama e extras; volumétricos 128 px; LOD 0,35, objetos pequenos 2,5, distâncias 0,6; folhagem, árvores e tesselação no baixo) | 14,04 | 13,68 | 13,86 |
| `lw-ssm` | as sombras distantes do sol sem os draws de mesh (D-057) | 13,58 | 13,90 | 13,74 |
| `lw-all` | os três juntos (escala 0,4) | 13,97 | 13,91 | 13,94 |

- **Cada corte dá de +2 a +4 %, e eles não se somam:** todos param em ~13,7–14,0 fps. Contra a base de seis rodadas
  (estas duas e as quatro do `mim-cut-k*`, média 13,43): escala 0,4 +3,6 %, tudo junto +3,8 %, configurações no mínimo
  +3,2 %, sombras sem mesh +2,3 %. O `lw-base-k` ficou baixo a janela toda (12,0–12,9 a cada 30 s, sem queda pontual) e
  nada pesado rodou junto; sem causa achada.
- **Por que param ali:** a placa e a thread de envio estão quase empatadas. Ocupação da placa (volta 2, de 4 a 8 min) vezes
  o quadro: base 92,1 % de 74,6 ms = 68,7 ms; escala 0,4 88,9 % de 71,9 = 63,9; tudo junto 88,1 % de 71,9 = 63,3;
  configurações no mínimo 93,4 % de 73,1 = 68,3; sombras sem mesh 93,7 % de 71,9 = 67,4. A escala 0,4 tira ~5 ms da placa;
  as sombras, 0–1 ms (a cena é a cela, um interior). Assim que a placa alivia, ela volta a esperar a thread de envio: parada
  atrás dela 5,9 ms na base, 7,8 com a escala 0,4, 8,4 com tudo junto. As etapas da thread de envio não mudam com os cortes
  (passos das listas 22–24 ms, write watch 7–8, bytes sob os voos 6–8, cópias na placa 8–9).
- **O tempo da placa, somado** (`seg-mim-k`, 17/12): trechos do jogo 54,5 ms, vãos entre eles 3,2, o nosso começo das listas
  3,8 e as nossas comparações de cópias 3,0: ~64,5 ms. Os cortes de imagem só alcançam a parte que depende de pixels e
  sombras desses 54,5 ms.
- Draws por quadro iguais em todas (1 056–1 161); memória na faixa da base (RAM livre 1,98–2,22 GB).

## 2026-12-18, manhã: a imagem a 0,4 para o usuário, e as esperas da thread de envio por leituras (teto zero)

**Capturas em tamanho cheio** (`VICTORY_CAPTURE_FULL=1`, novo: os quadros eram salvos pela metade, um pixel em cada dois,
o que esconde a perda de nitidez). `cap-rs50-k` e `cap-rs40-k`, quadros 1 000 e 2 500 depois do primeiro do mundo, mandados
ao usuário (fora do repo). A 0,4 o cabelo e as bordas ficam um pouco mais moles; o vidro da janela fica menos ondulado (o
efeito do vidro depende da resolução); um papel na parede só aparece na rodada a 0,4 (carregamento, não a escala).

**O que a thread de envio espera da placa** (`blame`, linhas "waited for flights", de 330 a 570 s do console): quase toda a
espera "title memory read" (5–8 ms por quadro) é um único caso, ~0,15 vez por quadro de ~50 ms cada (a placa esvaziada): um
fill de 0x180 bytes do anel de constantes do título, dentro dos 174 MB que os passes de skinning declaram escrever (uma view
sem tamanho), recusado pelos passos na placa por uma cópia "at its place" na mesma submissão (`BEHIND_PLACED`). O mesmo caso
de 10/12 (`VICTORY_PORT_RT`, neutro).

| Rodada | O que muda | fps | Espera da thread pela placa (ms/quadro) | Placa parada atrás dela |
|---|---|---|---|---|
| `fill2-cut-k` / `k2` | `VICTORY_FILL_TITLE=2` (o fill segue se nenhum shader escreveu na página em 600 quadros) | 13,07 / 13,59 | 9,2 / 10,5 | 6,9 / 4,5 |
| `fill0-cut-k` / `k2` | – | 13,43 / 13,43 | 9,0 / 7,5 | 6,3 / 6,6 |
| `stale1-cut-k` / `k2` | `VICTORY_READ_STALE=1` (novo, só diagnóstico: não espera, lê os bytes como estão) | 13,40 / 13,60 | 1,4 / 1,5 | 5,4 / 5,4 |
| `stale0-cut-k` / `k2` | – | 13,50 / 13,86 | 8,7 / 4,0 | 6,2 / 3,5 |

- Com o `VICTORY_FILL_TITLE=2` a espera do fill cai (7,5 para 2,7 ms por quadro), mas passa para "what a copy at its place
  writes" (5,9 ms, 0,4 vez por quadro): o total fica igual.
- **Sem espera nenhuma por leituras, o fps não muda:** a thread de envio quase não espera mais (1,4 contra 8,7 ms), e a
  placa continua parada atrás dela ~5,4 ms por quadro. Durante essas esperas a placa está trabalhando no que tem na fila;
  depois delas, fica parada só o preparo de um envio (como em 10/12). **O teto desta frente é zero;** o conserto (os bytes
  copiados na placa logo depois da cópia do título) não vale o trabalho.
- O que sobra: a placa ~92 % ocupada (~67 ms) e ~5 ms por quadro parada atrás da thread de envio, que não vêm dessas esperas.

## 2026-12-18, tarde: a fila de compute do jogo, os grupos de mesh abertos e o começo das listas

O usuário escolheu o rumo (18/12): primeiro o trabalho da placa, depois a thread de envio, até 20 fps; depois estabilizar,
baixar a VRAM, FSR e 30 travados.

**A fila de compute do jogo** (`seg-q-k`; os stamps de trechos agora somam à parte as listas das filas de compute do
título, as de tipo 2, marcadas a cada reset): **3,2–3,4 ms da placa por quadro** em 42,6 trechos de passes pequenos
(`1ea7e2db`, `5da83868`, `a25ed0e3`, `4a05640e`, `251d57fa`, 0,2–0,3 ms cada), de ~65 ms. Uma fila de compute do host ao
lado do desenho (como o `LARP_ASYNC_COMPUTE` do VODKA) tiraria no máximo ~5 %, e pede reescrever o envio em duas filas
com as esperas entre elas. **Fica para depois.**

**Os grupos de mesh abertos** (`VICTORY_MESH_RUN_KEEP`, ligado por padrão; `0` volta ao jeito de antes). Em `seg-mim-k`
146 dos 238 grupos por quadro fechavam numa referência de stencil do título, 19 numa topologia e 12 num buffer de
índice, três esperas da placa cada. Agora cada chamada segurada guarda a referência de stencil da sua hora e o desenho
dela a põe (a do título volta depois do grupo); os desenhos do grupo já punham topologia e índice próprios. Alternado no
corte (`world.py`, fps de 4 a 8 min depois da carga):

| Rodada | Grupos por quadro (chamadas cada) | Placa ocupada | Placa parada atrás da thread de envio | fps |
|---|---|---|---|---|
| `keep1-cut-k` / `k2` | 106 / 107 (34) | 87,7 / 90,2 % | 8,9 / 7,0 ms | 13,32 / 13,58 |
| `keep0-cut-k` / `k2` | 237 / 238 (15) | 92,6 / 92,6 % | 5,2 / 5,4 ms | 13,35 / 13,50 |

- O trabalho da placa cai ~3 ms por quadro (~69 para ~66 ms); nos stamps (`seg-keep-k`) os grupos de mesh vão de
  11,0 ms em 238 para **6,4 ms em 107**, e os trechos do jogo de 54,5 para 50,7 ms.
- **O fps não muda:** a placa passa a esperar mais a thread de envio (5 para 7–9 ms por quadro), que volta a ser o limite.
- A imagem (`cap-keep-k`, quadros 1 000 e 2 500 depois do primeiro do mundo) igual à de `cap-rs50-k`: a cela, as pessoas
  pela janela, o cabelo, a luz.

**O começo das listas não é nosso.** Em `seg-mim-k` 3,8 ms, em `seg-q-k` 6,3, em `seg-keep-k` 9,2 ms por quadro, quase
nunca com barreiras gravadas nele (1 lista por quadro). Somado pelo primeiro trabalho depois dele (`seg-first-k`): **7,56
dos 7,6 ms são uma lista por quadro**, a parte de uma lista da fila de compute do título depois das esperas por valores de
memória (`WAIT VALUE`), cujo primeiro trabalho é o `4e7bba07`; os outros ~58 começos por quadro são ~0. Os stamps da placa
são escritos quando o processador de comandos chega a eles, não quando o trabalho anterior acaba: o último trecho de uma
lista termina antes do trabalho dela, e o começo dessa lista leva a cauda do desenho que vem antes (o que escreve o valor).
**O trabalho nosso na placa é ~6 ms por quadro** (as comparações das cópias 3,0, os vãos 3,2, onde ficam as barreiras do
próprio jogo); o resto é do jogo.

**A thread de envio** (perfil de amostras `prof-keep-k`, 360–420 s, relatório em `D:\gtavilow-data\prof\prof-keep-k.report.txt`):
0,55 núcleo, o tempo espalhado. Por quadro, mais ou menos: o write watch ~6 ms (`NtGetWriteWatch`, quase todo dos
refreshes que copiam), o driver da AMD no envio ~6,7 (`ExecuteCommandLists`/`Close`), os refreshes ~7 (9 550 por quadro,
8 638 sem nada a copiar), os passos das listas ~5, os bytes do título sob os voos ~3,4, o alocador dos contadores de
diagnóstico ~2–4 (`copystat` envolve o alocador só no build de diagnóstico).

**O build sem diagnóstico não é mais rápido.** As teclas do lote (`VICTORY_KEYS`) só existiam com diagnóstico, e o
`target\release` ficava na tela de início (`rel-cut-k`, `k2`: 30 fps, 11 draws por quadro); agora existem em todos os
builds. O fps do release sai do console (`.local\analysis\worldc.py`; sem o memwatch, que é de diagnóstico; confere com o
`world.py` a ±0,05 nas rodadas de manhã). Alternado: release 12,20 / 12,41 contra diag 12,34 / 11,94, ~+1,4 %, ruído.

**A placa ficou mais lenta à tarde**, por algo de fora do jogo: a ~12,3 fps ela tem ~72,8 ms de trabalho por quadro
(89,8 % ocupada), contra ~66,3 ms de manhã a 13,6 fps, com os mesmos draws e os mesmos grupos de mesh. O `parsecd` está
aberto (o usuário pode ter se conectado de longe). Daqui em diante só valem comparações alternadas no mesmo período.

**Onde a thread de envio está enquanto a placa fica parada** (linha nova "of that, while the card had nothing of ours
queued": cada parte da preparação conta também o tempo que correu com a placa parada). Da placa parada atrás da thread
(8–11 ms por quadro nestas quatro rodadas): os passos das listas 3,7–5,3 ms (os refreshes, quase todos), as cópias na
memória da placa 1,8–2,6, os registros dos heaps 1,1–1,7 mais a espera por eles 0,2–0,8, o write watch 0,3–0,6, os bytes
do título sob os voos 0,1–0,7. Planejar os passos, esperar os voos e enviar: ~0.

**`VICTORY_ASK_EARLY=2`** (uma thread pergunta o write watch adiantado; desligado desde a rodada `cpu-2`), alternado:
12,33 / 12,90 contra 12,47 / 11,93, sem conclusão. A thread adiantada perguntou 283–350 pedaços de 2 MiB (6,3–9,9 ms
por quadro), e o write watch da thread de envio ficou igual (7,2 ms): como em `cpu-2`, não tira trabalho dela. Fica
desligado.

**`VICTORY_SPLIT_SEND=3`** (todo envio pesado em duas metades, a placa correndo a primeira enquanto a segunda é preparada;
~5 envios por quadro cortados), alternado: `split3` 13,33 / 15,88 contra `split0` 13,98 / 16,13 fps. **Sem ganho** (no par
com a mesma cena, −1,5 %), e a placa parada atrás da thread igual (8,9 contra 7,5 ms; 4,9 contra 4,2 ms).

**A cena muda no meio de algumas rodadas** (a partir das 16:20 UTC de 18/12): alguns minutos depois da carga do mundo os
draws por quadro caem de ~1 050 para ~640 e o fps sobe para 16–17 (`split0-cut-k` aos ~7 min; `split0-cut-k2` e
`split3-cut-k2` aos ~4 min; `split3-cut-k` não, em 10 min). Todas partem do mesmo save. Até as 16:00 UTC as rodadas ficavam
em ~1 120 draws do começo ao fim. A causa não foi vista (sem captura). **Daqui em diante, só se comparam rodadas com os
mesmos draws por quadro na janela** (`worldc.py` os dá).

**A cena que muda é a câmera** (`cap-late-k`, quadros 1 000 a 7 000 depois do primeiro do mundo; o fps sobe para 15 a
partir dos ~4 min, com ~640 draws): a câmera vai inclinando para cima sozinha. Aos 1 000 quadros já está um pouco
inclinada, e aos 4 500 olha só para a janela: o pátio (as pessoas, a torre, o chão) sai da imagem e os draws caem. Nas
capturas da manhã (`cap-rs50-k`, `cap-keep-k`) ela ficava reta na janela. **É o controle do usuário, com a zona morta
um pouco descalibrada** (o usuário, 18/12), não o jogo; o console não mostra pad XInput mesmo assim. O ruído da tarde vem
em parte disso, porque a janela de medida pega ângulos diferentes: comparar só rodadas com os mesmos draws.

## 2026-12-18, noite: a tradução dos shaders contra o código do console (o usuário: a tradução, depois os refreshes)

**O console só traz o código de máquina.** A parte `DXIL` dos contêineres do jogo tem um bitcode de 4 bytes (um toco),
e o programa está só no blob GFX10 (RDNA 2) do `XDAT`: não há DXIL do console para traduzir direto, e o caminho é o de
hoje, levantar o código de máquina (`gfx10`, `structure`, `emit/lower.rs`).

**Quanto a tradução incha** (os 18 passes compute mais pesados de `seg-first-k`, em `D:\gtavilow-data\heavy-now`;
`victory translate` com `VICTORY_HOST_WAVE=64`, `VICTORY_HOST_MIN_WAVE=64`, `VICTORY_GCN_FLOAT=23`; RGA para gfx900 contra
o `shader-info --disasm` do console):

| Passe | Placa (ms) | Console (VALU) | Nosso (VALU) | A mais | VGPRs nosso (console) | Ondas |
|---|---|---|---|---|---|---|
| `22f49712` | 6,11 | 2 512 (2 162) | 3 351 (2 828) | +33 % | 113 (~88) | 2 |
| `34fb51b8` | 3,45 | 1 416 (1 007) | 1 793 (1 099) | +27 % | 78 | 3 |
| `5cf00dc3` | 0,93 | 6 177 (4 334) | 9 991 (7 575) | +62 % | 256 (~87) | 1 |
| `0a5ecfee` | 0,92 | 5 608 (3 880) | 8 478 (6 034) | +51 % | 240 | 1 |
| `fc5e66f8` | 0,77 | 2 113 | 3 578 | +69 % | 33 | 7 |
| `512416d9` | 0,26 | 11 943 | 15 147 | +27 % | 84 | 3 |
| `940c2635` | 0,54 | 2 591 | 3 178 | +23 % | 82 | 3 |

De onde vem, por mistura de instruções (`isamix.py`, no scratchpad):
- **Seno e cosseno:** cada `v_sin_f32`/`v_cos_f32` do console (ângulo em voltas) virava ~10 instruções: a redução das voltas
  inteiras (exata), um select que guarda o -0, ×2π, o ×1/2π do compilador da AMD, o seno e um select que faz o seno de meia
  volta exatamente 0. No `22f49712` (45 senos) era metade do que sobra.
- **As instruções de cubo** (`v_cubeid/sc/tc/ma`): ~20 operações por grupo de 4; no `5cf00dc3` e no `0a5ecfee` (sombras das
  lâmpadas em atlas de faces, 50 e 42 grupos) são a maior parte da sobra.
- As contas de endereço das tabelas de recursos (`s_lshl`/`s_add`/`s_lshr`, `tbuffer_load`: +226 escalares no `34fb51b8`).
- Do próprio GCN, não nossas: o VOP3 da gfx9 não aceita constante literal (`v_mov`/`s_mov` a mais), o compilador desfaz
  ~70 FMads em mul + add e não refaz todos os `med3`.
- Os guards (instruções sem prova de EXEC, cada uma um select do valor antigo) são poucos: 9 de 2 201 instruções vetoriais
  no `22f49712`, 117 de 4 483 no `5cf00dc3` (teste ignorado `guards_left_in_programs`).

**`VICTORY_GCN_FLOAT` bit 64 (`TRIG`, D-063):** o seno e o cosseno de voltas sem os dois selects (o -0 vira +0; os zeros
exatos são ~1e-7 do host); a redução exata fica. No RGA o `22f49712` vai de 3 351 para 3 173 instruções (VALU 2 828 →
2 648), o `512416d9` de 15 147 para 15 025. **Na placa, stamps alternados:**

| Rodada | `VICTORY_GCN_FLOAT` | `22f49712` (ms) | Trechos do jogo (ms) |
|---|---|---|---|
| `seg-trig0-k` / `k2` | 23 | 6,11 / 6,11 | 51,1 / 50,7 |
| `seg-trig1-k2` | 87 | 5,87 | 51,2 |
| `seg-trig1-k` | 87 | 5,84 | (traduzindo e compilando tudo de novo: 3,2 fps) |

- **−4,3 % no passe, como as instruções:** o `22f49712` é limitado pela conta, e cortar instruções vira tempo de placa.
- A primeira rodada com a chave nova traduz e compila tudo (3,2 fps a janela toda); a segunda ainda compilou até 4,5 min
  depois da carga. O fps das duas não conta.
- **A imagem com o `TRIG`** (`cap-trig-k2`, a chave já compilada; quadros 1 000 a 4 000 depois do primeiro do mundo): igual
  à das capturas anteriores (o cabelo, a luz, o pátio, as pessoas, a torre). Em `cap-trig-k` (tudo compilando de novo, a
  fonte do tradutor tinha mudado) faltava o rabo de cavalo aos 1 000 quadros: o pipeline dele ainda não estava pronto.

**Os refreshes: para onde vão as perguntas ao write watch** (`asks-k`; linha nova "kernel askings per frame by the
range asked"). ~270 faixas diferentes por quadro, 5,7–6,4 ms. A mais cara (64 MB, perguntada 3 vezes por quadro, nada
escrito) leva 0,36–0,45 ms; as dez mais caras somam ~1,7 ms. Cada pergunta custa ~25 µs fixos mais ~1,5 µs por MB: o custo
é o número de perguntas, espalhado, não umas poucas faixas grandes. A junção de faixas a menos de 8 MB (`AHEAD_GAP`) já
está perto do ponto de equilíbrio. Um desperdício pequeno: uma faixa de 5,2 MB que o kernel recusa 8,8 vezes por quadro
(0,2 ms). Cortar de verdade pede menos rodadas por quadro (hoje uma por envio), uma mudança de arquitetura.

## 2026-12-19: os dois limites, a placa e a thread de envio (o usuário: a mudança grande dos refreshes e o que mais achar)

**A thread de envio é o segundo limite, não um detalhe.** Na base (`seg-hot0-k`, 13,80 fps) ela trabalha ~59 ms de um
quadro de 72: passos das listas 21,8 ms (refreshes 13,9 em 5 879 por quadro, 5 093 que não copiam nada), cópias na
placa 8,7, write watch 7,4, bytes sob os voos 6,9, planejamento na placa 6,8, registros dos heaps 6,0, envio 1,4. A
placa trabalha ~68 ms. Por isso os cortes de imagem de 17/12 pararam todos em ~14 fps: aliviada a placa, ela passa a
esperar a thread. Para 20 fps os dois precisam cair: a placa para ~50 ms e a thread para menos de ~45.

**Grupos de mesh maiores não compensam** (`seg-run256-k` contra `seg-run64-k`; `VICTORY_MESH_RUN_MB` 1024 contra 256):
68 grupos de 37,9 chamadas contra 103 de 33,3, 5,00 contra 6,35 ms, mas o mesmo custo por chamada (1,93 contra 1,86 µs) e
cenas diferentes (a câmera); a média de chamadas por grupo quase não sobe, e custaria 768 MB da placa. A saída dos grupos
(linha nova): o maior grupo de um programa ocupa 44,5 KB, 94 cabem na fatia de 4 MB e já se pediu 519: fatias menores
não dão. **O preço das partes de um grupo** (`VICTORY_MESH_TWICE`, mesma cena, 106 grupos de 34 chamadas): base 6,49 ms,
cada conversão duas vezes 6,80 (0,09 µs por conversão: juntá-las não rende), uma espera a mais no fim de cada grupo
6,58 (uma espera logo após outra não custa; as esperas próprias do grupo ficam sem preço).

**A comparação das cópias na placa é um heap só** (linha nova, `cmp-k`): o heap de 174 MB do título (`0x3ea60000`
nesta rodada), declarado escrito inteiro por uma view de tabela (~11 por quadro), é 5 568 dos 5 946 pedaços comparados
por quadro (duas vezes por quadro), e só ~48 mudam. **`VICTORY_HOT_COMPARE=1`** (novo, `host/hot.rs`): uma faixa
declarada de 16 MiB ou mais é comparada só onde mudou nas últimas 2 048 comparações, mais um dezesseis avos do resto
em turno. Primeira versão (`seg-hot1-k`): ~1 240 pedaços como mudados há pouco e ~270 em turno, nenhuma mudança achada
atrasada, a comparação 1,54 ms da placa contra 2,98; mas todo pedaço enviado pela CPU ficava para a comparação seguinte
e ~200 por quadro voltavam como mudados: 14,6 MB buscados por quadro contra 4,2, a placa parada atrás da thread 5,1 contra
3,0 ms, 13,57 contra 13,80 fps. Corrigido (`hot::split`): o pedaço que a última comparação olhou ganha hash novo como
antes; só o que ela não olhou fica para a seguinte (medida: `seg-hot2-*`).

**O fill do anel de constantes** (linha "waited for flights"): a thread espera os voos 5–15 ms por quadro por um fill de
memória de upload de 0x180 bytes lido do anel de constantes do título, no heap de 174 MB declarado escrito; cada espera
esvazia a placa. **`VICTORY_FILL_TITLE=2`** (deixa seguir um fill pequeno onde nenhum shader escreveu a página em 600
quadros; medido só em 29/11), alternado no corte:

| Rodada | fps | placa ocupada | parada atrás da thread | assentamentos / espera pela placa |
|---|---|---|---|---|
| `fill2-k` / `k2` | 13,70 / 13,70 | 87,5 / 90,5 % | 8,8 / 6,6 ms | 0,5–0,6 / 6,5–7,4 ms |
| `fill0-k` / `k2` (base) | 13,28 / 13,54 | 87,0 / 86,6 % | 9,6 / 9,8 ms | 0,2 / 9,6–9,9 ms |
| `fill1-k` (`=1`) | 12,22 | 79,0 % | 16,6 ms | 1,0 / 18,3 ms |

O modo 2 dá +2,2 %; o 1 piora (mais assentamentos). Aparecem outras esperas no lugar (outro fill, de 0x2e0 bytes, e "o
que uma cópia no lugar escreve"), como em novembro.

**As recusas do write watch:** ~200 perguntas por quadro são recusadas pelo kernel (1,1 ms), sempre as mesmas faixas.
**`VICTORY_KEEP_REFUSALS`** (novo, ligado por padrão): uma recusa vale até a memória do título ser alocada, liberada ou
remapeada.

**As fontes** (fetch de 19/12, FONTES.md): nada que nos falte para o que limita hoje.

**Mais tarde, 19–20/12** (ver também a VISAO-GERAL, "Diagnóstico geral"):

| Rodada | O que | fps | placa ocupada | parada atrás da thread |
|---|---|---|---|---|
| `seg-hot2-k` / `k2` | `VICTORY_HOT_COMPARE` corrigido (`hot::split`) | 13,34 / 13,38 | 92,3 / 92,5 % | 5,6 / 5,4 ms |
| `seg-hot0-k3` | base | 13,25 | 92,3 % | 5,8 ms |
| `ceil-k` | escala 0,33, título no mínimo, `22f49712` e `34fb51b8` fora (só medida) | **14,46** | 68,8 % | 21,1 ms |
| `nores1-k` / `k2` | `VICTORY_ASK_NORESET=1` | 13,23 / 13,18 | | |
| `nores0-k` / `k2` | base | 13,50 / 13,32 | | |
| `prof19-new-k` / `k2` | perfil low com D-064 | 13,00 / 13,83 | 87,0 / 90,0 % | 10,0 / 7,0 ms |
| `prof19-old-k` / `k2` | sem D-064 | 13,57 / 13,53 | 88,3 / 86,8 % | 8,5 / 9,4 ms |
| `reset1-k` / `k2` | `VICTORY_RESET_ASIDE=1` | 13,94 / 13,85 | 90,4 / 89,8 % | 6,6 / 7,0 ms |
| `reset0-k` / `k2` | base (com D-064) | 13,72 / 13,65 | 86,4 / 85,9 % | 9,8 / 10,1 ms |
| `wrtex-k` / `k2` | `VICTORY_WAIT_RESIDENT=textures` | 13,70 / 14,06 | 86,8 / 90,8 % | 9,4 / 6,3 ms |
| `wrall-k` / `k2` | base | 13,90 / 13,87 | 86,9 / 87,0 % | 9,2 / 9,2 ms |

- **O teto da thread de envio** (`ceil-k`): com a placa 69 % ocupada o jogo dá 14,46 fps; a thread trabalha ~62 ms por
  quadro (passos 28,7, refreshes 19,4 em 8 863, cópias na placa 8,5, write watch 6,8). É o muro.
- **`ASK_NORESET`** deixa o `GetWriteWatch` mais barato (4,5 contra 5,5 ms) mas o reset à parte custa mais: a pergunta
  na thread 8,5 contra 7,5 ms. Fica desligado.
- **O perfil de CPU** (`prof-now-k`, exe e PDB em `D:\gtavilow-data\prof\prof-now-k.bin`): a thread de envio usa 0,54
  núcleo; dentro do `submit`, refreshes 16 %, write watch 16 %, o próprio `submit` 11 %, `stale_under_flights` 6 %,
  `send::take` 5 %, o reset dos allocators 5 % (no driver, com uma consulta do estado do dispositivo). Scripts novos em
  `.local\analysis`: `below.py` (o CPU por chamada abaixo de uma função) e `waits.py`; o `callers.py` aceita `exe=`.
- **O reset fora da thread** (D-065) é a primeira melhora da thread com efeito em todas as medidas: −3 ms de placa parada
  por quadro, −1 ms na thread, +1,5 %. **A residência só para texturas** corta ~70 % das esperas sem mudar o fps.
- **O tradutor do VODKA** (`da4549a76`, compilado offline em `D:\gtavilow-data\vodka-target`, só para medir): nos 12
  passes pesados que o RGA compilou, +0,6 % de instruções contra o nosso no modo exato (de −55 % a +44 %); o nosso perfil
  low tem bem menos que os dois. O `a25ed0e3` sai com 119 instruções nele e 263 no nosso (o identificador da thread).
- **Um registro de mesh indireto por quadro roda vazio:** pede mais grupos do que a fatia comporta (44,5 KB por grupo, 94
  cabem, até 462 pedidos) e é descartado. Geometria faltando.

**O perfil low novo inteiro contra o de 18/12** (D-064 e D-065 desligados), alternado no corte: `p20-new-k` / `k2` 13,78 /
13,72 fps contra `p20-old-k` / `k2` 13,44 / 13,41: **+2,4 %**, as duas novas acima das duas antigas. Enviado ao `vilowka`
(`fase/1-unificacao`, `d62087a14..6c0b511c0`).

## 2026-12-20, manhã: o lock das guardas, o PORT_GUARD e a linha do tempo da thread de envio

**Quem espera o lock das guardas** (`prof-guard-k`, build diag com a medida nova em `watch.rs`: a espera por quem esperou
e o lock tomado sozinho por onde foi tomado): 270–285 esperas por quadro, 93–110 ms somando as threads. As threads do
título (nas faltas de página) 76–83 ms, os refreshes nas threads `victory-wide` 9–17, a thread dos heaps 4–5, a thread
de envio só 3–4,5. Quem segura: `open_faulted` (`watch.rs:2086`, ~416 vezes, 5–6 ms, até 11 ms numa vez), a pergunta do
`guard()` (~110 vezes, 3–4 ms) e a volta dele (~95 vezes, 2 ms). O perfil de CPU põe 30 % da thread de envio no
`NtGdiDdDDIPresent`, mas o Present mede 0,1–0,2 ms por quadro: o amostrador só suspende a thread na volta das chamadas ao
kernel e as infla. Nas chamadas ao sistema valem os cronômetros do código.

Alternadas no corte, de dia (o fps de dia fica ~10 % abaixo do da madrugada, com a placa igualmente ocupada; só a
alternância compara):

| Rodada | O que | fps | placa ocupada | esperas das guardas (todas / do título) | refreshes | passos da thread |
|---|---|---|---|---|---|---|
| `pg1-k` / `k2` | `VICTORY_PORT_GUARD=1` | 12,45 / 12,48 | 87,1 / 87,9 % | 21,9 / 19,8 ms (19,5 / 18,1) | 16,4 / 14,8 ms | 30,2 / 28,3 ms |
| `pg0-k` / `k2` | base | 12,21 / 12,61 | 87,4 / 89,9 % | 99,4 / 102,3 ms (80,6 / 86,4) | 20,4 / 18,4 ms | 33,0 / 29,8 ms |
| `rest10-k` / `k2` | `VICTORY_GUARD_REST=10000` | 12,33 / 11,99 | 88,9 / 86,8 % | 79,0 / 88,8 ms (66,7 / 73,0) | 18,5 / 19,6 ms | 30,2 / 31,2 ms |

- **O `PORT_GUARD` tira 80 % das esperas** e 4 ms dos refreshes, sem mudar o fps: com a placa 87–90 % ocupada, ela
  também é muro agora. Entra no perfil low (D-066), porque libera CPU (as threads do título esperam ~65 ms a menos por
  quadro, somadas) e encurta a thread, que precisa cair de qualquer jeito.
- **Descanso de 10 ms** das guardas depois de uma falta: −15 % de esperas, fps um pouco abaixo. Fica nos 3 ms.

**A linha do tempo** (`tl20-k`, `VICTORY_TIMELINE`, 6 quadros aos 420 s; o amostrador dela ocupa um núcleo e o quadro
vai a ~98 ms):
- A thread de envio, por quadro: 32 ms esperando (9,4 sem trabalho, **8,2 pelos registros dos heaps**, 5,6 dentro do
  refresh de uma cópia, que é o lock das guardas, 5,1 pelas threads `wide`, 2,5 na pergunta adiantada), 16 ms fazendo a
  sua parte dos refreshes, 15 ms nos passos das listas fora dos refreshes, 9,2 no `GetWriteWatch`, ~17 nas cópias na placa.
- Os refreshes somam ~58 ms de CPU por quadro em 4 threads (a de envio e as 3 `wide`).
- A cadeia que leva ao Present passa sobretudo pelas threads do próprio título (~51 ms por quadro) e por threads acordadas
  esperando núcleo (11 ms): **a CPU está cheia** (item 10). As faltas de página tratadas por nós custam 84 ms por quadro
  somando as threads, metade disso esperando o lock das guardas.
- A placa fica parada 17,5 ms por quadro esperando a thread de envio em trechos sem marcação própria.
- As threads que gravam as listas do título usam 2,37 núcleos (`prof-guard-k`): 68 % dentro do `bind_as`, 52 % no
  `execute_indirect`, 28 % no `end_mesh_run`.
- Os registros dos heaps: ~17 mil por quadro feitos de novo (8,5 mil vistas de texturas, 6,6 mil vazias, ~2 mil que
  esperaram), 21,8 ms de CPU fazendo; ~16 mil gêmeos crus de vistas de buffer.

**Item 6, os registros de mesh que rodavam vazios** (`VICTORY_MESH_BIG`, novo, ligado por padrão; alternado de dia, já com
o `PORT_GUARD` no perfil):

| Rodada | O que | fps | placa ocupada | registros vazios por quadro | programas marcados | chamadas sozinhas por quadro |
|---|---|---|---|---|---|---|
| `big1-k` / `k2` | o programa que não coube roda sozinho daí em diante | 12,50 / 12,37 | 93,6 / 91,4 % | **0,00 / 0,00** | 14 / 13 | 150 / 115 |
| `big0-k` / `k2` | como antes | 12,44 / 12,48 | 89,6 / 87,5 % | 1,17 / 1,07 | — | 0 / 0 |

- **Nenhum registro roda vazio mais:** o objeto que faltava a cada quadro volta. Só a primeira chamada de cada programa
  ainda se perde (13–14 programas numa partida, nos primeiros minutos).
- O custo: 115–150 chamadas por quadro rodam sozinhas (145 rodadas seguradas por quadro em vez de 106) e a placa fica
  ~4 pontos mais ocupada; o fps fica igual dentro do ruído (12,44 contra 12,46).

## 2026-12-20, tarde: a fila de texturas percorrida em pedaços e onde a placa espera a thread de envio

**A trava da fila de texturas escolhidas por índice** (`HostHeap::textures`; a linha do tempo `tl20-k` a deu como a mais
disputada: 165 ms por quadro de espera somando as threads). Uma vez por quadro a passada de texturas percorria a fila
inteira (~30 mil entradas) duas vezes com a trava presa (`all_due` e `census`), e cada vista de textura nova dos
registros dos heaps esperava para se anotar. Agora a passada percorre a fila uma vez, de 1 024 em 1 024 entradas
(`VICTORY_TEXTURE_SCAN`, `0` = de uma vez, como antes), soltando a trava entre os pedaços (commit `e24ab14e6`, teste
`the_texture_queue_scanned_in_pieces_is_the_same`).

Alternado de dia (lote das 11:52), escala 0,5, com o `PORT_GUARD` do perfil low:

| Partida | `TEXTURE_SCAN` | fps | refreshes (ms) | placa ocupada | esperas das guardas (ms) | draws |
|---|---|---|---|---|---|---|
| `scan1-k` / `k2` | 1 024 (novo) | 12,50 / 12,38 | 16,95 / 14,05 | 90,5 / 89,4 % | 22,4 / 16,8 | 1 146 / 1 143 |
| `scan0-k` / `k2` | 0 (antes) | 12,39 / 12,40 | 14,06 / 14,97 | 90,4 / 89,8 % | 16,5 / 16,0 | 1 141 / 1 136 |

- **O fps não muda** (a placa 89–90 % ocupada). Os registros dos heaps nas linhas do console ficam iguais (30–36 ms de CPU
  deles, 1–5 ms esperados).
- **Na linha do tempo (`tlscan-k`, 6 quadros aos 420 s, contra `tl20-k` de manhã, sem o `PORT_GUARD`):** as esperas em
  `queue_texture` caem de 123 para 72 ms por quadro somando as threads, e as de `texture_slot_*` de 33 para 17. A thread
  de envio espera os registros dos heaps 4,0 ms por quadro, contra 8,2; e espera as guardas num refresh de cópia
  0,3 ms, contra 5,6 (o `PORT_GUARD`). A trava ainda soma ~98 ms por quadro de espera (mediana 0,46 ms, p90 3,2 ms, as
  threads do título 23 ms, a do heap-sync 10, as dos registros 24, as das vistas 12): não há mais quem a segure por
  muito tempo, e o que sobra parece a CPU cheia (quem segura a trava perde o núcleo).
- **O write watch da thread de envio** custa 6,5 ms por quadro em `GetWriteWatch` (~100 perguntas por quadro, regiões de
  14 a 47 MB), quase tudo em "asking: ahead", mais 4 ms de espera ali. Perguntar em várias threads foi medido em 25/11
  (`ASK_SPREAD`: o kernel não responde em paralelo) e sem o reset em 19/12 (`ASK_NORESET`: fica mais caro). Fica.

**Onde a placa espera a thread de envio** (a linha "of that, while the card had nothing of ours queued", média da metade
final das quatro partidas): os passos das listas (os refreshes) 3,8–4,2 ms por quadro, as cópias na memória da placa
1,4–2,0, os registros dos heaps 1,0–1,1, o write watch 0,4–0,5, os bytes do título sob os voos 0,1–0,4, a espera pelos
registros no fim 0,2–0,4: **~8 ms por quadro, ~10 % do quadro**. O resto é trabalho da placa (~72 ms de dia a 12,4 fps).
Para 20 fps (50 ms) a placa tem de cair ~30 %; a thread de envio sozinha devolve no máximo esses ~10 %.

## 2026-12-20, fim da tarde: o teto de novo, a escala 0,4, o item 8 e a segunda rodada do diagnóstico

| Partida | O quê | fps | placa ocupada | draws |
|---|---|---|---|---|
| `ceil20-k` | escala 0,33, tudo no mínimo, os dois passes mais pesados fora | 14,86 | 78,7 % | 1 092 |
| `rs40-k` / `k2` | escala 0,4 | 14,14 / 14,19 | 89,0 / 89,4 % | 1 130 / 1 133 |
| `rs50-k` | escala 0,5 | 13,38 | 87,6 % | 1 147 |
| `flip1-k` / `k2` | `VICTORY_MESH_FLIP=1` (item 8) | 13,89 / 13,86 | 91,6 / 91,5 % | 1 158 / 1 134 |
| `flip0-k` / `k2` | sem ele | 13,59 / 13,43 | 93,1 / 90,1 % | 1 107 / 1 157 |
| `segflip1-k` / `segflip0-k` | com / sem, com os stamps (`VICTORY_RT_STAMPS=3`) | 12,03 / 13,05 | 94,4 / 93,7 % | 1 142 / 1 148 |

- **O teto da CPU subiu** de 14,42 (19/12, madrugada) para 14,86 fps de dia. Mas a placa ainda trabalha ~53 ms por quadro
  na escala 0,33 com tudo no mínimo: boa parte do trabalho dela não depende da resolução.
- **A escala 0,4 dá ~+6 %** sobre a 0,5 (14,1–14,2 contra 13,4), perto do teto da CPU.
- **O item 8 ficou inconclusivo:** alternado ABBA +2,7 % de fps, mas o par com stamps deu o contrário, e os trechos do
  jogo na placa somam o mesmo (54,2 contra 54,3 ms). Fica desligado (commit local `ff931f3ca`, não enviado). As partidas
  `flip*-k` duraram 25 minutos (o `-Minutes` do lote é por partida); a janela de medida é a mesma.
- **A segunda rodada do diagnóstico** (VISAO-GERAL): os programas de mesh sozinhos somam 4,0 ms de placa por quadro em
  77 chamadas (`5bd95fde` 1,75, `a6a6702e` 1,52, `9bfc2a16` 0,41, `f9fd1dbc` 0,32; nenhum em `seg-first-k` de 18/12); as
  rodadas seguradas 6,56 ms em 138. O `VirtualProtect` dos guardas 22,7 ms por quadro somando as threads (299 blocos). A
  gravação das listas 266–280 ms de CPU por quadro em 39 mil chamadas. O fechamento das listas espera a passada do heap
  6,6 ms por quadro. A thread de envio espera a placa 8,7 ms por quadro para ler memória do título (settles "title memory
  read"). O write watch: 221 perguntas sobre 1 498 MB por quadro, 1 828 páginas de 4 KiB escritas, 7,4 ms. Refreshes:
  8 616 por quadro, 7 628 que se sabe não copiar nada, 15,8 ms. A placa: 6 209 MB em uso de 7 368, 30 285 texturas feitas
  pequenas por falta de espaço desde o começo, 11 410 esperando crescer. Memória nova esperada: 70 400 vezes em 12 minutos,
  11,9 s, a maior 43,5 ms.

## 2026-12-20, noite: os programas de mesh grandes de volta nas rodadas seguradas (item 1 da segunda lista)

| Partida | O quê | fps | placa ocupada | draws |
|---|---|---|---|---|
| `bigs1-k` / `k2` | fatia maior para os programas grandes (padrão, 32 MiB) | 12,81 / 13,89 | 92,1 / 90,0 % | 1 121 / 1 145 |
| `bigs0-k` / `k2` | `VICTORY_MESH_BIG_SLICE_KB=0` (sozinhas, como antes) | 12,47 / 13,95 | 89,1 / 92,7 % | 1 155 / 1 136 |
| `segbigs1-k` / `segbigs0-k` | com / sem, com os stamps (`VICTORY_RT_STAMPS=3`) | 13,27 / 12,96 | 93,7 / 93,8 % | 1 151 / 1 155 |

- Escala 0,5 em todas. Com a fatia maior: 142–188 rodadas por quadro, 0 chamadas sozinhas, 80–208 chamadas dos programas
  grandes seguradas por quadro. Sem ela: 133 rodadas e 82 chamadas sozinhas por quadro.
- **Trechos da placa (par com stamps): 52,3 ms por quadro contra 54,4.** As rodadas seguradas ficam com 8,94 ms
  (188 por quadro), contra 6,66 ms (146) mais 4,0 ms das chamadas sozinhas (`5bd95fde` 1,73, `a6a6702e` 1,52, ...).
- **Nenhum registro rodou vazio** (0,00 por quadro nas quatro partidas olhadas); nenhuma remoção do dispositivo.
- O fps: médias ABBA 13,35 contra 13,21 e o par 13,27 contra 12,96, ou seja, ~+1–2 %, dentro do ruído do dia, mas a placa
  ganha ~2 ms por quadro.

## 2026-12-20, noite (2): os guardas quentes, a prioridade das threads de lista e as partes da passada do heap (itens 2–4)

Build diag da ponta (`619f53b1e`) + os cronômetros da passada (`HEAP_LOOK`) e `VICTORY_THIN_PRIORITY`. Escala 0,5, KEYS e
SAVES_FROM de sempre, lotes de 6 × 12 min alternados; fps de 360 a 660 s (`ab.py`).

| Rodada | Chave | fps | Placa ocupada | Cópias p/ placa (ms) | Esperas do título nas travas (ms) | Draws |
|---|---|---|---|---|---|---|
| hot1000-k / -k2 | `VICTORY_GUARD_HOT=1000` | 13,99 / 14,04 | 89,4 / 92,3 % | 8,3 / 8,0 | 16,7 / 15,9 | 1139 / 1145 |
| hot250-k / -k2 | `VICTORY_GUARD_HOT=250` | 13,91 / 14,08 | 89,3 / 92,7 % | 8,2 / 8,0 | 15,3 / 15,3 | 1139 / 1166 |
| hot0-k / -k2 | — | 14,01 / 13,90 | 92,8 / 89,3 % | 7,9 / 8,5 | 17,0 / 19,7 | 1133 / 1181 |
| hs200-k / -k2 | `HOT=1000`, folga 200 ms | 12,34 / 12,42 | 84,1 / 86,5 % | 17,8 / 17,5 | 16,9 / 11,9 | 1148 / 1144 |
| tp1-k / -k2 | `VICTORY_THIN_PRIORITY=-1` | 13,65 / 13,95 | 87,8 / 91,4 % | 9,3 / 7,4 | 8,9 / 10,1 | 1146 / 1155 |
| hsb-k / -k2 | — | 14,00 / 13,77 | 92,0 / 89,8 % | 8,0 / 8,7 | 15,1 / 24,4 | 1162 / 1158 |

- Guardas: 274–314 blocos feitos só-leitura por quadro e ~285 faltas abertas sob a trava compartilhada em todas as rodadas
  com `HOT`; "blocks found hot" 6–7 por quadro. Com a folga de 200 ms (mudança local, desfeita) os quentes contam como
  escritos a cada pergunta e as cópias para a placa dobram.
- Passada nas vistas do heap, por passada (1 por quadro): 2,1–2,9 ms listando os slots, **15,6–18,0 ms olhando nas 4
  threads**, 2,9–3,9 ms guardando as faixas; ~35 mil slots, ~17 mil escritos desde a passada anterior; o Close das listas
  espera 2,2–8,9 ms por quadro. O olhar em paralelo é o grosso (~2 µs de CPU por slot).
- Rodadas: hot1000-k=20261220-172126, hot0-k=173355, hot250-k=174625, hot250-k2=175853, hot0-k2=181121,
  hot1000-k2=182350, hs200-k=184115, hsb-k=185344, tp1-k=190612, tp1-k2=191841, hsb-k2=193110, hs200-k2=194338.

## 2026-12-20, noite (3): o exe do release v0.2.0

O `victory.exe` do zip `VIN_DE_10-v0.2.0-win64.zip` (compilado da árvore pública `690f7ec`, caminhos trocados), rodado
de dentro da pasta extraída com o Agility 1.618.5, perfil low novo (escala 0,4 aplicada pelo perfil, D-071), KEYS e
SAVES_FROM de sempre: `rel020-k` (20261220-203621) **14,20 fps**, a placa 86,2 % ocupada, 1128 draws por quadro, sem erro.

## 2026-12-21/22: duas ondas do console numa do host, a thread que envia, os planos por lista e as constantes lidas no lugar

Tudo na cena de sempre (KEYS e SAVES_FROM iguais), escala 0,4, base `fx1-k` (20261221-205514): **13,99 fps**, a thread de
envio trabalha 64,7 ms por quadro, a placa parada 10,8 ms. As rodadas `ab-*` alternam as chaves de 8 em 8 s na mesma partida
(`VICTORY_AB`), a partir de 170 s; o número é a diferença do quadro com a chave ligada (ms; entre parênteses o erro).

| Rodada | Chave | Média | Mediana |
|---|---|---|---|
| `ab-send-k` 20261221-224037 | `VICTORY_SEND_ASIDE` | −2,89 (±2,67) | **−1,66 (±0,83)** |
| `ab-send-k` | `VICTORY_WAVE_PAIRS` | −2,44 (±2,87) | **−1,26 (±1,06)** |
| `ab-srt-k` 20261221-225305 | `VICTORY_SEND_ASIDE` | −1,79 (±1,13) | **−2,13 (±0,57)** |
| `ab-srt-k` | `VICTORY_PORT_RT` | +0,04 (±1,40) | +0,28 (±0,59) |
| `ab-lhw-k` 20261221-221539 | `VICTORY_LANE_CORE` | +1,79 (±1,14) | +1,98 (±0,36), perde |
| `ab-lhw-k` | `VICTORY_HELPERS_ABOVE` | −0,19 (±1,19) | −0,37 (±0,43) |
| `ab-ugj-k` 20261221-222808 | `VICTORY_JOIN_BARRIERS` | −1,85 (±1,30) | −1,16 (±0,88) |
| `ab-ahead2-k` 20261221-231727 | `VICTORY_PRESENT_ASIDE` | −3,16 (±1,82) | **−0,89 (±0,58)** |
| `ab-ahead2-k` | `VICTORY_PREPARE_AHEAD`, esperando a outra thread | +3,59 (±1,08) | +3,07 (±0,39), perde |
| `ab-ahead3-k` 20261221-233145 | `VICTORY_PREPARE_AHEAD`, sem esperar | −1,19 (±2,02) | +0,20 (±0,73) |
| `ab-ahead3-k` | `VICTORY_UP_QUEUE`, com o envio à parte | −4,69 (±3,20) | **−1,98 (±1,06)** |

- **Duas ondas de 32 numa de 64** (`VICTORY_WAVE_PAIRS=1`): os trechos do jogo na placa caem de 49,6 para 44,6 ms por
  quadro; a sombra das lâmpadas (`22f49712`) de 5,82 para 3,00 ms.
- **A thread adiantada travou** na primeira rodada (`ab-ahead-k`): ela esperava as threads `wide`, pegou delas um serviço
  da thread de envio sobre a cópia cujo lock ela mesma segurava. Ela agora copia sozinha (`shadow.rs`, `is_ahead_here`).
- **Por que adiantar não aparecia no quadro:** com a thread de envio mais à frente, ela passa a esperar os voos por "o
  que uma cópia no lugar escreve": 0,4–0,6 vezes por quadro, 5–12 ms. É um constant buffer (0x230 ou 0xd0 bytes) lido na
  CPU atrás de uma cópia no lugar da **mesma lista**, cuja origem os voos escrevem.
- **As constantes lidas no lugar** (`VICTORY_PORT_CBV=1` + `VICTORY_PORT_CBV_COPIES=1`, o PR avatarmanz#363 de Robin
  Snyders, aqui só com cópias que já existem na memória da placa): ~10 150 constant buffers de tabela por quadro (3,5 MB)
  deixam de ser copiados no envio, ~910 continuam (sem cópia). Em `ab-cbv-k` (20261222-000435, depois dos 480 s, 14 pares):
  **a thread de envio trabalha 16,7 ms (±0,9) a menos por quadro**, espera a placa 6,8 ms a menos, os passos das listas
  −7,6 ms; o quadro só −1,3 ms (±1,1): outra coisa segura agora (a tradução das listas: ~350 ms de CPU por quadro em 6
  threads, a CPU inteira ~600–700 ms por quadro).
- A troca refaz a tradução de todos os shaders: duas partidas com pipelines sendo feitos (3 fps até ~470 s da segunda).

**De madrugada (22/12), partidas quentes, fases a partir de ~170 s (65–68 fases):**

| Rodada | Chave | Média | Mediana |
|---|---|---|---|
| `ab-cbv2-k` 20261222-001725 | `VICTORY_PORT_CBV_COPIES` | −0,82 (±0,45) | −0,22 (±0,25) |
| `ab-cbv2-k` | `VICTORY_PREPARE_AHEAD` | +1,21 (±0,48) | +1,04 (±0,30), perde |
| `ab-sfj-k` 20261222-004423 | `VICTORY_SUBMIT_FRAMES` 2 contra 1 | +0,08 (±0,43) | +0,38 (±0,16) |
| `ab-sfj-k` | `VICTORY_GROUP_WAITS` | −0,12 (±0,47) | +0,02 (±0,21) |
| `ab-sfj-k` | `VICTORY_JOIN_BARRIERS` | −0,22 (±0,39) | **−0,26 (±0,18)** |
| `ab-tsc-k` 20261222-011326 | `VICTORY_THIN_PRIORITY=-1` | +3,46 (±0,38) | +2,77 (±0,33), perde |
| `ab-tsc-k` | `VICTORY_STORE_BESIDE` | **−1,58 (±0,56)** | −0,56 (±0,39) |
| `ab-tsc-k` | `VICTORY_COPY_BESIDE` | −0,46 (±0,39) | −0,37 (±0,39) |
| `ab-tup-k` 20261222-012755 | `VICTORY_THIN_PRIORITY=1` | +2,23 (±1,00) | +1,93 (±0,33), perde |
| `ab-tup-k` | `VICTORY_THIN_THREADS` 8 contra 6 | −1,53 (±2,16) | +1,36 (±0,32) |
| `ab-tbrk2-k` 20261222-015602 | `VICTORY_TABLE_BATCH` | **−1,48 (±0,36)** | −1,65 (±0,35) |
| `ab-tbrk2-k` | `VICTORY_READY_KEYS` | **−2,89 (±0,47)** | −2,86 (±0,34) |
| `ab-gprp-k` 20261222-022101 | `VICTORY_GUARD_PATIENT` | +4,56 (±6,22) | +0,94 (±1,48), sem ganho |
| `ab-gprp-k` | `VICTORY_RECORDERS_PRIORITY` | −6,84 (±7,25) | −0,96 (±1,67), sem prova |
| `ab-quiet-k` 20261222-024600 | `VICTORY_QUIET_WAIT` | −0,36 (±0,27) | **−0,31 (±0,20)** |
| `ab-quiet-k` | `VICTORY_RELAY_FIRST` | +0,06 (±0,31) | +0,18 (±0,24) |
| `ab-quiet-k` | `VICTORY_TELL_FIRST` | +0,19 (±0,34) | −0,15 (±0,27) |

- **Tabelas numa chamada só** (`VICTORY_TABLE_BATCH`: os descritores de uma tabela copiados de uma vez, as constantes
  escritas num heap da lista) e **o que os desenhos leem visto de novo só quando a textura mudou** (`VICTORY_READY_KEYS`)
  tiram 19,5 e 33 ms de CPU das threads de lista por quadro. Com as duas: 71,8 → **68,1 ms** (14,7 fps) na mesma partida.
- **As tabelas não se repetem entre quadros** (`VICTORY_TABLES_SEEN=1`): de ~10 500 por quadro só ~25 são iguais no mesmo
  lugar; os endereços do anel de constantes mudam sempre. Guardar tabelas de um quadro para o outro não serve.
- **O quadro da placa**, sem nada que a segure: 17 envios seguidos, ~51–53 ms. Só com menos trabalho dela passa de 19 fps.
- **As threads do título esperam 17,8 ms por quadro pelo lock das guardas** (20 esperas), que fica segurado sozinho só
  ~0,1 ms: quem o quer sozinho espera atrás de quem está num `VirtualProtect` lento, e todos os outros atrás dele.
- **A espera do quadro do título.** Uma thread dele espera a placa uma vez por quadro (20–47 ms) olhando o valor da cerca
  na memória com `MWAITX` e `Sleep(0)`: meio núcleo, ~31 ms de CPU por quadro. `VICTORY_QUIET_WAIT=1` faz esse `Sleep(0)`
  esperar parado: −12 ms de CPU do processo por quadro, −0,3 ms de quadro. O título espera a placa acabar o quadro de dois
  atrás antes de gravar o próximo: com dois quadros a caminho, gravar + traduzir + enviar + desenhar (~105 ms) dá ~52 ms por
  quadro só quando nada atrasa; na prática um quadro sai em ~55 ms e o seguinte em ~80.
- **`PORT_CBV` não custa tempo na placa:** `segcbv-k` (20261222-020832) 55,2 ms em trechos, `segnocbv-k` (20261222-023330)
  56,1 ms; os 44,9 ms de `segfx-k` eram sem as chaves da noite: falta achar qual delas sobe as rodadas de mesh de 8 para
  11–12 ms.
- **As travas das threads de lista:** 66–73 ms de espera por quadro nas 6 (28 delas já acordadas, sem núcleo): a fila de
  texturas do heap 12–26, `texture_at` 8–13, as vagas dinâmicas 3–8, as formas das vistas 2–8, a memória dos fluxos 3–6.

## 2026-12-22 (madrugada): o título avisado um quadro antes (`VICTORY_TELL_AHEAD`), e por que ele caía

**O que segurava o quadro.** Uma thread do título (a que grava o desenho) espera a placa acabar o quadro de dois atrás
**depois** de as gravadoras terminarem; só então solta a thread principal, que troca os heaps do quadro e começa o próximo.
Gravar, traduzir, enviar e desenhar ficavam em fila: 65–68 ms por quadro com a placa parada parte dele. Com
`VICTORY_TELL_AHEAD=1` o título ouve um quadro antes que a placa acabou; o que ele poderia ler ou sobrescrever antes da hora
fica por nossa conta.

- **`tl17-k`** (20261222-030944, 12 min): **16,3–17,4 fps, 58–59 ms por quadro**, contra 15,1–15,3 em `tl16-k` (mesma
  noite, sem a chave). O preço: até um quadro a mais entre o controle e a tela. Quem segura agora é a thread de envio
  (46,5 ms de trabalho e 9,5 de espera dentro de 56), depois a placa (43,7 ms em trechos, `segab-k`).
- **A placa removida** (`tl21-k`): vagas do heap de descritores refeitas enquanto desenhos na placa ainda as liam no lugar.
  Agora são mostradas depois do pouso (`descriptor.rs`, `show_after_landing`).
- **O jogo caía 1 a 5 min depois** (nove partidas), cada vez num lugar: um índice ou um ponteiro com lixo. A causa são os
  bytes da placa: eles pousam na memória do título **depois** de ele ter ouvido que o quadro acabou, e nessa hora ele já
  reaproveitou o pedaço. O que se vê em `tl26-k`: contagens de 2 bytes da placa indo por cima de ponteiros do heap do
  próprio título, 0,1 a 2 vezes por quadro, até 6 KiB num quadro. No console os bytes chegam antes do aviso, e o que o
  título escreve depois fica por cima.
- **A cura** (`ahead/newer.rs`): enquanto houver envio avisado antes e não pousado, onde a memória do título não tem nem o
  que o trabalho da placa começou lendo nem o que ela escreveu, quem vale é o título (blocos de 256 bytes, dentro da
  página). Com ela, `ab-wo2-k` (20261222-044909) foi os 12 min sem cair.
- **Fechar as páginas até o pouso** (`ahead/hold.rs`, `VICTORY_TELL_HOLD=1`, desligado) não curava e custa caro: o título
  fica parado 10–13 ms por quadro e o `GetWriteWatch` sobre as vizinhas passa de 7 para 25–97 ms (`tl23-k`, `ab-wo2-k`:
  7 e 12–13 fps).
- Com a chave ligada e as páginas fechadas (`ab-wo2-k`, 250 s em diante): `VICTORY_WIDE_OWN` +0,6 (±0,5) ms de mediana,
  `VICTORY_PREPARE_AHEAD` +0,8 (±0,6), `VICTORY_LIST_PLAN` +1,9 (±1,4).

**A memória da placa decide o fps de uma partida para a outra** (22/12, 05:40). Com as mesmas chaves, a placa termina com 7,06
a 8,35 GB em uso de um orçamento de 7,37 GB: as partidas de 17 fps (`tl17-k`, `tl26-k`) ficaram em 7,16–7,20 GB; `ab-wo2-k`
(8,33 GB) deu 9–13 fps, `ab-gp3-k` (7,53 GB) 9–15, `tl16-k` (7,67 GB) 15,2. O que muda são as **janelas de memória do título
na placa** (`VICTORY_CARD_WINDOWS_MB=3584`, que só para em 80 % do orçamento, conforme a ordem em que chegam): 1 252 e 1 324 MB
nas rápidas, 1 936 MB na mais lenta. As texturas são as mesmas (1,85–1,96 GB). Também: o ganho do aviso adiantado medido
entre `tl16-k` e `tl17-k` tem uma parte disto.

**O aviso adiantado deixava as texturas nos níveis baixos, e o motivo** (22/12, 05:40–07:45). Com `VICTORY_TELL_AHEAD=1` desde
o começo, a imagem parava com a camisa vermelha, sem a tela de arame na janela e com os papéis da parede lisos
(`cap-new28-k`, `cap-new32-k`). Ligando e desligando as chaves a cada 10 s (`pic-ab1-k`) ela fica igual à antiga, porque
metade do tempo o aviso está desligado; com tudo ligado menos ele, também (`cap-notell-k`). Um descritor que o título regrava
enquanto um draw da placa ainda o lê é mostrado depois; na hora de mostrar, a pergunta era feita de novo, e quem é lido todo
quadro era adiado em toda submissão, para sempre. Mostrado na hora certa (`mirror_when`, `cap-new35-k`), contra a imagem
antiga: contraste da tela de arame 0,0119 (antiga 0,0119; com o defeito 0,016 ou 0,05), gola 0,24–0,49 (antiga ~0,36).

**A segunda queda com o aviso adiantado** (`nodred2-k`, aos 6 min; causa provável, não reproduzida). Uma submissão do quadro do
meio punha os bytes novos do título na cópia em memória do PC antes de os shaders do quadro avisado rodarem; a volta deles
passava por cima. Agora esses trechos são anotados (`Shadow::early`) e devolvidos. Desde então nenhuma queda em
`ab-guard-k` e `cap-new32-k` (12 min cada), mas o contador da devolução ficou em 0 nas duas: o caso não apareceu.

**Comparações dentro da rodada, 22/12** (média / mediana em ms com a chave ligada): `ab-gp3-k` `GUARD_PATIENT` +4,05 / +0,36,
`LISTS_ASIDE` −1,09 / −0,79, `WIDE_THREADS=5` +3,05 / −1,54; `ab-guard-k` `GUARD_OPENED` −0,27 / +0,06, `GUARD_LET` +0,21 / +0,08.
As esperas pela trava dos guardas (48–60 ms por quadro somando as threads) não estão no caminho do quadro.

**Janelas a 1280 MB e o DRED** (22/12). `w1280-k`: 16,6–17,3 fps, placa em 6,92 GB. Sem o DRED (`VICTORY_D3D12_DRED=''`):
`nodred2-k` 17,0–18,2, `mv29-k` 16,9–18,0.

**Onde a thread de envio gasta o quadro** (`tl26-k`, `mv29-k`: 55,8 de 58,9 ms preparando). Por quadro: atualizações na frente dos
passos 17,4 ms, passos das listas 11,5, últimas atualizações 6,7, cópias na memória da placa 6,3, perguntas ao registro de
escritas 6,0, bytes do título sob escritas em voo 4,2. Cada rodada de atualizações dura o que dura a mais longa, quase sempre a
cópia do heap de 174 MB (1,3 ms, 11,3 vezes por quadro).

### 22/12, manhã: o passe que levava 43 ms, e a memória das janelas

| Rodada | O que | Resultado |
|---|---|---|
| `ab-fs-k` (next37) | A/B: `FRONT_ALL` / `FRONT_BESIDE` / `SEND_SPARE_MB` 192 contra 64 | +0,06 (±0,25) / +0,25 (±0,39) / **−0,96 ms (±0,33)**; 17,4–18,5 fps, placa em 6,5 GB com `CARD_WINDOWS_MB=896` |
| `segw-k` | `CARD_WINDOWS_MB=1536` | placa em 7,5 GB, acima do orçamento: 11–16 fps |
| `seg38-k`, `seggr-k`, `trail42-k` | stamps por trecho | `5ed77e9e` (sondas de luz, normal 0,1 ms) com 20 ms por quadro em média: eventos de 43 ms, sempre iguais, sem relação com o número de grupos (20 a 2 000) |
| `argw2-k` | `VICTORY_WATCH_INDIRECT` + `_VIEW=640+1416` | os grupos e a constante estavam certos na memória: o errado era o descritor por onde o shader a lê |
| `trail43-k` (next43) | tabelas de até 1 024 descritores feitas de novo (D-075) | `5ed77e9e` em 0,1 ms o tempo todo, 16,5–17,4 fps **com** os stamps ligados; tabelas refeitas 690 → 2 000 por quadro |

A placa por quadro nessa cena, sem o passe errado: 43,6 ms em trechos do título (grupos de mesh 9,5; `34fb51b8` 2,95; `22f49712`
2,76; `643101624`/`f758c2f8` 1,84), 2,9 em folgas dentro das listas, 2,6 em listas nossas, ~6 em barreiras entre elas.

### 22/12, de manhã à tarde: 19 fps, e a queda do aviso adiantado vista no ato

| Rodada | O que | Resultado |
|---|---|---|
| `ab-jq-k` | A/B: `JOIN_QUEUES`; `WRITTEN_ONLY` com `FRONT_ALL` | −2,38 ms (±0,38); −2,31 ms (±0,44) |
| `ab-us-k` (52 fases) | A/B: `UNDER_ASIDE`; `LATE_WAIT_LISTS=512`; `SWEEP_EVERY=6000` | −0,59 (±0,59); −0,74 (±0,71); −0,33 (±0,63) |
| `stab47-a` (next47, LTO) | todas ligadas, `LATE_KEEP=1`, com o trail | 40 min sem queda, 52,0 ms = 19,2 fps em média |
| `seg47-k` | stamps por trecho | 44,3 ms em trechos do título; `RaytracingResolve` em trechos de 1,77 e 1,14 ms |
| `ab-rr-k` | A/B: sem os 378 programas `CS_RaytracingResolve_*`, com capturas | −0,58 ms (±0,68); medidas de imagem iguais (543 e 531 quadros) |
| `rr47-k` (next47) | sem eles a rodada toda, 10 min | 50,4 ms = 19,8 fps (330–600 s; `stab47-a` no mesmo trecho: 51,8 ms, com o trail e 6 % mais draws) |

**A queda, com o que a placa entrega atrasado de propósito (`VICTORY_LAND_SLOW`), que alarga o intervalo entre o aviso e o pouso:**

| Rodada | `LATE_KEEP` | Atraso | Resultado |
|---|---|---|---|
| `slow48-n1` (next48) | não | 15 ms | **caiu** aos 1233 s em `+0x4e9b4b2`; 45 ms antes, bytes da placa postos na memória por quadro em uso |
| `slow60-n1` (next48) | não | 60 ms | **caiu** aos 548 s em `+0x4e9b54a`; o valor em que tropeçou fora posto pelo nosso pouso 295 ms antes |
| `slow60-n2` (next49) | não | 60 ms | não caiu em ~21 min (cortada por mim) |
| `slow60-k1` (next49) | sim | 60 ms | não serve: aos 276 s a memória compartilhada passou do teto (7,65 de 7,46 GB) e uma lista não fechou; um build meu corria ao lado |
| `slow60-k2` (next52, `play.ps1` da tarde) | sim, 1ª versão | 60 ms | **caiu** aos 678 s em `+0x4e9b54a`: a tabela da placa sobre a nota em `…ffe8`, posta 333 ms antes |
| `slow60-n3` (next52) | não | 60 ms | cortada por mim aos 378 s |
| `slow60-p1` (next53) | bloco inteiro, também após preparar | 60 ms | cortada aos ~9 min: 140–240 páginas da placa fora por quadro, os zeros dela trocados pelos valores velhos do título |
| `slow60-q1` (next54) | entre trechos + nota se escrita desde o aviso | 60 ms | **caiu** aos 645 s em `+0x4e9b4b2`: 12 bytes da placa sobre a nota, posta 132 ms antes |
| `slow60-r1` (next55) | nota sempre, reconhecida com folga demais | 60 ms | cortada aos ~8 min: 3 154 "notas" que eram um buffer da placa (`0 0 0 7fff 7fff 7fff`) |
| `slow60-s1` (next56) | só a nota, sempre | 60 ms | **40 min sem queda**; aos ~23 min a placa ia pôr a tabela sobre uma nota, que ficou |
| `slow60-t1` (next57, LTO) | a nota e, contado, o que entra antes dela | 60 ms | cortada aos ~10 min: 49 páginas vivas do heap receberam bytes da placa sem tocar na nota; 5 de 40 sem aviso adiantado |
| `slow60-u1` (next58, LTO) | **a versão final:** a página inteira | 60 ms | **40 min sem queda**: 2 notas e mais 180 páginas do heap guardadas; 8 dos 42 casos registrados sem aviso adiantado |

**O exe final, com o `play.ps1` como vai sair:**

| Rodada | O que | Resultado |
|---|---|---|
| `fin51-k` (next51, LTO) | tudo ligado pelo `play.ps1`, sem estresse | **caiu** aos ~955 s dentro do driver da AMD: um registro de sampler num heap de views (D-080), não o aviso adiantado |
| `cap52-k` (next52) | o mesmo, com capturas no mundo | imagem limpa (as mesmas medidas de antes) |
| `fin52-k`, `fin52-d60` (next52, LTO) | com o conserto do D-080 | `fin52-d60`: **40 min sem queda**; o aviso de registro trocado não apareceu |

**Por segundo, a mediana foi de 19,8 fps de manhã (`stab47-a`, `rr47-k`) para 18,9–19,0 à tarde, com o exe novo e com o antigo**
(`fin52-d60`, `rep47-k`), então não é o código. À tarde, com o PC sozinho, a placa parava ~0,5 s a cada 6 s e ~2,5 s a cada 42 s (o consumo dela cai
junto, com o clock cheio e 62 °C; o `Present` passa de 8 para 62 ms). O monitor não respondia ao DDC: a suspeita, não
provada, é a saída de vídeo com o monitor desligado. As médias dessas rodadas (~15,8–17,8 fps) não valem como medida.
O medidor de memória com a varredura funda a cada 10 s (`VICTORY_MEMWATCH_DEEP`, o padrão) tira ~1 s de quadros a cada 10 s:
nas rodadas medidas, usar 60.

## 2026-12-22, noite: a memória em movimento, as pausas de fora e 20 fps parado

| Rodada | O que | Resultado |
|---|---|---|
| `mov58-k` (next58) | movimento da câmera e do personagem a partir de 300 s | caiu aos ~500 s por falta de memória compartilhada (7 597 de 7 463 MB) |
| banco `lists_and_their_allocators` | alocadores de comando na RX 580 | 1,00 MB de memória compartilhada e 1,1 ms cada, com qualquer conteúdo; 16 listas por alocador: 0,06 MB por lista |
| `mov59-k` (next59) | `VICTORY_SHARED_ALLOCATORS=16`, movimento | sem queda (~1 090 s, cortada por mim); compartilhada 5 982 → 4 671 MB; 19,1 parado, 15,9–18,0 andando, 13,4–14,5 na região nova |
| `ab-slices-k` (next60) | A/B `VICTORY_MESH_OWN_SLICES`, movimento | rodadas de mesh 274 → 184 por quadro; −1,30 ms (±0,53) entre fases vizinhas |
| `win1m-k` (next60) | janelas em grade de 1 MB e só da ponta | −0,5 GB; caiu aos 265 s; descartada |
| `mov61-k` (next61) | as duas primeiras no perfil, listas ociosas não soltas | 19,0 parado, 16,6 andando; varredura de listas 20–98 ms → 0; sem queda até ~1 030 s (cortada) |
| `ab63-k` | A/B `VICTORY_LAST_NOTES`, `VICTORY_HELPERS_ABOVE` | −0,48 (±0,23), **−0,83 ms (±0,23)** |
| `ab64-k` | A/B `LAST_NOTES`, `REFRESH_SORTED`, `LANE_PRIORITY` 15 | medianas −0,16 / −0,21 / **+2,85** (±0,42) |
| `ab65-k` | A/B `VICTORY_PLAN_UNION`, `VICTORY_TEXTURES_KEPT` | médias −0,36 / **−1,09 ms** (±0,26); **20,06 fps de média parado** |
| `ab66-k` | A/B `VICTORY_SPLIT_SEND` | +0,99 ms (±0,48), perde |
| **`mov67-k`** (next67, LTO, `play.ps1` como sai) | **40 min com movimento desde os 300 s** | **sem queda**; 19,7 fps parado (180–300 s; 20,4 pela média por segundo); 18,9 e 18,3 andando (480–720 s; de 300 a 480 s mediana 17,7, com paradas de 1–2 s); 6,4 na troca de região (720–840 s); 15,0–16,3 depois (~1 600 desenhos); compartilhada até 6,55 de 7,46 GB |

**As pausas de ~0,6 s a cada 6 s são de fora do jogo.** Existem em todas as rodadas de 14:17 a 19:28 e de 21:27 a ~22:15 e em
nenhuma entre 20:05 e 21:20 nem depois das 22:16, com exes diferentes dos dois lados; enquanto duram, o próprio compositor do
Windows para 570–600 ms (`DwmFlush`). A linha do A/B agora traz, por fase, o tempo da thread de envio, das atualizações de
cópias e da placa sem trabalho.

## 2026-12-23, madrugada: a placa deixou de ser o limite, e o que segura as threads que traduzem listas

Parado na cela, perfil low. A/B: ms por quadro com a chave ligada, de fases de 8 s dentro da mesma rodada.

| Rodada | O que | Resultado |
|---|---|---|
| `out720-k` | saída 1280x720, escala 0,6 (os mesmos 768x432 por dentro) | 49,9 ms; `mov67-k`, o perfil como está: 50,7 |
| `tiny-k` | saída 720p, escala 0,33 (422x237) | 51,4 ms, a placa ~5 ms por quadro sem trabalho |
| `tear-k` | tearing e 3 buffers | 51,4 ms: não é o vsync |
| `prof67-k` | perfil e linha do tempo | 9,7 dos 12 processadores lógicos em uso: título 4,5, tradução das listas 2,8 |
| `ab68-k` (55 fases) | sem a passada nas vistas do heap em 3 de 4 quadros; sem a das texturas | medianas −3,44 (±0,25) e −0,35 (±0,25): o teto do que se ganha ali |
| `ab69-k`, `ab70-k`, `ab70b-k` | `HEAP_PASS_WIDE`, `HELPERS_ABOVE=2`, `RECORDERS_PRIORITY`, `SUBMIT_FRAMES=2` | nada fora do erro |
| `ab70-k`, `ab72-k`, `ab73-k` | `VICTORY_HEAP_ROUND=64` | −0,97 (±0,28), −3,22 (±0,65), **−0,99 (±0,21)** |
| `born74-k` | objetos do host feitos por quadro (linha nova, builds de diagnóstico) | nas threads das listas: 3,0 buffers de 49 KB em 19–22 ms, 2,0 de leitura em 7–10 ms |
| `ab75-k` (57 fases) | `VICTORY_KEEP_COPY_BUFFERS` | mediana **−1,58 (±0,21)**, média **−0,79 (±0,18)** |
| `prof76-k` | o mesmo perfil, com as duas | as threads das listas dentro de chamadas do sistema: 194 → 47 amostras |
| `ab76-k` (93 fases) | `VICTORY_SCRATCH_LEAST_MB=32` | mediana −0,29 (±0,17), média −0,07 (±0,16): fica desligada |
| **`mov77-k`** (next77, LTO, `play.ps1` como fica) | 15,5 min, movimento desde os 300 s, cortada por mim | sem queda; **20,63 fps parado** (180–300 s; `mov67-k`: 19,74); medianas andando 19,0 (300–480 s) e 20,9 (480–720 s), contra 17,7 e ~18,6; na troca de região 3–13 fps e uma lista que não fechou (S30) |
| `ab78-k` (33 fases) | os olhares da passada do heap começando com o quadro | mediana +0,13 (±0,47), média +0,12 (±0,38): nada, código retirado; acabou em queda aos 7 min (`+0xa1fa8e`, S31) |
| `trail79-k` | 40 min parado com `VICTORY_TRAIL` (D-084) | sem queda |
| `ab79-k` (73 fases) | `LIST_VIEWS_KEPT`, `MAPPED_AT_ONCE`, `MOVED_BEHIND` | medianas +0,59, −0,26, +0,20 (±0,33) |
| `ab82-k` (69 fases) | `HEAP_OPEN`, `RECORDS_COME`, `MAPPED_AT_ONCE` | medianas **+4,42**, +0,03, −0,16 (±0,25); vistas nulas por quadro: de ~750 para 0,0 (D-085) |
| `cap83-k`, `cap83b-k` | a mesma cena com e sem a D-085 | imagem inteira nas duas; paredes ~2 níveis de 255 diferentes (0,3 entre quadros da mesma rodada) |
| `mov83-k` (LTO, D-085) | 15,5 min com movimento | sem queda; medianas andando 18,3 e 19,8 fps (parado: medida estragada por uma compilação) |
| `ab84-k` (102 fases) | `NAMED_SLOTS`, `MOVED_BEHIND` | medianas **−0,44** e −0,18 (±0,16), médias −0,31 e −0,22 (±0,17); base 47,7 ms (21,0 fps), placa parada 1,6 ms por quadro |
| `mov85-k` (LTO, D-085 e D-086) | 15,5 min com movimento | sem queda, nenhuma lista sem fechar; 20,5 fps parado; medianas andando 18,0 e 18,4 fps (ver `abmov85-k`) |
| `seg85-k` | stamps por trecho (`VICTORY_RT_STAMPS=3`) | **39,4 ms** em trechos do título (`seg47-k`, 22/12 de manhã: 44,3); rodadas de mesh 7,0 ms em 126 (antes 9,75 em 255); `34fb51b8` 2,95 e `22f49712` 2,76, iguais. Até os ~48 ms do quadro faltam ~7 ms, que são quase todos trabalho nosso (comparações de cópias, barreiras do início das listas) |
| `abmov85-k` (63 fases, com movimento) | `NAMED_SLOTS`, `MOVED_BEHIND` | medianas −0,27 e +0,04 (±0,7): andando também não custam |

## 2026-12-23, manhã: os três defeitos de imagem que o usuário viu (S35 a S37)

Todos os quadros gravados em 640x360 (`VICTORY_POP_ALL`), e contados os que diferem do anterior e do seguinte em 12 blocos de 16x16
ou mais. Cela, 200–276 s, uma rodada de cada:

| Rodada | O que muda | Quadros com piscada |
|---|---|---|
| `story85-k` | build de D-086 | 42 em 872 (4,8 %) |
| `abslice85-k` / `abnamed85-k` | fatias próprias / slots lidos, ligados e desligados | 1,9 % / 2,9 % |
| `flash67-k` | o exe da v0.3.0 | 2,3 % |
| `ops86-k` | com a D-087 | 1,6 % |
| `flmesh-k` | `MESH_RUN=0` | 2,7 % |
| `flback-k` | `WC_NO_BACK=0` | 4,9 % |
| `fltell-k` | sem o aviso adiantado (`TELL_AHEAD=0`, `TELL_FIRST=0`) | 4 em 752 (0,5 %), nenhum de polígono de lixo |
| `fllb-k` | com a D-087 e a D-088 | 4 em 875 (0,5 %), um de polígono de lixo |
| `fllb2-k` | a mesma, repetida (metade dos quadros gravada) | 1 em 431 (0,2 %), do rosto |

Custo, em 40 min andando com fases de 8 s (`abflb-k`, 266 fases, build rápida): D-088 mediana −0,01 ms, média +0,19 (±0,32); D-087
mediana +0,17 (±0,23), média −0,01. Sem queda; fps por quinto da rodada 19,4 / 16,4 / 15,8 / 16,5 / 16,9 (o primeiro é parado).

Por quadro, na `fllb-k`, 6 a 8 pedaços da placa chegam tarde à memória de quadro, e 0,5 a 1,5 caem em blocos que o título já gravou.

## 2026-12-23, tarde: o buraco no rosto, e o aviso adiantado como causa do que sobrou

Cela, 200–278 s, todos os quadros gravados. "Buraco": falta a pele do rosto por um quadro. "Polígono": forma com textura ou cor de outro
objeto por um quadro. Os números somam as rodadas de cada linha.

| Rodadas | O que muda | Quadros | Buracos | Polígonos |
|---|---|---|---|---|
| base (D-087 e D-088) | nada | ~12.850 | 28 | 7 |
| `lk1` a `lk7` | `LEFT_KEPT=1` | 5.595 | 1 | 6 |
| `gp1-4`, `lw1`, `uc1-2`, `ex1-4`, `wh1` | `GUARD_PARTS=1` | ~8.900 | 5 a 7 | não contados |
| `rc1-3`, `la1-3`, `sm1` | **`COPY_RECORDS=1`** | ~4.970 | **nenhum certo** | 8 a 9 |
| `ta1`, `fltell` | sem o aviso adiantado (`TELL_AHEAD=0`) | ~1.100 | 0 | 0 |
| `mk2`, `mk3` (196–345 s) | `COPY_RECORDS=1`, `LATE_MARKS=1` | 2.610 | 0 | 2 |
| `lv1` (196–292 s) | as duas e `RECORDS_LIVE=4` | 900 | 0 | 0 |

**O aviso esticado de propósito** (`VICTORY_LAND_SLOW=40`: o quadro avisado antes pousa 40 ms depois do que poderia). `sla1-k`, 585 quadros
de 196 a 292 s: 2 polígonos (um preto na frente da porta, um verde) e 3 quadros com as lâmpadas do teto apagadas. É cerca de 1 defeito a cada
120 quadros, contra 1 a cada ~900 sem esticar: o que sobra vem do tempo entre o aviso e o fim real do quadro.

**O que falha é o material.** Vistos de perto, os quadros com defeito trazem objetos com os dados de outro: o vidro das lâmpadas fica escuro, a
placa de luz da parede fica amarela, a porta muda de cor. Contados pelo programa que olha esses dois lugares em todos os quadros (cela, 207 a
292 s, `VICTORY_LAND_SLOW=40`, todas com `COPY_RECORDS` e `LATE_MARKS`):

| Rodadas | O que muda | Quadros | Com o defeito | Polígonos |
|---|---|---|---|---|
| `sla1`, `sla2` | nada | 1.085 | 20 | 3 |
| `slb1` | `SLOTS_LATER`, só as escritas por chamada | 419 | 3 | 0 |
| `slc1` | `SLOTS_LATER`, também os registros crus | 650 | 11 | 0 |
| `hold1` | `TELL_HOLD` | 664 | 3 | 0 |
| `hold2` | `TELL_HOLD` e `SLOTS_LATER` | 557 | 0 | 0 |
| `mk1`, `mk2` | sem `LAND_SLOW` | 1.520 | 0 | não contados |

Adiar os slots não cura o material (17 por mil, como sem isso). Segurar o jogo cura quase tudo, mas custa 10 a 13 ms.

## 2026-12-24, madrugada: o que as malhas pedem à placa (cela, `grp2-k` e `drw1-k`, para os 30 fps)

- **Chamadas de malha que não desenham nada:** 2.104 de 5.846 por quadro (36 %; 45 % das indiretas) recebem 0 grupos da triagem do
  jogo, e pagam o preparo inteiro na CPU e na placa. 243 rodadas por quadro, mediana de 11 chamadas; o alvo com mais chamadas tem
  2.827, 1.205 delas vazias, em 80 rodadas: pelo número de rodadas é o mapa de sombra do sol (1280x5120, quatro cascatas).
- **Dá para prever?** Quem não desenhou nada nos últimos 8 quadros: 733 chamadas por quadro, com 8,4 erradas (1 %); nos últimos 4: 815,
  com 17,8 erradas. Pular as previstas atrasaria um quadro o que aparece: é troca de imagem, só com o aval do usuário, e só faria
  sentido nas sombras.
- **Triângulos:** 7,04 milhões mandados por quadro nas malhas, 2,90 milhões sobram depois do corte. Cada grupo manda sempre 128, com os
  que não usa zerados. Juntar só os usados é possível onde a ordem não importa (alvos só de profundidade); falta saber o peso disso.
- **Quanto custam as fases das rodadas de malha** (`seg140-k`, cela, next140, `VICTORY_RT_STAMPS=3`, 1.955 relatórios a partir das 05:45
  UTC, `segph.py`). A lista de trechos soma 39,3 ms em 814 trechos, com o custo das próprias marcas:

| Trechos | ms por quadro | Quantos |
|---|---|---|
| os programas de malha traduzidos, sozinhos | **6,61** | 135 |
| — alvos de cor | 3,38 | 64 |
| — mapa do sol (1280x5120) | 2,39 | 50 |
| — 768x768 | 0,49 | 6 |
| — 768x432 | 0,23 | 12 |
| — 256x256 | 0,11 | 2 |
| só os desenhos deles | 1,19 | 21 |
| misturados (registros e desenhos) | 6,18 | — |
| tudo o que não é rodada de malha | 21,59 | — |

  São ~1,13 µs por chamada ou ~0,11 µs por grupo (59.800 grupos por quadro em `grp2-k`; os 23.008 anotados antes eram só os das
  chamadas indiretas). Falta saber qual dos dois manda: se for por chamada, as 36 % vazias custam até ~2 ms.
  Juntar os preparos numa passada só já tinha sido medido como inútil (0,09 µs cada, 20/12).

## 2026-12-24, manhã: juntar as chamadas de malha numa execução só não serve na RX 580

`mesh_indirect::price` (sem o jogo, 2.048 chamadas por lista, medianas de 9 listas; rodar com
`cargo test -p victory-gpu --lib --all-features mesh_indirect::price -- --ignored --nocapture`). Em µs por chamada:

| como a chamada chega à placa | cálculo, 1 grupo | cálculo, 4 grupos | desenho, 1 grupo | gravar a lista (cálculo / desenho) |
|---|---|---|---|---|
| uma por uma, a partir de um registro (hoje) | 0,105 | 0,336 | 0,133 | 0,33 / 0,39 |
| idem, dois programas alternados | 0,272 | — | 0,379 | 0,48 / 0,72 |
| todas numa execução, uma constante em cada | 0,100 | — | 0,401 | 0,015 / 0,024 |
| todas numa execução, com tudo o que uma chamada troca (constante, bloco, saídas) | **0,450** | 0,505 | **1,035** | 0,05 / 0,06 |

- **O lote está descartado:** nesta placa, trocar endereços dentro de uma execução custa de 4 a 8 vezes o que custa trocá-los na lista.
  Em ~3.800 chamadas por quadro ele poria ~1,3 ms no cálculo e ~3,4 ms nos desenhos, para tirar ~1,2 ms de CPU.
- **A regra é por grupo, não por chamada:** uma chamada vazia custa ~0,1 µs, e cada grupo a mais ~0,08 µs mesmo com um programa mínimo.
  Os ~0,11 µs por grupo do jogo são, então, quase só o piso de pôr 128 threads para rodar e escrever a saída. As 36 % de chamadas
  vazias custam ~0,15 ms, não ~2. O que resta para as malhas é rodar menos grupos ou fazer cada um escrever menos.
- Trocar de programa custa 0,17 µs no cálculo e 0,25 no desenho. Ordenar por programa vale no máximo ~0,3 ms por quadro.

## 2026-12-24, 11h: os vértices das malhas gravados por atributo (`VICTORY_MESH_BY_ELEMENT`)

O tradutor gravava cada vértice um dword por vez, um vértice depois do outro, com 4 dwords por atributo. Cada thread caía numa linha
de memória diferente. Agora cada atributo fica junto (o de todos os vértices do grupo lado a lado), só com as colunas que tem, numa
gravação só. Os valores são os mesmos.

Bancada (`mesh_indirect::shape`, sem o jogo), µs por grupo, gravar / desenhar:

| ordem | 2 atributos | 8 atributos | 20 atributos |
|---|---|---|---|
| vértice após vértice, dword por dword (antes) | 0,030 / 0,030 | 0,137 / 0,089 | 0,902 / 0,292 |
| atributo após atributo, inteiro (agora) | 0,030 / 0,030 | 0,103 / 0,088 | **0,243 / 0,213** |

No jogo (cela e corredor, 230 a 345 s, mesmo next151, `VICTORY_RT_STAMPS=3`, 109 relatórios cada), ms da placa por quadro:

| trecho | `by0-k` (`=0`) | `by1-k` (ligado) |
|---|---|---|
| malhas nas texturas de cor | 12,08 | 9,31 |
| malhas em mapas de 256x256 | 5,90 | 5,00 |
| mapa do sol (1280x5120) | 4,07 | 3,22 |
| lâmpadas (768x768) | 3,77 | 3,06 |
| **todas as malhas** | **26,43** | **21,53** |
| o resto da placa | 23,33 | 23,30 |

- **−4,9 ms de placa por quadro** (−19 % nas malhas). O quadro inteiro foi de 75,4 para 74,4 ms, mas as duas rodadas gravavam imagens.
- As duas rodaram com a placa já falhando (S43): os tempos valem para comparar, as imagens não. **Falta conferir a imagem com a placa boa**
  e medir o fps sem gravação.
- Os programas mais usados passam de ~480 para ~390 MB gravados por quadro.
- Os 659 programas de malha foram traduzidos com a ordem nova, sem nenhuma falha; os testes do tradutor (337) e da camada gráfica (580) passam.

## 2026-12-24, 14h às 16h: a ordem nova com a placa boa, e o custo dos consertos de imagem

Placa conferida antes e depois (`cardcheck`, 0 erros). Versão `next151`.

- **Imagem da ordem nova igual à da antiga** na cela e no corredor (`by2-k` antiga, `by3-k` nova, 1.654 e 1.480 quadros).
- Malhas na cela (230 a 345 s): 22,57 → **19,23 ms** de placa por quadro (−3,3); o resto 23,16 → 23,27.

Custo de cada conserto, `ab151-k`, 40 min andando pela história, 262 fases de 8 s, quadro mediano de 65,1 ms (erro de ±0,27 ms em cada):

| chave | mediana | média |
|---|---|---|
| `VICTORY_READ_AT_ONCE` | +0,09 | −0,04 |
| `VICTORY_SAME_VIEW` | +0,51 | +0,26 |
| `VICTORY_SLOTS_AT_SUBMIT` | +0,52 | +0,35 |
| `VICTORY_COPY_RECORDS` | +0,71 | +1,01 |
| `VICTORY_REUSED_PAGES` | −0,13 | −0,16 |

Os cinco juntos: perto de 1,7 ms, uns 2,6 % do quadro.

**Fps da ordem nova sem gravar imagem (nova, antiga, antiga, nova: `by7-k` a `by10-k`), mediana do quadro em ms:**

| trecho | by7 nova | by8 antiga | by9 antiga | by10 nova |
|---|---|---|---|---|
| cela, 196–290 s | 62,2 | 64,6 | 62,5 | 67,3 |
| corredor, 290–345 s | 56,9 | 56,7 | 66,0 | 74,6 |
| 345–460 s | 57,0 | 52,0 | 52,5 | 52,2 |
| 460–575 s | 48,6 | 49,0 | 50,2 | 47,2 |

**Não há ganho que se veja** nesses trechos: a diferença muda de sinal de um par para o outro e as paradas por falta de RAM pesam mais.
Os 3,3 ms de placa foram medidos com as marcas de tempo, que põem os trabalhos em fila; sem elas parte disso já corria ao lado de outra
coisa. Na loja, um par só (`by5-k`, `by6-k`): −0,9 a −2,9 ms. Falta repetir lá.

## 2026-12-24, 18h: o que ocupa a VRAM na loja (`cen1-k`, `VICTORY_CENSUS=1`, next152)

6.814 de 7.367 MB em uso. Os nomes somam 7.451 MB (há buffers postos dentro de outros, contados duas vezes).

| tipo | quantos | MB na placa |
|---|---|---|
| texturas (2,5 GB do título, 1,2 GB de alvos de desenho) | 35.405 | 3.726 |
| **buffers de passagem do que sobe para as cópias (`host/upq.rs`)** | **14** | **1.472** |
| buffers do título | 3.502 | 889 |
| janelas de memória do título | 200 | 836 |
| saída dos programas de malha | 1 | 256 |
| gêmeas de profundidade | 126 | 106 |
| o resto | | ~165 |

Na memória do PC que a placa lê: 849 janelas com 3.588 MB, buffers do título 883 MB, rascunho das listas 638 MB, passagem de texturas 192 MB.

- **Os 14 buffers de passagem servem a uns 10 MB por quadro.** Cada um crescia até o maior envio que já fez e não encolhia mais (1.376 MB já
  na cela). Conserto: `VICTORY_UP_SHRINK`, a medir.
- Alvos de desenho: 254 MB em formas que ninguém usa há mais de 5 s; três de 3840x2160 em uso a cada quadro somam 104 MB (por ver por que o
  título ainda desenha em 4K com a escala em 0,4).

## 24/12, 20:15: 30 por segundo na janela, sem o jogo (`VICTORY_STEADY`)

Quadros irregulares entregues ao código de apresentação real, na RX 580: **de 19,94 por segundo saem 30,00; de 12,16 saem 29,95**. Intervalos,
condições e o que isto não prova: `GERACAO-DE-QUADROS.md`. Três rodadas do primeiro ensaio: 30,01, 30,00 e 30,00.

## 25/12, 01h às 02h: a chegada ao escritório com o pool de texturas, e a conta da cela

Quadros reais por segundo, em trechos de 10 s (coluna de quadros do `memwatch.csv`), todas com `VICTORY_STEADY=30`:

| segundo | `std5-k` (sem pool) | `pool2-k` (com pool) | `shr1-k` (sem pool, placa na S43) |
|---|---|---|---|
| 580 | 7,4 | 8,9 | 17,5 |
| 590 | 5,7 | 14,2 | 4,3 |
| 600 | 5,9 | 3,2 | 6,5 |
| 610 | 5,4 | 5,0 | 4,2 |
| 620 | 5,3 | 4,6 | 3,6 |
| 630 | 3,4 | 11,1 | 2,5 |
| 640 | 14,5 | 18,2 | 2,4 |
| 650 | 17,1 | 18,3 | 12,9 |
| depois | 16,6 a 18,0 | 18,3 a 18,7 | 15,4 a 18,3 |

Texturas no pior quadro: 265 em 11,5 ms com o pool; 512 em 598 a 1.385 ms sem ele. Placa: 6.989 MB em média com o pool, 6.205 na `shr1-k`.
Uma rodada de cada, por isso o pool ainda não está no perfil.

A cela (`sgc1-k`, LTO, `VICTORY_RT_STAMPS=3`, 54 relatos dos 05:57:20 aos 05:58:15 UTC), por quadro de 83,8 ms: trechos do jogo 60,1 ms, vãos
dentro das listas 3,3, comparação das cópias 0,9, o que sobe 0,7, resumos refeitos 0,2, vãos entre janelas 12,7 e placa sem trabalho 12,1. (A
soma passa do quadro porque cada marca espera a placa esvaziar.) Dos trechos, malhas: programas 17,3 ms em 319, misturados 11,5, desenhos 1,7;
sem malha 23,9.

## 28/12: a primeira rodada com o cache da placa vazio

Média de fps por meio minuto, desde a entrada no mundo (blocos de textura, `VICTORY_PIPELINE_LOW_MEMORY=1`):

| | 0–30 s | 30–60 | 60–90 | 90–120 | 120–150 | 150–180 | 180–210 | 210–240 | primeira cena certa |
|---|---|---|---|---|---|---|---|---|---|
| `cold1-k` (next197: espera em todo quadro) | 2,8 | 3,5 | 3,4 | 3,7 | 3,5 | 3,6 | 3,4 | 6,0 | antes de ~135 s |
| `cold2-k` (next198: espera uma vez só, retirado) | 6,2 | 11,4 | 15,7 | 16,0 | 17,3 | 17,5 | 13,8 | 11,3 | ~220 s, ainda sem o cabelo aos 270 s |

- Programas prontos por segundo: 3,6 contra 1,3. Desenhos por quadro aos 3 min: 1.050 contra 740.
- Com o cache cheio (`lim3-k`): 0 ms de espera por programa.

## 28/12: 120 minutos sem trava, e o preço das normais certas

| passagem | versão | minutos | quadros | travas | medidores |
|---|---|---|---|---|---|
| `due1-k` | next185 | 40 | 37.490 | 0 | conferência das texturas e das leituras de vagas |
| `lim2-k` | next186 | 40 | 38.160 | 0 | nenhum |
| `lim3-k` | next186 | 40 | 38.529 | 0 | nenhum |

Todas com blocos de textura (`TEXTURE_POOL=1`, `POOL_SMALL=1`), `BUFFER_PLAIN=1` e todas as proteções.

Na repetição do quadro `rec3` (medianas de 24 voltas): 100,1 ms com as normais interpoladas (tradutor 7) e 101,7 ms com as constantes, dentro da
variação. A conferência da ferramenta (os mesmos programas do jogo, sem mudança) dá 54,5 dB contra a imagem gravada.

## 28/12, manhã: os defeitos de um quadro na loja

Passadas de 25 min com as mesmas teclas, gravação da janela, contadas por `flk.py`. A placa deu 0 pixels e 0 palavras erradas antes e depois de cada uma.

| passada | versão | loja | sol vermelho | sala some | outro defeito | vagas nulas achadas no envio |
|---|---|---|---|---|---|---|
| `al4-k` | antiga, sem o conserto das vistas nulas | ~437 s | 1 | 0 | | não contadas (5 vagas vazias) |
| `al6-k` | antiga, com ele | ~670 s | 0 | 3 | | 1.899 de bloco, 13 de textura |
| `al9-k` | antiga, com ele | ~585 s | 0 | 1 | | |
| `al7-k` | nova (next212) | ~670 s | 0 | 0 | | 2.901 de bloco, 20 de textura |
| `al8-k` | nova (next213) | ~670 s | 0 | 0 | 1 triângulo de parede | 1.464 de bloco, 24 de textura |

Antiga: `87de470d1` com medidores. Nova: `7888251d3` com o que entrou depois. Nenhuma travou (125 min). O fps destas passadas não serve: há medidores e gravação.

## 28/12, 18:23: quadros reais da versão otimizada, sem gravação de tela (`fp1-k`, next214, 25 min, `play.ps1` como sai)

| trecho | quadros reais por segundo | segundos abaixo de 10 | abaixo de 5 |
|---|---|---|---|
| cela e corredor (240 a 720 s) | 19,2 | 8 de 468 | 0 |
| chegada à loja (720 a 800 s) | 12,7 | 26 de 77 | 7 |
| loja (800 a 1.510 s) | 15,5 | 11 de 680 | 0 |

Dos 240 s ao fim: 16,5 em média; 85 % dos trechos de 10 s abaixo de 20 e 38 % abaixo de 15. Loja: ~1.900 desenhos por quadro, 56 ms na thread que envia.
RAM livre mínima 372 MB; placa até 6.979 MB. Placa certa antes e depois, sem trava.

`VICTORY_SHOW_AT_LANDING` alternado a cada 10 s, cada fase contra as vizinhas: −1,3 ms (±0,7) na cela, +0,6 ms (±0,2) na loja: não paga os 4 ms das
proteções. Fica ligado porque é assim que as passadas limpas rodaram.

`har1-k` e `har2-k` (paradas na janela da cela, com gravação de tela): 17,6 e 17,9 reais, sem nenhum trecho abaixo de 16,8.

## 2026-12-29: o tempo da placa por passe, na cela e na loja

`cost1-k` (next219, `play.ps1` como sai, `VICTORY_RT_STAMPS=3`), `$TEMP/cost.py`, ms da placa por quadro; cela 260 a 440 s (174 relatórios),
loja 1.000 a 1.190 s (184) e 1.260 a 1.480 s (211).

| parte | cela | loja | loja, outro ponto |
|---|---|---|---|
| todos os trechos | 46,3 | 55,6 | 53,0 |
| malhas nas texturas de cor (contas, desenho, registros) | 8,4 | 14,4 | 12,9 |
| mapa do sol 1280x5120 (idem) | 3,6 | 7,9 | 7,0 |
| malhas em mapas de 256x256 (contas e desenho) | 2,2 | 0,9 | 1,1 |
| resolução das sondas de luz (`CS_ScreenProbes_TemporalResolve`) | 3,0 | 3,0 | 3,0 |
| TAA (`CS_TAA2_Resolve`) | 2,7 | 2,8 | 2,8 |
| pele calculada (`CSComputeSkinning`, 80 por quadro na loja) | 0,3 | 0,8 | 0,9 |
| fora de qualquer trecho | 10,2 | 12,7 | 12,3 |
| disso, a placa sem trabalho | 4,5 | 5,2 | 6,0 |

A loja custa 9,3 ms a mais que a cela, e 10,3 disso são malhas (o resto cai um pouco): 6,0 na imagem e 4,3 na sombra do sol.

## 2026-12-29: a RAM livre até a loja, antes e depois do conserto da tabela de formas (S58)

Mesmo caminho e mesmos 17 min, `VICTORY_STEADY=30`: `way1-k` (next222, sem o conserto, com gravação) e `way2-k` (next224, com ele, sem gravação).
RAM livre em MB, mínima / mediana; janelas = maior valor de `windows_mb`.

| trecho (s) | `way1-k` | janelas | `way2-k` | janelas |
|---|---|---|---|---|
| 240 a 450 (cela) | 789 / 1.262 | 3.124 | 1.420 / 1.958 | 3.108 |
| 450 a 690 (cela e caminho) | 551 / 772 | 3.076 | 1.876 / 2.192 | 3.052 |
| 690 a 760 (chegada) | 351 / 586 | 4.548 | 973 / 2.134 | 4.036 |
| 760 a 900 (chegada) | 586 / 712 | 4.504 | 495 / 621 | 4.632 |
| 900 a 1.020 (loja) | 532 / 586 | 4.380 | 608 / 685 | 4.412 |

Alocações nossas no fim: 1.781 e 1.323 MB. fps reais (médias): 16,2 / 17,8 / 13,4 / 14,0 na `way1-k`; 16,6 / 18,9 / 13,6 / 13,1 na `way2-k`, que tem
a pausa de 6 em 6 s (S45) dos 645 s ao fim: do caminho em diante ela não serve para comparar fps nem FG. Na `way1-k` a tela mostrou 30,0 na cela, 27,3
no caminho (pior vão 2.066 ms) e 29,9 na loja.

## 2026-12-29: tirar do working set a memória que a placa já tem (`VICTORY_COOL_TEXTURES` e `VICTORY_COOL_WINDOWS` a 10 s), até a loja

next226 (LTO de `82be05b06`), `VICTORY_STEADY=30`, 16 min cada, na ordem com / sem / sem / com; a pausa de 6 em 6 s (S45) nas quatro. fps reais fora
dessa pausa (`$TEMP/out6.py`), leitura do disco pelos contadores do Windows (`$TEMP/pag.ps1`).

| | `cool2-k` com | `cool3-k` com | `way3-k` sem | `way4-k` sem |
|---|---|---|---|---|
| cela (240 a 450 s) | 16,5 | 16,5 | 17,1 | 16,5 |
| cela e caminho (450 a 690 s) | 18,7 | 18,1 | 19,4 | 18,1 |
| antes da chegada (690 a 760 s) | 20,6 | 19,5 | 20,9 | 20,0 |
| chegada (760 a 900 s) | 13,7 | 15,3 | 15,4 | 13,9 |
| loja (900 a 960 s) | 14,3 | 14,3 | 14,3 | 13,2 |
| segundos abaixo de 10 quadros na chegada | 23 de 116 | 14 de 108 | 20 de 110 | 22 de 106 |
| páginas lidas por segundo (690 a 900 s) | 3.540 | 3.624 | 3.919 | 4.028 |
| RAM livre mínima na chegada (MB) | 539 | 574 | 513 | 504 |

No fim, 2,7 a 2,8 GB de texturas e 5,1 a 6,1 GB de janelas saíram; do que foi revisto 20 s depois, 18 % e 5 % tinham voltado. Fica desligado.

## 29/12, leitura dos arquivos do jogo sem o cache do Windows, até a loja

next226 (LTO, `82be05b06`), `VICTORY_STEADY=30`, 16 min cada, na ordem com / sem / sem / com `VICTORY_DSTORAGE_IO=direct`.
Quadros reais por segundo fora da pausa de 6 s (`$TEMP/out6.py`); disco por `$TEMP/pag2.ps1` e `$TEMP/io.py`.

| | `io1-k` direto | `io2-k` direto | `way5-k` cache | `way6-k` cache |
|---|---|---|---|---|
| cela (240 a 450 s) | 15,9 | 16,3 | 15,9 | 16,4 |
| cela e caminho (450 a 690 s) | 18,1 | 19,0 | 17,6 | 18,4 |
| antes da chegada (690 a 760 s) | 21,3 | 19,9 | 21,7 | 20,4 |
| chegada (760 a 900 s) | 15,8 | 17,9 | 16,0 | 18,1 |
| loja (900 a 960 s) | 13,8 | 16,0 | 13,8 | 14,6 |
| segundos abaixo de 10 quadros na chegada | 17 de 105 | 12 de 113 | 16 de 105 | 11 de 105 |
| disco C: lido / pedido pelo jogo (MB/s, 690 a 900 s) | 32 / 31 | 27 / 26 | 24 / 27 | 11 / 24 |
| buscas de página no disco por segundo (690 a 900 s) | 27 | 22 | 614 | 231 |

Fica como estava (`handles`).

## 2026-12-29 (noite): 44 minutos seguidos (`long1-k`, next229)

`VICTORY_STEADY=30`, `VICTORY_LATE_MARKS=1`, todas as proteções; TV desligada até os ~27 min. Reais fora da pausa de seis segundos (`out6.py`):

| trecho (s) | média | mediana | 10 % piores | segundos abaixo de 10 fps |
|---|---|---|---|---|
| 240–450 (cela) | 17,3 | 17,0 | 13,8 | 3 de 164 |
| 450–690 (cela) | 18,5 | 18,0 | 14,0 | 2 de 186 |
| 690–760 (caminho) | 20,0 | 20,9 | 16,0 | 1 de 49 |
| 760–900 (chegada) | 19,0 | 20,0 | 13,0 | 6 de 102 |
| 900–960 (chegada) | 14,6 | 16,8 | 6,0 | 11 de 44 |
| 960–1.500 (loja) | 16,4 | 17,0 | 13,9 | 9 de 407 |
| 1.500–2.050 (loja) | 14,0 | 13,9 | 11,9 | 21 de 498 |
| 2.050–2.640 (loja, parado) | 13,6 | 13,9 | 11,8 | 16 de 564 |

Memória do programa: 19.423 MB (960 s), 19.401 (1.800 s), 19.387 (2.600 s). Livre no PC ~1 GB. Na placa 6.975 a 6.983 MB de 7.367.

## 2026-12-31, manhã: a v0.4.0 rodada do zip

Quadros reais por segundo, média do trecho (`$TEMP/fpsr.py`, contagem de quadros do `memwatch.csv`), no roteiro da `mov67-k` (andando desde os 300 s). `rel1` e `rel2`:
o `victory.exe` do zip (`01df674` do VIN_DE_10, código da `524cda584`), da pasta extraída, com o `play.ps1` como sai; `rel2` com `VICTORY_STEADY=30` e `VICTORY_STEADY_FILL=12`.

| Trecho | v0.3.0 (`mov67-k`) | v0.4.0 (`rel1`, 40 min) | com quadros gerados (`rel2`, 16 min) | idem e 4 leitores (`rdf1-k`, `rdf2-k`, next241) |
|---|---|---|---|---|
| 180–300 s, parado | 19,1 | 18,8 | 17,2 | 17,2 e 17,4 |
| 300–450 s, cela | 17,0 | 17,4 | 16,4 | 16,3 e 16,1 |
| 450–690 s, corredor | 19,6 | 20,2 | 18,3 | 18,8 e 19,1 |
| 690–760 s, cenas a caminho da loja | 7,7 | 17,5 | 13,7 | 17,3 e 15,0 |
| 760–900 s, chegada | 13,7 | 14,4 | 14,4 | 14,3 e 14,5 |
| 900–1.200 s, loja (950 s nas curtas) | 14,7 | 15,1 | 13,8 | 13,6 e 13,4 |
| 1.200–1.800 s, loja | 15,7 | 15,4 | | |
| 1.800–2.390 s, loja | 16,2 | 14,9 | | |

Vãos sem quadro gerado: `rel2` 4 (690 a 760 s, o maior de 881 ms), 0 na chegada. Memória do programa na `rel1`: 19.124 MB aos 900 s, 19.183 aos 1.800, 19.247 aos 2.380
(`mov67-k`: 19.958, 20.783, 21.128). Nenhum erro no console. Placa certa antes e depois. **Travas:** a última foi em 27/12 às 22:39 (`LiveKernelEvent` 141 e `Display` 4101); de
28/12 00:35 a 31/12 08:54, 105 rodadas e 27,7 h sem nenhuma. **Às 09:19 de 31/12 voltou uma** (`rdf5-k`, 141, aos ~336 s): S65.

## 2026-12-31, tarde: 12 ou 4 leitores do disco, na mesma versão (`prv1-k` a `prv8-k`, next243)

Oito passadas de 16 min com `VICTORY_STEADY=30`, `VICTORY_STEADY_FILL=12` e `VICTORY_INFLATE=libdeflate`, em ordem A B B A A B B A (B = `VICTORY_DSTORAGE_PLAY=4`). Placa 0/0
antes e depois de todas, nenhum erro, nenhuma trava, nenhuma parada na entrada do mundo. Lentos: segundos abaixo de 10 quadros reais, de 690 a 930 s (`$TEMP/readers.py`).

| Passada | leitores | lentos | na tela, 690–760 s | na tela, 760–900 s | vãos fora da chegada | vãos na chegada (o maior) |
|---|---|---|---|---|---|---|
| `prv1` | 12 | 8,4 % | 30,0 | 29,5 | 0 | 4 (684 ms) |
| `prv4` | 12 | 6,7 % | 28,9 | 30,0 | 5 (871 ms) | 0 |
| `prv5` | 12 | 6,7 % | 30,0 | 29,4 | 0 | 4 (1.513 ms) |
| `prv8` | 12 | (10,9 %) | (27,2) | (26,6) | (95) | (27) |
| `prv2` | 4 | 3,8 % | 30,0 | 29,8 | 0 | 1 (1.258 ms) |
| `prv3` | 4 | 0,8 % | 29,9 | 30,0 | 1 (405 ms) | 0 |
| `prv6` | 4 | 5,4 % | 30,0 | 29,5 | 0 | 3 (1.231 ms) |
| `prv7` | 4 | 5,0 % | 28,7 | 30,0 | 6 (673 ms) | 0 |

A `prv8` não vale: tem uma pausa de ~0,7 s a cada 6 s do começo ao fim (a TV desligada, S45), e eu rodei buscas no repositório ao lado dela. Sem ela, 4 leitores ficam abaixo em
12 de 12 pares, e os vãos fora da chegada são 7 contra 5 (a regra aceita até 2 a mais). A regra pede 13 pares de 16: falta uma passada A para fechar.

Quadros reais por segundo (12 leitores: `prv1`, `4`, `5`; 4 leitores: `prv2`, `3`, `6`, `7`): cela 17,2/17,0/16,6 e 17,0/17,3/18,2/16,7; corredor 19,3/19,1/20,0 e
19,5/19,6/20,4/20,1; a caminho da loja 16,6/13,1/16,5 e 17,8/14,6/21,8/13,3; chegada 14,0/15,5/14,8 e 14,2/15,3/14,8/15,3; loja 14,1/14,5/14,2 e 13,8/14,2/14,7/14,1.

Antes, na next242: `ors3-k` e `ors4-k` (16 min, 4 leitores, 30 pedidos) com 5,9 e 9,2 % lentos, 30,0 na tela fora da chegada; `ors5-k` (30 min) não vale: S67.

## 2026-12-31, noite: quanto custa o conserto das bocas (`hal1-k` a `hal4-k`, next245) e a `prv9-k`

16 min cada, 4 leitores, `VICTORY_STEADY=30`; `VICTORY_HALF_VIEWS` 1 0 0 1. **As cinco com a TV desligada** (pausa de ~0,7 s a cada 6 s): servem entre si, não contra as da tarde. Mediana
de quadros por segundo fora da pausa e, entre parênteses, desenhos por quadro (`$TEMP/dpf.py`):

| Passada | bocas | parado | cela | corredor | a caminho | chegada | loja |
|---|---|---|---|---|---|---|---|
| `hal1` | com | 18,9 (1.048) | 16,0 (1.335) | 20,0 (1.039) | 20,9 (644) | 15,0 (1.750) | 15,0 (1.887) |
| `hal4` | com | 18,8 (1.073) | 16,0 (1.268) | 19,8 (1.088) | 22,3 (842) | 18,0 (834) | 14,0 (1.953) |
| `hal2` | sem | 18,9 (1.045) | 16,0 (1.195) | 20,0 (1.055) | 19,5 (679) | 15,0 (1.775) | 14,0 (1.973) |
| `hal3` | sem | 18,0 (1.063) | 17,0 (1.168) | 18,9 (1.132) | 21,0 (874) | 18,0 (771) | 17,4 (1.076) |
| `prv9` (12 leitores, next243) | sem | 18,0 (1.078) | 15,9 (1.397) | 19,9 (1.067) | 20,8 (670) | 15,0 (1.668) | 15,0 (1.890) |

As diferenças seguem os desenhos por quadro (a `hal3` e a `hal4` andaram por outro lugar na chegada), não o conserto. Na tela, 26,1 a 27,3 quadros por segundo nas cinco, por causa da pausa.

## 2026-12-31, noite: pinturas de roupa feitas com a textura errada (`bak1-k` a `bak16-k`)

3 min cada (a abertura), `VICTORY_HALF_VIEWS=1`, 4 leitores. Pinturas (~285 por abertura) em que alguma fonte não estava na vaga (`draws_with_some_wrong_so_far`):

| | passadas | pinturas erradas em cada | esperas | erros |
|---|---|---|---|---|
| só contando (`VICTORY_BAKE_SOURCES=0`) | `bak1`, `3`, `5`, `7`, `9`, `11`, `13`, `15` | 6, 6, 3, 8, 9, 4, 4, 7 | - | 0 |
| envia antes, sem esperar (next246) | `bak2` | 4 | - | 0 |
| envia antes e espera (next247 e 248) | `bak4`, `6`, `8`, `10`, `12`, `14`, `16` | 0, 0, 0, 0, 0, 0, 0 | 0 a 5 por abertura, 24 a 114 ms somados, nenhuma esgotada | 0 |

Na `bak3`, as vagas erradas mostravam **outra textura**, não a neutra. Placa 0/0 antes e depois. Nas imagens de 100 a 172 s das dezesseis, nenhuma blusa com estampa trocada, com ou sem
(1 em ~44 antes): a contagem prova o mecanismo, não que a blusa da `rou16-k` era ele.

Uniforme na lanchonete (S69) nas mesmas dezesseis, todas com o conserto das bocas: `bak4`, `bak11` e `bak12`. Pedidos de disco servidos entre a carga da cena e a hora da troca
da roupa (`$TEMP/swapds.py`, 27 passadas): erradas 8,9 / 9,2 / 14,3 / 14,4 / 16,5 mil; certas 13,5 a 30,0 mil (postos 1, 2, 5, 6 e 7 de 27; por acaso, 0,04 %).

## 2027-01-01, 00:22: a v0.4.1 rodada do zip, 40 minutos (`rel41`)

O `victory.exe` do zip (`2e7339d` do VIN_DE_10, código da `d81ff4673`), da pasta extraída, com o `play.ps1` como sai, sem quadros gerados, no roteiro da `rel1` (v0.4.0). Quadros
reais por segundo, média do trecho, e desenhos por quadro (mediana). Gravador leve só dos 95 aos 172 s.

| Trecho | v0.4.0 (`rel1`) | v0.4.1 (`rel41`) |
|---|---|---|
| 180–300 s, parado | 18,8 (1.061) | 19,6 (1.072) |
| 300–450 s, cela | 17,4 (1.207) | 18,0 (1.341) |
| 450–690 s, corredor | 20,2 (1.109) | 20,0 (1.042) |
| 1.200–1.800 s, loja | 15,4 (1.889) | 15,7 (1.941) |
| 1.800–2.390 s, loja | 14,9 (2.029) | 15,2 (2.027) |

**Dos 690 aos 1.200 s não dá para comparar:** nesta partida a ida à loja começou ~140 s mais tarde (1.440 desenhos por quadro dos 930 aos 1.200 s, contra 1.920). Os segundos abaixo de
10 fps na ida: 20 (840 a 930 s), contra 26 na `rel1` (720 a 780 s). 0 erros; placa certa antes e depois; 512 pinturas de roupa, nenhuma errada, 5 esperas (165 ms);
memória do programa 18.743 MB aos 900 s, 19.031 aos 1.800, 19.144 aos 2.380. TV ligada (sem a pausa dos 6 s). Uniforme no banco da praia por 0,8 s, moletom certo na lanchonete.
