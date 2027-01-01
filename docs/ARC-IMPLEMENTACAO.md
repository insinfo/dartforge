# ARC no backend nativo — estado da implementação

Este documento registra o que está implementado da
[especificação do ARC com coleta de ciclos](ARC-CICLOS-ESPECIFICACAO.md), as
decisões desta etapa e o que ainda falta. A especificação continua sendo o
alvo; aqui fica só o que o código faz hoje.

## 1. Seleção

`--memory tracing|arc` (ou `--memory=`) em `aot`, `compile-native`, `run`
e `reload`. Em `run`, a opção deve preceder o arquivo; argumentos depois
dele pertencem ao programa. Cada comando parte de tracing e somente a
opção explícita seleciona ARC, mesmo com `DARTFORGE_MEMORY=arc` herdado.
A recarga com reinício transporta a seleção para o processo filho. A
opção define `DARTFORGE_MEMORY`, lida uma vez por `alvo::memoria_arc` e
transportada em `Module::memoria_arc` (programa e SDK). O padrão continua
`tracing`.

Regressão `crates/cli/tests/memory_cli.rs` consulta o modo do heap pela
ABI versionada: AOT/JIT/reload retornam 0 sem a opção e 1 com ARC explícito,
inclusive com ambiente ARC herdado e recarga com reinício. Também prende
a separação entre opção do compilador e argumento de `main`.

| Combinação | Resultado |
| --- | --- |
| `tracing` (padrão) | o coletor por rastreamento de sempre |
| `arc` no AOT e no JIT | contagem de referências com coleta de ciclos; a migração de instâncias da recarga conta pela foto (`Heap::trocar_campos`) |

O SDK compilado leva `memoria=arc_v1` na chave (`sdk_modulo::chave_do_sdk`).
O programa ARC chama `dartforge_memory_arc_nursery_v1` na entrada (no
`df.prepare_isolate` de cada isolado, ou no `dartforge_entry`): o berçário
da §7. Compilado com `DARTFORGE_ARC_NURSERY=0` (outra chave do SDK,
`arc=pure_v1`), chama `dartforge_memory_arc_v1`, o ARC puro da §6. Esses
símbolos versionados fazem a ligação com um runtime sem a ABI falhar (§24).

## 2. Primeiro desenho: RC adiado das raízes, contado nos maduros

O runtime é um só para os dois modos. O ARC liga por isolado, em tempo de
execução. Esta seção registra o primeiro desenho, que a §7 retomou como
padrão (com o envelhecimento e a escrita em linha no jovem); o ARC puro da
§6 ficou para `DARTFORGE_ARC_NURSERY=0` na compilação.

| Parte | Como funciona hoje | Arquivo |
| --- | --- | --- |
| Metadados | Tabela lateral por handle (`MetaArc`: geração, RC, estado, candidato, proteção, imortal). O cabeçalho e o layout não mudam (§18.1, decisão 4). | `crates/runtime/src/arc.rs` |
| Ocorrências | Contadas uma a uma, com multiplicidade (§18.1, decisão 2), entre objetos **velhos**. | `arc.rs`, `heap.rs` |
| Jovens | Continuam com a coleta menor de sempre. O jovem que sobrevive é **promovido** e ganha metadados (`rc=0`). As arestas que saem dele e as que os velhos lembrados têm para ele são contadas nesse momento. O jovem que morre na menor nunca toca a tabela. | `heap.rs` (`sincronizar_arc`), `espaco.rs` (`jovens_marcados`) |
| Gravação contada | `definir_campo`, `gravar_ref`, `gravar_refs` e os natives que gravam cru (`nativos_hash.rs`, `nativos_listas.rs`) contam a troca na hora: retain do novo, release do antigo. Só quando o dono é velho; o jovem não tem metadados. | `heap.rs` (`arc_trocou`), `nucleo.rs` (`arc_gravacao_crua`) |
| Gravação crua | `palavras_mut`, `campos_de_objeto` e `definir_flags` num velho tiram uma **foto** das ocorrências contadas. Na sincronização, as atuais são retidas e as da foto soltas. Até lá, as gravações contadas pulam o objeto fotografado. | `heap.rs` (`arc_foto`) |
| Código gerado | No ARC, `SetField`, o `dartforge_object_set` especializado, `CellSet` e os ajudantes de lista (`@df.list_write_ref`, `@df.list_write_data`) não gravam em linha: chamam o runtime, que conta e aplica a barreira (§18.1, decisão 6). A alocação continua em linha (o objeto nasce jovem). | `llvm/mod.rs`, `llvm/listas_ir.rs`, `llvm/caixas_ir.rs` |
| Raízes | **Adiadas**: a pilha-sombra (ou os mapas), os quadros do runtime, os globais, os literais e as demais raízes de `Heap::raizes` não contam. Elas protegem os zeros que veem na sincronização: o zero protegido fica na fila (a tabela de contagem zero). | `heap.rs`, `arc.rs` (`drenar_zeros`) |
| Morte | Só na sincronização (fim da coleta menor), nunca dentro de uma gravação: o runtime mantém o contrato de raízes do rastreamento. O descarte rompe as arestas e solta os destinos fora do conjunto (§19.4). | `arc.rs` (`descartar`) |
| Ciclos | Na completa, o ponto fixo global (§22.3): `L` é o alcance pelas raízes reais com a regra condicional dos efêmeros, e todo registrado vivo fora de `L` morre num lote só, inclusive o de RC positivo só por ciclos. A *trial deletion* lateral sem tocar o RC real (§22.1) fica para `DARTFORGE_ARC_CYCLES=always`, em toda sincronização e repetida a cada volta com morte nova. Candidatos: quem desceu a um RC positivo, quem desceu a zero e voltou a subir antes da drenagem (o autociclo `x[i] = x` depois de soltar a última ocorrência de fora) e quem uma raiz vê. As raízes não geram decremento ao sumir, então o sobrevivente protegido só por elas volta a ser candidato. | `heap.rs` (`ponto_fixo_arc`), `arc.rs` (`coletar_ciclos`, `candidatar`, `drenar_zeros`) |
| Efêmeros | Entre as completas, cada entrada contada é uma ocorrência do valor atribuída à chave no grafo: segura o valor enquanto a chave vive, mesmo com o portador já inalcançável (retenção, nunca morte antes da hora). A morte da chave rompe a entrada; a do portador a solta. No ponto fixo o portador conta: a entrada de portador fora de `L` sai da contagem antes do lote (sem isso, o ciclo valor→portador ficava vivo pela chave). | `heap.rs` (`EfemerosDoArc`, `ponto_fixo_arc`) |
| Fracas e finalizadores | As tabelas laterais esquecem os mortos na sincronização (fracas zeradas, anexos e finalizáveis disparados), em laço até não haver morte nova. | `heap.rs` (`sincronizar_arc`) |
| Reclamação | Na completa: as marcas passam a ser os vivos do RC (não a marcação por rastreamento) e a varredura completa devolve os blocos dos mortos (§19.4). Até lá o morto fica com as arestas zeradas e sem metadados. | `heap.rs` (`reclamar_arc`) |
| Ativação | Uma coleta completa por rastreamento e o registro de todo vivo, com o RC das ocorrências que chegam a ele. | `heap.rs` (`ativar_arc`) |

### 2.1 Diferenças em relação à especificação

A especificação (§20, §21.3) pede owners na HIR: cada `Ref` SSA é um token
contado, com `ArcCopy`/`ArcDrop` inseridos pelo CFG e verificados. Esta
etapa conta as arestas do heap e deixa as raízes **adiadas** (o RC adiado de
Deutsch e Bobrow, com a coleta de ciclos de Bacon e Rajan e o berçário
rastreado do *Ulterior Reference Counting*). Consequências:

* a morte acontece na sincronização (a cada coleta menor), não no último
  `release`;
* a pilha-sombra continua obrigatória no ARC: é ela que protege os zeros;
* não há verificador de ownership na HIR, porque não há tokens.

Os owners na HIR (§20) entram por cima disto. As arestas do heap continuam
contadas como estão; as raízes passam de adiadas a contadas, e a proteção dos
zeros pelas raízes vira só auditoria.

## 3. Diagnóstico

| Variável | Efeito |
| --- | --- |
| `DARTFORGE_ARC_CHECK=1` | depois de cada sincronização, nenhum objeto alcançável das raízes sem RC vivo (com o pai, a posição e os metadados no pânico) e o RC de cada vivo igual às ocorrências recontadas (§20.3, modo auditor) |
| `DARTFORGE_ARC_CYCLES=always` ou `nunca` | a *trial deletion* em toda sincronização (além do ponto fixo da completa), ou nem ela nem o ponto fixo |
| `DARTFORGE_ARC_TRACE=1` | uma linha por evento: sincronização (promovidos, lembrados, fotos), registro, retain, release, morte |
| `DARTFORGE_GC_TRACE=1` | a linha `[arc]` de cada sincronização: promovidos, contados, retains, releases, mortos pelo RC e por ciclo, rodadas, examinados, candidatos |

Uma violação do contador (release com RC zero, retain de morto, trial
negativo, auditoria divergente) é pânico `bug do ARC`, nunca erro Dart
(§19.3).

## 4. Testes

* `cargo test -p dartforge-runtime --lib arc`: o núcleo com um grafo de
  mentira (cascata, multiplicidade, ciclo isolado e com referência externa,
  ciclo que segura acíclico, construção e proteção, geração obsoleta,
  auditoria, raiz observacional) e o ARC sobre o heap real (promoção e
  release, ciclo com e sem raiz, foto de escrita crua).
* Grafos aleatórios com semente contra um oráculo independente (§26.2,
  `arc_grafos_aleatorios_*` em `heap.rs`): alocação, gravação contada e
  crua, raízes que entram e saem, fracas, efêmeros, menores e completas, com
  a auditoria do ARC em toda sincronização. O modelo calcula o alcance forte
  com o ponto fixo dos efêmeros sem olhar o heap; depois de cada coleta, o
  alcançável continua registrado e com os elementos do modelo; depois da
  completa, nenhum inalcançável continua vivo, e a fraca e o efêmero de alvo
  ou chave inalcançável estão zerados. Três modos: o padrão, a *trial
  deletion* em toda sincronização e o rastreamento (que valida o modelo).
  `DF_ARC_SEEDS=N` amplia a busca; 3000 sementes por modo passaram. A
  primeira rodada achou dois furos, corrigidos: o zero que volta a subir não
  virava candidato (o autociclo vazava), e o ciclo valor→portador de um
  efêmero ficava vivo pela chave.
