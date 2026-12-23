# Caderno de suspeitas e de passos

Regra (pedido do usuário, 22/12/2026): toda suspeita que aparecer entra aqui, com o teste que a decide, e só sai com um resultado.
**Commit e release da v0.3.0 só depois de:** rodada estável com movimento (câmera e personagem depois dos 5 min) **e** média de 20 fps.

Estados: **aberta** (sem teste feito), **em teste**, **resolvida** (corrigida e medida), **descartada** (o teste disse que não).

| Nº | Suspeita | De onde veio | Teste que decide | Estado |
|---|---|---|---|---|
| S1 | A placa entrega uma tabela atrasada por cima de páginas do heap do título que já são de outra coisa | `slow60-n1`, `-k2`, `-q1` (quedas) | rodadas com o pouso 60 ms mais lento, sem queda, e a contagem de páginas guardadas | **resolvida** (D-077): `slow60-s1` e `slow60-u1`, 40 min cada, sem queda; 3 notas guardadas |
| S2 | O mesmo acontece sem o aviso adiantado, pelo rodízio de comparações (`VICTORY_HOT_COMPARE`), e pode ser a origem de quedas raras antigas | `slow60-t1`: 5 de 40 casos com `late false` | contar páginas guardadas numa rodada com `VICTORY_TELL_AHEAD=''` | aberta |
| S3 | Os registros de sampler num heap de vistas (D-080) eram efeito de S1: descritores velhos em páginas do heap corrompidas | há registros nossos (`vVIE`) dentro das páginas atingidas | o aviso "a title slot holds a record of the other kind of heap" some com a versão final, em várias rodadas | aberta |
| S4 | As pausas de ~0,5 s a cada 6 s e ~2,5 s a cada 42 s vêm do monitor desligado | tarde de 22/12; o monitor não responde ao DDC | medir por segundo com o monitor ligado e desligado | **confirmada como externa; eu a tinha descartado errado**: as pausas existem em todas as rodadas de 14:17 a 19:28 e de 21:27 em diante, e em nenhuma de 20:05 a 21:20, com exes e chaves diferentes dos dois lados (`ab62-k` as tem com os alocadores divididos). O próprio compositor do Windows para 570–600 ms a cada 6,04 s (`DwmFlush`, 21:38). Não é o jogo nem a camada; o que muda com a hora é o monitor ligado ou não. Medir com o monitor ligado, ou pela mediana |
| S5 | A mediana caiu ~5 % à tarde (19,8 → 18,9) com o exe novo e com o antigo | `rep47-k`, `fin52-d60` | a mesma rodada quando S4 estiver decidida | aberta |
| S6 | Com movimento a média cai: mais desenhos, texturas entrando, memória da placa no teto | pedido do usuário; ~9–14 fps com ~2 000 desenhos (`fin51-k`) | `mov58-k`: fps, desenhos e memória parado, em movimento e parado de novo | em teste |
| S7 | A memória compartilhada passa do teto e uma lista não fecha | `slow60-k1` (7,65 de 7,46 GB, com um build ao lado) | o pico da memória compartilhada em `mov58-k` | **confirmada**: `mov58-k` caiu aos ~500 s com 7 597 de 7 463 MB e 31 MB de RAM livre; ver S9 e S10 |
| S8 | Deixar de fora o que está entre dois trechos do título na mesma página (~150 por quadro) tira algum dado bom da placa | regra 2 da D-077 | imagem com e sem a chave na mesma cena, em movimento | aberta |
| S9 | O pool de listas ociosas encolhe de 256 para 32 quando a memória compartilhada passa de 86 %, e isso piora o que devia aliviar: as listas soltas são refeitas no mesmo quadro (11–42 por quadro, 20–90 ms), a thread que as solta fica para trás e as vivas vão de 1 163 a 2 424 | `mov58-k`: `lists_idle` = 0 e vivas só subindo desde o encolhimento das 23:21:06 | a mesma rodada com o pool sem encolher por essa faixa | **resolvida** por S10: com alocadores divididos a lista ociosa não custa memória e o pool fica em 512; listas feitas por quadro 11–42 → 0–1 (`mov59-k`) |
| S10 | Cada lista viva custa ~1,3 MB de memória compartilhada e ~1,7 MB de memória do processo (um alocador por lista): ~1 250 vivas = ~1,6 GB | regressão sobre `memwatch.csv` de `mov58-k` | medir N listas com um alocador cada contra N listas dividindo poucos alocadores | **confirmada**: 1,00 MB por alocador, com qualquer conteúdo, e ~1,1 ms para criar; com 16 listas por alocador, 0,06 MB por lista (`lists_and_their_allocators`). Correção: `VICTORY_SHARED_ALLOCATORS=16`. **Resolvida** em `mov59-k`: compartilhada 5 982 → 4 671 MB na mesma cena, 16,3 → 19,1 fps parado (180–300 s), e a rodada passou pelo ponto da queda |
| S11 | Threads nossas ficam prontas sem núcleo livre (ou paradas em falta de página) e seguram quadros inteiros: 53 ms em `victory-under-1`, 16 ms em outro | `tl58-k` | repetir a linha do tempo com a memória aliviada; se continuar, olhar as faltas de página do processo | aberta |
| S12 | Um programa de mesh que uma vez não coube na fatia de 4 MB fica "grande" para sempre, e cada rodada com uma chamada dele dá 32 MB a todas e só leva 6: quanto mais se joga, menores as rodadas (12 → 677 → 1 749 chamadas grandes; 147 → 255 → 543 rodadas por quadro, três esperas da placa cada) | trechos da placa de `segfx-k` contra `seg47-k`, e `mov59-k` | `ab-slices-k`: fatia por chamada, do tamanho que o programa precisou (`VICTORY_MESH_OWN_SLICES`) | **resolvida**: 274 → 184 rodadas por quadro para as mesmas ~3 500 chamadas; −1,30 ms (±0,53) entre 44 pares de fases vizinhas |
| S13 | O relógio do núcleo da placa caiu ~35 % em `segnocbv-k` (passes de cálculo 0,54 → 0,91 ms, os de memória iguais), então comparações entre rodadas podem estar erradas | trechos da placa | amostrar o relógio durante as rodadas (`clk.py`) | sem repetição até agora: 1 244 MHz fixos em 40 s; o da memória cai só quando a placa fica parada |
| S14 | Ao trocar de região o jogo passa ~1 min a 1–7 fps: 21 → 31 GB de texturas endereçadas, 23 → 35 mil cópias, janelas de 2,8 → 4,5 GB, e a memória residente do processo cai de 9,3 para 4,9 GB (paginação) | `mov59-k` aos 710–800 s | achar o que cresce (janelas de 4 MB com 70 % das páginas copiadas; texturas da região antiga) e soltar antes | aberta |
| S15 | A varredura de 1 em 1 s solta listas ociosas na thread de envio quando a RAM está apertada: 20–98 ms de parada de cada vez (167 vezes em 18 min em `mov59-k`) | linha "the sweep since the last line", parte `lists` | com alocadores divididos a lista ociosa não custa memória: não soltar; a parte `lists` deve ir a 0 | corrigida no código, em teste (`next61`) |
| S16 | Janelas em grade fina ou só da ponta (`VICTORY_WINDOW_KB`, `VICTORY_WINDOW_TAILS`) põem a mesma memória do título em duas cópias; o que a placa escreve numa não aparece na outra | `win1m-k` caiu em `+0xa1fa8e` lendo 0x2b75edb2f0, aos 265 s, parado | a mesma rodada sem as duas chaves por 40 min sem essa queda | chaves deixadas desligadas; em teste junto da rodada final |
| S17 | Andando, a placa fica 8,3 ms por quadro sem trabalho (de ~60), contra ~4 parado: aí o limite volta a ser a CPU (tradução das listas, valores esperados na memória, a thread de envio) | `mov61-k`, 300–540 s | ver por quem a placa espera e tirar | aberta |
| S18 | A thread de envio trabalha 47 de cada 52 ms e deixa a placa parada ~5 ms. Os passos das listas levam 23,8 ms, 14,2 deles em 5 350 atualizações de cópias, das quais 4 658 já se sabe que não copiam nada; perguntar (1,9), comparar (2,6), achar as cópias (1,0) e anotar (0,9) somam só 6,5 | linha "preparing per frame, the submitting thread" de `mov61-k`, 180–300 s | medir os ~7,7 ms restantes (juntar, repartir e esperar threads) e tirar da lista as que nada copiam antes de chegarem ali | aberta: a próxima frente |
| S19 | O ganho de fps que atribuí aos alocadores divididos (16,3 → 19,1) era quase todo a ausência das pausas de S4 na hora de `mov59-k` | medianas parado: 18,91 antes, 18,98 depois | comparar pela mediana | **confirmada**: o que D-081 dá é memória (−1,3 GB) e o fim da queda em movimento, não fps parado. Textos corrigidos |
| S20 | A thread de envio perguntava ao Windows o estado da tecla F3 a cada quadro, e essa pergunta para junto com as janelas do sistema: 183 de 523 amostras dela em `prof62-k` | perfil da thread | tecla seguida por uma thread própria (`panel.rs`) | corrigida |
| S21 | As threads que ajudam a de envio esperavam por um núcleo (prioridade normal com a CPU cheia) | A/B `ab63-k` | `VICTORY_HELPERS_ABOVE=1` | **resolvida**: atualizações de cópias −5,5 ms (±0,1), mediana −0,83 (±0,23) |
| S22 | Depois de cada cópia do título todas as texturas da submissão eram conferidas de novo; e três passadas iguais pelas cópias de todas as listas | perfil; código | `VICTORY_TEXTURES_KEPT=1`, `VICTORY_PLAN_UNION=1` | **resolvida**: média −1,09 (±0,26) e −0,36 (±0,26); com as duas alternando, 20,06 fps de média parado (`ab65-k`) |
| S23 | O quadro inteiro vai para a placa num envio só, preparado em ~35 ms: ela acaba o quadro anterior e fica 5–10 ms parada até ele sair | linha do tempo `tl58-k`, 21 quadros, sempre o mesmo desenho | cortar o envio no meio (`VICTORY_SPLIT_SEND=3`, agora também dentro de uma parte pesada) | **descartada**: o corte custa +4,5 ms à thread e a parada não muda (−0,1 ±0,9); mediana +1,0 (±0,5) |
| S24 | O teste `what_the_title_puts_in_beside_a_guard_is_told` ficou preso num laço quando os testes rodaram em paralelo (em série passa); ele é de antes destas mudanças e testa uma chave desligada | `cargo test --workspace` às 23:31, parado por mim às 23:46 | repetir em paralelo; dar ao laço um fim que diga por que não anda | aberta |

