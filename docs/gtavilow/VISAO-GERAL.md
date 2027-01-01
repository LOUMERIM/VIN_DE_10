# Visão geral do desempenho (31/12/2026, 09:00)

## Onde estamos em 30/12

**Meta (D-105):** 20 quadros reais firmes e 30 na tela pela geração de quadros, com folga. **Hoje:** 30 na tela na cela, no corredor e na loja; reais 19 na cela e no
corredor, 14 a 15 na loja. O que falta é a chegada à loja, onde sobram paradas de 0,4 a 1,8 s.

| O que | Como está | Onde ler |
|---|---|---|
| Trava da placa | duas causas nossas, achadas e protegidas; passadas limpas desde 28/12 | D-094 a D-096, D-100 |
| Memória que crescia | consertada (44 min, parada) | S58 |
| Rostos pretos, cabelo que estoura, polígonos de um quadro, braço do guarda | consertados; o braço em 4 de 5 passadas | D-098 a D-106 |
| Chegada à loja | sobra leitura do disco; 12 leitores ou prioridade baixa não resolvem. Em teste: 4 leitores em prioridade normal | S14, D-108, D-110 |
| Geração: faixas pretas | consertada, vista no jogo | S60, D-111 |
| Geração: fios no rosto, rosto que vira, pontilhado e listras | consertados nos quadros guardados; **falta ver no jogo** (next241) | S62 a S64 |
| Geração: mãos rasgadas nas paradas longas | aberta; a `rdf3-k` guarda os quadros | S61 |
| Custo da geração | 3,8 a 4,2 ms por quadro do jogo, com 2 quadros gerados | `what_each_pass_costs` |

**31/12, 09:35: a v0.4.0 está publicada.** O zip rodou 40 min como sai (19 parado, 20 no corredor, 15 na loja) e 16 min com quadros gerados (30 na tela; 17, 18 e 14 do jogo).
**Uma trava da placa** (`rdf5-k`, 31/12 09:19, com quadros gerados, causa desconhecida, S65) desde 28/12: 18,6 h com eles, 9,5 h sem eles e nenhuma. Contra a v0.3.0, os fps são os mesmos, menos nas cenas a caminho da loja: de 7,7 para 17,5.

**01/01: v0.4.1**, só imagem: as bocas se mexem (D-112) e a roupa sai com a própria estampa (D-113). Mesmos quadros por segundo da v0.4.0 numa partida de 40 min do zip.

**O que espera o usuário:** a escolha de ligar ou não, depois de achada a causa da S65, `VICTORY_STEADY=30` com `VICTORY_STEADY_FILL=12` no `play.ps1`.

## Como estava em 23/12, de madrugada

## O que mudou em 21 e 22/12: de ~14,2 para ~20 fps parado

Números do perfil low na cela, parado. `ms` é o ganho por quadro, medido ligando e desligando dentro da mesma rodada.

| O que | Ganho |
|---|---|
| O título é avisado um quadro antes de que a placa terminou, e grava o próximo enquanto ela desenha (`VICTORY_TELL_AHEAD`) | 58–59 ms por quadro contra 65–68; até um quadro a mais entre o controle e a tela |
| Uploads, present e listas em threads próprias | −4,7, −3,2 e −1,8 a −2,9 ms |
| O que cada desenho lê só é visto de novo quando uma textura mudou; tabelas copiadas de uma vez | −2,9 e −1,5 ms |
| Duas ondas de 32 do console numa de 64 da placa (sombras das lâmpadas e outros) | −2,4 ms |
| Uma preparação para todas as filas; só o que um passo escreveu é atualizado de novo | −2,4 e −2,3 ms |
| Exe com LTO e instruções AVX2 | de ~18 para 19,2 fps, entre rodadas |
| A fatia de cada programa de mesh do tamanho dele (D-082) | −1,3 ms (±0,5) |
| As ajudantes da thread de envio com a prioridade dela (D-083) | −0,8 ms (±0,2) |
| Só as texturas escritas conferidas de novo; as cópias percorridas uma vez (D-083) | −1,1 e −0,4 ms (±0,3) |
| Os buffers das cópias guardados para a próxima; as vistas do heap olhadas a cada 64 quadros (D-084, 23/12) | −1,6 ms (±0,2) e −1,0 ms (±0,2); 20,6 fps parado |
| Das tabelas feitas para um desenho, só os slots que o shader lê (D-086, 23/12) | −0,4 ms (±0,2); ~21 fps parado |
| Alocadores de comando divididos (D-081) | nenhum fps parado; o fim da queda por memória ao andar |
| O passe que sombreia o que os raios acertam fica de fora (sem os raios, nada é acertado) | ~1 ms, não separado do ruído |

- **Três defeitos de imagem vistos pelo usuário (23/12).** Texturas pretas, rostos inclusive, e a boca da Lúcia: a textura antiga
  agora fica até a nova chegar (D-087). Polígonos que piscam: a placa escrevia tarde em memória que o título já usava (D-088).
  Em aberto: a pele do rosto que some por um quadro, 1 a 3 vezes por minuto, e restos pretos de um quadro.
- **Duas quedas com causa e conserto.** A do aviso adiantado: o que a placa escrevia tarde entrava por cima de memória que o título
  já tinha reaproveitado (D-077). E uma no driver da AMD: um registro de sampler num heap de views (D-080), defeito antigo.
- **E uma terceira, só ao andar:** a memória do PC que a placa pode usar (7,46 GB) acabava. Cada alocador de comando ocupava 1 MB
  dela; agora 16 listas dividem um (D-081).
- **Estabilidade:** 40 min com movimento desde o 5º minuto, sem queda, com o `play.ps1` como sai (`mov67-k`): 19,7 fps parado
  (20,4 pela média por segundo), 18–19 andando, ~1 min a 2–13 fps na troca de região, 15–16 depois dela. E 40 min parado com o
  estresse que provocava a primeira queda (`slow60-u1`, com o exe do meio-dia).
- **Imagem (D-085, 23/12):** ~530–760 vistas de buffer por quadro, as que começam fora de 16 bytes, ficavam nulas, e os shaders
  liam zeros nelas. Agora nenhuma. Conferido só na cela, onde a diferença é mínima.
- **Queda rara, aberta (S31):** o título lê um dado dele mesmo que está estragado (`+0xa1fa8e`). Cinco vezes, sempre parado, antes
  e depois da v0.3.0; 40 min com rastreio não a pegaram.
