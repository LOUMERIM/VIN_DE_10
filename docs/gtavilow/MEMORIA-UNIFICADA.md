# Memória unificada do console × RAM e VRAM separadas no PC

_Escrito em 2026-11-28, a partir das rodadas das 11:25 e 11:30 (build `5508639f`) e do mapeamento do código._

## O problema

No Series S/X, CPU e GPU usam **um único pool de GDDR6**. O título aloca uma vez, e o mesmo byte é lido
pela CPU e pela GPU, sem cópia. No PC há dois pools: a **RAM** (16 GB, onde o código x86 do título roda)
e a **VRAM** (8 GB na RX 580, orçamento de 7367 MB). O VIctory resolve isso **copiando**: a memória do
título fica na RAM e a placa trabalha sobre cópias, com escritas rastreadas nos dois sentidos
(`docs/findings.md`, "The one idea behind most of it").

A ideia registrada aqui é **refazer essa divisão como no console**: cada dado deve ter um lugar principal
conforme quem o usa. O que a GPU usa fica na VRAM, e o que a CPU usa fica na RAM. Isso economiza memória
e processamento.

### O que dá e o que não dá para redirecionar

- **Cálculo não muda de processador.** O código do título é x86 nativo e roda na CPU, inclusive as contas
  de ponto flutuante (física, IA, animação na CPU). Os shaders rodam na GPU. Não há como mandar uma conta
  de ponto flutuante do código x86 do título para a placa: a camada não sabe o que ela significa. Fazer
  isso seria reescrever o jogo.
- **O que dá para redirecionar é onde cada dado mora** (memória, não cálculo). É aí que está o ganho, e
  as rodadas mostram que ele é grande.

## O que as rodadas mostraram (carga do mundo, as duas rodadas)

| | 11:25 (fim) | 11:30 (fim) |
|---|---|---|
| privado do processo | 15,3 GB | 16,4 GB |
| RAM livre no PC | 0,4–1,1 GB | 0,4 GB |
| VRAM da placa em uso | **3,35 de 7,37 GB** | **3,5 de 7,37 GB** |
| RAM do PC compartilhada com a placa | **5,45 GB** | 5,6 GB |
| cópias da memória do título (`host_copies`) | 3,27 GB (4062) | 3,25 GB (4037) |
| … dessas, janelas fora de buffers | 2,57 GB (594) | 2,53 GB (585) |
| feitas na placa (`made_card`) | 0,5 GB | 0,5 GB |

Em ~15 s de carga do mundo, as cópias foram de 0,2 para 3,3 GB e as janelas de 36 MB para 2,6 GB. **Tudo
isso ficou na RAM**, enquanto **~3,8 GB da VRAM continuavam livres**. A RAM chegou a 94% de uso (o
relatório de crash do próprio título registra `memory.load_percent 94`) e o Windows passou a paginar.
Das janelas, 2532 MB cobrem só 2164 MB de memória do título: 368 MB são o mesmo byte copiado duas vezes.

Ou seja: hoje a RAM guarda o dado do título **e** a cópia que a placa lê, e a VRAM fica ociosa. No console
existe uma cópia só.

## Como o código faz hoje (mapa)

- **Alocação** (`crates/victory-hle/src/modules/xmem.rs`):
  - `XMemVirtualAlloc` (l. 87) guarda só os bits de proteção do Windows (`& 0x1ff`). Os bits do console
    de memória **não cacheada (0x200)**, **write-combined (0x400)** e **de GPU (0x800–0x40000)** são
    descartados (l. 60–63, 105).
  - `note_protection` (l. 193–213) só registra esses bits no log. O próprio comentário diz que memória
    write-combined ou não cacheada é memória que a CPU não lê, e que isso poderia orientar o
    posicionamento. Hoje nada usa essa informação.
  - `XMemVirtualQuery` (l. 229) responde `GRAPHICS` para tudo.
  - Nas rodadas, o título pediu `protection 0x2404` (com 0x400, write-combined) para um bloco de 1795 MB,
    e `0x2004` para 3977 MB.
- **Cópias para a placa** (`crates/victory-gpu/src/shadow.rs`):
  - Cada buffer do título vira uma cópia em `shared_buffer` (heap CUSTOM, write-back, L0: **RAM**).
    É o `card_shared_used`.
  - Buffers grandes ganham também um gêmeo na VRAM (`card_for`, l. 369), mas o lado da CPU
    (`Card::staging`, l. 109–114) **continua inteiro na RAM**. Os limites, de 16 a 512 MiB por cópia em
    placas de até 12 GiB (`default_card_limits_mb`, l. 183), fazem quase nada ir para a placa.
  - As janelas de 4 MiB (memória fora de buffers) ficam na RAM: `VICTORY_CARD_WINDOWS_MB` vale 0 por
    padrão (l. 474). Shaders não escrevem nelas (l. 462).
  - `VICTORY_WINDOWS_BAR_MB` (l. 512) põe janelas na VRAM mapeada pela CPU (`GPU_UPLOAD`) **sem lado na
    RAM**. É o mais próximo de memória unificada que existe hoje, mas exige Resizable BAR e suporte do
    sistema (`Host::mapped_card_memory`, `host.rs:10610`).
