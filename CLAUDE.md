# GTAVILOW: instruções para o Claude

Fork unificado do VIctory (camada de compatibilidade que roda o título Xbox Series no
Windows). Base: avatarmanz/VIctory-7900XTX `main` (`014d52de`), que já contém o
Belobug/VIctory-Belobug-AMD `rx9070xt` (`cd8dfc06`), o que foi verificado com `git merge-base`.
Prioridade: **perfil low** no PC do projeto (RX 580 8 GB/Polaris sem mesh, SM 6.5 sem Agility,
Ryzen 5 4500, 16 GB, Win10 19045).

## Toolchain desta máquina
MSVC portátil, sem admin (D-008). Em todo shell do Claude que chama o cargo, rodar antes:
`. "$env:LOCALAPPDATA\gtavilow\msvc-env.ps1"` (só existe dentro da sandbox do Claude).
**O que o usuário precisa ver vai em `.local\` dentro do repo** (D-013): o Agility SDK 1.620.2 está em
`.local\agility\1.620.2`. As rodadas ficam em `D:\gtavilow-data\runs\<hora>\` (`console.txt`, `memwatch.csv`).

## Comece toda sessão por aqui
0. Vindo de outro agente ou sessão: ler `docs/gtavilow/HANDOFF.md` (onde parou, ciclo de trabalho, frentes abertas).
0b. Ler `docs/gtavilow/LICOES.md` antes de montar qualquer rodada ou teste: os erros já cometidos e a lista do que conferir
   (pedido do usuário, 2026-12-25). Erro novo entra lá no mesmo dia.
1. Ler `docs/gtavilow/STATE.md`: fase atual, próximo passo e bloqueios.
2. Consultar `docs/gtavilow/PHASES.md` (critérios de saída) e `DECISIONS.md` antes de
   mudar de rumo. Não reabrir decisão registrada sem motivo novo.
3. Ao terminar um trabalho: atualizar STATE.md e acrescentar as medições em MEASUREMENTS.md
   e as decisões em DECISIONS.md.

## Regras fixas
- **Nada do jogo entra no repo** (docs/asset-policy.md): nem assets, nem trechos do exe,
  dumps de shader, capturas ou screenshots. `cargo xtask policy` roda no pre-commit.
  Dados derivados ficam em `cache_dir` (fora do repo).
- **O Claude pode rodar o jogo** (`victory run --execute`, `scripts/play.ps1`, `scripts/batch.ps1`;
  liberado pelo usuário em 2026-12-01), nunca ao mesmo tempo que um lote ou `victory warm` do usuário
  (conferir `Get-Process victory` antes).
- **Só enviar ao `vilowka` o que deu certo**: commit local à vontade; push só depois que uma rodada
  mostrar o efeito da mudança (2026-12-01).
- Licença GPL-3.0-or-later. Commits importados de outros forks citam o commit e o autor
  de origem, como no upstream.
- Uma branch por fase: `fase/N-nome`.

## Comandos
```powershell
cargo build --locked --profile diag -p victory --features diagnostics
cargo test --workspace --locked
cargo test --workspace --all-features --locked -- --test-threads=1
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo xtask policy
```

## Onde estão as coisas
- Outros forks (remotos `avatarmanz`, `belobug`, `dexnom`, `nvidia`; PRs em `refs/pr/<remoto>/<N>`) e como procurar
  neles: `docs/gtavilow/FONTES.md`. Antes de escrever uma correção, procurar lá.
- Arquitetura: `docs/architecture.md`; o que foi aprendido: `docs/findings.md`; RT: `docs/fork-ray-tracing.md`.
- Cada switch `VICTORY_*` está documentado num comentário onde é lido. Achar com Grep.
- Memória da GPU: `crates/victory-gpu/src/memory.rs`, `residency.rs`, `pool.rs`, `texture.rs`.
- Fallback de mesh shader e features por GPU: `crates/victory-gpu/src/device.rs`, `pipeline/`.
- Tradutor de shaders: `crates/victory-shader/src/emit/` (`lower.rs`, `wave.rs`).

## Disco (C: é apertado)
O jogo e o pagefile (32–64 GB) ficam no NVMe C:. O piso de espaço livre no C: é **15 GB**.
Capturas, logs longos e CSVs do memwatch vão para `D:\gtavilow-data\`.