- **23/12: a 20 fps o limite é a CPU, não mais a placa.** Com o mundo a 422x237 o quadro leva os mesmos ~50 ms. Dos 12
  processadores lógicos, 9,7 estão ocupados, e metade da corrente do quadro passa pelas threads que traduzem as listas do jogo.
  Os buffers das cópias guardados e as vistas olhadas menos vezes: −1,6 e −1,0 ms (D-084).
- **Para 30 fps** as duas têm de fazer ~30 % menos: a placa ainda trabalha ~47 ms por quadro.
  Com os cortes de CPU de 23/12 a placa voltou a ficar só ~1,6 ms parada por quadro (`ab84-k`): cortar só um lado não rende mais.
- **Onde podem estar:** as comparações das cópias numa fila de compute nossa (~1,5–2 ms, complexo). O passe
  `34fb51b8` (3 ms) parece limitado pela memória da placa: ~9 ns por pixel, com ~50 leituras e escritas em cada um.

## Diagnóstico geral, segunda rodada (20/12, tarde): mais 10 coisas difíceis de achar

Cruzando os tempos da placa por trecho (`segflip0-k`), a linha do tempo (`tlscan-k`) e as linhas do console de hoje. Em
ordem do que pesa para os 20 fps:

1. **Os programas de mesh que rodam sozinhos custam ~4 ms de placa por quadro.** É o preço do conserto do item 6 de
   hoje: 77 chamadas por quadro de quatro programas grandes rodam cada uma sozinha, com as três esperas da placa cada.
   Em 18/12 não havia nenhuma. Dar a esses programas uma fatia do tamanho que eles pedem (~20 MB) deixaria juntá-los de
   novo.
   **Feito (noite, D-069):** fatia de 32 MiB para eles, 0 chamadas sozinhas, a placa −2,1 ms por quadro (52,3 contra 54,4).
2. **Reproteger páginas custa 22,7 ms de CPU por quadro** (299 blocos por quadro, ~76 µs cada `VirtualProtect`: cada
   chamada faz todos os núcleos esvaziarem a tradução de endereços). Aparece na corrente crítica das threads do jogo
   (2,1 ms). Juntar blocos vizinhos numa chamada só deve cortar a maior parte.
   **Medido (noite, D-070):** os vizinhos já iam juntos; os ~290 são escritos uma vez por quadro. Deixá-los abertos
   (`VICTORY_GUARD_HOT` com folga maior) dobra as cópias para a placa e tira 11 % do fps. Fica como está.
3. **As 6 threads que gravam as listas do jogo usam ~3,5 núcleos** (39 mil chamadas por quadro, ~7 µs cada, 266–280 ms
   de CPU), e as threads do jogo ficam ~10 ms por quadro acordadas esperando núcleo. Dar a elas prioridade menor que as
   do jogo, ou baratear o `bind_as`, alivia a corrente crítica.
   **Medido (noite, D-070):** prioridade menor (`VICTORY_THIN_PRIORITY=-1`) corta 40 % das esperas do título nas travas,
   mas o fps não muda, porque de dia a placa está 88–92 % ocupada. Desligada até a placa deixar de ser o muro.
4. **O fechamento das listas do jogo espera 6,6 ms por quadro pela passada nas vistas do heap** (a thread ao lado gasta
   25,7 ms por quadro nela). É o "Close" de 5–7 ms das threads de lista.
   **Medido (noite):** de 23 ms por passada, ~17 ms são o olhar nos ~35 mil slots nas 4 threads (~2 µs de CPU cada).
   Corte de CPU: só rende fps quando a placa deixar de ser o muro.
5. **A thread de envio espera a placa 9–12 ms por quadro para ler memória do jogo** (uma cópia do jogo, feita pela placa,
   que a CPU precisa ler, a cada ~2 quadros, ~20 ms cada vez; mais 2–7 ms por um fill no anel de constantes). Depois de
   cada espera a placa fica parada atrás da thread.
6. **O write watch percorre 1,5 GB por quadro para achar ~7 MB escritos** (221 perguntas, 7,4 ms). Faixas a até 8 MB uma
   da outra viram uma pergunta só, e o kernel percorre as páginas do meio. Uma distância menor pode baratear.
7. **88 % dos refreshes não copiam nada** (7 628 de 8 616 por quadro; 15,8 ms ao todo). Pular antes as cópias que já se
   sabe limpas tira o custo da chamada.
8. **~1,1 GB do orçamento da placa fica sem uso enquanto ~11 mil texturas esperam em tamanho pequeno.** A regra de espaço
   para em 90 % do orçamento e ainda guarda espaço para render targets; 30 mil texturas foram feitas pequenas por falta
   de espaço. Imagem, não fps.
9. **A memória nova da placa ainda espera ~16 ms por segundo** (~100 esperas por segundo, a maior 43 ms): engasgos.
10. **O nosso trabalho na placa soma ~4,8 ms por quadro**: os vãos entre os trabalhos do jogo 3,2 ms (493 vãos, onde
    ficam as nossas barreiras; ~430 transições de estado por quadro nos prelúdios) e a comparação das cópias 1,6 ms.

Continuam abertos da primeira lista: o 7 (sombras das lâmpadas com 1 onda por SIMD) e o 9 (a lista de compute que esvazia
a placa). O item 8 da primeira lista (`VICTORY_MESH_FLIP`) ficou inconclusivo e desligado.

## O que mudou em 20/12, à noite: a placa 2 ms mais leve, e os cortes de CPU esperam a placa

- **Feito e enviado (D-069):** os programas de mesh grandes voltaram às rodadas seguradas, com fatia de 32 MiB. São 0
  chamadas sozinhas, e a placa faz 52,3 ms por quadro contra 54,4.
- **Medido e desligado (D-070):**
  - deixar abertos os blocos quentes dos guardas (`VICTORY_GUARD_HOT`) não muda nada. Com a folga maior, dobra as cópias
    para a placa e tira 11 %;
  - prioridade menor nas threads de lista (`VICTORY_THIN_PRIORITY=-1`) corta 40 % das esperas do jogo nas travas, mas o
    fps fica igual.