* O corpus nativo com `DARTFORGE_MEMORY=arc` pelo `dartforge-differential`
  (2026-10-08, Windows x86-64, 238 programas):

  | Rodada | Resultado |
  | --- | --- |
  | `--native`, `DARTFORGE_ARC_CHECK=1` | 238/238 |
  | `--native`, `DARTFORGE_ARC_CYCLES=always`, `DARTFORGE_ARC_CHECK=1` | 238/238 |
  | `--native --gc-stress` | 238/238 |
  | `--jit-aot`, `DARTFORGE_ARC_CHECK=1` | 238/238, JIT × AOT sem divergência |
  | Depois do ponto fixo (2026-10-08): `--native` com auditoria, `--gc-stress`, `DARTFORGE_ARC_CYCLES=always` com auditoria | 238/238 nos três |

  O job `nativo-arc` do `heavy.yml` roda o corpus com a auditoria e com o
  `--gc-stress`.

## 6. ARC puro (2026-10-08): sem rastreamento do berçário

O desenho da §2 rastreava o berçário (a coleta menor achava os jovens vivos e
os promovia; as arestas do jovem entravam na promoção). Era o *Ulterior
Reference Counting*: RC nos maduros, rastreamento nos jovens. Com o ARC puro,
o padrão do modo `arc`, ninguém percorre o heap para decidir vida:

| Parte | Como funciona | Arquivo |
| --- | --- | --- |
| Gravação | Toda gravação de referência conta na hora, também num jovem (`arc_trocou`); o destino sem metadados ganha registro (RC zero) antes da primeira ocorrência. | `heap.rs` |
| Alocação em linha | O código gerado grava os campos de `AllocObject`, do contexto, da célula, do record pequeno e da closure sem passar pelo runtime: depois de cada uma, `dartforge_arc_initial(h)` conta as referências gravadas (§21.1, item 1). | `llvm/mod.rs`, `llvm/caixas_ir.rs`, `nucleo.rs` |
| Escrita crua | A foto vale para todo objeto: a drenagem conta as ocorrências de agora e solta as da foto. A vida do fotografado segue o RC. | `heap.rs` (`arc_foto`) |
| Drenagem | No lugar da coleta menor (`drenar_arc`): as raízes diretas (pilha-sombra ou mapas, quadros do runtime, globais) dão o conjunto protegido, sem seguir arestas. O jovem registrado fica; o que só uma raiz vê ganha registro (RC zero, protegido); o resto morreu sem ninguém o ver e solta as ocorrências que contou. Os zeros morrem em cascata, menos os protegidos. | `heap.rs` |
| Ciclos | Na completa, o ponto fixo da §22.3 quando há efêmeros; senão a *trial deletion* até não haver morte nova. Candidatos: quem desceu a RC positivo, o zero que voltou a subir, o jovem que sobreviveu à drenagem e quem uma raiz vê. | `heap.rs`, `arc.rs` |
| Memória | O jovem morto sai pela varredura dos jovens (sem marca); o morto pelo RC volta à faixa livre da classe um a um (`EspacoDeObjetos::soltar_morto`, com o bit de marca apagado), sem varrer páginas. | `espaco.rs` |

`DARTFORGE_ARC_NURSERY=1` volta ao desenho da §2 (para comparar). Desde
2026-10-27 o padrão é o berçário da §7, e o ARC puro é escolha de compilação.

Validação (Windows x86-64): os grafos aleatórios da §4 nos três modos (3000
sementes cada); o corpus nativo com a auditoria (238/238), com
`--gc-stress` (238/238), com `DARTFORGE_ARC_CYCLES=always` e a auditoria
(238/238) e no JIT × AOT (238/238 idênticos); `dart:io` 127/130 (as duas
do ambiente desta máquina, `02` e `03`, e o `91`, que estoura os 5 s com
quatro tarefas em paralelo). O `--gc-stress` achou o caminho que faltava: o
record pequeno alocado em linha não contava os campos.

**Custo atual.** O `corpus/native/91` (strings grandes) leva 3,2 s no ARC puro
contra 1,1 s no rastreamento: 3,1 milhões de objetos mortos pelo RC, cada um
passando pela tabela de metadados (um `HashMap` por handle) várias vezes, e
1,1 milhão de candidatos a ciclo (quase todos strings). As otimizações, em
ordem de ganho esperado:

1. os metadados num índice por página e bloco (§19.1), sem hash;
2. o filtro de tipos acíclicos (§32): string, caixa e lista de escalares nunca
   são candidatas;
3. `retain`/`release` em linha no código gerado, sobre o índice;
4. os donos na HIR (§20), que tiram contagens redundantes e a olhada nas
   raízes da drenagem.

**Otimizações feitas (2026-10-08, à noite)**, escolhidas pelo tempo por fase da
drenagem que o rastro passou a mostrar (`DARTFORGE_GC_TRACE=1`: `fases=`
raízes/fotos/jovens das raízes/efêmeros/decisão dos jovens/soltura dos jovens
mortos/raízes candidatas/zeros e ciclos/memória, e `laco=` zeros/ciclos/ponto
fixo/tabelas, em µs; `zeros_vistos=` e `adiados=` contam a fila de zeros):

* **Os adiados uma vez por coleta.** O objeto de RC zero que uma raiz segura
  voltava à fila de zeros a cada passada, e entrava de novo a cada vez que o
  RC voltava a zero: no `json`, 557 milhões de entradas examinadas para 19,7
  milhões de mortes. Agora fica numa lista própria, uma entrada por objeto
  (`MetaArc::adiado`), que volta à fila no começo de cada coleta
  (`retomar_adiados`): 30 milhões de entradas, e as drenagens do `json` de
  17,6 s para 5,8 s.
* **Os metadados por página** (§19.1): a tabela acha a página pelo número dela
  num mapa radix e o metadado pelo índice do bloco, com a geometria que o heap
  informa no registro (`Geometria`, `registrar_vivo_em`); o `HashMap` fica só
  para os handles sem página (os testes, a imagem).
* **O descarte de um objeto só** (a cascata) sem montar conjunto nem vetor
  novos; **as tabelas laterais** perdem os mortos por um predicado (o objeto
  do espaço sem metadados morreu nesta drenagem) em vez de um conjunto com os
  milhões de mortos da rodada; **os efêmeros** não custam hash por morte quando
  não há nenhum contado; **o objeto `BRUTO`** não vira candidato a ciclo.

Medida (`bench/performance` em produção, preso a um núcleo P, ARC/A0): **2,81 →
2,13** de média geométrica. `json` 4,1–8,4× → 2,2–3,7×; `lista_objetos` 6,5× →
3,8×; `lista_ligada` 19,9× → 8,8×; `arvores` 17× → 15×; numérico, chamadas e
listas 0,8–1,1×. Corpus 238/238 com auditoria e `--gc-stress`, com ciclos em
toda drenagem e no JIT; os grafos aleatórios (3000 sementes × 3 modos)
seguem verdes.

O que ainda pesa, pela mesma medida (`objetos_escapam`): a decisão dos jovens
(~1 s em 377 drenagens, ~40 ns por jovem: consulta, marca, revisão e
candidatura de cada um), a cascata dos zeros (~130 ns por morte: dois
percursos do corpo, um `soltar` por aresta) e a soltura física um a um.

**Registro dos jovens pelas raízes (2026-10-09).** Na drenagem pura, o passo
que registra os jovens protegidos diretamente percorre o conjunto das raízes,
confere o estado `JOVEM` e só registra quem ainda não tem metadados. Antes
esse passo consultava os metadados de todos os jovens entregues, para depois
verificar se estavam nas raízes. A decisão de vida de todos os jovens continua
no passo seguinte; objetos velhos e estáticos não são registrados novamente.
O teste dirigido confere jovem protegido de RC zero, jovem inalcançável e
preservação da geração do velho. Os grafos aleatórios passaram com 3.000
sementes em cada um dos três modos (ARC, ciclos sempre e rastreamento).

Medida dirigida (`objetos_escapam`, produção ARC, cinco execuções alternadas
antes/depois, afinidade `0x4`; mediana das cinco rodadas após o aquecimento em
cada execução, depois mediana das execuções):

| núcleo | antes (ms) | depois (ms) | depois/antes |
| --- | ---: | ---: | ---: |
| `arvores` | 888,131 | 865,112 | 0,974 |
| `lista_ligada` | 179,882 | 172,090 | 0,957 |

Os resultados foram idênticos em todas as execuções (`3156655` e
`499999500000`). Os executáveis têm SHA-256 começando em `2c9c3458e97d`
(antes) e `219f7ac7a2e9` (depois). Uma execução adicional com rastro em cada
versão, fora da medição de vazão, teve as mesmas 382 drenagens e 24.928.308
jovens: a fase de jovens das raízes (inclui montar o vetor dos jovens) caiu
de 535.255 para 207.153 µs acumulados. A suíte completa do runtime passou
108 testes, com três microbenchmarks ignorados. Esta medida dirigida não
atualiza a média geométrica do benchmark inteiro nem prova o corpus nativo.

**Índice de metadados sem divisão (2026-10-09).** Cada página prepara o
inverso da parte ímpar do tamanho do bloco, módulo 2⁶⁴, e o número de bits
da potência de dois retirada. A consulta multiplica o deslocamento pelo
inverso e roda esses bits para a direita: só um início exato de bloco
produz índice menor que `blocos`. A extensão da geometria precisa caber em
u64, para que um índice aceito não represente um produto que transbordou.
Na reutilização de página para outra classe, os fatores são recalculados.

Verificação: todos os bytes de uma página em cada uma das 88 classes de
tamanho contra um oráculo pela divisão original, tamanhos grandes até o
limite de u64 e troca de geometria da página. A suíte do runtime passou
112 testes (inclui o exemplo de API), com três microbenchmarks ignorados;
os grafos aleatórios passaram 3.000 sementes em cada um dos três modos.
Medição isolada do módulo real (`bench/arc/metadata.rs`, `rustc -O`, oito
páginas de 1.024 blocos, dez milhões de pares retain/release e consultas por
rodada, sem alocar nem coletar, RC permanece um): cinco execuções alternadas
no núcleo P, mediana das rodadas após a primeira e depois das execuções.
115,678 → 100,900 ms; repetição independente: 115,591 → 100,553 ms (−13%).
Houve rodadas com forte variação de tempo em ambas as versões; todos
os dados entraram nas medianas. Isso mede o acesso aos metadados, não o ARC
inteiro.

Na medida dirigida de produção de `objetos_escapam` (mesmo protocolo, sem
rastro): árvores 698,022 → 683,622 ms; lista ligada 141,285 → 139,065 ms.
O ganho de cerca de 2% é pequeno diante da dispersão; não prova ganho na
média completa. Resultados iguais em todas as execuções; SHA-256 dos
executáveis começando em `0b8b24aa282f` e `45f607ffcd23`. A execução com
rastro manteve 382 drenagens e 24.928.308 jovens em ambas as versões.

### 6.1 Comparação completa auditável (2026-10-09)