- **Texturas**: são as únicas que já seguem a regra do console. Saem do layout do console (detile) para um staging
  e moram na VRAM (`texture.rs`, `pool.rs`), e render targets existem só na placa (`resource.rs:1585`, `fills()`).

## Política proposta: "um lugar principal por dado"

Cada faixa de memória do título é classificada por **quem lê e quem escreve**, usando o que já sabemos
(atributos do título, rastreamento de escrita e declarações de UAV):

| Classe | Como se reconhece | Onde mora a cópia da placa | Lado na RAM |
|---|---|---|---|
| **Só GPU** (render targets, texturas, buffers de UAV) | flags RT/depth/UAV; já é assim | VRAM | nenhum (já é assim) |
| **CPU escreve, GPU lê** (vértices, índices, constantes, janelas) | `protection` com write-combined (0x400) ou bits de GPU; nenhum UAV declarado | **VRAM** | **nenhum persistente**: só as páginas sujas sobem, por um anel de upload pequeno |
| **GPU escreve, CPU lê** (resultados que voltam ao título) | UAV declarado sobre memória que a CPU lê | VRAM + "before" na VRAM (hash na placa, já existe) | só o necessário para devolver os pedaços que mudaram |
| **Só CPU** (lógica do jogo, física, IA) | nunca vista por um draw/dispatch | nenhuma | a própria memória do título |

A memória do título continua na RAM, porque o código x86 dele precisa dela. O que muda é **a cópia da
placa deixar de ocupar RAM**:

1. **Cópias sem lado de CPU persistente.** Hoje `Shadow::refresh` copia as páginas sujas da memória do
   título para o `staging` (RAM), e o `staging` sobe para a placa. A proposta é copiar as páginas sujas
   direto para um anel de upload pequeno e reaproveitado, e dali para a cópia na VRAM. O `staging` inteiro
   deixa de existir. Na carga do mundo isso tira até **~5 GB da RAM** e usa os ~3,8 GB livres da VRAM.
   Vale primeiro para as janelas (shaders não escrevem nelas: sem hash e sem compare) e depois para os
   buffers.
2. **Usar os atributos que o título já dá** (importado do fork nvidia, commit `50c15a14`, desligado:
   `VICTORY_WC_NO_BACK=1` tira a devolução das escritas de shader na memória write-combined; `VICTORY_WC_BAR` precisa
   de Resizable BAR, que a RX 580 **não tem** segundo o `victory doctor`, então o passo 1 abaixo é o que resta para nós). O `note_protection` deixa de só registrar: a memória
   write-combined ou não cacheada vai para a classe "CPU escreve, GPU lê". O desenvolvedor do jogo já
   marcou o que a CPU não lê.
3. **Limites pela VRAM livre, não por tabela.** Trocar os 16/512 MiB fixos por "até X% da VRAM que as
   texturas e os render targets deixam", com a reserva que já existe (`card_room_kept`, `CARD_ROOM_FOR_*`).
4. **Janelas sem duplicata.** Os 368 MB de bytes repetidos entre janelas: janelas sobrepostas passam a
   compartilhar a mesma cópia.
5. **Onde houver Resizable BAR**, janelas e constantes vão para `GPU_UPLOAD` (já existe com
   `VICTORY_WINDOWS_BAR_MB`), sem nem o anel. O `victory doctor` passa a dizer se a máquina tem isso.

### Custos e riscos

- Subir só as páginas sujas exige o rastreamento de escrita que já existe (`watch.rs`). Sem o `staging`
  não há "foto" na RAM para comparar, por isso só as classes em que a CPU **não lê o que a GPU escreveu**
  dispensam o lado de CPU. O resto continua com o caminho atual (hash na placa, `card_merge`).
