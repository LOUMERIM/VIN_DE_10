# Passagem para outro agente ou modelo

## Atualização de 2026-12-11 (a mais nova)

- **Parado à espera do usuário** (pedido dele: parar e mostrar a visão geral; o limite era 40 % do uso semanal, e parei
  antes, em ~25 %, porque o que sobra são frentes grandes). Comece por [VISAO-GERAL.md](VISAO-GERAL.md): os
  candidatos em ordem e as três decisões que são dele (densidade no perfil low, qual frente grande, aviso de janela).
- As ideias do VODKA (skuza-oss/vodka) medidas: D-052, FONTES (revisão de 11/12), MEASUREMENTS (11/12). Threads de
  lista em metade das CPUs por padrão; `VICTORY_TEARING`, `VICTORY_FLUSH_DENORMALS`, `VICTORY_CROWD`/`VICTORY_TRAFFIC`
  existem como switches desligados.
- O estado lento do `Present` (~14 ms) é uma janela por cima do jogo (DWM compondo), não a tela desligada: em rodadas
  com o usuário no PC, confira o `Present` na linha do relógio da placa antes de comparar.
- Nomes de entradas do lote se repetem entre dias: confira `.local\batch-done.txt` antes (o `ct1-cut-k` de hoje não
  rodou por isso). `batch.ps1 -DryRun` marca tudo como feito.

## Atualização de 2026-12-10

- **Rumo aos 30 fps, a GPU:** o medidor de trechos (`VICTORY_RT_STAMPS=3`, `.local\analysis\segs.py`) dá o tempo real
  de cada passe. A frente dos registradores guiada pelo RGA não deu fps (D-051, STATE 74; o código em `exp/sgpr-first`).
  Ao comparar trechos entre rodadas, compare rodada a rodada: o nome de um trecho muda de ordem.
- **Rostos pretos resolvidos:** o buffer de mesh por lista (3 GB, `8c16cca0`) e as texturas pequenas quando falta lugar
  (nvidia `38b983ea2`), com o perfil low sem níveis sob demanda (D-050). STATE itens 72–73.
- Para testar uma cena depois da cela: `VICTORY_SAVES_FROM` da cópia de 08/12 e `VICTORY_KEYS` com `S` segurado aos
  180 s (a personagem anda até a companheira e a história segue); o livro (`VICTORY_BOOK=1`) diz o que ocupa a placa.

## Atualização de 2026-12-09

- **O perfil low usa o produto legacy simples (D-049, +7 %, inexato):** a base passa a ~10 fps. Se algo ficar preto ou
  piscar numa cena nova, a forma exata volta com `-More @{VICTORY_GCN_FLOAT='7'}`.
- O tradutor não tem corte exato grande no `39f0e9ae` (teto ~4 %) nem no `22f49712` (teto ~8–10 %); o A/B de 30 s tem
  um viés de 2–4 % entre os lados (STATE itens 70–71).

## Atualização da manhã de 2026-12-08

- **Compare só rodadas alternadas no mesmo período (D-048)** e não compile nada durante a janela medida: a base andou de
  ~9,3 para ~8,45 e voltou no mesmo dia, com o mesmo exe e os mesmos saves.
- Os programas de mesh são ondas sozinhas (latência), e o RGA não achou corte exato barato. O LOD agora é segurado, mas
  na cela não muda nada; vale numa cena de rua. Detalhes em STATE item 69 e MEASUREMENTS "08/12, manhã".
- `play.ps1` aceita `VICTORY_SAVES_FROM=<pasta>` (a cópia de 08/12 em `D:\gtavilow-data\saves-snap-20261208`).

## Atualização da madrugada de 2026-12-08

Desde 06/12 (STATE itens 61–68, D-043 a D-047, MEASUREMENTS das noites de 07 e 08/12):

