# Estado atual

> **01/01, 00:30: a v0.4.1 do VIN_DE_10** (o usuário pediu às 23:05 de 31/12): as bocas (D-112) e a pintura da roupa (D-113), código da `d81ff4673`. O zip rodou 40 min como sai, 0 erros, placa certa,
> mesmos quadros da v0.4.0 (`rel41`, MEASUREMENTS). Testes do CI verdes aqui e no GitHub. Vai sem `VICTORY_DSTORAGE_LOAD` (não provada) e com o uniforme no banco da praia por ~1 s anotado.
> **Achados no caminho:** 1 pintura de roupa errada em ~7 mil ainda passa (conserto de uma linha escrito em `draw.rs`, sem compilar nem medir); S70, desenho por mesh que não pinta nada com
> vários testes na placa, igual na v0.4.0. **Às 06:05:** `lod1-k` a `lod12-k` e `prv10-k` (`$TEMP/go52.sh`, rearmada às 23:18 a pedido do usuário).

> **31/12, 21:48: a versão de jogo do usuário (`target\diag`) é a next249 (`d81ff4673`: bocas e pintura da roupa), 16 min e 18 aberturas sem erro.** Uniforme na lanchonete (S69): 0 em 16
> nessa versão; no banco da praia ele ainda aparece por 1 a 2 s em metade das aberturas, porque os leitores do disco ficam sem processador na entrada da cena. Conserto escrito e **não provado**:
> `VICTORY_DSTORAGE_LOAD=n` (desligada; next250, testes ok). **De dia:** `lod1-k` a `lod12-k` e `prv10-k` (`$TEMP/go52.sh`). **Espera o usuário:** o sim para a v0.4.1 pública.

> **31/12, 20:00: a pintura da roupa não sai mais com a textura de outra (S46, D-113, `VICTORY_BAKE_SOURCES`).** Contado em 15 aberturas alternadas: 3 a 9 pinturas erradas
> sem, 0 com. O conserto das bocas não custa quadros que se vejam (`hal1` a `hal4-k`). O uniforme da prisão na lanchonete (S69) é a carga que chega tarde, não as bocas: falta
> ver quem tira o processador dos leitores na entrada da cena (família da S14). **Falta:** a passada com a TV ligada que fecha a regra dos leitores (`prv9-k` não valeu: TV desligada), trocar o
> `target\diag` do usuário pela versão nova, e a v0.4.1 pública, que espera o sim do usuário. A trava com quadros gerados (S65) não voltou em ~6 h.

> **31/12, 17:00: as bocas se mexem (S68, D-112).** O usuário viu que nenhum personagem mexia a boca; era o tradutor, que zerava os números de 16 bits da
> rede do rosto. Consertado e visto no jogo (`a2312e3ee`); falta medir o custo e levar para a versão pública. **Oito rodadas de 12 contra 4 leitores do
> disco:** 4 leitores melhores em 12 de 12 pares; falta uma passada para a regra (`prv9-k`). **Abertas:** a trava com quadros gerados (S65) e o jogo parado na
> entrada (S67), que não voltaram em ~4 h; roupa errada na abertura (S69) e textura de outra roupa (S46, caso novo).

> **31/12, 09:35: a v0.4.0 está publicada** (release com o zip, tag no `e8bb77f` do VIN_DE_10; o zip baixado da página tem o SHA-256 das notas). A geração de quadros vai
> desligada e como experimental, porque **a placa travou às 09:19 na `rdf5-k`, com ela ligada (S65, causa ainda não achada)**. Desde 28/12: 9,5 h sem ela e nenhuma trava, 18,6 h
> com ela e uma. O usuário liberou provocar a trava ("Pode provocar", 31/12). **Agora:** marcas da placa na nossa lista do fim do quadro (`VICTORY_MARKS=own`) e repetir os
> quadros guardados sem o jogo, com e sem os passes 11 a 13. **Aberto:** 20 quadros reais com a geração ligada (hoje 17 a 19, 14 na loja), as paradas a caminho da loja e na
> chegada (S14; falta uma rodada que valha para decidir os 4 leitores), as mãos nas paradas longas (S61).

> **28/12, 18:55: resultado das três rodadas da next214 (otimizada da `87c2dae68`).** Sem trava, placa certa. **O conserto do cabelo (D-101) não resolve no jogo:**
> 7 estouros com ele e 7 sem. **Quadros reais: 19,2 na cela e no corredor, 12,7 na chegada à loja, 15,5 na loja:** os 20 não estão seguros. O que falta
> para a meta: tirar ~15 ms da thread que envia na loja e o buraco da chegada (S14).

> **28/12, 17:46: meta nova do usuário (D-105): 20 quadros reais estáveis e 30 na tela pela geração de quadros (`VICTORY_STEADY=30`), com folga e
> extremamente estável.** Os 30 reais saem da frente. Cota da semana dividida por dia: parar em 73 % (28/12), 86 % (29/12) e 99 % (30/12). Atenção: as
> passadas de hoje (`al7-k` a `al9-k`, versão rápida, com gravação de tela e medidores) fizeram **14 a 15 reais**, não 20; o número certo da versão
> otimizada sem medidor sai da `fp1-k` (next214). A geração fica para a parte do dia em que o usuário pode reiniciar.

> **28/12, 10:25: parado a pedido do usuário.** Sol vermelho da loja: causa provada e consertada (D-102; 0 em 4 passadas de 25 min). Sala que some por um
> quadro (S38): conserto provável (D-104; 0 em duas passadas da versão nova, 4 em duas da antiga). Sobra um triângulo de parede por um quadro, 1 vez em ~22
> min de loja. A placa não travou em nenhuma passada. Build: next213. Falta: a prova do cabelo no jogo (S51), a passada de 40 min da versão
> otimizada, trocar a `target\diag` do usuário, e o login dele no GitHub para enviar. Onde retomar: o começo do `HANDOFF.md`.

> **28/12, 06:20: o cabelo da Lúcia que estoura (S51) tem causa e conserto** (commit local `7888251d3`, next203): o cálculo do cabelo de um personagem
> lia o trecho que o de outro estava gravando; agora lê de uma cópia (D-101). Provado no quadro gravado (199 de 199 repetições diferentes; 0 de 59 com
> espera), **falta a prova no jogo** (régua: 5 estouros em 442 s sem ele). O `play.ps1` passou para os ajustes em que a trava foi provada resolvida
> (D-100). Na cela, 0 defeitos de um quadro em ~2.100 quadros parados fora o cabelo. Braço do guarda (S46): 4 passadas certas de 5.
> A next203 também mexe em quem mostra as vagas (`VICTORY_SHOW_AT_LANDING`): só roda com o usuário podendo reiniciar.

> **28/12, 04:35: três defeitos de imagem com causa e conserto** (next197). Malhas em facetas (S47): cortina lisa no jogo (D-097). Cena preta na
> primeira rodada depois de uma versão nova (S49): a tabela de luz desenhada uma vez só se perdia; provado com o cache da placa vazio (D-098). Braço
> do guarda colorido (S46): a textura das pinturas do personagem mostrava bytes de outra (D-099); contar 5 passadas certas antes de dar por
> resolvido (1 até aqui). Falta o mesmo de antes: a prova da trava nos ajustes do `play.ps1`, com o usuário podendo reiniciar.

> **28/12, 03:20: a trava da placa não voltou em 120 minutos de jogo** (`due1`, `lim2`, `lim3`: 114 mil quadros, placa certa antes e depois), com
> os blocos de textura ligados (D-095 e D-096, commit `d350af22b`). **Falta provar nos ajustes do `play.ps1`**, que usa os blocos desligados: só
> quando o usuário puder reiniciar o PC. A repetição do quadro gravado voltou a servir (54,5 dB). As malhas em facetas (S47) têm causa e conserto
> no tradutor (versão 7): 105 programas interpolavam a normal como um valor só por triângulo; provado na repetição, falta ver no jogo.

> **27/12, 18:37: a placa ainda trava em jogo normal com todas as proteções** (`pcb1-k` 18:23 e `pca2-k` 18:26; voltou sozinha nas duas, placa
> certa). As travas com proteção param todas no mesmo envio (tipo C na `SUSPEITAS.md`): outra causa, aberta. As duas brechas de 26/12 não eram
> o resto. Próximo: `nwr1..4` (next180, `VICTORY_WAIT_RESIDENT=1`, `VICTORY_BURY_LAG=24`), com fotos do corredor para a S46. **Nada roda até o
> usuário dizer se a placa pode ficar presa hoje.** Commit local `a92bba5cb`. Onde retomar: o começo do `HANDOFF.md`.

> **26/12, 21:08:** a prioridade é a trava da placa (S42). Causa principal achada e protegida (D-094, commit `d117dc891`, só neste PC): o aviso
> adiantado deixava o jogo trocar descritores que a placa ainda lia. Sobra uma trava rara (1 em 9 com o provocador); duas brechas lidas no código
> estão com o conserto escrito, por provar. A v0.3.0 publicada tem a causa sem a proteção. Onde retomar: o começo do `HANDOFF.md`.

> **25/12, 03:00:** a geração de quadros rodou no jogo e segura 30 por segundo na tela do corredor à loja (`std5-k`, 17 min), a partir de 16
> a 22 reais. A espera das texturas na chegada ao escritório foi resolvida (`VICTORY_TEXTURE_POOL=1`); sobra a falta de RAM. A placa travou
> às 01:58 (S42) e espera o PC ser desligado e ligado. Onde retomar: o começo do `HANDOFF.md`.

> **24/12, 20:20:** a geração de quadros está no programa atrás de `VICTORY_STEADY=30` e segura 30 por segundo num ensaio sem o jogo (de
> 19,94 e de 12,16 quadros por segundo). **Ainda não rodou no jogo:** a placa voltou a errar pixels (S43) e espera o usuário reiniciar o driver
> ou o PC. Onde retomar: o começo do `HANDOFF.md`.

> **24/12, 11:50:** os personagens que estouravam na loja estão consertados e provados (D-092). As malhas custam 4,9 ms a menos de placa
> (`VICTORY_MESH_BY_ELEMENT`, imagem por conferir). A placa errou pixels das 10:55 às 12:57 (S43) e
> voltou ao normal com o PC desligado e ligado. Onde retomar: o começo do `HANDOFF.md`.

> **24/12, 07:00:** parado a pedido do usuário. A cela não pisca mais (S38, provado, falta enviar); na loja o motivo dos polígonos
> foi achado e o conserto ainda não foi escrito. Onde retomar: o começo do `HANDOFF.md`.

> **23/12, 19:36:** parado pelo limite de uso no meio da S38/S39 (pedaços que somem por um quadro). Onde retomar:
> o começo do `HANDOFF.md`. O que abaixo diz "parado a pedido do usuário" é de antes.

_Atualizado em 2026-12-23, 15:55 (D-084 a D-086: 20,5–21 fps parado, ~18 andando; D-087 e D-088: texturas pretas e polígonos de lixo; v0.3.0 do VIN_DE_10 publicada em 23/12, 00:10, sem nenhuma delas)._

