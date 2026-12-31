# Passagem para outro agente ou modelo

## Retomado em 28/12, 17:46 (ler antes do resto, junto com [LICOES.md](LICOES.md))

- **Meta em vigor (D-105):** 20 reais estáveis + 30 na tela com `VICTORY_STEADY=30`, com folga. O que conta é a queda, a pausa, a trava e o defeito de imagem
  do quadro gerado, não a média.
- **Cota por dia:** parar em 73 % da semana em 28/12, 86 % em 29/12, 99 % em 30/12.
- **Ordem:** next214 (otimizada da `87c2dae68`); `har1-k` (parada, com o conserto do cabelo) e `har2-k` (sem); `fp1-k` (25 min, sem gravação, alternando
  `VICTORY_SHOW_AT_LANDING`); de dia, 40 min com `VICTORY_STEADY=30`; trocar a `target\diag`.
- **28/12, 19:55: o cabelo que estoura e os polígonos de um quadro vêm do aviso adiantado (`VICTORY_TELL_AHEAD=1` no `play.ps1`)**: `har5-k` sem ele 0,
  `har6-k` com ele 6 ou mais. Ler as três últimas linhas da SUSPEITAS. Próximo: `tell0-k`, 25 min andando sem o aviso.
- **28/12, 22:47: decidido que o aviso adiantado fica** (`fp2-k` contra `tell0-k`: sem ele a cela perde 2 a 3,4 quadros, a loja 0,2 a 0,9). O furo provável do cabelo está na SUSPEITAS
  (28/12, últimas linhas): a D-088 não vê o que as cópias do título gravam por fora da guarda. Conserto de volta: `VICTORY_LATE_MARKS=1` (`watch/since.rs`), **desligado por padrão,
  ainda não provado no jogo**. Primeira coisa na manhã de 29/12: `mark1-k` (=1) e `mark2-k` (=0), next217 (LTO). Só se entrar no `play.ps1` rodar de novo os 25 min para o custo.
- **28/12, 22:57:** next217 pronta (LTO de `ae4fb6a82`). De manhã: `bash $TEMP/morning.sh` (`mark1-k`, depois `mark2-k`; ~26 min), há um despertador para 08:37. Depois `VICTORY_STEADY=30` por 40 min.
  À noite, sem o jogo: baixar a parte "under flights' writes" da thread de envio (S25, última linha da SUSPEITAS).
- **28/12, 23:01:** `VICTORY_UNDER_BESIDE` (desligada) põe em paralelo as cópias pequenas de `stale_under_flights`; next218 (LTO) com ela, next219 com ela e o medidor `VICTORY_WHO_SENDS`. De manhã, depois das `mark*-k`: `abub-k` (25 min) e `stead1-k` (`VICTORY_STEADY=30`, 40 min; as teclas andam até 1.794 s, depois fica parada). As duas estão no plano com `# HOLD`: tirar a palavra de uma por vez.
- S45 (pausa de 6 em 6 s): **fechada, é a TV desligada** (o usuário confirmou em 28/12 e em 29/12; as horas batem nas duas vezes). Passadas que medem fps ou FG: TV ligada, ou contar só fora da pausa (`$TEMP/out6.py`).
- **29/12, 10:27: cabelo (S51) e polígonos (S53) consertados na cela**: `VICTORY_LATE_MARKS=1` no `play.ps1` (D-106; `mark1-k`, `mark2-k`, `mark3-k`). `VICTORY_UNDER_BESIDE` não ajudou e saiu (D-107).
- **FG:** `stead1-k`, 40 min, 30,0 na tela na loja com 14 reais; fraca só na chegada (700 a 900 s, vãos de até 1,5 s). Falta ver os quadros gerados em movimento.
- **Agora o alvo é a placa na loja (S54):** ~64 ms por quadro, precisa de menos de 50. Medir por passe com `VICTORY_RT_STAMPS=3` (`cost1-k`).
- **29/12, 12:21:** contorno rasgado dos quadros gerados (S55) consertado nos quadros reais guardados (câmera do jogo em `mvfg/camera.rs`; ver SUSPEITAS); a ver rodando na `way1-k` (next222, 17 min, `VICTORY_STEADY=30`, gravada), que também diz quem atrasa a fila na chegada à loja (`VICTORY_STACKS=stall:`, S14). Depois: S54 (tempo da placa na loja, medido em 29/12).
- **29/12, 13:50:** a memória que crescia sem parar (S58, a tabela de formas das vistas enchia aos ~40 min) está consertada e provada (`07b516c55`, `way2-k`). A RAM ainda acaba na chegada
  à loja (S14): em teste `VICTORY_COOL_TEXTURES` e `VICTORY_COOL_WINDOWS` (`cool.rs`, desligadas por padrão). `cool1-k` (next225, só texturas), depois as duas até a loja com a TV ligada.
- **29/12, 15:27:** as duas `VICTORY_COOL_*` até a loja (next226, `82be05b06`): 10 % menos leitura do disco, segundos lentos iguais; ficam **desligadas**. Rodando: `io1-k`, `way5-k`, `way6-k`, `io2-k` (`VICTORY_DSTORAGE_IO=direct`, com / sem / sem / com; `$TEMP/go10.txt`), regra na SUSPEITAS (29/12 15:27). Depois: S54.
- **29/12, 16:40:** `VICTORY_DSTORAGE_IO=direct` não ganha e mostrou que a chegada lenta **não é paginação** (S14); criar buffers também não é. Rodando: `elow1-k` e `cost2-k` (next226, 21 min cada, `$TEMP/go11.txt`): placa por passe na loja com o jogo no mínimo e como vai, e núcleos ocupados por segundo (`$TEMP/cpu-<rodada>.csv`). Depois: S54.
- **29/12, 17:39:** S45 fechada (TV desligada). S54: o jogo no mínimo gráfico só dá +9 % na loja: não se troca imagem por isso. **Geração de quadros −1,4 ms por quadro do jogo** (`HDR` escolhido na compilação, `mvfg.hlsl`), conferida (testes, clippy, 54 imagens iguais às de antes); falta a rodada no jogo com o `next227` (LTO). A seguir: S57 (`$TEMP/ed57.py` põe as regras de prova sobre o `mvfg.hlsl`), e amostrar o kernel na chegada (S14).
- **29/12, 20:45:** 227 vista no jogo (+0,3 real na cela, não piorou). **Chegada à loja (S14): as rajadas de leitura ocupam as nossas 12 threads de arquivos em 17 dos 21 segundos lentos.** 229 = medidor de paradas com a fila vazia + `VICTORY_DSTORAGE_WORKERS`/`_PRIORITY` (desligados). De noite só a `long1-k` (229, 44 min, configuração já limpa: memória do meio contra a do fim, S58). **De dia, com o usuário podendo reiniciar:** as quatro passadas do teste acima (regra em SUSPEITAS).
- **29/12, 21:43:** `long1-k` limpa, 44 min, memória parada (**S58 fechada**). Fontes revistas (FONTES, 29/12 noite); portados e desligados: `VICTORY_DSTORAGE_OLDEST`, `VICTORY_DSTORAGE_WAKE=one`, `VICTORY_DSTORAGE_PRIORITY=read`, `VICTORY_LAND_EACH`. 230 = 229 + isso. **De dia:** A B A B na chegada (regra em SUSPEITAS). Uma cadeia (`go15.sh`) testa, faz o commit e compila.
- **29/12, 22:20:** S57 (vista dobrada pela janela): regra por bloco pronta, passou nos quadros guardados e num teste novo; +0,22 a 0,24 ms por quadro. Falta ver no jogo, de dia (`VICTORY_MVFG_OFF=noglass` desliga). As quatro passadas `ord1-k` a `ord4-k` (next230) estão presas no plano com `# HOLD`; soltar uma por vez.
- **29/12, 23:17:** S14: leituras vizinhas juntas (`VICTORY_DSTORAGE_JOIN=1`, desligado) e uma repetição dos pedidos gravados sem o jogo (`dstorage/cost.rs`). Braço B do teste de dia: `OLDEST=1`, `JOIN=1`, `LAND_EACH=1`. As passadas `ord1-k` a `ord4-k` passam para a **232** (= 230 + janela + leituras juntas). Compilada às 23:25 (`target\next232`, commit `0c5df6228`). Para soltar as quatro, só de dia: `bash $TEMP/go16.sh`; há um lembrete na sessão para 30/12 às 07:37.
- Rodadas gravadas: `bash $TEMP/still.sh <NN> <min> <última entrada> [rec|norec] [quantas]`; grava a própria janela (`winrec.ps1`), mesmo coberta.
- Contar saltos: `jmp.py` em 4 partes, e o trecho em Python que tira a respiração (blocos em (11,12) nesta gravação); ver com `sheet2.py`.
- As versões antigas (next67 a next202) foram para `D:\gtavilow-data\old-builds`.

