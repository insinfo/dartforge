# Roteiro de otimização avançada: além do SSA

Escrito em 24/12/2026, sobre `ab83ec9f`, a pedido do proprietário. Prioridade: o
desempenho do código **nativo**. O JavaScript entra onde a mesma técnica serve aos dois.

Origem das ideias: quatro análises externas trazidas pelo proprietário e as pesquisas que
o projeto já tinha ([PESQUISA-OTIMIZACAO.md](PESQUISA-OTIMIZACAO.md),
[PESQUISA-LLVM-DART-AOT.md](PESQUISA-LLVM-DART-AOT.md)). O que elas afirmam sobre o nosso
código foi conferido aqui. Os números dos artigos citados **não** foram conferidos: valem
como motivo para ler, não como previsão de ganho.

Revisto em 31/12/2026, sobre `9d2e005e`, com três análises novas trazidas pelo proprietário:
arquitetura de coletores, memória automática no nativo e os dois projetos chamados Blood. O que
elas acrescentam está marcado com **(31/12)**. O trabalho das etapas 1 e 4 começou nessa data,
por decisão dele, em paralelo com a correção dos defeitos.

## 1. Regras

A ordem das prioridades está em [FILOSOFIA.md](FILOSOFIA.md).

1. **Correção primeiro.** A etapa 0 fecha antes de qualquer passe novo entrar.
2. Todo passe novo nasce com: argumento de correção escrito, casos no corpus (inclusive os
   que ele tem de **recusar**), chave para desligar e prova com o verificador ligado.
3. O ganho é medido na aplicação, em pares alternados contra a versão anterior e contra
   `dart compile exe`, com a máquina livre. Passe que só encurta o grafo não entra ligado.
4. Tempo e memória de compilação e tamanho do executável são medidos junto. Nenhum deles
   pode ficar pior que o da ferramenta oficial por causa de um passe.
   A única exceção é o futuro modo `max`, com os limites da [FILOSOFIA.md](FILOSOFIA.md).
   **(31/12)** Desempenho e tamanho são perfis separados: `--optimize` procura velocidade em
   programa de qualquer tamanho, e o menor executável é uma opção à parte. No perfil de
   desempenho, o passe que aumenta o executável tem de pagar por isso com ganho medido na
   aplicação ([FILOSOFIA.md](FILOSOFIA.md), "Perfis").
5. Primeiro ver como a VM do Dart (`runtime/vm/compiler`, `pkg/vm/lib/transformations`) e o
   dart2js resolvem; portar; só então ir além.

## 2. Onde o nativo está

As análises externas usam a tabela de 12/10 do
[RELATORIO-COMPARATIVO-NATIVO.md](../RELATORIO-COMPARATIVO-NATIVO.md). Ela foi superada
pelas correções da segunda quinzena de outubro
([RELATORIO-DESEMPENHO-TAMANHO-AOT.md](../RELATORIO-DESEMPENHO-TAMANHO-AOT.md) §4). Os
últimos números registrados, no Mac mini arm64, contra o Dart AOT 3.6.2:

| Carga | DartForge | Dart AOT | Situação |
|---|---:|---:|---|
| `fib` | 5 ms | 9 ms | ganha |
| strings | 42 ms | 44 ms | empate |
| JSON | 70 ms | 70 ms | empate |
| HTTP `/json`, CPU por mil pedidos | 34,0–34,5 ms | 33,0 ms | perde por pouco |
| árvores | 17 ms | 11 ms | perde, 1,5× |
| async | 348 ms | 247 ms | perde, 1,4× |
| kernel de cor do dart_ui | 8,6 ms | 5,2 ms | perde, 1,7× |

- As árvores aparecem com 12,5 ms numa medição de 30/10
  ([NATIVO-MAPAS-DE-PILHA-E-EXCECOES.md](NATIVO-MAPAS-DE-PILHA-E-EXCECOES.md) §14.13).
- **Nada disso foi medido de novo desde outubro**, e o comparador passa a ser também o
  Dart 3.14.5. Por isso a etapa 1 começa medindo.
- O File Explorer do dart_ui tinha 28,3 MB contra 11,7 MB em 18/10: o código por operação é
  muito maior que o da VM. Tamanho e velocidade aqui são o mesmo problema.

### 2.1 O que já se sabe que perde (31/12)

