# Fases do GTAVILOW

Cada fase tem um critério de saída. Só avançamos quando ele é cumprido ou quando registramos
em DECISIONS.md por que seguimos sem ele. Metas do low: D-002 (escada 20 → 30 fps; 60 é longo prazo).

## Fase 0: Fundação e baseline (`fase/0-fundacao`)
- [x] Repo a partir do bundle 7900XTX; Belobug confirmado como ancestral (D-001)
- [x] Revisão dos build.rs e do uso de processos/rede
- [x] Pagefile, commit e disco medidos (D-007)
- [x] CLAUDE.md + docs/gtavilow
- [x] Toolchain: Rust 1.98.1 + MSVC portátil sem admin (D-008); `cargo xtask install-hooks`
- [x] Build diag + `cargo test` (as duas variantes) verdes na RX 580: 1145 e 1203 (+1 instável conhecido)
- [x] `victory doctor` → HARDWARE.md (RX 580 8 GB, SM 6.5 → 6.7 com Agility, sem mesh, 64 lanes)
- [ ] Remoto privado no GitHub + push
- [ ] Driver Polaris legacy mais recente (se houver)

**Saída:** testes verdes, HARDWARE.md com o doctor, repo no GitHub.

## Fase 1: Unificação e triagem do upstream (`fase/1-unificacao`)
- [x] Refs de PR locais: `refs/pr/<fork>/<N>` (780 PRs)
- [~] PRs: índice completo e classificado (UPSTREAM-INDEX.md); issues: só a 1ª página lida
- [~] P1 importada: lote A (7 + 2) e lote B (20 + 4 à mão); pendentes #363, #366, #81 (quebrado), #126, #303, #512 (rebase), #391, #319/#335

**Saída:** `main` com a prioridade 1 importada e testes verdes.

## Fase 2: Telemetria de memória e disco (`fase/2-telemetria`)
- [x] `VICTORY_MEMWATCH=<s>` (diag): CSV com private, working set, RAM/commit livres, VRAM própria/compartilhada, faixa de RAM e cada pool interno (`8896f9e6`)
- [x] `play.ps1 -MemWatch [s]` + `-Profile low|high` + `-DryRun` (o usuário roda); `scripts/memwatch-report.ps1`: inclinação por coluna depois do aquecimento, suspeito se subir > 1 % ou > 8 MB a cada 10 min e passar do piso
- [x] Memory bench (#473) roda na RX 580 (`--ignored`); steady state e pressão passam; achado: ~440 MB privados retidos depois de um pico, fora dos pools
- [ ] `[budgets]` no victory.toml: cache de shaders (LRU), store de texturas, logs, capturas (D:); aviso do doctor

**Saída:** primeira série temporal real; pools que crescem com dono.

## Fase 3: Compatibilidade RX 580 + Win10 (`fase/3-polaris`)
- [x] Agility SDK no Win10 (avatarmanz#459; 1.620.2 em %LOCALAPPDATA%): SM 6.7, testes de GPU rodam na RX 580
- [~] Mesh/amplification → compute importado (#459); falta validar no jogo e corrigir o "command list did not close 0x80070057" (#458)
- [ ] Programas wave32 numa GPU de 64 lanes (#647/#424), com testes rodando DXIL na RX 580 (222 compute recusados na rodada das 11:25)
- [ ] Fallbacks para as features que o doctor marcar como ausentes: **barycentrics** (137 pixel shaders recusados), 16-bit e atomics de 64 bits
- [ ] Crash determinístico do título em `+0x23cf683` na carga do mundo (rodadas das 11:25 e 11:30)

**Saída:** boot → menu → mundo na RX 580 com o `low` provisório.

## Fase 4: Caber em 16 GB / 4 GB (`fase/4-memoria`)
- [ ] RAM: #476, #421, #281, #255/#372, #271, #267, #297/#356; atacar os allocators das listas, as janelas e os uploads
- [ ] VRAM: reserva proporcional (#407), teto de 85 % (#632), DROP_MIPS, GC por LRU (#72/#223)
- [ ] Commit de pico em degraus (40 → 32 → 24 GB)
- [ ] **Memória unificada → um lugar principal por dado** ([MEMORIA-UNIFICADA.md](MEMORIA-UNIFICADA.md)): cópias que a placa lê
  ficam na VRAM sem lado persistente na RAM; classificação pelos bits de proteção do título; limites pela VRAM livre

**Saída:** soak de 60 min no mundo sem OOM, sem device lost e sem inclinação.

## Fase 5: Zero erro de renderização no low (`fase/5-visual`)
- [ ] Lista de cenas com critérios (rua dia/noite, interior com lâmpada, barco, intro, vegetação distante, céu/sol)
- [ ] Flicker distante, luz indoor (ambient), pop-in, BCPack BC7 (#411), sol preto (#445), grade de 32 lanes (#424)
- [ ] Iteração por `victory replay` sobre capturas do usuário

**Saída:** todas as cenas OK; `profiles/low.toml` fechado.

## Fase 6: Desempenho do low (`fase/6-desempenho`)
- [ ] Resolução interna de 720–900p + upscaler do título; RT e BVH desligados; cortar passes sem raios
- [ ] Threads para 6c/12t: THIN, JOIN_PARTS, workers, prioridades; dividir a thread de submissão
- [ ] warm por build; cache de arquivos (#422) se a RAM permitir
- [ ] Degrau 1: mediana de 20 fps · Degrau 2: 30 fps · 60 acompanhado

## Fase 7: Perfis high (e mid)
- [ ] `profiles/high.toml` (Series X 4K←1440p, FSR 4.1.2, RT, patches 1, 2, 5, 6 e 7), `profiles/mid.toml`
- [ ] `play.ps1 -Profile low|mid|high|auto` (auto pelo doctor)
- [ ] Tabela de hardware esperado e expectativa no README

## Fase 8: Manutenção
- [ ] Triagem semanal dos dois forks (`/upstream`); regressão de memória a cada import