O benchmark inteiro, depois das mudanças de raízes e índice, teve ARC/A0
**2,107**, com árvores **14,65×** e lista ligada **7,63×**. São 32 núcleos,
sete execuções alternadas no núcleo P, produção/LTO, Dart 3.6.2 AOT como
referência. A1/A0 0,983, B0/A0 0,959, B1/A0 0,950 e A0/Dart 1,260.
Todos os resultados iguais em todas as 378 execuções, sem processo falho
nem núcleo ausente. [Protocolo, dados brutos e hashes dos executáveis](../bench/results/2026-10-09-modos-windows/README.md).

A primeira rodada, com os mesmos executáveis mas sem registro das amostras
brutas, deu ARC/A0 2,120. Ambas ficam perto dos 2,13 anteriores: o ganho
isolado de 13% na consulta de metadados não prova ganho relevante no
benchmark inteiro. O objetivo de aproximar o ARC de A0 continua pendente.

### 6.2 Faixas vizinhas na lista livre (2026-10-09)

`EspacoDeObjetos::soltar_faixa` junta intervalos contíguos na ponta da lista
livre, inclusive quando a faixa nova liga duas já devolvidas. A classe e a
página precisam ser iguais; não percorre os demais livres. O reabastecimento
da TLAB pode então entregar vários blocos de um trecho, em vez de um bloco
por passagem pelo runtime. O caminho de quarentena continua devolvendo
apenas os blocos que saíram do anel.

Testes dirigidos de ordem crescente/decrescente/ponte, preservação de bloco
vivo e quarentena; suíte completa do runtime: 115 testes passaram, três
microbenchmarks ignorados. Grafos aleatórios: 3.000 sementes por modo.
Em duas medidas dirigidas independentes, ARC caiu 4–5% em árvores e
7,5–8,8% em lista ligada; A0 variou cerca de ±3% e −2,3% a 0% nos mesmos
núcleos. [Amostras, hashes e protocolo](../bench/results/2026-10-09-arc-faixas/README.md).
São dois núcleos do benchmark. Na rodada completa posterior, ARC/A0 foi
**2,108**, contra 2,107 da anterior: não há ganho demonstrado na média.
A1/A0 0,991, B0/A0 0,969, B1/A0 0,952, A0/Dart 1,270; todas as 378
execuções válidas e iguais. [Dados da rodada completa](../bench/results/2026-10-09-modos-faixas-windows/README.md).
A validação do corpus nativo desta mudança continua pendente no CI.

### 6.3 Quadros proprietários explícitos (2026-10-09)

`Heap::push_frame_proprietario` abre slots contados: `set_root` retém a
cópia antes de soltar a referência anterior; `root` conta cada ocorrência
adicionada e `pop_frame` solta todas. A ativação do ARC e a promoção dos
jovens reconstroem essas ocorrências com multiplicidade. A auditoria recebe
os slots proprietários; o percurso de alcance visita ambos os tipos.

Os quadros existentes continuam observacionais, inclusive os usados pelo
código gerado. A distinção é explícita por quadro, como exige §21.3; ainda
falta migrar os owners temporários de Rust, fornecer movimento de resultados
owned e integrar a HIR. Isso não conclui o contrato de ownership.

Três testes dirigidos cobrem cópias, substituição, mesma referência, Smi,
ativação tardia, promoção, raízes observacionais e ciclos com arestas fortes,
nos modos puro e berçário. Suíte release do runtime: 105 aprovados, zero
falhas, três microbenchmarks ignorados. Exemplo público aprovado em doctest.
O CI nativo `37908897460` antecede esta mudança; não a valida.

`Heap::mover_raiz` transfere uma ocorrência entre slots proprietários e
zera a origem, sem `retain`; o conteúdo substituído é soltado. Quando ambos
os slots continham o mesmo handle, uma das duas ocorrências é consumida.
Mover o slot para ele próprio é identidade. A validação das categorias e
dos índices precede qualquer alteração. A operação permite transferir um
resultado do quadro chamado ao chamador antes de fechar o primeiro; ainda
não adota um token owned externo aos slots nem altera a ABI do código gerado.
Teste de transferência, alias e substituição aprovado em debug/release;
rejeição de destino observacional aprovada em debug, preservando o owner.
Suíte debug completa: 107 aprovados, três microbenchmarks ignorados; exemplo
de movimento aprovado em doctest.

O auxiliar de construção de células, contextos, closures e records em
`caixas.rs` agora guarda cópias proprietárias dos argumentos. O quadro
temporário de `asFunction` em `ffi.rs` também conta o ambiente até a closure
guardar a aresta forte. Esses caminhos não executam Dart entre abrir e fechar
o quadro. Teste dirigido com coleta forçada verifica a passagem da proteção
para a aresta da closure, a contagem e a liberação nos modos puro e berçário.
Suítes completas debug/release: 108 aprovados, zero falhas, três microbenchmarks
ignorados. Os demais quadros Rust ainda exigem migração e revisão das saídas.

`lista_com_raizes` também usa slots proprietários. Seus chamadores publicam
os resultados sem safepoint entre o fechamento do quadro e a gravação da
aresta; o owner temporário não substitui essa publicação. Teste dirigido
força crescimento de lista compacta, descompactação de `i64::MAX` e caixa
double com coleta antes de cada alocação, nos modos puro e berçário. Confere
valores, ausência de quadros residuais, RC das caixas e morte da cadeia ao
soltar o owner externo. Suítes debug/release: 109 aprovados, três microbenchmarks
ignorados. A rodada remota `37915929494` antecede esta migração das listas.

Visões tipadas e `dart_lista_fixa` (resultados de I/O) também mantêm cópias
proprietárias durante a alocação. O quadro só fecha depois de gravar as arestas
da visão ou da lista, de modo que os argumentos continuem contados até a
publicação. Testes com coleta forçada cobrem visão de visão (a base interna
sobrevive à visão intermediária) e duas ocorrências do mesmo texto num
resultado de I/O, incluindo liberação ao sair o último owner. Suítes debug/release:
111 aprovados, três microbenchmarks ignorados. A rodada remota atual também
antecede estas migrações.

A montagem `dartforge_record_new` e a concatenação `List.+` também usam
quadros proprietários para argumentos e caixas temporárias. Os resultados
são devolvidos sem coleta depois de soltar o quadro. Testes sobre as funções
da ABI, com coleta forçada, cobrem aliases repetidos num record e concatenação
de formas int/double, valores encaixotados e liberação das entradas e da
cadeia de saída. Suítes debug/release: 113 aprovados, três microbenchmarks ignorados.
Os três testes ABI de owners (I/O, record e concatenação) também passaram
com `DARTFORGE_ARC_CHECK=1`, auditando RC nas coletas.
O corpus remoto atual ainda não contém estas migrações.

O quadro dos nós em `materializar` (mensagens entre isolados) agora conta
owners durante a alocação, ligação de arestas e reconstrução de índices.
O retorno não introduz safepoint depois de fechar o quadro. Teste dirigido
monta dois nós cíclicos com duas referências ao mesmo filho, coleta durante
a construção e verifica preservação e morte do ciclo depois da última raiz.
Passou com auditoria RC no modo puro; os quatro testes ABI de owners também
passaram com `DARTFORGE_ARC_CHECK=1` e `DARTFORGE_ARC_NURSERY=1`.
Isso cobre os nós temporários; os owners da fila de mensagens e sua
transferência ao despacho continuam pendentes (§21.3/§23.2).
Suíte release completa: 114 aprovados, três microbenchmarks ignorados.

Globais e slots de exceção/rastro agora são owners persistentes. Os setters
retêm antes de soltar; `mover_raiz_global` transfere a ocorrência, soltando
o destino anterior (inclusive alias), e mover para o mesmo endereço não
altera RC. A ativação, promoção e auditoria incluem esses slots com
multiplicidade. Testes cobrem aliases, troca por outro objeto/Smi, remoção
repetida, movimento e ativação com slots abertos no tracing. Suítes
debug/release: 116 aprovados, três microbenchmarks ignorados. Literais,
tabelas canônicas, eventos e filas ainda exigem seus contratos de owners.
O código gerado ainda não fornece a ABI owned/borrowed completa.
Doctests do runtime: oito aprovados, incluindo os quatro métodos persistentes.

As tabelas de literais, tear-offs de topo e singletons enum contam um owner
por entrada. Repetir o registro do mesmo handle não retém novamente; trocar
uma entrada solta o owner anterior. A ativação, promoção e auditoria incluem
essas entradas com multiplicidade. A construção do enum também usa quadro
proprietário para o nome temporário. Teste dirigido cobre registros repetidos,
promoção, substituição e morte do tear-off que perdeu sua entrada, nos modos
puro e berçário. `permanentes` é índice de identidade, não raiz adicional:
o percurso de raízes e a purga desse índice permitem reclamar a entrada
substituída quando perde seus owners. Release: 117 aprovados, três
microbenchmarks ignorados. Doctests: 11 aprovados.
Filas, eventos e demais tabelas persistentes continuam pendentes.

Eventos únicos transferem agora o owner global da fila para um slot ativo
(`mover_global_para_slot`) antes de chamar Dart, sem `retain`. O slot é
soltado depois que a porta retorna, inclusive com exceção pendente. Timers
periódicos mantêm seu owner persistente e fazem uma cópia ativa para a chamada;
cancelar o timer dentro do callback não invalida o borrow ativo. Dois testes
com auditoria RC forçam coleta dentro do callback, incluindo cancelamento
reentrante, e verificam a liberação depois do retorno. A ABI owned/borrowed
do callback gerado e os owners das mensagens ainda estão pendentes.
Testes dirigidos aprovados nos modos puro e berçário com auditoria;
suíte release: 119 aprovados, três microbenchmarks ignorados. Doctest da
transferência global → slot aprovado.

Um terceiro teste do callback simula retorno com exceção pendente: coleta
durante a chamada, verifica que a pendência continua viva após soltar o slot
ativo e confirma morte depois de `dartforge_exception_clear`. Aprovado em
debug/release e nos modos puro/berçário com auditoria. Suíte debug completa:
120 aprovados, três microbenchmarks ignorados. O teste não executa um
desenrolamento LLVM por tabelas; essa integração continua pendente.

A regressão de `ValG::Mesmo` foi reproduzida: uma string enviada para uma
porta do mesmo isolado morria ao sair o owner do emissor, ainda na fila.
Mensagens normais agora retêm um token por ocorrência compartilhada, numa
tabela própria do heap destinatário. Alcance, ativação, promoção e auditoria
incluem essa tabela. O despacho solta os tokens depois de publicar o valor
materializado; porta fechada, despachante ausente e encerramento das portas
soltam as ocorrências descartadas. IDs crescem sem reutilização ou wrap.
Mensagens copiadas entre isolados não carregam esses tokens; handles `Mesmo`
precisam pertencer ao isolado atual e ao destinatário.