Perdas medidas nas aplicações reais e na biblioteca, cada uma com a sua issue. Vêm **antes** de
qualquer passe novo da mesma área: são custo que nós mesmos pusemos.

| Defeito | O que perde | Situação |
|---|---|---|
| N180 | `--optimize` troca velocidade por tamanho no programa grande. No teste de integração de um servidor real, 16,2 s de CPU contra 6,8 s | causa em medição; o suspeito é o *outliner* do LLVM |
| N170, N159 | busca em listas e laços da biblioteca | `contains` corrigido, em prova; faltam `indexOf`, `any`, `where` |
| N171 | SHA-256 e PBKDF2 em Dart puro: 301 ms contra 198 | aberto |
| N172 | servidor HTTP sem `--optimize`: 986 ms contra 187 | aberto |
| N162 a N164, N173 | tempo e memória para compilar programas e literais grandes | correções em prova |

### 2.2 A meta de 02/01/2027: rivalizar com Rust, Swift, Go e Blood

Decisão do proprietário em 02/01/2027. Ganhar do `dart compile exe` passa a ser o piso, e não a
meta. O código nativo do DartForge tem de rivalizar com o de Rust, Swift, Go e Blood, com
programas muito mais rápidos que os do Dart oficial, a ponto de servir para escrever em Dart o
tipo de programa destes cinco projetos, todos reescritos em Blood:

