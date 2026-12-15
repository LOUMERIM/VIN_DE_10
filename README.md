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
- **20 fps no mundo** no perfil low, e depois **30 fps**.
- **Sem trocar de hardware.** O que falta à placa é feito em software: mesh shaders (os programas de mesh rodam como
  compute mais um vertex shader), barycentrics e ondas de 32 lanes (a GCN só tem ondas de 64).

## Como usar o release

Cada release traz um zip com o `victory.exe` compilado e os scripts, no layout que o `scripts\play.ps1` espera.
1. Extraia o zip numa pasta sua (fora da pasta do jogo).
2. Baixe o Agility SDK **1.618.5** da Microsoft: o pacote `Microsoft.Direct3D.D3D12` versão 1.618.5 no nuget.org (o
   `.nupkg` é um zip). Copie `D3D12Core.dll` e `d3d12SDKLayers.dll` de `build\native\bin\x64` para
   `.local\agility\1.618.5\` dentro da pasta extraída. Sem ele, o Windows 10 não tem o shader model 6.6 e o jogo não
   roda. Não use o 1.620: o driver da Polaris não guarda o cache de shaders com ele (D-035).
3. No PowerShell, dentro da pasta extraída:
   `powershell -ExecutionPolicy Bypass -File scripts\play.ps1 -Exe "<pasta da sua cópia>\game_scarlett_master.exe" -Profile low`
4. A primeira vez demora: os shaders são traduzidos e guardados em `%LOCALAPPDATA%\victory\cache` (alguns GB no C:).

Opções que trocam imagem por fps (passe com `-More @{ NOME = 'valor' }` no `play.ps1`):
- `VICTORY_RENDER_SCALE = '0.5'`: metade da resolução interna (~+15 %).
- `VICTORY_CROWD = '0.5'` e `VICTORY_TRAFFIC = '0.5'`: metade das pessoas e dos carros (+4 %).
- `VICTORY_SKIP_SHADOW_MESH = '1'`: sem as sombras distantes do cenário (+1 a +4 %).

## Onde estamos (14/12/2026)

Média de fps no mundo, de 4 a 8 minutos depois da carga, sempre em rodadas alternadas no mesmo período:

| Configuração | fps no mundo |
|---|---|
| **Base** (perfil low, 1920x1080) | **~10,1** |
| **Corte** (960x540 internos, `VICTORY_RENDER_SCALE=0.5`) | **~11,6** |

O caminho até aqui:

| Data | O que mudou | fps no mundo |
|---|---|---|
| 29/11 | o jogo chega ao mundo na RX 580 (a cena 3D ainda preta) | ~3 |
| 05/12 | dispatches de mesh indireto com assinaturas simples (+65 %) | ~3 → ~5 |
| 05/12 | cópias de todos os buffers do título na VRAM (+20 %); chamadas de mesh seguradas em grupos (+45 %) | ~5 → ~7 |
| 11/12 | o produto "legacy" do console como produto comum (o usuário escolheu) | ~7 → ~10 |

- **A placa** está 86–93 % ocupada. A maior parte é compute: o fallback de mesh e uns 20 programas pesados do jogo.
- **A thread que envia o trabalho à placa** é o outro limite: no corte, ela trabalha ~68 ms de um quadro de ~87, e a
  placa fica parada ~10–14 ms por quadro esperando por ela. O custo está espalhado por muitos mecanismos; nenhum item
  sozinho é grande.
- **Um quarto dos pixels dá só +13 %:** os dois limites estão perto um do outro.
- **Memória:** o jogo reserva ~18,4 GB num PC de 16 GB. Sobram ~1,5–2 GB de RAM livre, e a memória compartilhada com a
  placa fica em ~4 GB.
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

## Testado em 14/12

- **Mesh como vertex shader** (do fork para RX 580 do Old Wolf, bymsec/victory-rx580 `84b3f22a8`, +20 % lá, no esquema
  do patch meshemu). Um programa de mesh cujas threads nunca se encontram vira também o vertex shader do seu draw, e o
  compute do fallback passa a escrever só os triângulos. 9.124 de 9.282 programas se qualificam e a imagem sai certa,
  mas aqui **não ganha fps** (11,39 ligado contra 11,54 desligado): o nosso fallback já junta os computes, e a conta dos
  vértices não é o que pesa. Fica desligado (`VICTORY_MESH_VS=1` liga, para quem quiser medir na sua placa).
- **Teste de profundidade antes do pixel shader**, como o console pede (do larp, via VODKA): 3.023 programas de pixel.
  Neutro na RX 580; fica ligado.
- **Sombras distantes do sol sem os draws de mesh** (do nomesh patch do darner, via VODKA): +1 a +4 %, opcional (acima).

## Próximos passos

| O que | Ganho esperado | Custo |
|---|---|---|
| Densidade de pessoas e carros e sombras distantes no perfil low (prontos, opcionais hoje) | +5–8 % juntos | nenhum (menos gente na rua, sem sombras distantes) |
| Fila de compute (async compute): a GCN tem 4 ACEs paradas | incerto, talvez +5–15 % na placa | alto |
| O otimizador de shaders do VODKA (mesma origem que o nosso) | +2,4 % lá | médio |

**O que já foi medido e não rende** (para ninguém refazer): build com LTO e AVX2, tearing, `Present` numa thread própria,
floats subnormais zerados, envio de submissões por partes, os renderer ports 2 e RT, menos barreiras do título,
registradores contados no RGA, `VICTORY_SHADER_OPT=127`, mesh como vertex shader, teste de profundidade antes do shader.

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
- **Goals:** 20 fps in the open world on the low profile, then 30.
- **Today:** ~10 fps at 1080p and ~11.6 fps at a 0.5 render scale. The GPU (mostly the compute mesh fallback) and the
  submitting thread limit about equally.
- **Releases:** a zip with `victory.exe` and the scripts. Add the Agility SDK 1.618.5 (`D3D12Core.dll` and
  `d3d12SDKLayers.dll` from the `Microsoft.Direct3D.D3D12` 1.618.5 NuGet package) under `.local\agility\1.618.5\`, then run
  `scripts\play.ps1 -Exe <your copy's game_scarlett_master.exe> -Profile low`.
- **No game files** are in this repository: bring your own copy.
- **Docs** are in Portuguese, under `docs/gtavilow/`. Every change was A/B measured; the numbers are in
  `MEASUREMENTS.md`.
- **License:** GPL-3.0-or-later.