- **30/12, 10:38: chegada à loja (S14).** Não mudaram os segundos lentos: leitura conjunta (`ord1-k` a `ord4-k`), mapeamento em grupos (`pag1-k` a `pag4-k`). A espera pela trava da guarda era quase
  toda dos nossos leitores, não do jogo. Desligadas no código: `VICTORY_MAP_GROUP`, `VICTORY_DSTORAGE_SHIELD`, `VICTORY_INFLATE=libdeflate` (−17 % na descompactação). Medidores: `VICTORY_MAP_PHASES`,
  `VICTORY_DSTORAGE_PHASES` (`phases.rs`), lidos por `$TEMP/ph1.py` e `who1.py`. **Próximo:** `few1-k` a `few4-k` (233, `$TEMP/go18.sh`), 4 leitores em prioridade mais baixa contra os 12 de hoje; regra na SUSPEITAS.
- **30/12, 10:41: o medidor de memória fazia 60 dos 61 segundos lentos da cela e do caminho, e 38 dos 93 da chegada** (`VICTORY_MEMWATCH_DEEP=60`). Passadas que medem fps: `=100000`. Contar com
  `$TEMP/slow6.py`. Na tela, com a TV ligada, a geração segura 30,0 em tudo menos na chegada (760 a 900 s; `$TEMP/std1.py`).

## Onde parou em 28/12, 10:25 (ler antes do resto, junto com [LICOES.md](LICOES.md))

- **O usuário mandou terminar estes defeitos, dar a visão geral e parar.** Não abrir o jogo até ele falar de novo.
- **Sol vermelho (D-102):** `host/slots.rs` (`VICTORY_SLOTS_NULL`). Resolvido.
- **Sala que some (S38, D-104):** provável. Se voltar na versão nova, ler o quadro com `VICTORY_TALLY=1` e `VICTORY_MARKS=1` (`host/tally.rs`), que diz os programas
  gravados a menos naquele quadro.
- **Triângulo de parede por um quadro:** aberto (`al8-k`, 1.299,85 s da gravação; 6,4 s a menos no console).
- **Próximos passos, em ordem:** (1) cabelo no jogo (S51), como na seção seguinte; (2) versão otimizada nova da ponta e 40 min com o `play.ps1` como sai; (3) se
  passar, trocar a `target\diag`, que ainda é de antes das proteções da trava; (4) `VICTORY_AB=10,VICTORY_SHOW_AT_LANDING`; (5) release, à escolha do usuário.
- As duas árvores dividem a pasta `next-target`: ao trocar de árvore, `find crates apps -name "*.rs" -exec touch {} +` antes de compilar.

## Onde parou em 28/12, 06:20

- **Cabelo que estoura (S51, D-101):** `emit/lower/earlier.rs` e `victory-gpu/src/earlier.rs` (`VICTORY_EARLIER`). **Falta a prova no jogo:** uma passada
  parada de 10 min com o conserto e uma sem (`python $TEMP/addstill.py next203 <nome> [VICTORY_EARLIER=0]`), gravação da janela ao lado
  (`screenrec.ps1`), contar com `jmp.py` e `onset.py`. Régua: 5 estouros em 442 s sem ele (`mv1-k`). Depois, um quadro gravado novo e
  `replay <rec> --diverge 60 --lists <L..L> --diverge-in <buffer do estado>`: tem de dar 0 repetições diferentes.
- **Custo das proteções da trava:** ~4 ms por quadro na thread que envia, mostrando vagas; `VICTORY_SHOW_AT_LANDING` passa isso para quem
  aterrissa. Medir na next203 com `VICTORY_AB=10,VICTORY_SHOW_AT_LANDING` numa passada só. Mexe na proteção: não roda sem alguém para reiniciar.
- **`pl40-k`** (next199, 40 min, `play.ps1` como sai): se passar limpa, trocar a versão que o usuário joga (`target\diag`).
- **Ajuste antigo (blocos de textura desligados):** a prova da trava nele deixou de ser necessária para jogar (D-100).

## Onde parou em 28/12, 04:35

- **Trava da placa (S42):** duas causas achadas e protegidas. (1) O aviso adiantado deixava o jogo trocar descritores que a placa ainda lia:
  `VICTORY_SLOTS_LATER` (D-094). (2) O programa `de460401bbd12c39` não saía mais de laços um dentro do outro quando lia zeros: `VICTORY_NEST_LIMIT`
  (D-095); e os descritores lidos no lugar, conferidos antes do envio: `VICTORY_SLOTS_DUE` (D-096). 120 minutos limpos com os blocos de textura.
  **Falta:** a mesma prova com `VICTORY_TEXTURE_POOL=0` e `VICTORY_POOL_SMALL=0` (o que o `play.ps1` usa; travou em 27/12 18:23, antes de D-095
  e D-096). Só com o usuário por perto para reiniciar. Se passar, trocar a versão que ele joga (`target\diag`), que é de antes de tudo isso.