- **Base de 6,7 para ~9,35 fps** (corte 960x540 sem pular nada: 10,8): o limite de voltas pela saída do laço (D-043,
  +28 %), nada mais pulado (D-044, D-045), as formas de float exatas da GCN (D-046, +7 %). O limite segue sendo a placa
  (~93 % ocupada).
- **O save (D-047):** o título não via os próprios saves desde 05/12 e 07/12, e ~1 de 3 rodadas parava depois dos
  termos. Correção do fxceless portada. Com ela, **o início é outro** (tela-título aos ~55 s, mundo aos 85–166 s). As
  teclas do `batch.ps1` ainda funcionam, mas as últimas caem no carregamento e no mundo. O fps não mudou (9,13–9,47).
  Compare só rodadas do fluxo novo.
- **Medido sem efeito:** `VICTORY_SHADER_OPT=127`; o produto legacy de três operações (`VICTORY_GCN_FLOAT=39`). O
  teto do produto legacy inexato (`=23`) é +8 %, e não sobra forma exata mais barata.
- **Ferramentas novas:** `VICTORY_RT_STAMPS=2` (cada programa dentro dos grupos de mesh), `.local\analysis\stamps.py`,
  `emit13.ps1`/`rga13.ps1` (os 13 mais pesados no RGA, gfx900), `legacy_factors.py` (de onde vêm os fatores dos
  produtos legacy no DXIL), e o `batch.ps1` repete uma vez a rodada que não carregou o mundo. Truque: uma cópia do exe
  em `target\<pasta>` com `VICTORY_BUILD_DIR=<pasta>` (já existia no `play.ps1`) deixa o diag livre para compilar
  enquanto o lote roda.
- **Frentes:** os grupos de mesh (22 ms por quadro, custo espalhado), `512416d9` (9,6 ms, 195 dispatches de 8 grupos: a
  latência de uma onda), `22f49712` (7,4 ms), `39f0e9ae` (4,2 ms, 95 mil instruções com spill); o que segura as pastas
  das versões antigas de save enquanto o jogo roda.

## Atualização da noite de 2026-12-06 (a seção seguinte é da tarde)