Testes sobre o envio real cobrem sobrevivência da string na fila, descarte e
dois aliases passados ao despacho com coleta dentro do callback. Aprovados
com auditoria nos modos puro e berçário. As mensagens de controle, o término
concorrente e a ABI completa de callbacks continuam exigindo validação própria.
Suíte release: 122 aprovados, três microbenchmarks ignorados.

O fechamento de todas as portas do isolado foi testado com duas mensagens
pendentes compartilhando uma string: a fila é drenada e ambas as ocorrências
são soltadas. Aprovado com auditoria nos modos puro e berçário. O contador
de raízes percorridas pelo tracing inclui a tabela de owners de mensagens;
teste de duas ocorrências, uma e nenhuma confere os números e a liberação.
Isso não cobre uma postagem concorrente à terminação do isolado.
Suíte release atual: 124 aprovados, três microbenchmarks ignorados.

O encerramento marca `Filas::encerrada` sob o mutex usado para publicar e
drena mensagens normais e de controle. Um remetente que obteve o `Arc` da
fila antes de sua retirada do registro não pode publicar depois dessa marca.
Na publicação normal, a admissão precede a leitura dos handles e a criação
dos tokens, sob o mesmo mutex. A retenção não coleta nem chama Dart. Teste com
barreira entre duas threads força publicação por clone antigo depois do
fechamento; aprovado em debug. Suíte release: 125 aprovados, três
microbenchmarks ignorados. A validação remota desta mudança ainda está pendente.

Uma fila já encerrada descarta o grafo sem consultar handles compartilhados,
que podem já ter morrido após o fechamento. Teste com handle comprovadamente
coletado aprovado em debug; a rejeição não tenta registrar ou reter esse handle.
Suíte release: 126 aprovados, três microbenchmarks ignorados. Os seis testes
de materialização passaram também com auditoria ARC e berçário habilitados.

O tratamento de controle usa um quadro proprietário para a mensagem
materializada até o retorno do handler. Os caminhos nativos de envio OOB
copiam com `compartilhar=false`: o grafo portátil não depende de handles
`Mesmo` enquanto aguarda. Teste posta uma string na fila real de controle,
coleta o original, materializa e coleta durante o tratamento, depois confere
a liberação ao retornar. Aprovado com auditoria nos modos puro e berçário.
Isso não valida ainda todos os comandos OOB nem o desenrolamento LLVM.
Suíte release: 127 testes unitários aprovados, três microbenchmarks ignorados;
13 testes de integração e 12 doctests aprovados.

O relato de erro não tratado copia erro e rastro para slots proprietários
antes de limpar a pendência. O quadro permanece durante a chamada Dart que
descreve o erro, o fallback e o envio aos ouvintes; a descrição bem-sucedida
recebe um terceiro slot. O retorno com nova exceção não consulta o valor
de resultado da chamada. Todos os slots são soltados ao retornar do relato.
Teste do protocolo captura a exceção pela ABI, força coleta após o clear e
com diagnóstico alias do erro, depois verifica que erro e rastro morreram
ao fechar o quadro. Não substitui a validação nativa do handler nem LSDA.
Auditoria puro/berçário aprovada. Suíte release: 128 unitários, 13 testes de
integração e 12 doctests aprovados; três microbenchmarks ignorados.

Na entrada de um isolado criado, entrada e argumento materializados ficam
em slots proprietários durante a mensagem de pronto e a chamada de entrada.
O resultado de pronto recebe outro slot antes de ser copiado para envio.
Uma exceção na produção dessa mensagem impede a chamada de entrada e a
leitura do resultado excepcional. Ao retornar, os slots são soltados;
a exceção pendente mantém seu próprio owner. Os testes do protocolo forçam
coleta durante a entrada e verificam a liberação normal e com pendência.
Não substituem o corpus nativo de spawn nem o desenrolamento por tabelas.
Ambos aprovados com auditoria puro/berçário. Release: 130 unitários,
13 testes de integração e 12 doctests aprovados; três microbenchmarks ignorados.
A conferência de fonte única AOT/JIT passou após recompilar com fontes estáveis.

O callback de finalização passa pelo mesmo quadro proprietário ativo dos
eventos. A fila ainda o protege como raiz observacional; o owner ativo
permanece se o encerramento reentrante limpar essa fila. Teste pelo laço real
limpa a fila dentro do callback, coleta e confirma a sobrevivência da closure,
depois sua liberação ao retornar. Auditoria puro/berçário aprovada.
Owners da fila de finalizações e dos anexos condicionais continuam pendentes;
isso não valida o protocolo inteiro de `Finalizer`/`NativeFinalizer` (§22).
Release: 131 unitários, 13 de integração e 12 doctests aprovados;
três microbenchmarks ignorados, incluindo conferência de fonte única AOT/JIT.

A fila de finalizações passa a contar cada ocorrência como owner. Nos
coletores com o estado ARC retirado do heap, a publicação retém pelo estado
local; na menor por tracing, retém ações já registradas e a sincronização
reconstrói ocorrências das promovidas. A ativação ARC também inclui a fila.
Consumo e encerramento soltam cada entrada, preservando aliases. O teste de
anexo real exige RC 2 com owner externo e fila, RC 1 após retirar o externo,
e morte depois de consumir a entrada; cobre puro/berçário e menor/completa.
Os owners condicionais dos anexos permanecem pendentes, assim como a
validação nativa completa e os casos excepcionais de callbacks.
Release final com fontes estáveis: 133 unitários, 13 de integração e 12
doctests aprovados; três microbenchmarks ignorados. Fonte única AOT/JIT aprovada.

Os anexos Dart passam a ser arestas laterais do dono para a ação, sem raiz
global do dono ou da ação. Os percursos fortes ARC incluem essas ocorrências;
o tracing as segue tanto na marcação como nos velhos lembrados da menor.
Anexar usa retenção/barreira; desanexar e encerrar removem a ocorrência.
O descarte ARC rompe a aresta e cancela os anexos do dono, sem segundo débito.
Quando só o alvo morre, a ação passa à fila antes de soltar a aresta registrada.
Quando dono e alvo morrem juntos, a ação Dart não é enfileirada.
O teste do ciclo reproduzido passa em tracing, berçário e puro. Há cobertura
de dono velho/ação jovem e de ação que captura o alvo, sem forçar finalização
prematura. O índice atual ainda percorre a tabela lateral; faltam identidades
fracas com geração, estados explícitos do registro e validação nativa completa.
Release: 135 unitários, 13 de integração e 12 doctests aprovados, três
microbenchmarks ignorados. Fonte única AOT/JIT aprovada. O verificador separado
de barreira da menor ainda precisa seguir arestas laterais na sua travessia.

O verificador separado da coleta menor agora usa o percurso de referências
fortes e segue as arestas laterais de finalizadores. O teste de sabotagem
publica um anexo sem barreira e exige o diagnóstico de jovem alcançável
sem marca; o teste positivo exige sobrevivência com a barreira correta e
liberação depois de retirar o dono. Isso confere o mecanismo no tracing,
sem substituir a validação completa de identidades fracas e transições.
Release: 137 unitários, 13 de integração e 12 doctests aprovados; três
microbenchmarks ignorados. Fonte única AOT/JIT aprovada.

O dono fraco de uma obrigação nativa é invalidado ao morrer, antes da
reclamação do bloco, nos três caminhos de coleta. O registro continua com
callback/token C enquanto o alvo vive; um wrapper novo no mesmo endereço
não pode desanexá-lo. Teste exige reutilização física do endereço e confere
execução única ao morrer o alvo, em tracing, berçário e puro. A identidade
zero invalidada não é aceita como dono de desanexação.
Isso não implementa ainda a representação geral de identidades com geração,
os estados explícitos do registro ou a retenção do módulo de código nativo.
Release: 138 unitários, 13 de integração e 12 doctests aprovados;
três microbenchmarks ignorados. Fonte única AOT/JIT aprovada.

O filtro de candidatos a ciclo pelo corpo `BRUTO` passa a respeitar uma
indicação conservadora de arestas laterais nos metadados. Ela é restaurada
na ativação/promoção e na drenagem, incluindo anexos Dart e chaves com arestas
de ephemerons contadas. Uma vez marcada, permanece até o próximo registro
da identidade; remover a última aresta pode deixar um candidato excedente,
sem excluir um ciclo possível. O teste força filtro sem referências,
exige coleta do ciclo lateral e confere reset no registro seguinte.
O metadado continua com 24 bytes; desempenho ainda precisa ser medido.
Release: 139 unitários, 13 de integração e 12 doctests aprovados;
três microbenchmarks ignorados. Fonte única AOT/JIT aprovada.

As arestas de anexos Dart são indexadas por dono, com uma posição por
ocorrência. Marcações, velhos lembrados, percursos fortes ARC e indicações
de candidatos consultam esse índice. Remoções reconstruem as posições antes
do próximo percurso, inclusive entre rodadas internas da coleta; encerramento
limpa o índice. A tabela de anexos fica encapsulada no heap para impedir
publicação que desatualize o índice. O teste de sabotagem de barreira mantém
o índice válido e omite só a barreira que pretende verificar.
Teste de aliases em dois donos retira uma posição intermediária, confere
os percursos restantes e RC 3 → 2 → 1 → morte, nos dois modos ARC.
O ganho de desempenho ainda não foi medido; as remoções continuam percorrendo
a tabela de registros, e identidades com geração/estados explícitos seguem pendentes.
Release: 140 unitários, 13 de integração e 12 doctests aprovados;
três microbenchmarks ignorados. Fonte única AOT/JIT aprovada.

O descarte ARC consulta o índice antes de cancelar anexos do dono. Objetos
sem entradas Dart não varrem nem reconstroem a tabela de anexos. O caminho
de dono com entradas preserva o débito por ocorrência e a reconstrução;
as obrigações nativas continuam sob seu protocolo próprio. Não há medida
de ganho desta consulta no benchmark completo.
Release: 140 unitários, 13 de integração e 12 doctests aprovados;
três microbenchmarks ignorados. Fonte única AOT/JIT aprovada.

## 7. Berçário como padrão (2026-10-27)

O desenho da §2 voltou a ser o padrão do modo `arc`, preparado ou não
(`dartforge_memory_arc_nursery_v1`), depois de corrigido e acelerado
(RELATORIO-PRONTIDAO-PRODUCAO.md, seção de 2026-10-27 sobre o berçário):