- **Repetição do quadro (`victory replay`):** a `rec3` saía preta porque as texturas nascem não residentes (`CREATE_NOT_RESIDENT`) e a repetição
  não as trazia. Consertado em `replay/play.rs`. Conferência antes de usar: sem mudança nenhuma ela tem de dar 54,5 dB. Os conjuntos de programas
  têm de ser traduzidos com os ajustes do jogo (`VICTORY_GCN_FLOAT=87 VICTORY_PORT_CBV=1 VICTORY_PORT_CBV_COPIES=1 VICTORY_WAVE_PAIRS=1
  VICTORY_MESH_BY_ELEMENT=1`, `--view-limit 2097151 --raw-views 2097152`). `--loops 0 --images` mostra o que foi carregado, sem rodar nada.
- **Malhas em facetas (S47):** `Partial`, em `crates/victory-shader/src/io.rs` (D-097). Provado no jogo (`fac2-k`): cortina lisa.
- **Primeira rodada de uma versão nova (S49, D-098):** `pipeline/make.rs`. Para repetir o teste do cache vazio: `%TEMP%\coldcache.sh aside` e
  `back` (guarda em `D:\gtavilow-data\amd-cache-20261228`; o cache de antes já está de volta). Com o cache vazio são ~4 min a 3,7 fps, com a imagem certa;
  esperar uma vez só por programa foi tentado e retirado (tela preta, `cold2-k`).
- **Braço do guarda (S46, D-099):** `list.rs`, `card_compressed`. O registro diz `sent_before` para cada textura dessas. Contar as passadas certas
  (fotos do corredor, ~410 a 490 s): faltam 4.
- **Aberto:** S50 (olhos laranja, talvez normal), S35/S36/S37 (defeitos de um quadro), S14 (memória na troca
  de região), S45 (paradas a cada 6 s, talvez a TV desligada no botão).
- Nada foi enviado ao `vilowka` desde `8d6e14939`: o login do GitHub guardado neste PC foi recusado em 24/12 e o usuário precisa entrar de novo.

## Onde parou em 25/12, 22:00 (antes, junto com [LICOES.md](LICOES.md))

**26/12 08:05: rodando de novo.** A `on1-k` da noite travou a placa às 22:08:29 (SUSPEITAS, 25/12 22:08) e o PC foi reiniciado às 22:40. Série
reaberta às 07:58, termina por volta das 17:30: fila `batch-1226a.log`, sensores `clk-1226a.csv`, `sentinel.sh`, `waitcard.sh` e, no lugar do
`cutter.sh`, o `cutter.ps1` (para com `%TEMP%\cutter2.stop`). A `on1-k` nova passou inteira, com a placa certa. Contar por braço com
`$TEMP/arms.sh`; a pausa a cada 6 s (S45) com `$TEMP/fps1.py`. Os saves ainda têm de ser devolvidos no fim da série.

**26/12 08:52:** a `mem3-k` perdeu a placa às 08:47:03 com o relógio da memória fixo: essa pista caiu e o braço `mem*` saiu do plano. Restam `on*` e
`of*` até a 30 (~14:30). Placar com o next175: `on*` 1 perda em 4, `mem*` 1 em 3, `of*` 0 em 2. **Depois da resposta do `of*`:** pedir ao usuário para
baixar o relógio do núcleo no programa da AMD (suspeita de margem elétrica, SUSPEITAS 26/12 08:50) e rodar ~18 passagens.

**26/12 09:15: rodando `of4-k` a `of15-k`** (sem as 13 mudanças de 22/12), depois de um reinício às 09:02 (a `on4-k` deixou a placa errada às 08:59). O
usuário não quis baixar o relógio da placa. Registro `batch-1226b.log`, sensores `clk-1226b.csv`; `sentinel.sh`, `cutter.ps1`, `waitcard.sh` ao
lado. Termina ~10:30. Como ler: SUSPEITAS 26/12 09:12. Depois, limpo: metades das 13 (as do lado do jogo: TELL_AHEAD, TELL_FIRST, QUIET_WAIT,
SEND_ASIDE, PRESENT_ASIDE, LISTS_ASIDE; as do lado da placa: UP_QUEUE, JOIN_QUEUES, SHARED_ALLOCATORS, JOIN_BARRIERS, JOIN_REFRESH, TABLE_*).
Devolver os saves no fim.

**26/12 10:30:** `of*` saiu limpo (15 de 15). Rodando as metades das 13, `gs1-k`/`cs1-k` a `gs8-k`/`cs8-k`, na mesma fila (`batch-1226b.log`), com os mesmos
acompanhantes; termina ~12:10. Como ler: SUSPEITAS 26/12 10:30. Mais voltas: `python $TEMP/half.py next175 <de> <até>`. Plano anterior em
`.local/batch-plan-20261226-1030.psd1`.

**26/12 12:24: mudou o alvo.** A falha da placa só existe da **next153 (24/12 18:20)** em diante (15 em 82 passagens; antes, 125 limpas): as 13 mudanças de 22/12
não são a causa. Série em rodízio, na mesma fila: `nx1`..`nx8` (hoje com `MESH_BY_ELEMENT=0`), `pv1`..`pv8` (next150), `on101`..`on108` (hoje); termina ~15:00.
Como ler: SUSPEITAS 26/12 12:24 (última linha). Mais voltas: `python $TEMP/three.py <de> <até>`. Plano anterior em `.local/batch-plan-20261226-1226.psd1`.

**26/12 12:55: parado, à espera de um Reiniciar.** A `nx2-k` deixou a placa errada sem `MESH_BY_ELEMENT` (inocentado) e o descanso não curou. Fila, sentinela, cortador e
sensores fechados; saves restaurados. Depois do reinício: `bash $TEMP/cardok.sh` e a fila com `li1-k`..`li14-k` (hoje sem nenhum medidor), sentinela e cortador ao lado.
Como ler: SUSPEITAS 26/12 12:55. Toda falha sem explicação tinha `CENSUS=1` ou `STEADY=30`.

**26/12 14:11: PC reiniciado (14:05), rodando `li1-k`..`li14-k`** (`batch-1226c.log`), sem sentinela nem sensores; termina ~15:40. Correção: a falha já existia em 24/12 10:55
(next150, sem `CENSUS` nem `STEADY`); as versões limpas conhecidas são a next67 e a next88. Se a `li*` falhar, o próximo braço é a next88. SUSPEITAS, últimas linhas.

**26/12 14:25: alvo novo, os três consertos da S38** (`VICTORY_READ_AT_ONCE`, `VICTORY_SAME_VIEW`, `VICTORY_SLOTS_AT_SUBMIT`, ligados desde a noite de 23 para 24/12). Na cela: 0 falhas em 187 rodadas
antes de 24/12 05:00, 19 em 131 depois; e as três nunca ficaram desligadas desde então. Na fila (`batch-1226c.log`): `sa1`/`sr1` a `sa4`/`sr4`, next151 com o gravador de desenhos (falhou em 5 de 6 em 24/12);
`sa` = as três desligadas. Como ler e o que fazer depois: SUSPEITAS, linhas de 26/12 14:24. As versões next131 a next149 foram apagadas; dá para recompilar do git (`e216e3f2a` é o primeiro commit com o gravador).

