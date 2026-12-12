# Visão geral do desempenho (11/12/2026)

A anterior (06/12) está no histórico do git. Números detalhados em MEASUREMENTS (10/12 e 11/12); decisões em DECISIONS
(D-043 a D-052). Médias de 4 a 8 minutos depois da carga do mundo, rodadas alternadas (D-048).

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
| 4 | **Fallback de mesh mais barato** (o maior custo da placa e 71 % das threads de lista) | o maior teto, incerto | alto: pesquisa (meshemu, draws por cantos) | imagem |
| 5 | **Otimizador de shaders do VODKA** (13 mil linhas contra 2,3 mil, mesma origem) | +2,4 % lá com a placa no limite | médio: contar instruções antes de portar | D-051: menos instruções nem sempre dá fps na RX 580 |
| 6 | **Menos write watch e menos refreshes** na thread de envio | pequeno enquanto a placa limitar | médio | baixo |

**Recomendação**: o 1 agora, se a imagem com menos gente servir. O lado da CPU tem pouco a dar no corte (11 e 12/12:
a placa já trabalha ~86 % do quadro). O que falta para o corte sair de 11–12 fps está no trabalho da placa: o 3, o 4 e o 5. O 3 e o 4 são as apostas para chegar perto de
20 fps na base, e pedem dias de trabalho cada um.

## Decisões para o usuário

1. Pôr a densidade 0,5 (ou outro valor, de 0 a 1,5) no perfil low?
2. Qual frente grande depois, agora do lado da placa: fila de compute, fallback de mesh mais barato ou o otimizador de
   shaders do VODKA? (O envio por partes e o custo fixo de cada envio foram medidos neutros em 11 e 12/12.)
3. Jogar com o jogo sozinho na tela (o estado rápido): vale um aviso no `play.ps1`?

## Ferramentas

- `scripts\batch.ps1` + `.local\batch-plan.psd1`: rodadas em lote, alternadas. `-DryRun` marca as entradas como feitas
  (apague-as de `.local\batch-done.txt` depois).
- `.local\analysis\world.py`: fps de 4 a 8 minutos depois da carga, draws, memória.
- `VICTORY_PROFILE` + `.local\analysis\prof.py` / `callers.py`: CPU por thread e função. Guardar o exe e o PDB da
  rodada (`D:\gtavilow-data\prof\<nome>.bin`): um build novo embaralha os nomes.
- `VICTORY_TIMELINE`: a cadeia de alguns quadros, com os timestamps da placa (deixa os quadros lentos).
- A linha do relógio da placa no console: placa parada atrás da thread de envio, `Present`, tearing.
- `scripts\sysload.ps1`: CPU por núcleo e por thread, motores e memória da placa, ao lado de uma rodada.