| Projeto | O que é | O que ele mostra |
|---|---|---|
| [ocb](https://github.com/DanielOu1208/ocb) | agente de programação no terminal | 4,8 MB de memória em repouso, 10 ms para abrir, executável de 9 MB |
| [firecrawl-blood](https://github.com/firecrawl/firecrawl-blood) | rastreador de páginas, com servidor | cerca de 12 mil páginas por segundo, executável de 8,8 MB |
| [v8-blood](https://github.com/yvescomputer/v8-blood) | motor de JavaScript: interpretador, compilador otimizador e coletor | empate com o node nos programas pequenos |
| [bloodana](https://github.com/grotadmorv/bloodana) | servidor de painéis e alertas | 68 MB com 500 pessoas, executável de 11 MB |
| [llama.blood](https://github.com/Heman10x-NGU/llama.blood) | inferência de modelos de linguagem sobre Metal e CUDA | executável de 1,3 MB, GPU por FFI |

Os números são dos autores, não foram conferidos aqui, e comparam implementações diferentes.
Servem para dizer **o que medir**: em todos, a vitrine é a soma de cinco números, e não só o tempo.

**Os cinco números.** Toda tabela do nativo passa a ter: tempo, pico de memória, memória em
repouso, tempo de partida e tamanho do executável. E os comparadores passam a ser o Dart 3.6.2 e
3.14.5, Rust, Swift e Go (Blood quando der para instalar nesta máquina), com o mesmo algoritmo e
as mesmas estruturas em cada linguagem.

**Primeira medida** (02/01, `ec8603b82`, Mac mini M4; um programa que só escreve `hello`; tempo
ainda não medido):

| Compilador | Executável | Memória residente | Observação |
|---|---:|---:|---|
| DartForge `--optimize` | 3,0 MB | 8,3 MB | |
| DartForge sem `--optimize` | 0,08 MB | 14,6 MB | mais a biblioteca do SDK, de 53 MB, ao lado |
| Dart 3.6.2, `compile exe` | 5,3 MB | 13,3 MB | |
| Dart 3.14.5, `compile exe` | 5,7 MB | 13,6 MB | |
| Rust 1.98, `-O` | 0,47 MB | 1,8 MB | 0,30 MB com LTO e sem símbolos |
| Swift 6.4, `-O` | 0,05 MB | 1,8 MB | o runtime é do sistema |

Já ganhamos do Dart oficial nos dois números, e perdemos de Rust e Swift por 4,6 vezes na
memória e por 6 a 10 vezes no tamanho. Esse é o primeiro alvo: o que um programa vazio carrega.

**O que cada tipo de programa exige**, e onde entra neste roteiro:

| Programa | Exigência | Etapa |
|---|---|---|
| todos | partida sem inicializar o que o programa não usa; heap que começa pequeno; executável só com o que é alcançado | nova, R2 |
| motor de JavaScript | laço de interpretador denso, valores numéricos sem caixa, mapas de hash rápidos, alocação e coleta baratas | 2, 3, 4 |
| rastreador e servidores | texto e bytes sem cópia nem conversão, montagem de texto, E/S com milhares de conexões e pouca memória por conexão, todos os núcleos | 5 e nova, R4 |
| inferência | laços sobre `Float32List` vetorizados, FFI sem custo por chamada, arquivo grande mapeado na memória | 3, 5, 7 e nova, R5 |

**Tarefas novas**, ao lado das etapas:

| # | Tarefa | Fecha quando |
|---|---|---|
| R1 | `bench/rivals/`: cada carga em Dart, Rust, Swift e Go, com a saída conferida entre elas, e um script que tira os cinco números. Núcleos: interpretador de bytecode, árvore e coletor, mapa de hash, análise de texto (HTML para Markdown, JSON), montagem de texto, produto de matrizes em `float`, servidor HTTP com muitas conexões | a tabela roda inteira, sozinha na máquina, e cada perda tem a sua issue |
| R2 | O programa vazio: medir o que se inicializa antes do `main` e o que fica residente, e cortar | memória e partida do `hello` no nível das de Rust e Swift |
| R3 | Tamanho: o que entra no executável de um programa pequeno e por quê | `hello` otimizado abaixo de 1 MB |
| R4 | Vários núcleos: medir isolates contra *threads* de Rust e Go num servidor e num rastreador | a vazão por núcleo não cai com o número de núcleos |
| R5 | FFI: custo de uma chamada a C e de passar um vetor, contra Rust e Swift | igual ao de uma chamada de C |

A ordem das regras não muda: correção primeiro, e nenhuma medida de tempo junto com outro trabalho.

## 3. O princípio: só o comportamento observável obriga

> O DartForge preserva o comportamento observável do programa Dart e elimina toda
> abstração que não seja necessária para produzi-lo, até chegar ao código que um
> especialista escreveria à mão para o alvo.

Decisão do proprietário em 24/12/2026. É a regra "como se" (*as-if*): o programa compilado
se comporta **como se** tivesse executado o original. Classes, construtores, getters,
operadores, closures, iteradores, genéricos e a máquina de estados do `async` podem sumir
inteiros. O que não pode mudar:

- a ordem dos efeitos: E/S, DOM, FFI e escritas que outro código lê;
- qual exceção sai, e em que ponto (`RangeError`, `TypeError`, covariância). Em `-O3` e
  `-O4` o JS dispensa parte das checagens, como o dart2js, e só nesses níveis;
- `identical`, `hashCode`, `runtimeType` e `toString()`, quando o programa os consulta;
- a aritmética do alvo: `int` de 64 bits com volta no nativo, número do JavaScript na web;
  `NaN`, `-0.0` e a ordem das somas de `double`. Trocar um laço de soma por `n(n-1)/2` vale
  no nativo e **não** vale no JS quando o total passa de 2^53.

**A ordem é provar primeiro e esquecer depois.** Os fatos que permitem apagar uma abstração
vêm da linguagem (`final`, `sealed`, tipos, mundo fechado). Por isso ela só sai da HIR, ou do
SSA do JS, depois de o fato ter sido usado; baixar cedo demais para o LLVM perde o fato. E o
compilador só usa o que consegue provar para **todas** as entradas: a equivalência de dois
programas quaisquer é indecidível, então o alvo é sempre um trecho delimitado.

### 3.1 Programas-espelho: onde estamos

A medida deste princípio é escrever a mesma conta de duas formas, com as abstrações e à mão, e
comparar o código gerado. O primeiro conjunto está em
[`bench/mirror/abstractions.dart`](../bench/mirror/abstractions.dart). Examinado em 24/12 (o
código gerado, não o tempo; JS em `-O4`, nativo arm64 com `--optimize`):

| Programa | dart2js 3.14.5 | JS do DartForge | Nativo do DartForge |
|---|---|---|---|
| `viaPoints`: três `Point`, um operador e um getter | `a + 10 + (b + 20)` | **três objetos, uma chamada e um getter** | sete instruções, sem objeto |
| `sumLoop`: soma de `0..n-1` | laço | laço | fórmula fechada, sem laço |
| `partial`: `Point` que só escapa num ramo | aloca só no ramo | **aloca sempre** | **aloca sempre**; 96 instruções |
| `pipeline`: `where`/`map`/`fold` | iteradores e closures | iteradores e closures | iteradores, closures e três chamadas por seletor; 371 instruções |
| `manual`: o mesmo à mão | laço simples | laço simples | laço; 428 instruções, com os caminhos genéricos |

- A saída do nativo é igual à da VM; a do JS do DartForge, com e sem o SSA, é igual à do
  dart2js (`6` onde a VM escreve `6.0`, a regra de números da web).
- As instruções do nativo foram contadas compilando o LLVM IR com `clang -O2`, sem a
  otimização na ligação que o `--optimize` faz depois.
- No JS, com o SSA ligado (etapa 2, ainda em prova), `viaPoints` fica fora do grafo
  pela recusa `operator of an object`, `pipeline` por `closure or constructor`, e em `partial`
  o grafo não usa os valores que o construtor acabou de gravar.

### 3.2 As tarefas que saem daqui

Na ordem, depois da etapa 0:

| # | Tarefa | Etapa | Fecha quando |
|---|---|---|---|
| 1 | Verificador de espelhos: um script que compila os pares e confere no código gerado o número de objetos, closures, chamadas por seletor e caixas | 1 | roda em cerca de um minuto e falha se um espelho piorar |
| 2 | Mais espelhos: closure capturada, `for`-`in`, record, enum, extension type, `String` montada por partes, `async` que não suspende. Cada um com o par que **não** pode ser simplificado (exceção, efeito na chamada, `identical`) | 1 | os pares proibidos dão a saída da VM |
| 3 | JS: operador de objeto no SSA, construtor pequeno embutido e leitura de campo trocada pelo valor recém-gravado, como o dart2js | 2 | `viaPoints` sem objeto; `partial` aloca só no ramo |
| 4 | Nativo: análise de escape parcial | 4 | `partial` aloca só no ramo, sob `--gc-stress` |
| 5 | Nativo: o acesso a campo de um objeto recém-criado não testa se ele é referência válida | 3 | some o `select` por acesso em `partial` |
| 6 | Nativo: `manual` com um caminho só quando a classe da lista é conhecida | 2 | sem chamada por seletor nesse caso |
| 7 | JS e nativo: `pipeline` vira o laço de `manual` | 5 | mesmas alocações e chamadas que o par escrito à mão |
| 8 | Avaliação parcial: função pura chamada só com constantes é executada na compilação, com limite de passos | 2 | tabela ou configuração constante vira literal |

A tarefa 3 é a única em que o dart2js já faz e nós não. Mas ela não pesa no ngx_next: nas
2.232 funções da página de medição, nenhuma é recusada por `operator of an object`, e no
código quente os dois compiladores criam praticamente os mesmos objetos. Lá o que mais pesa é
o `updateView` (cerca de 682 ms por carga contra 515 do dart2js), que vem antes no JS.

## 4. As etapas

### Etapa 0: zerar os defeitos (em andamento; condição para todas as outras)

| Item | Situação em 24/12 |
|---|---|
| `corpus/js` 411 e 412 no nativo: membros privados de mesmo nome em bibliotecas diferentes | corrigidos no diff 14; passam em AOT no Mac; faltam `--gc-stress` e JIT |
| 420 e 421 no nativo: conversões que faltam em valores `dynamic` | diff 11 escrito; depende da correção dos operandos `dynamic` na inferência |
| 283, 284, 285, 288 e 379 no nativo: programas com erro que deviam ser recusados | diff 7 escrito, por provar |
| SSA do JS, etapa 2, com o verificador ligado | em prova |
| Defeitos abertos em [PENDENCIAS.md](PENDENCIAS.md) (JS10 a JS34) | em lote, um corpus por defeito |

**Fecha quando:** `corpus/native` e `corpus/js` passam inteiros no nativo em AOT, AOT com
`--gc-stress` e JIT; o corpus JS passa em todos os níveis; o SSA passa na prova completa
com o verificador; e o workflow Heavy fica verde.

### Etapa 1: verificador da HIR e medição (primeiro trabalho depois da etapa 0)

**Verificador.** O nativo já tem peças, em `crates/emit_native/src`:

| Peça | O que confere | O que falta |
|---|---|---|
| `optimize/arc/ssa.rs` | alvos, definição única, ordem no bloco, dominância e `phi` por aresta, para todas as instruções | só roda nos planos do modo ARC; não confere os tipos físicos em geral |
| `lower/verifier.rs` | representação e tags | roda uma vez, na saída da conversão para a HIR |
| `contracts/ssa.rs` | CFG, dominância, `phi` e tipos exatos | só aceita um subconjunto das instruções |
| `llvm/verify_shadow.rs` e `llvm/verify_maps.rs` | as raízes do coletor, já no LLVM IR | não veem a HIR |

Nenhuma roda depois de cada passe do modo padrão. O verificador novo parte do
`optimize/arc/ssa.rs`, sai do ARC e passa a conferir, em todas as instruções:

- **CFG:** terminadores, alvos existentes, predecessores;
- **SSA:** uma definição por valor, definição que domina o uso, ordem dentro do bloco, e o
  valor de cada entrada de `phi` disponível na sua aresta;
- **tipos físicos** de operandos, `phi`, argumentos e retorno;
- **exceção pendente:** conferida depois de cada operação que pode lançar.

**Conferência por transformação (31/12).** Um grafo bem formado ainda pode calcular outra
coisa. Cada família de passe que apaga ou troca trabalho registra o que mudou (o que saiu, o que
entrou e o fato que autorizou), e um código separado do passe confere se a edição ficou dentro do
permitido. Recusou, descarta a rodada e mantém a versão anterior. É a ideia do `RewriteWitness`
do Blood de anomalyco, que lá cobre quatro casos. Não é prova geral de equivalência.

Roda depois de cada passe nos testes, no corpus e por `DARTFORGE_HIR_VERIFY=1`; fica
desligado na produção para não custar compilação. Acompanham:

- o gerador de programas aleatórios (`scripts/fuzz-js-ssa.py`) também contra o nativo;
- defeitos plantados na HIR que o verificador ou o corpus têm de pegar, como já se faz em
  `scripts/mutate-js-ssa.py`.

**Medição.** Refazer a tabela do §2 contra o Dart 3.6.2 e o 3.14.5, e contra Swift e Go nos
núcleos em que o algoritmo é o mesmo (com entrada lida em execução, para o otimizador não
resolver o laço na compilação). Contar, por ponto do programa e em execução: objetos e
bytes alocados, caixas numéricas, chamadas por seletor e verificações de tipo. A ordem das
etapas 2 a 6 é revista com esses números.

**Onde o tempo da memória vai (31/12).** Contadores opcionais, desligados nas rodadas
cronometradas, partindo de `DARTFORGE_GC_TRACE` e `DARTFORGE_GC_MEMORY`:

- no compilador, por ponto de alocação, o motivo de `optimize/escape.rs` ter recusado o objeto:
  chamada, retorno, `phi`, gravação em outro objeto, identidade, captura ou índice desconhecido;
- no runtime, o tempo de cada fase da coleta (raízes, cartões e lembrados, marcação,
  *ephemerons*, finalização, varredura), os bytes alocados, sobreviventes e promovidos e a
  ocupação das páginas;
- pausas das coletas menores e completas, separadas: quantidade, p50, p95, p99 e máximo.

O teto do ganho sai daí antes de se escrever código. Se a marcação for 8% do tempo total,
cortá-la pela metade economiza no máximo 4%.

### Etapa 2: chamadas (alvo, efeitos, inlining)

- **Alvo único pelo mundo fechado também nos membros do SDK.** Em 18/10 uma chamada como
  `m['id']` ou `moveNext()` só virava direta quando a biblioteca fechava o membro, não
  quando o programa só tinha uma implementação viva.
- **Resumo de efeitos entre funções.** No nativo, `optimize/effects.rs` só resume exceções:
  falta quem lê e escreve campos, listas e estáticos. No JS, o SSA assume o pior caso:
  `effects()` em `emit_js/src/ssa/host.rs` devolve `SideEffects::ALL`; a interface para o
  resumo já existe em `js_ir/src/global.rs`. Primeiro uso: não repetir uma leitura de campo
  quando a chamada no meio comprovadamente não o altera.
- **Inlining por custo que some**, e não só por tamanho; braços iguais de um despacho
  compartilhados em vez de copiados.

### Etapa 3: representação dos valores

- `int` e `double` sem caixa em campos, parâmetros, retornos e `num` local.
- Versões especializadas de funções e coleções genéricas (`int`, `double`, referência),
  mantendo a versão genérica e os tipos reificados. Só onde o perfil ou o número de usos
  paga o código a mais.
- Verificações de tipo redundantes eliminadas com a inferência global.

É a etapa que ataca o kernel de cor.

### Etapa 4: alocação

- **Análise de escape parcial.** Hoje `optimize/escape.rs` desiste do objeto inteiro se
  algum caminho o deixa escapar (argumento, retorno, `phi`, gravação em outro objeto). O
  objeto passa a existir só no caminho em que escapa. Ordem: objeto simples com um ramo de
  escape; depois `phi` por campo; depois referências, com raízes e barreiras conferidas sob
  `--gc-stress`; por fim laços e `try`. A avaliação dos argumentos, os efeitos do construtor
  e as exceções ficam onde estavam: só a reserva e o preenchimento descem para o ramo, e todos
  os nomes do objeto passam a apontar para a mesma instância. O passe equivalente da VM 3.14.5
  (`AllocationSinking_Sink`) não roda em função com `try`: ali há espaço para passar dela.
  **(31/12)** A primeira versão recusa: construtor que publica `this`, captura por closure que
  escapa, `await` no trecho, FFI, finalizador, `Expando` e referência fraca, `identical` ou
  `hashCode` de identidade, chamada de alvo desconhecido, laço e `try`. Mede-se com 0%, 1%, 50%
  e 100% das chamadas publicando o objeto; com 100%, não pode ficar mais lento que hoje.
- **Alocação do próprio runtime** (strings, listas, mapas) pelo mesmo caminho rápido dos
  objetos do programa, e política da geração jovem.
- **`async`** com menos objetos por ativação e por `await`. **(31/12)** `async_sm.rs` guarda cada
  variável local num campo; a que nunca atravessa uma suspensão não precisa de campo, e duas de
  mesma representação que não vivem ao mesmo tempo podem dividir um. Conferir a retomada por
  exceção, as capturas e o `finally`. A retenção de memória também cai: um campo que sobra
  mantém vivo o objeto para que aponta.
- **Marcação por página no coletor (31/12).** Continua o coletor geracional de hoje, sem mover
  objetos, com um heap por isolate. O experimento muda só a ordem da marcação completa: em vez
  de seguir um objeto por vez pela memória, junta os que caíram na mesma página de 64 KiB e os
  visita em ordem de endereço, como o Green Tea do Go. A lista ligada, que não ganha com isso,
  fica no caminho direto atual. Antes de liberar memória, um marcador de referência separado
  tem de achar o mesmo conjunto de objetos vivos. Só entra se a medição da etapa 1 mostrar que
  a marcação pesa. Depois, e só se o p99 pedir: marcação paralela durante a pausa, com limite
  global de *threads*; e marcação incremental, que exige outra barreira de escrita, porque a de
  hoje não vê as gravações entre objetos velhos.

É a etapa que ataca árvores e async.

### Etapa 5: coleções e laços

`where`, `map`, `fold` e `for`-`in` sobre lista conhecida viram um laço sem iterador, sem
closure e sem caixa por elemento, mantendo a avaliação preguiçosa, a ordem dos callbacks,
as exceções e o `ConcurrentModificationError`. Depende das etapas 2 a 4. Em seguida,
conferências de índice provadas por intervalo e SIMD nos laços que ficarem simples.

**Regras algébricas verificadas (31/12).** Depois da fusão, `pipeline` calcula
`s += v * 3` nos positivos. Para `int` de 64 bits com volta, somar `v` e multiplicar o total por
3 dá o mesmo resultado, e sobra uma multiplicação no lugar de uma por elemento. Numa medição
externa, só com LLVM IR escrito à mão, o ganho foi de 17% a 22% enquanto os dados cabem no
cache e nenhum com 64 MiB; o LLVM não achou a troca sozinho. Não é medição nossa. Condições:

- cada regra é escrita uma vez, provada fora da compilação (Z3 ou Alive2) e guardada com a sua
  prova; a compilação só confere se as hipóteses valem ali. Nada de *solver* a cada compilação;
- vale para `int` no nativo. **Não vale** para `double` (ordem das somas, `NaN`, `-0.0`) nem no
  JavaScript, onde `[2^53, 1]` já separa as duas contas;
- as instruções saem com volta modular, sem prometer ao LLVM que não há estouro;
- a lista tem de ser uma implementação conhecida: quem implementa `List` pode redefinir
  `where` e `iterator`. Classe desconhecida segue a cadeia original.

**Cópias (31/12).** Um laço de cópia só vira `memcpy` se as áreas forem comprovadamente
separadas. Duas vistas do mesmo `ByteBuffer` podem se sobrepor sendo objetos diferentes, e
`memmove` não serve no lugar do laço crescente que propaga o byte recém-escrito. Se houver
`RangeError` no meio, as escritas anteriores têm de aparecer.

### Etapa 6: perfil de execução (PGO)

Um executável instrumentado grava contagens, classes de receptor e ramos; a compilação
seguinte usa o perfil para inlining, despacho com guarda para a classe frequente,
especialização da etapa 3 e ordem do código. Perfil de outra versão do programa é
descartado. Treino e avaliação usam cargas diferentes.

### Etapa 7: experimentos

Só começam quando as anteriores estiverem medidas, e fora do caminho normal de compilação:

- **e-graphs acíclicos** (a forma usada no Cranelift) em trechos aritméticos puros da HIR;
- **Alive2** para conferir as simplificações aritméticas que nós mesmos escrevemos;
- **busca de sequências SIMD** (Minotaur) nos kernels de imagem do dart_ui, com o resultado
  gravado como regra depois de verificado;
- **layout de objetos guiado por perfil**.

## 4.1 O modo ARC: mantido, com o Swift como meta (31/12)

Decisão do proprietário em 31/12/2026: o modo `--memory arc` é parte do produto. Ele é mantido
correto e otimizado até ter desempenho **igual ou superior ao do Swift**. O coletor geracional
continua o padrão enquanto for o mais rápido; a escolha é revista com medidas.

**Onde está** (01/11, ciclos por pedido no servidor HTTP; [ARC-IMPLEMENTACAO.md](ARC-IMPLEMENTACAO.md) §9.4):

| Servidor | Coletor | ARC | Razão |
|---|---:|---:|---:|
| `dart:io` | 123 mil | 306 mil | 2,5 |
| cru | 56 mil | 98 mil | 1,7 |

Ainda **não há** medida nossa contra o Swift: é o primeiro passo.

**O que o Dart exige e o Swift não.** Um ciclo de objetos no Swift vaza, e quem programa o evita
com `weak`. Em Dart ele tem de ser liberado, e um pedido do `dart:io` já é um ciclo. A rodada de
ciclos faz parte do custo e da comparação.

**Onde dá para passar o Swift.** O Swift conta com operações atômicas por padrão, porque o objeto
pode ser visto por outra *thread*; aqui cada isolate tem o seu heap e a contagem é comum. E o
mundo fechado deixa ver o programa inteiro, enquanto o Swift para na fronteira do módulo.

| # | Trabalho | Fecha quando |
|---|---|---|
| A1 | Correção: N179 (valor em uso liberado num `Expando`), N25, e o corpus com ARC em toda prova do nativo | corpus inteiro em ARC normal, com coleta forçada e com auditoria |
| A2 | Medir contra o Swift 6 com `-O`, no mesmo Mac: árvores, lista ligada, mapas, textos, closures, async e servidor. Mesma estrutura de dados e de classes nos dois | tabela com tempo, instruções, retenções por operação e memória |
| A3 | O custo que existe **sem** contar: quadros donos, ABI de listas e campos, escopos nativos. Era 2,7 vezes o coletor antes da última rodada | o modo sem contagem empata com o coletor |
| A4 | Menos contagens: parâmetros emprestados por padrão, posse transferida no último uso, pares que se anulam também entre blocos e entre funções, com os resumos da etapa 2 | retenções por operação iguais ou menores que as do Swift |
| A5 | Classe que comprovadamente não participa de ciclo não entra na lista de candidatos | a rodada de ciclos some dos programas sem ciclo |
| A6 | Reuso no lugar (Perceus): o objeto que morre com um só dono dá a memória ao próximo de mesmo tamanho | menos alocações nas árvores e nas transformações de coleção |
| A7 | Rodada de ciclos em pedaços, com orçamento por pausa | p99 da pausa menor que o do coletor |

O escape parcial, a remoção de objetos temporários e a fusão de laços (etapas 4 e 5) valem para
os dois modos, e cada passe é provado nos dois.

## 5. O que foi avaliado e fica de fora

| Ideia | Por quê |
|---|---|
| Trocar o coletor pelo ARC **como padrão, hoje** | O ARC atual gasta de 1,7 a 2,5 vezes os ciclos do coletor por pedido HTTP (01/11). O modo ARC **não** sai: ele é mantido e otimizado, com meta e plano próprios (§4.1). |
| Raízes por mapas de pilha como padrão | Medido em 30/10: 25% mais instruções por pedido HTTP, árvores 43% mais lentas e executável 73% maior no macOS. Só volta com a forma em registrador funcionando nesse alvo. |
| Coletor que move objetos em paralelo com o programa (ZGC, Shenandoah) **(31/12)** | Cobra uma barreira em cada leitura de referência e exige memória de folga. Os nossos heaps são pequenos e um por isolate. |
| LXR sobre Immix **(31/12)** | Mover objetos exige corrigir raízes, ponteiros derivados, registros nativos e tabelas laterais, e hoje os endereços são estáveis. A contagem adiada do LXR não é a que medimos, então o assunto fica em aberto: volta se a medição mostrar fragmentação ou lixo velho retido. |
| Heap privado por pedido HTTP (Iso) **(31/12)** | Cada isolate já tem o seu heap e coleta sem parar os outros, que é a maior parte do ganho. Por pedido, o `await` mistura as continuações e um cache ou um *timer* mantém objetos vivos depois da resposta. |
| Tipo por valor com vários campos (`struct`) **(31/12)** | A linguagem não tem. Uma lista que guarda duas vezes a mesma instância tem de continuar mostrando isso em `identical` e nas gravações. Fica só como representação interna, quando se prova que ninguém observa a identidade. |
| Reinventar um programa inteiro por síntese **(31/12)** | A equivalência de dois programas quaisquer é indecidível. O caminho é o desta página: trechos delimitados, operações reconhecidas e regras provadas uma a uma. |
| Trocar a HIR por RVSDG ou MLIR | Reescrever a base sem ganho medido. As regiões do SSA do JS e a HIR tipada já guardam o que as etapas acima precisam. |
| Modelo poliédrico | Programas Dart comuns têm poucos laços aninhados regulares. Reavaliar se a medição do dart_ui mostrar um. |
| Heurísticas aprendidas (MLGO) | Precisa antes de heurística própria boa e de uma base grande de medições. |
| BOLT no executável gerado | A documentação que lemos cobre só ELF ([PESQUISA-OTIMIZACAO.md](PESQUISA-OTIMIZACAO.md) §15): não serve ao macOS nem ao Windows. A ordem do código vem do PGO da etapa 6. |

## 6. Leituras, por etapa

| Etapa | Trabalhos |
|---|---|
| 1 | Lopes et al., *Alive2* (PLDI 2021); Yang et al., *Csmith* (PLDI 2011); Le et al., *EMI* (PLDI 2014) |
| 2 | Dean, Grove e Chambers, *CHA* (ECOOP 1995); Bacon e Sweeney, *RTA* (OOPSLA 1996); Prokopec et al., inlining incremental (CGO 2019) |
| 3 | Leroy, *Unboxed Objects* (POPL 1992); Kennedy e Syme, genéricos do CLR (PLDI 2001); D'Souza et al., *TASTyTruffle* (OOPSLA 2023) |
| 4 | Stadler et al., *Partial Escape Analysis* (CGO 2014); Choi et al., *Escape Analysis* (OOPSLA 1999); Blackburn e McKinley, *Immix* (PLDI 2008); equipe do Go, *The Green Tea Garbage Collector* (2025); Zhao et al., *LXR* (PLDI 2022); Qiu e Blackburn, *Iso* (PLDI 2025) |
| 5 | Coutts et al., *Stream Fusion* (ICFP 2007); Møller e Veileborg, *Streamliner* (OOPSLA 2020); Bodík et al., *ABCD* (PLDI 2000) |
| 6 | Hölzle e Ungar, *type feedback* (PLDI 1994); Pettis e Hansen, *code positioning* (PLDI 1990) |
| 7 | Willsey et al., *egg* (POPL 2021); Fallin, *aegraphs* (EGRAPHS 2023); Liu et al., *Minotaur* (OOPSLA 2024); Kloibhofer et al., externalização de campos (ECOOP 2025) |