- **A conclusão da noite:** de dia a placa fica 88–92 % ocupada. Os cortes de CPU (itens 2, 3, 4, 6 e 7) não aparecem no
  fps enquanto ela for o muro. O nosso trabalho na placa (item 10) rende no máximo 1–2 ms: os vãos são as barreiras do
  próprio jogo.
- **O que mais pode mexer na placa, nesta ordem:**
  1. as sombras das lâmpadas com 1 onda por SIMD (item 7 da primeira lista), no tradutor de shaders;
  2. a placa parada atrás da thread de envio depois de cada leitura de memória do jogo (item 5);
  3. a sua escolha que falta: o item 8 (mais orçamento de placa para texturas, imagem).
- **A escala 0,4 entrou no perfil low** (D-071, sua escolha, para não mexer mais).
- **Release v0.2.0 publicado:** https://github.com/LOUMERIM/VIN_DE_10/releases/tag/v0.2.0, com o zip anexado (5,8 MB) e o
  código de 15 a 20/12 no `main` do VIN_DE_10 (`690f7ec`). O exe do zip, rodado da pasta extraída, deu **14,20 fps**.
- Commits locais `cf711473c` e `c442f40c4`, não enviados ao vilowka, porque nada deles mudou o fps.

## O que mudou em 20/12, à tarde: a fila de texturas, e a placa é o muro

- **A fila de texturas não trava mais as outras threads por muito tempo** (D-068, em todos os perfis). Uma vez por quadro
  a passada de texturas percorria ~30 mil entradas com a trava presa, e cada vista de textura nova esperava. Agora ela
  percorre de 1 024 em 1 024, soltando a trava entre os pedaços. As esperas por essa trava caem ~40 %, e a thread de envio
  espera os registros dos heaps 4 ms por quadro em vez de 8. O fps ficou igual (12,4–12,5 de dia nos dois lados).
- **Medi onde a placa espera a thread de envio:** só ~8 ms por quadro (os refreshes ~4, as cópias na placa ~1,6, os
  registros dos heaps ~1). De dia a placa trabalha ~72 ms por quadro, ~90 % do quadro. **Mesmo com a thread de envio
  perfeita o ganho máximo seria ~10 %.** Para os 20 fps a placa precisa trabalhar ~30 % menos.
- **O write watch** (6,5 ms por quadro na thread de envio) está no piso do kernel: as duas formas de baratear já tinham
  sido medidas e não rendem.
- **Próximo:** a placa. Por peso: os grupos de mesh (6,4 ms + 2,3 dos draws deles + as esperas entre grupos, item 8), o
  `22f49712` (6,1 ms; com menos registradores rodaria 3 ondas em vez de 2) e as sombras das lâmpadas (1 onda, item 7).
  Cortes de imagem (escala 0,4, configurações) também cortam a placa, mas só entram se você escolher.

## O que mudou em 20/12, de manhã: o lock das guardas e o objeto de mesh que sumia

- **Entrou no perfil low o lock das guardas dividido** (`VICTORY_PORT_GUARD=1`, D-066). As esperas por ele caem de ~100
  para ~20 ms por quadro somando as threads (as do jogo, nas faltas de página, de ~83 para ~19), e os refreshes da thread
  de envio perdem ~4 ms. O fps não mudou: nessas partidas a placa ficou 87–90 % ocupada, então ela também é muro agora.
  Entra assim mesmo porque libera quase um núcleo de uma CPU cheia e encurta a thread de envio.
- **O objeto de mesh que sumia a cada quadro voltou** (item 6, `VICTORY_MESH_BIG`, D-067): nenhum registro roda vazio
  (eram ~1,1 por quadro). Custa 115–150 chamadas por quadro rodando sozinhas e o fps fica igual.
- **A linha do tempo da thread de envio** mostrou onde ela espera: 8 ms por quadro pelos registros dos heaps (a thread
  deles faz ~17 mil vistas por quadro de novo) e 5 ms pelas threads que dividem os refreshes. As threads que gravam as
  listas do jogo usam 2,4 núcleos, a maior parte no caminho de mesh indireto.
- **O fps de dia fica ~10 % abaixo do da madrugada** (12,4 contra 13,8), com a placa igualmente ocupada: o PC está em
  uso. Comparo só partidas alternadas no mesmo lote.
- **Próximo:** os registros dos heaps (copiar uma vista já feita em vez de criá-la de novo), o custo das gravações de
  lista e, de novo, a placa.

## Onde estamos (19–20/12)

- **O fps segue em 13,3–13,8** no corte. Rodadas iguais variam de 13,0 a 13,8, então um ganho de 2–3 % some no ruído; meço
  pelas divisões de tempo da placa e da thread de envio.
- **A thread de envio é o muro.** Com a placa bem aliviada (escala 0,33, tudo no mínimo e os dois passes mais pesados
  desligados, só para medir) o jogo dá **14,46 fps** e a placa fica 21 ms por quadro parada esperando a thread. A thread
  trabalha ~59–62 ms por quadro (refreshes 14–19, cópias na placa ~8,5, write watch ~7, bytes sob os voos ~5–7,
  planejamento ~5–7, esperas pelos registros dos heaps ~6). **Para 20 fps a thread precisa cair ~30 % e a placa ~25 %.**
  Os cortes de imagem sozinhos não passam de ~14,5.
- **Entrou no perfil low** (D-064, commits locais): a comparação das cópias na placa só onde o heap grande mudou (a placa
  gasta 1,5 ms nisso, contra 3,0), o fill do anel de constantes sem esvaziar a placa (+2,2 %), e as recusas do kernel ao
  write watch lembradas (~125 perguntas por quadro a menos). A imagem com o perfil novo é a mesma (`cap-new19-k`).
- **Medido e descartado:** grupos de mesh maiores (o custo por chamada não muda, 768 MB de VRAM), juntar as conversões do
  mesh (0,09 µs cada), o write watch sem o reset do kernel (`ASK_NORESET`: a pergunta fica mais cara), o fill no modo 1.
- **O otimizador do VODKA:** compilei o tradutor deles e traduzi os nossos passes pesados. Contra a nossa tradução no
  modo exato ele dá +0,6 % de instruções no total (de −55 % a +44 % por passe); contra o nosso perfil low de hoje a
  nossa sai bem menor. Portar tudo não reduziria instruções. Um padrão deles é melhor (o identificador da thread nos
  shaders pequenos: 119 contra 263 instruções no `a25ed0e3`) e fica para investigar.