**26/12 15:10: os três consertos da S38, o código desde 24/12 01:20 e o estado em disco estão inocentados.** Com o gravador de desenhos (o jeito rápido de provocar: 4 travas em 5
passagens hoje, a placa volta sozinha): `sa1-k` (consertos desligados), `ov1-k` (next176 = `e216e3f2a`, de antes da primeira falha), `bk1-k` (`VICTORY_MESH_BIG_KEPT=0`) e `dc2-k` (cache
do driver e `host-pipelines.bin` refeitos do zero) travaram; `dc1-k` saiu limpa. O cache antigo foi posto de volta; a cópia está em `D:\gtavilow-data\amd-cache-20261226`. Na fila
(`batch-1226g.log`): `dr1-k` a `dr4-k`, as chaves da `drw1-k` de 23/12 na next176. Como ler: SUSPEITAS, última linha de 26/12. Mais voltas: `python $TEMP/again.py <n>`. Devolver os
saves no fim (há rodadas desde 14:09).

**26/12 15:29:** `dr3-k` travou (1 em 3; não prova que o PC mudou). Na mesma fila, `az1-k` a `az4-k`: next176 com o provocador e as 33 chaves de 22 a 24/12 desligadas. Como ler e o próximo passo: SUSPEITAS, última linha.

**26/12 16:01: a causa está no programa.** Com as 33 mudanças de 22 a 24/12 desligadas, 4 de 4 limpas no teste que trava 9 em 11. Cortando ao meio: `cc*` (controle), `ca*`, `cg*` 1 a 3, na next176,
fila `batch-1226g.log`, termina ~16:58; gerador `$TEMP/cut33.py <de> <até> <build> braço=@conjunto|CHAVE,CHAVE`, vigia `$TEMP/waitarms.sh <entrada> <log>`. Como ler: SUSPEITAS, última linha.

**26/12 16:38:** `cc` 2/2 e `ca` 2/2 travaram, `cg` 2/2 limpo: a causa está nas 18 do lado da CPU; restam 14. Suspeita principal: `VICTORY_MOVED_BEHIND` (escreve na memória do driver). Na fila: `tb1`, `mbh1`..`3`, `ta1`..`3`, até ~17:20.

**26/12 16:40: suspeita principal agora é `VICTORY_COPY_RECORDS`** (presente em todas as 19 falhas; 0 falhas em 66 rodadas sem ela). A linha das 24/12 05:00 era em boa parte efeito dos ajustes das rodadas. Na fila: `crz1`..`4` (só ela em 0) e `mbh1`..`4` (controle), até ~17:35. SUSPEITAS, últimas linhas.

**26/12 16:42: `COPY_RECORDS` e `MOVED_BEHIND` inocentadas** (`tb1-k` travou sem elas). Restam sete das 33. Na fila: `tell1`..`3` (TELL_AHEAD, TELL_FIRST, QUIET_WAIT, LATE_BLOCK em 0) e `asid1`..`3` (SEND_ASIDE, PRESENT_ASIDE, LISTS_ASIDE em 0), até ~17:20.

**26/12 17:07: restam quatro das 33**, as do aviso adiantado (`TELL_AHEAD`, `TELL_FIRST`, `QUIET_WAIT`, `LATE_BLOCK`): 8 de 8 limpas sem elas, 8 de 8 travas com elas. Na fila: `tah1`..`3` (só `TELL_AHEAD=0`) e `oth1`..`3` (as outras três em 0), até ~17:45.

**26/12 17:42: é o aviso adiantado** (`TELL_AHEAD`): 12 de 12 limpas sem ele, 8 de 8 travas com ele. A proteção `VICTORY_SLOTS_LATER=1` (os descritores que o jogo regrava depois do aviso só aparecem quando a placa terminou) passou na `slt1`. Na fila: `slt2`, `cc3`, `cc4` (controle, têm de travar), `slt3`, até ~18:10. Leitura em SUSPEITAS 26/12 17:42.

**26/12 18:41: culpado confirmado e proteção provada na next176**: `cc4` travou, `slt1`..`3` limpas; `abt1-k` 40 min limpa em jogo normal. Próximo: `VICTORY_SLOTS_LATER=1` no `play.ps1`, contadores do que ainda escapa, série `slt` na versão de hoje, decisão D-094, commit.

**26/12 19:07:** rodando `pro3`, `unp2`, `pro4`..`6` (next177) até ~19:38. Depois, com o jogo fechado: compilar a next178 (proteção sem a brecha e mais barata; testes novos em `descriptor.rs` e `later.rs`), suíte, clippy, política, 2 ou 3 `pro` nela, `abt2-k` para o custo, D-094, commit, saves.

**26/12 19:37: `pro4` travou com a proteção** (1 em 9; sem ela 11 em 11). Compilando a next178; depois a suíte e a série longa `lpr*`/`ltn*` (40 min cada). Leitura em SUSPEITAS 26/12 19:37.

**26/12 19:40:** next178 compilada; suíte rodando (`gput1..4.txt`); depois entram `lpr1 ltn1 lwr1 lpr2 ltn2 lwr2` (até 4 h). Candidatos para o resto: buffers novos sem esperar mapeamento; memória devolvida com a placa cheia. SUSPEITAS 26/12 19:40.

**26/12 19:41:** commit local `d117dc891` (nada enviado): proteção ligada, 614 testes e clippy limpos. Rodando na `batch-1226g.log`: `lpr1 ltn1 lwr1 lpr2 ltn2 lwr2`, 40 min cada ou até travar (até ~00:00). Falta: D-094, política e clippy do resto do workspace, saves, tirar os worktrees.

**27/12 18:07:** retomado ("pode continuar"). `batch-1227a.log`: `pca1 pcb1 pca2 pcb2` (até ~18:45), depois `nrm2`, `nrm3`. `lsa`/`lsb` esperam o usuário dizer se pode reiniciar.

**27/12 18:26: `pcb1-k` travou em jogo normal com tudo ligado e SEM blocos de textura (o padrão do `play.ps1`).** Não rodar sem blocos até o usuário poder reiniciar. Próximo passo no código: chamar `pool::made_now` para toda textura feita solta (`resource.rs`, depois do `CreateCommittedResource` de `host_texture`), next180. Fila: `pca2 pcs1 pcp1 nrm2 nrm3`.

**27/12 18:34: `pca2-k` travou também, COM blocos.** Fila parada, placa certa. Com a proteção as travas param sempre no envio de 10 listas (tipo C, ver SUSPEITAS). next180 pronta (`VICTORY_NEW_ALONE_LATER`). Próximo: `nwr1..4` (`WAIT_RESIDENT=1`, `BURY_LAG=24`).

**26/12 22:01:** next179 compilada, 615 testes e clippy limpos, placa certa; `nrm1-k` rodando (até ~22:30), depois `pca1 pcb1 pca2 pcb2` (9 min cada, `$TEMP/addpic.py`), `nrm2`, `nrm3`. **Defeito de imagem novo, S46** (antebraço do guarda roxo no corredor): fotos em `D:\gtavilow-data\shots` (`$TEMP/shooter.ps1`, 380 a 700 s de cada rodada, até 00:10). O commit do conserto espera isso.