S14, pista nova (`mov67-k`, 738 s): na troca de região a passada nas vistas do heap gasta **202 ms por quadro só com texturas** (parado:
a passada inteira leva 16–25 ms), com a placa sem trabalho ~150 de cada 200 ms porque o título não enviou nada. Suspeitos, em ordem:
fazer as texturas novas dentro dessa passada; ler memória do título que o Windows paginou (o processo cai de 9,2 para 6,1 GB
residentes). Fica para a etapa de estabilidade, depois dos 30 fps (ordem do usuário), se não aparecer algo barato antes.

Testado e deixado desligado: `VICTORY_LAST_NOTES` (perguntar sem travas: −0,1 ±0,4), `VICTORY_REFRESH_SORTED` (as cópias uma a uma:
piora 1 ms), `VICTORY_LANE_PRIORITY=15` (a thread de envio antes de todas: ela fica 10 ms mais curta, mas a mediana piora 2,8 ms,
porque o título passa a esperar).

**Onde estou (22/12, 23:30):** `mov67-k` fez os 40 min com movimento sem queda: 19,7–20,4 fps parado, 18–19 andando, 15–16 depois
da troca de região. Agora: testes, commit, `vilowka`, v0.3.0. Depois: 30 fps (a placa).

## Passos

| Hora (22/12) | Passo | Resultado |
|---|---|---|
| 15:29 | `slow60-k2`: estresse com a proteção da tarde | caiu aos 678 s; a proteção tinha um furo |
| 15:58 | `slow60-p1`: bloco inteiro de fora também depois de uma preparação | ampla demais: 140–240 páginas por quadro |
| 16:15 | `slow60-q1`: só a nota "escrita desde o aviso" e os meios | caiu aos 645 s |
| 17:16 | `slow60-s1`: a nota, sempre | 40 min sem queda, uma evitada |
| 18:09 | `slow60-t1`: contar o que entra antes da nota | 49 páginas em ~10 min |
| 18:32 | `slow60-u1` (next58, LTO): a página inteira | 40 min sem queda; 2 notas (quedas prováveis) e 180 outras páginas guardadas |
| 19:12 | `mov58-k` (next58): parado até 300 s, movimento 300–900, parado 900–1200, movimento 1200–1800, parado | caiu aos ~500 s por falta de memória; 16,3 fps parado (180–300 s) e 11–17 em movimento |
| 19:23 | `tl58-k`: linha do tempo de 14 quadros aos 330 s | 53,2 ms por quadro; um quadro esperou 53 ms por `victory-under-1` fora dos nossos trechos, outro 16 ms por threads acordadas sem núcleo (S11) |
| 19:32 | bancada `lists_and_their_allocators` na placa | 1,00 MB por alocador; 0,06 MB por lista com 16 dividindo |
| 19:43 | testes da crate com `VICTORY_SHARED_ALLOCATORS=3` e clippy | passam |
| 19:50 | `mov59-k` (next59, LTO): a mesma rodada com movimento, alocadores divididos por 16 | 19,1 fps parado; 15,9 em movimento (300–480 s, 1 266 desenhos), até 23,7; troca de região aos ~720 s com 1–7 fps por ~1 min e volta a 13–14 fps com 1 700–1 945 desenhos; sem queda até 1 090 s (encerrada por mim) |
| 20:25 | testes de mesh e build rápido next60 com fatias próprias (S12) | passam |
| 20:28 | `ab-slices-k` (next60): `VICTORY_MESH_OWN_SLICES` ligada e desligada de 8 em 8 s, com movimento | −1,3 ms com a chave; a troca de região voltou a cair para 2–6 fps (S14) |
| 20:43 | `win1m-k` (next60): janelas em grade de 1 MB e só da ponta pedida em diante (`VICTORY_WINDOW_KB=1024`, `VICTORY_WINDOW_TAILS=1`), com movimento | compartilhada −0,5 GB e RAM livre 3,3 GB, mesmo fps parado; **o jogo caiu aos 265 s** (S16) |
| 20:58 | build next61 (LTO): alocadores divididos, fatias próprias, listas ociosas não soltas (S15) | compilou; usado na linha de baixo |
| 21:06 | `mov61-k` (next61, LTO): 19,0–19,3 parado, 16,6 andando, sem queda até ~1 030 s, cortada por mim | varredura de listas a 0 ms (S15 resolvida) |
| 21:28–22:28 | `ab62-k`, `prof62-k`, `ab63-k`, `ab64-k`, `ab65-k` | S18, S20–S22 |
| 22:28 | `ab66-k`: `VICTORY_SPLIT_SEND` (S23) | perde ~1 ms; descartada |
| 22:44 | `mov67-k` (next67, LTO, `play.ps1` como sai): 40 min com movimento | sem queda; 19,7–20,4 parado, 18–19 andando, 15–16 depois da troca de região |
| 23:29 | testes da crate de GPU com diagnóstico | 555 passam, 0 falham |
| 23:48 | testes do workspace em série; clippy; política | 1 232 passam, 0 falham; limpo; 334 arquivos ok. Em paralelo um teste ficou preso (S24) |