- **O perfil low novo inteiro** (D-064 e D-065) contra o de 18/12, alternado: **13,78/13,72 contra 13,44/13,41 fps (+2,4 %)**.
  Enviado ao `vilowka` (`fase/1-unificacao`). D-065: os allocators das nossas listas resetados fora da thread de envio
  (a placa parada atrás dela −3 ms por quadro) e só texturas esperando ficar residentes (−70 % das esperas).

## Diagnóstico geral: as 10 coisas mais difíceis de achar

O que só aparece cruzando medidas, em ordem do que pesa:

1. **A thread de envio limita tudo a ~14,5 fps** (`ceil-k`). Por isso todos os cortes de imagem de 17/12 pararam em ~14:
   aliviada a placa, ela espera a thread. É o trabalho principal daqui para a frente.
2. **A memória nova da placa espera ficar residente ~3 100 vezes por minuto** durante o jogo: ~3,6 s de espera por
   minuto, ~5 ms por quadro, picos de 51 ms (engasgos), parte na thread de envio. **Melhorado** (D-065): com
   `VICTORY_WAIT_RESIDENT=textures` (só texturas esperam) as esperas caem ~70 %.
3. **Um fill de 384 bytes esvaziava a placa a cada quadro:** o anel de constantes do título fica no heap de 174 MB que os
   shaders declaram escrito inteiro, e cada fill esperava todos os voos. Corrigido (`VICTORY_FILL_TITLE=2`).
4. **A comparação das cópias na placa era um heap só:** 94 % dos 380 MB lidos por quadro, para achar ~48 pedaços mudados.
   Corrigido (`VICTORY_HOT_COMPARE`).
5. **O kernel recusava as mesmas ~200 perguntas por quadro** ao write watch. Corrigido (`VICTORY_KEEP_REFUSALS`).
6. **Um objeto de mesh some a cada quadro:** um registro indireto por quadro pede mais grupos do que cabem na fatia de
   4 MB (um programa ocupa 44,5 KB por grupo, cabem 94, e chega-se a pedir 462) e é descartado inteiro. É geometria
   faltando, não custo. **Corrigido** (D-067): o programa que não coube roda as chamadas seguintes sozinho, com todo o
   espaço; nenhum registro vazio mais.
7. **As sombras das lâmpadas rodam com 1 onda por SIMD:** os passes `5cf00dc3` e `0a5ecfee` usam 240–256 registradores
   (o console, ~87), 1,9 ms por quadro sem esconder a latência da memória.
8. **O fim de cada grupo de mesh aparece no draw seguinte:** os stamps da AMD são escritos quando o comando chega, então o
   esvaziamento do grupo cai no draw depois dele (~25 µs × 105 por quadro). O caminho de mesh custa ~9 ms, não os 6,5
   que os grupos mostram.
9. **Uma lista de compute por quadro esvazia a placa inteira:** a espera de valor no começo dela (o compute assíncrono do
   console, aqui na mesma fila) aparece como 7,6 ms de "começo de lista", que é o fim do trabalho de desenho antes dela.
10. **A CPU está cheia:** 8,2 dos 12 núcleos lógicos ocupados; as threads que gravam as listas do título usam 2,7
    núcleos, tanto quanto o próprio jogo. A thread de envio divide o núcleo com elas. **Melhorado:** o reset dos
    allocators saiu da thread de envio (D-065) e o lock das guardas dividido (D-066) devolve quase um núcleo às threads do
    jogo; threads acordadas ainda esperam núcleo ~11 ms por quadro.

Fora da lista, mas útil: os ~243 draws descartados por quadro são do construtor de ray tracing (desligado de propósito) e
dos passes pulados de propósito; não há falha escondida ali.


## O que mudou em 18/12, à noite: a tradução dos shaders

- **O console não guarda o shader "alto nível":** só o código de máquina da placa dele. Nosso tradutor reconstrói o
  shader a partir disso, e o compilador da AMD compila de novo. Comparei os passes pesados: a nossa versão sai com 17 a
  69 % mais instruções que a do console.
- **Seno e cosseno custavam ~10 instruções cada** (uma no console). Tirei duas checagens de casos extremos que não mudam
  nada visível (D-063, ligado no perfil low): o passe mais pesado caiu de 6,11 para 5,85 ms por quadro na placa, com a
  imagem igual. Isso provou que esses passes são limitados pela conta: menos instruções, menos tempo.
- **O resto da sobra é miúdo** (as instruções de cubemap das sombras das lâmpadas, as contas de endereço das tabelas) ou
  vem do próprio conjunto de instruções da RX 580, não de nós.
- A primeira partida depois dessa mudança recompila todos os shaders (alguns minutos lentos, uma vez).
- **Próximo:** os refreshes da thread de envio, como você pediu.


## O que mudou em 18/12, à tarde: a placa trabalha menos, e a thread de envio volta a ser o limite

O rumo que você deu: a placa primeiro, depois a thread de envio, até 20 fps; depois estabilizar, baixar a VRAM, FSR e
30 travados.

- **Grupos de mesh maiores** (D-061, ligado por padrão): o fallback de mesh junta as chamadas em grupos, e cada grupo
  custa três esperas da placa. Os grupos eram cortados por trocas de stencil, topologia e índice que não precisavam
  cortar. Agora são 107 grupos por quadro em vez de 238, e a placa faz ~3 ms a menos por quadro. A imagem ficou igual.
  **O fps não mudou** (13,3–13,6 dos dois lados): a placa agora espera mais a thread de envio.
- **A fila de compute do jogo é pequena:** ~3,3 ms dos ~65 ms da placa. Rodá-la ao lado do desenho ganharia no máximo
  ~5 %, para uma reescrita grande. Ficou para depois (D-062).
- **O que é nosso na placa é só ~6 ms** (comparar as cópias 3,0 e os vãos entre passes 3,2). O "começo das listas" que
  parecia nosso era o fim do trabalho do jogo, mal atribuído pelos stamps. **O resto, ~58 ms, é trabalho do próprio
  jogo.**
- **A versão sem diagnóstico não é mais rápida** (+1,4 %, ruído). Pode seguir jogando com a de sempre.
- **À tarde a placa ficou ~10 % mais lenta** por algo de fora do jogo (o Parsec estava aberto): todas as rodadas da
  tarde deram ~12,2 fps contra ~13,4 de manhã.