- A VRAM disputada com texturas: o limite tem que respeitar a regra de 90% da fila de texturas, ou voltam
  as texturas pretas (#407).
- Ganho de processamento esperado: menos paginação (a RAM deixa de passar de 94%) e shaders lendo da VRAM
  em vez de atravessar o PCIe (`shadow.rs:143–150`: um dispatch de 1 grupo levou 1,8 ms lendo da RAM).

## O que o título diz da sua memória (GDK de out/2026, `xmem.h`)

O GDK fica extraído fora do repo, em `D:\gtavilow-data\gdk` (ver FONTES.md). Os **flags** do `XMemVirtualAlloc` dizem para
que serve cada bloco. A camada lê só os bits de endereço e de página:

| Flags no log | Significado (nomes do GDK) | O que o GTA VI pediu (rodada das 13:01) |
|---|---|---|
| `0x283` | `XMEM_GRAPHICS` + `XMEM_GPU_OPTIMAL_BANDWIDTH_REQUIRED` | 1277 MB com proteção `0x2404` (write-combined) + 4 MB `0x2004` |
| `0x183` | `XMEM_GRAPHICS` + `XMEM_STANDARD_BANDWIDTH_PREFERRED` | 1356 MB, proteção `0x22004` |
| `0x23` | `XMEM_GRAPHICS` + `XMEM_MAPPABLE` | 3977 MB (`0x2004`) + 1795 MB (`0x2404`, write-combined) |
| `0x21` / `0x181` | `XMEM_CPU` + `XMEM_MAPPABLE` / + banda padrão | reservas de 16 GB (CPU) e 33 MB |
| `0x3` / `0x7` | `XMEM_GRAPHICS` / `XMEM_GRAPHICS_32BIT_ADDRESS` | reserva de 16 GB; o heap de 32 bits (185 MB) |

- `XMEM_GPU_OPTIMAL_BANDWIDTH_*` é a memória que, no console, fica na região rápida da GDDR6 (a GPU a lê muito). É o
  candidato natural a ter a cópia principal na VRAM. `XMEM_CPU` é memória que a GPU não lê.
- Os tipos do `XMemAlloc` (`XALLOC_MEMTYPE_*`: `GRAPHICS_WRITECOMBINE_GPU_READONLY`, `GRAPHICS_CACHEABLE`, `COMMAND_BUFFER_*`,
  `HEAP_CACHEABLE`...) também chegam e são ignorados.
- O bit `0x400` da proteção é write-combined. `0x40000` é `PAGE_GRAPHICS_NOCACHE` (definido no `xmem.h`). Os bits `0x2000`
  e `0x20000` não estão nesses pacotes (devem vir do `winnt.h` do console): ficam sem nome por enquanto.

Próximo uso: `xmem.rs` guardar, por região, a classe "ótima para GPU" / "padrão" / "CPU", e o `shadow.rs` usá-la para
decidir quem vai primeiro para a VRAM (`card_for`, `window_card_for`), em vez da ordem de chegada.

## Feito em 2026-11-28: janelas na VRAM com a memória do título como lado de CPU

`VICTORY_WINDOW_IN_TITLE=1` (com `VICTORY_CARD_WINDOWS_MB`), em `crates/victory-gpu/src/shadow.rs` (`window_in_title`)
e `host/send.rs`. É o passo 3 abaixo, para as janelas, de um jeito mais simples que o anel de upload:

- O lado de CPU de uma janela na placa passa a apontar para a própria memória do título (`data = start`), em vez de ser
  uma cópia na RAM. O refresh não copia nada: só marca as páginas sujas (o write watch já as dá).
- O envio, que já tirava os bytes de cada submissão para uma memória própria (`VICTORY_SEND_OWN`, ligado por padrão),
  lê essas páginas direto da memória do título, pelo `copy_mapped`, que lê páginas faltando como zeros. Daí elas sobem
  para a janela na VRAM. É o modelo do console: um dado na memória do título e a cópia da placa na VRAM.
- O que se perde: sem cópia antiga para comparar, as páginas sobem inteiras, como sem o `VICTORY_SEND_CHANGED`
  (desligado no perfil). Escritas de shader declaradas numa janela ficam na placa; as janelas não são escritas (run 91
  do upstream), e a linha de medição conta isso.
- Teste: `a_window_on_the_card_reads_title_memory_without_a_copy` (`host/upcheck.rs`), com e sem relay e com a debug layer.
  Ele cobre três rodadas de escrita do título e páginas não mapeadas na célula da janela.
- Perfil low: `VICTORY_CARD_WINDOWS_MB=3584`. Na rodada das 12:29 as janelas eram 3,48 GB do teto compartilhado.

Falta: os buffers grandes do título (`card_for`) ainda têm lado de CPU (`Card::staging`), 0,9 GB na rodada das 12:29.
O mesmo truque vale para eles quando não têm escrita de shader declarada.

## Passos (entram na Fase 4)

1. ~~`victory doctor` mostra `GPUUploadHeapSupported` (Resizable BAR)~~: feito. Resultado na RX 580: **não**.
2. Experimento sem código, rodado pelo usuário: `VICTORY_CARD_WINDOWS_MB=2048` e
   `VICTORY_CARD_BUFFERS_MIN_MB=1`. Isso move a leitura das janelas para a VRAM (mais rápido), mas ainda
   **não** economiza RAM. Serve para medir a VRAM.
3. Janelas na VRAM sem lado de CPU persistente (anel de upload). Teste unitário: uma janela escrita pela
   CPU chega certa ao shader sem `staging`. Membench: memória compartilhada antes e depois.
4. Classificação pelos bits de `protection` (write-combined e GPU) em `xmem.rs` → `shadow.rs`.
5. Buffers grandes sem `staging` quando não têm UAV declarado.
6. Limites de cópia na placa proporcionais à VRAM livre.

**Critério de saída:** na carga do mundo, `card_shared_used_mb` cai pela metade ou mais, `card_own_used_mb`
sobe, a RAM livre fica acima de 2 GB e o fps de carga não piora.