| Parte | Como funciona | Arquivo |
| --- | --- | --- |
| Jovem sem contagem | Nenhum caminho registra um jovem: o slot dono (global, token de código, quadro dono, tabela canônica) só conta destino já registrado. A promoção conta as ocorrências dos donos que ainda o seguram. | `heap.rs` (`arc_swap_owning_root`, `sync_arc`) |
| Velho → jovem | A varredura de cartões da coleta menor registra as referências dos lembrados para jovens; a promoção conta as de alvo promovido (sem reler o lembrado inteiro). | `heap.rs` (`old_to_young`) |
| Envelhecimento | O jovem alcançado sobrevive uma vez sem contagem e só a menor seguinte o promove (a completa não envelhece). Os velhos que um sobrevivente referencia ficam protegidos como alvos de raiz até ele ser promovido ou morrer. | `heap.rs` (`promotion_data`), `space.rs` (`young_marked`) |
| Escrita em linha | O código não preparado (`Module::arc_nursery_writes`) grava em linha no objeto novo e, depois de testar o estado, no jovem (sem barreira); só o dono velho vai ao runtime, que conta a troca. Listas idem (`@df.list_*` com a divisão). Por isso o ARC puro passou a ser escolha de compilação. | `llvm/mod.rs`, `llvm/ir_lists.rs`, `lower/lists.rs` |
| Código preparado | Os tokens de código são raízes da coleta menor e donos contados na promoção; o código preparado não muda. | `heap.rs` |
| Ponto fixo | O alcance da completa marca o mapa de bits em vez de um conjunto por hash; as arestas percorridas espaçam as completas sob `--gc-stress`. | `heap.rs` (`mark_reachable`) |

## 8. ARC preparado: o ARC real com morte imediata e o modo rápido (2026-10-28)

O ARC preparado (`DARTFORGE_ARC_PREPARED=1`, os donos na HIR da §20) passou a ter
dois regimes de execução. O padrão é o **ARC real**: tokens exatos, toda
referência contada desde a primeira gravação, e o objeto morre na liberação que
leva a contagem a zero. O outro, opcional, é o **modo rápido sem morte imediata**
(`DARTFORGE_ARC_TOKENS=virtual`): os mesmos corpos preparados e verificados, sem
custo de token em execução, com a morte na sincronização como no ARC simples.

| Compilação | Regime | Entrada do isolado |
| --- | --- | --- |
| `--memory arc` | ARC simples (berçário, §7) | `dartforge_memory_arc_nursery_v1` |
| `DARTFORGE_ARC_PREPARED=1` | ARC real: tokens exatos, ARC puro, morte imediata | `dartforge_memory_arc_prompt_v1` |
| `DARTFORGE_ARC_PREPARED=1 DARTFORGE_ARC_TOKENS=virtual` | modo rápido: tokens virtuais sobre o berçário | `…_nursery_v1` e `dartforge_arc_virtual_tokens_v1` |
| `DARTFORGE_ARC_PREPARED=1 DARTFORGE_ARC_PROMPT=0` | o preparado anterior: tokens exatos sobre o berçário | `…_nursery_v1` |
| `DARTFORGE_ARC_AUDITED_ABI=1` (com qualquer preparado) | toda leitura e escrita de campo pela ABI auditada | — |

As variáveis entram na chave do SDK compilado (`arc=prompt_v1`,
`arc_tokens=virtual_v1`, `arc_abi=audited_v1`).

### 8.1 Quando um objeto é liberado

| Regime | Morte lógica (fracas nulas, finalizador na fila, filhos soltos) | Memória devolvida |
| --- | --- | --- |
| tracing | coleta (menor ou completa) que não o alcança | a varredura |
| ARC simples, modo rápido, preparado com `DARTFORGE_ARC_PROMPT=0` | jovem: a coleta menor que não o alcança; velho: a sincronização (fim da coleta menor) depois que a contagem chega a zero e nenhuma raiz o vê | a varredura dos jovens / a sincronização |
| ARC real | **no ponto de assentamento** depois da liberação que zera a contagem: a própria liberação de token do código (`dartforge_arc_release`), o fim das escritas de campo e de lista da ABI, o fechamento de escopo nativo e as leituras que observam a morte (`WeakReference.target`, `Expando`); a cascata segue na mesma chamada por uma fila iterativa | a drenagem seguinte (a coleta disparada pela alocação) |
| ARC real, ciclo | a rodada de ciclos da coleta completa (*trial deletion*, §22) | a mesma coleta |

No ARC real, uma raiz observacional do runtime (o quadro não proprietário de um
nativo que chama Dart, as raízes de rascunho) ainda protege um zero: ele espera
até o quadro fechar e o próximo assentamento. A pilha-sombra do código gerado
**não** é raiz no ARC real (`Heap::root_list`): os tokens possuem o que ela
guarda, e uma posição dela pode manter o handle de um objeto que já morreu na
liberação. Os testes `heap::prompt_death_tests` provam a morte sem coleta entre a
última liberação e a observação: token local, campo, posição de lista, cascata,
finalizador, adiamento pelo quadro de um nativo e o ciclo que espera o coletor. O
programa de aceitação (local, campo, lista, valor de mapa, closure capturada e
cascata, cada um observado por `WeakReference` logo depois da última referência
sumir) dá a morte imediata em todos no ARC real e em nenhum no ARC simples.

### 8.2 Como funciona o ARC real

| Parte | Como funciona | Arquivo |
| --- | --- | --- |
| Contagem | O ARC puro da §6: toda gravação de referência conta na hora, também num jovem; o destino sem metadados é registrado antes da primeira ocorrência. | `heap.rs` |
| Tokens | Exatos: o retain do código conta mais uma ocorrência (sem o inventário por `HashMap` de antes; o registro do objeto novo já sai com RC 1, uma inserção na tabela). Com `DARTFORGE_ARC_CHECK=1` o inventário volta, para a auditoria recontar cada token. Mover um token para um slot ou global transfere a contagem. | `heap.rs` (`retain_code_owner`, `code_inventory`) |
| Contagem em linha | Cada página do espaço publica nas duas primeiras palavras da cabeça (bits do mapa de marcas que cobrem a própria cabeça, nunca marcados) o endereço do vetor de metadados por bloco e `tamanho \| blocos << 32`; cada `MetaArc` tem layout C de 32 bytes com o RC primeiro e os bytes presente/estado/imortal/candidato/sem ciclo juntos. O retain e o release do código incrementam e decrementam em linha a entrada presente, viva e não imortal; o objeto estático não é contado; o release que chegaria a zero, ou criaria um candidato a ciclo, e a página não publicada vão ao runtime. Com a auditoria as páginas não são publicadas. | `arc.rs` (`inline`), `llvm/arc_tag_guards.rs` (`prompt_helpers`) |
| Morte | `Heap::arc_settle`: assenta as fotos de escrita crua e os efêmeros, drena os zeros (cascata iterativa), limpa as fracas, efêmeros, anexos e finalizáveis dos mortos e dispara finalizadores. As marcas `late` e os índices de identidade dos mortos saem na drenagem seguinte, antes de os blocos voltarem. | `heap.rs` |
| Escrita que move | Uma escrita de campo `Ref` cujo token é solto adiante na mesma linha reta de código (o bloco e os sucessores únicos) entrega o token ao campo (`dartforge_arc_write_field_ref_move_v1`): grava, solta a referência anterior e não mexe na contagem do valor. | `llvm/mod.rs` (`moves_into_fields`), `heap.rs` (`set_field_moving`) |
| Chamadas uniformes | Diretas para a entrada, como no tracing, em vez de `dartforge_arc_invoke_uniform_v1` (escopo nativo, registro de portas com mutex): toda entrada uniforme devolve Owned, e o recurso `noSuchMethod` copia o próprio resultado no ARC real. | `llvm/selectors.rs`, `selectors.rs` |
| Leituras | As leituras de campo da ABI auditada saem em linha (um load) em todo preparado; as escritas escalares também. | `llvm/mod.rs` (`prepared_inline_field`) |

Correções que a morte imediata expôs no ARC puro (valem também para
`DARTFORGE_ARC_NURSERY=0`): a tabela de instâncias canônicas é dona
(`owning_roots`), mas a inserção não contava a ocorrência — o berçário a recontava
na promoção, o ARC puro nunca (`IMMUTABLE_LIST` canônica com RC 1 e duas
ocorrências na auditoria). E a marca `late` de um morto no assentamento ficava no
bloco reusado quando a drenagem não achava morte nova.

### 8.3 O modo rápido (tokens virtuais)

Sob o berçário, um zero nunca mata um objeto que uma raiz (a pilha-sombra incluída)
ainda vê, e as arestas jovem→velho e as escritas cruas só contam na
sincronização. A contagem dos tokens não muda nada observável ali: o modo rápido não
a faz. O código preparado não emite retain/release (`ArcCopy`/`ArcDrop` sem
chamada, e deixam de ser pontos de coleta), as gravações saem em linha com a
divisão do berçário como no código não preparado, a alocação com dono sai em
linha pela TLAB e as chamadas uniformes vão direto à entrada. Mover um token para um
slot dono ou global retém ali; o resultado de uma porta que um escopo nativo guarda
vira raiz sem contagem. A preparação e a verificação dos tokens não mudam.

### 8.4 Otimizações de ARC: o que entrou e o que não

| Técnica | Situação |
| --- | --- |
| Inferência de empréstimo (parâmetros e locais emprestados, Perceus/Lobster) | já existia na preparação (parâmetros `Borrowed` do chamador, leituras de campo emprestadas); não ampliada |
| Elisão de dup/drop por último uso e movimento | parcial: a escrita que move o token para o campo; o movimento para slots e globais já existia |
| Eliminação de pares retain/release | o modo rápido elimina todos; no ARC real, os da escrita que move |
| inc/dec em linha, caminho lento só no zero | feito no ARC real (contagem pelo vetor publicado na cabeça da página) |
| Reuso da célula liberada (Perceus *reuse*) | não: a memória do morto só volta na drenagem |
| Descarte especializado por classe | não: o descarte segue o mapa de referências do cabeçalho |
| Alocação por lista livre por thread | a TLAB por tamanho já existe; o ARC real não a alimenta com o morto imediato |
| Contagem dentro do objeto | não: o cabeçalho de 16 bytes não tem campo livre (§19.1); a contagem fica no vetor denso por página, publicado na cabeça dela |
| OSSA do Swift | modelo de referência para os donos/empréstimos da HIR; nada novo desta rodada |

### 8.5 Medidas (2026-10-28)

Mac mini M4, carga 3 nas medidas finais. Núcleos de `bench/comparison/bench.dart`
isolados, 10 rodadas por processo (mediana em ms); contadores de `time -l` do
processo inteiro. "Antes" é `c08019c1`, "agora" é `e2851691`.

| núcleo | tracing | ARC simples | preparado antes | modo rápido | ARC real |
| --- | ---: | ---: | ---: | ---: | ---: |
| árvores, ms | 12,8 | 25,3 | 168 | 26,3 | 249 |
| árvores, ciclos / instruções | 0,54 G / 2,55 G | 1,02 G / 5,12 G | 6,82 G / 48,2 G | 1,02 G / 5,12 G | 9,69 G / 64,2 G |
| strings, ms | 41,5 | 54,0 | 254 | 102 | 207 |
| strings, ciclos / instruções | 1,71 G / 11,6 G | 2,24 G / 15,1 G | 10,3 G / 76,5 G | 4,14 G / 28,9 G | 8,40 G / 59,2 G |
| JSON, ms | 67,0 | 166 | 577 | 252 | 390 |
| JSON, ciclos / instruções | 2,73 G / 18,6 G | 6,70 G / 45,6 G | 23,2 G / 158 G | 10,1 G / 69,3 G | 16,4 G / 109 G |