**26/12 21:44: o usuário avisou que à noite não consegue reiniciar o PC.** Nada que provoque a trava esta noite (nem gravador `SEEN_*`, nem `LAND_SLOW`, nem proteção desligada): só jogo normal com tudo ligado. `lsa`/`lsb` e as `nwa` com gravador esperam ele dizer que pode reiniciar. Placa presa: parar tudo e esperar.

**26/12 21:08:** `lpr1`/`ltn1` limpas. Duas brechas lidas no código, conserto escrito (sem commit, sem compilar): `later.rs` (`found`, `by_kind`), `descriptor.rs` (`as_told`), `descriptor/host.rs` (`nothing_for_another_kind`, `since_told`). Quando a `lwr1` acabar (~21:45): compilar next179 e os testes; na fila `lsa1 lsb1` ×3, `abk1`, `nwa1..`. Regra em SUSPEITAS 26/12 21:08.

**A série (era para rodar a noite toda):** três braços em rodízio, next175, 30 voltas (`$TEMP/plan3.sh <programa> <de> <até>` acrescenta): `on*` (hoje), `mem*`
(`VICTORY_CARD_AWAKE=memory:2`, relógio da memória da placa cravado em 1.750 MHz), `of*` (sem as 13 mudanças de 22/12). Ao lado: fila
(`batch.ps1`, registro `batch-1225n.log`), `cutter.sh`, `sentinel.sh` (`cardwatch*.txt` na pasta de cada rodada), `perf2.py`
(`clk-1225n.csv`; `$TEMP/clkev.py` cruza com os quadros), `waitcard.sh` (avisa só de perda). **Numa perda:** a hora do sentinela, o relógio da
memória naquele instante, e no console as vagas do `a14c`. Como ler cada resultado: SUSPEITAS, 25/12 22:00. A geração de quadros está
inocente dos dois defeitos (`nost7-k`, `slot2-k`). Nada commitado desde `1b75c67fe`.

## Onde parou em 25/12, 20:00

**A placa ainda é a prioridade.** Três travas com marcas, três vezes no mesmo ponto do quadro (`CS_Tiling_Generate_Alpha`,
`a14c1da4be7b9837`, lugar 7 de 47); a terceira (`nost7-k`) **sem** a geração de quadros, que fica inocente da trava. O cálculo não tem laço:
o que muda é o que as vagas dele seguram.

**A seguir:**
1. next172 com `VICTORY_MARKS_SLOTS=117,129`: a próxima trava diz o que havia nas vagas e quando foram escritas (SUSPEITAS, 25/12, com o
   que cada resultado quer dizer). Rodadas `slot1-k` em diante, sem a geração de quadros (a placa se recupera melhor).
2. Conforme a resposta: `VICTORY_TELL_AHEAD=0`, ou a memória para onde a vaga aponta.
3. A fila das imagens passa a prioridade normal (`VICTORY_STEADY_QUEUE`), que não custa nada; se ela tem a ver com a S43, ainda não se sabe.

## Onde parou em 25/12, 12:50 (ler antes do resto)

**A placa ainda é a prioridade.** A seção seguinte (10:25) está vencida em dois pontos: a compressão de cor não causa nem a trava nem os pixels
errados (SUSPEITAS, 11:39 e 12:05). Fila no plano: `old1-k` a `old6-k` (versão de 22/12), depois de o usuário religar o PC. Se saírem limpas:
comparar por metades as mudanças de 23 e 24/12, começando por desligar juntas `VICTORY_READ_AT_ONCE`, `VICTORY_SAME_VIEW`,
`VICTORY_SLOTS_AT_SUBMIT`, `VICTORY_COPY_RECORDS`, `VICTORY_TELL_AHEAD` e `VICTORY_SHARED_ALLOCATORS`. Se uma falhar: pedir ao usuário para
baixar o relógio máximo no programa da AMD e repetir. A S43 só sai religando o PC. **Uma fila de cada vez:** a anterior continua aberta
esperando rodadas novas e pega as mesmas (12:33).

## Onde parou em 25/12, 10:25

**Prioridade dada pelo usuário: a placa parar de travar e de errar.** O que já se sabe (SUSPEITAS, 25/12 10:06 e 10:20): os pixels errados
vêm da compressão de cor (DCC) de uma das 8 unidades; imagens sem compressão saem certas mesmo com a placa ruim. A placa já travava em
novembro, antes do projeto, com outro programa experimental.

1. **Provocar sem o jogo** (teste novo em `cardcheck.rs`, com a placa boa): alvos de cor postos num heap com lixo, sem limpar nem descartar
   antes, em vários formatos e tamanhos, e o `the_cards_render_targets_hold_what_was_drawn` depois de cada rodada. Se a S43 ou a trava
   aparecer, a causa está provada: achar onde pomos alvos em memória reaproveitada sem `DiscardResource`/`Clear`.
2. **Desligar a compressão nos alvos do jogo**, atrás de uma chave (criar com `ALLOW_SIMULTANEOUS_ACCESS` ou `ALLOW_UNORDERED_ACCESS`), e medir
   o custo com `VICTORY_AB`. Serve de remédio mesmo antes de achar a causa.
3. O usuário permitiu reiniciar o driver sempre que o teste acusar erro (`scripts/card-restart.ps1`), mas isso não cura a S43; religar o PC cura.
4. No plano estão `long1-k` (30 min, com as marcas). A `pool3-k` provou o corte de RAM; `VICTORY_TEXTURE_POOL`, `VICTORY_POOL_SMALL` e
   `VICTORY_BUFFER_PLAIN` podem entrar no `play.ps1` depois de uma rodada com a placa boa do começo ao fim.
5. Deixados para depois: janelas nos buracos dos blocos de textura (880 MB, desenho em `pool.rs` ainda não escrito) e as lâmpadas que
   redesenham o cenário a cada quadro (SUSPEITAS, 25/12 09:45; `$TEMP/slotpeek.py`).

## Onde parou em 25/12, 03:00

**A placa está presa desde 01:58 e só volta com o PC desligado e ligado.** Para saber sem mexer nela: o registro
`Microsoft-Windows-Audio/Operational` ganha eventos 65 ("TV AOC") a cada ~20 s enquanto ela reinicia em ciclo.

**Depois de religar, nesta ordem:**
1. `bash $TEMP/cardok.sh` (tem de dar 0 e 0) e os testes da `victory-gpu` que usam a placa: **o que o commit desta madrugada mudou só foi
   compilado e testado no adaptador por software** (`VICTORY_D3D12_WARP=1` no binário de testes: 603 passam). Faltam na placa os 4 de
   `mesh_indirect`, que a abrem direto, e os do resto do workspace.
