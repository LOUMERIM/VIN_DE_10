# Decisões

Formato: ID, data, decisão, motivo e alternativa descartada.

**D-001 (2026-11-27). Base = avatarmanz/VIctory-7900XTX `main` (`014d52de`).**
Contém o Belobug `rx9070xt` (`cd8dfc06`); `git merge-base --is-ancestor` retornou 0. Diferença
entre os dois: +3 arquivos de RT (`port_rt.rs`, `host/rtbench.rs`, `host/rtstamps.rs`) e 15 arquivos
alterados. A unificação real acontece nos PRs da comunidade (Fase 1). Descartada: base no Belobug,
porque é um subconjunto.

**D-002 (2026-11-27). Metas do low em escada:** boot → mundo estável sem erro visual → 20 fps →
30 fps. 60 fps reais é meta de longo prazo, medida em toda fase, mas não bloqueia. Motivo: o
melhor PC medido (7900 XTX, i9-12900K, 64 GB) faz 22–25 fps, e o título é feito para 30 fps.

**D-003 (2026-11-27). Hardware fixo.** Sem upgrade. Todo fallback (mesh→compute, 4 GB de VRAM,
16 GB de RAM) é trabalho obrigatório.

**D-004 (2026-11-27). Repo em `%USERPROFILE%\Documents\GTAVILOW` (NVMe) + GitHub privado.**
Capturas, logs longos e CSVs do memwatch ficam em `D:\gtavilow-data\`. Descartado: build no HD USB (lento).

**D-005 (2026-11-27). O Claude não executa o executável do título.** O título roda nativo,
dentro do processo, e o exe disponível veio de uma fonte não confiável. O usuário roda o jogo
(com conta padrão, sem admin, e a saída de rede do `victory.exe` bloqueada no firewall).
O Claude trabalha com build, testes, logs e `victory replay`.

**D-006 (2026-11-27). Medições em Markdown (`MEASUREMENTS.md`), não CSV.** A allowlist de
`xtask/src/policy.rs` não tem `.csv`, e afrouxar a guarda de assets não vale a pena. CSVs brutos
ficam fora do repo.

**D-008 (2026-11-27). Toolchain sem administrador.** O VS Build Tools pede UAC, e o aviso
expirou sem ninguém para aceitar (código 1602). Os mesmos componentes da Microsoft (MSVC 14.44.35207,
Windows SDK 10.0.26100) foram extraídos por usuário em `%LOCALAPPDATA%\gtavilow\msvc`, a partir do
manifesto oficial do VS 2022, com SHA-256 conferido (1,5 GB). Para usar: `. "$env:LOCALAPPDATA\gtavilow\msvc-env.ps1"`
antes do cargo. Se o usuário instalar o Build Tools depois, o cargo passa a achá-lo sozinho e a pasta
pode ser apagada.

**D-009 (2026-11-27). A RX 580 do projeto tem 8 GB, não 4.** O D3D12 reporta 8135 MiB dedicados e um
orçamento de 7367 MiB. O WMI trunca o `AdapterRAM` em 4 GB. O alvo de VRAM do low passa a ser
"8 GB com orçamento de ~7,3 GB": a VRAM deixa de ser o gargalo principal, que agora são o RAM/commit
e o CPU.

**D-010 (2026-11-27). Win10 + sem mesh pelo avatarmanz#459.** É o caminho mais completo: Agility via
`ID3D12SDKConfiguration1` em tempo de execução, mesh→compute e sampler spaces por estágio. Foi testado
no mesmo Windows 10 19045 com uma RX 5700. Descartados #165/#426/#360 (exportar `D3D12SDKVersion` do
exe ou baixar o SDK pelo xtask). Agility 1.620.2 do nuget.org (hash SHA-512 do NuGet e Authenticode
da Microsoft conferidos), fora do repo.

**D-011 (2026-11-27). `docs/gtavilow/` fica fora do teste `documented_switches_are_read`.** As notas
de planejamento citam switches de PRs ainda não importados e switches a escrever. O teste continua
valendo para o resto da documentação.

**D-013 (2026-11-28). Tudo o que o usuário precisa usar fica dentro do repositório, em `.local\` (ignorado pelo git).**
As ferramentas do Claude rodam numa sandbox: o que ele grava fora das pastas da sessão (como
`%LOCALAPPDATA%\gtavilow`) não aparece para o usuário. A primeira rodada do jogo saiu sem o Agility
(SM 6.5) e crashou depois de 186 frames. Agora: Agility em `.local\agility\<versão>\` (o `play.ps1`
procura lá primeiro), cópia do `msvc-env.ps1` em `.local\`, e cada rodada grava `console.txt` ao lado
do `memwatch.csv` (a pasta de rodadas fica em `D:\`, gravada pelo processo do usuário e legível pelo Claude).

**D-084 (2026-12-23). Os buffers das cópias são guardados, e as vistas do heap olhadas de novo a cada 64 quadros**
(`VICTORY_KEEP_COPY_BUFFERS=1`, `crates/victory-gpu/src/host/lent.rs`; `VICTORY_HEAP_ROUND=64`). A 20 fps o limite deixou de ser a
placa: com o mundo a 422x237 o quadro leva o mesmo (`tiny-k`), e metade da corrente do quadro passa pelas seis threads que
traduzem as listas. Elas paravam 26–31 ms por quadro, somadas, fazendo ~5 buffers pequenos para cópias de texturas, cada um 4–7 ms
dentro do sistema: guardados, a mediana cai 1,58 ms (±0,21) e a média 0,79 (±0,18). O buffer só volta a ser usado quando nada
mais o segura. A segunda chave: 99,7 % ou mais dos olhares sem escrita acham o mesmo (`born74-k`); os lugares que não mostram nada
continuam a ser olhados a cada 16. −0,99 ms (±0,21). Descartados no mesmo dia: a passada do heap guardada nas próprias threads
(`VICTORY_HEAP_PASS_WIDE`, +0,01), a lista que a traz acima da prioridade normal (`VICTORY_HEAP_LIST_ABOVE`, +0,04) e as ajudantes das
vistas também (`VICTORY_HELPERS_ABOVE=2`, +0,43). Ficam no código, desligados.

**D-085 (2026-12-23). As vistas de buffer que começam fora de 16 bytes deixam de ser nulas** (`VICTORY_MOVED_BEHIND`, ligada;
`=0`: como antes). O D3D12 não faz vista crua que comece entre dois múltiplos de 16; o fork a faz no múltiplo anterior e anda com o
endereço dentro do descritor (`move_raw`). Isso não acontecia aqui em nenhuma das ~530–760 por quadro, por duas causas: as vistas
das listas são feitas num heap da própria thread que a checagem não reconhecia (em qualquer placa AMD), e na Polaris o slot de um
heap que só a CPU vê guarda um ponteiro para o descritor. Os shaders liam zeros nelas. Agora 0,0 nulas por quadro (`ab82-k`), sem
custo que se meça (+0,20 ms, ±0,33, em `ab79-k`, onde só valia para as outras vistas). É correção de imagem, não fps.
Tentadas na mesma madrugada e retiradas: descritores guardados de uma lista para outra, 256 blocos por pergunta ao Windows,
`mi_malloc` sem alinhamento, páginas do heap do título sem guarda (**+4,4 ms**) e registros pedidos antes da vez.

**D-105 (2026-12-28). A meta passa a ser 20 quadros reais estáveis e 30 na tela pela geração de quadros, com folga.** Pedido do usuário: "Esquece os 30
reais agora, vamos manter os 20 estáveis pra fechar os 30 com FG com folga (extremamente estável)". Consequências: não se abre frente nova só para subir a
média; o trabalho vai para os quadros reais de mais de 200 ms (o ritmo gera até 6 imagens entre dois quadros reais, `mvfg::MOST`; acima disso a tela para), as pausas, as quedas do título (S44) e a
imagem dos quadros gerados. A geração só entra no perfil low depois de passadas longas sem defeito.

**D-106 (2026-12-29). `VICTORY_LATE_MARKS=1` no perfil low.** O que o título grava por fora da guarda (cópias e escritas dele) é anotado do aviso adiantado
até o pouso, e os bytes atrasados da placa não passam mais por cima. Sem ela, 21 defeitos em 515 s parado na cela (cabelo da Lúcia, polígonos do tamanho da
sala por um quadro); com ela, nenhum em 1.030 s (`mark1-k`, `mark2-k`, `mark3-k`). Quadros iguais na cela (17,9 e 18,0). Descartado: tirar o aviso adiantado
(`tell0-k`), que também acaba com o defeito mas custa 2 a 3,4 quadros na cela e 0,2 a 0,9 na loja. A proteção tinha saído em 24/12 porque o defeito olhado
naquele dia tinha outra causa: ver a lição de 28/12.

**D-107 (2026-12-29). `VICTORY_UNDER_BESIDE` tirada do código.** Juntar as cópias pequenas em paralelo custa +0,73 ms (±0,59) na loja: quase todo o trabalho está numa
cópia só. E ali quem segura o quadro é a placa (S54), não a thread que envia.

**D-108 (2026-12-30). As trocas na leitura e no mapeamento para a chegada à loja ficam desligadas.** Medidas em passadas pareadas de dia, regra escrita antes:
`VICTORY_DSTORAGE_JOIN` com `OLDEST` e `LAND_EACH` (`ord1-k` a `ord3-k`), `VICTORY_MAP_GROUP=16` (`pag1-k` a `pag4-k`): os segundos abaixo de 10 fps não mudam (18 a 28 nos dois
lados). `VICTORY_DSTORAGE_SHIELD=1` não ajuda no ensaio. `VICTORY_MAP_SAME` saiu do código. `VICTORY_INFLATE=libdeflate` gasta 17 % menos processador na descompactação e dá
os mesmos bytes; fica desligada até ter passadas no jogo. Os medidores `VICTORY_MAP_PHASES` e `VICTORY_DSTORAGE_PHASES` ficam, desligados.

**D-110 (2026-12-30). `VICTORY_DSTORAGE_PLAY=4` fica desligado.** Baixa os segundos lentos da chegada (7,1 contra 8,9 % em `rdc1-k` a `rdc4-k`), mas
espalha pausas de 0,6 s pela partida: vãos sem quadro gerado fora da chegada 3 a 14 por passada contra 0 a 3 com os 12 leitores (11 passadas). O alvo é
30 na tela sem parar (D-105).

**D-111 (2026-12-30). Os quadros gerados respeitam as faixas pretas do jogo e só deixam sombra parada perto de algo parado.** Faixas: as linhas abertas de cada quadro
saem das marcas que o próprio jogo põe na profundidade (`VICTORY_MVFG_OFF=nobars` desliga). Sombra (S62): só vale numa área igual nos dois quadros, pelo movimento
do quadro novo, a até 130 pontos de algo que fica parado na tela; a busca é um passe por blocos (+0,05 ms por quadro do jogo). `noshade` desliga a regra inteira.
O que uma coisa que vira esconde de si mesma no quadro novo vem do quadro anterior (S63, +0,13 ms; `nowide` desliga).

**D-109 (2026-12-30). Fonte de terceiros em C entra só em `third-party/`, uma pasta por projeto, com a licença ao lado** (`docs/asset-policy.md`, lista em `xtask/src/policy.rs`).
A regra dos arquivos do jogo não muda: fora dessa pasta nada foi aberto.

**D-104 (2026-12-28; provável, 4 sumiços contra 0 em duas passadas de cada). Uma vaga que esperava só sai da conta depois de copiada** (`Later::show`, já na
`7888251d3`). Antes saía antes da cópia: outra thread via a conta em zero, escrevia a vaga na hora, e a cópia atrasada punha por cima o que ela mostrava
antes. É a causa provável da sala que some por um quadro (S38). Teste: `a_slot_written_while_others_are_shown_stays_as_written`. Volta a ser aberta se uma
passada da versão nova mostrar a sala sumindo. `VICTORY_KEEP_ALIKE` fica desligada: nenhum defeito foi ligado ao que ela muda.

**D-103 (2026-12-28; mecanismo medido, nenhum defeito visível ligado a ele). Uma página do jogo que some por um instante é lida de novo, em vez de
virar zeros** (`VICTORY_READ_AGAIN`, ligada; `0`: zeros, como antes). Para mudar uma página, o `xmem` tira a vista inteira do mapa e a repõe; quem
copiava naquele instante recebia zeros (69 cópias em 25 min na `al4-k`). Agora `host/away.rs` espera a mudança terminar (até 30 ms), mas só se a página
existia antes dela (`watch::went`): página nova ou buraco de verdade não espera. Com ele: 0 a 2 linhas por passada. Descartado: esperar por
qualquer página ausente (até 70 ms por quadro na carga).

**D-102 (2026-12-28; provada no jogo). A vaga feita de uma vista nula do jogo é olhada de novo no envio** (`VICTORY_SLOTS_NULL`, ligada; `0`: fica
nula, só conta). O jogo põe vistas nulas nas vagas de uma tabela e as troca pelo que valem depois, de outra thread; nós traduzimos a lista no meio. Em
~5% dos quadros havia vagas assim, quase todas do bloco de 2.044 bytes da vista (câmera e sol): **era a causa do sol vermelho por um quadro**. A revisão
no envio já existia (`VICTORY_SLOTS_AT_SUBMIT`), mas só para constantes e vagas sem registro. Textura que chega assim também é feita, se for das que a placa
desenha e a lista não a usa de outro jeito. `al4-k`: 5 vezes vazia em 25 min; `al6-k`, com o conserto: 0 em 25 min.

**D-101 (2026-12-28; causa provada no quadro gravado, conserto ainda por provar no jogo). O cálculo do cabelo lê o estado de uma cópia tirada no
começo da etapa** (`VICTORY_EARLIER`, ligado por padrão; `=0`: como antes; `crates/victory-shader/src/emit/lower/earlier.rs`, `crates/victory-gpu/src/earlier.rs`).
O jogo guarda o cabelo de todos num buffer só, muda os trechos de lugar a cada quadro e roda o cálculo uma vez por personagem sem barreira
entre as vezes: um grava em cima do trecho do quadro anterior que outro ainda vai ler (S51). Só os dois programas que leem o trecho anterior
mudam (de 1.099 do quadro gravado). Custo: 8 MB na placa e uma cópia deles por quadro. Descartado: uma barreira entre as 48 vezes (a leitura do
trecho velho continuaria errada, porque quem gravou antes já passou por cima, e a placa ficaria ociosa 48 vezes).
**Adendo (28/12, 18:55):** no jogo não muda nada (7 estouros com, 7 sem). Fica ligado por ora, porque a corrida existe; a causa do que se vê é outra (S51).

**D-100 (2026-12-28). O perfil low usa blocos de textura** (`VICTORY_TEXTURE_POOL=1`, `VICTORY_POOL_SMALL=1`) **e o lado de CPU dos buffers em
memória comum** (`VICTORY_BUFFER_PLAIN=1`). Troca a parte da D-019 que deixava as texturas fora dos blocos. Motivos: é o ajuste em que a trava da placa foi
provada resolvida (120 min em três rodadas); sem os blocos a prova ainda não existe e só pode ser feita com alguém para reiniciar o PC. Na chegada
ao escritório, 14,2 fps reais em vez de 5,7 (`pool2-k`), e 5,1 GB de memória dividida com a placa em vez de 7,1 (`pool3-k`). Custo: ~780 MB a mais na placa, que a geração
de quadros vai disputar depois. Descartado: esperar a prova do ajuste antigo para só então trocar a versão que o usuário joga.

**D-099 (2026-12-28; causa provada, conserto ainda em contagem). O que a própria placa comprime começa zerado, mesmo que a textura já tenha
sido enviada** (`VICTORY_CARD_COMPRESSED`, ligada por padrão; `=0`: como antes). O jogo pinta tatuagem, estampa e emblema num canto de uma
textura, comprime na placa e copia para a textura do personagem; o processador nunca escreve aquela memória, onde ficam os bytes da dona
anterior. Já zerávamos o resto na primeira cópia, mas não quando a passada das texturas por índice tinha enviado a textura antes, o que
depende do instante: daí o antebraço do guarda colorido em 3 rodadas de 6 (S46). Um envio atrasado de outra lista também deixa de passar por
cima. Na `cold1-k`, 32 das 64 texturas registradas tinham sido enviadas antes, todas com bytes velhos. Junto: a conferência das texturas de
origem antes da pintura conhece os 8 programas (eram 4; o jogo usa 2 dos que faltavam). Descartado: zerar sempre, em qualquer cópia (textura
que o processador escreveu e a placa só completa perderia o conteúdo).

**D-098 (2026-12-28; provada com o cache vazio). Os passes de tela não esperam a vez dos programas demorados, e são os primeiros a ficar prontos
na carga** (`crates/victory-gpu/src/pipeline/make.rs`). Com `VICTORY_PIPELINE_LOW_MEMORY=1` (perfil low) só 2 programas demorados são feitos por
vez, e a regra valia também para os 2 trabalhadores que existem só para esses passes. Na primeira rodada depois de uma versão nova, a tabela de
luz que o jogo desenha uma vez só (`PS_IntegrateEnvBRDF`) esperou os 10 s e foi descartada: cena preta até o fim (S49, `fac1-k`). Atingiria
todo mundo que trocasse de versão. Os cálculos que terminam a pintura do personagem (`CS_CompressBC*`, `CS_Decoration*`) entram na mesma fila,
porque também rodam uma vez só. Custo: até 2 programas demorados a mais ao mesmo tempo. Provado na `cold1-k`.

**D-097 (2026-12-28; provada no jogo). O reaproveitamento do registrador da primeira metade da interpolação não conta como leitura dela**
(`crates/victory-shader/src/io.rs`, `Partial`; versão 7 do tradutor). Sem baricêntricas, uma entrada lida pela metade precisa virar constante no
triângulo; o tradutor via uma leitura onde havia só o registrador usado de novo, e 105 dos 1.099 programas do quadro gravado saíam em facetas
(S47). A regra só diz "não é leitura" quando a máscara da leitura cabe na da escrita; o que não se sabe conta como leitura. Provado na `fac2-k`:
a cortina da cela está lisa. Custo: a primeira rodada refaz o cache da placa.

**D-096 (2026-12-27; provada em 28/12 com os blocos de textura ligados). Cada vaga do jogo que as listas de um envio leem no lugar é acertada antes de o envio ir para a placa**
(`VICTORY_SLOTS_DUE`, ligada por padrão; `=0`: como antes; depende de `VICTORY_SLOTS_AT_SUBMIT`). Com o aviso adiantado (D-072) a vaga
regravada espera o pouso do quadro avisado, mas só o que o jogo envia **depois** do aviso espera junto: um envio de antes dele podia rodar com
a vaga ainda mostrando o buffer anterior. Também acerta a vaga que mudou de buffer entre a gravação e o envio. Texturas e vistas em que shaders
escrevem que mudaram ficam como estão, só contadas. Medido na `due1-k` (next185, 40 min, 37.490 quadros): 45.369 vagas do primeiro tipo e
5.609 do segundo, e o medidor (`VICTORY_LOOK_AT`) não achou mais leitura errada; antes (`lok1-k`) achou 7 em 16.392 quadros. Mais 80 min
sem medidor nenhum (`lim2-k`, `lim3-k`, next186, 28/12): 0 travas, com as duas proteções ligadas. Falta: o ajuste do `play.ps1` (sem os blocos
de textura).

**D-095 (2026-12-27; provada em 28/12 com os blocos de textura ligados). Laço dentro de laço tem um orçamento de voltas por linha de execução** (`VICTORY_NEST_LIMIT`, ligada por
padrão; `=0`: como antes): 16.384 em cálculo, 4.096 no pixel, 8.192 em vértice e malha (os dois últimos eram 1.024 e 2.048 até a next185).
O limite por laço (`LOOP_LIMIT`) não segura laços aninhados, porque o de dentro recomeça a cada volta do de fora. O programa em que a placa
parava na S42 (pirâmide de profundidade do corte pela CPU) tira os limites dos laços de dois buffers pequenos; lendo zeros, não acabava
nunca. É a rede de segurança: a causa da leitura errada é tratada na D-096. 317 dos 1.099 programas do quadro gravado mudam com ela. Provado em 28/12: a
imagem do quadro gravado é a mesma com e sem ela (diferença igual à de duas voltas da mesma versão, ~81 dB), e 120 min de jogo sem travar com ela e a D-096.

**D-094 (2026-12-26). O que o jogo grava nos heaps de descritores depois do aviso adiantado só aparece quando a placa acaba o quadro
avisado** (`VICTORY_SLOTS_LATER`, ligada por padrão e no `play.ps1`; nunca em 0 com `VICTORY_TELL_AHEAD=1`). Avisado um quadro antes, o jogo
dá as vagas de novo, e os shaders que ainda rodam acham o descritor de um buffer onde havia o de uma textura (~3.300 vagas por quadro). É a causa
principal da trava da placa (S42) desde 24/12. Com o provocador: 11 travas em 11 passagens sem ela, 1 em 9 com ela (`pro4-k`, next177), 0 em 12
sem o aviso; na next178, 40 min limpos (`lpr1-k`). Com ela o aviso ainda ganha 1,63 ms por quadro na mediana (±0,21) e 3,47 ms na média
(±0,26) (`abt1-k`), menos que os 7 a 10 ms medidos em 23/12 noutra cena. O que ainda passava está na SUSPEITAS, 26/12, a partir das 19:37.
**Correção de 27/12 18:37:** "causa principal" vale para a trava provocada. Em jogo normal, com ela ligada, a placa ainda travou 2 vezes em ~107 min
(`pcb1-k`, `pca2-k`, next179), sempre no envio de 10 listas do começo do quadro, onde também parou a `cs8-k`, sem aviso adiantado: outra causa, aberta.

**D-093 (2026-12-24). `VICTORY_MESH_BY_ELEMENT` fica ligada** (os programas de malha rodados como cálculo escrevem os cantos um elemento
depois do outro; `=0`: como antes). A imagem é a mesma (`by2-k` contra `by3-k`) e o tempo de malha na placa caiu de 22,57 para 19,23 ms, mas
o fps na cela e no corredor não mudou. Um par na loja deu 0,9 a 2,9 ms a menos; falta repetir com a placa boa.

**D-092 (2026-12-24). O que devolvemos à memória do jogo por um endereço não sobe por cima do que os shaders escreveram depois em
outro endereço da mesma página** (S38, loja; `VICTORY_REUSED_PAGES`, ligada por padrão; `=0`: como antes). O jogo reaproveita memória
dentro do quadro: a mesma página física aparece em vários endereços. O resultado de um shader devolvido num deles contava como escrita
nova em todos, e a cópia dos cantos dos personagens recebia uma lista de blocos da tela por cima do que a placa tinha acabado de
calcular: a pessoa se esticava pela tela por um quadro. Agora cada palavra devolvida fica anotada com o número do envio, e a busca da
outra cópia deixa de fora as que são mais velhas do que a última escrita dos shaders nela. Vale só com `COPY_RECORDS=1`. Prova:
`skn5-k` contra `skn4-k` (SUSPEITAS, 24/12 09:27). Descartado: decidir na devolução (ela pode cair no meio de um envio, e a busca
adiantada anda em outra thread) e deixar de marcar as outras vistas (a CPU do jogo e envios posteriores precisam delas).
Limite aceito: se o jogo gravar direto, sem `memcpy`, exatamente o valor que já estava lá, essa palavra fica de fora.

**D-091 (2026-12-24). `VICTORY_SLOTS_AT_SUBMIT` fica ligada, e `VICTORY_COPY_RECORDS=1` entra no `play.ps1`.** Medidas por A/B andando
pela história (`ab151-k`, 262 fases, quadro mediano de 65,1 ms): +0,52 e +0,71 ms (±0,27). A primeira quase nunca acha o que refazer, mas
sem ela um desenho mostra as constantes de outro objeto quando o jogo as troca entre a gravação e o envio (há teste). A segunda é parte do
conserto dos personagens que estouravam (D-092). Os cinco consertos de imagem de 23 e 24/12 custam juntos perto de 1,7 ms.

**D-090 (2026-12-24). Uma vista de buffer regravada num slot que listas ainda vão ler é feita na hora** (S38, cela;
`VICTORY_READ_AT_ONCE` e `VICTORY_SAME_VIEW`, ligadas por padrão; `=0`: como antes). O jogo regrava o mesmo descritor numa tabela
dividida por todos os desenhos, e o slot ficava nulo até o próximo desenho: listas já gravadas liam zeros e parte da cena sumia por um
quadro. Prova: 0 quadros ruins em 1.322 (`rao1-k`, `sv2-k`) contra 19 em 624 (`viw2-k`).

**D-089 (2026-12-23). Um objeto cujos grupos não cabem na fatia dele desenha os que cabem, e a fatia maior é lembrada de uma rodada
para a outra** (S39; `VICTORY_MESH_BIG_KEPT`, ligada por padrão; `=0`: esquece). Sem mesh shader na placa, cada programa de malha roda
como compute e escreve os triângulos numa fatia de memória. Só a placa sabe quantos grupos ele terá: quando passavam da fatia, ele não
desenhava **nada** até a CPU ler a conta de volta e dobrar a fatia, uns quadros depois. Agora os grupos que cabem são desenhados, e os
programas que precisam de fatia maior ficam escritos ao lado dos pipelines compilados (`mesh-rooms.txt`). Prova: `grp1-k`, primeira rodada
com isso, 13 avisos de 9 programas; `grp2-k`, a segunda, nenhum, com os 9 já conhecidos no começo. Descartado: fatias grandes para todos,
que gastariam até 256 MB da placa por grupo de desenhos.

**D-088 (2026-12-23). Na memória que o título dá de novo a cada quadro, o bloco de 64 KiB em que ele gravou depois do aviso é
dele, inteiro** (`VICTORY_LATE_BLOCK=1`, no perfil low). Avisado um quadro antes (D-072), ele reaproveita blocos em que os bytes da
placa ainda não chegaram. Onde grava o mesmo valor que já estava lá (os zeros e uns de uma matriz), nada mostra que gravou, e os
bytes atrasados entravam por cima: o mundo visto pela janela da cela virava polígonos de cores de lixo por um quadro. Agora, se a
guarda do bloco diz que ele gravou ali, nada da placa entra nele e a placa recebe de novo os bytes do título. Piscadas na cela:
0,5 % dos quadros (4 em 875, um só de polígono de lixo) contra 1,6 a 4,9 % em sete rodadas sem ela. Vale só para cópias acima de
16 MB, e só com `WC_NO_BACK=1`: com `=0` o que a placa escreveu no bloco se perde e o cabelo explode (`wcb1-k`). Em dez rodadas,
5 quadros com polígono de lixo em ~8.000. Desligar o aviso também tira o defeito, mas custa 7–10 ms por quadro. Sem custo que se meça: mediana −0,01 ms (±0,23), 266
fases andando (`abflb-k`, 40 min sem queda). Repetida (`fllb2-k`): 1 piscada em 431 quadros, do rosto.

**D-087 (2026-12-23). A textura antiga fica na tela até a nova chegar, também com a placa cheia** (`VICTORY_KEEP_FULL`, ligada por
padrão; `=0`: como antes). O título muda uma textura de lugar gravando a nova no mesmo slot. A antiga só continuava à mostra se
houvesse folga na placa (condição do `81ebb7bdc`, do beloooo), e na história quase nunca há (6,2–6,4 GB em uso): de 57.043 slots
trocados em 11 min, 4.299 seguiram com ela; os outros ficavam pretos até o upload. Uma textura nova que não acha lugar também não
apaga mais a que estava no slot. Custo: mediana +0,17 ms (±0,23), dentro do ruído (`abflb-k`). O rosto da Lúcia na lanchonete, preto na maioria dos quadros, aparece inteiro (`story86-k`).

**D-086 (2026-12-23). Das tabelas feitas para um desenho, só os slots que o shader lê** (`VICTORY_NAMED_SLOTS=1`, no perfil low).
Uma tabela com constantes é refeita para cada desenho, e todos os slots dela eram feitos, porque um shader pode calcular a posição.
Agora uma thread segue o código original de cada shader uma vez, quando um desenho o usa pela primeira vez (`table_reads`, em
`crates/victory-shader/src/resource.rs`; nada muda no cache de shaders), e diz quais posições ele lê; a tabela lida em posição
calculada continua inteira (1.093 de 3.559), e nenhum dos 1.871 shaders da cela deixou de ser seguido. Quando outro shader usa a
mesma tabela, os slots que faltam são feitos então. Mediana −0,44 ms por quadro (±0,16), média −0,31 (±0,17), 102 fases
(`ab84-k`); a mesma rodada dá a D-085 em −0,18 (±0,16): sem custo.

**D-083 (2026-12-22). A thread de envio: ajudantes acima da prioridade normal, uma passada em vez de três, e só as texturas
escritas conferidas de novo** (`VICTORY_HELPERS_ABOVE=1`, `VICTORY_PLAN_UNION=1`, `VICTORY_TEXTURES_KEPT=1` no perfil low; a tecla
F3 seguida por uma thread própria e `send_copied` só nas cópias que têm os bytes, em todos os perfis). A CPU está cheia: uma
ajudante acordada na prioridade normal esperava milissegundos por um núcleo, e a de envio esperava por ela. Atualizações de
cópias 14–15 → 9–10 ms por quadro; médias −0,8 (±0,2), −0,4 (±0,3) e −1,1 ms (±0,3) (`ab63-k`, `ab65-k`). Descartados no mesmo
dia: cortar o envio no meio (`VICTORY_SPLIT_SEND`, +1,0 ms), a thread de envio antes de todas (`VICTORY_LANE_PRIORITY=15`: ela
fica 10 ms mais curta e o quadro não, porque o título passa a esperar), perguntas sem trava (`VICTORY_LAST_NOTES`, sem efeito) e
cópias uma a uma (`VICTORY_REFRESH_SORTED`, +1,0 ms de atualizações). Os quatro ficam no código, desligados.

**D-082 (2026-12-22). Cada chamada de mesh segurada recebe uma fatia do tamanho que o programa dela precisa**
(`VICTORY_MESH_OWN_SLICES=1`). Antes, um programa que uma vez não coube nos 4 MB ficava "grande" para sempre, e uma rodada com
uma chamada dele dava 32 MB a todas e só levava 6: 12 chamadas grandes por quadro no começo, 677 aos 8 min, 1 749 andando, e as
rodadas de 147 para 255 e 543 por quadro (três esperas da placa em cada). Agora o passe de conversão diz quantas vezes a fatia
precisa dobrar, e a rodada fecha quando a memória dela enche. 274 → 184 rodadas, −1,3 ms (±0,5; `ab-slices-k`).

**D-081 (2026-12-22). 16 listas do host gravam num alocador, uma depois da outra** (`VICTORY_SHARED_ALLOCATORS=16`;
`crates/victory-gpu/src/host/allocs.rs`). Na RX 580 um alocador toma 1,00 MB da memória compartilhada, seja o que for que se
grave nele, e 1,1 ms para nascer (`lists_and_their_allocators`); o mundo mantém ~1 500 listas vivas. O alocador é de uma lista
só entre a abertura e o fechamento, e é zerado quando a última lista dele rodou. Compartilhada 5 982 → 4 671 MB, e sem a
queda por falta de memória que o movimento da câmera causava (`mov58-k` contra `mov59-k`). O fps parado é o mesmo (mediana
18,9 → 19,0): a média subiu de 16,3 para 19,1 só porque as pausas de S4, que são de fora, não houve naquela hora. Com isso as listas ociosas não são mais soltas (a varredura parava a thread de envio 20–98 ms).
Descartado: janelas em grade fina (`VICTORY_WINDOW_KB`/`_TAILS`), que economizam 0,5 GB e derrubaram o jogo (`win1m-k`).

**D-080 (2026-12-22). Um registro de sampler num heap de views (ou o contrário) deixa o slot nulo** (sem chave, em todos os perfis).
O `make` criava o descritor sem olhar o tipo do heap. No driver da AMD um sampler são 16 bytes, e um slot do nosso heap de rascunho
guarda ali dois ponteiros do próprio driver: a cópia seguinte daquele slot lia por eles. Foi o que derrubou a `fin51-k` aos ~955 s,
cinco threads ao mesmo tempo em `CopyDescriptorsSimple`; os bytes do sampler estavam nos cinco slots de rascunho (lidos no processo
parado). O teste `a_record_of_the_other_kind_of_heap_makes_nothing` cai com `0xc0000005` sem a guarda e passa com ela. O defeito é
anterior às chaves de 22/12. **Não se sabe ainda por que o título tinha registros de sampler ali:** um aviso no console passa a dizer
o slot e o endereço.

**D-079 (2026-12-22). O perfil low deixa de fora o passe que sombreia o que os raios acertam** (`VICTORY_SKIP_NAMED=CS_RaytracingResolve_`,
só sem `-RayTracing`). Sem o `VICTORY_BVH_BUILDER` as estruturas dos raios nunca são escritas (`bvh_skip.rs`), então nada é acertado, e
mesmo assim o título manda 140 dispatches por quadro de 37 programas na cela (378 programas ao todo, daí a chave ser pelo começo do
nome). Em `ab-rr-k`, 10 s de cada em turnos, as capturas dos dois lados têm as mesmas medidas de imagem. O ganho não ficou separado:
−0,58 ms (±0,68) dentro da rodada, e 50,4 contra 51,8 ms entre `rr47-k` e `stab47-a`, que também diferem no `VICTORY_TRAIL` e em 6 % de
draws. Só visto na cela. `-More @{VICTORY_SKIP_NAMED=''}` volta ao de antes.

**D-078 (2026-12-22). O exe das rodadas e do release passa a ser compilado com LTO inteiro, uma unidade de código e
`target-cpu=x86-64-v3`** (`CARGO_PROFILE_DIAG_LTO=fat`, `CARGO_PROFILE_DIAG_CODEGEN_UNITS=1`, `RUSTFLAGS=-C target-cpu=x86-64-v3`; ~9 min
em vez de 2–4, sem o jogo aberto). O perfil `diag` era sem LTO e com 16 unidades. De ~18 para 19,2 fps em rodadas diferentes
(`tl44-k`/`ab-us-k` → `stab47-a`), com a placa passando de ~94 para 97–100 % ocupada. Em 11/12 dava +1,3 % porque o muro era a
placa. O AVX2 não exclui ninguém: a imagem do título já o usa. O build de trabalho (`next<NN>`) continua o rápido.

**D-077 (2026-12-22, corrigida à noite). O que a placa entrega depois do aviso adiantado não entra por cima da nota de uma página do
heap do título, nem entre dois trechos que ele acabou de escrever** (`VICTORY_LATE_KEEP=1`, com `VICTORY_TELL_AHEAD`). **É a causa das
quedas do D-072:** avisado cedo, o título devolve a memória de uma tabela que a placa ainda ia escrever e refaz ali uma página de
peças pequenas. No fim de cada página dessas há uma nota de 24 bytes (a próxima página, de quem ela é, quantas peças cabem). Refeita
para o mesmo tamanho de peça, a nota sai igual à que havia antes da tabela; a comparação por valor não vê escrita nenhuma, a tabela
entra por cima, e o título cai ao percorrer as páginas (`+0x4e9b4b2`, `+0x4e9b54a`). As três quedas com rastro (`slow60-n1`, `-k2`,
`-q1`) são todas sobre uma nota.
O atraso tem duas origens: o aviso adiantado e **o rodízio de comparações da D-064 (`VICTORY_HOT_COMPARE`)**, que só nota uma escrita nova
da placa no heap até 16 comparações depois, com ou sem aviso adiantado.
Regras: (1) se o bloco de 64 KiB termina agora numa nota válida (próxima = 0 ou `…ffe8`, dona legível abaixo de 1 TiB, até 4 096
peças) e é de uma vista, ele é uma página do heap: nada da placa entra nele, e os bytes do título sobem de novo para a cópia dela; o
console diz as primeiras 80 vezes ("a page of the title's heap stays"); (2) entre dois trechos que uma preparação já achou escritos
pelo título na mesma página de 4 KiB, os bytes da placa ficam de fora (~150 trechos, 0,5 KiB por quadro: são os zeros dos campos
novos dele).
**Três versões anteriores estavam erradas:** a da tarde (o bloco inteiro fora se o título escreveu nele) não rodava quando uma
preparação refechava o bloco antes do pouso, e caiu com a chave ligada (`slow60-k2`); com isso consertado ela deixava 140–240 páginas da
placa fora por quadro e subia de volta para a placa o que ela tinha limpado (`slow60-p1`); a nota guardada só se "escrita desde o
último aviso" também caiu (`slow60-q1`); e a guarda só da nota segurou uma queda em 40 min (`slow60-s1`), mas a tabela entrava em
~5 páginas por minuto antes da nota (`slow60-t1`). Descartadas: `VICTORY_TELL_HOLD` (10–13 ms por quadro) e segurar o aviso por
tempo.

**D-076 (2026-12-22). Uma preparação junta partes de todas as filas do título, e depois de um passo só se atualiza de novo o que ele
escreveu** (`VICTORY_JOIN_QUEUES=1`; `VICTORY_WRITTEN_ONLY=1` com `VICTORY_FRONT_ALL=1`): −2,38 (±0,38) e −2,31 ms (±0,44) por quadro em
`ab-jq-k`. As preparações por quadro foram de ~15 para ~4–7. Entram com elas `VICTORY_UNDER_ASIDE=1`, `VICTORY_LATE_WAIT_LISTS=512` e
`VICTORY_SWEEP_EVERY=6000` (−0,59 ±0,59, −0,74 ±0,71 e −0,33 ±0,63 em `ab-us-k`: no limite do que se mede, nenhuma piora).

**D-074 (2026-12-22). O perfil low liga as chaves da noite de 21/12 que ganharam na comparação dentro da rodada** (thread própria para
enviar e para apresentar, fila de cópia para os envios, tabelas em lote, chaves de vista pronta, ondas em pares, buffers
constantes lidos da cópia, e as pequenas que não perderam) **e desliga o DRED** nas builds de diagnóstico: ele grava cada comando das
listas e custava perto de 1 fps. Para investigar uma perda de dispositivo: `-More @{VICTORY_D3D12_DRED='light'}`.

**D-075 (2026-12-22). Com o aviso adiantado, toda tabela de descritores reescrita sob um desenho no ar é feita de novo, até 1 024
descritores.** O `VICTORY_TELL_AHEAD` deixava de fora as de mais de 64 e as que o shader indexa por constante: ~70 slots por quadro
eram trocados embaixo dos desenhos que ainda iam lê-los. O passe das sondas de luz do título (`5ed77e9e`) lia o seu tamanho pela
entrada 20 de 89, achava memória de outro quadro e rodava 43 ms em vez de 0,1, até o limite dos laços; era isso o fps que caía de
17 para 7–12 por minutos em quase toda rodada com stamps (e no `ab-front-k`), que antes pus na conta da memória da placa. As quedas
do título depois de 5–10 minutos não vinham disto, como supus: a causa é a do D-077.

**D-073 (2026-12-22). No máximo 896 MB de janelas de memória do título na placa** (`VICTORY_CARD_WINDOWS_MB`, 3 584 antes). O tanto que ia
para lá mudava de rodada para rodada, e com 1,9 GB a placa passava do orçamento de 7,37 GB: a mesma build dava 9–15 fps em
vez de 17. Com 1 280 e as texturas em todos os níveis ela ainda encostou no teto (7,35 GB, ~10 fps, `ab-front-k`); com 896
fica em 6,5 GB e ~18 fps (`ab-fs-k`). E a memória de envio guardada entre submissões vai de 64 para 192 MB
(`VICTORY_SEND_SPARE_MB`): −0,7 a −1,0 ms por quadro.

**D-072 (2026-12-22). O título é avisado um quadro antes de que a placa terminou** (`VICTORY_TELL_AHEAD=1` com `VICTORY_QUIET_WAIT=1`, no
perfil low): de ~15,2 para ~17 fps, ao custo de até um quadro de atraso no controle. O que ele escreve cedo demais é tratado
em cada lugar (`crates/victory-gpu/src/ahead.rs`): as submissões seguintes esperam o pouso, os bytes mais novos dele não são
cobertos pelos da placa, os descritores que a placa ainda lê mudam depois, e um quadro que move dados carregados não é
avisado antes. `-More @{VICTORY_TELL_AHEAD=''}` volta à espera inteira. **As quedas que ele trouxe estão no D-077.**

**D-071 (2026-12-20). O perfil low desenha o mundo a 0,4 da tela** (`VICTORY_RENDER_SCALE=0.4`, escalado pelo upscaler do próprio jogo): 14,14/14,19 fps contra 13,38 a 0,5 (+6 %, `rs40-k`). Escolha do usuário, que pediu para não mexer mais nisso. Quem quiser a imagem mais nítida passa `VICTORY_RENDER_SCALE = '0.5'` em `-More`.

**D-070 (2026-12-20). Os blocos quentes dos guardas e a prioridade das threads de lista ficam desligados.** `VICTORY_GUARD_HOT` (1000 e 250) não muda nada: 7 de ~290 blocos por quadro achados quentes, porque o bloco tinha de ser escrito de novo até 50 ms depois do descanso, e esses são escritos uma vez por quadro (~71 ms a 14 fps). Alargar essa folga para 200 ms acha os quentes, mas cada um passa a contar como escrito em toda pergunta: as cópias para a placa dobram (8 → 17,6 ms por quadro) e o fps cai 11 % (12,34/12,42 contra 14,00/13,77). A folga não ficou no código. `VICTORY_THIN_PRIORITY=-1` corta as esperas do título nas travas dos guardas de 15–24 para 9–10 ms por quadro sem mudar o fps (13,65/13,95 contra 14,00/13,77, a placa 88–92 % ocupada): fica desligada até a placa deixar de ser o muro. Motivo novo para reabrir: o fps limitado pela CPU de novo (escala menor, placa mais leve).

**D-069 (2026-12-20). As chamadas dos programas de mesh grandes voltam a entrar nas rodadas seguradas, com uma fatia
maior** (`VICTORY_MESH_BIG_SLICE_KB`, 32 768 por padrão, em todos os perfis). Desde a D-067 essas chamadas rodavam
sozinhas, cada uma com três esperas pela placa: 77 por quadro, 4,0 ms de placa. Agora uma rodada com uma delas dá a todas
as chamadas uma fatia de 32 MiB (736 grupos do maior programa; um registro pediu no máximo 465) e segura até 192 MiB de
saída, ou seja, 6 chamadas. No par com stamps os trechos da placa somam 52,3 ms por quadro contra 54,4; nenhum registro
rodou vazio. O fps sobe pouco (ABBA 12,81/13,89 contra 12,47/13,95; o par 13,27 contra 12,96). `-More
@{VICTORY_MESH_BIG_SLICE_KB='0'}`: sozinhas, como antes. O item 8 (`VICTORY_MESH_FLIP`, inconclusivo) segue desligado e foi
enviado junto, porque não muda nada com a chave desligada.

**D-068 (2026-12-20). A passada de texturas percorre a fila de texturas escolhidas por índice em pedaços**
(`VICTORY_TEXTURE_SCAN`, 1 024 entradas por vez, em todos os perfis), soltando a trava entre eles, em vez de percorrê-la
inteira duas vezes com a trava presa. O resultado é o mesmo (teste). Na linha do tempo as esperas por essa trava em
`queue_texture` caem de 123 para 72 ms por quadro somando as threads, e a thread de envio espera os registros dos heaps
4,0 ms por quadro contra 8,2; o fps fica igual (a placa 89–90 % ocupada de dia). `-More @{VICTORY_TEXTURE_SCAN='0'}`:
de uma vez, como antes.

**D-067 (2026-12-20). Um programa de mesh cujos grupos não couberam na fatia de uma rodada segurada roda as chamadas
seguintes sozinho** (`VICTORY_MESH_BIG`, ligado por padrão em todos os perfis). O passe de conversão anota na palavra 20 do
orçamento da lista o número do programa da chamada que recusou; o host lê com as notas do orçamento e marca o pipeline.
Sem isso, ~1,1 registro por quadro rodava vazio (um objeto fora da imagem). Com isso, 0 (`big*`), 115–150 chamadas por
quadro sozinhas e o fps igual (12,44 contra 12,46). É correção de imagem, não de desempenho. `-More @{VICTORY_MESH_BIG='0'}`:
como antes.

**D-066 (2026-12-20). O perfil low divide o lock das guardas do write watch** (`VICTORY_PORT_GUARD=1`, o port #6 do
renderer, que já existia desligado). Faltas de página e refreshes tomam o lock compartilhado, com uma reivindicação por
bloco de 64 KiB. Alternado de dia (`pg*`): as esperas por ele 20–22 ms por quadro somando as threads, contra 99–102 (as
do título 18–19 contra 81–86); os refreshes 14,8/16,4 ms contra 18,4/20,4; o fps igual (12,45/12,48 contra 12,21/12,61),
porque a placa ficou 87–90 % ocupada. Entra mesmo sem fps: libera ~0,8 núcleo numa CPU cheia e encurta a thread de
envio, que precisa cair para os 20 fps. A medida de 29/11 (`amdum5-k`, junto com outras quatro chaves, a ~3 fps) não
separava o efeito dele. `-More @{VICTORY_PORT_GUARD=''}`: o lock inteiro, como antes. O descanso maior das guardas
(`VICTORY_GUARD_REST=10000`) foi medido junto e não entra.

**D-065 (2026-12-20). O perfil low reseta os allocators das nossas listas fora da thread de envio, e só texturas
esperam ficar residentes** (`VICTORY_RESET_ASIDE=1`, `VICTORY_WAIT_RESIDENT=textures`). O reset de um allocator é
trabalho do driver (com uma consulta do estado do dispositivo dentro), ~5 % da CPU da thread de envio (`prof-now-k`); numa
thread à parte, a placa fica parada atrás da thread 6,6/7,0 ms por quadro em vez de 9,8/10,1, e o fps vai a 13,94/13,85
contra 13,72/13,65 (`reset*`). As esperas da memória nova até a placa mapeá-la eram ~3 100 por minuto; com só texturas
esperando, uma rodada espera 12–14 s em vez de 42–46 (`wr*`), sem mudar o fps (a maior parte não estava no caminho
crítico), e sobra CPU às threads que gravam as listas. Buffers só são nomeados por listas gravadas depois de existirem.
`-More @{VICTORY_RESET_ASIDE=''; VICTORY_WAIT_RESIDENT=''}` volta ao de antes.

**D-064 (2026-12-19). O perfil low compara só o que mudou do heap grande e deixa o fill do anel de constantes seguir**
(`VICTORY_HOT_COMPARE=1`, `VICTORY_FILL_TITLE=2`; e `VICTORY_KEEP_REFUSALS`, ligado por padrão em todo perfil). O teto
medido (`ceil-k`: a placa 69 % ocupada, 14,46 fps) mostra a thread de envio como o muro, e a placa como o segundo: os
dois precisam cair para os 20 fps. A comparação do heap de 174 MB passa de 3,0 para 1,5 ms da placa, as mesmas páginas
buscadas, nenhuma mudança achada atrasada (`seg-hot2-*`). O fill de 0x180 bytes do anel de constantes deixa de esvaziar a
placa: +2,2 % (`fill2-*` contra `fill0-*`). As recusas do kernel ao write watch (~120–200 por quadro) passam a ser
lembradas até a memória do título mudar. O que pode dar errado: um pedaço do heap que a placa escreve pela primeira vez
em 2 048 comparações volta à memória do título até 16 comparações depois; uma constante que um shader escreva numa página
sem escrita de shader em 600 quadros é lida como era antes do voo. `-More @{VICTORY_HOT_COMPARE=''; VICTORY_FILL_TITLE=''}`
volta ao de antes.

**D-063 (2026-12-18). O perfil low tira as checagens de borda do seno e do cosseno** (`VICTORY_GCN_FLOAT=87`: o 23 de
antes mais o bit 64, `TRIG`; `-More @{VICTORY_GCN_FLOAT='23'}` volta). O console só traz código de máquina, e cada
`v_sin_f32`/`v_cos_f32` dele (ângulo em voltas) virava ~10 instruções na RX 580. O `TRIG` mantém a redução exata das
voltas e tira os dois selects (o -0 vira +0; o seno de meia volta e o cosseno de um quarto saem ~1e-7, não 0). O passe
mais pesado do mundo, `22f49712`, cai de 6,11 para 5,84–5,87 ms na placa (stamps alternados), e a imagem fica igual
(`cap-trig-k2`). A primeira rodada depois de uma mudança na chave traduz e compila tudo de novo (3 fps por minutos).
Descartado por ora: tirar também a redução (mais 2 instruções por chamada, com perda de precisão em ângulos grandes).

**D-062 (2026-12-18). A fila de compute do host (async compute) fica para depois.** Os stamps de trechos agora somam à
parte as listas das filas de compute do título (`seg-q-k`): 3,2–3,4 ms da placa por quadro, de ~65, em ~43 passes
pequenos. Rodar essas listas numa fila do tipo compute ao lado do desenho, como o `LARP_ASYNC_COMPUTE` do VODKA, tiraria
no máximo ~5 %, e pede o envio em duas filas com as esperas entre elas (o `queues.rs` da linha `larp`). Volta à mesa se a
parte do compute crescer (outra cena, a cidade) ou se o resto da placa ficar pequeno.

**D-061 (2026-12-18). Os grupos de mesh seguram as trocas de stencil, topologia e buffer de índice**
(`VICTORY_MESH_RUN_KEEP`, ligado por padrão; `0` volta ao de antes). Cada chamada segurada guarda a referência de
stencil da sua hora, e o desenho dela a põe. No corte os grupos vão de 238 por quadro (15 chamadas) para 107 (34), e a
placa trabalha ~3 ms a menos por quadro (os grupos 11,0 para 6,4 ms nos stamps). A imagem fica igual (`cap-keep-k`). O
fps não muda agora (13,32/13,58 contra 13,35/13,50): a thread de envio passa a ser o limite. Fica porque o ganho da placa
aparece quando a thread andar mais rápido.

**D-060 (2026-12-17). O mimalloc é o alocador do Rust, em todos os builds.** O perfil de amostras no corte (`prof-low-k`)
mostrou a thread de envio, o limite desde a D-058, com 16 % do tempo dentro do heap do Windows, 9,2 % esperando o lock
dele; as threads de lista esperavam ali 8,2 %. Com o mimalloc (heaps por thread; o crate `mimalloc` 0.1.52 com as opções
de pouca memória do VODKA v0.4.0, purga a 200 ms e páginas sob demanda), alternado no corte contra o exe anterior:
13,59 / 13,67 / 13,65 fps contra 12,28 / 12,25 / 12,24 (+11,3 %), mais um par limpo 13,72 contra 11,28 (o quarto, sujo
por outra carga na CPU, não conta), e a placa parada atrás da thread de envio cai de 15,4 para 3,4–4,6 ms por quadro
(ocupada ~95 %). O privado do processo sobe ~200 MB e o working set ~1,4 GB; a RAM livre fica na faixa da base. Não há
switch: o alocador global se escolhe na compilação (o contador dos builds de diagnóstico fica em volta dele). Em 11/12 (D-052) o
mimalloc tinha sido deixado de lado porque a CPU não era o limite; com a neblina fora (D-058), passou a ser.

**D-059 (2026-12-17). `VICTORY_PORT_JOURNAL=1` no perfil low.** Com a neblina fora (D-058) a placa espera a thread de
envio ~12 ms por quadro, e a thread esperava 6–8 ms pelos registros dos heaps. O switch (porte #7 do renderer, desligado
por padrão) pede a rodada dos heaps quando o título envia e põe as notas do write watch sob travas próprias: a espera
cai para 2,3–3,5 ms, e em quatro pares alternados no corte 12,48 / 12,66 / 12,52 / 12,56 fps contra 12,47 / 12,33 /
12,48 / 12,29 (+1,3 %, ganhou os quatro). Em 05/12 tinha sido medido só junto com outros quatro switches, com outro
gargalo. `-More @{VICTORY_PORT_JOURNAL=''}` volta ao de antes.

**D-058 (2026-12-16). O perfil low deixa de fora as nuvens e a neblina volumétrica e os raios das sondas de tela**
(escolha do usuário em 15 e 16/12: "não precisamos de sombras de cabelo, reflexos nem dispersão"; "sim, desliga" os raios).
137 passes por `VICTORY_SKIP_PIPELINES` no `play.ps1`: o grupo "fog" (129) e "sprays" + "sptrace" (8) das listas da RX 580
do `oldwolf` (`533901a4a`, bymsec). No corte: 12,21 / 12,84 fps contra 11,60 / 11,60 (com as máscaras do cabelo fora
também; sem elas o ganho deve ser ~1 % menor). A captura `cap-low-k` sai limpa. **Ficam:** as máscaras de sombra do
cabelo (`0a5ecfee`; fora, deixam ladrilhos escuros nas costas), os reflexos (custam ~0 ms aqui) e a resolução das sondas
de tela (`34fb51b8`, que eu tinha chamado de "reflexos": sem ela, tudo preto). `-More @{VICTORY_SKIP_PIPELINES=''}`
desenha tudo de novo. Só em builds diagnostics, como o do release.

**D-057 (2026-12-14). As sombras distantes sem os draws de mesh ficam como opção, desligada; a escolha é do usuário**
(`VICTORY_SKIP_SHADOW_MESH=1` ou `keep=N`; do nomesh patch do darner via PR #381 do VODKA). Medido no corte: +1 a +4 %
(11,73/11,78 contra 11,63/10,93), trocando as sombras distantes do cenário. É uma troca de qualidade, como a densidade de
pessoas (decisão 1 da VISAO-GERAL), então não entra no perfil low sem o usuário.

**D-056 (2026-12-14). O teste de profundidade antes do pixel shader fica ligado, mesmo sem ganho de fps**
(`VICTORY_EARLY_DEPTH`, padrão ligado; do `larp` `85b5b41a9`, como o VODKA mantém; commit `9536c64b4`). O tradutor marca
com ForceEarlyDepthStencil os 3 023 programas de pixel que o console testa antes (bit 12 do `DB_SHADER_CONTROL`, sem
export de profundidade, stencil ou cobertura). Medido no corte (MEASUREMENTS, 14/12): ligado 11,42/11,61, desligado
11,56/11,46 fps. É neutro porque o driver da AMD já testa antes nos programas que descartam (re-Z). Fica ligado porque é
o comportamento do console. `=0` volta ao de antes, e o cache de shaders de antes vale para o `=0`.

**D-055, revista em 14/12: o mesh como vertex shader fica desligado porque não ganha fps.** A imagem está certa: o vidro
"sumido" de 12/12 era o personagem em outra pose, porque a comparação foi com outro instante do jogo. Medido alternado com
o build de 14/12: ligado 11,32/11,30/11,56, desligado 11,57/11,42/11,63 fps, com os mesmos draws por quadro
(MEASUREMENTS, 14/12, noite). `VICTORY_MESH_VS_PART` (commit `e97fda916`) fica como ferramenta de busca.

**D-055 (2026-12-12). O mesh como vertex shader fica atrás de um switch, desligado, até a imagem sair inteira**
(`VICTORY_MESH_VS=1`; porte da ideia de bymsec/victory-rx580 `84b3f22a8`; commit local `9ad7dc532`, sem push). 98 % dos
programas de mesh se qualificam. No jogo, com o modo ligado, o jogo desenha metade dos draws, e o vidro fosco da janela
da cela some (MEASUREMENTS de 12/12, manhã). Os 11,5–13 fps dessas rodadas não contam como ganho enquanto a carga for
outra. Próximo passo: achar os pipelines que param de desenhar.

**D-054 (2026-12-12). O renderer port 2 e o port RT ficam desligados; o custo fixo de cada envio não tem um alvo
único.** Medido no corte (MEASUREMENTS, 12/12), alternado: `VICTORY_PORT_DESCRIPTORS=1` deu 11,60/11,66 contra 11,59 fps,
e `VICTORY_PORT_RT=1` 11,25/11,44 contra 11,65/11,50. Os envios que esperam ~50 ms por todos os voos (0,15–0,31 por
quadro, uma cópia no anel de constantes na mesma lista que o fill que o lê) continuam recusados com o port RT: o fill não
passa pelas condições de tirar os bytes da origem. A preparação de um envio está espalhada (refreshes 13 ms, heaps 10,
passos na placa 8, cópias na placa 8, write watch 7, bytes sob voos 6), e a placa já trabalha ~86 % do quadro, então o
ganho máximo deste lado no corte é ~14 %. Adiado: portar o `cold_skip` do VODKA. Ele ataca a volta pelas páginas dos
refreshes (7,5 GB por quadro olhados e achados iguais), mas não foi medido quanto dos 13 ms ela é: a nossa conta já anda
só pelas páginas anotadas. O ganho maior está no trabalho da própria placa (fila de compute, fallback de mesh, custo dos
shaders).

**D-053 (2026-12-11). O envio por partes do VODKA fica como switch desligado (`VICTORY_SPLIT_SEND`); o
`VICTORY_JOIN_PARTS` fica em 8.** Medido no corte (MEASUREMENTS, 11/12), alternado: juntar 8, 4 ou 1 parte deu 11,50,
11,62 e 11,50 fps, e cortar todo envio pesado em dois (modo 3, 6 de ~15 envios por quadro) deu 11,46 contra 11,50 com o
`Present` rápido e 10,42 contra 10,35 com ele lento. A placa fica parada ~11 ms por quadro atrás da thread de envio em todos:
ela termina um envio no meio da preparação do seguinte, e essa preparação tem um custo fixo por envio (write watch, cópias
de bytes do título, atualização na frente) que cortar não reduz. O código fica: o modo 3 e a contagem da linha do quadro
(envios olhados, com a placa parada, pesados) servem para medir de novo quando a preparação ficar mais barata.
Descartado: fazer o modo 3 padrão (sem ganho, e mais chamadas ao `ExecuteCommandLists`). Próximo alvo, se for esse lado:
o custo fixo de cada envio, não o tamanho dos grupos.

**D-052 (2026-12-11). Das ideias do VODKA: threads de lista em metade das CPUs lógicas; o build, o tearing, o
`Present` à parte e os subnormais ficam como estão; a densidade da rua fica com o usuário.** Medido no corte
(MEASUREMENTS, 11/12), alternado:
- **Threads de lista:** 6 deram 11,55 fps, 4 11,45, 8 (o padrão de antes) 11,25 e 10 10,80; com mais threads, o mesmo
  trabalho custa mais CPU. O padrão passa a metade das CPUs lógicas (6 no Ryzen 5 4500), como no VODKA `225e47f8a`.
- **Build:** `release` (LTO "thin") +0,7 %, LTO "fat" + `x86-64-v3` +1,3 %, dentro do ruído; o `diag` continua o build
  de medir e de jogar. Descartado por ora: PGO e mimalloc, que o VODKA usa numa máquina em que a CPU limita; aqui a
  cadeia passa pelo driver, pelo kernel e pela placa.
- **Tearing** (`VICTORY_TEARING`): o estado lento do `Present` (~14 ms) é o DWM compondo a tela, com outra janela por
  cima do jogo ou o jogo sem o foco. Com a tela composta, o Windows não deixa rasgar: 10,05 fps contra 10,30. Fica
  desligado, como switch.
- **`Present` numa thread própria** (`VICTORY_PRESENT_ASIDE`): neutro com o jogo sozinho na tela, +2 % (ruído) com uma
  janela por cima. Fica desligado.
- **Subnormais zerados nas threads do título** (`VICTORY_FLUSH_DENORMALS`): +1 %, ruído. Fica desligado.
- **Densidade de pessoas e carros** (`VICTORY_CROWD`/`VICTORY_TRAFFIC` a 0,5): +4 % (11,71 contra 11,26), com menos
  gente e carros na rua. É uma troca de qualidade: entra no perfil low só se o usuário quiser.

**D-051 (2026-12-10). As contagens de registradores do RGA não bastam para mexer no tradutor: só o jogo decide.**
O RGA compila o nosso DXIL com o compilador da AMD para gfx900 (Vega), não com o do driver da RX 580 (gfx803), que nada
mostra. Ler da primeira lane as cargas escalares (`VICTORY_SGPR_FIRST`, com uma análise de divergência que só as deixa
onde o valor é o mesmo em todas as lanes) tira 14–37 VGPRs de nove programas no RGA e dá mais ondas a três; no jogo, em
oito rodadas alternadas, nenhum trecho muda (o do `13698681` e do `5aaa5696` fica em 4,45–4,57 ms dos dois lados) e o
fps fica no ruído. O código ficou fora (branch local `exp/sgpr-first`, `e3a91aa1`, com os testes). Daqui em diante, uma
mudança no tradutor guiada pelo RGA vai ao jogo (medidor de trechos, rodadas alternadas) antes de crescer.

**D-050 (2026-12-10). O perfil low deixa os níveis de textura sob demanda e usa os níveis pequenos quando falta lugar.**
`VICTORY_LEVELS_ON_DEMAND=1` vinha do `docs/WIN10-RDNA1.md` (placas sem mesh shaders), sem medição nossa. Com ele, um
nível sem memória lê zeros e uma textura sem lugar espera: na cena do corredor e do refeitório, rostos e braços pretos
ou brancos, texturas que vêm e vão. Sem ele, as cópias dos níveis guardados (`held_only`) e o porte do nvidia
`38b983ea2` (`VICTORY_SMALL_WHEN_FULL`: os níveis pequenos de uma textura sem lugar, borrados até crescer) desenham todos
os rostos e modelos (`small-k`, `d050-k`), com a placa em ~6,4–6,5 GB e a memória compartilhada mais baixa (4,3–5,3 GB
contra 5,6). Volta com `-More @{VICTORY_LEVELS_ON_DEMAND='1'}`. Descartado: subir a linha da fila de texturas para 95 %
(mais texturas, ainda trocadas e pretas).

**D-049 (2026-12-09). O perfil low usa o produto legacy simples (`VICTORY_GCN_FLOAT=23`), por escolha do usuário.**
Não é exato: onde um fator é infinito ou NaN e o outro é 0, dá NaN onde o console dá 0. Mede +7 % no mundo (10,00 fps
contra 9,33, mesmos saves e período, 08/12), e os mesmos quadros capturados dos dois lados não mostram ponto preto nem
clarão, com a mesma luz. A forma exata mais barata já tinha sido esgotada (D-046, as formas de três operações e
"domada", MEASUREMENTS de 08/12): o resto do custo só sai assim. Visto só na cela; se algo ficar preto ou piscar
noutra cena, `-More @{VICTORY_GCN_FLOAT='7'}` volta à forma exata (uma chave nova: a primeira rodada compila).

**D-048 (2026-12-08). Rodadas só se comparam alternadas, no mesmo período, e nada pesado roda no PC durante elas.**
No mesmo dia, com o mesmo exe e os mesmos saves, a base foi de ~9,3 fps (madrugada) a ~8,45 (09:00–11:40) e de volta a
~9,35 (12:00): rodadas seguidas concordam a 0,1 fps, mas o nível anda com o estado do PC. E builds, RGA ou testes
rodando junto tiram de 0,6 a 1,9 fps (`lat-w`, os A/B de barreiras de 08/12). Por isso: A e B alternados (A B A B), as
bases do mesmo período, e compilação só fora da janela medida (de 4 a 8 min depois da carga). O `play.ps1` ganhou
`VICTORY_SAVES_FROM` para partir sempre dos mesmos saves; o estado do save não mudou o fps (os de 04:30 deram o mesmo),
mas fica disponível. Descartado: comparar com bases de outra hora, como vinha sendo feito.

**D-047 (2026-12-08). A correção do save entra, e a base de fps passa a ser a do título que vê os próprios saves.**
Portada de fxceless (`0438a1b7`, PRs 253 e 307 do VIctory-NVIDIA) em `63b0c7f0`, com `27497dcf`. Sem ela, uma versão
antiga vazia que não saía escondia os contêineres `Player` (desde 05/12) e `SettingsProfileSettings` (desde 07/12): o
título começava como um perfil novo e ~1 de 3 rodadas parava no save. Com ela, o mundo carrega aos 85–166 s e as
rodadas fazem 9,13–9,47 fps (cinco medidas, as seis chegaram ao mundo), o nível de antes. A cena aparece desenhada de outro jeito (as configurações
gravadas em 07/12), então só se compara dentro do fluxo novo. Saves de antes em
`D:\gtavilow-data\saves-backup-20261208-0430`. Descartada: manter o fluxo de perfil novo para não mudar a base, porque
era um defeito e custava rodadas.

**D-046 (2026-12-08). O perfil low usa as formas de float baratas e exatas da RDNA também na RX 580**
(`VICTORY_GCN_FLOAT=7`: o produto legacy com uma comparação, o máximo e o mínimo do host, o med3 de constantes; exatas
menos o sinal de um zero). No jogo, 9,24–9,40 fps contra 8,67–8,77 (quatro rodadas de cada lado, +7 %). Em 06/12 não
mudavam o fps porque o tempo da placa ia para o derrame que a D-043 corrigiu. `-More @{VICTORY_GCN_FLOAT='0'}` volta ao
de antes. Descartada: a forma não exata (`=23`, todo produto legacy como produto simples), que tira mais instruções mas
dá NaN onde o console dá 0.

**D-045 (2026-12-07). O perfil low volta a desenhar os cinco compute da introdução** (os da D-036; agora nenhum
pipeline é pulado). Oito rodadas os desenharam (cinco de corte a 960x540, três da base a 1920x1080, a 8,67–8,77 fps) e
todas chegaram ao mundo sem "did not close"; em 05/12, 2 de 3 caíam. `-More @{VICTORY_SKIP_PIPELINES='<hashes>'}`
volta a pular.

**D-044 (2026-12-07). O perfil low volta a desenhar o c3878** (o passe de tela cheia da D-027). Ele não travou em
nenhuma das nove rodadas que o desenharam (cinco a 960x540, quatro a 1920x1080, 8 a 9,5 min cada), e três das quatro a
1920x1080 ficaram no fps da base (8,40–8,73 contra 8,45–8,76). Desenhá-lo devolve um efeito que faltava (a meta da
D-002 põe "mundo sem erro visual" antes do fps). A quarta deu 6,45 com 145 draws a mais e a VRAM no orçamento: se isso
voltar, é ele o primeiro suspeito. `-More @{VICTORY_SKIP_PIPELINES='c3878e7eee5ae6e5,...'}` (com os cinco da D-036)
volta a pulá-lo. Não se sabe o que mudou desde 01/12: driver novo (03/12), Agility 1.618.5 e várias versões do tradutor.

**D-043 (2026-12-07). O limite de voltas dos laços sai pela saída do próprio laço** (`VICTORY_LIMIT_EXIT`, ligado;
`=0` volta ao de antes e entra na chave do cache). O tradutor conta as voltas de todo laço (4 096 no compute) para não
travar a placa. Num laço que volta sem condição, o estouro saía por um `ret` de dentro do laço, e essa segunda saída
divergente fazia o compilador da AMD derramar centenas de valores em volta do laço (`7a071f90` 3,9 KB por lane →
1,2 KB; `9c15f00b` 3,3 KB → 0). Agora a contagem vai para o desvio que leva ao bloco de volta, e a lane que estoura
segue depois do laço: tão errado quanto retornar, e tão limitado. **No jogo: base 6,7 → 8,6 fps (+28 %).**
Descartados: tirar os contadores (derramaria ainda menos, mas um laço que espera dados que não chegam travaria a
placa) e um bloco de `ret` por laço (igual a antes).

**D-042 (2026-12-06). O pool de listas ociosas do host guarda 256 na faixa de memória em que o mundo roda.** Entre 70
e 86 % do orçamento da memória compartilhada (o mundo fica em ~82 %) o pool guardava 96 listas; ~190 voltam de uma vez
a cada quadro, então ~50 por quadro eram destruídas e feitas de novo (alocadores, orçamentos de indiretos, uma espera
pelo mapeamento de cada buffer novo). Num perfil de amostras (`prof-k`) isso era ~8 % da CPU do processo e ~1/4 da
thread de envio. Com 256 (`pool256-k`): 0,6 listas feitas por quadro e a memória compartilhada no mesmo nível. **A/B na
mesma rodada no corte melhor (`cutpool-ab-k`): 8,5 → 9,8 fps (+16 %), mediana do quadro 98 → 87 ms**; na base a placa
é o limite e o fps não muda. O pool também só volta a crescer 3 pontos abaixo de onde encolheu (na carga ele alternava
entre 96 e 32 várias vezes por segundo). Acima de 86 % ele continua encolhendo (32, depois 0): é o que protege a carga.
`VICTORY_LIST_POOL_MID=96` volta ao de antes. Com o pool assim, o perfil low passa a usar `VICTORY_LIST_HOST_LATE=1`
(a lista do título larga a do host ao ser submetida): ~950 listas vivas em vez de ~1 250, ~700 MB a menos de memória
compartilhada e ~2 GB de RAM livres (`late256-k`, `late-cut-k`: 9,99 fps no corte). Descartado: o pool fixo em 512 (`VICTORY_LIST_POOL_MOST`), que estourou a
memória compartilhada na carga em 28/11.

**D-041 (2026-12-06). Metas de uso da máquina, pedidas pelo usuário.** A VRAM pode ir até 95% do orçamento (hoje
~86%). Ficam sempre pelo menos 2 GB de RAM livres para o sistema e outros serviços (hoje ~0,85 GB). A CPU pode
trabalhar entre 90 e 100% quando isso servir ao fps (hoje 58%). O objetivo do dia é chegar a 20 fps no mundo,
seguindo os planos A–D de VISAO-GERAL.md. À meia-noite de 07/12 o projeto inteiro é exportado para outro agente
(`scripts\export.ps1`: bundle do git com todas as branches, docs, scripts, plano de lotes e dados do dia em
`D:\gtavilow-data\export\`). Motivo: a placa é o limite e a RAM é o aperto. Mais VRAM tira cópias da memória
compartilhada (RAM), e a CPU com folga pode tirar trabalho da placa e da thread de envio.

**D-040 (2026-12-06). A D-031 deixa copiar de volta as escritas curtas** (`VICTORY_WC_BACK_BELOW=64` no perfil low: o
que os shaders escrevem em faixas declaradas com menos de 64 KiB de memória write-combined volta à memória do título como
antes da D-031). A página que a CPU escreve sobe inteira e levava de volta um valor pequeno que os shaders escreveram ao
lado: uma das duas texturas de cena saía toda preta em ~10 % dos quadros dela (a piscada preta). Copiando tudo de volta,
0 pretos e 6,16 fps; só as faixas curtas (~800 por quadro, ~13 MB), 0 pretos e 7,09 fps (com o detector). Sem ele, na
mesma build: 7,15 fps contra 7,01 do perfil como era e 6,57 copiando tudo. Descartados: desligar a D-031 (~6 % a menos) e
não subir da página da CPU os bytes que os shaders escreveram (o título
escrevendo de novo um valor que já escreveu não subiria).

**D-039 (2026-12-05). O perfil low segura os dispatches de mesh do fallback em grupos** (`VICTORY_MESH_RUN=1`; fatias
de 4 MB por chamada, até 64 chamadas, 256 MB compartilhados pelas listas). Enquanto o título só define pipeline, root
arguments e heaps entre uma chamada e outra, elas ficam seguradas (cada uma com uma cópia do que liga). Qualquer outro
comando fecha o grupo, que grava todos os passes de conversão, uma espera, todos os computes, uma espera, todos os
desenhos e uma espera. Sozinha, cada chamada esperava a placa três vezes, e as ~3 000 chamadas por quadro têm ~1,2 grupo
de mesh cada. É a ideia do `VICTORY_MESH_BATCH` do fork RX580, sobre o fallback do avatarmanz#20 e sem mudar o tradutor:
cada chamada tem uma fatia fixa, e os grupos que passam dela rodam vazios (o maior pedido visto, 469 grupos, cabe).
Programas que gravam buffers ficam no lugar. A/B na mesma build: 6,94 e 6,72 fps contra 4,71 e 4,72. Enhanced barriers
(`VICTORY_MESH_ENHANCED`), que só esperariam o estágio necessário, não servem: o driver da RX 580 não as aceita.

**D-038 (2026-12-05). Os dispatches de mesh indireto de um registro rodam com assinaturas simples** (`VICTORY_MESH_INDIRECT_ONE`,
ligado por padrão; `0` volta ao jeito do avatarmanz#20). No mundo são ~2 650–3 500 por quadro, todos de um registro e sem
contador. A assinatura do PR define as root views a cada registro, e o driver da AMD monta esses comandos na própria placa,
com um passe e uma espera a cada chamada (~14 µs contra ~2, medido pelo fork RX580). Com um registro, a saída fica no
começo de cada região: as root views são definidas pela CPU, e um dispatch e um draw simples leem os argumentos que o passe
de conversão escreveu. A/B intercalado: 4,67 e 5,18 fps contra 2,98 (e 3,02 da `mi-k2`), +65 %. Juntar as duas barreiras do
fim de cada chamada numa só não mudou nada.

**D-037 (2026-12-05). O perfil low põe a cópia de todo buffer do título na VRAM** (`VICTORY_CARD_BUFFERS_MIN_KB=64`,
`VICTORY_CARD_BUFFERS_MB=1024`; o padrão numa placa de até 12 GB era só buffers de 16 MiB ou mais, com teto de 512 MB).
Os shaders leem essas cópias da memória da placa, e é a placa, não a CPU, que procura o que eles escreveram: a CPU fazia
snapshots de ~217 MB de cópias por quadro para isso (25 ms da thread que envia). A/B intercalado (c1 base c64 c64 base
c1): todos na VRAM 6,50 e 6,57 fps no mundo, ≥ 1 MiB 6,31 e 6,28, a base 5,15–5,56; a placa parada atrás de nós cai de
32–39 para 12–14 ms por quadro, a VRAM sobe ~70 MB. É como os outros forks rodam (fxceless `c36971b2`). Os cortes de
qualidade (render, sombras, LOD, volumétricos) não mudaram nada: o limite é a camada, não o desenho do título.

**D-036 (2026-12-05). O perfil low pula também os cinco compute da introdução** (`dc33a831d92addd1`, `6c4160eab4a573bb`,
`13dfdd3b1136e407`, `b68f0931f1f47e61`, `95988cc1e16f1d89`, além do `c3878e7eee5ae6e5`). No quadro em que são usados
pela primeira vez, uma lista do host não fecha (`0x80004005`, STATE item 47) se eles já estiverem prontos. Sem o cache do
driver quase nunca estavam (4 de 20 rodadas morreram ali); com o cache (D-035) estão, e 2 de 3 rodadas morreram ali em
05/12. Com os cinco pulados, 4 de 4 chegaram ao mundo. Fechar a lista vazia (port do nvidia `e2ace2d3`) não serve na
AMD: o `Reset` + `Close` devolve o mesmo erro (o commit foi descartado antes do push). Algum efeito fica faltando até a
causa ser achada; `-More @{VICTORY_SKIP_PIPELINES='c3878e7eee5ae6e5'}` desenha os cinco de novo.

**D-035 (2026-12-05). Agility SDK 1.618.5, não 1.620.2: com o 1.620 o driver da RX 580 não guarda cache de shaders.**
Teste de duas passadas (os mesmos pipelines, cada passada num processo novo, `.local\cache-outside.ps1`): com o 1.616.1
e o 1.618.5 o driver grava em `%LOCALAPPDATA%\AMD\DxcCache` e a segunda passada faz 30 pipelines em menos de 1 s
(mediana 4 ms, contra 70–90 ms compilando); com o 1.620.2 ele nem abre a pasta (Process Monitor), não guarda nada nas
sessões do `D3DSCache` que o runtime abre para ele, e a segunda passada custa o mesmo que a primeira. Dentro e fora do app
do agente deu igual. O 1.620.2 também não lê o que o 1.616.1 gravou. O `play.ps1` passa por cima das pastas a partir de
1.620 (`VICTORY_D3D12_AGILITY` na janela ainda escolhe qualquer uma). Os outros forks são de RDNA, cujo driver é de outro
ramo (o da Polaris é o legado), e lá o `DxcCache` aparece em uso (jaxe #179); a ReVIctory instala o 1.621.0 no Windows 10.
Ninguém mais roda em GCN, por isso ninguém viu. O 1.619.x não foi testado. Pacotes do nuget.org,
SHA-512 do NuGet e Authenticode da Microsoft conferidos, como no D-010.

**D-034 (2026-12-01). Na RX 580, nenhum pipeline usado pelo título fica recusado: grupos wave32 de várias ondas
viram uma onda de 64 por onda do console (`Pad`), rasterização conservadora sai onde a placa não tem, e o pipeline de mesh
emulado não faz blending em alvo inteiro.** Medido com `victory warm --used` (os 2 745 pipelines que as rodadas
desenharam): 407 sem pipeline do host antes, 0 depois. Os motivos, pela debug layer: 385 compute wave32 com grupo de várias
ondas ("wants wave lane count of 32 but minimum ... is 64"), 21 com rasterização conservadora, 1 alvo R8_UINT com
blending. Do abdellahgh01/VIctory-RX580 (`6873620f`, `502278d5`, `c2e2b509`); lá, sem os 385, o pós-processamento deixava a
imagem vazia. **O cache de traduções precisa da largura mínima da onda na chave** (`host_settings`): ele não é chaveado pela
versão do tradutor, e uma rodada serve traduções de builds anteriores (`VICTORY_SHADER_FRESH` desligado). Sem isso, as
mudanças do D-033 não chegavam nem ao `warm` (nem ao jogo). Regra para o próximo agente: **uma correção do tradutor que não
muda a chave só chega às rodadas depois de `victory shaders` (que sempre retraduz) ou com `VICTORY_SHADER_FRESH=1`.**
Risco: programas antes descartados passam a rodar; se algum quebrar a imagem ou travar, `VICTORY_WAVE_WIDE=0` volta.

**D-033 (2026-12-01). Na RX 580, um grupo compute wave32 de 32 threads declara `WaveSize(64)`, ligado por padrão
(`VICTORY_WAVE_WIDE=0` desliga).** A placa só roda ondas de 64 e recusa `WaveSize(32)`: na linha de base da madrugada,
385 programas compute foram recusados (`0x80070057`) e vários derrubavam 3 a 6 dispatches por quadro. Um grupo que é uma
onda inteira do console ocupa as primeiras 32 lanes de uma onda de 64; as outras não existem no grupo, então ballots,
reduções e leituras entre lanes dão o mesmo que no console. Junto: o `v_readlane_b32` dá a volta na lane (bits [4:0]
numa onda de 32), como o `v_writelane_b32` já fazia. Medido na placa: com o tradutor como para uma placa de 64, 13 dos 18
testes de GPU antes pulados na RX 580 rodam e acertam. Grupos menores que uma onda ficam recusados: o console roda as
lanes além do grupo quando o código liga a onda inteira, e no host elas não existem (uma soma de 4 lanes deu 11 na RX
580). Grupos maiores (várias ondas do console) também: é o segundo passo do fork RX580 (`6873620f`), ainda não portado.
Do abdellahgh01/VIctory-RX580 `62e02806`.

**D-032 (2026-12-01). O "no lugar" (`VICTORY_INPLACE`, `VICTORY_INPLACE_VIEW`) fica fora do perfil, e a frente "sem
cópia" para a memória de view do título fecha no Windows.** Três rodadas com o estágio 1 ligado deram 2,48, 2,74 e 2,59 fps
contra 3,16–3,5 sem ele: as janelas que iriam para a VRAM passam a ser lidas pela placa na RAM, pelo PCIe 3.0. E a memória de
view não chega ao caminho novo (0 janelas posicionadas em duas rodadas): o título mapeia o pool página a página (35 978 de
36 243 views são de uma página de 64 KiB), então quase nada é um trecho contínuo de uma seção, e juntar páginas espalhadas
num recurso contínuo exigiria mapeamento de tiles num heap aberto de endereço, que derruba a placa. Os forks de Linux fazem
isso pelo Wine, mapeando as páginas na tabela da GPU. O código fica (desligado), com a sonda e os testes na placa.
Descartado: fazer as seções do `xmem` committed, que não muda o espalhamento.

**D-031 (2026-12-01). `VICTORY_WC_NO_BACK=1` no perfil low.** O que os shaders escrevem nas cópias de memória write-combined
do título fica na placa, sem cópia de volta: a CPU do título escreve essa memória e não a lê (VKtory, `0x2404`). Lote de
2026-12-01: 3,50 e 4,23 fps no mundo sozinho, 3,42 / 4,43 / 3,50 com seções de 256 MiB, contra 3,16 da linha de base;
nenhuma perda de device. Risco: um leitor de CPU desses bytes vê dados velhos (imagem errada em algum efeito); a volta é
`-More @{VICTORY_WC_NO_BACK=''}`. Veio do nvidia (`50c15a14`), medido também no victory-amd#12.

**D-030 (2026-12-01). Seções de 256 MiB (`VICTORY_SECTION_MB=256`) no perfil low, no lugar de 16.** Quadros nos primeiros
8 min da carga: 1 210 e 1 168 com 256, contra 1 054–1 180 com 16 nas rodadas antigas e 1 070 na linha de base da noite;
64 MiB deu 1 101, e 512 (com `WC_NO_BACK`) 1 046. É o tamanho que o victory-amd#48 achou melhor numa 7900 XTX (com 64 MB
ficou ~20 % mais lento em regime). Descartados: 64 e 512.

**D-029 (2026-11-29). Dois portes do foxhound, ligados por padrão: `VICTORY_PRELUDE_POOL` e `VICTORY_ROOM_REAL`.**
O prelude de uma lista do host (allocator + lista, ~2,9 MB de RAM do driver cada, medido pelo foxhound) volta a um pool de até
256 quando a lista faz reset, em vez de ficar com ela até ela morrer: na rodada longa de 18:51 foram 13 277 preludes para 16 935
listas, com 1 219 listas vivas e +11,2 GB de bytes privados enquanto as listas eram feitas. E o teste de espaço para texturas
diz "sem espaço" quando a VRAM em uso está a 256 MB do orçamento, mesmo com espaço livre dentro dos blocos (a carga fica em 7,2
de 7,37 GB; o foxhound viu perdas de device e "out of VRAM" a 99–100 %). O código deles é quase o nosso, então o porte é pequeno
e cita a origem (readmet3xt-lab/foxhound `9e9ea82c`, GPL-3.0-or-later). Riscos: um prelude reusado antes de a GPU terminar
(só se devolve depois que toda submissão da lista rodou, a mesma condição do reset), e texturas esperando mais com a VRAM cheia.
A volta é `-More @{VICTORY_PRELUDE_POOL='0'}` ou `@{VICTORY_ROOM_REAL='0'}`. O memwatch ganhou `preludes_alive` e
`preludes_kept`.

**D-028 (2026-11-29). `VICTORY_BURY_LAG=8` no perfil low.** Com o perfil novo, o bury lag em 8 deu 1 107 e 1 089 frames
nos primeiros 8 min da carga, contra 790 e 820 com 16, sem perda de device em duas rodadas de 12 min. As listas vivas caem
pouco; o ganho vem também dos objetos soltos que deixam a memória mais cedo. Risco: perda de device por memória liberada
enquanto a GPU ainda a usa (as de 2026-11-25 foram page faults); a volta é `-More @{VICTORY_BURY_LAG='16'}`. Descartadas no
mesmo lote: seções de 2 MiB (uma lista não fechou), de 4 MiB (ganho dentro da variação) e bury lag 4 (981 frames, abaixo
do 8). Linha de base com o perfil completo e bury lag 8: 1 180 frames em 8 min.

**D-027 (2026-11-29). O passe de tela cheia do pixel shader `c3878e7eee5ae6e5` é pulado no perfil low
(`VICTORY_SKIP_PIPELINES`), até a tradução ser corrigida.** Ele trava a RX 580 (`887A0006`, sem page fault) 1 a 2 min depois
de desenhar pela primeira vez, em toda rodada que chegou nele; pulado, ou com um pixel shader mínimo no lugar, as rodadas
seguiram 9 min. Custo: o efeito desse passe falta. Só funciona no build diag, que é o que o `play.ps1` usa. Descartado:
deixar o jogo travar até a correção, porque todo teste de memória morreria nessa cena.

**D-026 (2026-11-28). `VICTORY_SEND_SPARE_MB=0` no perfil low (primeiro 256, depois 0).** A memória de envio que sobra entre submissões é
write-combined e mora na memória do PC compartilhada com a placa, que é o teto na carga (7,46 GB). No lote da madrugada,
com o draw que trava pulado, 256 MB deram 535 e 473 frames nos primeiros 8 min da carga contra 291–446 com 768, e o pico da
memória compartilhada ficou em 6,64–6,75 GB contra 7,00–7,24. Com 0 (nenhum guardado): 773 e 756 frames e pico de
6,44–6,50 GB; um controle com 768 morreu com a memória a 7,45 GB. Cada envio cria o seu buffer, mais barato que paginar. Descartados no mesmo lote: staging de 32 MB por frame (sem
efeito fora da variação) e o pool de listas fixo em 96 (esgotou a memória compartilhada aos 5,5 min).

**D-025 (2026-11-28). Rodadas em lote enquanto o usuário dorme (`scripts\batch.ps1`).** O usuário inicia o lote, e ele
roda o perfil low várias vezes seguidas, uma por entrada de `.local\batch-plan.psd1`, apertando Enter no menu
(`VICTORY_KEYS`) e fechando o jogo depois de `-Minutes`. O Claude continua sem executar o título (D-005): nunca inicia o
lote nem o `play.ps1`; só edita a lista de entradas, que o lote relê antes de cada rodada e lê como dados
(`Import-PowerShellDataFile`), aceitando apenas configurações `VICTORY_*` com valores simples. O lote para se a RX 580 entrar
em erro (o travamento das 20:16 deixou o driver fora até reiniciar) ou se o C: cair abaixo de 15 GB livres. Descartado: o
Claude rodar o jogo, pelos mesmos motivos do D-005.

**D-024 (2026-11-28). O pool de listas ociosas fica fixo em 512 no perfil low (`VICTORY_LIST_POOL_MOST=512`) e as listas
tardias (D-022) saem.** O pool encolhe quando a memória compartilhada com a placa enche, mas na carga ela fica entre 86 e 92 %
o tempo todo (as nossas cópias e o staging contam nela), e o pool vive em 32 ou 0: listas que rodaram são jogadas fora e
outras feitas no frame seguinte, com a memória privada crescendo 12–17 GB enquanto são feitas. As listas tardias tiravam a
lista do host desse pool a cada gravação e dobraram o rodízio (19 718 listas feitas em 14 min). O travamento das 20:16 e
20:53 não é do bury lag: ele voltou com 64, no mesmo draw. Risco do pool fixo: até 512 listas ociosas guardando a memória dos
seus allocators. **O pool fixo foi revertido** depois da rodada das 21:20: a memória compartilhada passou do orçamento
(7 708 de 7 463 MB) e uma lista não fechou por falta de memória (`0x8007000E`) aos 3 min. O encolhimento do pool é o que
mantém a carga viva; o rodízio é o preço. As listas tardias continuam fora.

**D-023 (2026-11-28). A memória física do título em seções de 16 MiB (`VICTORY_SECTION_MB=16`) no perfil low, portado
do ProjectLeonida/mandy.** O título pede 6,1 GiB de páginas numa chamada e as mapeia uma página de 64 KiB por vez: uma seção
com centenas de milhares de views. O que move as páginas de uma seção (o corte do working set, constante num PC de 16 GB)
percorre essa lista de views segurando o lock da seção, e na carga da rodada das 18:16 o processo gastou 9,7 s de kernel por
frame. No mandy (RTX 4060 Ti, 32 GB), 16 MiB levaram as travas de remapeamento de 43 para 9 ms por frame, e o launcher deles
liga. Veio junto, do mesmo commit do OP-lite (e5e7120), a junção de placeholders no `map` (`MEM_COALESCE_PLACEHOLDERS`): um
mapeamento sobre o corte de duas seções vira duas views, e um mapeamento posterior por cima dos placeholders que elas deixam
falhava. Os três testes do mandy passam nesta máquina. Resultado (rodada das 19:56): kernel por frame de 4–19 s para 1–3 s e page
faults de 200–700 mil para 50–160 mil no mesmo estágio da carga, que andou 2,2× mais rápido; nenhuma falha de mapeamento. Descartados do mandy: `LEONIDA_WINDOWS_BAR_MB` (o conserto deles para
16 GB precisa de Resizable BAR, que a RX 580 não tem), `LEONIDA_BATCH_SCRATCH_POOL` (já temos um pool equivalente),
`LEONIDA_COMMIT_FLOOR` (−1,6 GB por 2,5× mais uploads) e os ganhos de CPU de 0–2 ms (`REMAP_SPANS`, `PAGE_ASK`,
`RETIRE_QUEUES`).

**D-022 (2026-11-28). `VICTORY_LIST_HOST_LATE=1` no perfil low.** Com `VICTORY_THIN=1`, a lista nossa de uma gravação fica
na lista do título até o título resetá-la, e ganhava uma lista do host nova a cada envio. Essas listas do host ficavam fora
do pool de ociosas, que é o único que encolhe quando a memória compartilhada enche (670 vivas no menu, 4 a 11 ociosas). Agora
a lista nossa solta a lista do host no envio e pega uma do pool quando a próxima gravação começa. Ganho esperado: só a memória
das listas (centenas de MB), não os blocos de 32 MB do driver, que a rodada das 18:16 mostrou crescerem com os uploads.
Descartado: um limite fixo de listas nossas, porque o título decide quantas listas tem. **Revertido** pelo D-024: dobrou
as listas criadas e não baixou as vivas.

**D-021 (2026-11-28). `VICTORY_BURY_LAG=16` no perfil low.** As listas de uma submissão que rodou e os objetos
liberados esperam 64 submissões antes de serem reaproveitados ou soltos, uma proteção contra os page faults de
2026-11-25. Cada lista do host leva dois command allocators, que moram na memória do PC compartilhada com a placa. Na carga
havia ~1 700 listas vivas (824 no menu), e os blocos de memória do driver foram de 39 para 189–232 (1,2 → 5,5–6,2 GB). O
upstream já usa 16 em PCs de até 32 GB quando o modo residency está ligado. Risco: voltar a perda de device por página
liberada cedo demais; 16 submissões ainda são mais de meio frame na carga. Descartado por ora: mexer em como as listas são
guardadas, antes de ver quanto este número sozinho tira. Resultado (rodada das 18:16): as listas caíram de ~1 630 para
~1 250 na carga, sem perda de device, mas os blocos do driver não caíram (189 → 196): a hipótese das listas estava errada.
**Revertido** depois da rodada das 20:16, que acabou com a GPU travada (`887A0006`) aos 14 min, numa barreira: o ganho era
~0,2 GB e uma perda de device encerra a rodada. **Restaurado** depois da rodada das 21:32: com 64, ~1 740 listas vivas e a
memória compartilhada passou do orçamento (7 671 de 7 463 MB), e uma lista não fechou por falta de memória. O travamento
da GPU veio com 16 e com 64, num draw: não era este número.

**D-020 (2026-11-28). `VICTORY_TEXTURE_MAX=512` foi tentado no perfil low e saiu.** A rodada das 16:01 sugeria que a VRAM
cheia de texturas empurrava o resto para a memória compartilhada. Na rodada das 16:23, com 512, as texturas do host ficaram
em 3,06 GB (~180 KB cada), como antes: as do título já são pequenas. Ficou no perfil a memória de envio sem dobrar acima de
64 MB (`send.rs`), que fazia buffers de 512 MB e 1 GB. Descartado também: portar o `VICTORY_TEXTURE_SKIP_LEVELS` do
nvidia#196 (Aggjeau), que dá o mesmo efeito do limite.

**D-019 (2026-11-28). O staging das texturas usa o pool de blocos (`VICTORY_STAGING_POOL=1`), e as texturas continuam
fora dele no perfil low.** O `-LowMemory` do upstream (avatarmanz#421) põe `VICTORY_TEXTURE_POOL=0` sem medição, e o
switch desligava os dois pools juntos. Na rodada das 15:28, o staging de cada textura foi >97% dos buffers de upload
criados (12 820 buffers, 4,7 GB em 6 min). O switch novo separa o staging; na rodada das 16:01 ele trocou esses buffers
por 28 blocos de 64 MB, mas a carga travou igual (o gargalo é o volume do que a GPU guarda, ver MEASUREMENTS.md). Descartado por ora: religar o pool de texturas (blocos na VRAM),
porque a VRAM já chega a 87% e não é ela que trava a carga.

**D-018 (2026-11-28). `VICTORY_ALLOCATOR_TRIM` sai do perfil low (o código fica, desligado).** Na rodada das 13:39 ele
trocou 9086 allocators e as páginas write-combined continuaram em 11,2 GB: neste driver elas não são dos allocators.
Medir antes de mexer: o `scripts\wsmap.ps1` e o log de quem cria buffers de upload vêm primeiro.

**D-017 (2026-11-28). O GDK do usuário é extraído, não instalado, e serve só de referência.** A extração
(`msiexec /a`, o método da própria Microsoft) dá os cabeçalhos e as bibliotecas sem Gaming Services, extensões do
Visual Studio nem admin. Nada dele entra no repo (asset policy), que vai para o GitHub sob GPL: lá ficam só valores e o
seu significado, com os nossos nomes.

**D-016 (2026-11-28). As janelas na VRAM usam a memória do título como lado de CPU (`VICTORY_WINDOW_IN_TITLE`), em vez
de um anel de upload novo.** O envio já copiava os bytes de cada submissão para uma memória própria na hora de preparar,
então o lado de CPU de uma janela só servia de fonte. Apontá-lo para a memória do título tira a cópia da RAM com uma
mudança pequena e testável. Custo: páginas sobem inteiras (não há base para comparar por dword), e escritas de shader
declaradas em janelas ficam na placa. Descartado por ora: o anel de upload do plano original, que é mais código para o
mesmo efeito.

**D-015 (2026-11-28). O watchdog de 30 s do título é mantido calado no perfil low (`VICTORY_POKE=71b6331:01`).**
Ele mata o jogo quando o loop principal fica 30 s sem sinal de vida, o que a carga do mundo faz num PC de 16 GB com
paginação. Calá-lo não esconde um defeito da camada: o jogo continua carregando, só mais devagar, e o memwatch mostra o
tempo parado. O endereço vale para a imagem `b99f876b` (v1.0.2.1); outra versão do executável precisa de outro endereço.
Descartado: aumentar o tempo do watchdog patchando código do título, porque é mais invasivo e o upstream já tinha o
`VICTORY_POKE` para isso.

**D-014 (2026-11-28). Memória unificada do console: redirecionar onde os dados moram, não onde as contas
rodam.** No console, CPU e GPU usam um pool só; aqui a regra passa a ser "um lugar principal por dado": o que a
GPU lê fica na VRAM, sem cópia persistente na RAM, e o que só a CPU usa fica na RAM. O motivo: na carga do mundo (rodadas das 11:25
e 11:30), 3,3 GB de cópias para a placa ficaram na RAM, com a RAM a 94% e ~3,8 GB da VRAM livres.
Descartado: mandar contas de ponto flutuante do código x86 do título para a GPU, porque a camada não sabe o
que essas contas significam e isso seria reescrever o jogo. Os shaders já rodam na GPU. Plano em
[MEMORIA-UNIFICADA.md](MEMORIA-UNIFICADA.md), Fase 4.

**D-012 (2026-11-28). Sem compilação incremental (`CARGO_INCREMENTAL=0` no `msvc-env.ps1`).**
O `target\debug\incremental` chegou a 19,9 GB numa noite de testes (`target\debug` inteiro: 31,8 GB) e
deixou o C: com 17,7 GB livres, perto do piso de 15 GB. Sem o incremental, o `target` fica em ~12 GB de
debug + ~1 GB de diag. Custo: recompilar um crate leva um pouco mais. Se o espaço apertar de novo:
`Remove-Item -Recurse target\debug`.

**D-007 (2026-11-27). Pagefile mantido como está (32–64 GB no C:).** Limite de commit de 47,9 GB,
acima dos ≥ 40 GB que o #465 pede. Meta da Fase 4: reduzir o commit de pico para o pagefile
poder baixar. Orçamento do C:, com piso de 15 GB livres: toolchain (~1,5 GB de Rust e ~7 GB do MSVC),
`target/` com um único perfil (diag, ~8 GB), cache de shaders (~3 GB).

**D-112 (2026-12-31; provada no jogo). Os números de 16 bits passam como estão pelas vistas inteiras das tabelas** (`VICTORY_HALF_VIEWS`, ligada por
padrão; `0`: como antes). A rede que move os rostos guarda meios-números (16 bits) em vistas `R16G16B16A16_UINT`; traduzida por números de 32 bits, tudo
que ela lia dava zero, e nenhuma boca se mexia. Na placa: 0 de 64 pares chegavam, agora os 64. No jogo, a mesma fala: boca parada sem (1 de 1), boca que
se mexe com (2 de 2). De fxceless/victory-fork#927 (tippythetaidum), pelo PR 578 do Belobug (pr0vId3nce). A chave do cache olha o código
**descomprimido** de cada programa. Aberto: o custo em quadros por segundo e a roupa trocada em 2 de 12 passadas (S69). Descartado: `TRANSLATOR_VERSION`
8, que faria todos os programas serem traduzidos de novo para mudar 34.

**D-113 (2026-12-31). A pintura da roupa e da pele espera as próprias texturas** (`VICTORY_BAKE_SOURCES`, ligado; `=0` só conta; `VICTORY_BAKE_WAIT_MS`, 250). O jogo pinta
estampas, sujeira e tatuagens uma única vez, em texturas dele, e cita as fontes dentro de registros. Uma textura recém-criada só aparece na vaga quando as listas já
enviadas terminam (`VICTORY_SHOW_NEW_LATER`, que fica: sem ele a placa cai por falha de página), e até lá a vaga mostra a neutra ou outra que possa substituí-la. Na
pintura isso ficava até o fim. Agora esse desenho lê o que cita, envia antes e espera as listas anteriores. Medido em 15 aberturas alternadas: 3 a 9 pinturas erradas em
cada uma das 8 sem, 0 em cada uma das 7 com, ao custo de no máximo 114 ms por abertura. A parte de achar e enviar as texturas vem do Belobug 611 (tmart06, de
fxceless#1264); a espera é nossa.
