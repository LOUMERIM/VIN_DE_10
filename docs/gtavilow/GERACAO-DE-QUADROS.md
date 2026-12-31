# Geração de quadros presa em 30 fps: plano do porte

Pedido do usuário (24/12): 30 fps e só 30, sem cair em tempestade, explosão ou alta velocidade, sem erro de textura. Está
ligado ao jogo atrás de `VICTORY_STEADY=30`. Na cela já mostra 25,5 a 29,3 por segundo a partir de ~13 reais (24/12, 22:51 a 23:02).
A placa travou na última dessas rodadas (S42) e só voltou com o PC religado.

## De onde vem

- **O gerador:** `mvfg.rs` (1.066 linhas) e `mvfg.hlsl` (694) de `capivaracode-br/LokesAMD` (`HEAD` de 24/12, `eb1438ef0`), GPL-3.0-or-later como o
  nosso, portado por eles do gerador do `ps5-mvfg`. cs_5_1, sem ondas, sem DLL de fabricante. Citar commit e autor no nosso commit.
- **O ritmo:** `gabztoo/LumeGX-RDNA1` `2f4f003e3` ("auto 30": só os quadros que faltam para chegar a 30, em passos de 1,1x a 4x) e
  `02ad77623` (segue gerando com 20 a 25 fps reais e segura o teto depois de um quadro lento).

## O que ele pede de cada quadro, e de onde tiramos aqui

| entrada | no nosso caso |
|---|---|
| imagem sem a interface | o jogo apresenta dois planos, a imagem em 1080p e a interface por cima; o nosso `compose` já os junta. Gerar da imagem e pôr a interface depois, parada |
| profundidade e vetores de movimento | os forks os tiram do despacho do FidelityFX (ampliador 7). **Nós usamos o ampliador do jogo (6)**: copiá-los no despacho de `CS_TAA2_Resolve`, com o tamanho de 768x432. Por fazer: saber qual vaga é qual e o sinal e a escala dos vetores |
| distâncias dos planos perto e longe | das constantes do mesmo passe, por conferir |

## As entradas, achadas (24/12, 19:49)

No despacho de `CS_TAA2_Resolve` (`22f4971293b8fdcc`, 240x135 grupos), quadro 2402 de `cap1` e o próprio programa:

| vaga (tabela da raiz 1, em dwords) | o que é |
|---|---|
| `s1+32` | profundidade, 768x432, formato 19 (D32S8) |
| `s1+80` | **vetores de movimento, 768x432, R16G16_FLOAT, em pixels de renderização** (o programa os multiplica por 1/768 e 1/432; abaixo de 0,01 pixel valem zero) |
| `s1+112` / `s1+160` | imagem do quadro anterior e saída, 1920x1080 RGBA16F |
| `s1+176` | 208 bytes de constantes; começam por 768, 432, 1/768, 1/432 |

O quadro anterior é lido em `uv + vetor * (1/768, 1/432)`: **a mesma convenção do gerador** (`A(p + m(p)) = B(p)`), escala 1, sem inverter.
A projeção (constantes de `s1+168`) dá profundidade = 0,05 / distância: **invertida, plano próximo de 0,05 m, sem plano distante**.

## Passos

1. ~~Achar as entradas no quadro gravado~~ (feito, acima); falta conferir com duas imagens.
2. ~~Portar o gerador e prová-lo fora do jogo~~ (feito com cena de teste; falta com dois quadros guardados do jogo, comparando o do meio com o real).
3. ~~Medir o custo na RX 580~~ (1,8 ms por quadro gerado); falta a VRAM.
4. ~~Pôr na apresentação, com o ritmo preso em 30~~ (feito, e rodado no jogo: passo 5).
5. Primeiras rodadas no jogo (24/12, 22:30 e 22:36): 30,0 por segundo nos menus; na cela, 4 por segundo, porque a carga do mapa deixou o atraso em 1,85 s. Com o teto de 200 ms (22:51 e 22:58): **25,5 a 29,3 por segundo** a partir de 12,8 a 13,7 reais. Faltam os últimos: com o jogo a 13 por segundo o atraso preciso passa de 200 ms, e ~120 de 280 imagens saem 2 ms ou mais depois da hora. Teto passado a 300 ms (`next160`, teste `a_slow_place_still_gets_thirty_on_time`), a provar no jogo.
6. Cortes de câmera: **sinal achado** (`cut1-k`, 25/12): nas constantes (`s1+176`), a palavra do byte 0x64 vira 1 no quadro que começa outra tomada (a do byte 0xA4 não muda nunca). O gerador deixa de gerar entre as duas tomadas nesse quadro; a provar numa rodada.
7. Rodar cenas pesadas por muito tempo.

## O que já está no nosso código

- `crates/victory-gpu/src/mvfg.rs` e `mvfg.hlsl`: o gerador, sem os passes 7 a 9 do original. Diferença: cada quadro gerado tem o seu próprio
  instante, em vez de passos iguais entre dois quadros do jogo.