2. **S42, a trava.** Toda rodada com `VICTORY_MARKS=1`. A placa trava sempre no mesmo envio do quadro; com as marcas, ou só com o texto novo
   do erro, a próxima trava diz em que passe. `UP_SHRINK` não era a causa.
3. **RAM na chegada ao escritório (S14).** Já no plano: `pool3-k` (até 720 s) e `long1-k` (30 min), as duas com next164 e as marcas. A primeira com `VICTORY_TEXTURE_POOL=1`, `VICTORY_POOL_SMALL=1`, `VICTORY_BUFFER_PLAIN=1`,
   `VICTORY_BOOK=1` e `VICTORY_CENSUS=1`, contra a `pool2-k`. Se a queda dos trechos lentos se repetir, o pool entra no `play.ps1` (hoje a linha
   75 o desliga). Depois, mais janelas na placa (`VICTORY_CARD_WINDOWS_MB`).
4. **30 reais na cela.** Metade dos 60 ms de placa é a emulação das malhas; o resto do tempo já tem dono (SUSPEITAS, 25/12 01:54).
5. S44 (queda aos 24 s, só com `VICTORY_STEADY=30`, 2 em 11).

## Onde parou em 24/12, 23:30

O driver de vídeo ficou preso das 23:03 até o PC ser religado (25/12, 00:19). Desde então `cardcheck` dá 0 e 0. Se voltar: só religar o PC
cura; apagar a tela não.

**Commit local de 25/12, 00:33** (`next160`): teto do atraso em 300 ms, passada `CLOSE`, `VICTORY_STEADY_KEEP`, `card-rest.ps1`. Testes: 600 da
`victory-gpu` e todos os do workspace, 0 falhas; clippy e policy limpos. Rodadas pedidas com ele: `cut1-k` (sinal de corte) e `std5-k` (cela à
loja), as duas com `VICTORY_UP_SHRINK=0`.

**Ordem ao retomar:**
1. **S42, a trava da placa.** `up1-k` e `std4-k` travaram na mesma saída da cela, as duas com `VICTORY_UP_SHRINK` ligado (2 de 10; sem ele,
   0 de 11). Rodadas curtas até 345 s com `=0` e `=1`, e uma com `VICTORY_ROOT_ENDS=1`. Se a suspeita se firmar, desligar por padrão.
2. `VICTORY_STEADY=30` a 30,0 na cela: o teto de 200 ms é curto com o jogo a 13 por segundo. A própria cela a ~13 fps não é da geração: sem
   ela a `up1-k` fez 14,1 e a `win1-k` 12,9 (builds sem LTO, com censo).
3. O sinal de corte de câmera: a palavra 0xA4 não é ([GERACAO-DE-QUADROS.md](GERACAO-DE-QUADROS.md), passo 6).

## Onde parou em 24/12, 20:20

**A placa está presa na S43 (erra pixels ao desenhar) desde algum momento entre 18:26 e 19:39. Nada de rodada até `cardcheck` dar 0 e 0.**
Cura conhecida: desligar e ligar o PC, ou reiniciar o driver de vídeo (Win+Ctrl+Shift+B). O usuário foi perguntado e ainda não respondeu;
**não reiniciar o driver sem o sim dele**. Perguntado também: overclock, BIOS trocada ou uso em mineração.

**Pronto e à espera da placa** (`target\next156`, commits só locais, a partir de `de814d187`):
1. `VICTORY_STEADY=30`: geração de quadros ligada ao jogo e presa à tela. Ensaio sem o jogo: 19,94 por segundo viram 30,00; 12,16 viram 29,95
   ([GERACAO-DE-QUADROS.md](GERACAO-DE-QUADROS.md)). Primeira rodada: linhas `steady pictures:` no console a cada 10 s, imagem com
   `VICTORY_POP_WATCH`, custo e VRAM com A/B entre rodadas.
2. `VICTORY_ROOT_ENDS=1`: conta vistas de raiz que passam do fim (S42/S35).
3. `VICTORY_UP_SHRINK` (já ligado): −970 MB de VRAM na loja; falta o fps com a placa boa.
4. A textura neutra em magenta, para o rosto preto (S36): repetir a `ss5-k` com outro nome.

Usar a fila com `-CardCheck D:\gtavilow-data\cardcheck.exe`, que testa a placa antes e depois de cada rodada.

## Onde parou em 24/12, 11:50

**A placa de vídeo errou pixels das 10:55 às 12:57 (S43) e voltou ao normal quando o PC foi desligado e ligado.** Pode voltar. Antes de
julgar imagem de rodada, conferir sem jogo aberto (3 s): `cargo test -p victory-gpu --lib --all-features cardcheck -- --ignored --nocapture`
tem de dar 0 nos dois testes. `VICTORY_CARD_CHECK_WARP=1` roda no adaptador por software.

**Provado antes da falha, com a placa boa:** o conserto da loja (D-092, `7c7e24405`; exige `VICTORY_COPY_RECORDS=1`): personagens que
estouram, 0 em cinco rodadas (~12.100 quadros). `COPY_RECORDS` ainda **não** está no `play.ps1`.

**Envio pendente:** o GitHub recusou o login guardado nesta máquina (24/12, 11:50). Falta enviar até `7c7e24405` (provado):
`git push vilowka 7c7e24405:refs/heads/fase/1-unificacao`. Os commits depois dele esperam a imagem com a placa boa.

**A meta, nas palavras do usuário (24/12, ~19:10): "ficar somente com os 30 fps, de modo que ele fique indefinidamente, seja com muita
coisa que o jogo pode dar (tempestade, explosões, alta velocidade, etc)", sem erro de textura.** Portar das fontes o que for preciso.
Ordem: (1) fechar a leitura além do fim em vista de raiz (S42) e provar `UP_SHRINK`; (2) VRAM (heaps menores); (3) geração de quadros do
`LokesAMD` (`mvfg`, sem DLL), com a saída presa em 30; (4) S35/S36; (5) rodadas longas em cenas pesadas, que ainda não temos.

**VRAM antes do FSR (pedido do usuário, 24/12, 16:31): baixar a carga da placa, porque o FSR virá depois para cravar os 30 fps.**
Medido (`by6-k`, loja, e `ab151-k`, 40 min): 6,5 a 6,65 de 7,37 GB na placa, e mais ~6 GB na memória do PC que a placa também lê, dos
quais 4,4 GB são janelas de buffers do jogo. As cópias de buffers na placa somam 1,77 GB; vivem ~35.400 texturas.
- **Refutado (24/12, 17:34):** as texturas avulsas não gastam 64 KB cada; o driver as conta em passos de 4 KB. Ligar `VICTORY_TEXTURE_POOL`
  aumentaria a VRAM (teste `pool::room`). Ele só cria mais depressa (10–30 µs contra 310–420 µs por textura): serve às paradas, não à VRAM.
- **Próximo:** inventário real dos 6,5 GB por tipo (texturas por tamanho e por último uso, alvos de desenho, cópias, buffers nossos). Depois
  escolher o corte; com a folga, subir o limite das janelas na placa e medir fps; medir quanto o FSR pede antes de portá-lo.
