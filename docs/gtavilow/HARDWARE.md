# Hardware do projeto (alvo do perfil low)

Medido em 2026-11-27 (WMI/CIM). A saída do `victory doctor` entra aqui quando ele existir.

| Peça | Valor |
|---|---|
| Placa-mãe | Gigabyte A520M K V2 |
| CPU | AMD Ryzen 5 4500: Zen 2, 6 núcleos/12 threads, base 3,6 GHz, AVX2, 8 MB de L3 |
| GPU | AMD Radeon RX 580 2048SP (device 0x6fdf), **8 GB** (8135 MiB dedicados; orçamento do SO 7367 MiB), Polaris (GCN4); driver 31.0.21923.1000. O WMI dizia 4 GB porque o `AdapterRAM` trunca em 32 bits |
| RAM | 16 GB DDR4-3200 (2×8 GB, VAM4UX32C188G) |
| SO | Windows 10 Pro 22H2, build 19045 |
| Pagefile | `C:\pagefile.sys`, inicial 32768 MB e máximo 65536 MB (manual) |
| Limite de commit | 47,9 GB (RAM + pagefile alocado) |
| Disco C: | NVMe "XrayDisk 512GB SSD": 476 GB, **52,9 GB livres** (com o jogo dentro) |
| Disco D: | Samsung M3 Portable, HD USB de 1 TB: 786 GB livres. Só para dados frios |
| Disco E: | 32 GB, 25,8 GB livres |
| Jogo | 208,6 GB (Xbox build 1.0.2.1) |

## O que se sabe da RX 580 no D3D12 (upstream)
- Belobug #304: SM 6.7, **MeshShaderTier 0**, ondas de 64 lanes, resource binding tier 3.
  1.064 testes passaram (RX 580 8 GB, 32 GB de RAM). O jogo nunca foi rodado.
- Sem RT em hardware. O RT do título é por compute (docs/fork-ray-tracing.md); fica desligado no low.
- O FSR 4.1.2 de PC exige RDNA4, então fica fora do low. O upscaler do próprio título é traduzido.

## `victory doctor` com Agility 1.620.2 (2026-11-28)
SM 6.7 · ondas 64–64 · mesh tier 0 · 16-bit não · **barycentrics não** · **GPU upload heap (Resizable BAR) não** ·
orçamento: 7367 MiB na placa, 7463 MiB de RAM compartilhada (metade da RAM, limite do Windows).

## `victory doctor` (2026-11-27, runtime D3D12 do sistema, sem Agility)

```
adapter            : AMD Radeon RX 580 2048SP (vendor 0x1002, device 0x6fdf)
card memory        : 8135 MiB dedicated, 8125 MiB shared
card budget (OS)   : local 7367 MiB (0 used), PC memory 7463 MiB (0 used)
shader model       : 6.5
binding tier       : 3
wave lanes         : 64-64
mesh shader tier   : 0
raytracing tier    : 0
sampler feedback   : 0
16-bit shader ops  : no
int64 shader ops   : yes
int64 atomics      : typed no, group shared no, heap no
RAM                : 16251 MiB (10704 free)
commit limit       : 49019 MiB (41008 free)

[ FAIL ] shader model 6.5: 6.6 is needed (on Windows 10 the Agility SDK beside victory.exe gives it)
[ WARN ] no mesh shaders: the mesh-to-compute fallback is needed (GTAVILOW phase 3)
[ WARN ] 64-lane waves only: programs written for 32 lanes run on the 64-lane path
[  ok  ] commit limit 47 GB
[ WARN ] 16 GB of RAM: the low profile's memory settings are needed
[  ok  ] C:\ has 48 GB free

profile            : low
```

Leitura: o SM 6.5 do runtime do Windows 10 não basta; o Agility SDK 1.620.2 (`D3D12Core.dll`, assinado
pela Microsoft) está em `%LOCALAPPDATA%\gtavilow\agility\1.620.2` para o loader do avatarmanz#459.
Sem 16 bits nativos e sem atomics Int64: o tradutor precisa emitir as formas de 32 bits (Fase 3).
O Belobug #304 viu SM 6.7 numa RX 580 com Windows 11; aqui é o runtime do Windows 10 que limita.