**O que mudou à tarde e à noite** (STATE item 57, D-042, MEASUREMENTS "onde a CPU vai" e seguintes, VISAO-GERAL "o fim da
tarde"):

- **Um perfil de amostras da CPU** (`VICTORY_PROFILE=<de>,<até>,<ms>,<arquivo>`, já existia na build de diagnóstico)
  agora tem leitor: `.local\analysis\prof.py <perfil> title=<imagem do título em %LOCALAPPDATA%\victory\cache\images>
  secs=<janela>` (CPU por tipo de thread, por módulo, funções exclusivas e inclusivas, nomes pelo PDB) e
  `callers.py <perfil> <regex da folha>` (quem dos nossos chama uma função quente). O lote aceita o caminho do perfil
  (valores simples, vírgula, caminho em `D:\gtavilow-data`).
- **Achado e corrigido:** ~50 listas do host destruídas e refeitas por quadro (D-042: pool de 256 na faixa do mundo);
  listas tardias no perfil (`VICTORY_LIST_HOST_LATE=1`, −0,6 GB de memória compartilhada); memória de envio a partir de
  1 MiB com 64 MB guardados (`VICTORY_SEND_SPARE_MB=64` no perfil). **Corte melhor (960x540, 4 passes pulados): 9,19 →
  11,3–11,6 fps. Base: 6,7 fps, igual** (a placa é o limite). Uma lista que não fecha não derruba mais o jogo (o `Reset`
  dela também falhava; corrigido e testado em `opt127-k4`).
- **Medido sem efeito:** as formas de float da GCN (`VICTORY_GCN_FLOAT=7`), `VICTORY_SHADER_OPT=127`, as configurações
  do título no mínimo, `VICTORY_CARD_AWAKE=turns`.
- **Cuidado ao medir:** o fps varia ±0,4 entre rodadas iguais (a cena muda); use A/B na mesma rodada (`VICTORY_AB`) quando
  der. O cache de pipelines do driver guarda ~1 GB: rodadas com chaves de tradução diferentes se expulsam (agrupe por
  chave; `world.py` mostra `making`, que tem que ficar em 0). A "RAM livre" oscila com o working set (o jogo reserva
  ~18,4 GB num PC de 16 GB).
- **Onde está o limite agora.** No corte, a thread de envio trabalha ~96 ms por quadro: passos das listas ~22 ms,
  espera pelos registros dos heaps ~14 (o `victory-heap-sync`), espera por voos ~12, cópias na memória da placa ~10. A
  placa fica ~79 % ocupada. Na base, a placa (~150 ms por quadro). O laço mais quente da CPU é uma espera `MWAITX` do
  próprio título.
- **Os commits do dia foram enviados ao `vilowka`** na noite de 06/12 (até `69156b19`, o `export.ps1` com BOM). O pacote
  para outro agente está em `D:\gtavilow-data\export\2026-12-07`; ele foi feito desta mesma pasta, então o repositório e
  o `.local` daqui já são a versão atual.

## Atualização de 2026-12-06 (para quem continua a partir de 07/12)

**Leia primeiro isto, depois `CLAUDE.md`, `STATE.md` (itens 53 a 56), `VISAO-GERAL.md`, `DECISIONS.md` (D-038 a D-041) e
as seções de 06/12 no fim do `MEASUREMENTS.md`.** As seções mais abaixo neste arquivo são de 30/11 e 01/12; várias regras
delas mudaram (veja "O que mudou desde 01/12").

**Onde estamos:** o mundo roda com cenário e pessoas iluminados a **~7 fps** (6,9–7,2 de 4 a 8 min depois da carga), sem a
piscada preta (D-040). A meta é 20 fps (D-002), com as metas de máquina do usuário em D-041 (VRAM até 95 %, 2 GB de RAM
livres, CPU 90–100 % onde ajudar). **A placa é o limite:** o motor 3D fica ~89 % ocupado, e os stamps
(`VICTORY_RT_STAMPS=1`) mostram ~80 % do tempo dela em dispatches de compute; ~22 programas fazem ~75 % disso. A CPU fica
em ~58 %, mas o processo gasta ~750 ms de CPU por quadro: a 20 fps a CPU vira o próximo limite.

**O que rende, medido hoje (fps de 4 a 8 min):** 960x540 (`VICTORY_RENDER_SCALE=0.5`) 7,96; pular os 3 passes únicos
mais pesados +28 % (A/B); pular `512416d9` +11 %; 960x540 com os 4 pulados **9,19** (o teto dos cortes, com custo de
imagem). **O que não rende:** as barreiras dos grupos do título (+1 %), dois grupos do console por onda (`VICTORY_WAVE_PAIRS`,
+2 %), janelas na VRAM até 95 % (não libera RAM).

**A frente mais promissora: o código que o tradutor gera.** Os programas pesados saem inflados: o produto "legacy" do
console (0 × qualquer coisa = 0) vira produto, duas comparações, um `or` e uma seleção (~2 200 vezes no `512416d9`, que tem
~28 mil instruções DXIL). `VICTORY_GCN_FLOAT=7` (novo) leva as formas exatas mais baratas à RX 580 (−1 a −23 % de
instruções nos 13 mais pesados); o bit 16 (`PLAIN`, não exato) mede o teto. `VICTORY_SHADER_OPT=127` lê quatro dwords por
chamada. Resultados no `MEASUREMENTS.md`. Ferramentas: `VICTORY_SHADER_SAVE=<pasta fora do repo>` grava cada shader como
o título deu e como foi traduzido; `.local\analysis\dxilinfo.py <pasta> <hash...>` e `classify.py` leem o DXIL com o `dxc`
do Windows SDK; o CLI `victory translate <pasta> --validate --pipelines --list` com `VICTORY_HOST_MIN_WAVE=64` traduz como
para a RX 580, e `VICTORY_EMIT_DUMP=<pasta>` grava o DXIL emitido.

**A segunda frente: a thread de envio.** ~0,5 submissões por quadro são recusadas pelos passos na placa
("a copy at its place in a list writes what it reads") e esperam todos os voos (~80 ms cada): os vales da placa.
`VICTORY_PLACED_ORDER=1` corta a submissão atrás da cópia; em teste (`placed-ab-k`).

### O que mudou desde 01/12

- **O agente roda o jogo** (`scripts\batch.ps1`, `scripts\play.ps1`; liberado pelo usuário em 01/12), nunca ao mesmo
  tempo que um lote ou `victory warm` do usuário. Envio ao `vilowka` só do que uma rodada mostrou funcionar.
- O lote lê `.local\batch-plan.psd1` antes de cada rodada (entradas novas entram sem parar o lote). Nomes já usados ficam
  em `.local\batch-done.txt` e são pulados: use nomes novos. As teclas do início pedem Enter, ↓, Enter, ↓, Enter (já no
  `batch.ps1`). Para reconstruir o `victory.exe` é preciso parar o lote (o build falha com o jogo aberto): comente as
  entradas seguintes (`#`) para o lote ficar ocioso, construa e descomente.
- `VICTORY_AB=<segundos>,<switch>[,...]` alterna switches durante a rodada: uma rodada mede os dois lados na mesma cena.
  `.local\analysis\abphases.py <pasta da rodada> [fases a pular]` resume por lado. Só vale para switches que leem
  `crate::ab::pick`.
- **Cache de traduções:** a chave do jogo (`shader_cache.rs`) usa uma lista fixa de switches, `host_settings` e a versão
  do tradutor, não a fonte. Uma mudança do tradutor só chega às rodadas se mudar `host_settings` ou com
  `VICTORY_SHADER_FRESH=1`. A primeira rodada com chave nova compila tudo (fps muito baixo): meça na segunda.
- `scripts\sysload.ps1` (CPU por núcleo, threads pelo nome, motores e memória da placa) roda ao lado das rodadas;
  `scripts\export.ps1` faz o pacote para outro agente (bundle do git com todas as branches, docs, scripts, `.local`).
- Os scripts Python de análise ficam em `.local\analysis\` (a política de assets não aceita `.py` no repo):
  `world.py` (fps de 4 a 8 min depois da carga: `python -I world.py nome=<pasta> ...`), `overview.py`, `hangs.py`,
  `abphases.py`, `dxilinfo.py`, `classify.py`.

## Escrito em 2026-11-30

_Escrito em 2026-11-30, ao fim da sessão "Recomp GTAVILOW PC low profile" (Claude Opus 5.5), para outro agente seguir o
trabalho sem reler o chat. Leia nesta ordem: `CLAUDE.md` (regras), este arquivo, `STATE.md` (itens 22 a 33 são os desta
sessão), `DECISIONS.md` (D-021 a D-029), `MEASUREMENTS.md` (as seções do topo são as mais novas) e `FONTES.md` (os outros
forks e o que serve deles)._

O histórico completo do chat fica fora do repositório, em `.local\handoff\` (git-ignored):
`chat-e8195cda.md` (esta sessão, legível), `chat-dd762760.md` (a sessão anterior) e `raw\*.jsonl` (as transcrições
brutas). Eles têm caminhos pessoais e trechos de log: **não entram no repo**. Os scripts Python de análise e de exportação
ficam em `.local\tools\`, também fora do git, porque a política de assets não aceita `.py` no repositório. Para gerar de novo:
`python -I .local\tools\export_chat.py <sessão.jsonl> <saída.md>`.

## O projeto em um parágrafo

GTAVILOW é um fork do VIctory (Rust, GPL-3.0-or-later), uma camada de compatibilidade que roda o título Xbox Series no
Windows: o código x64 do título roda nativo, a camada faz o papel das bibliotecas do console (`victory-hle`), traduz os
shaders RDNA para DXIL (`victory-shader`) e as listas de comando para D3D12 (`victory-gpu`). Base: avatarmanz/VIctory-7900XTX.
**A meta é o perfil low no PC do usuário:** RX 580 8 GB (Polaris: sem mesh shaders, wave64, PCIe 3.0), Ryzen 5 4500 (6
núcleos), 16 GB de RAM, Windows 10 19045, pagefile de 32–64 GB no C:. Escada: estável → 20 fps → 30 fps.

## Regras (detalhes no `CLAUDE.md`, que vale sobre esta seção de 30/11)

- ~~O agente não executa o título~~: **mudou em 01/12.** O agente pode rodar `victory run`, `scripts\play.ps1` e
  `scripts\batch.ps1`, nunca ao mesmo tempo que um lote ou `victory warm` do usuário (conferir `Get-Process victory`).
  Envio ao `vilowka` só do que uma rodada mostrou funcionar.
- O agente pode compilar, rodar testes que não usam o jogo e repetir quadros gravados (`victory replay`).
- **Nada do jogo entra no repo** (assets, trechos do exe, shaders extraídos, capturas, screenshots), nem arquivos do GDK ou
  do Agility SDK. `cargo xtask policy` roda no pre-commit. Dados derivados vão para `D:\gtavilow-data\`.
- Nunca digitar credenciais. Piso de 15 GB livres no C:.
- Commits importados de outros forks citam o repositório, o commit e o autor de origem.
- Docs do projeto em português; código e comentários em inglês, no estilo do upstream (frases simples, sem jargão).

## Ferramentas desta máquina

- Antes de qualquer `cargo`, no PowerShell: `. "$env:LOCALAPPDATA\gtavilow\msvc-env.ps1"` (MSVC portátil, sem admin).
- **Faça commit pelo PowerShell**: o hook de pre-commit chama `cargo xtask policy`, e no Bash o cargo não é achado.
- O build diag (`cargo build --locked --profile diag -p victory --features diagnostics`) falha se o `victory.exe` estiver
  aberto; espere a rodada acabar. O `play.ps1` usa `target\diag\victory.exe`.
- Testes: `cargo test --workspace --locked`; com diagnósticos: `cargo test -p victory-gpu --features diagnostics --locked
  -- --test-threads=1`. Clippy com `-D warnings`, com e sem `--features diagnostics` no `victory-gpu`.
- Remoto de trabalho: `vilowka` (github.com/LOUMERIM/ViLowka, **privado**), branch `fase/1-unificacao`. Push depois de
  cada commit. Outros remotos (só leitura): `avatarmanz`, `belobug`, `dexnom`, `nvidia`, `foxhound`, `vktory`, `amdum`,
  `lobomfz`, `rx580`, `eikkapine`; PRs em `refs/pr/<remoto>/<N>`.

## O ciclo de trabalho

1. O agente põe entradas em `.local\batch-plan.psd1`: só nome e switches `VICTORY_*` com valores simples. O
   `batch.ps1` valida com `^[A-Za-z0-9 .,:;=_+\-]*$`, então **um valor não pode ter `\` nem `/`**; a única exceção são pastas sob `D:\gtavilow-data\` (para `VICTORY_RECORD`), sem `..`.
   Cada entrada tem `VICTORY_KEYS` com Enter de 10 em 10 s, dos 40 aos 240 s, para sair do menu. Uma entrada que pode
   travar a placa vai sempre por último: um travamento pode deixar o driver em erro (22 ou 31) até reiniciar o PC.
2. O usuário roda: `.\scripts\batch.ps1 -Exe "<pasta da cópia>\game_scarlett_master.exe" -Hours 1` (padrão: 12 min por
   rodada; `-Minutes 30` para uma longa). Feitas ficam em `.local\batch-done.txt`.
3. Cada rodada gera `D:\gtavilow-data\runs\<hora>\` com `console.txt` (UTF-16, grande: não leia inteiro), `memwatch.csv`
   e `batch.txt` (entrada, início, fim e se fechou sozinha ou pelo lote).
4. Análise: `python -I .local\tools\compare_runs.py nome=<pasta> ...` (uma linha por rodada) e
   `python -I .local\tools\run_summary.py <pasta>` (por minuto, avisos agrupados, fim do log). Para um ponto
   específico, `Select-String` no console com um padrão estreito.
5. Atualizar `STATE.md` (item novo e "Próximo"), `MEASUREMENTS.md` (seção nova no topo), `DECISIONS.md` (quando algo entra
   ou sai do perfil) e o comentário em `.local\batch-plan.psd1` com o resultado de cada entrada; commit e push.

Métrica de carga: frames nos primeiros 8 min depois que a memória compartilhada passa de 3 GB. A variação entre rodadas
iguais é grande (763–1 180 frames; 2,3–3,4 fps no mundo): julgue por duas rodadas ou mais.

## Onde estamos (2026-11-30)

- **O jogo chega ao mundo**: a interface, o menu de pausa e as marcações aparecem, a **cena 3D fica preta**. O preto vem do
  passe de tela cheia pulado no perfil (`VICTORY_SKIP_PIPELINES=c3878e7eee5ae6e5`, D-027), que é o que compõe a imagem 3D;
  desenhado, ele trava a RX 580 de 40 s a 2 min depois.
- **No mundo: ~3 fps** (2,3–3,4), com a memória parada: privada ~19,5–20 GB, compartilhada ~5,2–5,4 GB (orçamento 7,46),
  VRAM ~6,8–7,1 de 7,37 GB, RAM livre 0,9–2 GB. O frame de ~330 ms é trabalho da camada (traduzir listas, o passe pelo heap
  de descritores, cópias de volta, snapshots); a placa fica ~48 ms por frame ociosa esperando.
- **Perfil low** (`scripts\play.ps1`, `-Profile low`): seções de 16 MiB (`VICTORY_SECTION_MB`), bury lag 8 (D-028), nenhum
  envio guardado (D-026), staging no pool (D-019), o passe pulado (D-027), mais os de antes. Ligados no código por padrão
  desde D-029: `VICTORY_PRELUDE_POOL` (devolve preludes a um pool: 111 feitos em vez de ~13 mil, −0,4 a −0,7 GB de
  compartilhada) e `VICTORY_ROOM_REAL` (porte do foxhound; nunca disparou).
- **A sonda (`VICTORY_INPLACE_PROBE=1`) deu verde**: a RX 580 no Windows 10 lê e escreve a memória do título no lugar
  (`OpenExistingHeapFromAddress/Address1` em memória privada, `OpenExistingHeapFromFileMapping` em seção committed). Uma
  seção **reservada** é recusada, e é assim que as seções do `xmem` são criadas hoje.
- `VICTORY_INPLACE=1` (estágio 1) funciona sem erro, mas cobre só 79 janelas (388 MB); 1 016 ficam de fora por serem
  memória de view (as seções reservadas).

## Revisão de 2026-11-30 (noite), feita pelo agente seguinte

Antes das frentes abaixo, leia a seção "Revisão de 2026-11-30" do `FONTES.md` e o "Próximo" do `STATE.md`, que foram
refeitos. Em resumo: o fork `rx580` (abdellahgh01) **desenha o mundo nesta mesma placa**, e lá os `0x887A0006` eram TDR
(submissões de mais de 2 s), resolvidos com `TdrDelay=10`: é o primeiro teste da frente 1, e só o usuário pode fazê-lo
(registro, admin, reiniciar). Para a frente 2, o nvidia PR #2538 abre a memória do título no lugar por uma view nossa da
seção, sem fazer as seções committed. A sonda estendida (`inplace::tests::card_probe`, item 35 do STATE) confirmou
na RX 580 que esse caminho abre, e `VICTORY_INPLACE_VIEW=1` (item 36) já o usa, pelas regiões do `port.rs`; falta medir no
jogo. Ao passar um comando ao usuário, escreva o caminho real da cópia (está no histórico do PowerShell dele), não um
modelo: o lote das 22:39 recebeu o modelo literal e não rodou nada (o `batch.ps1` agora recusa um exe que não existe).

## Madrugada de 2026-12-01 (o mesmo agente, com o usuário dormindo)

Leia antes das frentes abaixo, que ficaram em parte superadas. Detalhes em `STATE.md` (itens 34–41), `DECISIONS.md`
(D-030 a D-034) e `MEASUREMENTS.md` (seções do topo).

- **Perfil low novo:** seções de 256 MiB (D-030) e `VICTORY_WC_NO_BACK=1` (D-031). Lote de 16 rodadas: ~3,8 fps no mundo,
  pico de 4,43 (era 3,2). O usuário pôs `TdrDelay=10`/`TdrDdiDelay=10` no registro; o passe que trava ainda trava às vezes.
- **"Sem cópia" fechado no Windows** (D-032): a memória de view do título são páginas soltas de 64 KiB.
- **Nenhum pipeline usado é recusado na RX 580** (D-033, D-034; eram 407). Use `victory warm --used` para medir isso sem o
  jogo: ele imprime cada pipeline sem pipeline do host, e `warm --these <n>` com `VICTORY_D3D12_DEBUG=1` diz o motivo.
- **Regra do cache de traduções:** uma rodada serve traduções de builds anteriores do tradutor. Uma correção do tradutor
  só chega ao jogo se mudar a chave (`host_settings`, a lista fixa de switches em `shader_cache.rs`) ou depois de
  `victory shaders <shaders.rpf> <exe> <XboxBvhBuilder.dll>` (que sempre retraduz e não executa o título).
- Switches novos, desligados, no lote da manhã: `VICTORY_BVH_SKIP`, `VICTORY_TARGETS_SIMULTANEOUS` (alvos sem compressão,
  para o passe que trava) e `VICTORY_WAVE_WIDE=0` (a volta do D-033/D-034).
- **Manhã de 2026-12-01: a cena 3D aparece** (o pátio da prisão ao pôr do sol), com o passe `c3878e7eee5ae6e5` pulado. A
  tela preta vinha do pós-processamento recusado (D-034); o passe é outro efeito. As rodadas da manhã fazem ~1 fps porque
  o cache de shaders da AMD está cheio desde 30/11 21:13 e cada rodada compila tudo: o usuário precisa redefinir o cache
  no AMD Software (o agente apagou o que pôde; os arquivos grandes estavam presos).
- Ao passar comandos ao usuário, use o caminho real da cópia do jogo (está no histórico do PowerShell dele), nunca um modelo.

## Frentes abertas, em ordem

O usuário ainda não escolheu entre 1 e 2 (a última pergunta da sessão).

1. **Devolver a imagem 3D: o pixel shader `c3878e7eee5ae6e5`** (vertex `b95600c5598bb116`; extraídos e traduzidos em
   `D:\gtavilow-data\suspect`, fora do repo). Um triângulo de tela cheia que lê pelo heap: textura 1×1 (views posicionadas,
   +8 e +32), BC7 4096×512 posicionada (+16), render target 1920×1080 R11G11B10 (+24), CBV de 448 B (+160), e samplers
   pelo heap (linha 25 `.y`/`.z` do CBV). **Descartados:** o vertex shader (com um pixel shader mínimo nada trava), o
   sampler (slots 5 e 0, válidos, dentro dos 128 do heap), o alvo ser a textura lida (o alvo é f24, a lida é f26), falta de
   heap de samplers. **Sobram as texturas**, a primeira suspeita sendo o render target R11G11B10 lido pelo índice do heap:
   texturas lidas assim não passam pelas transições de estado da camada (comentário em `host.rs`, "directly indexed
   textures are not transitioned"), e na AMD um alvo comprimido (DCC) lido sem descompressão é suspeito clássico. Ideias:
   (a) gravar um quadro com o passe (`VICTORY_RECORD`, `VICTORY_RECORD_AT=f3000`; `docs/replay.md`) e testar no
   `victory replay`, o que exige o `play.ps1` aceitar um valor curto e montar o caminho (o plano não aceita `\`); (b) um
   switch de diagnóstico que faça a transição dessa textura, ou crie render targets com
   `D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS` (sem compressão na AMD). A GBV (`VICTORY_D3D12_GBV`) é lenta demais para
   chegar no passe. O `VICTORY_DRAW_NOTE=<hash>` registra argumentos, leituras, heaps, alvos, constant buffers e slots.
2. **"Sem cópia" para valer** (o caminho do VKtory e do comentário do Reddit, D-014): criar as seções do `xmem`
   (`crates/victory-hle/src/modules/xmem.rs`) committed, para o `inplace.rs` abri-las. Cuidado: com o heap aberto o título
   não pode proteger nem descommitar páginas dentro dele, e o commit total sobe de uma vez (há 24–33 GB livres de commit).
   Onde cada tipo de memória deve morar está na tabela do VKtory (`FONTES.md`): `0x801` só GPU → VRAM; `0x2404` WC →
   VRAM ou RAM WC; cacheada → RAM. A CPU nunca deve ler VRAM nem RAM WC. Tudo na RAM dava ~10 fps para ele.
   `VICTORY_PORT_CONSTANTS` (port #1) assume uma seção só; com `VICTORY_SECTION_MB=16` pode não valer.
3. **Portes pendentes** (em `FONTES.md`): xmem PR #1 `VICTORY_BORROW_RECORDING` (as ~730 listas do título só seguram uma
   lista do host enquanto gravam; resolveu perda de device por memória compartilhada no Windows com AMD) e PR #3
   `VICTORY_LIST_RESETS_MOST`; AMD-UM `FINE_TAKE`, `KEPT_SWEEP=120`, `ROOT_REACH_KB=1024`; foxhound `TEXTURES_IN_PC`,
   `BURY_ASIDE`, `PLANE_SAME`, `FAULT_ASK`/`PLANE_PIN`, `DSTORAGE_PRIORITY`, `SAMPLER_ORDER`. Revisar o tradutor de
   shaders do VKtory (`crates/victory-shader`, 36 arquivos, ~5 mil linhas diferentes, histórico achatado).
4. **Repositório público e release** (o usuário quer compartilhar): antes de abrir, 65 commits têm o e-mail pessoal do
   usuário como autor, e 3 commits antigos têm o caminho da cópia do jogo com um nome de pasta que não pode ficar público
   (já tirado da árvore atual). Recomendação dada: um repositório público novo, com um commit só e os créditos no README
   (como o foxhound fez), mantendo o ViLowka privado; o README ainda é o do fork 7900XTX. Um release teria de levar o build
   diag (o pulo do passe só existe nele) e nenhum arquivo da Microsoft (o Agility cada um baixa). Esperar a imagem 3D voltar.

## Achados desta sessão que poupam tempo

- O teto real é a memória compartilhada com a placa (metade da RAM, 7,46 GB): passar dela dá `0x8007000E`/`0x80004005` no
  Close de uma lista. As cópias do host não são write-combined (verificado). Fixar o pool de listas ociosas causa OOM.
- O `fox-k` caiu de fps porque o usuário mexeu no jogo; rodadas com interação não servem de comparação.
- "window closed" no log é o usuário fechando a janela, não queda; o aviso do slot `0xb8` da fila vem do desligamento.
- `VICTORY_INPLACE_PROBE`, `VICTORY_DRAW_NOTE`, `VICTORY_STUB_PIXEL`, `VICTORY_SKIP_PIPELINES` e `VICTORY_MEMWATCH` são
  os instrumentos que mais renderam. O memwatch tem `preludes_alive` e `preludes_kept` desde D-029.
- O Reddit não abre no navegador do app (bloqueio de segurança dele); peça ao usuário para colar o texto.