- **"FSR" aqui é a geração de quadros (FG)** (usuário, 24/12, ~18:57), não o ampliador, que não tem o que render (2,74 ms hoje).
  Pelos números da AMD em 1080p: 57 a 72 MB para gerar (130 em nativo), mais a cadeia de troca; até 1,4–2,1 ms numa RX 5700 XT, sem
  número para Polaris. Ela pede 60 fps antes de gerar e manda evitar abaixo de 30: de 20 para 40 fps na tela é possível, com artefatos
  e com o comando no ritmo dos 20. Pronto para portar: dexnom PR 134 (`daefadd7d`, com o FSR 3 e a câmera do título) e `7e587454`
  (a cadeia de troca do FidelityFX). Precisa das DLLs assinadas da AMD, que só entram com o sim do usuário.

**Retomar por aqui, com a placa boa:**
1. `VICTORY_MESH_BY_ELEMENT` (ligado por padrão): −4,9 ms de placa por quadro na cela. Falta comparar a imagem com `=0` e medir o fps sem gravação.
2. Custo das correções de imagem: A/B a partir da `abflb-k`, com `VICTORY_READ_AT_ONCE`, `SAME_VIEW`, `SLOTS_AT_SUBMIT`, `COPY_RECORDS` e
   `REUSED_PAGES`. Depois decidir a D-091, pôr no `play.ps1` e fazer o build otimizado para o `target\diag` do usuário (ainda é o next88).
3. O sol que some por um quadro (S38, parte A): 3 em ~16.000 leituras. Se voltar, olhar a espera entre `CS_Transmittance` e
   `CS_DirectionalLightTransmittanceLUT`.
4. Boca da Lúcia (S37) com a voz, sobras da S36, e os 30 fps.

## Onde estava em 24/12, 07:00

**Parado a pedido do usuário** (às 7h). Lote e cortador encerrados, saves restaurados, nada compilando. O pedido em aberto continua:
os defeitos de imagem (S35 a S38); depois, os 30 fps, sem mexer nos pedestres.

**Achado desta madrugada: por que a loja pisca com polígonos (S38, parte B).** Linhas de 24/12, 06:42 a 06:54, em SUSPEITAS.md.
- As peças estouradas são personagens. Ossos, constantes e os cantos calculados estão certos; no envio que **desenha**, um pedaço dos
  cantos foi trocado por uma lista de blocos da tela, sempre em +0xf0000 ou +0x100000 do buffer 0xac4360000.
- Quem escreve ali somos nós. O jogo mostra a mesma página física em vários endereços; o que devolvemos num deles (`land.rs`) é marcado
  como escrito em todos (`watch::landed_beside`), e a cópia dos cantos manda os bytes para a placa por cima do que ela calculou.
- **Ainda não provado:** que o envio desses bytes cai mesmo entre o cálculo e o desenho nos quadros ruins, e nenhum conserto foi escrito.

**Retomar por aqui:**
1. Conserto, em `watch::landed_beside` (watch.rs, ~3143): ela anota o que devolvemos também nas outras visões da página (`elsewhere`).
   A outra visão só deve ser anotada se nenhum envio posterior ao do resultado (`fetched_after`) escreveu nela por shader. Se escreveu, a
   memória do jogo ali é mais velha do que a placa e não pode subir. O que a CPU do jogo escreve continua sendo anotado em todas.
   Falta decidir onde guardar o último envio que escreveu em cada cópia (`gpu_writes`, shadow.rs). Chave própria, desligável, com teste.
2. Prova: `VICTORY_SEEN_UP=52428800,26214400` deve parar de mostrar os pedaços em +0xf0000…; `blks.py` (blocos estranhos por envio,
   ~11 % hoje) deve dar zero; `real.py` sem estouros em 2 rodadas na loja.
3. Ver se o sol que some por um quadro (parte A) e as contagens erradas do corte param junto. Se não, seguir a A à parte.
4. `VICTORY_JOIN_BARRIERS`: na `absa-k` os estouros vieram só com ela ligada (pode ser acaso). A `jb0-k`, que decidiria, caiu antes da loja: a
   placa travou aos 660 s (S42). Só repetir se o conserto do item 1 não bastar.
5. Testes de gpu (`tables`, `up`, `passes`) e clippy com tudo, que não rodaram depois das sondas novas. Só então enviar ao `vilowka`.

Ferramentas novas em `.local/ferramentas`: `real.py`, `region.py`, `drn.py`, `blk.py`, `blks.py`, `align.py`.

## Onde estava em 24/12, 04:00

**Pedido em aberto:** os três defeitos de imagem que o usuário viu (S35, S36, S37); depois, os 30 fps, sem mexer nos pedestres.

**Pronto e provado, em commits locais:**
- **O clarão de um quadro na cela (S38).** O jogo regrava o mesmo descritor numa tabela que listas já gravadas ainda vão ler, e nós
  deixávamos o slot nulo até o próximo desenho. `VICTORY_READ_AT_ONCE` e `VICTORY_SAME_VIEW` (ligadas): 0 quadros ruins em 1.322
  (`rao1-k`, `sv2-k`), contra 19 em 624 (`viw2-k`).
- S39 (`efe8649d6`): a fatia maior de cada programa de malha guardada entre rodadas.
- `VICTORY_SLOTS_AT_SUBMIT` (ligada, `host/slots.rs`): refaz no envio os slots cujas constantes o jogo trocou depois da gravação. Na
  execução normal quase nunca age. Falta decidir se vale o custo (0,2 a 0,7 ms da thread de envio).
- A limpeza das experiências que não provaram nada (SUSPEITAS, 24/12 03:36). Testes: gpu com tudo 576, workspace sem falhas.

**Aberto: a loja pisca** (2 a 22 vezes em ~2.800 quadros, sempre um quadro só): some a luz direta do sol, toda ou só em parte da cena.
O que se sabe (SUSPEITAS, 24/12, da 01:41 em diante):
- as contagens dos desenhos no mapa de sombra e das threads dos passos da sombra são normais nos quadros ruins;
- nos mesmos quadros a luz indireta (`CS_Primary_Shade`) refaz 27 a 28 mil threads, contra 13 mil no máximo nos vizinhos: ela também
  vê o sol sumir. O erro está em algo que a tela e a luz indireta leem juntas (o mapa 1280x5120, os blocos de 340 e 288 bytes das
  cascatas, a constante de 3.424 bytes, as texturas de 384x384 e 256x256);
- `pas1-k` e `pas2-k` (a segunda com `SLOTS_LATER`) gravam isso tudo: `pas.py` lê as texturas (`VICTORY_SEEN_PASSES`), `kep*.bin` são os
  bytes dos buffers (`VICTORY_SEEN_KEEP`), `disp.py` e `ser.py` as threads.