**Onde estamos para os 20 fps (50 ms por quadro):** hoje o quadro é ~74 ms, a placa ~66 ms de trabalho e ~8 ms parada
esperando a thread de envio. A thread deixa a placa parada nos refreshes (~4–5 ms), nas cópias para a memória da placa
(~2 ms) e nos registros dos heaps (~2 ms): cortar isso vale até ~10 %. Para chegar a 50 ms, o trabalho do próprio jogo na
placa tem de cair ~25 %. O que pode fazer isso: a tradução dos shaders (7 dos 13 passes pesados usam 2 a 5 vezes mais
registradores que no console e rodam com uma onda por SIMD), os cortes de imagem (escala 0,4, configurações no mínimo: ~5 ms da placa
juntos) e a fila de compute (até ~3 ms).


## O que mudou em 18/12, de manhã: as imagens a 0,4 e uma espera que não custa nada

- **Imagens a 0,5 e 0,4** em tamanho cheio, mandadas pelo app. A escolha da escala é sua.
- **A thread de envio espera a placa ~8 ms por quadro** por uma leitura do anel de constantes do jogo, que esvazia a fila
  da placa a cada ~7 quadros. Medi o teto com um modo que pula essa espera: o fps não muda (13,4–13,6 contra 13,5–13,9).
  A placa trabalha enquanto a thread espera, então não há o que ganhar ali. Frente fechada.
- **Próximo:** o trabalho da própria placa, a começar pelo nosso (~10 ms por quadro de ~73).

## O que mudou na noite de 17/12: cortes de imagem rendem pouco agora

Medi, alternados no corte, os cortes que mudam a imagem (você liberou). Média de duas rodadas cada, contra a base de
13,43 fps:

| Corte | fps | Ganho |
|---|---|---|
| Escala de render 0,4 (768x432 em vez de 960x540; agora o ajuste aceita até 0,33) | 13,92 | +3,6 % |
| Configurações do próprio jogo no mínimo (sombras, LOD, folhagem) | 13,86 | +3,2 % |
| Sombras distantes sem mesh | 13,74 | +2,3 % |
| Os três juntos | 13,94 | +3,8 % |

- **Eles não se somam:** todos param em ~13,9 fps. A placa (~64–69 ms de trabalho por quadro) e a nossa thread de envio
  (~60 ms) estão quase empatadas; quando a placa alivia, ela passa a esperar a thread de novo.
- **Nenhum entrou no perfil low.** Pelo que se perde de imagem, eu não poria; a escolha é sua.
- **O próximo ganho grande** precisa aliviar os dois lados juntos, ou fazer um parar de esperar o outro (hoje cada um
  espera o outro 5–8 ms por quadro).

## O que mudou em 17/12, à tarde: +11 % com outro alocador de memória

- **A thread de envio (o limite desde 16/12) passava 16 % do tempo dela no alocador de memória do Windows**, quase
  metade disso esperando a vez numa trava que todas as nossas threads disputam. Vi isso num perfil de amostras da CPU no
  corte.
- **Troquei o alocador do nosso código pelo mimalloc** (da Microsoft; o VODKA usa o mesmo, com os mesmos ajustes de
  pouca memória). No corte, alternado com o exe anterior: **13,59 / 13,67 / 13,65 fps contra 12,28 / 12,25 / 12,24
  (+11,3 %)**. A placa, que ficava 15 ms por quadro parada esperando a nossa thread, agora espera ~5 ms.
- **Memória:** o processo ocupa ~200 MB a mais, e a RAM livre ficou na mesma faixa de antes.
- **O limite volta a ser a placa** (~94 % ocupada). O maior pedaço do trabalho dela é o nosso fallback de mesh (10,9 ms
  de ~55 por quadro); é a próxima frente.
- **Sem save na rua**, o preset do LMScenova (menos distância de detalhe, menos grama) fica para quando houver um.

## O LMScenova (lido em 17/12): ficar na nossa base

Li o código dele, sem rodar nada. Ele faz o mesmo que nós, por outro caminho: o `larp` (um primo do VIctory) passando
por Vulkan, porque o `larp` exige recursos que o D3D12 da RX 580 não tem. O mesh vira compute mais desenho, como o
nosso; as ondas de 32 rodam em ondas de 64; a luz ambiente é substituta. **Não vale mudar para lá:** a base dele é um
retrato de um projeto que a Take-Two derrubou, sem atualizações; ele trava a placa aos 6–13 min; e mudar jogaria fora o
nosso trabalho de memória para 16 GB e de medição. O fps que ele anuncia (10–11 na cidade) é da mesma ordem do nosso
(12,6 no corte da cela), em lugares diferentes.
**O que vale trazer é o preset gráfico dele:** menos distância de detalhe, menos grama e corte de objetos pequenos.
Temos os mesmos ajustes, mas só os medimos na cela, um interior, onde eles não mudam nada. Para medir, preciso de um save
na rua.

## O que mudou em 16/12 (usando o resto da semana, como você deixou)

- **O perfil low agora deixa de fora a neblina com as nuvens e os raios das sondas de tela** (D-058). A captura sai limpa.
  Medido alternado no corte: **12,37 / 12,55 fps contra 11,62 / 11,77 da base (+6,5 %)**.
- **Os ~24 ms do "começo das listas" não eram nossos.** Com a neblina e os raios fora eles foram a zero. Os prelúdios
  (o nosso preparo antes de cada lista) custam só 0,6 ms por quadro, e as comparações de cópias 3,0 ms.
- **O limite agora é a CPU da nossa thread de envio.** A placa fica ~12 ms por quadro parada esperando por ela, e a
  thread trabalha ~80 dos ~90 ms. Os maiores pedaços: atualizar as cópias da memória do jogo (24 ms), esperar os
  registros dos heaps (11,6), proteger os bytes do jogo durante os envios (9,5), as cópias na placa (8,3). **Essa é a
  próxima frente:** tirar trabalho dessa thread ou dividi-lo entre outras. A CPU tem núcleos sobrando (7 de 12 usados).
- **Primeiro passo nela (17/12, D-059):** `VICTORY_PORT_JOURNAL=1` no perfil low, que adianta a sincronização dos heaps:
  a espera cai ~4 ms e o fps sobe 1,3 % (quatro pares alternados, 12,56 contra 12,39 no corte).
