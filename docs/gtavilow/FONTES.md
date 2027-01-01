# Fontes externas: onde procurar e o que já se achou

_Atualizado em 2026-12-21._ **Em 03/12 o GitHub tirou do ar por DMCA o `nvidia` (trustno1-coder), o `dexnom`, o
`rx580` e o `razda`; o `vktory` sumiu. Em 05/12 também não existem mais o `jaxe`, o `eikkapine` (victory-amd) e o
`foxhound`.** As refs locais desses remotos ficam (um fetch que falha não as apaga); o
`nvidia` segue no Forgejo (remoto `nvfj`). O nosso `vilowka` também está no GitHub. Guia para achar correções nos outros forks do VIctory sem reler tudo.
Toda a família descende do mesmo `Marvis Initial commit` (`f4504f64`, 2026-11-23), então os commits
dela se comparam direto com os nossos.

## Os repositórios

| Remoto local | Repositório | O que é | Issues/PRs | Base em comum com a nossa |
|---|---|---|---|---|
| `avatarmanz` | gf.openbay.app/avatarmanz/VIctory-7900XTX | nossa base (RX 7900 XTX) | 166 issues, 305 PRs | é a base |
| `belobug` | gf.openbay.app/Belobug/VIctory-Belobug-AMD | RX 9070 XT; já contido na base | 191 issues, 475 PRs | contido |
| `pengvin` | iris.radicle.network, `rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b` (PengVIn) | Linux só, Vulkan próprio (`pengvin-vk`), RDNA 2–4; patches da comunidade em `refs/rad/pengvin/<nó>/refs/heads/patches/*` | 56 issues, 81 patches (Radicle) | nenhuma (25 commits) |
| `bogdyrad` | iris.radicle.network, `rad:zAcnoYcDAjaT2pVwiEwrtdHZ2DRk` (victory-bogdy-engine) | o motor do VIctory Bogdy V2.7.0 aberto (sobre o VODKA); exige SM 6.6, enhanced barriers e mesh shaders | nenhum | nenhuma (1 commit) |
| `dexnom` | github.com/DexNom/VIctory | fork do `Marvisak/VIctory` (o original), "DexNom RayTime": RT e FSR 4.1.2 em Radeon | só PRs (178; issues desligadas) | `ffe310eb`; 132 commits deles não estão aqui (por patch-id) |
| (zip, sem remoto) | github.com/ProjectLeonida/mandy | continuação do Leonida; `d3d12/` é um VIctory renomeado (`LEONIDA_*`, `leonida-gpu`), da linhagem avatarmanz 7900XTX. Exige mesh shaders, foco em NVIDIA. `d3d12/docs/findings.md` traz A/B medidos de cada switch | issue #2578: GTX 1660 SUPER 6 GB, 24 GB, 6 fps no mundo | zip de `main` (árvore `adfb3821`, 2026-11-28) extraído em `D:\gtavilow-data\mandy`, fora do repo |
| `nvidia` | github.com/trustno1-coder/VIctory-NVIDIA | junta muitos forks; afinado para RTX (DLSS, frame gen, menu F1); o mais ativo | 814 abertos (~600 PRs) | `0a435665` (= 7900XTX `0a43566`); 625 commits deles não estão aqui |
| `foxhound` | github.com/readmet3xt-lab/foxhound | fork do codec-d/cool_fox (linhagem avatarmanz), afinado para RTX 4070 SUPER; README com A/B medidos e uma tabela de switches. Exige SM 6.6 (Windows 11) no todo, mas as peças se portam | issues e PRs no GitHub (#9, #12, #27, #29: memória e VRAM cheia) | **nenhuma**: histórico achatado em um commit; comparar por arquivo (`git diff HEAD foxhound/main -- <arquivo>`, `git grep VICTORY_X foxhound/main`) |
| `lite` | github.com/Dipuuu111/VIctory-NVIDIA-Lite | fork do `nvidia` para 8 GB / 16 GB (teto `NON_LOCAL`) | 4 issues, 3 PRs (#5: medidas de memória de um RTX 4060 8 GB; #8: RX 580 com tela preta) | `48ad7859` com o `nvidia`; 71 commits próprios |
| `lowtide` | github.com/tsssgoofy/lowtide-vi | camada nova em C++, do zero; só menus | 1 issue (#1: o "no lugar" por lotes `SEC_COMMIT`), 6 PRs | **nenhuma** (outro código) |
| `nvfj` | v17.next.forgejo.org/TrustNo1/VIctory-NVIDIA | o `nvidia` depois do DMCA (o Codeberg que ele anuncia dá 404) | issues no Forgejo | `nvidia/main` é ancestral; +237 commits até `b97efa76` |
| `jaxe` | github.com/eikkapine/jaxe | o `eikkapine` (victory-amd) renomeado (`JAXE_*`); branches `main` (NVIDIA) e `amd` (RX 6000+) | issues e PRs do antigo victory-amd (#179: o cache do driver AMD) | histórico achatado em um commit por branch (03/12) |
| `reterry` | github.com/ReTerryDavis/ReVIctory | "ReVIctory" (zeex64 e outros): RX 9070 XT/RDNA 3–4, exige mesh e 32 GB; launcher, `victory-recomp`, `victory-dxil`, `victory-replay` | PRs no GitHub (#74 tile heap) | **nenhuma** (histórico próprio, 674 commits) |
| `revrdna3` | github.com/VGLALALA/ReVictory-RDNA3 | ReVIctory v0.5.0 afinado para RX 7000 (AVX-512, wave32 dual-issue) | poucos PRs | **nenhuma** (derivado do `reterry`) |
| `larpamd` | github.com/iceboerg00/larp-amd | fork AMD do `larp` (gamingwithhomie/larp, crates `larp-*`, switches `LARP_*`), v4.5.1 de 06/12; branches `main`, `stable`, `strides-keep` | issues e PRs no GitHub | com o `larp` em `f2097561` (160 commits próprios); com o nosso, nenhuma |
| `vodka` | github.com/skuza-oss/vodka | "VODKA" (skuza): o `larp` do build CNF com launcher; NVIDIA RTX, e Radeon desde a v0.7.0 (12/12) (SM 6.6, ondas de 32, AVX2) | ~240 issues e PRs no GitHub | **nenhuma** (começa em `ce75e9b6`, "upstream cnf src_3"); v0.7.3 em `bd9b7c28d` (14/12) |
| `vodkardna` | github.com/VGLALALA/vodka-rdna | o VODKA para Radeon RX 6000/7000/9000 (RDNA 2–4), launcher próprio; v1.4.1-pre.2 (14/12) | issues e PRs no GitHub (#78: DCC/HTILE) | **nenhuma**; sai do VODKA v0.6.1 (`a3afc7a9e`) com 84 commits próprios |

**Fora do ar desde 07/12** (as cópias locais ficam): `dexnom`, `nvidia`, `razda` e `rx580` respondem 403; `eikkapine`,
`jaxe` e `vktory` não existem mais. O `nvfj` (espelho do `nvidia`) segue de pé.

**Revisão de 2026-12-16.** Um novo aviso de DMCA da Take-Two (github/dmca `2026/12/2026-12-15-take-two.md`) tirou do
ar `larp` (larpcity, "1600+ forks"), `larpamd`, `larpcity`, `bogdy`, `revrdna3`, `reterry`, `lobomfz`, `foxhound` e
`carl`, pedindo também "todos os forks associados"; a base é a recompilação dos binários do console ("recompile these
leaked console binaries"), com 17 U.S.C. 106 e 1201. Não cita o `vilowka`, o VIN_DE_10, o `vodka` nem o `vodkardna`;
os nossos dois seguem de pé (16/12). `minixs` também sumiu. As refs locais ficam.
Novos remotos: `bogdymirror` (git.gtahub.st/github/ByBogdy--victory-bogdy, o `bogdy` depois do DMCA; +3 commits em
`main`, de docs) e `lmscenova` (github.com/mateuspserra/LMScenova-Larp: o `larp` na **RX 580** por **vkd3d-proton**,
D3D12 sobre Vulkan, porque no Vulkan o driver da AMD dá à Polaris baricêntricas, sync2 e o SM 6.6 do vkd3d; o
vkd3d-proton 3.2 remendado para rodar sem `VK_KHR_maintenance5/6`, e um segundo tentar de pipelines com CBV como
storage buffer. 9–18 fps conforme o lugar, 10–11 na cidade, com o preset leve; trava às vezes com a VRAM cheia entre 6
e 13 min. O repositório só tem o README e o CHANGELOG: o código vem no zip do release, pasta `codigo`). **Candidato
grande**: rodar o nosso por cima do vkd3d-proton remendado mudaria as barreiras e as descompressões (o tempo entre
listas) e abriria o SM 6.6; precisa do zip, que o usuário baixa.
**Lido em 17/12** (zip 1.2.0 que o usuário baixou, extraído em `D:\gtavilow-data\lmscenova-1.2.0`; só o código lido,
nada dele executado): `codigo\larp-rx580.patch` sobre o `larp` `1c9c236d` (ramo `amd-v1.2.4`, que temos nas refs
locais `larp/release/amd-v1.2.4`), 35 arquivos, +3 685 linhas: mesh como compute que grava num bloco e um vertex shader
que puxa dele (`mesh_pull.rs`, o mesmo desenho do nosso fallback), lotes de mesh com uma barreira, wave32 em ondas de
64, luz ambiente substituta (`ambient.rs`), FSR sem a extensão da AMD, tetos de indiretos, espera curta por pipelines;
e o preset do jogo: Series S, distância de detalhe 0,5, grama 0,25, corte de objetos pequenos 4. `codigo\vkd3d-proton-
rx580.patch` (v3.2, 5 arquivos): um shim que leva as flags de 64 bits do `maintenance5/6` para os campos antigos e um
segundo tentar de pipelines com CBV como storage buffer. **Conclusão:** nada de método que nos falte; a base deles é um
retrato de um `larp` derrubado, com problemas conhecidos (a placa trava aos 6–13 min, tela branca no começo). O que
vale trazer é o preset: temos os mesmos ajustes (`VICTORY_LOD_SCALE`, `VICTORY_SMALL_CULL`), medidos só na cela,
onde o LOD não decide nada (MEASUREMENTS 10/12): falta uma cena de rua. A rota do Vulkan fica como experimento: o nosso
limite agora é a CPU da thread de envio, que o vkd3d não alivia.
`vodka` +36 (v0.7.4–v0.7.6: `7e1129419` barreiras de cópia com escopo em vez de `SYNC_ALL`, barreiras aprimoradas;
CPU e launcher). `vodkardna` +45 (v1.4.1, v1.4.2-pre.1): **`c5b65d785` (#141) portado em 16/12**, o `v_mbcnt` de todas
as lanes de um programa wave32 em ondas de 64 (faixas nas janelas); também `384520578` (constant buffers em slabs da
placa), `c2a7c40de` (`LARP_JOIN_EDGES`), `5db08082f`/`44bcbcb69` (paginação de VRAM).

**Revisão de 2026-12-19** (fetch de todos os remotos): só mudaram `vodka` (+204, v0.7.8 a v0.8.1, `da4549a76`),
`vodkardna` (+162 em `main` até `01b177290`, e ramos novos) e o `nomesh` (`cgz12345/larp-nomesh-patch`, o "Legacy" para
placas sem mesh: `vodka-dev` `2ccbda93f`). `avatarmanz` e `belobug` deram 502; os removidos por DMCA seguem fora. **Nada
para portar agora:** o passe "plain-branch" da AMD (`6c8043067`) contorna um erro de compilação do RDNA, não ganha tempo;
o `sink_and_rematerialize` do otimizador do VODKA (19 mil linhas contra as nossas 2,5 mil) é afinado para NVIDIA, e mexer
em registradores pelo DXIL já não rendeu aqui (D-051); as caudas de laço duplicadas (`a51319e94`, `LARP_LOOP_TAILS`)
corrigem a estruturação do RDNA. As travas de ajustes do título do `vodkardna` (`c36dd0f93`: tesselação das árvores
desligada) já temos (`VICTORY_TREE_TESS` e os outros de `victory-loader/src/engine.rs`, medidos em 17/12). O ajuste de
float da GCN do Legacy (`LARP_GCN_FLOAT`) é o nosso `VICTORY_GCN_FLOAT`. Na lista de problemas do Legacy a RX 580 anda a
~5 fps (#201).

Citados por eles e ainda não baixados: `Marvisak/VIctory` (o original), `fxceless/victory-fork` (vários PRs
de memória, por exemplo #771 e #777), `yoraudev/VIctory` branch `gpu/mesh-emulation` (`d62ba28`, emulação de
mesh) e `Aggjeau/VIctory-NVIDIA` branch `small-config-8gb-16gb` (perfil para 8 GB/16 GB).

## Microsoft GDK (com Xbox Extensions), outubro de 2026

Fornecido pelo usuário em `%USERPROFILE%\Downloads\GDK` (instalador assinado pela Microsoft, versão 10.1.26100.9661).
**Não instalado**: extraído com `msiexec /a <msi> /qn TARGETDIR=D:\gtavilow-data\gdk`, o mesmo método do
`ExtractXboxOneDKs.ps1` da Microsoft. Extraídos até agora: `Microsoft GXDK x86`, `Microsoft GXDK x86 Common` e
`Microsoft OneCoreUAP GXDK x86` (2,8 GB). Uso: referência. **Nenhum arquivo dele entra no repo** (asset policy): nos
documentos e no código ficam só valores e o que eles significam, com os nossos nomes.

Onde está o que interessa (sob `D:\gtavilow-data\gdk\Microsoft GDK\261000\GXDK\gameKit\Include\`):
- `xmem.h`: flags do `XMemVirtualAlloc` (`XMEM_*`: CPU/GRAPHICS, banda ótima/padrão, largura de endereço), tipos do
  `XMemAlloc` (`XALLOC_MEMTYPE_*`), páginas de 64 KiB e 2 MiB. Resumo em MEMORIA-UNIFICADA.md.
- `Scarlett\d3d12_xs.h`, `Scarlett\d3d12shader_xs.h`, `Scarlett\xg_xs.h`: a API D3D12.X do Series X|S e o tiling (XG).
  É a referência da tradução da camada (`victory-gpu`).
- `XboxOne\d3d12_x.h`, `XboxOne\xg.h`, `xgmemory.h`: o mesmo para o Xbox One.
- Não encontrados ainda: o `winnt.h` do console, com as proteções `PAGE_GPU_*`. Pode estar em outro MSI do pacote
  (`Microsoft GDK x86 Common`, `Xbox Development`).

## Como procurar (receitas)

Os PRs ficam todos locais: `refs/pr/<remoto>/<N>` (`git fetch <remoto> '+refs/pull/*/head:refs/pr/<remoto>/*'`
no GitHub; os do Forgejo já estavam assim).

```powershell
# atualizar
git fetch --no-tags nvidia main; git fetch --no-tags dexnom main
# commits deles que não temos (por conteúdo), filtrando por assunto
git cherry HEAD nvidia/main (git merge-base HEAD nvidia/main) | Select-String '^\+'
git log --format='%h %ad %s' --date=short (git merge-base HEAD nvidia/main)..nvidia/main -i -E --grep='memory|wave|polaris'
# procurar no código deles sem trocar de branch
git grep -n -i 'barycentric' nvidia/main -- crates
git show nvidia/main:docs/windows-memory.md
```

Issues (o texto dos relatórios não está no git). A busca do GitHub funciona sem login, até 10 por minuto:

```powershell
$h=@{'User-Agent'='gtavilow-research'}
Invoke-RestMethod -Headers $h ("https://api.github.com/search/issues?q=" + [uri]::EscapeDataString('"16 GB" world repo:trustno1-coder/VIctory-NVIDIA'))
Invoke-RestMethod -Headers $h https://api.github.com/repos/trustno1-coder/VIctory-NVIDIA/issues/1146
```

Bons termos de busca para o nosso caso: o endereço de um crash (`23cf683`), o texto exato da debug layer,
`16 GB`, `8 GB`, `Barycentrics`, `wave lane count`, `0x80070057`, `E_OUTOFMEMORY`, `shared GPU`. O
`rx 580`/`polaris` não retorna nada nos dois repos do GitHub: somos os únicos no GCN.

## O que já se achou (2026-11-28), ligado aos nossos problemas

### Pipelines recusados por barycentrics (137 na nossa rodada)
- **nvidia issue #1146** (Tesla V100, sem barycentrics e sem mesh): mesma mensagem da debug layer. Eram
  580 pipelines recusados, e com o fallback ficaram 0.
  - Correção descrita, mas não está no `main` deles: consultar `D3D12_FEATURE_DATA_D3D12_OPTIONS3::BarycentricsSupported`
    em `host.rs` e ligar um modo `no_barycentrics` (também `VICTORY_NO_BARYCENTRICS=1`, que entra na chave
    do cache em `host_settings()`).
  - Em `lower.rs`: tirar `kind == 28` de `s.inputs` e fazer `fn barycentric()` devolver o centróide (1/3, 1/3),
    com um fallback `load_any_input` em `fn vertex_input()`.
  - É uma aproximação: a geometria aparece, mas o que depende do barycentric exato fica errado.
  - A mesma issue descreve uma guarda de formatos de UAV tipada (`D3D12_FORMAT_SUPPORT2_UAV_TYPED_STORE`)
    e quatro correções da emulação de mesh do yoraudev, entre elas um "command list did not close" por bindar
    SRVs como UAV.
- **Wave32 numa placa só de 64 lanes (222 recusados): ninguém fez.** Todos os forks tratam o caso
  inverso (host de 32 lanes, NVIDIA): `lower.rs` ~1983–2092. Para o Polaris falta o espelho: duas ondas do
  console de 32 numa onda do host de 64, com as operações entre lanes confinadas a cada metade.

### Memória na carga do mundo em PCs de 16 GB (a nossa falha)
- **nvidia issue #804**: crash na entrada do mundo aberto com 16 GB. Foram 2267 falhas de shared buffer,
  968 de upload e 112 de read-back (`0x8007000E`), com a RAM física livre no mínimo de ~53 MiB. É o mesmo
  quadro da nossa rodada das 11:25.
- **nvidia PR #196** (perfil para placa de 8 GB e 16 GB de RAM, RTX 4060): ~21 fps estáveis.
  - Achados: o segmento de GPU compartilhada é limitado pelo Windows a **metade da RAM** (para nós, 7463 MB);
    a reserva `VICTORY_CARD_ROOM_FOR_TARGETS_MB=3072` nunca é devolvida no Series S (~1,75 GB presos), e 1536
    resolve; há buracos no pool de texturas (1,2–1,7 GB).
  - Código: `VICTORY_TEXTURE_SKIP_LEVELS` / `_SKIP_MIN`. Doc em `docs/small-config.md` do branch do Aggjeau.
- **nvidia PR #293**: liga `VICTORY_WINDOWS_BAR_MB=4096` e `VICTORY_SEND_BAR=1` quando a GPU compartilhada tem
  menos de 10 GiB. O uso compartilhado caiu de OOM para 3,0–3,8 GB. **Exige Resizable BAR**: conferir na RX 580
  (`victory doctor`).
- **Commit `50c15a14`** (nvidia, readmet3xt-lab), "Write-combined title memory": é o passo 2 do
  [MEMORIA-UNIFICADA.md](MEMORIA-UNIFICADA.md), já escrito.
  - A memória write-combined do título (0x2404, 2,2 e 3,2 GB) é a que a CPU escreve e não lê.
  - Ela concentra ~360 de 730 MB por frame de compares.
  - `VICTORY_WC_NO_BACK=1` tira a devolução das escritas de shader, e `VICTORY_WC_BAR=1` deixa uma cópia só
    na VRAM mapeada. Os dois vêm desligados.
- **Commit `bc478bb8`**: diagnóstico de bytes no barramento por cópia e das proteções pedidas pelo título.
- **Commit `efeef1d6`**: recuar quando a placa recusa crescer um pool e adiar uploads com pouco commit.
- **Commit `64d4931b` + `63b902fe`**: "memory stack" ligada por padrão (`VICTORY_SLOT_EVICT`,
  `VICTORY_ALLOCATOR_TRIM`, `VICTORY_BUDGET_PACK`).
- **`docs/windows-memory.md`** (nvidia, commit `f8eab8b0`): como diagnosticar o esgotamento de commit (evento
  2004, contador Committed) e um perfil inicial para 8 GB.

### Crash `+0x23cf683` (o nosso, determinístico)
- Não aparece em nenhum dos quatro repos (busca por `23cf683` e `2215c35`).
- O dexnom PR #104 (crash repetível no mundo, numa placa de 8 GB) é **outro** crash: breakpoint `+0x5149aec`,
  pool de instâncias vazio.
- Ferramentas deles para diagnosticar: `f98d7e8e` (o relatório de crash diz o que há no endereço de um AV),
  `a87917d7` (bytes da instrução), `a6569753` (import não implementado vai para o log de crash) e `85b6fb58`
  (DRED leve: `VICTORY_D3D12_DRED=light|faults`).

### Outros que podem valer (avaliar)
- `720c2316`, `ecb5dc99`, `4051149c` (dexnom): views nulas do tipo certo.
- `4f5ae578`: um pipeline que dá panic é recusado e o worker continua.
- `5ed66db7`: `victory warm` não marca como feitos os pipelines recusados.

## foxhound: o que serve ao perfil low (lido em 2026-11-29, `foxhound/main` = `9e9ea82c`)

Nenhuma destas chaves existe no nosso código. Em ordem do que esperamos ganhar no PC do projeto:

1. **`VICTORY_PRELUDE_POOL`** (`host.rs`, `PRELUDES`, `give_prelude`): os preludes (allocator + lista, ~2,9 MB de RAM do
   driver cada, medido por eles) vão para um pool de até 256 em vez de ficar um por lista. Eles: ~1 100 vivos → ~190. Nós,
   rodada longa de 18:51: 13 277 preludes feitos para 16 935 listas, 1 219 listas vivas, +11,2 GB de bytes privados enquanto
   as listas eram feitas. O nosso `prelude` é `OnceLock` (feito tarde, `lazy_prelude`, mas nunca devolvido).
2. **`VICTORY_ROOM_REAL`** (`resource.rs`, `room()`): sem espaço para texturas enquanto a VRAM em uso estiver a 256 MB do
   orçamento, mesmo com espaço livre dentro dos blocos. Contra perda de device e "out of VRAM" com a placa a 99–100 % (os
   issues #27 e #29). Nós: VRAM em 7,2 de 7,37 GB na carga. O nosso `room()` é o deles sem esse teste: porte pequeno.
3. **`VICTORY_TEXTURES_IN_PC` / `VICTORY_TEXTURES_BACK`** e `97f379ee` (espaço livre dos blocos da placa antes da RAM): a
   textura sem espaço na placa é feita na memória do PC em vez de esperar. Para nós é arriscado (a compartilhada é o teto),
   mas as texturas que esperam podem segurar a carga. Testar depois de 1 e 2, medindo a compartilhada.
4. CPU por frame: `VICTORY_BURY_ASIDE` (os objetos soltos liberados numa thread própria), `VICTORY_PLANE_SAME` (texturas de um
   canal reenviadas só quando mudam), `VICTORY_FAULT_ASK`/`VICTORY_PLANE_PIN` (menos VirtualQuery e espera de lock), o PR #36
   (pool de 16 MiB para texturas no PC, buffers de upload reusados).
5. (portado em 29/12 do Belobug `9a19fd31e`, com `VICTORY_DSTORAGE_WORKERS`; desligado) `VICTORY_DSTORAGE_PRIORITY` (`dstorage.rs`, ~30 linhas): os workers do DirectStorage abaixo do normal; num Ryzen 5 4500 de
   6 núcleos, os da frame vêm primeiro.
6. `VICTORY_SAMPLER_ORDER` (`pipeline/samplers.rs`): samplers estáticos em ordem fixa, para o cache do driver achar os
   pipelines entre rodadas.

Sem uso para nós: DLSS, frame gen (o FSR 3 de `7e587454` roda em AMD, mas a 3 fps não ajuda), `VICTORY_LOOPS_WAVE` e
`VICTORY_LDS_*` (são para ondas de 32 da NVIDIA; Polaris é wave64).

## Três repositórios vistos em 2026-11-29 (noite): VKtory, VIctory-AMD-UM, VIctory-xmem

Remotos `vktory`, `amdum`, `lobomfz`; os PRs ficam em `refs/pr/amdum/*` e `refs/pr/lobomfz/*`.

- **`vktory`** (github.com/vktory6/VKtory, `5ed7fa26`): Linux + Wine/Proton, um backend Vulkan próprio (`greenfield/vkback`),
  só RDNA4/RADV. A memória do título é memória da GPU nos endereços do título (`greenfield/umem`), sem cópias por quadro;
  22–23 fps na RX 9070 XT, contra 62–68 ms do caminho D3D12 de onde partiu. Sem issues nem PRs. O código não se porta para
  Windows/D3D12, mas **`docs/learnings/memory-placement.md` traz a tabela por tipo de memória do título** (lida por quadro):
  `0x801` (só GPU) ~680 MB lidos pela GPU, 0 pela CPU → VRAM; `0x2404` (write-combined) ~291 MB (+406 por views do pool) →
  VRAM ou RAM WC; `0x22004`/`0x2004` (cacheada) ~2 MB → RAM. A CPU nunca deve ler VRAM nem RAM WC (0,02 e 0,16 GB/s). É o
  autor do comentário do Reddit (ele acabou devolvendo à VRAM o que a CPU não lê: tudo na RAM dava ~10 fps).
- **`amdum`** (github.com/MTrv0/VIctory-AMD-UM, `e923457e`): **Windows, mesma linhagem nossa** (avatarmanz), RX 9070 XT e
  32 GB. Oito switches no `play.ps1` deram 52 → 47 ms por quadro: `STORE_BESIDE`, `COPY_BESIDE`, `ASK_NORESET`,
  `PORT_GUARD`, `PORT_JOURNAL` (os cinco existem no nosso código, desligados), `FINE_TAKE`, `KEPT_SWEEP=120`,
  `ROOT_REACH_KB=1024` (esses três não existem aqui). PRs: #1 (frame gen da AMD separando a interface, "otimizações de RAM"),
  #4 (pixels descartados que seguem com o quad, `s_wqm`), #6 (prioridade do decodificador de som).
- **`lobomfz`** (github.com/lobomfz/VIctory-xmem, `109cdb56`): Linux, Mesa (RADV), vkd3d-proton e Wine com patches, que
  mapeiam a memória do título direto na GPU; ~44 fps a 1080p na RX 9070 XT. Não se porta. Mas os PRs #1 e #3 são de
  **Windows + AMD com o nosso sintoma**: ~1 100 listas do host vivas, memória compartilhada a ~9 de 15,5 GB, perda de device
  `0x887A0007` com "Kernel memory failure" no debug layer.
  - #1 `VICTORY_BORROW_RECORDING=1`: as listas do próprio título pegam uma lista do host do pool só enquanto gravam, em vez
    de ficar com uma para sempre (o título guarda ~730 listas). Com ele, 23 min sem perda. **Não existe no nosso código.**
  - #3 `VICTORY_LIST_RESETS_MOST`: uma lista do host com mais de 256 resets (8 com a compartilhada acima de 80 %) é jogada
    fora em vez de voltar ao pool, devolvendo a memória que o allocator guardou. De crossducking/RAZDA4A-XEN `7e9c3b90`.
  - #15: a VRAM para a memória do título num teto de 1 GiB era pouco: com ~2,3 GB do bloco combinado na VRAM, 26,0 → 24,5 ms.
  - #14: RDNA4 limitado pela GPU com 9,6 GB da memória do título na RAM e 2,3 GB na VRAM (as ondas esperam a RAM).
  - #8: o ray tracing lendo a memória do título no lugar foi de ~14 para ~31 fps (código não publicado).

## Revisão de 2026-11-30 (noite): o fork RX580, o victory-amd e o que o nvidia ganhou em dois dias

Remotos novos: `rx580` (github.com/abdellahgh01/VIctory-RX580, branch `rx580`, `ffe310eb` em comum com a nossa) e
`eikkapine` (github.com/eikkapine/victory-amd, histórico achatado: comparar por arquivo; PRs em `refs/pr/eikkapine/*`).

### `rx580`: o mesmo hardware, e o mundo desenhado

Fork do Marvisak/VIctory para **RX 580 8 GB** (sem mesh, wave64, sem RT), Ryzen 7 2700X, 20 GB, Windows 11. O mundo sai
desenhado e iluminado a ~0,5 s por quadro (release). O `README-RX580.md` tem uma tabela longa de "tentado e medido" que
poupa testes: resolução menor não acelera (o lado da CPU manda), `settings.xml` do jogo não reduz draws, `target-cpu=native`
não ajuda, 8 threads de textura não ajudam, e a placa só aceita **uma view de seção por heap** no "no lugar". O que serve:
- **`TdrDelay=10` / `TdrDdiDelay=10`** (registro, admin, reiniciar): quadros de mais de 2 s faziam o Windows resetar a placa
  (`0x887A0006`). É o primeiro teste para o nosso passe que trava (STATE, Próximo 1).
- Wave32 em host de 64 lanes: `62e028064` (um grupo que cabe numa onda declara 64) e `6873620ff` (cada onda de 32 de um
  grupo maior ganha uma onda de 64). Era o item "ninguém fez".
- `7f03925a7`: alvos R9G9B9E5 com um substituto R11G11B10_FLOAT (o nosso usa RGBA16F, `resource.rs`).
- `a7f2a6cc6`: o dword 4 das root constants lido como offset de root view derrubava 11 programas de pós-processamento.
  O nosso `draw.rs` não tem esse caminho (a linhagem avatarmanz mudou o código); vale conferir a mesma ideia se faltar efeito.
- `502278d5d`: pipelines com rasterização conservadora feitos sem ela quando a placa não tem (interiores pretos antes).
- CPU por quadro: `VICTORY_MESH_BATCH` (`2016565b5`, 681 → 557 ms), `VICTORY_READ_SCAN` (648 → 509 ms), `VICTORY_VIEW_ALIAS`,
  `VICTORY_MESH_SETUP`, `VICTORY_OVERLAP` + "stage 2" (`docs/stage2-overlap.md`), `VICTORY_SKIP_BVH` (o builder pulado),
  `VICTORY_GI_STANDIN` (de bymsec/victory-rx580, "Old Wolf").
- Relatos de outro usuário de RX 580 no repositório original: Marvisak/VIctory #3809 e #3894 (`--console series-s` tirou
  ~7,8 GB de RAM; `VICTORY_DROP_WHOLE`, FSR 1 a 0,5).

### `eikkapine` (victory-amd): AMD RDNA2+, mas com issues do nosso caso

Exige mesh shaders (RX 6000+), então o código como um todo não serve. Os issues valem mais que o código:
- **#48**: o pool de páginas numa seção trava `MapViewOfFile3`/`UnmapViewOfFile2` (`MiRebuildLargePages`); seções de 256 MB
  (porte do ReTerryDavis/ReVIctory PR #3) mantiveram a velocidade, 64 MB ficou ~20 % mais lento em regime. Mantém alocações
  de até 256 MB numa seção só, para o heap de 32 bits do renderer port 1 (o nosso desliga as seções com o port 1).
- **#47**, **#61**, **#64**: PCs de 16 GB batem no mesmo teto de memória compartilhada (~7,5 GB) e caem com
  `0x887A0005`/`0x8007000E`. #47 compara forks: RAZDA4A-XEN teve o melhor fps em 16 GB.
- **#12**: `VICTORY_WC_NO_BACK=1` + `VICTORY_WC_KEEP_STORES=1`: cópia de volta 41 → 10 ms por quadro, 15,5 → 18,3 fps.
- **#58**: `VICTORY_LOD_KNOBS` (escala de LOD do título, −25 % de draws, de ToLIManl/VIctory-Hydra `ecbd78be`),
  `VICTORY_BVH_SKIP` (as três chamadas de gravação do `XboxBvhBuilder.dll` voltam na hora com RT desligado: ~2 500 dispatches
  por quadro deixam de ser traduzidos; de crossducking/RAZDA4A-XEN `61678c5`). Código ainda não publicado no PR.
- Código: `VICTORY_PRESSURE_LEVELS` (`803a301c4`, textura sem os mips maiores quando falta espaço), `VICTORY_MESH_ONE_DIM`
  (indirect mesh com contagens zero depois da primeira: o terreno sem geometria), o fim da "emergência" por commit livre
  baixo (`ecd57c1d3`).
- Forks dele: quase todos iguais; `gabrielcorreabsb/VictoryRED` (`dev`, tradutor para RDNA4) e
  `computermakemegta6/victory-amd-16gb-play` (perfil de 16 GB, mas com `WINDOWS_BAR_MB`, que exige Resizable BAR).

### `nvidia`: ~2 270 commits e ~1 470 PRs novos desde `9ce3cf9e`

- **PR #2538** (`53094eba7`, merge `c12bfff70`): a memória do título lida no lugar por uma view nossa de cada trecho de
  seção (`SectionView`, `openability`, `place_fallback`; `VICTORY_INPLACE_VIEW=1|2`, `VICTORY_INPLACE=3`), com testes no WARP
  e os documentos `docs/memory-separation.md` e `docs/copy-bridges.md`. É o caminho da nossa frente 2 sem mudar as seções.
- `c4a7a7be4`: classes de memória do título pela proteção declarada; `VICTORY_UNIFIED_BACK=<classes>`.
- `3634e25fc`: espelhos de CPU pagináveis para os uploads por submissão (menos memória compartilhada).
- `38b983ea2`: `VICTORY_SMALL_WHEN_FULL` (texturas com níveis menores com a placa cheia).
- `59605c930`: `VICTORY_MAP_ONCE` (locks das cópias de mapeamento de páginas uma vez por chamada).
- `f4665d335`: `VICTORY_ALIAS_TARGETS` passou a opt-in por causa de DCC/`DiscardResource` (não existe no nosso código).
- `f72cec771`, `898d67b4d`, `0ee9f6cfb`: reservas do `xmem` (folga de 8 GiB na janela, placeholders `PAGE_NOACCESS`).

Ainda não baixados, citados acima: crossducking/RAZDA4A-XEN (707 estrelas, 104 issues), ReTerryDavis/ReVIctory,
ToLIManl/VIctory-Hydra, bymsec/victory-rx580, Marvisak/VIctory (o original).

## Revisão de 2026-12-01 (tarde): NVIDIA-Lite, lowtide-vi e foxhound-pascal

Remotos novos: `lite` (github.com/Dipuuu111/VIctory-NVIDIA-Lite, `main`; PRs em `refs/pr/lite/*`) e `lowtide`
(github.com/tsssgoofy/lowtide-vi, `main`; PRs em `refs/pr/lowtide/*`). O texto das issues e PRs foi lido pela API.

### `lite` (VIctory-NVIDIA-Lite): o perfil de 8 GB / 16 GB da linha NVIDIA

Fork do `nvidia` (base em comum com ele `48ad7859`, 2026-11-26; com a nossa só `0a435665`), 71 commits próprios, quase
todos sobre o teto de memória compartilhada (`NON_LOCAL`, 7,19 GB em 16 GB de RAM: o nosso é 7,46). A linha NVIDIA mudou
muito do código em relação à avatarmanz: as peças não se portam por cherry-pick.
- **Issue #5** (CLHelper, RTX 4060 Laptop 8 GB): a divisão da memória compartilhada no mundo (4,7 GB de janelas L0, ~1 GB
  delas em dobro); **duas tentativas de cortar o alcance das janelas aumentaram a memória** (+1,65 GB; 9,5 contra 8,6 GB):
  não tentar. `VICTORY_FRONT_GAP_KB` e `VICTORY_SEND_SPARE_MB=128` não deram ganho. **`VICTORY_CAPTURE` +
  `VICTORY_CAPTURE_WORLD` custam ~2 fps** (7,4 % dos quadros acima de 100 ms contra 0,1 %): medir sem captura.
  E um aviso: um `K32EmptyWorkingSet` forçado pode custar mais do que poupa (as faltas de página voltam na thread que envia).
- **PR #7** (`VICTORY_SECTION_MB`, porte do fxceless #1274): o mesmo que temos (D-023/D-030); lá 2 MiB foi o melhor, aqui
  2 MiB terminou numa lista que não fechou e 256 ficou no perfil.
- **PR #6** (`VICTORY_AMBIENT_LEAN=7`): o substituto da luz indireta 2,38 → 1,43 ms de placa, sem mudar fps onde a CPU
  manda. Pequeno para nós (a CPU manda aqui também).
- `0aca58094`: `Weak<Shadow>` no `BufferSweep` "para de prender 4+ GB de janelas L0". O nosso `BufferSweep` guarda
  `Arc<Shadow>` por slot, mas olha cada slot de novo a cada 16 passes (`HEAP_SPREAD`) e não tem o cache de spans por parte
  que prendia as janelas lá: o ganho deve ser menor aqui. Candidato se a memória compartilhada voltar a ser o limite.
- `40efb6699`: `VICTORY_FAULT_UNLOCKED` ligado por padrão (esperas do título nas faltas de escrita 16–19 → 0,01 ms por
  quadro, issue #5). Não existe no nosso código (é do `watch.rs`/`faultbook.rs` da linha NVIDIA).
- `0bba2fb5c` (`VICTORY_NOT_ZEROED`), `b46ed592d` (`VICTORY_ROOT_SAME`), `27c1aca24` (`VICTORY_RESIDENT_LATER`, o
  `EnqueueMakeResident`), `2757333be` (a biblioteca de pipelines invalidada sozinha quando o tradutor muda): portes da
  linha NVIDIA, não existem aqui. O README diz o mesmo que vimos: com cache frio, 0,5–3 fps e draws pulados; aquecido,
  10,9–14,2 fps no começo do mundo (1080p, RTX).
- **Issue #8**: outro usuário de **RX 580** com tela preta no jogo (sem logs). É o nosso caso da tela preta (D-034).

### `lowtide` (lowtide-vi): uma camada nova em C++, ainda nos menus

Do zero, em C++ (11 commits); chega aos avisos legais, não executa compute nem mesh. Não serve como código. O que vale:
- **Issue #1**: o mecanismo do "no lugar" deles: cada `XMemAllocatePhysicalPages` é uma seção `SEC_COMMIT` ("lote"),
  aberta inteira com `OpenExistingHeapFromFileMapping` na primeira vez que um draw a cita (abrir 2 GiB custou 230 ms e
  2 GiB de working set de uma vez). A armadilha 3 deles é a nossa D-032: só serve onde páginas seguidas do título são
  páginas seguidas do lote, e aqui a memória de view é de páginas de 64 KiB soltas.
- Na mesma issue, MrChausson (foxhound-pascal) aponta que `XMemGetWorkingSetStatistics` devolve o `PagefileUsage` do
  processo como uso do título. O nosso `xmem.rs` faz o mesmo, mas **o título não chama essa função** nas nossas rodadas
  (nenhuma linha "the title asks how much memory it uses" nos logs de 2026-12-01): não é a causa de nada aqui.

### foxhound-pascal (github.com/MrChausson/foxhound-pascal, sem remoto): GTX 1080 Ti, sem mesh, 1,3–1,6 fps

Citado na issue #1 do lowtide. `PLAN.md` e `PASCAL-AB.md` (65 KB de A/B) valem a leitura:
- **O quadro é uma soma, não um máximo**: 929 ms ≈ GPU 387 + CPU 539; o que pesa na CPU é a cópia de volta (209 ms) e o
  refresh (185 ms). Plano deles: assentar por pedaços de 64 KiB em `stale_under_flights` (o nosso `host.rs` tem a mesma
  função), depois o "no lugar".
- Medido e morto lá: cache da saída do mesh (0 % de acerto, depende da vista), culling de objetos pequenos, os 39 campos
  de configuração do título (sem ganho próprio), espelho em BAR.
- `CS_PedStandardSkinning_5`: 696 µs por comando contra ~100 dos irmãos (troca de metades por LDS + barreira). O teste
  deles: forçar o caminho `small` de `exchange_halves` (`lower.rs`) nesses compute.

**O que isso apontou no nosso caso:** a quebra da thread que envia nas rodadas da noite de 2026-12-01 mostra a placa
parada 280–350 ms por quadro atrás dela, e nos intervalos com a varredura (`sweep`) essa thread trabalhou 250–420 ms a
mais ("the heaps' records and what is swept"). A suspeita é a amostra do memwatch (todo lote roda com `-MemWatch 1`), que
percorre o espaço de endereços inteiro dentro da varredura. Ver STATE item 44.

## Revisão de 2026-12-03: todas as fontes, mais `nvfj` e `jaxe`

Novos commits desde a revisão de 01/12: `nvfj` +237 (sobre `nvidia/main`), `lobomfz` +329 (linha Linux/Wine, com PRs de
outros), `foxhound` +595 (agora com histórico), `hydra` +15, `amdum` +8, `lite` +6, `jaxe` 1 por branch. Nenhum dos
switches abaixo existe no nosso código.

### O cache de shaders da AMD (o problema da fila de compilação)

- **jaxe #179** (RX 9070 XT): quando o cache do driver (`AMD\DxcCache`) começa vazio, a biblioteca de pipelines do D3D12
  quase não carrega (121 de 4 390) e o jogo compila ~4 000 pipelines na partida. Na AMD a biblioteca depende do cache do
  driver: por isso o `warm --library` não poupava nada aqui. Os arquivos são `<A>.<B>.<C>.<D>.<n>.parc`, e `<A>` segue o
  caminho ou o nome do executável.
- **Medido aqui em 03/12:** com o Agility SDK 1.620.2 o driver da RX 580 (31.0.21923) não grava cache nenhum (nem
  `DxcCache`, nem `D3DSCache`), com `victory.exe` ou com uma cópia de outro nome. Sem o Agility o cache abre na hora
  (arquivos `.parc` novos), mas sem ele o Windows 10 recusa os pipelines (SM 6.6). `D3D12_FEATURE_SHADER_CACHE` com o
  Agility: `driver_managed=true` (flags `0x13`; uma vez `0x1f`); sem ele: `0xf`. `ShaderCacheControl(..., ENABLE)`
  (o modo de desenvolvedor está ligado) devolve `E_INVALIDARG` para os três tipos implícitos. Não houve atualização de
  driver nem do Windows no reinício de 30/11 21:08, depois do qual o cache parou.
- `nvfj` tem `VICTORY_DRIVER_CACHE=0` (desliga o cache do driver com `ShaderCacheControl`); não usar.
- **Resolvido em 05/12 (D-035):** a causa é a versão do Agility. Com o 1.616.1 e o 1.618.5 o driver grava e lê o
  `DxcCache`; com o 1.620.2, não.

### Fila de compilação

- `nvfj` `3569cc0f`: o pipeline que um quadro espera passa à frente e o worker dele sobe de prioridade; "famílias" (mesmos
  shaders, outro estado) feitas antes (`VICTORY_PIPELINE_WAITED_FIRST`). `7f8d8ad3`: um pipeline lento é esperado uma vez
  por rodada, não a cada quadro (`VICTORY_PIPELINE_WAIT_ONCE_MS`).
- `lobomfz` `decc1725`: a primeira partida aprende os pipelines (o título declara ~94 000), para quando nenhum novo chega
  por 60 s e reinicia preparando tudo. `95d5e246`: preparação com 2/3 dos processadores. xmem #325/#336: o `warm` trava
  acima de 12 processos num CPU de 24 threads.
- `lobomfz` `d8fd34b4`: gravar o arquivo de um pipeline novo numa thread própria, sem flush durante a partida.

### A varredura e o memwatch (o que achamos em 01/12, confirmado por eles)

- `nvfj` `0e031c1e`: a volta pelo espaço de endereços segurava o lock dele 0,3–1,1 s a cada 5 s, e a thread de envio
  esperava; virou opcional (`VICTORY_PROCESS_MEMORY=1`). É o mesmo custo do nosso memwatch.
- `nvfj` `0b68e97e` (35 linhas): **`resource::let_go_idle` numa thread própria** (`victory-texture-sweep`;
  `VICTORY_SWEEP_THREAD=0` como antes): 18 ms por passada e até 1,5 s num PC de 16 GB. É o que sobrou na nossa varredura
  (média 67 ms, pico 635 ms em `sweep-aside-k`). Candidato a portar primeiro.
- `nvfj` `168f5cf7`: a varredura inteira numa thread abaixo do normal (`VICTORY_SWEEP_OFF_THREAD=1`; mediana de 56–67 ms
  na thread de envio num Ryzen 5 5600X).

### Refreshes e tabelas (a thread de envio)

- `nvfj` `fda6585b`/`ad065017`: um intervalo sem escritas no diário e com todas as páginas tomadas pula a volta pelas
  páginas velhas; `0c2876c2` (`VICTORY_SCOPED_WRITES`): uma escrita do título só descarrega os refreshes que leem o que ela
  escreve; `6ea9c0f8`: textura vigiada sem escrita vista é comparada a cada 64 quadros.
- `lite` `278eb0ff`: `texture::unchanged` por amostra de 48 KiB e orçamento de 3–8 ms para a passada de texturas;
  `887dc1eb`: workers "wide" e "land" em 50 % das threads (2 a 8).
- `amdum` `d72a1ed5`/`78e32066` (lidos do `jaxe`): a lista guarda as entradas de tabela já tratadas
  (`VICTORY_DRAW_CACHES`), `VICTORY_KEEP_ROOM`, `VICTORY_LIST_HOLDS`, `VICTORY_NOTE_BLOCKS`: ~1 ms cada num PC rápido.
- `lobomfz` `085634f7` (PR #220): só os novos sufixos das cópias por endereço são atualizados (pesa com BVH).

### Issues de máquinas parecidas

- jaxe #162/#161: RX 6600 / 6600M, R5 3600, 16 GB: ~20 fps no low. jaxe #133: `E_OUTOFMEMORY` aos 58 min numa RX 6600
  8 GB / 16 GB (segmento compartilhado cheio). jaxe #101: RX 6600 8 GB fica 1,5–3 GB acima do orçamento da placa em
  qualquer qualidade. jaxe #126: Windows 10 19045 sem Agility recusa os heaps indexados (o mesmo que o nosso).
- Hydra #36: GTX 1050 2 GB / 8 GB RAM, medidas da cascata até a morte e posicionamento em BAR invertido em VRAM pequena.
- foxhound #541/#519: RTX 4060 e 5060 8 GB (onde vai um quadro de 20–22 fps).

## Revisão de 2026-12-05: `lite`, `lobomfz` (mais a branch `rdna2-3`) e dois repositórios novos (ReVIctory)

Fora do ar: `jaxe`, `eikkapine`, `foxhound` (além dos do DMCA de 03/12). Parados desde 03/12: `nvfj` (`b97efa76`),
`hydra`, `amdum`, `lowtide`, `avatarmanz`, `belobug`. Novos: `lite` +5 (`342c573f`), `lobomfz` +87 (`8bf48784`, quase
tudo PRs de outros) e a branch `lobomfz/rdna2-3` (`1aeb9ed0`, Tim-van-Oudheusden, cortes de VRAM), `reterry` e
`revrdna3` (remotos novos).

### Candidatos a portar (o que pesa aqui: CPU da thread que envia, 16 GB de RAM, wave64)

Todos tocam arquivos que temos; nenhum foi medido aqui.

- **`lobomfz` `ae9cce296` (164 linhas): blocos de staging de texturas vazios ficam até 2 min presos na RAM (até 2,5 GB);
  em PCs de ≤ 18 GB isso segurava 1,1–1,6 GB** durante a carga do mundo e o jogo. Lá, com ≤ 18 GB o "linger" desliga
  sozinho (`VICTORY_STAGING_LINGER_MB` para escolher). **Não se aplica direto:** o nosso `pool.rs` não tem esse linger
  (veio depois, em `84c27eb`/`0b3ecee` deles); aqui ficam até `STAGING_KEPT` = 8 blocos vazios. Fica a ideia de medir
  quanto de staging vazio seguramos num PC de 16 GB.
- **`lobomfz` `ba58d1861` (298 linhas): a varredura de VRAM sem lock por textura e sem syscalls dentro do lock de
  texturas** (`first_viewed_positive` num lock só, `um::resident`/`inplace::shown_bytes` antes de `mapped_bytes`,
  `gpu_mapped` ~50× menos). É o nosso `let_go_idle` (67 ms por linha, pico 635 ms): mesmo na thread própria ele segura o
  lock das texturas, que a thread que envia também usa.
- **`lobomfz` `d7ee41187` (367 linhas): buffers de upload das submissões em potências de 2 e reaproveitados**, os parados
  há 10 s devolvidos; antes ~570 MB deles na placa ao fim de 6 min (RX 9070 XT). Placa de 8 GB: vale ver o nosso número.
- **`lite` `2a4ac1ec`, `113c513f`, `363c15ae`, `79fe044a` (22–101 linhas cada): CPU da thread que envia.** `refresh_front`
  de 65–256 spans em paralelo, invalidação dirigida dos `held` no `card_steps`, `send::take` numa passada, work-stealing
  sem mutex em `land::Pool::each`, `Vec`s de rascunho reaproveitados em `Shadow::take` (~2 000 alocações por quadro a
  menos). Lá (RTX 5060 laptop, 16 GB, Series S 1080p) a thread que envia é o teto: 101–105 ms por quadro, 51–53 ms em
  "lists' steps" (33 ms de refreshes), 9–10 fps no mundo com o cache quente. Sem A/B por commit.
- **`lobomfz` `e5243e48b` (523 linhas): programa de pixel wave32 numa onda de 64 do host** — `v_mbcnt_lo` dava 32 na metade
  de cima (faixas escuras piscando nos vidros, #189) e máscaras comparadas só com a dword de baixo. A RX 580 roda todo
  pixel em ondas de 64; o nosso `lower.rs` já trata `v_mbcnt` e o layout de lanes do console (D-033/D-034), mas talvez não
  em pixel. Conferir com o teste deles antes de portar.
- `lobomfz` `cbeb035d9` (warm deixa 2 threads livres por worker padrão), `bf82ac5c4` (o tempo do primeiro pipeline de um
  worker não inclui a partida dele), `1d234cc01` (carga da biblioteca por nome exato), `a8df01cd6` (corrida no alocador de
  faixas do loader).
- `lobomfz/rdna2-3`: `e4e4c9760` (bury lag no ritmo dos quadros, poda de pools), `b44867533` (1 548 linhas, pools WC
  promovidos sob demanda), `6b7033434` (stand-ins dentro do teto de VRAM). Maiores e com o código `um` do Linux.

### ReVIctory (`reterry`) e ReVictory-RDNA3 (`revrdna3`): outra linha, com números

Outra base (sem commit em comum), exige mesh e 32 GB; porte só peça a peça, entendendo o código. O que eles têm que nós não:
- **`crates/victory-recomp`**: ~33 funções quentes do título trocadas por Rust (preenchimento de tabelas de descritores,
  anel de constantes, alocador dos heaps 0/2, lock/fila MPMC, bind de streams de vértices, busca de parâmetros, LOD,
  culling AVX2). Cada uma confere os bytes do prólogo antes do desvio (`VICTORY_RECOMP=1|2`, desligado por padrão). No
  RDNA3 deles a "CPU prep" do quadro caiu de 15,5 para 9,0 ms entre versões (não só pelo recomp). AVX2 basta (Zen 2 tem);
  o AVX-512 do `revrdna3` não roda aqui. É a peça de maior potencial para um PC limitado pela CPU, e a maior para portar.
- **`VICTORY_TILE_HEAP_MB`** (PR #74, de `lobomfz` `48c465c4`, `memory_budget.rs`): o título pede um heap de streaming
  de 6 236 MiB no Series X e 3 977 no S, e o enche como cache; aqui é tudo RAM presa. O patch troca o tamanho no
  `movabs` do Series X (`+0x24796bc`), de 1 024 a 6 236, conferindo os bytes antes. **Não existe aqui**, e nós já rodamos
  como Series S: o que valeria é achar o local do tamanho do Series S e pedir menos que 3 977 MiB (RAM presa a menos num
  PC de 16 GB, com o risco de texturas atrasadas). Candidato forte para a frente de memória.
- Tabela de páginas por software (`-SoftPages`, padrão lá): as remapeações de 64 KiB do título rastreadas no espaço do
  usuário e mapeadas sob demanda, em vez de até 2 ms por chamada de memória virtual do Windows.
- "Slot lock waits" de 20–37 ms por quadro zerados entre versões deles (o que era não está dito no README).
- Para Windows 10 eles instalam o Agility **1.621.0**; numa RX 580 isso provavelmente tira o cache do driver, como o
  1.620.2 (D-035; o 1.621 não foi testado).

## Revisão de 2026-12-07: todas as fontes, mais `larpamd`, com foco no código traduzido

Novidades desde a última busca (commits novos): `larp` 447 em `main` e ~100 branches novas, `larpamd` 229 (novo),
`revrdna3` 369, `reterry` 246, `lobomfz` 119 em `main` e 53 em `rdna2-3`, `lite` 7, `amdum` 1. Sem mudança: `avatarmanz`,
`belobug`, `foxhound`, `hydra`, `lowtide`, `nvfj`. O `amdum` trocou de base: desde `5b415cdc` ele é o `larp` (`main`
`459db13`) mais o trabalho AMD dele. Os dois forks AMD mais ativos (`larpamd` e `amdum`) estão agora na linhagem `larp`.

**Para o código traduzido (a frente atual), em ordem do que esperamos ganhar na RX 580:**

1. **Otimizações do código emitido, do `reterry`** (o nosso otimizador é o mesmo código: o deles foi para um crate
   `victory-dxil`, o nosso está em `crates/victory-shader/src/emit/bitcode/opt.rs`; o `lower.rs` deles foi dividido em
   `lower/`). Cada uma tira instruções de todo programa que lê memória do título ou LDS:
   - `da098dce` reusa as cargas do diretório de páginas da memória do título entre stores;
   - `cd23bb02` marca as cargas de `SLOT_STRIDES`/`VIEW_SIZES` como leituras puras (o otimizador pode juntá-las e içá-las);
   - `19fdb321` junta os limites de faixa do LDS por dominador e faz o `format_load` com recíproco separado;
   - `85eb2953` dobra `is_nan` e bitcasts de forma segura, `v_med3_f16` nativo em FP16, `gather4_l/_o` inteiros.
   Medir sem o jogo: traduzir os 13 programas mais pesados antes e depois (`victory translate` com
   `VICTORY_HOST_MIN_WAVE=64`, contagem de instruções com `.local\analysis\dxilinfo.py`).
2. **Correções AMD do `larpamd`/`larp`** (outra base, crates `larp-*`; porte de ideia, não de patch):
   - `5d8a17b0` `LARP_NO_LIVE_QUADS`: na AMD com Windows, pixel shaders cujos pixels descartados seguem com o quad
     (`isHelperLane` + quatro `QuadReadLaneAt` por descarte) derrubavam o device segundos depois de entrar no mundo
     (`0x887A0006`). O nosso tradutor não gera essa forma nos descartes (o passe `c3878e7eee5ae6e5` tem 2 `discard` e
     nenhum `isHelperLane`); usamos `isHelperLane` só nos laços de waterfall. Vale conferir se algum programa nosso cai
     nessa forma por outro caminho.
   - `087d7d96` (`reterry`) e `f6954fca` (`larpamd`): índices do heap lidos como um valor por onda
     (`WaveReadLaneFirst`) na AMD, contra perda de device na RDNA 2.
   - `4f38159e`: um descritor juntado depois de um salto por lane toma o salto para a onda toda, como no console.
   - `2b609ba3` (dados d16 de views inteiras mantêm os bits), `0184c6d0` (`textureLoad.i32` em `image_load` inteiro),
     `254533d2` (atômicos de buffer pelo heap tipados por views de 32 bits): correção de imagem.
3. **Shaders de substituição do `larp`** (`crates/larp-gpu/src/shader_replace.rs`, `shaders/replace/`): HLSL escrito
   à mão no lugar da tradução de um programa, escolhido pelo hash. 89 programas; 28 deles existem entre os nossos 1 122
   de compute, mas **nenhum dos 4 mais pesados** (`7a071f90`, `39f0e9ae`, `22f49712`, `512416d9`). O mecanismo valeria
   para escrevermos os nossos, mas um HLSL que reproduz um programa do título é derivado dele: decidir com o usuário
   antes, pela política de assets.
4. Menor: `663aedc6` (`reterry`) corrige um `0x887A0006` escrevendo o slot do CBV principal num commit "no lugar";
   `lite` `0d51c03d` porta `VICTORY_HEAP_TWIN` e `VICTORY_CBV_ALIGN=1` do Darner (CPU da thread de envio); `lobomfz`
   `main` traz cortes do tempo de tradução (poda de blocos inalcançáveis antes do SSA), que é CPU, não placa.

## Revisão de 2026-12-07 (noite): o que entrou nas fontes desde a manhã

Commits novos: `larp` 213 em `main` (e ~80 branches novas de agentes), `lobomfz` `main` reescrita (+555, a antiga em
`old-main`) e 17 em `rdna2-3`, `larpamd` 48, `reterry` 30, `hydra` 6, `revrdna3` 4. **Fora do ar ou sumidos:** `nvidia`,
`dexnom`, `rx580` e `razda` deram 403 no fetch; `eikkapine`, `jaxe` e `vktory` não existem mais no GitHub.

- **Portado:** `larpamd` `4385d737` (Yoshi-233): `v_nop`/`v_pipeflush`/`v_clrexcp` não levam dword literal, e o `v_cmpx`
  em VOP3 escreve só o EXEC. Os 13 mais pesados traduzem byte a byte igual.
- **Não se aplica:** `reterry` `0a66c957` corrige a uniformidade nos passes de içamento de handles e de leituras uniformes
  do otimizador deles (`hoist_heap_handles`, `fold_uniform_wave_reads`), que nós nunca portamos. `larp` `2502e452`
  (`LARP_HOST_FLOAT`, para NVIDIA) são as mesmas três formas do nosso `VICTORY_GCN_FLOAT` (máximo/mínimo, produto legacy,
  med3).
- **Deixado de lado:** `larpamd` `3891806c` (abs/neg bit a bit em `v_mov_b32`/`v_cndmask_b32`, `v_cvt_rpi` sem arredondar
  duas vezes, `v_interp_*_f16`): o próprio `larpamd` reverteu (`ac1bae21`) porque muda 61 % dos programas por casos de
  borda (denormais, NaN). Os shaders de substituição novos do `reterry` (HLSL à mão de programas do título) seguem a
  política da revisão anterior. O resto é CPU, memória, RT, launcher ou Linux.
- **Achado depois (08/12, madrugada), procurando a causa das rodadas que paravam:** fxceless, `0438a1b7` ("a save
  version that cannot be removed does not fail the container"), nas PRs 253 e 307 do VIctory-NVIDIA (`refs/pr/nvidia/`,
  já buscadas antes do 403). Portado (`63b0c7f0`, MEASUREMENTS). **As PRs buscadas guardam correções que a base não tem:**
  antes de escrever uma correção, `git log --all -S '<trecho>' -- <arquivo>` acha o mesmo conserto pelos refs de PR.

## Revisão de 2026-12-08 (manhã)

Commits novos: `larp` 19 em `main` (e ~10 branches novas), `larpamd` 15, `reterry` 3, `lobomfz` 2. Os outros sem mudança.

- **Portado:** `larpamd` `126c1707` (TibixDev, PR 725): ao passar uma pasta de save do layout antigo para versões, um
  arquivo que outro programa segura era deixado de fora e apagado com a pasta antiga; o nosso `migrate` era o mesmo.
- **Portado:** `larp` `58a733cb` (deebsy): o título regrava a escala de LOD do mundo (+0xa15e200) depois do apply das
  configurações (1,0 na partida do LOD, 0,0 num init), então o nosso `VICTORY_LOD_SCALE` sumia ~40 s depois do início.
  O mesmo build (`b99f876b`); lugares do VIctory-Hydra `ecbd78be7`. O nosso agora segura o valor.
- **Testado e deixado:** a ideia do `LARP_SHADER_FAST_LEGACY_MUL` (`larp` branch `perf/shader-rcp-vecload-and-opt`,
  `7ea11af5`, ExzoTikStyle): produto legacy simples onde nenhum fator vem de divisão ou transcendental. Pega 12–33 % dos
  produtos dos dois programas pesados (MEASUREMENTS, 08/12 manhã). O resto do mesmo commit (cargas vetoriais juntas,
  `arcp` no recíproco, `fmad`) já foi medido aqui sem ganho (`VICTORY_SHADER_OPT=127`; o driver já usa `v_rcp`).
- **A conferir:** `larp` `9b3d8db9` (o recíproco arredondado certo onde um arredondamento o lê: as reflexões de tela em
  quadrados 4×4 na NVIDIA, cujo `1/x` erra 1 ULP). Na AMD o `1/x` vira `v_rcp_f32`, o mesmo do console: só olhar se as
  reflexões na água ou no vidro aparecerem em quadrados.
- O resto é Linux/RADV, frame generation, overlay, RT por hardware, entrada e docs.

## Revisão de 2026-12-10: as fontes que o usuário trouxe (larpcity, victory-bogdy, MiniXS) e as de sempre

Remotos novos: `larpcity` (github.com/larpcity/larp: o `larp` no endereço oficial; o mesmo histórico de
`gamingwithhomie/larp`), `bogdy` (github.com/ByBogdy/victory-bogdy) e `minixs` (github.com/Androtim/MiniXS).

- **Portados:** nvidia `38b983ea2` (cxchhh, `VICTORY_SMALL_WHEN_FULL`: os níveis pequenos de uma textura sem lugar;
  já estava em STATE "Próximo 5" desde 05/12) e lobomfz `c32962b0a` (Tim-van-Oudheusden: o primeiro bloco de uma
  textura colocada não passa do fim dela). MEASUREMENTS de 10/12.
- **victory-bogdy:** fork para AMD que exige mesh shaders (RX 6000+); histórico sem base em comum (96 commits). Nada de
  textura ou memória que sirva aqui.
- **MiniXS:** sobre o `larp` (crates `larp-*`); o "conserto de textura preta em três partes" (`6ba1ebe8f`) e os cortes de
  VRAM são da arquitetura do `larp` (streaming de mips, orçamento de stream) e não se portam como código.
- **lobomfz:** `1841a8df8` (sala de VRAM para títulos em placas até 14 GiB) mexe no `um.rs`, que esta base não tem;
  `bf01e7479` (mips iniciais zerados no `refresh_levels`) é grande (716 linhas) e fica para ver se aparecer textura com
  níveis zerados.
- **larpamd:** `88c323fcf` (slots de texturas que o título soltou viram nulos) e os orçamentos de stream são do `larp`.

## Revisão de 2026-12-10 (tarde): antes da frente dos registradores

- **Fora do ar por DMCA** (avisos da Take-Two no GitHub, 01/12): `nvidia` (trustno1-coder), `dexnom`, `rx580` e
  `razda` respondem 403; `eikkapine` (victory-amd), `jaxe` e `vktory` não existem mais. As refs locais
  (`refs/remotes/<remoto>`, `refs/pr/<remoto>`) continuam aqui; o espelho `nvfj` (Forgejo) ainda responde, parado em
  `b97efa76` (01/12).
- **Novos desde a manhã:** `larpcity`/`larp` +100 (correções de corrida e limites; nada de registradores), `reterry`
  +134, `revrdna3` +724 (a fusão do larp v1.3.0 AMD), `lobomfz` +33 e a branch `unstable` (RT por hardware como padrão,
  wave32: fora do nosso alcance), `lite` +14 (ReBAR/`GPU_UPLOAD`, que a RX 580 não tem), `minixs` 2.1.2-rc (portes do
  larp), `bogdy` +2 (docs).
- **Sobre pressão de registradores, só uma coisa:** o otimizador de DXIL do `reterry` (`victory-dxil/src/bitcode/opt.rs`,
  `hoist_heap_handles` com `cap_heap_handle_hoist`) deixa de içar handles do heap para o bloco de entrada em pixel
  shaders com mais de 10 handles, que estouravam os 106 SGPRs e derramavam em `v_writelane`. A nossa tradução cria cada
  handle onde é usado; não se aplica. Ninguém trata a causa que achamos (valores escalares do console carregados por
  cargas vetoriais: ver MEASUREMENTS de 10/12, "os escalares em registradores vetoriais").
- O otimizador do `nvfj` (8 098 linhas contra as nossas 2 312) tem LICM e `simplify_cfg`, que não temos; ficam como
  candidatos se o número de instruções voltar a pesar.

## Revisão de 2026-12-11: VODKA (skuza-oss/vodka), trazido pelo usuário

Remoto novo `vodka` (github.com/skuza-oss/vodka, `main` = `8c65543e`, v0.5.5). É o `larp` do build CNF
(roystonfernz21/CNF-larp-GTA-6; o primeiro commit, `ce75e9b6`, diz "upstream cnf src_3 (67a25de)") com portes do
`larpcity`, do Darner, do OceanDrive, do MiniXS e do GIMZZY, mais um launcher. Criado em 06/12, ~2 300 estrelas. Exige
**NVIDIA RTX** (SM 6.6, ondas de 32, AVX2): o README manda os donos de AMD para o build AMD do `larpcity`. Sem base em
comum com a nossa: comparar por ideia, não por patch. Números deles: RTX 3070 + Ryzen 5 7600 (6C/12T), Series S, 1080p
com DLSS, ~30 fps na cidade.

**O que serve aqui, ligado à frente da thread de envio:**

1. **Presents que podem rasgar (`ALLOW_TEARING`).** No `host.rs` deles, `TEARING`: a swap chain é feita com
   `DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING` quando o sistema tem `DXGI_FEATURE_PRESENT_ALLOW_TEARING`, e todo `Present(0, …)`
   leva `DXGI_PRESENT_ALLOW_TEARING` (`LARP_NO_TEARING=1` desliga). O comentário deles: um present no intervalo 0 sem a
   flag fica preso ao refresh fixo da tela, em janela como na tela inteira. **A nossa base nunca teve isso**
   (`Present(0, DXGI_PRESENT(0))`), mas as outras linhas têm: VIctory-Hydra `71f001c3e` (ToLIManl, `VICTORY_TEARING`, com
   recuo para o present comum se a flag for recusada), ReVIctory `ea1c5709c` (zeex64, com 3 buffers), MiniXS `39b3fba2b`
   e foxhound. É o primeiro suspeito do nosso `Present` de ~14 ms com a janela do jogo na tela (MEASUREMENTS de 10/12).
   Portado como `VICTORY_TEARING=1`, desligado por padrão (MEASUREMENTS de 11/12).
2. **Quantas threads traduzem as listas.** `225e47f8a`: num 6C/12T, 6 threads de tradução deram 43,0 fps contra 40,8
   com 10 (+5,4 %), porque 10 disputam os 6 núcleos com as threads do título; o padrão virou metade das CPUs lógicas.
   O `larpcity` (#2837, num 6C/12T) tinha achado o contrário: 10 ganhou de 8 em todo par. O nosso `VICTORY_THIN_THREADS`
   é 8 por padrão e nunca foi medido; no perfil da thread de envio (10/12) as 8 threads `victory-list-*` somam 2,1 núcleos
   e estão no caminho crítico do quadro. **Medido em 11/12** (MEASUREMENTS), no corte: 6 threads 11,55 fps, 8 11,24,
   10 10,80 — a mesma direção do VODKA.
3. **O `Present` numa thread própria** com o mesmo nome do nosso: foxhound `a46a66ef2` (Aaron, 01/12,
   `VICTORY_PRESENT_ASIDE=1`, para a espera do frame generation dentro do `Present`). A diferença: lá nada nosso vai à
   fila de desenho enquanto o present está fora (o envio espera), para a ordem da placa ficar a do título; no nosso a
   thread de envio segue mandando listas, e o present pode entrar na fila depois de listas do quadro seguinte (o flip
   sai mais tarde, sem frame generation para quebrar).
4. **Emulação de mesh por draws de vértices** (PR #381, para GTX 10): `meshemu` (do "FF7 Rebirth Mesh-Shaderless patch",
   de JamieTheAnything; overflow como no DirectMesh, de lonewolf0622), draws por cantos para mesh indireto (AMRIATO, de
   3amriiato) e o pacote cicicitroen/pascal-gtx10. É outro caminho que não o nosso (compute que desenha o que o mesh
   desenharia); vale ler se o `end_mesh_run` (34 % das threads de lista) continuar pesando.
5. Menores, da arquitetura do `larp` (não se portam como código): listas de comando gravadas em várias threads
   (`larpcity` #3863), espera de fence por `WaitOnAddress` (#4477), envios juntados (152 → 78 listas por quadro), threads
   de compilação do D3D12 abaixo do normal (`LARP_THROTTLE_NV_COMPILER`, opt-in porque inverteu prioridades por segundos).
   Para essas threads nós já temos `VICTORY_D3D12_BACKGROUND=0` (`SetBackgroundProcessingMode`), com o mesmo comentário
   de origem.

Sem uso aqui: DLSS, XeSS, frame generation, HDR, ultrawide, teclado e mouse, o launcher e os shaders de substituição
(HLSL de programas do título; a mesma decisão da revisão de 07/12).

### Todas as otimizações do VODKA, pelo que pesa aqui (lidas no mesmo dia, a pedido do usuário)

O `larp` descende do VIctory (o `thin.rs`, o `copy_stale` do `shadow.rs`, os hooks por BLAKE3 são os mesmos códigos de
origem), mas a gravação das listas, as tabelas de descritores e o envio foram reescritos lá: quase nada entra por
cherry-pick. Em ordem do que esperamos ganhar no PC do projeto e do custo:

1. **O build.** `efcd2aed7`/v0.3.0: LTO "fat", `codegen-units = 1`, `-C target-cpu=x86-64-v3` e PGO (perfis do prólogo e
   da cidade) deram **+4,1 fps de mediana e −0,5 ms de CPU por quadro sobre o LTO "thin"**; mimalloc como alocador global
   (v0.4.0). **Todas as nossas medidas e o `play.ps1` usam `target\diag`, sem LTO e com 16 codegen-units** (o perfil
   `release` tem LTO "thin" e 1 unidade e nunca foi medido; o Belobug PR 649, "AVX2 codegen e fat LTO", estava em
   UPSTREAM.md como "avaliar"). O Zen 2 tem AVX2. Não pede código: só builds e rodadas. **Medido em 11/12:** `release`
   +0,7 %, LTO "fat" + `x86-64-v3` +1,3 %, ruído (D-052): aqui a CPU do nosso código não é o limite. **O mimalloc,
   portado em 17/12 (D-060)** com as opções do VODKA (`apps/larp/src/main.rs`), deu +11,3 % no corte: com a neblina fora
   o limite passou à thread de envio, que esperava o lock do heap do Windows.
2. **Threads de lista** (`225e47f8a`, acima) e **tearing** (acima). **Medido em 11/12:** threads de lista em metade das
   CPUs (6) por padrão; o tearing não ajuda (o `Present` lento é o DWM compondo, e composto não rasga).
3. **Densidade de pedestres e de carros** (`225e47f8a`, `population.rs`, do `larpcity` #2563): cinco getters do título
   (endereços para o 1.0.2.1, o nosso build `b99f876b`) devolvem o multiplicador vezes o nosso; menos trabalho nas
   threads do título (2,7 núcleos no corte) e menos draws. É uma troca de qualidade, como o `VICTORY_LOD_SCALE`.
   Portado como `VICTORY_CROWD` / `VICTORY_TRAFFIC` (0 a 1,5; desligados por padrão). **Medido em 11/12:** a 0,5, +4 %.
4. **Floats subnormais zerados nas threads do título** (`placement.rs` `console_float_mode`, MXCSR `0x8040`, ligado por
   padrão lá "como no console", de GIMZZY): o processador não toma o caminho lento dos subnormais. Portado como
   `VICTORY_FLUSH_DENORMALS=1` (um `CreateThread` nosso para o título), desligado por padrão. **Medido em 11/12:** ruído.
5. **Fila de compute de verdade** (`LARP_ASYNC_COMPUTE`, ligado por padrão no v0.5.0: "+14,2 % nos 1 % piores" na
   cidade): as filas de compute do título numa fila D3D12 do tipo compute, sobrepondo-se ao desenho. O GCN tem 4 ACEs e é
   onde o async compute mais rende, e na base a placa é o limite. **Não se porta pequeno:** a linha `larp` tem duas filas
   do host (`queues.rs`, com as esperas entre elas), a nossa tem uma só para tudo.
6. **O otimizador de DXIL** (`opt.rs`: 13 198 linhas contra as nossas 2 312, o mesmo código de origem): `simplify_cfg`
   (#3758), `fold_simple_diamonds` (OceanDrive), `hoist_loop_invariant`, `coalesce_raw_reads`/`widen_raw_reads`,
   `collapse_invariant_wave_waterfalls`, `fold_uniform_wave_reads`, `hoist_heap_handles`, `remove_guarded_selects`,
   `retype_float_joins`. Lá: −28 000 instruções estáticas no corpus, e +2,4 % no prólogo limitado pela GPU (v0.5.0).
   Cuidados que eles mesmos tiveram: `narrow_raw_loads` deixou cenas brancas nas RTX 50 (#142); a contração de `fmad` deu
   z-fighting (desligada). Na D-051, menos registradores não deram fps na RX 580; contar instruções antes de portar.
7. **O envio por partes** (`sendprep.rs`, de GIMZZY; `LARP_SEND_AS_PREPARED`): uma submissão grande vai em 2 ou 3 grupos
   fechados nas dependências, e a placa começa o primeiro enquanto a CPU prepara o resto (até 1,29 ms por quadro de
   sobreposição). É o nosso "a placa parada atrás da thread que envia" (10–14 ms por quadro no corte). Porte médio
   (o caminho dos voos "late" é parente do nosso). **Medido em 11/12** (`VICTORY_SPLIT_SEND`, D-053): neutro. Cortar em
   dois 6 dos ~15 envios por quadro deu 11,46 contra 11,50 fps, e a placa continua parada ~11 ms por quadro: ela fica
   parada no meio da preparação de cada envio, que tem custo fixo.
8. **Refreshes que pulam o que ninguém escreveu** (`shadow/cold_skip.rs`, `LARP_COLD_SKIP`, de MiniXS #482/Boxon): por
   pedaço de 2 MiB, uma marca da última escrita no diário; um refresh que já viu o pedaço inteiro em dia o pula em O(1).
   O nosso `copy_stale` é a mesma função de origem, página por página. Os nossos refreshes custam 12–15 ms por quadro
   no corte, mas ~90 % deles já não copiam nada: o ganho depende de quanto do custo é a volta pelas páginas. **12/12**:
   22 400 refreshes por quadro sobre 18 GB de faixas, 7,5 GB olhados e achados iguais; a nossa conta anda só pelas páginas
   anotadas (`Notes::each`). Adiado (D-054): a placa já trabalha ~86 % do quadro no corte.
9. Menores ou da arquitetura deles: cache de views por lista (`byte_views`, ~2 500 `CreateShaderResourceView` a menos por
   quadro), tabelas "standing" sem cópia, `SetRoot32BitConstants` só do trecho mudado, `OMSetRenderTargets` sem repetir,
   listas juntadas (152 → 78 por quadro), retângulos sem geometry shader (por shaders de substituição: não), o write watch
   em 64 faixas (o nosso já tem shards), `WaitOnAddress` nas esperas de fence, MMCSS "Games" nos workers.

## Revisão de 2026-12-12: todas as fontes, com foco no fallback de mesh

Commits novos desde 10–11/12: `larp`/`larpcity` +971, `lobomfz` +139, `vodka` +42, `bogdy` +4, `revrdna3` +2; os outros
parados. Remotos novos, todos do GitHub: `oldwolf` (bymsec/victory-rx580), `pascal` (cicicitroen/pascal-gtx10), `nomesh`
(cgz12345/larp-nomesh-patch), `directmesh` (lonewolf0622/Mesh-Shaders-for-Rdna-1-), `amriato` (3amriiato/AMRIATO), `meshemu`
(JimmyMcThiccus/FF7-Rebirth-Mesh-Shaderless-patch); o PR #381 do VODKA em `refs/pr/vodka/381`. O `yoraudev` dá 403.

**O que serve aqui, em ordem:**

1. **Mesh como vertex shader, do `oldwolf`** (fork "Old Wolf" para RX 580; base `ffe310eb` com a nossa, a mesma do `rx580`).
   `84b3f22a8` (bymsec, 09/12): **+20 % de fps numa RX 580 (8,0 → 9,6 na praia)**.
   - Um programa de mesh cujas threads nunca se encontram (sem LDS, barreira, operação entre lanes, store ou atômico) é
     traduzido uma segunda vez como o vertex shader do draw indexado. O `SV_VertexID` dá o grupo e a thread; o
     `v_readfirstlane` vira o valor da própria lane, porque numa onda do VS há vértices de grupos diferentes.
   - O compute do fallback passa a escrever só os índices, sem vértices. O driver tira a conta morta dos vértices, e o
     compute, que aqui roda em ondas sozinhas na placa (MEASUREMENTS de 08/12), encurta. A conta dos vértices vai para as
     ondas do VS, que se sobrepõem ao trabalho de pixel.
   - Lá 8 678 de 8 765 programas de mesh se qualificam; no jogo, 1 756 de 1 760 pipelines. `VICTORY_MESH_VS=0` desliga.
   - O fallback deles é o `mesh_emu.rs` da linha `rx580`, e o nosso é o do avatarmanz#20, então se porta a ideia e o
     código do tradutor (`lower.rs`, `shader.rs`), não o patch. No nosso pipeline os bindings do mesh já entram no root
     signature com visibilidade ALL (`pipeline/host.rs`), então um VS que lê o que o compute lê não muda o root signature.
2. **O mesmo esquema no `meshemu`** (`meshemu/docs/DESIGN.md`; também em `pascal/main:meshemu/`), medido numa Titan V:
   - mesh como VS ("v7"): +19 % de fps em média e +24 % no mínimo; o compute ficou 3,6× mais barato e o draw ~7 µs mais
     caro;
   - "v8", um VS por canto, sem compute nenhum: −3,1 %, porque são ~3× mais execuções do VS;
   - "v6", juntar os computes de vários draws, o nosso `VICTORY_MESH_RUN`: só 2,2 draws por grupo, e a imagem piscava
     por causa da previsão de tamanho;
   - escrever menos bytes no compute não mudou nada. Lá, o que pesa é a conta do próprio programa e a espera antes dele.
3. **Os programas de mesh deste jogo se qualificam**, pelo `nomesh`. O `docs/amd-rdna1-investigation.md` mostra a
   tradução da linha `larp`, da mesma origem que a nossa: 0 barreiras, 0 laços, nenhuma operação de onda além do
   `WaveReadLaneFirst`, 0 bytes de LDS (`0a2ea81ca59d6510`: 120 VGPRs).
   - O `LARP_MESH_FAST` deles (de Carl Llewellyn, `78956db`/`1d60aae`) é o mesmo esquema, mas experimental e sem teste
     em AMD.
   - Aviso: na RX 5700 XT o `mesh_emu` deles trava a placa (`0x887A0006`) sem nenhum erro de validação.
4. **Pular os draws de mesh das cascatas de sombra distantes** (`LARP_SKIP_SHADOW_MESH`, do darner-nomesh-patch, no
   PR #381 do VODKA, `draw.rs` `far_shadow_mesh`). No low, o atlas do sol é um alvo só de profundidade de 768×3072 com
   quatro células, da mais perto para a mais longe; a partir da célula `keep` (2 por padrão), os draws de mesh não saem.
   Um alvo de profundidade que o viewport enche, a sombra de uma lâmpada, sempre sai. São ~60 linhas aqui (`set_targets`
   já resolve o DSV, e há duas entradas: `dispatch_mesh` e o `execute_indirect` de mesh). É uma troca de qualidade, como
   o `VICTORY_CROWD`.

**Sem uso aqui:**
- Os draws "por canto" do PR #381/AMRIATO dependem do `d3d12.dll` do meshemu na frente do sistema (um proxy que converte
  DXIL de mesh shader; nós não geramos mesh shaders na RX 580).
- O `larp` recusa placas sem mesh (exit 78). O `eba0bf25c` dele ("optimize mesh lowering", 9 877 linhas, sem descrição)
  é do caminho nativo.
- `lobomfz` e `vodka`: RT por hardware (meshlets na BVH).
- DirectMesh: RADV/Linux; só a ideia de continuar um draw que transborda em vez de cortá-lo.
- Citados e não baixados: frojo2211-ctrl/VIctory-RDNA1-Hybrid, DanShag/deVIant, agustinmorantes/FF7RebirthLegacyGPUCompat.

## Revisão de 2026-12-14: VODKA v0.7.0–v0.7.3 e o `vodkardna`, trazido pelo usuário

O VODKA ganhou 57 commits desde `b41937665` (v0.6.3) até `bd9b7c28d` (v0.7.3). A maior parte é launcher, Linux, DLSS 5 e
frame generation. Há também um commit grande, `60e4ffd27` (v0.7.2-dev), que junta o "Whiskey" v0.1.1 de @frizzynero
(bindings promovidos ao root signature, barreiras juntadas, "paired shadows", vetorização de `s_buffer_load`) com a
memória e o RT. O `vodkardna` (VGLALALA, o mesmo autor do `revrdna3`) é o VODKA para Radeon RDNA 2–4. Os dois são da
linha `larp` (crates `larp-*`) e não têm base em comum com a nossa. **Nenhum dos dois cita Polaris nem a RX 580.**
Também atualizados nesta revisão: `larp`/`larpcity`, `nomesh` (12 branches novas), `lite`, `lobomfz`, `bogdy` e `minixs`.

**O que serve aqui:**

1. **Teste de profundidade antes do pixel shader, como o console faz.** O `DB_SHADER_CONTROL` do programa de pixel tem
   o bit 12 (DEPTH_BEFORE_SHADER, o `[earlydepthstencil]` do HLSL). Sem export de profundidade, stencil ou cobertura,
   o tradutor marca o DXIL com ForceEarlyDepthStencil (`lower::early_depth`).
   - Está no `larp` desde a importação inicial (`85b5b41a9`, larp 1c2a608) e segue no VODKA. O nosso lia o registro
     (`native.rs`) e não o usava.
   - Sem a marca, a placa testa a profundidade depois de um programa que descarta pixels ou escreve em views: roda o
     programa para pixels que o teste depois rejeita e guarda as escritas deles.
   - Portado como `VICTORY_EARLY_DEPTH` (D-056). A medida está em MEASUREMENTS de 14/12.
   - O VODKA ainda tem o `LARP_EARLY_DEPTH_RECOVER`, opcional, que marca também os programas "limpos" (sem descarte nem
     views). Nesses o driver já testa antes por conta própria, então não foi portado.
2. **DCC/HTILE preservados nas leituras** (`vodkardna` #78, `098203d4b`, opcional com `LARP_KEEP_SRV_LAYOUT=1`): render
   targets lidos como textura ficam comprimidos. Lá isso vem pelas enhanced barriers (layouts); o nosso usa
   `ResourceBarrier`. Fica como candidato: achar onde os nossos alvos passam por COMMON, que na AMD obriga a descomprimir.
3. **VRAM de 8–10 GB** (`vodkardna` 1.4.1-pre.1, `9cd83d07b`): a pressão do streaming de texturas sobe até o nível 4
   quando o uso passa do orçamento do Windows; slabs de 16 MiB em placas com menos de 10 GB; heaps vazias liberadas depois
   de 1 s. O nosso código de memória é outro (`memory.rs`, `residency.rs`). Serve se a VRAM voltar a limitar; hoje o
   limite é a placa e a thread de envio.
4. **Soma de floats de 16 bits numa onda de 64 em que nem toda lane roda** (`50865a85b`, Lucas Reis, de larpcity #183
   e #5459). O nosso `half_sum` recusa esse caso, e o programa então não é traduzido. É o rig facial (`CS_FormulaOperation`)
   no RADV. Nas rodadas de 12/12 a recusa não aparece no console; portar se aparecerem rostos parados.

**Sem uso aqui:**
- As regras por hash (`LanePairs`, `WaveWide`, "paired shadows", os pré-passes do SSR) servem a placas de 32 lanes. Na
  RX 580, com 64, a onda de 64 do console já cabe numa onda.
- Os ~100 shaders reescritos à mão em `shaders/replace/*.hlsl` (incluindo os quatro "promovidos" com sidecars) são
  shaders do jogo reescritos, e a regra nº 1 não os deixa entrar no repo.
- Bindings promovidos e barreiras juntadas: o desenho de barreiras e descritores deles é outro (enhanced barriers, lotes
  com "twins"), e esse é o lado da CPU, que tem teto de ~14 % no corte.
- `7e2810013` (VGLALALA, de larp-amd `5414ec2`): troca um desvio sobre uma condição negada pelo desvio sobre a própria
  condição, porque o compilador da AMD errava a primeira forma numa RX 7800 XT (o sol direto sumia). Essa forma só nasce
  dos passes de otimização deles (`simplify_select_trees` e outros), que não temos.
- Float rápido na AMD (`vodkardna`: 0x19; estrito na RDNA 2/3 por causa de manchas pretas de NaN): já escolhemos a forma
  de float da GCN (D-049).
- DLSS 5, FSR FG, XeSS, launcher, Linux e controles.

## Revisão de 2026-12-20: PengVIn e o motor do victory-bogdy (Radicle), trazidos pelo usuário

Remotos novos: `pengvin` e `bogdyrad` (git por HTTPS no seed `iris.radicle.network`, `https://iris.radicle.network/<rid>.git`;
os patches do Radicle vêm com `+refs/namespaces/*:refs/rad/pengvin/*`).

- **Nada se porta agora para os 20 fps.** O PengVIn roda só no Linux, com um backend Vulkan próprio e caminhos nativos de
  GFX10–12; os 81 patches são controles, mods, FSR/DLSS, RDNA 3–4 e correções do tradutor deles para SPIR-V. O motor do
  bogdy (V2.7.0, base VODKA) recusa a placa sem SM 6.6, sem enhanced barriers ou sem mesh shaders: a RX 580 não tem
  nenhum dos três, e o que ele muda é para RDNA 2–4 (o próprio `docs/v2.7/LOW_END_HARDWARE.md` dele diz isso).
- **Duas ideias para depois:**
  - **Para a fase da VRAM** (o FSR caber), o bogdy pede ao streaming do título 0 a 2 níveis a menos de toda textura
    (`cardmem.rs`, `TextureDetail`, por um hook na escolha de banda do título) e tem uma "escada de 8 GB" e heaps menores
    em placas pequenas. É por hook no exe (endereços), então o porte precisa de cuidado com a regra de nada do jogo no repo.
  - **Para a thread de envio**, o PengVIn sabe das escritas do título nos sites que as fazem (`pengvin-game/src/hooks/title_writes.rs`:
    os commits de lotes de entidades, o writeback explícito, o unmap de mapeamentos da CPU, a decodificação de stream), em
    vez de perguntar ao kernel. Aqui isso cortaria write watch e guardas onde os hooks cobrem, mas os hooks são do exe
    deles (endereços e bytes conferidos), e só valeria medindo antes quanto dos nossos refreshes esses sites cobrem.

## Revisão de 2026-12-21: todas as fontes, a pedido do usuário

Fetch de 22 remotos. Mudaram o `vodkardna` (`main` `d1d41b3c4`, v1.5.0-pre.2, e o ramo `sting/serene-bell-6ys5qu`), o
`nomesh` (`vodka-dev` `30f6f9ee9`, "Legacy" v0.8.11) e o `pengvin` (0.3.1, `2aba0df3a`). O `vodka` está igual ao de 19/12.
`avatarmanz` e `belobug` seguem em 502; `larp`, `larpcity` e `reterry` em 403; o `minixs` não existe mais.
Só o código foi lido, nada deles foi executado.

**Nada a portar para os 20 fps:**

- `vodkardna` `3a3b2f31e` traz os passes do tradutor do VODKA 0.8.1 (desvios em volta de iluminação que nenhuma lane usa,
  perfis por shader, rematerialização: 28 mil linhas). A medida deles, com tudo junto, é 53,4 contra 52,5 fps numa RX 7900
  XTX, dentro da variação entre as rodadas deles (54,2 e 52,5). É afinado para ondas de 32.
- O `nomesh` 0.8.10–0.8.11 mexe no fallback de mesh (despacho único largo, só índices com o vertex shader recalculando os
  vértices, do `oldwolf` `84b3f22a8`). O nosso já teve essa forma medida, sem ganho (`VICTORY_MESH_VS`, DECISIONS).
- O `pengvin` 0.3.1 é mods, instalador e Linux.

**A mesma ideia que a nossa, por outro caminho:** para placas só com ondas de 64 (Vega), o `nomesh` reescreveu à mão um
shader (`07c93bfb77fecebb`) em que cada metade da onda de 64 responde por uma onda de 32 do console (`7d7d73ea6`). O nosso
faz isso no tradutor, para todo programa que caiba (`VICTORY_WAVE_PAIRS`), sem shader do jogo reescrito.

**Para a fase de estabilizar e da VRAM:**

- **Debaixo d'água em placas só com ondas de 64 e sem RT**: o passe de pixel `68c114bb68fd1528` compõe com texturas que
  despachos indiretos de zero grupos deixam sem escrever, e a cena some; eles pulam o passe (`7d7d73ea6`, issue #178 do
  `vodka-legacy`). Conferir aqui quando se testar o mergulho.
- **Heaps de texturas de até 512 MiB** (`vodkardna` `c020da70c`): heaps maiores fazem o Windows tirar da VRAM um bloco
  inteiro. Conferir o tamanho dos nossos quando a VRAM voltar a ser o assunto.
- **Buffers esparsos na Vega** (`nomesh` `cca323036`): a fila de cópia trava em buffers reservados com barreiras antigas;
  eles passaram a buffers inteiros. Não vimos essa trava na RX 580.

## Revisão de 2026-12-24 (noite): todas as fontes, a pedido do usuário, e os forks novos do GitHub

Fetch de 34 remotos. Só `nomesh` (`vodka-dev` `1a65c4026`, base Vodka 0.9.2, e o ramo novo `lmb-dev` `b9cb5e12c`) e `pengvin` (0.3.2,
`d3d6687c8`, sem interesse aqui) mudaram. **Fora do ar no GitHub:** `bogdy`, `carl`, `dexnom`, `eikkapine`, `foxhound`, `jaxe`, `larp`,
`larpamd`, `larpcity`, `lobomfz`, `minixs`, `nvidia`, `razda`, `reterry`, `revrdna3`, `rx580`, `vodka`, `vktory`, `vodkardna`; `avatarmanz`
e `belobug` não respondem. O que já tínhamos deles segue no repositório local. Os novos foram lidos só pela página (nenhum clonado nem
executado), todos GPL-3.0: `gabztoo/LumeGX-RDNA1`, `capivaracode-br/LokesAMD`, `xSavunBeyHD/redline`, `JonathanMXO/vespera`,
`KitekNotFound/viking` (placas de 4 GB), `gr33nimax/beer-r3100` (CPU fraca), `huesss/Kolba`.

**Para as travas da placa (S42) e as figuras erradas de um quadro (S35, S36), o mais importante:**

- `LumeGX` `c578e6a7f` (`descriptor/host/slotgap.rs`): uma vaga de buffer escolhida por número é refeita uma vez por quadro; a que o título
  regrava depois disso ainda mostra a vista **antiga** às listas gravadas em seguida. O programa lê bytes de outro formato, tira deles um
  deslocamento para uma vista de raiz, que não tem limite, e a placa se perde. Cura deles: a vaga fica nula até ser refeita
  (`LARP_SLOT_NULL_FIRST=1`). **Aqui já fechado, e melhor, pela D-090:** a vista de buffer regravada é feita na hora, não fica nula.
- O mesmo commit (`oldcopy.rs`, `LARP_SLOT_REMAKE`): vaga que mostra a cópia anterior de uma geometria é refeita quando a lista que enche a
  nova já rodou.
- `nomesh` `1a65c4026` e `86a998db5` (`root-srv-upload-padding`, `root-cbv-bounded-tail`, `promoted-root-zero-fail-closed`): vista de raiz
  maior que o bloco de upload do título vira uma cópia completada com zeros, em vez de ler além do fim. São para Vega, só ondas de 64.
- `LumeGX` `a3a300e25` (desenho indireto conferido antes de rodar, desenho indexado sem índices pulado) e `13f9aa8ba` (a placa anota o passe
  que começou e o que acabou; ao cair, o relato diz qual era).

**Geração de quadros (o "FSR" que o usuário quer):** o `LokesAMD` tem um gerador próprio, sem DLL de fabricante (`mvfg.rs` e `mvfg.hlsl`,
compilado em cs_5_1): usa a profundidade e os vetores de movimento do título, faz de 1 a 5 quadros para cada um e pode ir para uma fila de
compute própria (`d6a832526`, lá ainda sem medida). Melhor candidato que o FSR 3: roda em qualquer placa e não pede download. O custo que
eles anotam é 4,2 ms de 37 numa RX 7600 a 4x; em 2x numa RX 580 não se sabe.

**Para a VRAM:** `LokesAMD` `38245b6e0` (heaps de 8, 16 ou 32 MB em placas de menos de 10 GB, em vez de 128: ~250 MB livres dentro deles em
vez de ~475), `redline` `07271cf45` (32 MB), `vespera` `87d3bc478` e `7f63cd1b1` (textura que a placa solta fica guardada na memória do PC;
geometria que ninguém alcança vai para lá). **Para a CPU:** `LumeGX` `e6afa0801` (a lista volta a servir assim que foi enviada).

## Revisão de 2026-12-28 (madrugada)

Só o `nomesh` anda (`vodka-continued-dev` `f8f0e72a3`, que já juntou a versão 1.1.3 de cima); `pengvin` foi a 0.3.3 e `lite` só mexeu em texto. Os 19 do
GitHub da revisão anterior seguem fora do ar: **não buscar neles** (a busca abre o pedido de login do Git e fica presa). Usar sempre
`GIT_TERMINAL_PROMPT=0 GCM_INTERACTIVE=never git fetch <remoto>` e só em `nomesh`, `pengvin`, `lite`, `oldwolf`, `amdum`, `pascal`, `hydra`, `lowtide`, `nvfj`.
O código do `nomesh` vem em `research/<nome>/*.patch.gz`: lê-se com `git show <commit>:<arquivo> | gunzip`.

- `0a7a9e590` (cópia entre texturas que dividem a memória, refeita por número de escritas e não pelo estado): a brecha existe no nosso
  `texture::alias` quando **duas** vistas leem a mesma origem, mas aqui cada origem tem uma vista só (59 de 59 na `lim3-k`). Cópias à toa: poucas
  dezenas por quadro na `rec3`, pequenas. Não portado; portar se um dia aparecerem duas vistas para uma origem.
- `d1051d390` (esperas de escrita só do recurso, numa Vega 56: 1.451 → 95 esperas globais por quadro, −5,0 % e −8,4 % do quadro). Aqui
  as esperas das malhas já vão juntas (D-039, `VICTORY_JOIN_BARRIERS`); sobram 700 a 880 por quadro dos grupos do próprio jogo. Pista para quando a placa voltar a
  ser o limite.
- Relato #340 de lá: uma RX 570 de 8 GB rodou 23 h 58 min sem trava, limitada a 20 fps, com a placa 141 MB acima do orçamento o tempo todo.

## Revisão de 2026-12-29 (noite)

Pedida pelo usuário às 21:21. **O `larpcity` voltou, em endereço novo:** `https://git.larpcity.xyz/larpcity/larp.git` (remoto `larpcityxyz`, só a `main`;
responde sem login; a página de cada commit no navegador fica atrás de um "Just a moment", o `git fetch` não). São **1.157 commits** desde a nossa
última cópia (15/12), até `e3f980b0f` (29/12). Lidos os títulos que falam de leitura de arquivos, processador, AMD, malhas, geração de quadros e trava, e o texto de
uns trinta. Os de antes do `larpcityxyz` seguem fora do ar (`avatarmanz` e `belobug` respondem 502).
`pengvin` e `lite`: nada novo desde a madrugada de 28/12. **O `nomesh` andou** (`vodka-continued-dev` `f8f0e72a3` → `64b282628`, 76 commits; a primeira busca estourou o tempo
e quase passou por "nada novo"): a busca dele leva mais de 25 s, dar tempo e pedir só as branches `vodka-continued-dev`, `vodka-dev` e `vodka-patch`.

No GitHub (lidos pela página e pelo texto do commit, nada baixado para rodar), GPL-3.0: `gabztoo/LumeGX-RDNA1` (até 29/12), `2archiver/Shiraz`
(até 29/12, placas de 4 GB), `kazin1898/Larp-Navi` (RX 5000 sem malhas, até 26/12), `capivaracode-br/LokesAMD` (até 27/12), `ka1qux/clancy-larp` (até 29/12, motor
próprio, pouco serve), `gr33nimax/beer-r3100` (até 28/12), `lewisdoesstuff/qfv` (Vulkan, NVIDIA; as ideias chegam pelos outros). `vespera`, `viking` e
`Kolba` não andaram; `redline` foi a 0.5.0 em 26/12 (tetos de VRAM para placas de 8 GB, que aqui já temos por outro caminho, e um pedido de leitura que reaproveita a memória, `6cac3312d`). `cgz12345/vodka-legacy` (malhas por compute em placas antigas) só publica texto e o programa pronto, sem o código. **Repositórios "GTA 6 PC … download for Windows" criados em 29/12 são
isca: não abrir.**

**Portado nesta noite, desligado, a medir de dia (S14, a chegada à loja):**

1. **A leitura que o jogo espera vai primeiro** (`LumeGX` `8b37ccb6a`, SonicRaT): o jogo reparte cada lote de leituras em dezesseis filas e só aceita os
   lotes na ordem em que mandou. Nós atendemos as filas em rodízio, então lotes novos terminam antes dos velhos, sem serventia. `VICTORY_DSTORAGE_OLDEST=1`. As nossas
   medidas confirmam as dezesseis filas (26 a 32 mil pedidos em cada, a 17ª é a do som). **Conta com os pedidos gravados na `dsl1-k`, 760–900 s:** esperas acima de 100 ms
   na ordem do jogo, 38 % → 30 %; a de 90 %, 494 → 308 ms. A de 99 % (1,4 s) não muda.
2. **Cada pedido acorda só as threads de que precisa** (`larpcity` `6808b818d`, do Darner): hoje cada envio acorda as doze. `VICTORY_DSTORAGE_WAKE=one`.
3. **A thread que espera o disco fica acima do normal só durante a leitura** (mesmo commit): `VICTORY_DSTORAGE_PRIORITY=read`.
4. **Quem espera a primeira sinalização da placa não espera o resto** (`larpcity` `da4210b8d`; `Shiraz` `cfdadcc2b`): `VICTORY_LAND_EACH=1`.

**A mesma conta contra o teste que estava marcado:** com 4 threads de leitura a espera na ordem do jogo passaria de 50 ms para 4,4 s (metade dos pedidos); com 6,
702 ms. A conta usa a demora de cada leitura medida com doze threads ao mesmo tempo, então exagera; mas o teste de `VICTORY_DSTORAGE_WORKERS=4` fica atrás dos quatro acima.

**A portar, na ordem:**

- **Portada (29/12, noite), desligada: `VICTORY_DSTORAGE_JOIN=1`, 31 % das leituras da chegada.** `larpcity` `6808b818d`, a terceira parte: leituras vizinhas do mesmo arquivo numa ida só ao disco. Pela conta, 12 % dos nossos pedidos iriam de carona (22 % se valer
  também para os blocos BCPack): ganho pequeno perto do item 1.
- `Shiraz` `d03d59848` (ideia do `qfv`): quando a thread do jogo que recebe o que foi lido passa de 80 ms sem processador, ganha prioridade em rajadas de 12 ms.
  É para seis núcleos ocupados, o nosso caso. Precisa achar o lugar no jogo.
- `larpcity` `6033d0add` (do `LokesAMD`): já temos a regra. `LumeGX` `e03fdb6bd`, `2f5a6ee79` e `4c45050b7`: sujeira do vidro anda com o vidro (0,2 a 0,3 ms por quadro numa RX 5700 XT), menos rastro
  em curva e em velocidade. Serve para a S57 (vista dobrada pela janela): comparar com as nossas regras nos quadros guardados.
  **Usado (29/12, noite):** a ideia de `e03fdb6bd` (profundidade por bloco de 16x16), procurando mais longe em vez de mais perto: SUSPEITAS, S57.
- `larpcity` `7f006e177`: quadro gerado em 6 passes em vez de 16. O nosso já caiu para 2,95 ms por quadro do jogo; os passes que sairiam somam menos de 0,6 ms.
- `larpcity` `107127d8c` (pular pedaços de 2 MB em que nada foi escrito), `1a9a9c41f` (a thread que solta memória em prioridade normal), `754c6831a` (lugares do som),
  `eb506adf2` (piso de prioridade para as threads do jogo): processador, opcionais lá.
- `larpcity` `63ba97cd8` e `aa0d59604` (cópias que se sobrepõem num envio só; não segurar a fila por cópia que já acabou): ~1,2 ms da placa numa RX 6650 XT.
- `larpcity` `54f3bc575` (cada saída da malha escrita num lugar só) e `de33f7df2`: compilador de placas novas; aqui a malha é por compute, conferir antes se se aplica.
- `larpcity` `4329c77b0` (proteção de escrita que sobrevive à vista que a pediu) e `LumeGX` `bbba78aab` (proteger só memória que as vistas do jogo mostram): estabilidade; ver se o nosso `watch` tem a mesma brecha.
- `larpcity` `d5cb16a4b` e `2c2f3ef37`: duas paradas do próprio jogo em sessões longas (lista de texturas cheia; carga que demora). Não é o lugar da nossa S44. Serve
  para o "indefinidamente".

- `nomesh`, `research/mesh-mixed-prep` (`a04ff0f9c`, 27/12): o preparo dos registros das malhas de até cinco chamadas numa conta só. Numa RX 570 de 4 GB (relato #350) junta 8.700 de ~11.000 contas por quadro.
  Aqui essa parte custa ~3,8 ms dos 74 da loja (S54), então o teto do ganho é uns 2 a 3 ms. **Atenção:** nesse mesmo caminho a versão deles mostrou triângulos estourados numa RX 570 de 8 GB (#348) e em RX 5000, e uma RX 5500 XT ficou
  boa ao voltar às contas uma a uma (#354). Se portar, provar imagem igual antes.
- `LumeGX` `bbba78aab`: a nossa proteção de escrita decide "é memória do jogo" pelas primeiras páginas do trecho, como a deles; em teoria também pode pegar memória do Windows. Nunca vista aqui. Correção
  pequena, boa para o "indefinidamente".

**Comparação com placa igual (relatos do `nomesh`):** RX 570 de 4 GB, 432x240 para 1280x720: 5 fps (placa 166 ms). RX 570 de 8 GB "com ajustes": 14 fps reais, com a geometria estourada. RX 580 de 8 GB aqui: 17 a 18 reais, 30 na tela.

**Lido e não serve agora:** `nomesh` `a093c23f5` (espera de sinalização que não acaba se o jogo volta o valor): a nossa responde em vez de esperar, não trava ali. `1116a9a78` (deixar 224 MB livres na placa de 8 GB): já temos folga própria. `05cbe27ca` (ler por fora do cache do Windows): medido aqui, sem ganho (`VICTORY_DSTORAGE_IO=direct`).
`4c57e10b3` (thread do jogo que gira esperando a vez): no nosso perfil da chegada, 0 de 882 amostras do código do jogo estão nesse laço. `LokesAMD` `5aa6194ab` (quadros a passos iguais
contados de quando a placa os fez): o nosso `VICTORY_STEADY` já mostra num relógio próprio. `Larp-Navi`: quase tudo é para ondas de 32 (RDNA). Ray tracing, DLSS, launcher.

## Revisão de 2026-12-30 (manhã): quatro endereços trazidos pelo usuário

O histórico das quatro está em `D:\gtavilow-data\fontes.git` (repositório à parte, para não encher o C:), remotos `suspect`, `better`, `vodkacont` e `pengvin`.
Ler com `git -C D:/gtavilow-data/fontes.git show <commit>`. Tudo GPL-3.0; nada foi baixado pronto nem executado.

| Fonte | O que é | Para nós |
|---|---|---|
| `oak.radicle.garden`, `rad:z2K8f…Y3V3b` | é o **`pengvin`** que já temos, por outro servidor; `main` igual (0.3.3, 26/12), só patches novos da comunidade | Linux e Vulkan; sem uso direto |
| `vodkacont`: codefloe.com/ClemEsBot1/vodka-continued | **o VODKA continua aqui** depois de sair do GitHub: 1.008 commits sobre a nossa cópia (v0.8.1 → 0.9.2 → 1.1.3, até 29/12). É a base que o `nomesh` segue | **a melhor das quatro**: leitura de arquivos e processador |
| `better`: github.com/larp-more-better/larp-more-better | sai do `larp-frontier`; publica o código por versão (v0.9.1, 26/12) e um caderno do que tentou e não serviu (`docs/rea-cpu-handoff.md`, `docs/merge-instructions.md`) | o caderno poupa trabalho |
| `suspect`: github.com/DKSus17/Suspect | lançador com dois motores: "Classic" (do `better` 0.8.1, só NVIDIA) e "Native" (do Darner Native) | o Native exige SM 6.6, mesh shaders e enhanced barriers: **não roda na RX 580**. Nada a portar por ora |

**Portado agora, desligado, a medir (S14):**

1. **`VICTORY_DSTORAGE_SHIELD=1`** (`vodkacont` `68313d9646`, `871134b4bb`; ideia de disc0veryHL): os dois primeiros leitores ficam na prioridade mais alta durante o pedido
   inteiro, com teto de 60 ms a cada 100 para os dois juntos, sem contar o disco. O nosso `PRIORITY=read` subia só a leitura, um degrau, e não mudou nada; na chegada o
   pedido perde tempo é na vez no processador. Lá: 16 % menos textura atrasada por quilômetro a 180 km/h, mesmo fps, ligado por padrão.
2. **`VICTORY_INFLATE=libdeflate`** (`larp-deflate`, nas três; o registro do VODKA fala em três vezes o zlib-rs): descompactar é 10,8 dos 13,4 s de processador da leitura
   na chegada. O fonte (MIT, versão 1.27) entrou em `third-party/libdeflate-1.27`, só a metade que descompacta; os 17 arquivos têm o mesmo hash do repositório oficial.

**Medido em 30/12:** o 1 não ajuda no ensaio (leitores cheios por 11,8 a 12,4 s contra 11,4 a 12,1 sem ele, e as esperas crescem); o 2 dá 17 % menos processador nos nossos pedidos
(9,01 s contra 10,87), não três vezes, e no ensaio 10,4 a 10,7 s. Também visto: o `shown_already` do VODKA (não mexer na página que já está no lugar pedido) não serve aqui, porque
só 200 de 1,3 milhão de páginas já estavam; saiu do código.

**Confirma o que já temos:** `e06be485a9` é o nosso `VICTORY_DSTORAGE_OLDEST=1` (mais antigo primeiro nas dezesseis filas): lá, 30 % menos textura atrasada no centro e 34 % na estrada.
A diferença: lá a fila das leituras avulsas passa na frente quando o jogo está perguntando por ela; aqui ela reveza com as dezesseis.

**Candidatas, por ordem:**

- `vodkacont` `apps/larp/src/subrender.rs` (7.150 linhas; do LarpCeption, da REA): o jogo grava o quadro em 5 threads; com 6 (o que eles usam em 12 threads) e as fases
  mais longas primeiro. Só serve onde o processador é o limite; mexe em endereços do jogo (a política permite deslocamentos por build). Grande: medir antes quanto do nosso quadro é isso.
- `d16acabf8f`: um `Sleep(0)` do jogo no meio de uma tarefa de gravação devolve a vez (lá 1,5 ms por quadro). `34f5be7550`: laço de `clwb` do jogo, sem uso no PC (0,27 ms).
- Uns 50 cortes pequenos no processador, de Ibn_razzi (24 a 26/12): olhar só os que tocarem uma função que apareça no nosso perfil.

**Não refazer (medido por eles, `better`):** fila de tarefas longas ordenada até o fim (trava as 8 threads), `prefetch` e atalhos em `draw.rs` (dentro do ruído), espera girando em vez de
dormir, páginas de 2 MB (exigem privilégio do Windows). E um aviso já atendido aqui: multiplicar e somar numa instrução só onde o console arredonda duas vezes dá manchas pretas na pele; o nosso tradutor separa.

## 2026-12-31: os PRs do índice que falam de defeitos que o usuário viu (rostos, bocas, pele, cabelo)

Lidos depois que a boca parada (S68) apareceu com o conserto já no índice, sem ter sido lido.

| PR | O que é | Aqui |
|---|---|---|
| Belobug 578 (e 611, que o repete), de fxceless#927 | acessos de 16 bits por vistas inteiras: a rede do rosto | **portado em 31/12** (`VICTORY_HALF_VIEWS`), visto no jogo |
| avatarmanz 55, `c7b3853ed` | contagem de registros nas vagas das tabelas ("the faces stood still") | não se aplica: o defeito é de quem lê a contagem de uma tabela do host; nós perguntamos o tamanho ao D3D12 |
| avatarmanz 454, `c36478c33` (fxceless#1026) | `v_mac_legacy_f32` e `v_mad_legacy_f32` fundidos, como o RDNA 2 os roda; lábios sem o bico | **candidato**, não portado: o `CS_ComputeStickyLips` usa 33 deles. Muda ~6.000 traduções, e na Polaris a soma-multiplicação fundida é mais cara que a separada: portar só para os programas do rosto, se os lábios fechados parecerem forçados. Nas gravações de hoje parecem naturais |
| avatarmanz 449 | pele assada com o jogo a 5 quadros na carga (`VICTORY_LOAD_FPS`) | não: é a pele que falta no Linux; aqui ela aparece |
| fxceless#1264 (dentro do Belobug 611) | texturas da pintura de um personagem enviadas antes do desenho dela | é o assunto da S46: **portado em 31/12** (`VICTORY_BAKE_SOURCES`, D-113), com uma espera nossa sem a qual não bastava aqui |