O modo rápido iguala o ARC simples nas árvores e fica a 1,5–1,9× dele em strings
e JSON (o resto da ABI auditada: listas, caixas, escopos nativos, entrada de
closure pelo runtime). O ARC real custa 2,4–9,7× o ARC simples em ciclos: a
contagem em linha tirou a chamada de cada token, mas cada morte ainda passa pelo
descarte no runtime (consulta à tabela, percurso das arestas, soltura dos filhos,
remoção dos metadados), cada objeto novo ainda é registrado por chamada, e cada
escrita `Ref` ainda vai ao runtime. Os próximos passos do ARC real, em ordem de
ganho esperado: o registro e a escrita contada em linha sobre o mesmo vetor; o
descarte especializado por classe e a reutilização imediata da célula morta pela
próxima alocação do mesmo tamanho (*reuse* do Perceus), que tiram a drenagem do
caminho; a elisão de pares nas leituras de campos `final` com receptor emprestado.

### 8.6 Escritas em linha, ciclos nas drenagens e o custo da contagem no objeto

`a3a76bb7`: a escrita `Ref` do ARC real testa em linha a entrada do dono (viva, sem
escrita crua pendente — um byte `snapshot` novo na entrada, ligado quando a escrita
crua fotografa o objeto e desligado no assentamento) e então grava, marca a
referência e conta em linha; o resto vai à ABI. O lixo cíclico não espera mais a
completa: a drenagem roda a rodada de ciclos quando a fila de candidatos passa de
um limiar, que dobra quando a rodada libera pouco (um mapa grande vivo) e cai
quando libera muito. O RSS do servidor HTTP no ARC real foi de 77 para 39 MB. O
assentamento sem trabalho sai depois de olhar as filas, e a junção de textos com
dono enraíza as partes com raízes de rascunho em vez de um quadro dono.

Medido com carga 6–7 (os tempos não valem, as instruções e as razões sim): ARC real
contra ARC simples na mesma rodada — árvores 63,6 contra 5,1 G instruções (13,7
contra 1,18 G ciclos), strings 52,7 contra 15,1 G (9,2 contra 2,6 G), JSON 109 contra
45,6 G (20,3 contra 8,1 G); servidor 547 mil contra 144 mil ciclos por pedido.

**Onde vai o tempo agora** (árvores, `sample`): a morte em cascata no runtime (o
release que zera, o assentamento e `drain_zeros`: ~45%), a drenagem disparada pela
alocação (a decisão de cada bloco jovem e o percurso dos mortos: ~13%) e o registro
de cada objeto novo por chamada (~9%). Consultar a tabela pela cabeça da página no
runtime em vez do mapa radix foi medido e não pagou (descartado): o custo é a falta
de cache na entrada de metadados de cada objeto e de cada filho, não a busca.

**A contagem dentro do objeto, medida no papel:**

| Opção | O que custa |
| --- | --- |
| Roubar bits do cabeçalho | `class_id` usa o bit 30 (o `$type` registra `0x40000001`); `map` é o mapa de referências das instâncias e o hash das strings; `metadata` guarda o RTI; `n` é o número de campos ou de palavras (saturado nos grandes). Não há 8 bits livres sem mascarar cada leitura de classe no código gerado e no runtime (despacho, testes de tipo): um `and` em cada despacho e um risco em todos os modos de memória. |
| Palavra de contagem depois do corpo, só no preparado | +8 bytes por objeto (+25% num nó de árvore de dois campos); a contagem em `h + 14 + 8·n` (uma carga de `n` a mais); objetos grandes e estáticos continuam na tabela; todo caminho de alocação (runtime e em linha) e toda cópia ou redimensionamento de corpo precisam conhecê-la. Tira a falta de cache do retain/release, mas não a da morte, que ainda precisa dos metadados (estado, geração, candidato) — a não ser que a tabela vire preguiçosa (só candidatos e zeros adiados). Estimativa: uma semana e uma variante de runtime. |
| Cabeçalho de 24 bytes no preparado | +8 bytes por objeto e todas as constantes de layout (`BODY`, `LENGTH`, `ELEMENTS`…) por modo, em runtime, emissor, JIT e objetos estáticos da imagem: semanas, com risco em todos os modos. |

Nenhuma das três foi feita: o ganho só aparece junto com a reescrita da morte
(metadados preguiçosos, descarte especializado por classe e reuso imediato da
célula), que é o próximo passo de fato do ARC real.

## 9. Redesenho do ARC real: contagem no objeto, descarte por classe e reuso (2026-10-29)

No `main` desde `08039025` (cerca de 1,9 mil linhas em 14 arquivos do runtime e do
emissor), validado e corrigido em `5213a57a` e `2562a400` (§9.1). Só o ARC real (`DARTFORGE_ARC_PREPARED=1` com morte imediata)
muda; o tracing, o ARC simples (berçário), o ARC puro e o modo rápido mantêm o layout e
os caminhos de hoje.

**Desenho escolhido: a palavra de contagem no fim do bloco**, e não o cabeçalho de 24
bytes. O cabeçalho de 24 bytes mudaria todas as constantes de layout no emissor, no JIT e
na imagem. A palavra no fim só muda a classe de tamanho e a cabeça da página.

| Parte | Como funciona |
| --- | --- |
| Palavra no objeto | Sob o ARC real, cada bloco reserva a última palavra: um corpo de `w` palavras usa a classe de `w + 1`. A página (ou região grande) publica o tamanho `S` do bloco na cabeça (`layout::arc_word::HEAD_SIZE`, e `HEAD_INLINE` para o código em linha; esta fica em 0 sob a auditoria). A palavra está em `h − 2 + S − 8`. A contagem ocupa os bits 0–39 e as flags os bits 48–59: `LIVE`, `DEAD`, `COLLECTING`, `CANDIDATE`, `CYCLE_FREE`, `SNAPSHOT`, `DEFERRED`, `SIDE_EDGES`, `WEAK`, `FINALIZER`, `EPHEMERON` e `INDEXED`. O endereço de uma célula livre cabe abaixo do bit 48. |
| Metadados preguiçosos | `ArcHeapState::in_object` resolve a palavra de cada handle. A tabela lateral fica só para os estáticos e para objetos anteriores à ativação (na prática, nenhum: o heap está vazio quando `dartforge_memory_arc_prompt_v1` roda). Leem a palavra: a decisão do jovem na drenagem, o coletor de ciclos, o ponto fixo da completa, a auditoria (que percorre as páginas atrás das palavras vivas) e as fracas, finalizadores e fotos. Uma tabela lateral que nomeia um objeto liga uma flag de `OBSERVED`, e a morte desse objeto segue o descarte genérico. |
| Código gerado | Retain, release e escrita contada em linha sobre a palavra. A alocação Owned escreve `LIVE \| 1`, sem chamar o runtime para registrar, e tira antes a célula da lista de reuso da classe. A escrita que move para um campo do objeto novo sai em linha. Um release que cria candidato a ciclo liga a flag e anota o handle no buffer de candidatos do `Context`. |
| Morte | `Heap::arc_drain_zeros` mata direto o objeto sem estado lateral: os filhos são soltos pela função de descarte da classe, gerada pelo emissor (`@df.drop.<cid>`, registrada por `dartforge_arc_register_drops_v1`), ou pelo mapa do cabeçalho. A célula vai na hora para a lista de reuso. |
| Reuso | As listas de reuso por classe vivem no `Context` (`layout::context::REUSE`). Uma célula livre está zerada e marcada, e a palavra dela aponta para a próxima. Usam as listas a alocação Owned do código gerado e a alocação do runtime pela TLAB; esta entra na lista de jovens, com um limite que dispara a drenagem. Um candidato a ciclo morto é reusado na hora: a entrada que sobra no buffer aponta para página que continua mapeada, e a rodada de ciclos a trata como semente a mais ou a descarta. Só o candidato morto de região grande espera o buffer. |

**Medidas** (Mac mini M4, carga de 6 a 30; ciclos de `time -l`, ARC simples na mesma
rodada):

| núcleo | ARC simples | ARC real antes | ARC real agora |
| --- | ---: | ---: | ---: |
| árvores, ciclos | 2,15 G | 16,05 G (7,5×) | 4,86 G (2,2×), RSS 19 MB |
| strings, ciclos | 3,79 G | 14,06 G (2,8×) | 8,53 G (2,3×), RSS 20 MB |
| JSON, ciclos | 12,0 G | 34,9 G (2,2×) | 22,4 G (1,9×), RSS 156 MB (simples: 165) |
| servidor HTTP, ciclos por pedido | 163 mil | 1,04 M (3,7×, outra carga) | 438 mil (2,7×) |
| servidor HTTP, RSS | 28 MB | 60 MB | 80 MB |

### 9.1 Validação (2026-10-30)

Num export limpo, a primeira rodada achou quatro defeitos:

| Defeito | Efeito | Correção |
| --- | --- | --- |
| Uma classe alocada com vários números de campos (contextos de closure, quadros `async`) gerava `@df.drop.<cid>` e o auxiliar do filho duas vezes | 31 programas não compilavam no ARC real | Uma função por classe, a do menor número de campos; os outros tamanhos usam o mapa do cabeçalho. Classes a partir de `arc_word::DROP_CLASSES` (os quadros `async`, `0x3FFFFF00`) não ganham função, e o `register_drop` não dimensiona a tabela por elas |
| Na auditoria (`DARTFORGE_ARC_CHECK=1`), a alocação Owned em linha tirava células da TLAB e do reuso sem chamar o runtime, e o *move* em linha para o campo de um objeto novo transformava um token de código em aresta | O inventário de tokens ficava velho: 104 programas abortavam | A auditoria não entrega TLAB nem listas de reuso ao código gerado (`ObjectSpace::audited_arc_word`), e o *move* em linha lê a cabeça da página (`HEAD_INLINE`): com 0, passa pelo runtime |
| O corpo de um callback FFI devolvia só o endereço dos bytes da struct, copiados pela entrada C depois do retorno; a preparação solta a struct no último uso, antes da cópia | Com o reuso imediato, a célula já estava zerada: `16_ffi_structs_por_valor` devolvia zeros | O corpo recebe o buffer da entrada C (parâmetro `Ptr`, trivial para o ARC) e o preenche por `dartforge_ffi_compound_write`, que empresta a struct durante a cópia |
| `f(monta())`, com uma struct temporária passada por valor: o último uso do objeto era a leitura do endereço dos bytes, e a soltura vinha antes da chamada nativa | O endereço dos bytes de uma struct ou união segura o dono como o dos dados de uma lista: `@df.keep_alive(dono)` logo depois de cada chamada nativa que o usa, e a conferência recusa o endereço em qualquer outro lugar (`optimize/arc/derived_set.rs`). Caso: `corpus/native/1075` |
| Lints: `write_literal` e o `transmute` da função de descarte fora da lista do teste `dart_ports` | clippy e teste vermelhos | O literal sai; o `transmute` entra na lista (folha `nounwind` que nunca chama Dart) |

