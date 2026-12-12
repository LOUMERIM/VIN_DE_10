# Instruções para agentes

Este repositório segue as regras de `CLAUDE.md`, que valem para qualquer agente ou modelo, não só para o Claude. Leia-o
inteiro antes de começar. Depois leia `docs/gtavilow/HANDOFF.md` (onde o trabalho parou e por onde seguir) e
`docs/gtavilow/STATE.md`.

As regras que mais importam, resumidas:

- O agente não executa o executável do título (`victory run --execute`) nem `scripts/play.ps1` ou `scripts/batch.ps1`. O
  usuário roda o jogo e entrega os logs. O agente compila, roda testes que não usam o jogo e repete quadros gravados
  (`victory replay`).
- Nada do jogo entra no repositório (docs/asset-policy.md); `cargo xtask policy` roda no pre-commit.
- Antes do `cargo`, no PowerShell: `. "$env:LOCALAPPDATA\gtavilow\msvc-env.ps1"`. Commits pelo PowerShell.
- Ao terminar um trabalho: atualizar `STATE.md`, `MEASUREMENTS.md` e `DECISIONS.md`.