- `crates/victory-gpu/src/pace.rs`: o relógio. Mostra um passo a cada 33,3 ms do tempo do jogo, com um atraso fixo que só cresce quando falta
  tempo. Um passo ao lado do quadro do jogo mostra o próprio quadro; os outros são gerados. Nos testes dá 30 por segundo sem passo de outro
  tamanho com quadros de 16 a 95 ms, iguais ou não; uma parada longa não é preenchida.
- Prova do gerador (`mvfg::tests`, nos formatos do jogo, por software e na RX 580): um quadrado que anda 80 pixels aparece no lugar certo a
  0,25, 0,5 e 0,75, e o que ele descobre mostra o fundo: 0 de 510.042 pontos errados.
- **Custo na RX 580, 1920x1080 com entradas de 768x432: 1,8 ms por quadro gerado** (1 gerado 2,11 ms, 2 gerados 3,93 ms, medianas de 60,
  já com a passada `CLOSE`, que fecha os furos em coisas que encolhem; sem ela, 1,91 e 3,59). Nenhum gerado: 0,41 ms por quadro do jogo. Cena de teste, simples: medir no jogo.

## Como está ligado ao jogo: `VICTORY_STEADY=30` (`host/steady.rs`; desligado por padrão)

1. Atrás do despacho de `CS_TAA2_Resolve` (reconhecido pelo nome no programa), profundidade e vetores são copiados, sempre para as mesmas duas
   texturas. A lista do quadro seguinte pode ser gravada antes deste ser mostrado, mas não roda antes: a ordem da fila casa cada cópia com o seu quadro.
2. Na apresentação, uma lista nossa gera as imagens que faltam da imagem sem a interface e põe a interface por cima de cada uma.
3. Uma thread nossa mostra cada imagem na sua hora, por uma fila própria de prioridade alta, dona da janela.

**Por que uma fila própria** (`mvfg::tests::queues`, RX 580 cheia com 38 ms por quadro em 5 listas, 3 quadros à frente; 90 cópias de 1080p):

| fila | mediana | 9 em 10 até | pior |
|---|---|---|---|
| desenho, prioridade normal | 5,10 ms | 8,20 | 20,61 |
| **desenho, prioridade alta** | **4,39** | **7,92** | **8,58** |
| cópia, prioridade alta | 1,27 | 1,48 | 1,55 |

A janela só aceita a fila de desenho. Por isso a imagem é copiada assim que fica pronta, e na hora certa só falta mostrar.

**Preso à tela.** O relógio do monitor deste PC foi medido em 60,0008 Hz (16,66639 ms). O passo vira exatamente 2 atualizações da tela, e cada
imagem é entregue no meio de uma delas (a hora anda no máximo 0,1 ms por imagem até lá): 1 ou 2 ms cedo ou tarde não mudam quando ela aparece.
Sem isso, a cada quarto de hora as imagens passariam uns 2 minutos em cima da troca. Numa tela sem múltiplo de 30 (75 Hz), vale só o relógio.

**Ensaio sem o jogo** (`host::steady::tests::uneven_frames_come_out_even`, com `VICTORY_RELAY=2`; janela, fila, relógio e gerador de verdade; quadros
de cinco listas em intervalos sorteados, 10 s medidos de cada etapa, RX 580):

| entram por segundo | placa ocupada por quadro | saem por segundo | gerados | intervalo: mediana | 1 em 100 fora de | de - até |
|---|---|---|---|---|---|---|
| 19,94 (35 a 65 ms) | 38 ms | **30,00** | 263 de 299 | 33,1 ms | 31,7 - 35,0 | 31,7 - 35,3 |
| 12,16 (55 a 110 ms) | 70 ms | **29,95** | 266 de 299 | 33,2 ms | 31,8 - 35,0 | 31,8 - 48,9 |

O 48,9 da segunda etapa é o atraso crescendo uma vez, quando apareceu um quadro mais longo que os anteriores. A imagem do ensaio não vale nada
(texturas vazias): ele prova o ritmo, não o desenho.

Pendências: cortes de câmera (hoje um quadro é gerado também entre as duas câmeras: ver no jogo o que sai e achar o sinal de corte nas constantes do
passe); o painel de informações não aparece nestas imagens; troca de tamanho da imagem não é tratada (o jogo apresenta sempre 1920x1080).

## A conta

Com 18 a 20 fps reais faltam 10 a 12 quadros por segundo. O gerador trabalha um quadro atrás, então o comando responde no ritmo dos
quadros reais e com um quadro a mais de espera. Onde o jogo cair abaixo de 15 fps reais, 2x não chega a 30: as quedas têm de ser tratadas
na origem. A AMD manda evitar menos de 30 fps antes de gerar; o que isso faz na imagem aqui só se sabe vendo.