**Agora:** parado a pedido do usuário (23/12, 15:55), que vai usar o PC. O buraco no rosto (S35b) tem causa e correção
(`VICTORY_COPY_RECORDS=1`, fora do perfil até medir o custo); os polígonos de lixo e os quadros pretos (S35a, S36) seguem abertos, com
uma correção escrita e ainda não rodada (`VICTORY_SLOTS_LATER=1`). Depois disso, rumo aos 30 fps, sem mexer em pedestres e trânsito; a
estabilidade (troca de região, S14) vem depois dos 30 travados. Como retomar: [HANDOFF.md](HANDOFF.md), primeira seção. Suspeitas e
passos em [SUSPEITAS.md](SUSPEITAS.md).

**Branch de trabalho:** `fase/1-unificacao`. Build diag atual: o da ponta (item 69), tradutor versão 5, chave padrão aquecida em 08/12.
**Fases:** 0 fechada (repo privado no ar: LOUMERIM/ViLowka) · 1 em boa parte feita · 2 com a telemetria pronta ·
**3 em andamento: primeiras rodadas do jogo feitas pelo usuário; defeitos do fallback de mesh corrigidos.**

## Rodadas do jogo (desde 2026-12-01 o agente também roda, nunca junto com um lote do usuário)
1. Sem Agility (pasta da sandbox, D-013): crash do título em `+0xb5a5f8` após 186 frames.
2. Com Agility: ~23 fps por 2m45s (intro/menu) e, ao carregar o mundo, "host command list did not close
   (0x80070057)", a mesma falha do #458 (RX 5700).
3. Com `-D3D12Debug`: a debug layer nomeou os defeitos (ver MEASUREMENTS.md). Corrigidos e testados na RX 580:
   - `790add83`: bindings do compute do fallback gravados no lado gráfico (era o comando fatal)
   - `6d02156c`: sampler space do #459 recusava 101 pipelines (fallback e vertex/pixel comuns)
   - `97ff4a46`: saídas do fallback em heap DEFAULT por lista, com barriers certas (+ teste)
   - `7e3cb6d9`: teste instável do `descriptor` corrigido
   - CI: 1146 ok (padrão) · 1207 ok (diag serial), clippy limpo nos dois modos
4. 11:25 e 11:30 (`5508639f`, com `-D3D12Debug`): **o "did not close" sumiu** e o jogo entra na carga do mundo.
   Depois cai sempre no mesmo ponto: escrita em 0x0 em `+0x23cf683`, ~15 s depois que a carga começa (determinístico,
   sem registro no upstream). Ver MEASUREMENTS.md.