- **Correção portada:** em placas de ondas de 64 como a RX 580, um tipo de shader do vidro numerava errado metade das
  lanes, e as janelas ficavam com faixas (`vodkardna` #141). O tradutor foi para a versão 6: **a primeira vez que você
  jogar depois de atualizar, os shaders são traduzidos de novo** (a carga demora mais uma vez). Chegou ao mundo sem
  erro; as janelas não foram conferidas em captura.
- **Fontes:** a Take-Two derrubou por DMCA em 15/12 o `larp` e mais oito projetos, pedindo também os forks deles. Os
  nossos (ViLowka e VIN_DE_10) não estão no aviso e seguem no ar. O argumento é recompilar os binários do console:
  vale você pensar no risco de manter o VIN_DE_10 público.
- **LMScenova** (o `larp` na RX 580 por Vulkan, via vkd3d-proton): 9–18 fps, conforme o lugar. Rodar o nosso por
  cima do vkd3d-proton remendado é um candidato grande. Eu não baixo nem rodo os binários dele (regra fixa, mesmo com a
  sua permissão). Dá para: você testar o LMScenova na cela e me dizer o fps, ou extrair a pasta `codigo` do zip em
  `D:\gtavilow-data\lmscenova-src` para eu compilar o vkd3d-proton a partir do código.

A anterior (11/12) está no histórico do git. Números detalhados em MEASUREMENTS (10 a 15/12); decisões em DECISIONS
(D-043 a D-057). Médias de 4 a 8 minutos depois da carga do mundo, rodadas alternadas (D-048).

## O que mudou em 15/12 (parei no limite semanal: 74 % de 60 %)

Você dispensou as sombras do cabelo, os reflexos e a dispersão. No corte, mesma cena, duas rodadas de cada:

| O que saiu | fps |
|---|---|
| nada (base) | 11,60 / 11,60 |
| sombras do cabelo + neblina e nuvens | 12,00 / 11,88 (+3 %) |
| os mesmos + os raios das sondas de tela | 12,21 / 12,84 (+5 a +11 %) |

- **A "dispersão" é a neblina volumétrica com as nuvens.** Usei o grupo "fog" do fork `oldwolf` (feito para a RX 580).
  Sem ela a imagem sai limpa: a vista pela janela fica até mais nítida e o céu mais azul.
- **Sombras do cabelo fora deixam quadrados escuros** em volta do rabo de cavalo, nas costas, então elas ficam ligadas.
- **Feito em 16/12 (D-058):** o perfil low agora deixa de fora a neblina com as nuvens e os raios das sondas de tela, que
  você aprovou. A captura com o cabelo ligado sai limpa: sem quadrados, sem neblina, a luz igual à da base. Ganho
  esperado: ~+5 a +10 % no corte.
- **Os reflexos não saem, por dois motivos.** O passe de 3,5 ms que eu chamava de "reflexos" é a resolução das sondas de
  tela: a luz ambiente depende dele, e sem ele o dia fica preto. E os reflexos de verdade custam ~0 ms aqui.
- **Os raios das sondas de tela** (luz rebatida do que está na tela) não estavam no seu pedido. O `oldwolf` diz que sem eles
  "a imagem fica igual", e eles dão a maior parte do ganho acima. Você aprovou em 16/12.
- **O começo das listas (~24 ms; em 16/12 se viu que eram da neblina, não nossos):** a rodada que mede cada lista sozinha mostrou 60 "prelúdios" por quadro, quase o mesmo
  número de começos de lista medidos (61,7). O prelúdio é a lista nossa que vai antes de cada lista do jogo, com as
  transições de estado das texturas e as cópias entre profundidade e cor. Sozinhos eles somam ~10 ms: é o primeiro
  suspeito. Apareceu também outra conta nossa, as "comparações de cópias" (~10 ms em 24 listas). A hipótese de um custo
  fixo grande do driver em cada lista perdeu força (a lista mais curta leva 0,07 ms).

## Rumo aos 30 fps: a frente escolhida na noite de 14 para 15/12

Você pediu a frente de maior ganho teórico, de qualquer tamanho, sem tirar a essência do jogo (MEASUREMENTS, 14/15/12):
- **No corte o limite hoje é a placa:** ela tem trabalho na fila ~97 % do quadro. A CPU não está saturada (7,3 de 12
  núcleos); o resto é uma cadeia de esperas atrás da placa.
- **O tempo da placa por quadro (~85 ms):** 62,7 ms são passes do jogo, e **~22 ms (~25 %) não são do jogo**: o nosso
  trabalho no começo de cada lista, esperas entre envios, a placa parada.
- **A conta honesta:** 30 fps são 33 ms de placa por quadro, e só os passes do jogo já são 62,7 ms no corte. Mesmo
  zerando o nosso, chegar a 30 pede cortar metade do trabalho do jogo, ou seja, efeitos inteiros. 20 fps pedem zerar
  quase todo o nosso e cortar ~20 % do jogo. Dá para ir bem além de 12, mas 30 na RX 580 só com gráficos bem básicos.
- **A frente escolhida: o tempo da placa fora dos draws e dispatches do jogo (~22 ms).** Medido na madrugada de 15/12
  (stamps novos): os vãos entre os passes são só 3,7 ms; **o começo de cada lista é 14,4 ms por quadro** (49,6 listas);
  o resto (~8 ms) é fim de lista, troca de envio e placa parada. Mas o começo das listas inclui as limpezas e cópias do
  próprio jogo, que o medidor ainda não conta como trabalho (sem compressão nos alvos ele sobe para 20,7 ms: as
  limpezas perdem o "fast clear"). **Resolvido na mesma madrugada (`seg-ops-k`):** com as cópias, limpezas e resolves do
  jogo contados como trabalho (1,7 ms), **o nosso preparo no começo das listas é ~24 ms por quadro (~26 % da placa)**:
  as cópias da memória do título para as cópias na placa e as transições, antes da primeira coisa do jogo em cada uma
  das ~62 listas. **É o maior alvo sem tocar na imagem.** Próximo passo: separar nesse preparo cópias, transições e o
  resto. Depois: juntar as cópias num ponto só por envio, ou numa fila de cópia que corra ao lado do trabalho gráfico,
  e não copiar o que não mudou. Teto: ~24 ms de ~90, ou +35 % de fps no corte, se a placa seguir o limite.
- **A segunda frente, para "gráficos básicos":** os efeitos do jogo já têm nome e custo: resolução das sondas de
  tela 3,5 ms (era "reflexos": essencial, 15/12), cadeia de dispersão 3,4, máscaras de sombra do cabelo 1,9, iluminação global 1,4, luzes por raymarch. Um perfil que os
  barateie ou tire é escolha sua, efeito por efeito, com capturas.

## O release v0.1.0 (publicado em 14/12, 23:57)

https://github.com/LOUMERIM/VIN_DE_10/releases/tag/v0.1.0. Ele saiu quando uma rodada do exe do release passou de 12 fps
(12,09, com pessoas e carros 0,5 e sem sombras distantes; 11,84 e 11,81 nas outras duas). **Falta anexar o zip:** pelo
navegador do app não dá. Na página do release: Edit, arraste
`D:\gtavilow-data\vin_de_10-release\VIN_DE_10-v0.1.0-win64.zip` e clique em Update. Depois apague o aviso "O zip ... entra
neste release em seguida". O exe do zip foi compilado sem os caminhos do seu usuário.

## O que mudou em 14/12

- **Fontes:** VODKA v0.7.0–v0.7.3 e o novo `vodkardna` (VGLALALA/vodka-rdna, o VODKA para Radeon RDNA 2–4). Nenhum dos
  dois cita Polaris. O que serviu foi portado e medido abaixo; o resto está em FONTES (14/12).
- **Teste de profundidade antes do pixel shader** (D-056): o console pede isso em 3 023 dos 12 127 programas de pixel.
  Neutro na RX 580 (o driver já testava antes nos que descartam). Fica ligado, como no console.
- **Mesh como vertex shader** (D-055 revista): a imagem está certa. O vidro "sumido" de 12/12 era o personagem em outra
  pose, porque a comparação pegou outro instante. **Mas não ganha fps:** 11,39 ligado contra 11,54 desligado, com os
  mesmos draws. Fica desligado.
- **Sombras distantes do sol sem os draws de mesh** (D-057, `VICTORY_SKIP_SHADOW_MESH=1`): +1 a +4 %, trocando as sombras
  distantes do cenário. Desligado; a escolha é sua (decisão 5).
- Commits locais, sem push: `9ad7dc532`, `23f575af1`, `73a1cc74b` (de 12/12), `9536c64b4`, `e97fda916`, `0c4f25267`.

## O que mudou em 12/12

- **Publicado:** [LOUMERIM/VIN_DE_10](https://github.com/LOUMERIM/VIN_DE_10). É uma cópia limpa da árvore de 12/12, sem o
  histórico, porque o histórico tem o e-mail do usuário e, em 4 commits de 28–29/11, o caminho do executável com o nome
  da release. O README de lá é este `docs/gtavilow/README-PUBLICO.md`.
  - O CI de lá não tem placa. Um teste que exigia ondas de 64 agora é pulado sem placa (commit local `23f575af1`).
  - O README não pode citar switches que o código de lá não tem (o teste `documented_switches_are_read`).
  - A terceira rodada do CI (`8270b1a`) ainda não tinha terminado quando paramos.
- **Fontes revistas** (FONTES, 12/12). O que serve ao fallback de mesh é o "mesh como vertex shader" do fork RX 580 do
  Old Wolf (+20 % lá).
- **Envio por partes e custo fixo de cada envio: neutros** (D-053, D-054). O lado da CPU tem um teto de ~14 % no corte.
- **Mesh como vertex shader (D-055):** portado, atrás de `VICTORY_MESH_VS=1`, desligado. 98 % dos programas de mesh se
  qualificam. No jogo ainda falta pelo menos um draw (o vidro fosco da janela some), e o jogo desenha metade dos draws:
  por isso os 11,5–13 fps dessas rodadas ainda não contam. **É o próximo passo:** achar os pipelines que param de
  desenhar no modo novo.
- **Sem push para o vilowka** desde `b73d5a513`: os commits locais `9ad7dc532` (o switch) e `23f575af1` (o teste) e os
  docs de hoje esperam o mesh como VS sair com a imagem inteira.

## Onde estamos

| Configuração | fps no mundo | 06/12 |
|---|---|---|
| **Base** (perfil low, 1920x1080) | **~10,1** | ~6,7 |
| **Corte** (960x540, `VICTORY_RENDER_SCALE=0.5`) | **~11,6** | 11,29 (com 4 passes pulados) |
| O mesmo, com outra janela por cima do jogo | −9 % | — |

- Metas (D-002): 20 fps, depois 30. Para 20 fps a placa e a thread de envio precisam ficar ~2× mais rápidas; para 30, ~3×.
- **Um quarto dos pixels dá só +13 %**: os dois limites estão perto um do outro.
- **Jogue com o jogo sozinho na tela.** Com outra janela por cima, ou o jogo sem o foco, o Windows compõe a tela, e cada
  `Present` espera ~14 ms (11/12). Com o jogo sozinho na tela, 0,2 ms. Tearing não resolve com a tela composta.

## O que mudou desde 06/12

- **D-043 a D-046**: laços com limite de voltas corrigido, o `c3878` e os cinco compute da introdução desenhados de novo,
  formas de float exatas e baratas da GCN.
- **D-047**: o título vê os próprios saves (as rodadas que paravam eram o save).
- **D-049**: o produto legacy simples (`VICTORY_GCN_FLOAT=23`), por escolha do usuário: **a base foi de ~7 para ~10 fps**.
- **D-050**: texturas pequenas em vez de nada quando falta lugar na placa (o fim dos rostos pretos).
- **D-051**: as contagens de registradores do RGA não viram fps; só o jogo decide.
- **D-052 (hoje, as ideias do VODKA)**: threads de lista em metade das CPUs (6): +2,8 % no corte. Neutros: o build (LTO
  "fat" + AVX2: +1,3 %), o tearing, o `Present` numa thread própria, os floats subnormais zerados.
- **Hoje também**: a thread de envio não varre mais todas as cópias na memória da placa a cada envio (era 6,5 % dela):
  fps neutro, porque a placa é o outro limite, mas é CPU a menos no caminho crítico.

## O que limita

**A placa**: 89–93 % ocupada na base e ~90 % no corte. A maior parte é compute: o fallback de mesh (a RX 580 não tem
mesh shaders) e uns 20 programas pesados do título.

**A thread de envio**, no corte: ~68 ms de trabalho num quadro de ~87. A placa fica ~14 ms por quadro parada, esperando
essa thread preparar a próxima submissão. Por quadro: passos das listas ~20 ms (refreshes ~12, quase todos sem nada
a copiar), cópias na memória da placa ~12, espera pelos registros dos heaps ~9, bytes do título sob os voos ~9, plano
dos passos na placa ~7, write watch ~5–6. Não há um item grande sozinho. No perfil (11/12, `Present` rápido):
`NtGetWriteWatch` 12 %, o driver da AMD criando descritores 8,5 %, `Host::submit` 7 %.

**As threads de lista**: 6 threads, ~2,3 núcleos. 71 % delas no `bind_as` (o fallback de mesh: `execute_indirect` e
`end_mesh_run`). O driver da AMD (`fn_ee10`) leva 15–19 % delas criando descritores.

**O próprio jogo**: ~50 threads, ~2,7–3 núcleos. A CPU inteira usa ~6,6–7,3 dos 12 núcleos lógicos.

**Memória**: o jogo reserva ~18,4 GB num PC de 16 GB; RAM livre ~1,5–2 GB; memória compartilhada com a placa ~4 GB.

## O que já foi medido e não rende (para não refazer)

Build otimizado (LTO, AVX2) · tearing · `Present` numa thread própria · floats subnormais zerados · 3 buffers na swap
chain (+1,2 %) · registradores pelo RGA (D-051) · `VICTORY_SHADER_OPT=127` · formas de float da GCN sozinhas ·
configurações do título no mínimo · menos barreiras do título (+1 %) · dois grupos de 32 por onda (+2 %) · cortar a
submissão atrás da cópia · guardar onde as reservas acabam no write watch (as recusas custam 0,86 ms).

## O que vamos fazer: os candidatos, pelo que esperamos ganhar

| # | O que | Ganho esperado | Custo | Risco |
|---|---|---|---|---|
| 1 | **Densidade de pessoas e carros** no perfil low (`VICTORY_CROWD`/`VICTORY_TRAFFIC`, já prontos) | +4 % a 0,5 (medido) | nenhum | menos gente e carros na rua |
| 2 | ~~Envio por partes~~ e ~~custo fixo de cada envio~~ **medidos em 11 e 12/12: neutros** (D-053, D-054). O custo está espalhado (refreshes 13 ms por quadro, heaps 10, passos na placa 8, cópias na placa 8, write watch 7); o renderer port 2 e o port RT não mudaram o fps. Sobra o `cold_skip` do VODKA (a volta pelas páginas dos refreshes), sem medida de quanto rende | teto de ~14 % no corte (a placa já trabalha ~86 % do quadro) | médio | baixo |
| 3 | **Fila de compute** (async compute): a GCN tem 4 ACEs paradas; hoje tudo vai para uma fila só | incerto, talvez +5–15 % na placa | alto: reescrita de filas e sincronização | travas e corridas na placa |
| 4 | **Fallback de mesh mais barato**: o mesh como vertex shader deu neutro (14/12, D-055) com a imagem certa. Antes de outra aposta, medir quanto do tempo da placa o fallback toma de fato (os `rtstamps` dos runs de mesh) | incerto | médio | baixo |
| 4b | **Sombras distantes sem os draws de mesh** (`VICTORY_SKIP_SHADOW_MESH=1`, pronto, D-057) | +1 a +4 % no corte (medido) | nenhum | sombras distantes do cenário somem |
| 5 | **Otimizador de shaders do VODKA** (13 mil linhas contra 2,3 mil, mesma origem) | +2,4 % lá com a placa no limite | médio: contar instruções antes de portar | D-051: menos instruções nem sempre dá fps na RX 580 |
| 6 | **Menos write watch e menos refreshes** na thread de envio | pequeno enquanto a placa limitar | médio | baixo |

**Recomendação**: o 1 e o 4b agora, se a imagem com menos gente e sem as sombras distantes servir (juntos, uns +5–8 %).
O lado da CPU tem pouco a dar no corte (11 e 12/12: a placa já trabalha ~86 % do quadro). O que falta para o corte sair
de 11–12 fps está no trabalho da placa. A aposta grande que sobra é o 3 (dias de trabalho); o 5 é menor e mais seguro.

## Decisões para o usuário

1. Pôr a densidade 0,5 (ou outro valor, de 0 a 1,5) no perfil low?
2. A frente escolhida em 15/12 é o tempo da placa que não é do jogo (acima). Seguir nela? A fila de compute (3) e o
   otimizador de shaders do VODKA (5) ficam depois.
6. Anexar o zip ao release v0.1.0 (acima).
7. ~~Quais efeitos perder?~~ Respondido em 15/12: sombras do cabelo, reflexos e dispersão (acima, o que deu).
8. ~~Desligar os raios das sondas de tela?~~ Sim (16/12, D-058): estão fora do perfil low.
3. Jogar com o jogo sozinho na tela (o estado rápido): vale um aviso no `play.ps1`?
4. O VIN_DE_10 recebe o código novo a cada etapa validada, ou só em marcos? (Em 14/12 você pediu um release.)
5. Pôr o `VICTORY_SKIP_SHADOW_MESH=1` (sombras distantes do cenário fora) no perfil low?

## Ferramentas

- `scripts\batch.ps1` + `.local\batch-plan.psd1`: rodadas em lote, alternadas. `-DryRun` marca as entradas como feitas
  (apague-as de `.local\batch-done.txt` depois).
- `.local\analysis\world.py`: fps de 4 a 8 minutos depois da carga, draws, memória.
- `VICTORY_PROFILE` + `.local\analysis\prof.py` / `callers.py`: CPU por thread e função. Guardar o exe e o PDB da
  rodada (`D:\gtavilow-data\prof\<nome>.bin`): um build novo embaralha os nomes.
- `VICTORY_TIMELINE`: a cadeia de alguns quadros, com os timestamps da placa (deixa os quadros lentos).
- A linha do relógio da placa no console: placa parada atrás da thread de envio, `Present`, tearing.
- `scripts\sysload.ps1`: CPU por núcleo e por thread, motores e memória da placa, ao lado de uma rodada.
- Comparar capturas: o quadro N de duas rodadas não é o mesmo instante do jogo. Procurar, na outra rodada, o quadro mais
  parecido na imagem inteira e só então comparar a região (assim se viu, em 14/12, que o "vidro sumido" era pose).
