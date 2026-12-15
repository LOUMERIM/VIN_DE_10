# Visão geral do desempenho (14/12/2026)

A anterior (11/12) está no histórico do git. Números detalhados em MEASUREMENTS (10 a 14/12); decisões em DECISIONS
(D-043 a D-057). Médias de 4 a 8 minutos depois da carga do mundo, rodadas alternadas (D-048).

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
2. Qual frente depois do release do VIN_DE_10: a fila de compute (3, a aposta grande) ou o otimizador de shaders do
   VODKA (5)?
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