5. Depois das rodadas (sem jogo, pelo Claude):
   - **O crash `+0x23cf683` é o watchdog de 30 s do título**, disparado porque a carga do mundo travou por 30 s.
     O perfil low agora mantém o sinal de vida com `VICTORY_POKE=71b6331:01` (ver MEASUREMENTS.md).
   - **Fallback de barycentrics** (depois da nvidia #1146): sem suporte na placa, i = j = 1/3 e vértice provocante.
     O doctor confirma que a RX 580 não tem barycentrics nem Resizable BAR.
   - **Memória write-combined** importada do fork NVIDIA (`50c15a14`), desligada: `VICTORY_WC_NO_BACK=1` (experimento).
     O `VICTORY_WC_BAR` não serve para nós, porque exige Resizable BAR.
   - Reserva de render targets de 3072 para 1536 MB no perfil low (nvidia #196).
   - Repositório privado: github.com/LOUMERIM/ViLowka (remoto `vilowka`; `main`, `fase/0`, `fase/1`).

6. 12:29 (`82376a34`, sem debug): **o watchdog não matou mais** e o fallback de barycentrics funcionou (106 → 9 recusas
   no fallback de mesh). A carga do mundo seguiu por 7 min, até a RAM compartilhada com a placa passar do teto de 7,46 GB
   (janelas 3,48 GB): `0x8007000E` em uploads, fim aos 9m48s.
   - Correção: janelas na VRAM com a memória do título como lado de CPU (`VICTORY_WINDOW_IN_TITLE`, D-016), com teste.
     O `VICTORY_WINDOW_PLAIN` do perfil não fazia nada sem `VICTORY_CARD_WINDOWS_MB`.

7. 13:01 (`4f3e47e4`): **sem falha de memória e vivo aos 20 min**; 1,82 GB de janelas na VRAM. Ainda travado por
   paginação: 20,4 GB privados, dos quais **10,2 GB eram write-combined**, com 1818 listas vivas (allocators que não
   devolvem o pico). Correção: `VICTORY_ALLOCATOR_TRIM=1` no perfil low.
   - O usuário trouxe o **GDK de out/2026**, extraído (não instalado) em `D:\gtavilow-data\gdk`. O `xmem.h` mostrou os
     flags de banda que o jogo declara por bloco (ótima para GPU, padrão, CPU). Ver MEMORIA-UNIFICADA.md e FONTES.md.

8. 13:39 (`f8816d90`): o trim de allocators **não reduziu nada** (9086 trocas, write-combined em 11,2 GB) e saiu do
   perfil. O `scripts\wsmap.ps1` (novo) mostrou que **4,7 GB da RAM são páginas write-combined nossas** (uploads) e só
   0,36 GB são memória do jogo, despejada pelo Windows. Na carga foram feitos 14,2 GB de buffers de upload.

9. 15:28 (`5da7eb25`): o log de quem cria uploads respondeu. **O staging de cada textura** (`texture.rs:1944`) foi
   12 820 buffers e 4,7 GB em 6 min, porque o `VICTORY_TEXTURE_POOL=0` do `-LowMemory` desligava também o pool de staging.
   O wsmap mostrou o write-combined em 153 blocos de 32 MB do driver (4,5 GB). Correção: `VICTORY_STAGING_POOL=1` no
   perfil low (D-019). O segundo da fila é a memória de envio (`send.rs:169`, 12 buffers e 2,4 GB).

10. 16:01 (`293fc69a`): o staging por textura sumiu (28 blocos de 64 MB), mas a carga travou igual. Os blocos
    write-combined de 32 MB são memória interna do driver (comandos PM4 e shaders, lidos por amostra). A conta da RAM só
    fecha com a **memória do PC compartilhada com a placa (6,5–6,9 GB)**, que o wsmap não vê: a VRAM estava cheia com 3,0 GB
    de texturas e 6,8 GB de texturas ainda na fila. Correção: `VICTORY_TEXTURE_MAX=512` no perfil low (D-020).

11. 16:23 (`50930713`): o limite de 512 nas texturas não mudou nada (3,06 GB, as texturas já são pequenas) e saiu.
    A memória de envio não dobra mais acima de 64 MB (fazia buffers de 512 MB e 1 GB). **Suspeito novo: as listas vivas**,
    ~800 no menu e ~1 700 na carga, junto com o write-combined (2,2 → 10 GB) e quase nunca ociosas.

12. 16:42 (`b97fe3d7`): wsmap no menu (824 listas, 39 blocos de 32 MB do driver, 1,2 GB) e na carga (1 627 listas,
    189 blocos, 5,5 GB). As listas que rodaram esperam 64 submissões antes de voltar ao pool: `VICTORY_BURY_LAG=16` no
    perfil low (D-021). A carga anda a ~7,5 s por frame, com ~140 mil page faults por frame (memória do jogo despejada).

13. 18:16 (`b97fe3d7` + bury lag 16): listas 688 no menu e ~1 250 na carga (eram 824 e 1 627), sem perda de device. **Os
    blocos de 32 MB do driver não caíram** (196): o write-combined sobe com os nossos uploads (staging de 2 GB num segundo aos
    105 s, cópias e janelas de 3,3 GB aos 120 s), não com as listas. ~400 mil page faults por frame, ~7 s por frame.
    `VICTORY_LIST_HOST_LATE=1` (D-022): listas nossas sem lista do host parada entre um envio e o reset seguinte.

14. Sem rodada: portado do ProjectLeonida/mandy `VICTORY_SECTION_MB=16` (D-023), com a junção de placeholders. A issue
    #2578 deles (GTX 1660 SUPER 6 GB, 24 GB) faz 6 fps no mundo com working set de 15,9 GB: 16 GB é apertado lá também.

15. 19:56 (`dcc03a34`): **as seções de 16 MiB funcionaram.** Na carga, kernel por frame 1–3 s (era 4–19 s), page faults
    50–160 mil (eram 200–700 mil), carga 2,2× mais rápida, uma janela de 10 fps. Listas 1 000–1 100 (eram 1 200–1 300). O WC
    ficou em ~9,7 GB e sobe junto com as cópias do host e as janelas, não com os nossos uploads.

16. 20:16 (`3f94da05`): **as cópias do host não são WC** (16 384 buffers, 8,4 GB, proteção 0x4). Dos ~9,7 GB de WC, ~4 GB são
    nossos (staging, envio, chunks das listas) e **5,4 GB são blocos de 32 MB do driver**, que crescem quando as janelas e as
    cópias vão para a VRAM. A GPU travou aos 14 min (`887A0006`, numa barreira): o bury lag volta a 64.

17. 20:40: rodada inválida. A RX 580 ficou com erro 31 no Windows (`CM_PROB_FAILED_ADD`, o driver não carregou) depois do
    travamento das 20:16, e o jogo caiu no "Microsoft Basic Render Driver". Reiniciar o PC antes de rodar de novo.

18. 20:53 (`5036360c`, depois de reiniciar o PC): a RX 580 voltou. **A GPU travou de novo, no mesmo draw** (mesma barreira,
    mesmos pipelines), agora com o bury lag em 64: o suspeito é o pipeline vertex `b95600c5598bb116` + pixel
    `c3878e7eee5ae6e5`, novo nessa cena. Os blocos de 32 MB do driver são 89 % zeros (chunks de comando reservados). As listas
    tardias dobraram o rodízio de listas: saem, e o pool de ociosas fica fixo em 512 (D-024).

19. 21:20 (`e6e65a7b`): o pool fixo em 512 estourou a memória compartilhada (7 708 de 7 463 MB) e uma lista não fechou por
    falta de memória (`0x8007000E`) aos 3 min. Revertido: o perfil volta ao das 19:56 (seções e staging no pool). O teste do
    shader pulado ficou inconclusivo.

20. 21:32 (`dc7ede4f`): sem memória de novo, agora com o pool no padrão: o bury lag em 64 deixa ~1 740 listas vivas e a
    memória compartilhada passa do orçamento. **O bury lag volta a 16** no perfil. Com o shader `c3878e7eee5ae6e5` pulado, o
    jogo seguiu 158 s depois da estreia dele sem travar a GPU (antes, 47–95 s). Lote criado (D-025).

21. Lote, 21:58 (`skip-c3878`): com o pixel shader `c3878e7eee5ae6e5` pulado, **9 min depois da estreia dele sem travar a
    GPU** e sem faltar memória (compartilhada 6,5–6,96 de 7,46 GB). A carga ainda anda a 0,6–1,3 fps aos 10 min. Seguem no
    lote `base`, `skip-b956` e três testes de memória com o shader pulado.

22. Lote, 22:11–22:48: `base` ficou no menu (Enter cedo demais); `skip-b956` e `book-k` passaram de 8 min depois da estreia do
    pipeline suspeito sem travar. Os dois shaders, extraídos e traduzidos fora do repo, validam e não têm laço: o travamento
    deve ser o draw (argumentos) ou o `pos1` lido como distâncias de corte. `VICTORY_DRAW_NOTE` registra os argumentos.

23. Lote, 23:03–00:11: **envio guardado em 0** (`VICTORY_SEND_SPARE_MB=0`, D-026): a carga anda ~2× (773 e 756 frames em 8 min,
    contra 291–446 com 768) e o pico da memória compartilhada cai ~0,7 GB. Pool de listas em 96 esgota a memória; staging de
    32 MB não muda nada. A `base-k` travou de novo no draw suspeito: um triângulo de tela cheia (3 vértices, 1 instância),
    sem page fault. Próximo teste: o pixel shader trocado por um mínimo (`VICTORY_STUB_PIXEL`).

24. Lote, 00:25: com o pixel shader do draw suspeito trocado por um mínimo, nada travou: **o culpado é o pixel shader
    `c3878e7eee5ae6e5`**, que lê três texturas, um constant buffer e um sampler do heap por índices calculados. Próximo: ver o
    que esses slots guardam quando o draw roda (`note-reads-k`).

25. Lote, 00:41–00:57: linha de base nova com o perfil completo (790 frames em 8 min de carga). A `note-reads-k` mostrou o que o
    pixel shader culpado lê (três texturas de tipos coerentes e um constant buffer); faltam os dois samplers do heap. O
    passe é pulado no perfil low até a correção (D-027).

26. Lote, 00:59–02:08: **bury lag 8** dá ~35 % a mais na carga (1 107 e 1 089 frames em 8 min, contra 790 e 820) sem perda de
    device: vai para o perfil (D-028). Seções de 4 MiB ficam na variação; 2 MiB acabou numa lista que não fechou.

27. Fim do lote da madrugada (21 rodadas, 21:58–02:45): o perfil low ficou com seções de 16 MiB, bury lag 8, nenhum envio
    guardado e o passe de tela cheia que trava pulado. **A carga anda 1 180 frames nos primeiros 8 min (no começo da noite,
    291–446)**, com pico de 6,40 GB de memória compartilhada e trechos a 8 fps aos 12 min. Nenhuma perda de device nas
    rodadas com o passe pulado.

28. Rodada longa (18:51, `long30-k`, fechada pelo usuário aos 16,6 min): nenhuma perda de device; do minuto 6 ao 16 a carga
    fica plana em 2,5–3,3 fps, com a memória parada (compartilhada ~6,0 GB, sem vazamento) e a VRAM cheia (7,2 de 7,37 GB,
    texturas esperando espaço). O frame de ~330 ms é trabalho nosso espalhado (listas, heap, cópias de volta).

29. Portados do foxhound, ligados por padrão (D-029): o pool de preludes (`VICTORY_PRELUDE_POOL`) e o "sem espaço" com a VRAM
    a 256 MB do orçamento (`VICTORY_ROOM_REAL`). Testes e clippy passam; o build diag é de 19:49. **Falta medir no jogo**: o
    lote tem `fox-k`, `fox-k2` (os dois ligados) e `fox-noroom-k` (só o pool), para comparar com `profile8-k` (1 180 frames em
    8 min, pico de 6,40 GB) e com a rodada longa (privada ~20,8 GB).

30. **O jogo chega ao mundo** (rodada `fox-k`, 19:50): a interface, o menu de pausa e as marcações aparecem, mas a cena 3D
    está preta porque o passe pulado (D-027) é o que a compõe na tela. Os ~3 fps planos depois do minuto 6 são de jogo. O
    pool de preludes funciona (111 feitos em vez de ~13 300; −0,9 GB de privada, −0,8 GB de compartilhada). O
    `VICTORY_DRAW_NOTE` agora registra também os heaps ligados no draw (há heap de samplers?) e os render targets.

31. Lotes de 20:12–21:34: o pool de preludes confirmado (−0,4 a −0,7 GB de compartilhada, fps na faixa). **A sonda diz que
    a RX 580 no Windows 10 lê e escreve a memória do título no lugar** (memória privada e seções committed; a seção
    reservada do pool de páginas é recusada). É o caminho "sem cópia" do comentário do Reddit e do VKtory, e o código já
    existe (`VICTORY_INPLACE`, `inplace.rs`). O passe que trava: há heap de samplers (128 slots) e o alvo não é a textura
    lida; a GBV é lenta demais para chegar nele.

32. `VICTORY_INPLACE=1` (21:37): 79 janelas (388 MB) no lugar, 1 016 de fora por serem memória de view (as seções do
    `xmem`, reservadas). Sem erro, fps na faixa. O próximo passo do "sem cópia" é fazer as seções committed.

33. O passe que trava (`note-cb-k2`): os dois samplers são os slots 5 e 0, válidos. A hipótese do sampler cai; sobram as
    texturas (o render target R11G11B10 lido pelo heap sem transição, e as views posicionadas 1×1 e BC7 4096×512).

34. Revisão das fontes (2026-11-30, noite; sem rodada): **o fork `abdellahgh01/VIctory-RX580` desenha o mundo na RX 580**
    (~0,5 s por quadro, 20 GB de RAM) e tem wave32 em host de 64 lanes; lá os `0x887A0006` eram TDR (submissões > 2 s) e
    sumiram com `TdrDelay=10`. O nvidia PR #2538 abre a memória do título no lugar por uma view nossa da seção. Novos
    remotos: `rx580` e `eikkapine` (victory-amd). Detalhes em FONTES.md.

35. Sonda na RX 580 sem o jogo (`inplace::tests::card_probe`): **uma seção reservada, como as do `xmem`, abre no lugar
    por uma view nossa** (`OpenExistingHeapFromAddress1` no trecho committed), e a placa lê e escreve com a view do título
    protegida ou desmapeada. A frente 2 não precisa mudar como as seções nascem. Lote novo: `base-k3`, seções de 64 e
    256 MB, `VICTORY_WC_NO_BACK=1` (duas rodadas cada) e, por último, o passe que trava com `TdrDelay=10`.

36. **`VICTORY_INPLACE_VIEW=1`** (com `VICTORY_INPLACE=1`; desligado por padrão): memória de view que é um trecho de uma
    seção vai para o lugar por um heap aberto numa view nossa do trecho, compartilhado por tudo que cai nele (as regiões do
    `port.rs`, que o renderer port 1 já usava só para o heap de 32 bits). As views nossas de regiões esquecidas agora são
    desmapeadas quando o último heap some: o Windows recusa antes (erro 87, medido na RX 580). Teste na placa:
    `card_view_memory_in_place_through_a_region`. O lote das 22:39 não rodou (o `-Exe` era o modelo da mensagem); o
    `batch.ps1` agora para se o exe não existe ou se o jogo não abre, sem marcar a entrada como feita.

37. Lote da madrugada de 2026-12-01 (16 rodadas): **seções de 256 MiB e `VICTORY_WC_NO_BACK=1` entram no perfil low**
    (D-030, D-031): média de ~1 244 quadros em 8 min e 3,78 fps no mundo nas três rodadas juntas, contra 1 070 e 3,16 da
    linha de base, com pico de 4,43 fps. O "no lugar" custa ~15–20 % e a memória de view não entra nele (D-032). O passe que
    trava, com `TdrDelay=10`: uma rodada de 9,5 min sem travar, a seguinte travou em 48 s (`887A0006`).
38. Sem rodada: `VICTORY_BVH_SKIP=1` (as três chamadas de gravação do `XboxBvhBuilder.dll` voltam na hora com o construtor
    desligado; victory-amd#58) e `VICTORY_TARGETS_SIMULTANEOUS=1` (render targets de cor sem compressão, para o passe que
    trava). Os dois desligados, com testes; no lote da manhã.

39. Sem rodada: **grupos compute wave32 de 32 threads rodam na RX 580** (D-033, padrão; `VICTORY_WAVE_WIDE=0` desliga),
    com o `v_readlane_b32` dando a volta na lane. Medido na placa: 13 dos 18 testes de GPU antes pulados rodam e acertam.
    Falta ver no jogo quantas das 385 recusas caem (entradas `p256wc-k` e `nowide-k`).

40. Sem rodada: **0 de 2 745 pipelines usados recusados na RX 580** (eram 407; D-034): grupos wave32 de várias ondas
    (`Pad`), rasterização conservadora e blending em alvo inteiro, portados do fork RX580. O cache de traduções ganhou a
    largura mínima da onda na chave: a primeira rodada retraduz tudo, a não ser que o cache seja preenchido antes com
    `victory shaders` (feito nesta madrugada, com `warm --used` e o `warm` de todos os pipelines). Um dos pipelines aceitos
    agora leva 148 s no compilador da AMD (`compute 39f0e9aeb156a61c`): já está no cache do driver.

41. Sem rodada: `VICTORY_POKE` escreve valores de até 8 bytes (antes, 1). Com ele, o lote testa segurar as opções de LOD do
    próprio título nos globais dele (victory-amd#58, endereços do ToLIManl/VIctory-Hydra para a 1.0.2.1, todos na `.data`):
    escala de LOD 0,35, corte de objetos pequenos 2,5, viés de LOD de veículos 0,5 (lá, ~25 % menos draws). Lote da manhã
    (10 rodadas, ~2 h): `p256wc-k`, `bvhskip-k`/`k2`, `simul-k`, `nowide-k`, `lod-k`/`k2` e, por último, as três que desenham
    o passe que trava (`c3878-new-k`, `simul-c3878-k`/`k2`).

42. **A cena 3D apareceu** (rodada `p256wc-k`, 2026-12-01 06:20; fotos do usuário: o pátio da prisão ao pôr do sol, a
    árvore, a dica "Aproxime-se de uma companheira de cela"), **com o passe `c3878e7eee5ae6e5` ainda pulado**: a tela preta
    vinha dos 385 programas compute recusados (o pós-processamento, D-034), não do passe. Mas as rodadas da manhã fazem
    ~1 fps: o jogo compila ~1 400 pipelines durante a rodada (~60 por minuto; ainda ~800 aos 12 min). O cache de shaders da
    AMD (`%LOCALAPPDATA%\AMD\DxcCache`) gravava os do jogo até 30/11 21:13, quando chegou a 1,69 GB, e parou: cheio. Os
    arquivos grandes (de outros jogos, de janeiro e abril) estão presos por algum programa; só o "Redefinir cache de
    shader" do AMD Software os apaga. Neste driver nem a biblioteca de pipelines evita a compilação: `warm --library`
    (novo) carregou 278 pipelines da biblioteca numa segunda passada em 190 s, o mesmo que compilá-los.

43. Lote da manhã (14 rodadas): a fila de compilação deixa tudo em ~1 fps; nada mais se mede assim. A lista que não
    fecha na introdução apareceu em 2 de 8 rodadas, sem culpado; o passe com `TdrDelay=10` trava em metade das rodadas
    (os alvos sem compressão não mudam isso). Ver MEASUREMENTS.

44. Revisão das fontes NVIDIA-Lite, lowtide-vi e foxhound-pascal (FONTES). Puxada por elas, a quebra da thread que envia
    nas rodadas da noite: a placa fica parada 280–350 ms por quadro atrás dela, e nos intervalos com a varredura (`sweep`,
    no máximo uma vez por segundo) a thread trabalha 250–420 ms a mais (uma vez 1,25 s). Suspeita: a amostra do memwatch
    (`-MemWatch 1` em todo lote), que percorre o espaço de endereços inteiro com `VirtualQuery` dentro da varredura.
    Feito: a amostra vai para uma thread própria (`VICTORY_MEMWATCH_ASIDE`, ligado; `=0` como antes) e cada passo da
    varredura é medido (linha "the sweep since the last line"). Se for isso, as medidas de fps dos lotes saíram mais
    baixas do que o jogo sem o memwatch. Fora do jogo, uma volta de `VirtualQuery` custa ~1,5 µs por região (40 000 views:
    61 ms): 100–200 ms por amostra no jogo, por estimativa.
45. **Com o Agility SDK 1.620.2, o driver da AMD não grava cache de shaders nenhum** (item 49: com o 1.618.5 grava; corrige a leitura de 01/12, que culpava a
    sandbox; FONTES, revisão de 03/12). Nem o `warm` do usuário, nem uma rodada inteira do jogo, nem um executável
    renomeado gravaram no `DxcCache` ou no `D3DSCache`. Sem o Agility o cache abre na hora, mas o Windows 10 recusa os
    pipelines (SM 6.6). `D3D12_FEATURE_SHADER_CACHE` com o Agility: `driver_managed` e nenhum cache automático do runtime
    (`0x13`); `ShaderCacheControl(ENABLE)` (modo de desenvolvedor ligado) dá `E_INVALIDARG`. Igual no driver novo
    (31.0.21927.6001, AMD Software instalado em 03/12, cache de shader "ligado" no registro). Na AMD a biblioteca de
    pipelines depende desse cache (jaxe #179): por isso o `warm --library` não poupava nada. O limite de travamento do
    `warm` foi de 180 para 600 s (o `0743af21…` leva 148 s sozinho).
46. **A amostra do memwatch fora da varredura: 2,4× o fps no mundo** (lote de 01/12, dois pares intercalados):
    `sweep-aside-k`/`k2` 1 107 e 1 021 quadros nos primeiros 8 min, 2,40 e 2,27 fps de 6 a 11 min; `sweep-inline-k`/`k2`
    (a amostra na varredura, como antes) 443 e 438, 0,95 e 0,95. Todo lote antes de 01/12 (sempre com `-MemWatch 1`)
    mediu o jogo 2,5× mais lento do que ele é. Mesmo na thread própria uma amostra leva ~1,5 s no mundo (as duas voltas:
    `HeapSummary` em todo heap e `VirtualQuery` no espaço de endereços, que segura o lock dele; nvidia `0e031c1e` achou o
    mesmo). Agora as duas voltas são feitas a cada 10 amostras (`VICTORY_MEMWATCH_DEEP`). O que sobrou na varredura é
    `resource::let_go_idle` (67 ms por linha, pico de 635 ms: com a placa acima da linha, ele percorre todas as texturas a
    cada segundo); foi para uma thread própria (port do nvidia `0b68e97e`, `VICTORY_SWEEP_THREAD=0` como antes).
47. **A lista que não fecha na introdução (0x80004005, item 43) vem sempre no quadro do primeiro uso de cinco
    pipelines compute** (`dc33a831…`, `6c4160ea…`, `13dfdd3b…`, `b68f0931…`, `95988cc1…`, os de `skip5`): 4 de 20 rodadas
    de 01–03/12 (`lod-k2`, `c3878-new-k`, `simul-c3878-k`, `tex-a-k` das 14:26), também no driver novo. Os cinco são
    usados pela primeira vez em quase toda rodada, então usá-los não basta; o intervalo entre os cinco primeiros usos
    (2–12 ms) não separa as que falham. A rodada com a camada de debug (`debug-close-k`) não falhou. Portado o `e2ace2d3`
    do nvidia, em que uma lista que não fecha é fechada vazia e o jogo segue: **na AMD não serve** (`agi618-k`, 05/12: o
    `Reset` + `Close` devolve o mesmo `0x80004005`); descartado. **A falha vem quando os cinco já estão prontos no
    quadro do primeiro uso** (sem o cache, raramente; com ele, 2 de 3 rodadas): o perfil low os pula (D-036) até a causa
    ser achada.
48. Pesquisas sobre as seis dúvidas de desempenho em [PESQUISAS.md](PESQUISAS.md): a fila de compilação (normalizar o
    estado, tratar a cauda à parte), as ferramentas (RGP/RGD não servem em Polaris; WPA e PIX servem), o diagnóstico de
    TDR e quantas rodadas cada A/B pede.
49. **O cache de shaders da AMD depende da versão do Agility (D-035).** Process Monitor (usuário como administrador, o
    `warm` sem): com o 1.620.2 o driver nem abre o `AMD\DxcCache`, e as duas sessões do `D3DSCache` que o runtime abre
    para ele (uma `VEN_1002&DEV_6FDF`) ficam com `.val` de 0 bytes. Fora do app do agente, igual. Teste de duas passadas
    (`.local\cache-outside.ps1`, 30 pipelines, cada passada num processo novo): 1.620.2 70 → 70 ms de mediana; **1.616.1
    88 → 4,2 ms**, o `DxcCache` de 0,09 para 3,3 MB; 1.618.5 lê o que o 1.616.1 gravou (3,8 ms) e grava os novos (60
    pipelines: 14 ms → 5,7 ms, 10 MB); o 1.620.2 não lê o que eles gravaram. O `play.ps1` agora passa por cima do 1.620+
    e usa o 1.618.5. **A/B intercalado no jogo (B A A B, os cinco compute da introdução pulados): 5,41 e 5,37 fps com o
    1.618.5 contra 2,14 e 2,94 com o 1.620.2**, a fila de pipelines em 0 contra ~1 000 aos 11 min. Agora a placa é o
    limite. Com o cache, os cinco compute da introdução ficam prontos a tempo e a lista que não fecha (item 47) mata
    2 de 3 rodadas: o perfil low os pula (D-036). Antes do A/B, `agi618-k2` (sem pular os cinco) fez 1,77 fps com a
    VRAM a 8 GB (MEASUREMENTS).
75. **A thread que envia: o `Present` pode custar ~10 % (10/12, noite; MEASUREMENTS).** Cronometrado agora na linha do relógio
    da placa. Em parte das rodadas ele leva ~14 ms por quadro (a placa ocupada o tempo todo), em outras ~0,2 ms; muda com o
    horário, não com os buffers. No corte 10,0–10,4 fps no estado lento contra 11,2–11,45 no rápido. Suspeita: o monitor
    ligado (composição do DWM). Dois switches, desligados: `VICTORY_SWAP_BUFFERS` (3: +1 % no estado lento) e
    `VICTORY_PRESENT_ASIDE=1` (o `Present` numa thread própria; neutro no estado rápido, falta o lento). As threads das
    listas (`bind_as` em 71 % delas) estão na cadeia do quadro.
74. **Os registradores pelo RGA não dão fps (10/12; MEASUREMENTS, D-051).** Uma causa da inflação achada: o que as
    cargas escalares do console trazem vira VGPR na tradução. Ler esses dwords da primeira lane, com uma análise de
    divergência que só deixa a leitura onde o valor é o mesmo em todas as lanes, tira 14–37 VGPRs de nove programas no
    RGA (gfx900). No jogo, oito rodadas alternadas: nenhum trecho muda, fps no ruído. Código fora (branch local
    `exp/sgpr-first`). O que o RGA mostra não vale para o driver da RX 580 sem uma rodada que confirme.
73. **Os rostos pretos acabaram (10/12; MEASUREMENTS, D-050).** Portados o nvidia `38b983ea2` (cxchhh: uma textura sem
    lugar é mostrada dos níveis pequenos, borrada, até crescer) e o lobomfz `c32962b0a` (Tim-van-Oudheusden: texturas
    pequenas encostadas numa página não se derrubam). O perfil low deixou os níveis sob demanda, que desligavam as
    cópias dos níveis guardados de que o porte precisa. Na cena do corredor e do refeitório, rostos, braços e o
    escritório aparecem texturizados; placa ~6,4 GB; nenhum erro. Revisão das fontes que o usuário trouxe (larpcity,
    victory-bogdy, MiniXS) em FONTES.

72. **Os rostos pretos eram a memória da placa (09/12; MEASUREMENTS).** Na cena do corredor a placa ia a 7,7–9,2 GB
    contra 7,37 e as texturas novas esperavam: o buffer de saída dos dispatches diretos de mesh era um por lista,
    crescido e mantido (359 deles, 3 GB, achados pelo livro com `VICTORY_BOOK=1`). Agora um só, compartilhado
    (`8c16cca0`): a placa fica em ~6,4 GB e o guarda aparece com a pele. Sobra a linha da fila de texturas (90 %): os
    braços da personagem ainda brancos e texturas que vêm e vão; 95 % dá mais texturas sem resolver; próximo, o porte
    do nvidia `38b983ea2` (níveis pequenos em vez de nada).

71. **O produto legacy simples dá +7 % e não mostra defeito nas imagens da cela (08/12, fim da tarde; MEASUREMENTS).**
    `=23` contra `=7`, mesmos saves e período: 10,00 contra 9,33 fps (três e quatro rodadas); os mesmos quadros
    capturados dos dois lados, sem pontos pretos nem clarões. **Ligado no perfil low por escolha do usuário (D-049)**; a
    forma exata volta com `-More @{VICTORY_GCN_FLOAT='7'}`. O `VICTORY_CAPTURE` agora cria a pasta; para comparar
    imagens, só as teclas do título. **Em 09/12 o usuário viu rostos pretos e objetos sem textura** (pessoas como
    silhuetas, um braço cinza): a cena seguinte da história, capturada também com a forma exata (`face7-k`), mostra o
    mesmo; não é da D-049 (Aberto). O `play.ps1` agora guarda os saves de antes de cada `VICTORY_SAVES_FROM` numa
    pasta por rodada (`D:\gtavilow-data\saves-last\<rodada>`, as 20 últimas): com uma cópia só, uma rodada começada
    duas vezes apagou o progresso do usuário (restaurado do ponto mais perto, a cena do guarda).

70. **O A/B limpo não acha ganho nas barreiras nem no `512416d9`, e o tradutor não tem corte exato grande no `39f0e9ae`
    nem no `22f49712` (08/12, tarde; MEASUREMENTS).** O A/B de 30 s tem um viés de 2–4 % entre os lados (o lado B
    sempre com a mediana ~9 ms maior): nada acima disso. O `39f0e9ae` (teto ~4 %) é forma de controle (casos de salto
    que recopiam escalares; 21 700 `v_readfirstlane`); os 45 desvios com código escalar tomados para a onda inteira tiram
    só 8 % das instruções (desfeito). O `22f49712` (teto ~8–10 %) é conta de verdade mais a forma exata do produto legacy
    (~27 %) e dos senos (~8 %): o que sobra é inexato.

69. **Os grupos de mesh são ondas sozinhas, o LOD não age na cela e a base anda com o PC (08/12, manhã; MEASUREMENTS,
    D-048).** No RGA (`victory mesh-compute` agora salva cada programa), os 11 programas de mesh mais pesados têm de 300 a
    7 000 instruções e rodam ~1,2 grupo por chamada: o tempo é a latência de cada onda (4 ciclos por instrução na GCN),
    feita de esperas de memória e do produto legacy (−23 % de instruções no maior com o produto simples, inexato). O
    produto legacy "domado" (ideia do `larp`: simples onde nenhum fator vem de divisão ou raiz) pega só 3–7 % das
    instruções; desfeito. Das fontes: o `VICTORY_LOD_SCALE` agora é segurado (o título o regravava ~40 s depois; `larp`
    `58a733cb`), mas na cela não muda nada (0,35 e 0,5 contra a base, mesmos draws); o `migrate` do save não perde mais um
    arquivo que outro programa segura (`larpamd` `126c1707`, ainda local: nenhuma rodada passa por ele). A base caiu
    para ~8,45 das 09:00 às 11:40 e voltou a ~9,35 ao meio-dia, com o mesmo exe e os mesmos saves: comparar só rodadas
    alternadas no mesmo período (D-048). Os A/B de barreiras e do `512416d9` desta manhã ficaram sem conclusão (rodaram
    com builds no PC).

68. **As rodadas que paravam depois dos termos eram o save, não as teclas (08/12, madrugada; MEASUREMENTS).** Cada
    contêiner de save guardava uma versão antiga vazia que não saía (`os error 32`): o `Player` desde 05/12 e o
    `SettingsProfileSettings` desde 07/12 16:37. O `current()` devolvia esse erro, e com isso o título não via os
    saves, todo save falhava e o início virou o de um perfil novo. A correção já existia (fxceless, `0438a1b7`, nas PRs
    253 e 307 do VIctory-NVIDIA): portada em `63b0c7f0`, com `27497dcf` por cima (cada passo que falha diz qual é e
    onde). No jogo os saves voltaram e **o início mudou**: tela-título aos ~55 s e o mundo aos ~115 s. As teclas do
    `batch.ps1` sobram, e o mundo aparece desenhado de outro jeito (provavelmente as configurações gravadas em 07/12).
    **fps no fluxo novo: 9,13 / 9,47 / 9,32 / 9,38 / 9,18**, o nível de antes; as seis rodadas chegaram ao mundo (D-047). Só se
    compara dentro do fluxo novo. Saves copiados em
    `D:\gtavilow-data\saves-backup-20261208-0430`. Em aberto: o que, no nosso processo, segura as pastas das
    versões antigas enquanto o jogo roda (elas ficam vazias, e o código as ignora).

67. **O produto legacy exato custa ~8 %, e não sobra forma mais barata (08/12, madrugada; MEASUREMENTS).** Com todo
    produto legacy como produto simples (`=23`, inexato), a base chega a 10,03–10,11 fps, contra 9,24–9,40. A forma de
    três operações (`NAN0`, `=39`, inexata) tira ~10 % das operações VALU dos dois maiores, mas põe operações
    escalares no lugar, e no jogo não muda nada (9,23–9,51). Fica desligada. Os fatores dos produtos exatos vêm de
    leituras de memória, mads, divisões e outros produtos: nada que se prove finito ou diferente de zero.

66. **As formas de float da GCN passam a ser padrão no perfil low (D-046): 8,7 → 9,35 fps (+7 %)** (08/12;
    MEASUREMENTS). `VICTORY_GCN_FLOAT=7`: `gcn7b-*` 9,40 / 9,38 / 9,24 / 9,38 fps contra 8,67–8,77 da base. Em 06/12
    não mudavam nada porque a placa passava o tempo no derrame do `7a071f90` e do `39f0e9ae`; agora os maiores são passes
    de conta pura. **Ainda 3 de 9 rodadas não chegaram ao mundo:** leram o save (passaram dos termos), mas pararam numa
    tela depois, com ~3 draws por quadro e sem a introdução. As próximas rodadas salvam quadros até o 6 000 para vê-la.

65. **O início do título mudou de novo (07/12, noite) e as rodadas ficaram no menu** (MEASUREMENTS). O primeiro lote
    das formas de float (`gcnf-*`, nove rodadas com as repetições) não passou dos menus: não era a mudança testada. A
    sequência nova é do usuário; quadros salvos de duas rodadas (`VICTORY_CAPTURE`) deram os tempos: seletor de conta,
    uma imagem, as páginas de configuração, "terminar de configurar?", avisos legais (três itens) e os termos (duas
    caixas e Confirmar), que não aceitam tecla antes de ~125 s. Com o novo `-Keys` do `batch.ps1`, `keys3-check-k` leu o
    save aos ~157 s, carregou o mundo aos ~190 s e fez 8,67 fps (o perfil padrão, nada pulado). **Se as rodadas voltarem a
    ficar no menu, suspeitar primeiro de telas novas.** Revisão das fontes da noite (FONTES): portado só o decodificador
    do `larpamd` (`v_nop` sem literal, `v_cmpx` em VOP3 escreve o EXEC; os 13 mais pesados traduzem igual).

64. **O perfil low não pula mais nenhum pipeline (D-045)** (07/12; MEASUREMENTS). Os cinco compute da introdução
    (D-036) foram desenhados em três rodadas da base (`noskip-base-k*`: 8,72 / 8,67 / 8,77 fps) e nas cinco de corte:
    as oito chegaram ao mundo, sem "did not close". **Próximo: as formas de float da GCN (`VICTORY_GCN_FLOAT=7`) de
    novo no jogo.** Em 06/12 não mudaram o fps, mas o tempo da placa ia para o derrame do `7a071f90` e do `39f0e9ae`;
    agora os maiores são passes de conta pura: no RGA o `22f49712` (9,6 ms, tela cheia, sem laço) cai de 5 920 para
    4 268 instruções (−28 %) e o `512416d9` de 22 936 para 20 523 (−11 %).

63. **O c3878 volta a ser desenhado no perfil low (D-044) e os stamps mostram para onde foi o ganho** (07/12;
    MEASUREMENTS). A/B alternado a 1920x1080: base 8,62 / 8,45 / 8,76 fps; c3878 desenhado 8,40 / 8,70 / 8,73 e um 6,45
    (com 145 draws a mais e a VRAM no orçamento, nunca visto com ele pulado). Nenhum travamento em nove rodadas que o
    desenharam. **Stamps por pipeline** (`stamps-limx-k` contra `stamps2-k` de 06/12, `.local\analysis\stamps.py`):
    `7a071f90` 18,4 → 2,0 ms por quadro, `39f0e9ae` 10,0 → 4,2, `bba90b2f` 4,8 → 3,3, `919bafe0` 4,5 → 3,4, `9c15f00b`
    3,0 → fora dos 24 maiores; os dispatches somam 134 → 108 ms. **O que pesa agora:** grupos de mesh do fallback 23 ms
    (231 por quadro), `512416d9` 10,4 ms (199 dispatches), `22f49712` 9,6 ms (um dispatch), `39f0e9ae` 4,2. O
    `batch.ps1` agora roda de novo a entrada que não carregou o mundo a tempo (duas vezes na noite de 07/12, as duas
    valeram). **As cinco rodadas de corte também desenharam os cinco compute da introdução (D-036) e todas chegaram ao
    mundo:** testar a base sem pular nada.

62. **Com o limite de voltas corrigido, pular os passes pesados vale pouco** (07/12; MEASUREMENTS). Em 960x540:
    pulando os 4 pesados 11,52 fps; desenhando o `7a071f90` e o `39f0e9ae` (pulando só `22f49712` e `512416d9`)
    **11,05 (−4 %)**; sem pular nada 10,00. Em 06/12, pular os três passes únicos pesados dava +28 % na base. Só a meia resolução, com tudo desenhado:
    8,62 → 10,00 (+16 %). **O c3878 não travou:** o `-More` das entradas de corte troca a lista do perfil low, então
    as cinco rodadas de corte (06 e 07/12) desenharam o c3878 e os cinco compute da introdução; o c3878, por 8 a 9,5
    minutos em cada uma, sem travamento e sem "did not close". Tudo a 960x540. **A 1920x1080 (`c3878-base-k`) também
    não travou** (9,5 min desenhado), mas custou caro: 8,62 → 6,45 fps, +145 draws por quadro (1 267) e a VRAM em 99 %
    do orçamento (7 277 de 7 367 MB, contra 6 388). A segunda rodada (`c3878-base-k2`) ficou no menu do título (as
    teclas não pegaram) e não conta. Fica pulado no perfil low por enquanto: o que falta é uma segunda rodada válida e
    saber se o custo é do passe ou da VRAM cheia.

61. **Achado: o retorno de dentro dos laços que o limite de voltas acrescenta fazia o compilador derramar** (07/12;
    MEASUREMENTS; `8accca3f`, `VICTORY_LIMIT_EXIT`, ligado). O tradutor põe um contador em todo laço (4 096 voltas no
    compute) e, num laço que volta sem condição, o estouro saía por um `ret` de dentro do laço. Essa segunda saída,
    divergente, fazia o compilador da AMD copiar centenas de valores derramados de um lugar para outro em volta do laço.
    Agora a contagem vai para o desvio que leva ao bloco de volta, e a lane que estoura sai pela saída do próprio laço.
    Medido no RGA (gfx900), derrame por lane: `7a071f90` 3 936 → 1 152 B (esperas de memória 1 048 → 331), `9c15f00b`
    3 328 → 0, `39f0e9ae` 5 536 → 2 720 B (instruções 142 mil → 97 mil), `5cf00dc3` 304 → 0. Os VGPRs ficam em 256 (uma
    onda por SIMD). Sem nenhum contador o `7a071f90` derramaria 0: os contadores das voltas condicionais ainda custam ali.
    **No jogo (lote `limx-*-k`, D-043): base 6,7 → 8,62 fps (+28 %)**, mesma rua e mesmos draws por quadro; o corte
    fica em 11,52 (ele pula o `7a071f90` e o `39f0e9ae`, os que mais ganharam). Sem travamento nem falha de compilação.
    O switch agora entra na chave do cache quando desligado (`VICTORY_LIMIT_EXIT=0` antes era servido com as traduções
    novas). Próximo: um corte sem pular esses dois (a base agora está perto do corte) e os contadores das voltas
    condicionais.

60. **De onde vem a pressão de registradores: ainda não achado; cinco hipóteses descartadas** (07/12; MEASUREMENTS). O
    mesmo DXIL compilado para RDNA 2 (gfx1030) também usa 256 VGPRs e derrama: **a inflação está no DXIL que geramos**, não
    no alvo GCN. Não é o produto legacy (o produto simples corta ~30 % das instruções e os registradores não mudam), nem o
    nosso otimizador (`VICTORY_SHADER_OPT=3` igual), nem as cargas escalares lidas por lane (`WaveReadLaneFirst` nelas:
    quase nada), nem só os laços (`512416d9` tem 16 laços e infla pouco). Tomar todo desvio por máscara para a onda
    inteira (`structure_wide`) piora muito (`7a071f90`: derrame 3,9 → 21 KB) por causa das guardas, mas melhora o
    `39f0e9ae` (derrame 5,5 → 4,4 KB, instruções 142 mil → 100 mil). No pico do `7a071f90`, 231 dos 241 VGPRs vivos acabam
    de vir do scratch, copiados de um lugar para dois: uma junção (ou entrada de laço) com ~230 phis. Os dois experimentos
    foram desfeitos; o próximo passo é achar essa junção no DXIL e no console.

59. **Os programas pesados ficam com uma onda por SIMD: a tradução infla os registradores** (07/12; MEASUREMENTS). O
    Radeon GPU Analyzer (AMD, MIT; `D:\gtavilow-data\rga`, fora do repo) compila o DXIL traduzido com o compilador da
    AMD, sem o jogo, e diz registradores, ocupação e ISA. O modo DX12 dele começa na Vega (gfx900, GCN 5), o vizinho da
    RX 580. Dos 13 programas de compute mais pesados, 7 usam os 256 VGPRs e ainda derramam para a memória (até 5,5 KB por
    lane): **uma onda por SIMD**, sem nada para esconder a espera de memória. No console os mesmos programas usam ~49 a
    ~144 VGPRs (`39f0e9ae` ~49 → 256 + 5,5 KB; `7a071f90` ~112 → 256 + 3,9 KB). **É a frente do código traduzido:**
    baixar a pressão de registradores, medindo com `.local\analysis\rga13.ps1` (minutos por rodada, sem o jogo), não pela
    contagem de DXIL, que não previu os resultados no jogo.

58. **Código traduzido: as leituras das tabelas do host são puras** (07/12; MEASUREMENTS, FONTES "Revisão de
    2026-12-07"). Portados do ReVIctory (`cd23bb02`, `da098dce`): as cargas de `SLOT_STRIDES` (strides e endereços das
    views) e do diretório `SLOT_MEMORY` se juntam através de blocos e stores. Nos 13 programas de compute mais pesados,
    traduzidos como para a RX 580: 129 318 → 129 012 instruções DXIL (−0,2 %). Os outros dois portes do ReVIctory (limites
    do LDS, `is_nan`) quase não alcançam esses 13 (pouco LDS, nenhum `isSpecialFloat`). O que pesa neles é outra coisa:
    o `512416d9` tem 2 704 `fcmp oeq` (o produto legacy) e 999 cargas de um dword só. Commit local, sem rodada.

57. **A CPU: listas feitas de novo e memória de envio** (06/12, fim da tarde; MEASUREMENTS, D-042). Um perfil de
    amostras (`VICTORY_PROFILE` lido por `.local\analysis\prof.py` e `callers.py`, novos) mostrou ~50 listas do host
    feitas e destruídas por quadro (o pool de ociosas guardava 96, ~190 voltam de uma vez): ~8 % da CPU e 1/4 da
    thread de envio. Corrigido: o pool guarda 256 na faixa de memória do mundo (código, D-042) e o perfil low usa
    `VICTORY_LIST_HOST_LATE=1` (−0,6 GB de memória compartilhada) e `VICTORY_SEND_SPARE_MB=64` com os buffers de envio a
    partir de 1 MiB (o "taking" de ~21 para ~2,5 ms por quadro). **No corte melhor (960x540, 4 passes pulados): 9,19 →
    11,29 fps** (A/B do pool: +16 %). Na base a placa é o limite: 6,3–7,3 fps, igual. As formas de float da GCN não
    mudam o fps. O laço mais quente do processo é uma espera `MWAITX` do título (10 % da CPU). A "RAM livre" oscila com
    o working set de um commit de ~18,4 GB. O que segura a thread de envio agora: passos das listas ~22 ms por quadro,
    a espera pelos registros dos heaps ~14, a espera por voos ~12, cópias na memória da placa ~10.
56. **Rumo aos 20 fps: onde a placa passa o quadro** (06/12, tarde; MEASUREMENTS, D-041). Os stamps por tipo
    (`VICTORY_RT_STAMPS=1` agora marca tudo) dão **~80 % da placa em dispatches de compute**, e uns ~22 programas fazem
    ~75 % disso. As barreiras dos grupos do título custam ~1 %. Pular os 3 passes únicos mais pesados dá +28 %, e
    `512416d9` +11 %. 960x540 dá +11 %, os dois juntos com `512416d9` dão 9,19 fps (o teto dos cortes medidos). Metade
    dos programas de compute tem grupos de 32 threads, que numa onda de 64 deixam metade das lanes paradas. Dois grupos do
    console por onda (`VICTORY_WAVE_PAIRS`, novo, desligado) rendeu só +2 %: os passes pesados não são segurados pelas
    lanes. A tradução infla a conta: o produto "legacy" do console vira produto, duas comparações, um `or` e uma
    seleção. `VICTORY_GCN_FLOAT` leva as formas baratas (exatas) à RX 580: −1 a −23 % de instruções nos 13 mais
    pesados, mas no jogo nada além do ruído (`gcn7-k4` 7,32, `gcn7-k5` 6,77 fps; a base 6,36–7,15). Janelas na VRAM até 95 % não liberam RAM. Ferramentas: `VICTORY_SKIP_AB`,
    `VICTORY_HALF_RATE`, `VICTORY_GROUP_WAITS`, `VICTORY_SHADER_SAVE` com `.local\analysis\dxilinfo.py` e `classify.py`,
    `scripts\export.ps1` (o pacote da meia-noite).
55. **Visão geral do desempenho** (06/12; [VISAO-GERAL.md](VISAO-GERAL.md), MEASUREMENTS): ~7 fps no mundo; a placa é o
    limite (motor 3D 89 %, com vales), a CPU tem folga (58 %, 5,6 de 12 núcleos lógicos), a RAM é o aperto (851 MB
    livres). As texturas são ~2 % do tempo das etapas medidas. Planos propostos A–D em VISAO-GERAL, a alinhar com o
    usuário. Ferramenta nova: `scripts\sysload.ps1` (núcleos, threads por nome, motores e memória da placa).
54. **A piscada preta corrigida** (manhã de 06/12; MEASUREMENTS, D-040). Uma das duas texturas de cena saía toda preta em
    ~10 % dos quadros dela. O passe final é gravado em todo quadro; os pretos vêm com a D-031: uma página de memória
    write-combined que a CPU escreve sobe inteira e levava de volta um valor pequeno que os shaders escreveram ao lado.
    Copiar de volta só as escritas declaradas em faixas de menos de 64 KiB (`VICTORY_WC_BACK_BELOW=64`, perfil low): **0
    pretos em 2 382 quadros, e 7,15 fps** contra 7,01 sem a correção; copiar tudo de volta também zera, mas cai para 6,57. Descartados
    no caminho: os parâmetros do present (iguais em todo quadro), manter os slots que mudam de textura (tira pouco) e o
    present esperar a placa (não tira nada).
53. **O cenário e as pessoas: os dispatches de mesh indireto executados** (noite de 05/12; MEASUREMENTS). Sem mesh shaders,
    ~3 000 por quadro eram descartados (só o cabelo aparecia). Port do avatarmanz#20 (`9596c137`); a memória por lista
    passou de 22 GB e a placa caiu ("Kernel memory failure"), então um buffer de cada é compartilhado pelas listas
    (`7dfe38e6`, 12 min sem queda). Com eles, a placa virou o limite: 3,0 fps, 95–100 % ocupada. As assinaturas simples
    para um registro (D-038) levaram a **4,7–5,2 fps**, e os grupos de chamadas seguradas (D-039, `VICTORY_MESH_RUN=1` no
    perfil low: três esperas por grupo em vez de três por chamada) a **6,7–6,9 fps**. Enhanced barriers não servem (o
    driver da RX 580 não as aceita). **O cenário e as pessoas aparecem com material e luz** desde que o desenho do fallback
    liga o pixel shader (`bb472961`: ligava só o estágio de mesh, e as pessoas saíam escuras); sem custo de fps (6,92).
    **A piscada preta** é uma das duas texturas de cena que o título alterna, toda preta em ~11 % dos quadros dela (a
    outra nunca), com ou sem a camada do HUD (MEASUREMENTS); corrigida no item 54. Grupos mais longos (abertos no
    stencil, na topologia e nos buffers) não renderam.
52. **As cópias de todos os buffers do título na VRAM: ~6,5 fps no mundo** (D-037; antes 5,2–5,6): a CPU deixa de fazer
    snapshots de ~217 MB por quadro, os shaders leem da placa. No perfil low.
51. **Cortes de qualidade não mudam o fps** (05/12, tarde; MEASUREMENTS): render 0,5, `VICTORY_BVH_SKIP`, LOD pelo
    `VICTORY_POKE` e as configurações gráficas do título no mínimo (port do `engine.rs` do Hydra, commit só local: sombras,
    cascatas, volumétricos, LOD, distâncias, árvores, tesselação) ficam todos em 5,1–5,9 fps, como a base, e os draws
    por quadro não caem. O tempo que a placa passa ocupada (~140 de ~190 ms por quadro) não segue a cena: é da camada.
    A tela de termos do início pede Enter, ↓, Enter, ↓, Enter (as teclas do plano mudaram).
50. Revisão das fontes de 05/12 (FONTES): `jaxe`, `victory-amd` e `foxhound` saíram do ar; ReVIctory e ReVictory-RDNA3
    (outra linha, sem base em comum) têm `victory-recomp` (~33 funções quentes do título em Rust) e o patch do heap de
    streaming (`VICTORY_TILE_HEAP_MB`); `lite`/`lobomfz` trazem cortes de CPU na thread que envia e na varredura.

## Próximo (nesta ordem)
0000000000000. **22/12 (D-072 a D-080, MEASUREMENTS 21–22/12).** O perfil low foi de ~14,2 para **~19–19,8 fps** no mundo: o título
   avisado um quadro antes, duas ondas do console numa da placa, envio/present/uploads em threads próprias, uma preparação para
   todas as filas, tabelas copiadas de uma vez, o passe dos raios fora. A queda que o aviso adiantado trazia tem causa vista e
   conserto (`VICTORY_LATE_KEEP`, D-077, refeito à noite: o da tarde caiu sob estresse); outra, de um sampler num heap de views, também (D-080). `fin52-d60`: 40 min sem queda
   com o `play.ps1` como sai. O exe é LTO + `x86-64-v3` (D-078). **A seguir:** ~2 ms de placa para 20 fps (comparações numa fila de
   compute nossa, ~1,5–2 ms, complexo); por que o título tem samplers num heap de views
   (o aviso no console diz o slot); as pausas de 6 e 42 s da tarde (monitor desligado?).
000000000000. **20/12, noite (3) (D-071).** A escala 0,4 entrou no perfil low (o usuário escolheu e pediu para não mexer
   mais nisso). **Release v0.2.0 do VIN_DE_10 publicado** (https://github.com/LOUMERIM/VIN_DE_10/releases/tag/v0.2.0,
   árvore `690f7ec`, zip anexado): o exe do zip deu 14,20 fps no perfil low (MEASUREMENTS 20/12 noite (3)).
00000000000. **20/12, noite (2) (MEASUREMENTS 20/12 noite (2), D-070).** `VICTORY_GUARD_HOT` não muda nada (7 de ~290
   blocos achados quentes); alargar a folga para 200 ms dobra as cópias para a placa e tira 11 % (desfeito).
   `VICTORY_THIN_PRIORITY=-1`: as esperas do título nas travas caem 40 %, fps igual: fica desligada. A passada do heap
   gasta ~17 de 23 ms olhando os slots nas 4 threads. **Com a placa 88–92 % ocupada de dia, cortes de CPU não aparecem
   no fps:** a seguir, o trabalho da placa (item 10, o nosso ~4,8 ms) e as escolhas do usuário (escala 0,4, item 8).
0000000000. **20/12, noite (MEASUREMENTS 20/12 noite, D-069).** As chamadas dos programas de mesh grandes voltam às
   rodadas seguradas com uma fatia de 32 MiB (`VICTORY_MESH_BIG_SLICE_KB`): 0 chamadas sozinhas, os trechos da placa
   52,3 ms por quadro contra 54,4, nenhum registro vazio, fps +1–2 % (ruído do dia). Enviado com o item 8 desligado.
   **A seguir, pela segunda lista:** juntar os `VirtualProtect` dos guardas (22,7 ms de CPU por quadro), a prioridade das
   threads de lista, a espera do Close pela passada do heap, a leitura de memória do título que espera a placa.
000000000. **20/12, fim da tarde (MEASUREMENTS 20/12 fim da tarde, VISAO-GERAL "segunda rodada").** O teto da CPU subiu
   para 14,86 fps de dia; a escala 0,4 dá +6 % (escolha do usuário); o item 8 (`VICTORY_MESH_FLIP`) ficou inconclusivo e
   desligado (commit local). **A seguir, pela segunda lista:** juntar de novo os programas de mesh grandes com uma fatia do
   tamanho deles (~4 ms de placa), juntar os `VirtualProtect` dos guardas (22,7 ms de CPU por quadro), a prioridade das
   threads de lista, a espera do Close pela passada do heap, a leitura de memória do título que espera a placa.
00000000. **20/12, tarde (MEASUREMENTS 20/12 tarde, D-068).** A passada de texturas percorre a fila em pedaços de 1 024
   (`VICTORY_TEXTURE_SCAN`): as esperas pela trava dela −40 % na linha do tempo, a thread de envio espera os registros dos
   heaps 4 ms por quadro em vez de 8; fps igual. **A placa espera a thread de envio só ~8 ms por quadro** (refreshes ~4,
   cópias na placa ~1,6, registros ~1): de dia a placa trabalha ~72 ms por quadro e é ela o muro para os 20 fps (−30 %).
   O write watch (6,5 ms por quadro na thread de envio) está no piso do kernel. **A seguir:** a placa (os grupos de mesh
   6,4 ms + os draws deles 2,3 + as esperas entre grupos, item 8; o `22f49712` 6,1 ms com 113 VGPRs, 2 ondas; as sombras
   das lâmpadas com 1 onda, item 7) e os cortes de imagem que o usuário escolher.
0000000. **20/12, manhã (MEASUREMENTS 20/12 manhã, D-066, D-067).** Entraram o lock das guardas dividido no perfil low
   (`VICTORY_PORT_GUARD=1`: as esperas por ele −80 %, refreshes −4 ms, fps igual com a placa 87–90 % ocupada de dia) e o
   conserto do item 6 (`VICTORY_MESH_BIG`: nenhum registro de mesh vazio, o objeto volta; 115–150 chamadas por quadro
   sozinhas, fps igual). A linha do tempo (`tl20-k`) mostrou a thread de envio esperando 8 ms por quadro pelos registros
   dos heaps (a thread deles faz ~17 mil vistas por quadro de novo, 21,8 ms de CPU) e a CPU cheia (threads acordadas
   esperando núcleo 11 ms por quadro; as que gravam as listas do título usam 2,4 núcleos). **A seguir:** os registros dos
   heaps (por que fazer de novo cada vista: copiar uma vista já feita em vez de criar; as travas por slot), o custo das
   gravações de lista (`bind_as`, `execute_indirect`, `end_mesh_run`), e a placa, que de dia já é muro também. O fps de
   dia fica ~10 % abaixo do da madrugada: só partidas alternadas no mesmo lote comparam.
000000. **19–20/12 (MEASUREMENTS 19/12, VISAO-GERAL "Diagnóstico geral").** O teto medido (`ceil-k`: a placa 69 % ocupada,
   tudo no mínimo e os dois passes mais pesados fora) é **14,46 fps**: a thread de envio (~59–62 ms de trabalho por quadro)
   é o muro; para 20 fps ela precisa cair ~30 % e a placa ~25 %. Feito (D-064): `VICTORY_HOT_COMPARE`, `VICTORY_FILL_TITLE=2`
   e `VICTORY_KEEP_REFUSALS`; medidos e descartados: grupos de mesh maiores, `ASK_NORESET`, fill modo 1; o tradutor do
   VODKA não traduz com menos instruções que o nosso (+0,6 % no modo exato). **Em medida:** `VICTORY_RESET_ASIDE=1`
   (os allocators das nossas listas resetados fora da thread de envio) e `VICTORY_WAIT_RESIDENT=textures` (~3 100 esperas
   por minuto de memória nova, ~5 ms por quadro). **A seguir:** a thread de envio pelo perfil `prof-now-k` (refreshes
   16 %, write watch 16 %, o próprio `submit` 11 %, `stale_under_flights` 6 %); o registro de mesh descartado por quadro
   (item 6 do diagnóstico); o padrão do identificador da thread do VODKA (`a25ed0e3`). Nada enviado ao `vilowka` (o fps
   não mudou ainda).
00000. **15/12, parado no limite semanal (74 % de 60 %).** O usuário dispensou sombras do cabelo, reflexos e dispersão
   (MEASUREMENTS 15/12). Medido: cabelo + neblina fora +3 %, com os raios das sondas de tela também +5 a +11 %; a neblina
   sai limpa, mas o cabelo fora deixa quadrados escuros nas costas. **Feito em 16/12 (D-058):** neblina + raios fora no
   perfil low, o cabelo ligado; a captura `cap-low-k` sai limpa. **Também 16/12 (MEASUREMENTS 16/12):** com a neblina
   fora o começo das listas foi a 0 ms (era deles, não nosso), os prelúdios custam 0,6 ms e as comparações 3,0 ms; **o
   limite agora é a thread de envio** (~80 de ~90 ms ocupada; a placa parada ~12 ms atrás dela). Em 17/12 (D-059) o
   `VICTORY_PORT_JOURNAL=1` foi ao perfil low: a espera pelos heaps de 6–8 para 2–3,5 ms, +1,3 %. **Feito em 17/12 à tarde
   (D-060):** o perfil de amostras mostrou a thread de envio 16 % do tempo no heap do Windows (9,2 % esperando o lock); o
   **mimalloc** como alocador do Rust deu **+11,3 %** no corte (13,64 contra 12,26 fps, alternados), e a placa parada atrás
   da thread de envio caiu de 15,4 para 4,6 ms por quadro (ocupada ~94 %). **O limite volta a ser a placa** (54,5 ms de
   trechos do jogo: o fallback de mesh 10,9, `22f49712` 6,1, `34fb51b8` 3,5). **Feito em 17–18/12 à noite (MEASUREMENTS
   17/18/12):** com o usuário liberando cortes de imagem, medidos alternados no corte: escala 0,4 (o `VICTORY_RENDER_SCALE`
   agora aceita de 0,33 a 1,0) +3,6 %, as configurações do título no mínimo +3,2 %, sombras distantes sem mesh +2,3 %,
   os três juntos +3,8 %: **não se somam**, todos param em ~13,9 fps. A placa (~64–69 ms de trabalho por quadro) e a thread
   de envio (~60 ms) estão quase empatadas, e cada uma espera a outra 5–8 ms por quadro; aliviar um lado só devolve o
   limite ao outro. Nenhum corte entrou no perfil (o usuário quer ver a imagem antes; capturas a 0,5 e 0,4 mandadas em
   18/12). **Feito em 18/12 de manhã (MEASUREMENTS 18/12):** a espera da thread de envio pela placa (~8 ms por quadro, um
   fill do anel de constantes que esvazia a fila ~0,15 vez por quadro) tem teto zero: sem ela (`VICTORY_READ_STALE=1`, só
   diagnóstico) o fps não muda; o `VICTORY_FILL_TITLE=2` só troca o motivo. **Feito em 18/12 à tarde (MEASUREMENTS
   18/12 tarde; rumo do usuário: a placa, depois a thread de envio, até 20 fps; depois estabilizar, menos VRAM, FSR, 30
   travados):** a fila de compute do jogo é 3,2–3,4 ms da placa (D-062: fica para depois); os grupos de mesh seguram as
   trocas de stencil, topologia e índice (D-061: 238 → 107 grupos por quadro, −3 ms na placa, imagem igual, fps igual
   porque a thread de envio passou a ser o limite); o "começo das listas" é a cauda do trabalho do jogo (os stamps são
   escritos quando o processador de comandos chega a eles): o nosso na placa é ~6 ms; o build sem diagnóstico não ganha
   (+1,4 %, ruído); o `VICTORY_ASK_EARLY` não tira trabalho da thread; o `VICTORY_SPLIT_SEND=3` não ganha. Em algumas
   rodadas a cena muda depois de alguns minutos (draws ~1 050 para ~640, 16–17 fps): só comparar rodadas com os mesmos draws. À tarde a placa ficou ~10 % mais lenta por algo de
   fora (o Parsec aberto?): só valem rodadas alternadas no mesmo período. **Próximo:** a thread de envio, pelo que deixa a
   placa parada (8–11 ms por quadro): os passos das listas (refreshes) 3,7–5,3 ms, as cópias na memória da placa 1,8–2,6,
   os registros dos heaps 1,3–2,5; depois o trabalho do próprio jogo na placa (~58 ms: grupos de mesh 6,4, `22f49712`
   6,1, `34fb51b8` 3,5 e uma cauda longa; a tradução infla os registradores, itens 59–60). O preset do LMScenova espera um
   save na rua (o usuário não tem um). **Feito em 18/12 à noite (o usuário: a tradução, depois os refreshes; MEASUREMENTS
   18/12 noite):** o console só traz código de máquina (a parte DXIL é um toco), e a nossa tradução sai com 17–69 % mais
   instruções que ele nos passes pesados; o seno e o cosseno eram ~10 instruções cada: `VICTORY_GCN_FLOAT=87` (D-063, bit
   `TRIG`) tira o `22f49712` de 6,11 para 5,85 ms, imagem igual. O resto da sobra é miúdo (cubos, contas de endereço das
   tabelas) ou do próprio GCN. **Próximo:** os refreshes da thread de envio (o write watch varre ~1,6 GB por quadro em 211
   chamadas para achar 6,5 MB escritos; cada chamada custa 30–70 µs, então o ganho está em fazer menos rodadas). (O que segue é de 15/12, antes disso:) (2) o começo das listas: os 60
   prelúdios por quadro (~10 ms sozinhos, `HostList::prelude`) batem com os 61,7 começos medidos; medir o prelúdio no
   fluxo normal (stamps no começo e no fim dele) e ver que transições ele faz (descompressão?); (3) as comparações de
   cópias na memória da placa, ~10 ms em 24 listas (`Timed::Compare`), onde correm e se dá para não comparar.
   O "reflexos" de 3,5 ms (`34fb51b8`) é a resolução das sondas de tela: essencial (sem ele, tudo preto).
0000. **Agora (15/12): o tempo da placa que não é do jogo** (VISAO-GERAL "Rumo aos 30 fps", MEASUREMENTS 14/15/12). No
   corte a placa tem trabalho na fila ~97 % do quadro; ~63 ms são draws e dispatches do jogo, 3,7 ms vãos entre eles,
   **14,4 ms o começo das 49,6 listas por quadro** e ~8 ms fim de lista e trocas de envio (stamps de `2cd2590c4`).
   Feito (`seg-ops-k`): com as operações do jogo contadas (1,7 ms), **o nosso preparo no começo das ~62 listas é ~24 ms
   por quadro (~26 % da placa)**. Próximo passo: separar nele cópias (bytes, quantas), transições e o resto, e então
   juntar as cópias por envio ou levá-las a uma fila de cópia ao lado, sem copiar o que não mudou. (Falta marcar as
   operações de `list/thin.rs`.) Os passos adiados (`Deferred::copies`) vão em listas próprias ("passos na placa",
   0,63 ms), então não são eles. Hipóteses para o começo das ~62 listas (~0,39 ms cada), na ordem de testar:
   (a) o preâmbulo e a espera que o driver da AMD põe em cada lista: medir com uma lista vazia de teste, e juntar
   listas do jogo numa lista do host (há `list/thin.rs`); (b) as nossas transições de estado no começo (`list.transition`
   e a reposição de estado em `State::replay`), com descompressão; (c) cópias pela fila gráfica, que na GCN vão pelo CP
   DMA, lento, em vez da fila de cópia (SDMA), que corre ao lado. Contar, por lista, o que gravamos antes da primeira
   coisa do jogo (barreiras, cópias, bytes) responde (b) e (c) sem rodada nova de stamps. Release v0.1.0 do VIN_DE_10 publicado (o zip falta anexar, pelo usuário).
000. **Feito em 14/12: fontes de novo (VODKA v0.7.x e o `vodkardna`, FONTES) e a frente dos meshes.** Commits locais,
   sem push: `9536c64b4` (teste de profundidade antes do pixel shader, `VICTORY_EARLY_DEPTH`, ligado, neutro: D-056),
   `e97fda916` (`VICTORY_MESH_VS_PART`, busca por metades), `0c4f25267` (`VICTORY_SKIP_SHADOW_MESH`, sombras distantes do
   sol sem os draws de mesh, +1 a +4 %, desligado: D-057, escolha do usuário). **O mesh como vertex shader tem a imagem
   certa** (o vidro "sumido" de 12/12 era o personagem em outra pose), **mas não ganha fps**: 11,39 contra 11,54 de média,
   com os mesmos draws (D-055 revista; fica desligado). A seguir: preparar um release do VIN_DE_10 (pedido do usuário,
   publicar só com o ok dele). Na frente dos meshes, falta medir quanto do tempo da placa o fallback toma de fato
   (`rtstamps` `MeshAlone`/runs) antes de outra aposta; a fila de compute (async) segue como a aposta grande.
00. **(12/12, superado em 14/12) mesh como vertex shader** (`VICTORY_MESH_VS=1`, D-055, MEASUREMENTS de 12/12, manhã; commit local
   `9ad7dc532`, sem push). 98 % dos programas se qualificam. No jogo some pelo menos um draw (o vidro fosco da janela da
   cela, nas capturas `cap-mvs1-k`/`cap-mvs0-k` em `D:\gtavilow-data\capture`), e o jogo desenha metade dos draws. Achar
   os pipelines que param de desenhar (um `VICTORY_MESH_VS` por hash, ou comparar os draws dos dois modos num mesmo
   quadro) e medir de novo. Publicado também o [VIN_DE_10](https://github.com/LOUMERIM/VIN_DE_10) (VISAO-GERAL).
0. **Feito em 11/12: as ideias do VODKA** (FONTES, MEASUREMENTS, D-052). Threads de lista em metade das CPUs lógicas
   (6: 11,55 fps contra 11,25 com 8, no corte). Neutros: o build (LTO "fat" + `x86-64-v3` +1,3 %), o tearing, o
   `Present` à parte, os subnormais zerados. Densidade 0,5 de pessoas e carros (`VICTORY_CROWD`/`VICTORY_TRAFFIC`):
   +4 %, troca de qualidade, decisão do usuário. O estado lento do `Present` (~14 ms, −9 %) é uma janela por cima do
   jogo (DWM compondo), não a tela desligada. Candidatos maiores do VODKA: envio por partes (`sendprep`), fila de
   compute, otimizador de shaders (contar instruções antes), `cold_skip`. A thread de envio não varre mais todas as
   cópias na memória da placa a cada envio (`TOUCHED`, era 6,5 % dela; fps neutro). As recusas do write watch custam
   0,86 ms por quadro (não vale guardar as reservas). **Envio por partes** (pedido do usuário, D-053): juntar 8, 4 ou 1
   parte e cortar todo envio pesado em dois (`VICTORY_SPLIT_SEND=3`, como o VODKA) deram o mesmo fps (~11,5 no corte).
   A placa fica parada ~11 ms por quadro no meio da preparação de cada envio, e essa preparação tem custo fixo por envio
   (write watch, cópias de bytes do título, atualização na frente). **Custo fixo de cada envio** (12/12, D-054): está
   espalhado (refreshes 13 ms por quadro, espera pelos heaps 10, passos na placa 8, cópias na placa 8, write watch 7). O
   renderer port 2 (heaps) e o port RT (envios recusados por uma cópia no anel de constantes) deram neutro. A placa
   trabalha ~86 % do quadro no corte: deste lado o teto é ~14 %. O ganho maior está no trabalho da placa.
   **Parado à espera do usuário: [VISAO-GERAL.md](VISAO-GERAL.md).**
1. **Feito: o lote `tex-*-k`** (03/12, driver novo; MEASUREMENTS): as voltas do memwatch a cada 10 amostras deram
   +16 % de fps (2,84 contra 2,44) e metade dos refreshes; a varredura de texturas numa thread própria, a varredura de
   11–16 ms para 0,1 com o fps dentro do ruído. A seguir: o teste do Process Monitor pelo usuário
   (`.local\procmon-cache.ps1`, como administrador) e uma rodada com o fecho vazio da lista que não fecha (item 47).
1a. **Feito: o cache da AMD** (item 49, D-035): Agility 1.618.5, **~5,4 fps no mundo** (o dobro). Agora a placa é o
   limite (~75–85 % ocupada): medir o que ela faz por quadro (PIX, ou o `victory replay` de um quadro gravado) e
   escolher entre os candidatos de FONTES (05/12). A thread que envia continua com ~90 ms de trabalho por quadro.
   Testar o 1.619.x só se o 1.618.5 faltar em algo.
1a'. **A lista que não fecha com os cinco compute da introdução** (item 47, D-036): achar o comando inválido (a camada de
   debug no quadro do primeiro uso, agora reproduzível com o cache) e voltar a desenhá-los.
1b. **Censo de normalização** (PESQUISAS §1): quantas descrições de host do livro de pipelines (83 560) se juntam com os
   campos sem efeito zerados. Offline, sem o jogo.
1b. **A lista que não fecha na introdução** (item 43, intermitente). Uma rodada com `VICTORY_D3D12_DEBUG=1` não a
   reproduziu; com o cache funcionando, os pipelines ficam prontos mais cedo e ela pode aparecer mais: medir de novo.
1c. O passe `c3878e7eee5ae6e5` (D-027): **não é ele que compõe a imagem 3D** (item 42); é algum efeito a mais. Trava em
   metade das rodadas mesmo com `TdrDelay=10`; os alvos sem compressão não resolvem. Comparar a tradução com a do
   `rx580/rx580`.
2. **"Sem cópia": fechado no Windows** (D-032). O que ainda reduz a memória compartilhada: a VRAM segurar mais (as rodadas
   mais rápidas tiveram a VRAM acima do orçamento e a compartilhada abaixo), nvidia `3634e25fc` e `38b983ea2`.
3. **Renderer port 1 com seções**: o `xmem` desliga as seções com `VICTORY_PORT_CONSTANTS=1`; o victory-amd#48 mantém
   alocações de até 256 MB numa seção só, o que deixaria os dois juntos.
4. **Custo por frame do nosso lado**: `VICTORY_BVH_SKIP` no lote; depois o scan de marcas de leitura e as chamadas de mesh
   em lote do RX580 (`VICTORY_READ_SCAN`, `VICTORY_MESH_BATCH`) e `VICTORY_LOD_KNOBS` (−25 % de draws).
5. A memória compartilhada com a placa é o teto (7,46 GB): nvidia `3634e25fc` (espelhos pagináveis para uploads por
   submissão) e `38b983ea2` (`VICTORY_SMALL_WHEN_FULL`, texturas menores em vez de esperar).
6. **Wave32 em host de 64 lanes**: feito (D-033, D-034). Falta ver no jogo o que os 385 programas mudam na imagem e no fps
   (`p256wc-k` contra `nowide-k`).

Fontes externas e como procurar nelas: [FONTES.md](FONTES.md) (remotos, PRs em `refs/pr/*`).

## Aberto
- **`ExecuteIndirect` de mesh** (508 avisos na rodada de debug): agora **descartado com aviso** (`5508639f`), sem comando
  indefinido para o driver. A geometria desses draws ainda falta. O avatarmanz#20 traz `mesh_indirect.rs` (323 linhas + testes):
  avaliar e portar.
- Retenção de ~490 MB write-combined depois de picos (driver); bench com dois picos.
- `[budgets]` de disco; PRs pendentes da P1.

## Para o usuário
**Antes de dormir (rodadas em lote, D-025):** feche o jogo e rode
```powershell
scripts\batch.ps1 -Exe <pasta da sua cópia>\game_scarlett_master.exe -Hours 8
```
Ele roda as entradas de `.local\batch-plan.psd1` (12 min cada); o Claude analisa cada rodada e acrescenta entradas.

Rodada avulsa:
Rodar de novo, sem `-D3D12Debug`:
```powershell
scripts\play.ps1 -Exe <pasta da sua cópia>\game_scarlett_master.exe -Profile low -MemWatch 1
```
O console e o memwatch vão para `D:\gtavilow-data\runs\<hora>\`.