**Antes de pôr no perfil:** o custo por A/B sem captura (`READ_AT_ONCE`, `SAME_VIEW`, `SLOTS_AT_SUBMIT`, `COPY_RECORDS`), parado e andando.
`COPY_RECORDS` fica até se provar que o buraco no rosto (S35b) não volta sem ela.
**30 fps:** o peso das malhas em MEASUREMENTS.md (24/12, madrugada): só os programas de malha custam 6,6 ms por quadro.

## Atualização de 2026-12-23, 15:55 (a mais nova)

**Parado a pedido do usuário**, que vai usar o PC. Lote e cortador de rodadas encerrados, saves restaurados. O pedido em aberto continua
o das 07:00 (S35, S36, S37); depois dele, os 30 fps.

**Achado hoje, tudo ainda desligado no perfil e não enviado ao `vilowka`:**
- **Buraco no rosto (S35b): causa achada e correção que funciona**, `VICTORY_COPY_RECORDS=1` (`watch/records.rs`). Falta o custo.
- **Polígonos de lixo (S35a) e quadros pretos (S36): abertos.** `VICTORY_LATE_MARKS=1` fecha furos reais, mas não acaba com eles.
  Suspeita principal: slots de descritor escolhidos por índice, trocados enquanto a placa ainda usa os antigos.
  (Depois: `LATE_MARKS`, `RECORDS_LIVE`, `LEFT_KEPT` e `GUARD_PARTS` saíram do código em 24/12.)

**Retomar por aqui:**
1. `VICTORY_SLOTS_LATER=1` (`descriptor/later.rs`, chamado em `HostHeap::copy_to`, `note_buffer` e `show_later`): o que o título grava num
   slot depois do aviso adiantado só aparece quando o quadro pousa. Rodar os testes `later`, depois `sl1-k` (`LAND_SLOW=40`) sem e com
   ela, lado a lado: o defeito tem de vir muito mais sem ela e sumir com ela. Se não sumir, a suspeita cai.
2. Se der certo: rodadas normais na cela e na loja (196 a 1.000 s), custo por A/B parado e andando, e só então o perfil low (D-089…).
3. Se não der: `lv1-k` (`RECORDS_LIVE=4`) não teve polígono em 900 quadros. Repetir (`lv2`, `lv3`) e ver com `tr8-k` o que ela perde.
4. Limpar: tirar `LEFT_CHUNKS` (refutada), decidir `GUARD_PARTS`, `LEFT_KEPT` e `watch/trap.rs`. Testes completos e clippy não foram
   rodados com este código. Estas rodadas ainda não estão em MEASUREMENTS.md; os números estão no fim de SUSPEITAS.md.

**A fila** em `.local\batch-plan.psd1` segue com `sl1`, `lv2`, `tr8`, `lv3`, `mk4` e `st1-k`. Próximos livres: build `next112`, D-089.

## Atualização de 2026-12-23, 10:20

**Parado a pedido do usuário**, que vai atualizar o programa do agente. Nada rodando: lote e cortador de rodadas encerrados, fila
vazia, saves restaurados. O pedido em aberto é dele, de 23/12 às 07:00: depurar três defeitos de imagem (S35, S36, S37).

**Pronto e enviado ao `vilowka`** (`60621987`, `10de79df`; 559 testes do `victory-gpu` e clippy limpos; os testes do
workspace inteiro, em série, não foram rodados nesta versão):
- D-087 `VICTORY_KEEP_FULL`: a textura antiga fica até a nova chegar. Era a causa dos pretos e do rosto da Lúcia todo preto.
- D-088 `VICTORY_LATE_BLOCK` (perfil low): fim de quase todos os polígonos de lixo na janela da cela.
- Sem custo que se meça em 40 min andando (`abflb-k`). `target\diag` já é o exe com LTO dessa versão (igual a `target\next88`).

**O que falta, em ordem:**
1. **S35b, o buraco de um quadro no rosto** (~20 em ~8.000 quadros). Falta geometria: vê-se a cela através do rosto. Doze chaves já
   inocentadas (lista na S35). Pista: com `VICTORY_WC_NO_BACK=0` não vi nenhum nos quadros que olhei, então é provável que uma página subida da memória do
   título cubra com bytes velhos o que um shader escreveu ao lado. Ler `take`, `copy_stale` e `merge_page_under_writes`
   (`shadow.rs`) e `piece_at` (`land.rs`): o que acontece com esses bytes depois que a escrita pousa sem voltar à memória do título.
   Ideia: guardar as faixas de 64 KiB ou mais que os shaders escreveram e, ao subir uma página sobre elas, mandar só as palavras
   que o título mudou. A D-040 descartou isso para todas as páginas; aqui seria só para essas faixas.
2. **Restos da S36** no escritório (510–600 s: calça, colar, mão esticada): parecem a mesma causa; medir com a mesma correção.
3. Uma vez a tela teve blocos pretos de 16x16 (`g1x2-k`, quadro 3781): só anotado.
4. S37: a boca da Lúcia aparece e muda de forma; a sincronia com a voz não foi conferida.
5. Depois, os 30 fps. CPU e placa limitam juntas (~47,7 ms parado, placa parada só ~1,6 ms): faltam ~14 ms nas duas. Maior alavanca
   conhecida: levar as comparações de cópias para uma fila de compute nossa (~1,5–2 ms).

**Como repetir um teste de piscada (5,5 min por rodada):** as ferramentas estão em `.local\ferramentas`, cópia do `%TEMP%`.
- Fila: `q.py fllb2-k <nome>-k next88 "VICTORY_POP_FOLDER=D:\gtavilow-data\pop\<nome>" CHAVE=valor`; depois `scripts\batch.ps1
  -Exe <exe do jogo> -Hours 24 -Minutes 40` e, à parte, `cutter.sh`, que fecha cada rodada quando a janela de captura acaba.
- Leitura: `holes.py <saida.png> <nome1> <nome2>…` conta as piscadas de 200 a 278 s e monta uma folha com os quadros.
- Builds guardadas: `next67` (v0.3.0), `next76`, `next77`, `next85` (D-086), `next87` e `next88` (D-088, rápida e com LTO).
- As capturas em `D:\gtavilow-data\pop` são só destas contas: podem ser apagadas depois da S35b.
- Próximos números livres: decisão D-089, build `next89`.

## Atualização de 2026-12-11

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
- **30/12, 16:25: chegada à loja.** **Preencher vãos de até 400 ms (`VICTORY_STEADY_FILL=12`) é o que mais ajudou na tela**: 3 a 17 vãos por passada contra 25 a 59 (`rdr1-k` a `rdr4-k`); falta olhar a imagem
  gerada nos vãos longos. Leitores contidos só com o mundo carregado (`VICTORY_DSTORAGE_PLAY=4`, commit `bed36d557`): corrigido, em teste na `rdb1-k`, `rdb2-k`, `pgd1-k` (237, `$TEMP/go23.sh`; a última gravada dos 690 s).
  Tentados e fora do código (cópias em `$TEMP/hold-kept.rs`, `ahead.rs`): segurar a tela de carga (a cena anda por baixo) e ler os arquivos do começo durante os menus (não muda o mundo).
