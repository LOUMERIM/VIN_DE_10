# Pesquisas: as dúvidas de desempenho e o que elas mudam aqui

_2026-12-03._ Resumo das respostas que o usuário trouxe às seis perguntas sobre compilação de shaders, cache do
driver, ferramentas de medida, paralelismo CPU/GPU, TDR e metodologia. As fontes ficam nos links. **[sem fonte]**
marca o que a pesquisa deu como hipótese, não como fato. Cada seção termina com o que isso muda no GTAVILOW.

## 1. Compilação de pipelines em tempo de execução

As quatro estratégias se somam, em camadas; o que muda de um caso para outro é o peso de cada uma:

1. **Reduzir o espaço de estados** (primeiro, porque o ganho se multiplica nas outras). Normalizar o que não importa:
   com o teste de profundidade desligado, a função de comparação não importa; com a máscara de escrita 0, o blend não
   importa. A NVIDIA recomenda o mesmo: valores padrão idênticos nos campos sem efeito, para reaproveitar PSOs
   ([NVIDIA: PSOs](https://developer.nvidia.com/blog/advanced-api-performance-pipeline-state-objects)). No D3D12 pouco
   sai do PSO (viewport, scissor, stencil ref, blend factor, depth bounds; depth bias nos Agility recentes).
2. **Pré-compilação guiada por perfil** (o PSO cache do Unreal, o Fossilize). Nunca cobre 100 %, e uma troca de driver
   invalida os binários.
3. **Compilação assíncrona com reserva**: pular o draw (trivial, com artefatos) ou uma reserva correta (difícil no
   D3D12; no Vulkan há `VK_EXT_graphics_pipeline_library`, que o DXVK usa).
4. **Ubershaders**: a única reserva com a imagem certa no primeiro quadro, mas 1,5–3× mais lenta na GPU e sem cobrir
   blend, formatos e topologia (o Dolphin usa o modo híbrido).

Para uma camada de tradução, que não conhece o conjunto antes: cache persistente por usuário, mais reserva para o que
falta, e **tratar a cauda longa à parte** (prioridade, timeout, reserva), não a média.

**Aqui:** a cauda existe. No `warm` de 01/12 a mediana foi 255 ms, o p90 5,6 s, o p99 7,5 s, e um pipeline levou 260 s.
O cache persistente não funciona nesta RX 580 com o Agility (seção 2), então a pré-compilação não sobrevive entre
processos. O que dá para fazer sem o driver:
- **um censo de normalização** sobre o livro de pipelines (`known-pipelines.bin`, 83 560): quantos viram o mesmo PSO
  quando os campos sem efeito são zerados. É offline, sem o jogo;
- **a fila da cauda**: o pipeline que um quadro espera passa à frente, e um pipeline lento é esperado uma vez por
  rodada (nvidia `3569cc0f`, `7f8d8ad3`; FONTES, revisão de 03/12).

## 2. O cache do driver e a `ID3D12PipelineLibrary`

- A especificação lista quatro caches, e **qualquer um pode não existir**. As operações no cache do driver são só
  sugestões; não há contrato ([DirectX-Specs: Shader Cache](https://microsoft.github.io/DirectX-Specs/d3d/ShaderCache.html)).
- `ShaderCacheControl` só funciona no modo de desenvolvedor
  ([Learn](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/nf-d3d12-id3d12device9-shadercachecontrol)).
  `ID3D12ShaderCacheSession` pede o build 20348 ou mais novo; este Windows é o 19045.
- `CreatePipelineLibrary` devolve `D3D12_ERROR_DRIVER_VERSION_MISMATCH`, `D3D12_ERROR_ADAPTER_NOT_FOUND` ou
  `E_INVALIDARG`; um `Load*Pipeline` com descrição diferente da guardada falha e o pipeline é recompilado
  ([CreatePipelineLibrary](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/nf-d3d12-id3d12device1-createpipelinelibrary)).
- A AMD recomenda pipeline libraries em vez de cached blobs ([GPUOpen](https://gpuopen.com/performance/)), e há relatos
  de pastas de cache que sumiram numa RX 570 (Polaris) depois de uma versão do driver
  ([AMD Community](https://community.amd.com/t5/pc-drivers-software/missing-shader-cache-folders-since-23-3-2-rx-570/m-p/664336/highlight/true)).
- Polaris e Vega estão num ramo de manutenção do driver que ainda recebe versões, como a 26.5.2
  ([notas da AMD](https://www.amd.com/en/resources/support-articles/release-notes/RN-RAD-WIN-26-5-2-POLARIS-VEGA.html)).
- O container DXIL leva um hash; bytes diferentes a cada execução fariam qualquer cache errar **[sem fonte]**.

**Aqui (medido em 03/12, FONTES):** com o Agility 1.620.2 o driver 31.0.21923 não grava cache nenhum; sem o Agility ele
grava. `ShaderCacheControl(ENABLE)` devolve `E_INVALIDARG` para os três tipos implícitos. Na AMD a biblioteca de
pipelines depende do cache do driver (jaxe #179), o que explica o `warm --library` sem ganho. **Próximos testes, ambos
com download e por isso do usuário:** o driver 26.5.2 de Polaris/Vega e outra versão do Agility SDK. A tradução já é
estável entre processos (o cache de shaders traduzidos fica em disco), então o hash do DXIL não é o problema.

## 3. Ferramentas de medida da CPU

Cada uma responde a outra pergunta; usar em sequência:
1. **WPA (ETW) primeiro**, para localizar: amostras de CPU, trocas de contexto (quem tirou a thread e por quê), page
   faults, disco, sem recompilar ([WPA: CPU Analysis](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/cpu-analysis)).
   Num PC de 16 GB com pagefile grande, é a única que mostra page faults e I/O **[sem fonte]**.
2. **Timers no código** (os nossos `console.txt` e memwatch), para medir o trecho suspeito em toda rodada. O ponto
   cego: tempo de parede não diz se a thread rodava ou esperava um lock.
3. **PIX**, para ver CPU e GPU na mesma linha do tempo; não depende do fabricante
   ([PIX timing captures](https://learn.microsoft.com/en-gb/windows/win32/direct3dtools/pix/pix-timing-captures)).

O RGP 2.7.1, o Radeon Developer Panel 3.5.1 e o RGD exigem RDNA: **não servem na RX 580**
([RGP](https://gpuopen.com/rgp/), [RGD](https://gpuopen.com/rgd/)). Para a GPU: PIX e os timestamp queries do D3D12.

**Aqui:** o WPR (que grava o ETW) precisa de administrador, e o agente não tem (D-008). Uma gravação de 60 s feita pelo
usuário no mundo diria se os ~230 ms por quadro em que "o título não submeteu" são CPU do título, espera de lock
(o lock do espaço de endereços, o de `TEXTURES`) ou page faults.

## 4. Paralelismo CPU/GPU: reestruturar ou baratear

| A linha do tempo mostra | O que resolve | Teto |
|---|---|---|
| CPU e GPU se alternando, sem sobreposição | quadros em voo | de C + G para max(C, G) |
| sobreposição e C > G | baratear ou dividir entre threads | a parte paralelizável |
| C > G concentrado num trecho serial | baratear esse trecho | o corte |

Primeiro confirmar quem limita: tempo de quadro bem acima do GPU Busy é CPU
([PresentMon](https://raw.githubusercontent.com/GameTechDev/PresentMon/main/README.md)). Numa camada de tradução quem
define a estrutura do quadro é o jogo; o que se reestrutura é o próprio trabalho (tradução, PSOs, memória), tirando-o
do caminho crítico **[sem fonte]**.

**Aqui:** a linha "the card's clock per frame" já é o GPU Busy: a placa fica ~24 % ocupada, e dos ~330 ms por quadro
sem nada nosso na fila, ~100 ms são a thread de envio trabalhando (a placa parada atrás de nós) e o resto o título sem
submeter. É o terceiro caso: trechos seriais da thread de envio (refreshes, snapshots, cópias, a varredura). Por isso
a ordem é baratear e tirar do caminho (memwatch e varredura de texturas em threads próprias), não reestruturar.

## 5. Diagnóstico de TDR

- O DRED acha **o draw**, não a linha do shader. Custa 2–5 %. O relatório de page fault só existe em GPUs que o
  suportam; os breadcrumbs funcionam nas outras ([DRED spec](https://microsoft.github.io/DirectX-Specs/d3d/DeviceRemovedExtendedData.html)).
  O DRED 1.2 (Windows 10 20H1+) junta os marcadores PIX aos breadcrumbs
  ([DRED 1.2](https://devblogs.microsoft.com/directx/dred-v1-2-supports-pix-marker-and-event-strings-in-auto-breadcrumbs/)):
  um marcador com o hash do shader antes de cada draw diz qual pipeline estava rodando.
- Subir o `TdrDelay` separa "lento demais" de "nunca termina"
  ([TDR registry keys](https://learn.microsoft.com/en-us/windows-hardware/drivers/display/tdr-registry-keys)).
- Validar antes (camada de debug, GPU-based validation).
- **Do draw ao trecho** **[sem fonte]**: o tradutor, em modo diagnóstico, grava o progresso no próprio shader
  (`InterlockedMax` num UAV com o número do bloco ou da iteração) e se lê depois do TDR; ou bisseca pelo gerador
  (trocar metade dos pipelines por um shader trivial; limitar as iterações de todo laço; trocar operações de wave pela
  versão escalar). O spirv-reduce faz essa redução automática para SPIR-V
  ([GraphicsFuzz](https://www.github.com/google/graphicsfuzz/blob/master/docs/finding-a-vulkan-driver-bug-using-spirv-fuzz.md)).
- Reproduzir fora do jogo, com as submissões capturadas
  ([Mesa](https://docs.mesa3d.org/graphics-debugging/debugging-misrenderings-crashes.html)).

**Aqui:** o passe `c3878e7eee5ae6e5` trava em metade das rodadas com `TdrDelay=10` (D-027), então nunca termina, não é
só lento. Caminho: (1) um limite de iterações em todo laço do tradutor, atrás de um switch, e ver se o travamento vira
imagem errada; (2) o `InterlockedMax` de progresso no compute dele; (3) o `victory replay` com uma captura, para
repetir em segundos (o gravador derrubou a rodada `record-k` de 01/12 na inicialização, logo depois de ligar).

## 6. Metodologia de medição

- **A unidade é a rodada, não o quadro**: cada rodada vira um número, e a estatística se faz entre rodadas
  ([Kalibera e Jones](https://kar.kent.ac.uk/id/document/3127886)).
- **Quantas rodadas por variante:** n ≈ 2 (z₁₋α/₂ + z₁₋β)² σ² / Δ² ≈ 15,7 σ²/Δ² (α = 0,05, poder de 80 %): σ/Δ = 0,5 dá
  ~4; 1 dá ~16; 2 dá ~63 ([UCLA](https://stats.oarc.ucla.edu/r/dae/power-analysis-for-two-group-independent-sample-t-test/)).
- **Testes:** Mann-Whitney e intervalos da mediana, ou bootstrap da razão das medianas; com 3 contra 3 o teste exato
  nunca chega a p < 0,05 ([benchstat](https://go.googlesource.com/perf/+/HEAD/benchmath/anone.go)). Relatar intervalos,
  não a melhor rodada ([Georges et al.](https://dri.es/files/oopsla07-georges.pdf)).
- **Intercalar as variantes** (A B B A…) e fixar o n antes **[sem fonte]**.
- Detalhes irrelevantes (ambiente, ordem de link) mudam o resultado
  ([Mytkowicz et al.](https://huang.isis.vanderbilt.edu/cs8395/readings/producing-wrong-data.pdf)).

**Aqui:** o desvio entre rodadas iguais nos lotes vai de 763 a 1 180 quadros nos primeiros 8 min (σ ≈ 150–200).
- Um efeito como o do memwatch (1 021–1 107 contra 438–443, Δ ≈ 620) sai com 2 rodadas por lado.
- Um efeito de 10 % (Δ ≈ 100) pede ~40 por lado: inviável a 12 min cada, então antes é preciso baixar σ (mesmo
  trajeto, a medida só no trecho do mundo).
- Os lotes passam a ser intercalados (A B C C B A, como `tex-*-k` de 03/12).