A auditoria ganhou uma mensagem para objeto alcançável já morto, com as tabelas de raízes
(`Heap::root_tables_of`) e o pai que ainda o alcançam.

Depois das correções:
- testes de runtime e emit-native em release e debug: só as falhas que já existiam
  antes do redesenho;
- clippy limpo;
- harness 160/160 nos 4 modos;
- corpus nos modos ARC simples, real e virtual, cada um normal, com estresse e com
  auditoria.

**As duas regressões que restavam** (`87_classe_do_slot_sob_coleta` com auditoria e
`06_escuta_compartilhada` com estresse) eram o mesmo defeito, corrigido em 30/10:
- **O defeito:** um candidato a ciclo de página de classe que morria pelo descarte
  genérico (com `SNAPSHOT`, `OBSERVED`, corpo fora de linha ou anexo) ficava com a palavra
  `DEAD | CANDIDATE` e ia para `prompt_dead`.
- **A segunda liberação:** na drenagem, o `purge_dead_candidates` o entregava de novo
  pelo buffer de candidatos, e o bloco era liberado duas vezes. Ficava duas vezes nas
  faixas livres, e uma alocação posterior zerava o objeto vivo que já ocupava a célula.
- **Por que só nesses modos:** só aparece sem listas de reuso, como sob a auditoria e o
  estresse; com reuso, o caminho rápido devolvia a célula antes.
- **A correção:** o `Heap::hold_dead_candidates` tira a flag `CANDIDATE`, como o
  `prompt_dispose` já fazia. O teste é
  `dead_candidate_of_the_generic_discard_is_reclaimed_once`.

Para achar o defeito, o trace (`DARTFORGE_ARC_TRACE=1`) passou a mostrar também os
decrementos dos filhos (`child-release`), a morte em linha (`prompt-die`), o jovem dado
como morto (`young-dead`) e a palavra no registro. Com o trace ligado, a função de
descarte gerada é desviada para o caminho que registra.

### 9.2 O RSS do servidor HTTP (2026-10-30)

Medido com `bench/comparison/server.dart` (`--optimize`, 4×8 conexões por 5 s; a tabela
da §9 usava outra carga e o modo de desenvolvimento):

| | tracing | ARC simples | ARC real antes | ARC real agora |
| --- | ---: | ---: | ---: | ---: |
| RSS | 17,5 MB | 19,5 MB | 70,1 MB | **23,8 MB** |
| req/s | 68,1 mil | 47,2 mil | 12,9 mil | 13,8 mil |

**Como foi achado.** O `vmmap` trava neste macOS, e o relatório
`DARTFORGE_GC_MEMORY=1` mostrava zeros para o processo; ele passou a ler o residente
por `task_info` e os bytes do `malloc` por `malloc_zone_statistics`. As páginas de
classe somavam 11 MB e o `malloc` em uso 11,5 MB, num residente de 58 MB. A
contagem de páginas residentes por região (`proc_pidinfo(PROC_PIDREGIONINFO)`)
pôs 34,5 MB na zona *medium* do `malloc` (tag 12), contra 2,8 MB no ARC simples. Um
*shim* por `DYLD_INSERT_LIBRARIES` contou centenas de `realloc` de 128 KB a 2 MB por
segundo, e a pilha de cada um (num binário com `--debug`) apontou para a rodada de
ciclos, o buffer de candidatos e os vetores da drenagem.

**Duas correções:**
- **Buffers mantidos** (`27ef37e1`): a rodada de ciclos criava região, índice,
  contagens de *trial* (`i128`), marcas e pilhas a cada vez, e o buffer de candidatos
  era entregue e crescia de novo. Os vetores de até 2 MB, soltos a cada rodada,
  deixavam páginas residentes na zona *medium*. Agora ficam, vazios, no
  `ArcHeapState` (`CycleScratch`) e no `Heap` (`DrainScratch`); o *trial* é `i64`.
  RSS 70 → 46 MB.
- **Limiar da rodada** (`abc8117f`): o ponto de assentamento, ao ver a fila de
  candidatos no limiar da rodada de ciclos, limpava os mortos e **dobrava o mesmo
  limiar**. A drenagem nunca via a fila chegar nele: as rodadas só rodavam na coleta
  completa (18 ms), com até 120 mil candidatos e o lixo cíclico vivo até lá. A limpeza
  ganhou um limiar próprio, que volta ao da rodada a cada rodada. Agora há uma rodada
  por drenagem (cerca de 11 mil candidatos, 1,2 ms) e nenhuma coleta completa sob
  carga. RSS 46 → 24 MB.

Cada pedido HTTP deixa uns 58 objetos de lixo cíclico (cerca de 12 mil por segundo),
que só a rodada de ciclos libera.

**Em aberto:**
* A vazão do servidor no ARC real: 281 mil ciclos por pedido, contra 89 mil no ARC
  simples (810 retains e 195 mortes por contagem por pedido).
* A elisão das cópias de campos `final`
  (`/Volumes/ssd_dock/tmp/arc-redesign/final_field_elision.patch`) ainda não foi
  reaplicada. Ela tira o par retain/release de `count()` nas árvores.
* A função de descarte por classe só existe para as classes do programa alocadas Owned
  em linha; as do SDK seguem o mapa do cabeçalho.

### 9.3 Caminho rápido para candidatos, corpos crus e escopos nativos (2026-11-01)

Contadores temporários no runtime (por motivo de recusa da última liberação, por ponto de
assentamento e por entrada da ABI) mediram o servidor `dart:io` no ARC real, por pedido:

| | antes | depois |
|---|---:|---:|
| liberações que chegam ao runtime | 92 | 92 |
| mortes no caminho rápido (`prompt_release_last`) | 35% | 100% |
| recusadas por `CANDIDATE` | 62% | 0% |
| recusadas por foto de escrita crua pendente | 3% | 0% |
| fotos de escrita crua | ~66 | ~14 |
| pontos de assentamento (completos) | 385 (96) | ~32 (13) |
| escopos nativos | 300 | 250 |
| `typed_target` com o *mutex* do registro | 45 | 0 (cache por thread) |

**Por que o candidato era recusado.** Toda liberação que deixa um objeto acima de zero o põe no
buffer de candidatos (Bacon–Rajan), e quase todo objeto de um pedido passa por isso antes de
morrer. O caminho rápido recusava a palavra com `CANDIDATE`, mas o descarte geral já reusava a
célula de um candidato de página de classe na hora (§9.1): a recusa só custava o caminho geral.
Agora a morte é a mesma nos dois caminhos; só o candidato de região grande, cuja memória volta
ao sistema, espera o buffer. A rodada de ciclos passou a semear só entradas cuja palavra ainda
tem `CANDIDATE`: uma célula reusada (outro objeto, vivo) ou a segunda entrada do mesmo
candidato não é semente, e a rodada não percorre o fecho de um objeto que ninguém decrementou.

**Por que havia fotos.** `words_mut`, `bytes_mut` e `fresh_body` fotografavam também os blocos
`RAW` (bytes de *typed data*, unidades de string), que não têm referência. A foto vazia ligava
`SNAPSHOT` e deixava `arc.snapshots` não vazio: toda última liberação ia para o caminho geral e
todo ponto de assentamento fazia o trabalho completo até o próximo. Um corpo `RAW` não tira
mais foto; o `set_flags`, única troca de forma que transforma palavras cruas em referências,
continua fotografando antes.

**Escopos nativos.** O escopo existe para guardar os donos que as portas Dart devolvem durante um
nativo. Fechar um escopo sem dono não precisa do heap (o próximo ponto de assentamento trata
qualquer zero que o nativo deixou), e os ids vêm de blocos por thread. O *thunk* Owned de um
nativo que nunca roda Dart (`effects.tsv`) não abre escopo nenhum. Sobram 250 escopos por
pedido: nativos marcados `runs_dart` que só rodam Dart para construir um erro (leituras de
*typed data*, `DartForge_list_get`, `DartForge_string_codeUnitAt`).

**Outros:** o retain em linha registra o objeto novo do runtime (palavra zerada) sem chamar o
runtime, `CYCLE_FREE` para corpo `RAW`, como `register_live_with`; o ponto de assentamento
com só zeros a drenar e nada pendente drena e sai; os quadros observacionais são contados em
vez de percorridos.

