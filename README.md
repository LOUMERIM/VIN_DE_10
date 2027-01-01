# VIN_DE_10

> Português · [English summary](#english-summary)

O VIctory num PC fraco. Este é um fork do **VIctory**, a camada de compatibilidade que roda o título de Xbox Series no
Windows, afinado para uma placa de vídeo de 8 GB **sem mesh shaders**: a **RX 580** (Polaris, GCN 4), num PC de 16 GB.

**Aqui não há nada do jogo.** Para rodar, é preciso ter a sua própria cópia. Nenhum asset, trecho do executável, dump de
shader, captura de tela ou screenshot entra neste repositório. O `cargo xtask policy` confere isso em todo commit
([docs/asset-policy.md](docs/asset-policy.md)), e os dados derivados ficam fora do repositório.

## Metas

- **O PC alvo:** RX 580 8 GB, Ryzen 5 4500 (6 núcleos, 12 threads), 16 GB de RAM, Windows 10 22H2 (19045), tela
  1920x1080 a 60 Hz.
- **20 fps do jogo, firmes,** no perfil low, e **30 imagens por segundo na tela** com quadros gerados entre os dele.
- **Sem trocar de hardware.** O que falta à placa é feito em software: mesh shaders (os programas de mesh rodam como
  compute mais um vertex shader), barycentrics e ondas de 32 lanes (a GCN só tem ondas de 64).

## Como usar o release

Cada release traz um zip com o `victory.exe` compilado e os scripts, no layout que o `scripts\play.ps1` espera.
Desde a v0.3.0 é preciso um processador com AVX2 (o próprio jogo já pede).
1. Extraia o zip numa pasta sua (fora da pasta do jogo).
2. Baixe o Agility SDK **1.618.5** da Microsoft: o pacote `Microsoft.Direct3D.D3D12` versão 1.618.5 no nuget.org (o
   `.nupkg` é um zip). Copie `D3D12Core.dll` e `d3d12SDKLayers.dll` de `build\native\bin\x64` para
   `.local\agility\1.618.5\` dentro da pasta extraída. Sem ele, o Windows 10 não tem o shader model 6.6 e o jogo não
   roda. Não use o 1.620: o driver da Polaris não guarda o cache de shaders com ele (D-035).
3. No PowerShell, dentro da pasta extraída:
   `powershell -ExecutionPolicy Bypass -File scripts\play.ps1 -Exe "<pasta da sua cópia>\game_scarlett_master.exe" -Profile low`
4. A primeira vez demora: os shaders são traduzidos e guardados em `%LOCALAPPDATA%\victory\cache` (alguns GB no C:).

O perfil low já desenha o mundo a 0,4 da tela (768x432 internos numa tela 1920x1080), escalado pelo upscaler do próprio
jogo. As opções vão em `-More @{ NOME = 'valor'; ... }`, e aí o comando é com `-Command` (com `-File` o PowerShell recusa o `-More`):

```powershell
powershell -ExecutionPolicy Bypass -Command "& .\scripts\play.ps1 -Exe '<pasta da sua cópia>\game_scarlett_master.exe' -Profile low -More @{ VICTORY_STEADY = '30'; VICTORY_STEADY_FILL = '12' }"
```

- `VICTORY_STEADY = '30'; VICTORY_STEADY_FILL = '12'`: **quadros gerados** (experimental), 30 imagens por segundo na janela (v0.4.0). Custam ~2 fps
  dos quadros do jogo e um pouco de atraso no controle.
- `VICTORY_RENDER_SCALE = '0.5'`: imagem mais nítida, ~6 % a menos de fps.
- `VICTORY_CROWD = '0.5'` e `VICTORY_TRAFFIC = '0.5'`: metade das pessoas e dos carros (+4 %).
- `VICTORY_SKIP_SHADOW_MESH = '1'`: sem as sombras distantes do cenário (+1 a +4 %).

## Onde estamos (01/01/2027)

Quadros por segundo que o jogo faz, pela média de cada trecho, no perfil low (escala 0,4):

| Trecho | v0.3.0 | **v0.4.0** | v0.4.0 com quadros gerados |
|---|---|---|---|
| Parado na primeira cena jogável | 19,1 | 18,8 | 17,2 |
| Andando na cela | 17,0 | 17,4 | 16,4 |
| Andando no corredor | 19,6 | **20,2** | 18,3 |
| Cenas a caminho da loja | 7,7 | **17,5** | 13,7 |
| Chegada à loja | 13,7 | 14,4 | 14,4 |
| Dentro da loja | 14,7 a 16,2 | 14,9 a 15,4 | 13,8 |

São os quadros que o jogo faz, pela média de cada trecho, no mesmo roteiro com o personagem e a câmera em movimento desde o 5º minuto:
uma rodada de 40 minutos da v0.3.0, uma de 40 do zip desta versão e uma de 16 dele com quadros gerados. Com eles, **a janela
mostrou 30,0 imagens por segundo** na cela, no corredor e na loja; nas cenas a caminho dela houve quatro paradas, a maior de 0,9 s.

**A v0.4.1 conserta duas coisas da imagem:** as bocas se mexem quando os personagens falam (nunca se mexiam), e roupa e pele são pintadas com
as próprias texturas (3 a 9 pinturas erradas por abertura antes; 1 em ~7 mil, em 27 aberturas, agora). Os quadros por segundo são
os mesmos: numa partida de 40 minutos do zip, 19,6 parado, 18,0 na cela, 20,0 no corredor e 15,2 a 15,7 na loja, sem erro nem trava.

**Estabilidade**, desde 28/12, quando as duas proteções entraram: sem quadros gerados, nenhuma trava da placa em 9,5 horas (34 rodadas);
com eles, uma em 18,6 horas (73 rodadas), de causa ainda não achada. A v0.3.0 tem os dois defeitos protegidos aqui: troque por esta.

**O que ainda não está bom:** paradas de 0,4 a 1,8 s ao chegar a lugares novos; mãos e mangas rasgadas nos quadros gerados quando o
quadro do jogo demora muito; e, na cena do banco da praia, no começo, a Lúcia de uniforme por 1 a 2 s antes de trocar para o moletom
(7 de 13 aberturas: a roupa nova chega tarde do disco).

O caminho até aqui:

| Data | O que mudou | Ganho medido |
|---|---|---|
| 29/11 | o jogo chega ao mundo na RX 580 (a cena 3D ainda preta) | ~3 fps |
| 05/12 | dispatches de mesh indireto com assinaturas simples | +65 % |
| 05/12 | cópias de todos os buffers do título na VRAM; chamadas de mesh seguradas em grupos | +20 %, +45 % |
| 11/12 | o produto "legacy" do console como produto comum (o usuário escolheu) | ~7 → ~10 fps |
| 14/12 | **v0.1.0**: escala 0,5 opcional | ~11,6 fps |
| 17/12 | o journal do renderer port 6 no perfil low; o mimalloc como alocador do Rust | +1,3 %, +11 % |
| 18/12 | os grupos de mesh seguram as trocas de stencil, topologia e índice; seno e cosseno sem checagens de borda | a thread de envio mais leve |
| 19–20/12 | a comparação das cópias só onde o heap grande mudou, o fill do anel de constantes sem esvaziar a placa, os allocators das listas fora da thread de envio | +2,4 % |
| 20/12 | os programas de mesh grandes nas rodadas seguradas | a placa −2 ms por quadro |
| 20/12 | **v0.2.0**: escala 0,4 no perfil low | +6 % (~14,2 fps) |
| 21–22/12 | duas ondas de 32 lanes do console numa de 64 da placa; uploads, present e listas em threads próprias; tabelas de descritores copiadas de uma vez | −2,4, −4,7, −3,2, −1,8 e −1,5 ms por quadro |
| 22/12 | o jogo avisado um quadro antes, para gravar o próximo enquanto a placa desenha (até um quadro a mais entre o controle e a tela) | 58–59 ms por quadro contra 65–68 |
| 22/12 | uma preparação para todas as filas do jogo; só o que um passo escreveu é atualizado de novo | −2,4 e −2,3 ms por quadro |
| 22/12 | os alocadores de comando divididos entre 16 listas: o fim das quedas por memória ao andar pelo mundo | −1,3 GB de memória compartilhada |
| 22/12 | a fatia de cada programa de mesh do tamanho dele: 274 → 184 grupos por quadro | −1,3 ms por quadro |
| 22/12 | as threads que ajudam a de envio com a mesma prioridade dela; as cópias percorridas uma vez, não três; só as texturas escritas conferidas de novo | −0,8, −0,4 e −1,1 ms por quadro |
| 22/12 | **v0.3.0**: tudo isso no perfil low, e o exe com LTO e AVX2 | ~20 fps |
| 23–24/12 | texturas, rostos e cabelos que piscavam ou estouravam por um quadro | imagem |
| 26–28/12 | duas causas da trava da placa, achadas e protegidas | estabilidade |
| 28/12 | sombreado liso sem barycentrics; salas que sumiam e quadros vermelhos | imagem |
| 24–30/12 | quadros gerados entre os do jogo (opcional) | 30 imagens por segundo na tela |
| 31/12 | **v0.4.0**: tudo isso | ver acima |
| 01/01 | **v0.4.1**: as bocas se mexem; roupa e pele com as próprias texturas | imagem |

- **A CPU é o limite, e a placa vem logo atrás.** Mesmo com o mundo desenhado a 422x237 o quadro leva os mesmos ~50 ms: dos 12
  processadores lógicos, 9,7 estão ocupados. A placa tem ~47 ms de trabalho por quadro.
- **A maior parte da placa é do jogo:** o fallback de mesh por compute e uns 20 programas pesados. O nosso trabalho na
  placa soma ~4,8 ms por quadro.
- **Memória:** o jogo reserva ~18,4 GB num PC de 16 GB. Use um pagefile grande no SSD.
- **Jogue com o jogo sozinho na tela.** Com outra janela por cima, o Windows compõe a tela, e cada quadro perde ~14 ms
  (−9 % de fps).

## O que foi feito (os principais, com o ganho medido)

As decisões estão em [DECISIONS.md](docs/gtavilow/DECISIONS.md) e as medidas em
[MEASUREMENTS.md](docs/gtavilow/MEASUREMENTS.md).

- **Fallback de mesh por compute** (do avatarmanz#20). Os dispatches indiretos de um registro usam assinaturas simples,
  porque o driver da AMD monta na própria placa os comandos das outras (D-038, +65 %). As chamadas ficam seguradas em
  grupos, com três esperas por grupo em vez de três por chamada (D-039, +45 %).
- **As cópias dos buffers do título na VRAM** (D-037, +20 %): a placa procura o que os shaders escreveram, não a CPU.
- **Nenhum pipeline recusado na RX 580** (D-033, D-034): grupos wave32 do console em ondas de 64,
  rasterização conservadora tirada onde a placa não tem, nada de blending em alvo inteiro.
- **Agility SDK 1.618.5, não 1.620** (D-035): com o 1.620, o driver da Polaris não guarda o cache de shaders.
- **O jogo vê os próprios saves** (D-047): as rodadas que paravam na tela inicial eram o save.
- **Texturas pequenas em vez de nada** quando falta lugar na placa (D-050): o fim dos rostos pretos.
- **O produto "legacy" do console** (0 × ∞ = 0) como produto comum, por escolha do usuário (D-049): base de ~7 para ~10
  fps.
- **Threads de tradução de listas** em metade das CPUs lógicas (D-052, +2,8 % no corte).
- **Perfil low sem as nuvens e a neblina volumétrica e sem os raios das sondas de tela** (D-058).
- **O mimalloc como alocador** (D-060, +11 %) e o journal do renderer port 6 (D-059, +1,3 %).
- **Grupos de mesh que seguram as trocas de estado** (D-061) e o seno e o cosseno sem checagens de borda (D-063).
- **Menos trabalho na thread de envio** (D-064, D-065, D-066, D-068): a comparação das cópias só onde o heap mudou, o
  fill do anel de constantes sem esvaziar a placa, os allocators resetados ao lado, o lock das guardas dividido, a fila
  de texturas em pedaços (+2,4 % no conjunto).
- **Um objeto de mesh que sumia a cada quadro** volta a aparecer (D-067), e os programas de mesh grandes rodam nas
  rodadas seguradas com uma fatia maior (D-069, a placa −2 ms por quadro).
- **Escala 0,4 no perfil low** (D-071, +6 %).

## Testado e deixado desligado (14–20/12)

- **Mesh como vertex shader** (do fork para RX 580 do Old Wolf, bymsec/victory-rx580 `84b3f22a8`): a imagem sai certa,
  mas aqui não ganha fps (11,39 contra 11,54). `VICTORY_MESH_VS=1` liga, para quem quiser medir na sua placa.
- **Teste de profundidade antes do pixel shader**, como o console pede (do larp, via VODKA): neutro na RX 580; fica ligado.
- **Sombras distantes do sol sem os draws de mesh** (do nomesh patch do darner, via VODKA): +1 a +4 %, opcional (acima).
- **O otimizador de shaders do VODKA:** contra a nossa tradução ele dá +0,6 % de instruções no total.
- **Grupos de mesh maiores, duas memórias compartilhadas alternadas (`VICTORY_MESH_FLIP`), blocos quentes das guardas
  (`VICTORY_GUARD_HOT`), prioridade menor nas threads de lista (`VICTORY_THIN_PRIORITY`):** neutros ou piores aqui.

## Próximos passos

| O que | Ganho esperado | Custo |
|---|---|---|
| As comparações das nossas cópias numa fila de compute própria | ~1,5–2 ms de placa | alto |
| Mais orçamento de placa para texturas (~1,1 GB sem uso) | imagem, não fps | baixo |
| Fila de compute (async compute): a GCN tem 4 ACEs paradas | incerto | alto |

**O que já foi medido e não rende** (para ninguém refazer): tearing,
floats subnormais zerados, envio de submissões por partes, os renderer ports 2 e RT, menos barreiras do título,
registradores contados no RGA, `VICTORY_SHADER_OPT=127`, mesh como vertex shader, teste de profundidade antes do shader,
grupos de mesh maiores, o write watch sem o reset do kernel, menos proteções de página, prioridade das threads de lista.

## Como compilar

Rust (a versão está em `rust-toolchain.toml`) e o MSVC.

```powershell
cargo build --locked --profile diag -p victory --features diagnostics
cargo test --workspace --locked
cargo xtask policy
```

Para jogar no perfil low: `scripts\play.ps1 -Exe <o executável da sua cópia> -Profile low`.
- O Agility SDK 1.618.5 (D3D12Core.dll, do pacote oficial da Microsoft no nuget.org) não vem no repositório.
- No Windows 10, ele é necessário para o shader model 6.6.

## Documentação

- [docs/gtavilow/VISAO-GERAL.md](docs/gtavilow/VISAO-GERAL.md): o desempenho, o que limita e o que vem.
- [docs/gtavilow/STATE.md](docs/gtavilow/STATE.md) e [PHASES.md](docs/gtavilow/PHASES.md): a fase atual e os critérios.
- [docs/gtavilow/DECISIONS.md](docs/gtavilow/DECISIONS.md) e [MEASUREMENTS.md](docs/gtavilow/MEASUREMENTS.md): cada
  decisão e cada medida.
- [docs/gtavilow/FONTES.md](docs/gtavilow/FONTES.md): os outros forks e o que cada um tem que serve aqui.
- [docs/architecture.md](docs/architecture.md) e [docs/findings.md](docs/findings.md): como a camada funciona.

## Créditos e licença

GPL-3.0-or-later ([LICENSE](LICENSE)). Este repositório começa de uma cópia limpa do nosso trabalho, sem o histórico
de commits.
- A linhagem: Marvisak/VIctory (o original) → avatarmanz/VIctory-7900XTX, que já contém o Belobug/VIctory-Belobug-AMD.
- Muitas correções vieram de outros forks (VIctory-NVIDIA, DexNom, VIctory-RX580, foxhound, larp e larp-amd, VODKA,
  ReVIctory, VIctory-Lite, Old Wolf, entre outros). Cada uma cita o commit e o autor de origem no código e em
  [FONTES.md](docs/gtavilow/FONTES.md).

Projeto de fãs, sem ligação com a Rockstar Games, a Take-Two Interactive ou a Microsoft.

## English summary

VIN_DE_10 is a fork of VIctory, the compatibility layer that runs the Xbox Series title on Windows.
- **Target:** an RX 580 8 GB (Polaris, no mesh shaders), a Ryzen 5 4500 and 16 GB of RAM on Windows 10.
- **Goals:** a steady 20 fps from the title on the low profile, and 30 pictures a second on screen with generated frames.
- **Today (v0.4.1):** 19–20 fps from the title in the first region and ~15 in the store, at a 0.4 render scale; optionally 30 pictures a
  second on screen with frames generated between them (17–18 and ~14 from the title then). Arriving at new places still stalls for
  0.4–1.8 s. New in v0.4.1: mouths move when characters speak, and clothes are painted from their own textures. Since two causes of GPU hangs were closed (v0.3.0 has both): none in 9.5 h without generated frames, one in 18.6 h with them. The exe needs a CPU with AVX2.
- **Releases:** a zip with `victory.exe` and the scripts. Add the Agility SDK 1.618.5 (`D3D12Core.dll` and
  `d3d12SDKLayers.dll` from the `Microsoft.Direct3D.D3D12` 1.618.5 NuGet package) under `.local\agility\1.618.5\`, then run
  `scripts\play.ps1 -Exe <your copy's game_scarlett_master.exe> -Profile low`.
- **No game files** are in this repository: bring your own copy.
- **Docs** are in Portuguese, under `docs/gtavilow/`. Every change was A/B measured; the numbers are in
  `MEASUREMENTS.md`.
- **License:** GPL-3.0-or-later.