**Medido e descartado:** `CYCLE_FREE` na alocação em linha de classes sem campo `Ref` e a
eliminação de pares retain/release na mesma linha reta sem decremento no meio (Swift, "known
safe"): nenhuma diferença mensurável no servidor.

**Medidas** (contadores da thread do isolate, `load_keepalive` 4×8 por 4 s, máquina com carga
48–60; mediana de 3 rodadas alternadas):

| servidor | tracing | ARC real antes (`5dd38a71`) | ARC real agora (`cb4fef8e`) |
|---|---:|---:|---:|
| `dart:io`, instruções/pedido | 194 mil | 813 mil | 697 mil (−14%) |
| `dart:io`, ciclos/pedido | 118 mil | 343 mil | 305 mil (−11%) |
| cru, instruções/pedido | 123 mil | 361 mil | 277 mil (−23%) |
| cru, ciclos/pedido | 56,5 mil | 121,6 mil | 107,5 mil (−12%) |
| RSS (`dart:io` / cru) | 17,9 / 16,2 MB | 25,7 / 21,9 MB | 25,9 / 22,0 MB |

Referências no mesmo servidor e rodada: modo rápido sem contagem (`DARTFORGE_ARC_TOKENS=virtual`)
530 mil instruções por pedido; ARC simples 316 mil; com `DARTFORGE_ARC_CYCLES=never` o ARC
real gasta ~25 mil instruções a menos (a rodada de ciclos), mas a amostragem põe ~20% do tempo do
isolate na drenagem e na rodada: são faltas de cache, não instruções.

**O lixo cíclico de um pedido** (classes dos mortos pela rodada, por pedido): 11 `_Closure`, 11
contextos, 6 `_Future`, 6 `_HashMapEntry`, 5 `_List`, 4 `_AsyncCompleter`, 4 `_OneByteString`,
3 `_SyncStreamController`, 3 `_GrowableList`, 2 `_HashMap`, 2 `_HttpHeaders` e um de cada
`_HttpRequest`, `_HttpResponse`, `_HttpIncoming`, `_HttpOutgoing`, `_ControllerStream`,
`_ControllerSubscription`, `_PendingEvents` e `_SimpleUri`. O grafo de um pedido do `dart:io` é
um ciclo (pedido ↔ resposta, *streams* ↔ assinaturas, *futures* ↔ *closures*); no Swift isso
seria um vazamento, aqui só a rodada o libera.

**Testes novos:** `last_release_of_a_cycle_candidate_dies_on_the_fast_path` e
`raw_writes_of_a_body_without_references_take_no_snapshot` (`heap::prompt_death_tests`),
`typed_target_cache_forgets_a_removed_registration` (`arc_port_tests`) e
`owned_thunk_of_a_native_that_never_runs_dart_opens_no_scope` (`optimize::arc::functions`).
Validação: corpus nativo nos três modos ARC (normal, estresse, auditoria), harness do tracing
nos três modos e testes de runtime e emit-native (seção de 01/11 do `ESTADO.md`).

**Próximos passos, pela medida:**
1. O código preparado sem contagem já custa 2,7× o tracing: quadros donos, ABI de listas e
   campos, os 250 escopos que sobram. Separar no `effects.tsv` os nativos que só rodam Dart no
   erro e abrir o escopo só nesse caminho.
2. A rodada de ciclos sobre a palavra no objeto (marcas e contagem de *trial* no lugar, como no
   algoritmo síncrono de Bacon–Rajan), sem o mapa handle→índice e o vetor de arestas: menos
   memória tocada por objeto examinado.
3. As escritas de globais (`set_global_root`: mapa e dois swaps por escrita).

### 9.4 Escopo só no erro, índice da rodada na palavra e globais (2026-11-01, manhã)

**Os escopos que sobravam.** A contagem dos escopos em linha no bitcode do SDK (o *callee* que
segue cada `dartforge_arc_native_scope_open_v1`) mostrou de onde vinham: `dartforge_nsm_call`
(9,9 mil sítios), `dartforge_rti_as_with_context` (9,6 mil), `dartforge_unbox_int` (7,2 mil),
`dartforge_safepoint` (831) e `dartforge_unbox_double` (436). O `as` e o `unbox` estão em todo
caminho quente do `dart:io` (genéricos, `dynamic`, mapas), e só rodam Dart para construir o
`TypeError`; o mesmo vale para as leituras e escritas de *typed data*, `DartForge_list_get`, os
`_setIndexed`, `codeUnitAt` e `String.[]` com o `RangeError`/`IndexError`. O `nsm_call` só é
chamado no erro de chamada e o `safepoint` só no caminho lento da interrupção.

**O desenho.** O *helper* que lança (`throw_index`, `throw_range`, `throw_range_err`,
`throw_type_error`, a falha do `rti_as_with_context`) abre um escopo nativo próprio em volta do
*helper* Dart; o erro devolvido Owned fica nesse escopo até a exceção pendente, raiz contada,
segurá-lo, e o fechamento solta o token do *helper*. Os nativos cujo único caminho para o Dart é
um desses lançamentos estão em `dartforge_runtime::arc::NATIVES_SCOPING_THEIR_DART`; a
preparação (`optimize::arc::natives::scope`) não lhes dá *thunk* de escopo e a certificação das
portas os aceita. Continuam `runs_dart` no `effects.tsv`: os empréstimos que atravessam a chamada
continuam invalidados. Testes: `error_of_a_self_scoping_native_needs_no_outer_scope` (o
`codeUnitAt` fora do intervalo sem escopo externo: o erro vive pela exceção pendente e morre
quando ela é limpa), `natives_scoping_their_dart_run_dart` e
`native_scoping_its_error_gets_no_scope_thunk`.

**A rodada de ciclos.** Cada objeto percorrido e cada aresta da região `R` passava pelo mapa
handle→índice. O objeto da palavra no objeto agora guarda o índice nos bits da contagem enquanto
as arestas são resolvidas (`IN_REGION`, bit 46, entre a contagem e as *flags*; o bit 47 é a marca
do passe de candidatos), com a contagem salva no vetor do *trial* e devolvida logo depois; só os
objetos da tabela lateral usam o mapa. O teste `cycle_round_on_the_word_matches_reachability`
compara 60 grafos aleatórios (laços, arestas repetidas, filhos compartilhados, raízes por token)
com a alcançabilidade e confere as contagens dos sobreviventes.

**Globais.** `set_global_root` consulta o registro uma vez (`entry`) e troca os donos num único
*swap* (o novo antes do velho: `g = g.next`); a cópia gerada para um global forte não retém nem
solta um token em volta da chamada, porque o registro já retém o novo valor.

**Medidas** (contadores da thread do isolate, carga 35–40, mediana de 3 rodadas alternadas):

| servidor | tracing | ARC real antes (`9abd761e`) | ARC real agora (`b35c41ed`) |
|---|---:|---:|---:|
| `dart:io`, instruções/pedido | 200 mil | 705 mil | 666 mil (−5,6%) |
| `dart:io`, ciclos/pedido | 123 mil | 311 mil | 306 mil (−2%, no ruído) |
| cru, instruções/pedido | 123 mil | 277 mil | 248 mil (−10%) |
| cru, ciclos/pedido | 56 mil | 107 mil | 98 mil (−8%) |
| RSS (`dart:io` / cru) | 18,0 / 16,2 MB | 26,0 / 22,6 MB | 25,1 / 22,1 MB |

Somando as duas rodadas de 01/11: `dart:io` −18% de instruções e −11% de ciclos; cru −31% e
−20%. Falta 2,5× (`dart:io`) e 1,7× (cru) para os ciclos do tracing.

## 5. Pendências

O lowering registra nominalmente os retornos Ref de corpos tipados Dart
como convenção Owned. Os fatos sobrevivem à junção paralela e acompanham a
poda; `produzir_retornos_ref_do_lowering` preenche planos e recusa fatos
obsoletos ou conflitantes antes de publicar. A preparação ainda precisa
provar a transferência no corpo e reter resultados emprestados. Thunks,
callbacks FFI e funções extras não recebem essa convenção por largura;
seus produtores precisam de contratos próprios. A prova AOT
`arc_source_return` verifica identidade, vida e morte de um Mint devolvido
pelo corpo realmente baixado da fonte, com controles sem retain/release.

Na API explícita `preparar_arc_modulo_dart`, corpos, planos e tabelas de
exceções selecionadas são publicados juntos após a verificação do conjunto.
O emissor recebe os IDs e certificados do CFG final, inclusive quando a
preparação acrescenta invokes e pousos. Erros preservam a versão anterior;
tracing não passa pela preparação ARC. Isso ainda exige contratos fornecidos
e não representa inserção automática completa no pipeline da fonte/SDK.

`preparar_arc_modulo_tabelado` liga essa etapa ao inventário de exceções
produzido pelo compilador: importa as tabelas na cópia privada dos planos,
verifica ownership e só publica após sucesso. Recusa inventários conflitantes
ou incompletos; conserva catch/saídas preparados e é idempotente. O produtor
`produzir_tabelas_arc_do_modulo` também está disponível separadamente, mas sua
importação não certifica contratos de ownership. Ambos respeitam a seleção
ARC anterior; tracing permanece sem alterações.

Os resumos locais da §28.3 agora compõem preservação de campos e publicação
somente pelo resultado através de chamadas diretas com ABI exata. A
worklist parte de folhas cobertas; contexto/tabela opacos impedem promoção,
e SCCs recursivas não recebem cobertura por hipótese. O consumidor guarda
dependências transitivas: mudar um callee invalida a solução antiga; uma
operação nova sem cobertura torna a chamada opaca na reanálise. Isso não
resume escritas por campos, SDK, observadores ou vidas, nem remove RC ou
seleciona políticas. A análise pelo módulo continua exclusiva de ARC.

A análise local de campos passa a selecionar o esquema por receiver no
próprio ponto fixo, incluindo uniões de layouts e leituras encadeadas.
Escritas continuam fracas; não há poda por singleton. Receiver desconhecido,
vazio ao fim da solução, sem esquema ou com índice inválido conserva a
fronteira opaca e invalida campos conhecidos. O verificador de inclusão
também confere essas obrigações. Esquemas são fatos locais do lowering;
provas de vida/política e cobertura SDK/observadores permanecem pendentes.

* Owners na HIR, inserção e verificador (§20), com as saídas excepcionais
  (§20.4).
* `ownership.tsv` por extern (§21.2).
* A proteção condicional entre as rodadas (§22.2) e o índice `chave →
  entradas` do ponto fixo (§22.3, a otimização). O ponto fixo da completa
  está feito; entre as completas o efêmero é uma ocorrência atribuída à
  chave, que retém (nunca mata antes da hora).
* Política de agendamento da rodada de ciclos por orçamento (§22.5); hoje
  ela roda na completa.
* A região da trial deletion usa um mapa handle→índice e vetores densos
  para contadores `i128` e marcas de sobrevivência. As ocorrências internas
  continuam contadas com multiplicidade e as entradas externas preservam
  os sobreviventes. Trial negativo identifica o handle e interrompe antes
  de alterar RC, romper arestas ou publicar mortos. Regressões cobrem handles
  esparsos, arestas repetidas e inventário adulterado; os três oráculos de
  grafos aleatórios passaram com `DF_ARC_SEEDS=1000`. Comparação local
  em sete pares mostrou resultado misto: árvores 1,59% mais lentas e
  lista ligada 4,59% mais rápida nas medianas. Não demonstra ganho geral;
  A0 e os outros 30 kernels não foram reexecutados. Dados brutos em
  [trial denso](../bench/results/2026-10-10-arc-trial-denso-windows/README.md).
* A entrega dos mortos ao reclamador usa `EstadoDoArc::transferir_mortos`:
  destino vazio recebe o buffer por troca; rodadas seguintes acrescentam
  handles sem apagar os anteriores. Remove os mesmos metadados mortos antes
  da entrega. O heap testa separadamente jovens da primeira rodada, que
  continuam reclamados pela varredura. Evita duplicar a lista inteira só
  para testar se houve mortes. Comparação local anterior em sete pares
  observou medianas 3,31% menores em árvores e 3,74% em lista ligada,
  sem reavaliar A0 ou os outros 30 kernels. Dados brutos em
  [transferência de mortos](../bench/results/2026-10-10-arc-transferencia-mortos-windows/README.md).
* Reduzir o custo da reclamação por bloco (`EspacoDeObjetos::soltar_morto`,
  já usada pela drenagem pura, sem varrer páginas): a junção dos vizinhos
  na ponta da lista está feita (§6.2), sem ganho demonstrado na média
  completa; avaliar os intervalos contíguos que não chegam à ponta (§19.4).
* A recarga com código antigo retido e o descritor por versão de layout
  (§23.4), isolados com mensagens contadas (§23.2) e FFI (§23.3).
* Comparação ARC × rastreamento × VM e decisão (§13, P6).
