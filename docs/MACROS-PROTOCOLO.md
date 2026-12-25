# Macros: hospedeiro, executor nativo e o serviço `macro.*` do `dfexec/1`

Contrato dos passos P7–P11 do plano "Dart 3.7–3.13 e macros". **Estado
(2026-09-23, rodada de macros)**: augmentations (P7), a API de macros
reescrita (P8, lado Dart) e o hospedeiro (P9, lado Rust) implementados; o
executor **nativo** espera o backend nativo compilar o que a API usa (§3).
Placar em §8. **Substitui** `docs/historico/MACROS-ARQUITETURA.md` §"herdar as
fases, descartar o transporte" e a Q4 (D8). Decisões de base em
[`VERSOES-LINGUAGEM.md`](VERSOES-LINGUAGEM.md) §0; compatibilidade com a
toolchain oficial em [`MACROS-COMPATIBILIDADE.md`](MACROS-COMPATIBILIDADE.md).

## 1. O que se implementa

* **API e comportamento observável**: o da 1ª geração que o SDK 3.6.2 executa
  com `--enable-experiment=macros` (D5) — `package:macros` 0.1.3-main.0 /
  `_macros` 0.3.3. Caso de aceite: `@JsonCodable` do `package:json` 0.20.4.
  **A API é reescrita por nós** (D3) em `packages/macros` (pacote `macros`,
  mesma superfície pública), seguindo
  `references/dart-language/working/macros/feature-specification.md` e usando
  o `_macros` 0.3.3 só como referência de forma; não vendorizamos `_macros`.
  O `json.dart` do `package:json` 0.20.4, **sem mudança**, passa no analyzer
  oficial 3.6.2 contra ela com zero problemas.
* **Oráculo**: a VM 3.6.2 (saída do programa) e o texto de augmentation que o
  CFE 3.6.2 gera, **byte a byte**. O texto é o que o CFE grava na tabela de
  fontes do `.dill` (`buildMergedAugmentationLibraries`, URI
  `dart-macro+<biblioteca>`), extraído por `scripts/oracle_augmentation.dart`
  (`dart compile kernel --enable-experiment=macros` e depois o script).
* **Divergências spec × CFE 3.6.2** (vale o CFE, D9), todas medidas:
  * sem embrulho de corpo nem `augmented()`;
  * sem `evaluate(Code)`/`DartObject` nem `Resource` (espaço reservado no
    protocolo); aspect macros fora;
  * **listas de introspecção na ordem de declaração**, não lexicográfica
    (`:720-733`): o `fieldsOf` do CFE percorre os membros em ordem de fonte, e
    o texto do `@JsonCodable` sai nessa ordem (`nome, idade, apelido, notas`);
    ordenar mudaria o texto;
  * o que o CFE 3.6.2 não implementa, o hospedeiro também recusa com erro de
    implementação (`topLevelDeclarationsOf`, `valuesOf`), e o que ele
    simplifica, o hospedeiro reproduz (`hasBody` sempre verdadeiro, metadados
    vazios, sem parâmetros de tipo em métodos e construtores, retorno de
    construtor omitido, `typesOf` só com classes, `resolveIdentifier` só com
    membros locais da biblioteca);
  * ordem de execução da fase 1 e 3: a da diretiva `library` primeiro (a spec
    diz depois) — §4.

## 2. Regra governante (PLANO.md, 2026-09-23) — como este desenho a cumpre

1. **Custo zero para quem não usa.** O outline anota as classes `macro`
   (`Program::classes_macro`) na mesma passada que cria os elementos; sem
   nenhuma, o `compile-js` nem chama o hospedeiro (`macros_host::tem_macros`,
   um `is_empty`), e `aplicacoes::detectar` volta na primeira linha. Sem
   `--enable-experiment=macros`, `macro class` nem é aceita. O carregador só
   procura `x.macro.dart` quando há fontes geradas em memória. Portão
   estrutural: `macros_host::sessoes() == 0` num programa sem macro (teste
   `sem_macro_nao_abre_sessao`), além do portão de tempo do corpus.
2. **Uma infraestrutura só**: o protocolo é o `dfexec/1` dos builders
   (docs/BUILD-PROTOCOLO.md), com as macros como o serviço `macro.*` (§5). O
   mesmo enquadramento, o mesmo handshake, o mesmo processo executor.
3. **Executor persistente e quente**: um processo por sessão, iniciado só se
   há aplicação; as instâncias são criadas uma vez por (macro, construtor,
   argumentos) e servem às três fases.
4. **Só reexecuta o que mudou**: com um `CacheDeMacros`, cada execução grava
   o pedido e as consultas com a impressão digital das respostas, e a
   compilação seguinte revalida antes de ir ao executor (§6). O executor só
   é iniciado se alguma aplicação precisar rodar. Falta ligar o cache no
   `dartforge dev` (P10), que ainda não aplica macros.
5. **Paralelo onde a spec permite**: o protocolo já numera pedidos e
   consultas por execução (várias execuções em voo são possíveis); a sessão
   ainda executa uma por vez.
6. **Nada de contabilidade em disco**: o texto vive em memória
   (`<biblioteca>.macro.dart` em `elements/src/gerado.rs`); o disco só recebe
   o que o usuário pede (`dartforge macros --materialize`).
7. **Orçamentos medidos**: entram quando houver executor (§8).

## 3. Quem executa: o executor nativo (D4)

A macro é Dart do usuário. Ela é compilada pelo **nosso** `emit_native` e
executada pelo **nosso** executor — o JIT ORCv2 sobre o mesmo IR
(`crates/jit`) ou o AOT — num **processo separado** (sandbox da spec,
`:1226-1234, :1302-1395`), falando `dfexec/1` por stdio. Não há Node, motor
JS embutido nem runtime de terceiros. `int` tem a semântica da VM (64 bits).

**Estado**: o trait `executor::ExecutorMacros` tem três implementações:

| implementação | uso |
|---|---|
| `Indisponivel` | diagnóstico quando nenhum executor foi configurado; não é o caminho normal do JS com macro |
| `ExecutorDfexec<C: Canal>` | o cliente `macro.*` sobre qualquer canal: processo (`CanalDeProcesso`), gravação (`CanalGravador`) ou sessão gravada (`CanalGravado`, o executor falso dos testes) |
| `vm::iniciar` | executor de materialização e caminho padrão de `compile-js`/`jsprod`: executa a nossa API numa VM Dart (MACROS-COMPATIBILIDADE.md) e recarrega a augmentation em memória |
| `nativo::iniciar` | **o executor nativo (D4)**: o mesmo bootstrap e o mesmo `package_config.json`, compilados pelo `dartforge compile-native` (o `emit_native`, com `--language-version 3.6 --enable-experiment=macros`) num executável em cache em `.dart_tool/dartforge/macros/<entrada>`; `dartforge macros --native`, e `DARTFORGE_MACROS_NATIVE=<dartforge com a feature nativo>` no `compile-js`/`jsprod` |

**Executor nativo (B06, 2026-09-27)**: `macros_host::nativo` compila
`packages/macros` (a API, o `executor/service.dart` e o `stdio_channel.dart`) e
as bibliotecas das macros com o *bootstrap* do `vm::bootstrap` pelo backend
nativo do DartForge, e roda o executável num `ExecutorDfexec<CanalDeProcesso>`.
A chave do cache é o compilador (caminho, tamanho, data), o SDK e o conteúdo
de cada arquivo que o programa do bootstrap carrega fora do SDK. Medido:
`executor_nativo_bate_com_o_cfe` (`tests/json_codable.rs`) — os quatro casos
`410`–`413` do `corpus/macros` com a augmentation **igual à do CFE 3.6.2,
byte a byte**, sem VM Dart; a sessão gravada do `410` (98 mensagens
`dfexec/1`) reproduzida igual pelo executável nativo em 87 ms (a VM, 1011
ms). Compilação do executor: ~24 s na primeira vez (o runtime nativo entra
no cache), ~2,5 s depois; o executável fica em cache. O `compile-js` segue
com a VM por padrão até o executor nativo ser o padrão da distribuição (a
distribuição precisa do `dartforge` com a feature `native` e do Clang).

Bibliotecas permitidas no fecho de uma macro (`:1329-1350`):
`dart:{async,collection,convert,core,math,typed_data}`; o executor em si usa
`dart:io` (stdio), fora do fecho da macro.

## 4. Fases e ordem

Implementação: `crates/macros_host/src/{aplicacoes,sessao}.rs`.

* **Detecção**: uma anotação é aplicação se resolve para um construtor de
  classe `macro` (`@M()`, `@M.nome(…)`, `@p.M(…)`). Argumentos: literais,
  coleções de literais e, o resto, `Code` com o texto da expressão.
* **Ordem na declaração**: da direita para a esquerda; membros (campos e
  métodos, depois construtores) antes do tipo.
* **Ordem entre declarações** (a do CFE 3.6.2, `kernel_macro_macro.dart`):
  * tipos e definições, por biblioteca: diretiva `library`, funções e
    variáveis de topo, e, por classe na ordem do fonte, membros e classe;
  * declarações: as classes na ordem da hierarquia (supertipos antes), e só
    então as de biblioteca e de topo.
* **Fases e recarga**: depois da fase 1 o texto parcial entra no programa;
  na fase 2 **cada** resultado não vazio entra antes da próxima aplicação (o
  CFE cria uma biblioteca de augmentation por resultado); depois da fase 3, o
  texto final. A recarga é a carga comum do `elements` com a geração em
  memória, e a augmentation entra como `UnitRole::Augmentation` depois das
  partes (`load.rs`, `anexar_augmentation_de_macro`).
* **Recarga por diferença** (`aplicar_incremental`, usada pelo
  `compile-js`): antes de cada recarga as unidades do programa anterior vão
  para um `elements::unidades::CacheUnidades` (o da sessão residente do
  `dev`), a augmentation de macro sai dele, e o carregador só analisa de novo
  o que não está guardado — na prática, só o `<biblioteca>.macro.dart`. O
  texto continua montado de todos os resultados (a montagem é ~1% do tempo,
  §8), porque o texto intermediário da fase 2 tem de ser o mesmo que a
  compilação limpa carrega. `aplicar` (materialização) mantém a recarga
  completa; as duas dão o mesmo programa e o mesmo texto (teste
  `sem_cache_e_com_cache_dao_o_mesmo`), e o JS do `411` é idêntico.
* **Identificadores estáveis**: o id de um identificador é o de uma
  `modelo::Chave` textual (biblioteca, dono, nome, tipo), resolvida de novo
  no programa corrente a cada uso — os ids do `elements` mudam a cada recarga,
  e a Regra 1 funde por identificador. Os ids são sequenciais na ordem de
  uso (os da sessão gravada, que o builder Dart reproduz); com cache, a
  tabela vive no cache entre compilações, então um identificador novo ganha
  id novo sem deslocar os outros.
* **Texto** (`montagem.rs`, `:288-487`): as declarações de topo na ordem dos
  resultados; tudo o que aumenta um tipo fundido num `augment <tipo>` (Regra
  1), tipos na ordem de primeira aparição por categoria; identificador vira
  `prefixN.Nome` (import com prefixo na ordem de primeiro uso; o nome-base é o
  primeiro de `prefix`, `prefix0`, … que não aparece no texto), `this.` para
  membro de instância sem receptor, `prefixN.Classe.nome` para estático e
  construtor. Cabeçalho `augment library '<uri>';` (a forma do CFE; a
  materialização troca pela da versão do SDK). A Regra 3 da spec (linha em
  branco) **não** é a do CFE: ele separa com `\n` só, e vale o CFE.
* **Erros**: diagnóstico da macro (`Severity.error`), exceção de
  implementação e falha do executor viram erro **na anotação**
  (`<unidade>: aplicação de @Macro: …`); aviso e informação vão para a saída.

## 5. O serviço `macro.*`

Transporte e handshake: os do `dfexec/1` (BUILD-PROTOCOLO.md §1–§2), com
`"services": ["macro"]`. O executor responde ao `hello` com as macros do
bootstrap (`macros: [{macro: "uri#Classe", constructors: [...]}]`).

Hospedeiro → executor (numerados pelo hospedeiro):

* `macro.instantiate {id, macro, constructor, arguments: {posicionais,
  nomeados}}` → `macro.instance {id, instance, interfaces}` — `interfaces`
  são os nomes das interfaces de macro que a instância implementa
  (`ClassDeclarationsMacro`…), com que o hospedeiro decide as fases.
  Argumento: `{t: null|bool|int|double|string|lista|set|mapa|codigo|tipo,
  v}` (`int` em texto, para os 64 bits);
* `macro.execute {id, instance, phase: tipos|declaracoes|definicoes, target,
  model}` → `macro.result {id, result}`; o `model` traz as
  bibliotecas e, para classe, a **pré-busca** dos membros
  (`members: {"<id>": {fields, methods, constructors}}`): o `@JsonCodable` não
  faz ida e volta para eles;
* `macro.discard {instance}`; `end`.

Executor → hospedeiro, durante uma execução: `macro.query {id, execution,
kind, args}` → `macro.response {id, value}` ou `{id, error: {kind:
implementation|cycle|unexpected, message}}` (vira a `MacroException`
correspondente na macro). Consultas: `resolveIdentifier {uri, name}`,
`declarationOf {ident}`, `members {owner, kind}`, `typesOf {library}`,
`topLevelDeclarationsOf`, `resolve {type}` → `{key, declaration, args}`,
`isExactly {a, b}`, `isSubtypeOf {a, b}`, `asInstanceOf`, `inferType
{key}`. A `key` de um `StaticType` é um apelido do tipo: tipos iguais
têm a mesma chave (a comparação é estrutural), para que a resposta de
`resolve` não dependa de quantos `resolve` vieram antes (§6). `inferType`, `asInstanceOf` e subtipo com argumentos de tipo
respondem erro claro: dependem do `crates/types` (pedido ao dono).
Reservados: `avaliar {codigo}` (`evaluate`) e `recurso {uri}` (`Resource`).

**Modelo** (JSON): identificador `{id, name}`; tipo `{t: named, ident,
args, nullable}` | `{t: function, …}` | `{t: record, …}` | `{t: omitted,
key}`; declaração `{k: class|mixin|enum|extensionType|typedef|tparam|
method|constructor|field|function|variable|parameter|enumValue, ident, lib, …}`
com os campos da API (`abstract`, `final`, `superclass`, `interfaces`,
`positional`, `named`, `return`, `style`…); biblioteca `{k:
library, id, uri, version}`; argumentos de aplicação `{positional, named}`,
cada um `{t: null|bool|int|double|string|list|set|map|code|type, v}`; fases
`types`, `declarations`, `definitions`.

**Resultado**: `{diagnostics, exception, enumValues, extends, interfaces,
library, mixins, newTypes, types}` (diagnóstico `{severity, message,
context, correction}`, mensagem `{text, target}`, exceção `{kind, message,
stackTrace}`), com os mapas do
`MacroExecutionResult` como **listas de pares** `[id do tipo, [código…]]`
(a ordem de inserção é a da montagem). Código: `{k: CodeKind, p: [partes]}`,
parte = texto, `{i, n}` (identificador), `{o}` (tipo omitido) ou código.
O executor devolve o código **estruturado**; o texto é montado no hospedeiro
(§4), que precisa dele para a recarga de qualquer jeito, e onde a resolução
dos identificadores é local. As declarações `augment` que os builders da fase
3 formam (`functionAugmentation`, `variableAugmentations` em
`executor/result.dart`) têm o texto do CFE 3.6.2.

## 6. Cache de expansões (`crates/macros_host/src/cache.rs`)

Implementado em memória; `aplicar_incremental(…, Some(&mut cache))`. A
disciplina é a do motor de build (BUILD-MOTOR.md §4): consultas gravadas,
revalidação só delas, corte pela saída.

* **Chave** = identidade **estável** da aplicação (biblioteca, alvo pela
  `Chave` textual, `uri#Classe`, construtor, argumentos e o ordinal entre
  anotações idênticas no mesmo alvo — nada de índice ou intervalo da AST) e
  a fase.
* **Dependências gravadas**:
  * a impressão digital (blake3) do pedido `macro.execute`: versão do
    hospedeiro, identidade do executor (dada em `CacheDeMacros::novo`),
    identidade da implementação da macro (o fonte de todas as unidades do
    fecho de imports e exports da biblioteca da macro; as do SDK pela URI),
    construtor, argumentos, fase, alvo e **modelo com os membros
    pré-carregados**. O número da instância fica de fora (é do processo);
  * cada `macro.query`, na ordem, com a impressão digital da resposta —
    inclusive as negativas (erro "não existe", p. ex. `resolveIdentifier`
    de um nome ausente) e as coleções na ordem que o executor viu;
  * as interfaces de macro de cada instância, para decidir as fases sem
    `macro.instantiate`.
* **Revalidação**: o hospedeiro monta o pedido de novo; impressão igual, as
  consultas gravadas são refeitas contra o programa corrente, parando na
  primeira que responde diferente. Tudo igual → o resultado gravado entra
  **sem enviar nada ao executor**; senão a macro roda e o registro é trocado.
  A macro é tratada como função determinística do que recebeu (sem E/S fora
  de `Resource`; estado da instância entre fases não é garantido pela spec).
* **Executor preguiçoso**: `iniciar` e as instâncias só acontecem quando uma
  aplicação precisa rodar (ou quando as interfaces de uma instância não
  estão no cache). Numa compilação limpa a sequência de mensagens é a de
  sempre (a sessão gravada do 410 é reproduzida igual com o cache ligado).
* **Ids estáveis entre compilações**: a `Tabela` e os `StaticType` vivem no
  cache; um identificador novo (um campo acrescentado) ganha id novo sem
  deslocar os outros, então uma edição que a aplicação não observa não muda o
  pedido nem as respostas dela.
* **Saída igual não propaga**: a propagação entre macros é só pelo programa;
  se uma aplicação roda de novo e dá o mesmo resultado, o programa que as
  seguintes veem é o mesmo e elas continuam valendo
  (`Medicao::reexecutadas_iguais`).
* **Poda**: depois de uma compilação sem erro, saem os registros das
  aplicações que não existem mais.
* **Onde vive**: em memória, com quem compila várias vezes no mesmo processo.
  Nada em disco: o motor de build só grava o estado das próprias ações
  quando o usuário pede (`BUILD-MOTOR.md` §4.1), e a regra
  governante 6 proíbe contabilidade em disco. O `compile-js` é uma passada
  só e usa `aplicar_incremental` sem cache (só a recarga por diferença).
* **Aceite** (`tests/cache.rs`, executor falso em Rust com três macros que
  usam o protocolo de verdade): recompilação sem mudança não executa macro nem
  toca o executor; corpo de método editado reutiliza tudo; campo novo e função
  de topo antes inexistente invalidam só quem os observou; `toJson` novo em
  `A` reexecuta `@Rotulo(A)` (mesmo resultado) e o consumidor que lê os
  métodos de `A`; campo novo em `A` reexecuta `@Rotulo(A)` com saída igual e
  **não** o consumidor; editar a biblioteca da macro invalida as aplicações
  dela; em todos, textos, ordem das expansões (`Saida::expansoes`) e
  diagnósticos iguais aos de uma compilação limpa. No 410
  (`cache_reaproveita_o_json_codable_sem_executor`): a segunda compilação
  reaproveita as 8 expansões sem executor e o texto é o do CFE.

## 7. Corpus de macros

`corpus/macros/`, job `macros` do `heavy.yml` (VM e DDC 3.6.2 com
`--enable-experiment=macros`, e 3.13.4 para a forma `part of`):

* `400`–`405` — augmentations escritas à mão (AUGMENTATIONS.md §5);
* `410_json_codable` — pacote com `@JsonCodable`, `@JsonEncodable` e
  `@JsonDecodable` (aninhado, anulável, `List`/`Set`/`Map`, `DateTime`,
  `bool`, `num`); `esperado/modelos.augmentation.dart` é o texto do CFE 3.6.2
  e `esperado/session.dfexec` a sessão gravada do protocolo. O job de macros
  executa a fonte original nos oráculos e uma cópia com `.macro.dart`
  materializado pelo `build_runner` nos backends DartForge.
* `411_pedido_independente` — `@JsonCodable` em uma biblioteca nova, fonte
  anotada original nos quatro executores; o JS roda a macro automaticamente
  com o executor VM provisório, sem `dartforge-entrada.txt` nem preparação
  manual. O `.macro.dart` do builder também é comparado byte a byte ao CFE.
* `412_argumento_posicional` — macro própria `@Rotulo('P7')`, exercitando
  `Function.apply` e o argumento posicional do protocolo no caminho direto
  de desenvolvimento e produção. A augmentation do hospedeiro é comparada
  byte a byte com a fonte extraída do kernel pelo CFE 3.6.2.
* `413_argumentos_nomeados` — macro própria `@Etiquetas(prefixo: 'A')`,
  exercitando argumento nomeado em desenvolvimento e produção. O texto
  gerado pelo hospedeiro é comparado byte a byte com o CFE 3.6.2.
* `414_funcao_topo` — macro em função de topo (`FunctionDeclarationsMacro`),
  exercitando o modelo da função e declaração nova na biblioteca. O programa
  chama a função gerada e a augmentation é comparada byte a byte ao CFE.
* `415_variavel_topo` — macro em variável de topo (`VariableDeclarationsMacro`),
  exercitando o modelo da variável e uma função gerada que acessa seu valor.
  O programa chama essa função e o texto é comparado byte a byte ao CFE.
* `416_definicao_funcao` — `FunctionDefinitionMacro` substitui o corpo de
  uma função de topo na fase 3. A VM executa o corpo aumentado e o texto
  estruturado pelo hospedeiro é comparado byte a byte ao CFE 3.6.2.
* `417_aug_substitui_corpo` — `import augment` manual sob `macros` substitui
  corpo já completo, também aceito pelo CFE 3.6.2; protege a semântica da
  fase 3 além do nome `<biblioteca>.macro.dart`.
* `418_definicao_metodo` — `MethodDefinitionMacro` substitui o corpo de um
  método de instância na fase 3; VM, JS dev e JS produção executam o novo
  corpo, com augmentation comparada integralmente ao CFE.
* `419_definicao_construtor` — `ConstructorDefinitionMacro` substitui o
  corpo de construtor já completo; o estado final do objeto é comparado nos
  executores e a augmentation, byte a byte com o CFE 3.6.2.
* `420_fase_tipos` — `ClassTypesMacro` declara uma classe nova na fase 1; a
  biblioteca usa o tipo gerado, e o hospedeiro compara o texto integral com
  o CFE 3.6.2.
* `421_macro_part` — anotação em declaração de uma `part`, com macro
  importada pela biblioteca principal; a augmentation pertence à biblioteca
  e é comparada integralmente ao CFE 3.6.2.
* `422_macro_biblioteca` — `LibraryDeclarationsMacro` anotada na diretiva
  `library` declara uma constante de topo usada pela própria biblioteca; a
  augmentation é comparada integralmente ao CFE 3.6.2.

## 8. Placar (medido nesta rodada)

* augmentations: 6/6 do `corpus/macros/40*` batem com o oráculo (3.6.2 e
  3.13.4) no perfil de desenvolvimento;
* API: `json.dart` do `package:json` 0.20.4 analisado contra `packages/macros`
  pelo analyzer 3.6.2: 0 problemas;
* hospedeiro: augmentation montada **igual à do CFE 3.6.2, byte a byte**, no
  `410_json_codable` (4 classes, 3 macros, 62 linhas) — pela VM (executor de
  materialização, teste `vm_executa_a_macro_e_bate_com_o_cfe`) e pela sessão
  gravada sem executor (teste `sessao_gravada_reproduz_o_texto_do_cfe`) — e
  no teste unitário da montagem (`montagem::testes`, o `Usuario` do 402);
* materialização: o `410` materializado compila no `dartforge compile-js` e
  no `dartforge-jsprod` sem executor e imprime o mesmo que a VM 3.6.2 com as macros
  (MACROS-COMPATIBILIDADE.md §3);
* custo zero: `sem_macro_nao_abre_sessao` (0 sessões, 0 recargas, executor
  nunca tocado).

### Tempo da sessão (2026-09-26)

`Saida::medicao` separa início (handshake e instâncias), modelo, execução
(sem o tempo servindo consultas), consultas, revalidação, montagem e recarga.
Teste ignorado `tests/medicao.rs`, `--release`, VM Dart 3.6.2 como executor,
Linux; o sintético tem `N` classes `@JsonCodable` de 3 campos numa biblioteca.
Colunas: (1) limpa com `aplicar` (recarga completa, o caminho anterior);
(2) limpa com `aplicar_incremental` (recarga por diferença); (3) recompilação
sem mudança com o cache; (4) recompilação com um campo novo numa classe.

| caso | etapa | total | execução | consultas | montagem | recarga |
|---|---|---:|---:|---:|---:|---:|
| 410 (4 aplicações) | 1 | 1352 ms | 94 ms (8) | 1,3 ms (85) | 0,7 ms (18 res.) | 293 ms (5) |
| | 2 | 1516 ms | 121 ms (8) | 1,3 ms | 0,6 ms | 20 ms (5) |
| | 3 | 159 ms | 0 | 0 (85 refeitas) | 0,4 ms | 18 ms |
| | 4 | 1652 ms | 47 ms (2) | 0,4 ms (19) | 0,5 ms | 19 ms |
| N=8 | 1 | 1708 ms | 126 ms (16) | 2,6 ms (168) | 1,7 ms (52 res.) | 534 ms (9) |
| | 3 | 92 ms | 0 | 0 | 1,0 ms | 24 ms |
| N=32 | 1 | 3149 ms | 277 ms (64) | 9,8 ms (672) | 15 ms (592 res.) | 2062 ms (33) |
| | 2 | 1271 ms | 234 ms (64) | 9,2 ms | 9,3 ms | 108 ms (33) |
| | 3 | 280 ms | 0 | 0 (672 refeitas) | 15 ms | 154 ms |
| | 4 | 1097 ms | 58 ms (2) | 0,4 ms (23) | 8,9 ms | 99 ms |
| N=64 | 1 | 6346 ms | 558 ms (128) | 21 ms (1344) | 59 ms (2208 res.) | 4513 ms (65) |
| | 2 | 1868 ms | 497 ms (128) | 19 ms | 35 ms | 218 ms (65) |
| | 3 | 348 ms | 0 | 0 (1344 refeitas) | 31 ms | 212 ms |
| | 4 | 1271 ms | 55 ms (2) | 0,4 ms (23) | 30 ms | 209 ms |

Leitura:

* antes, a **recarga** dominava e crescia com `aplicações × programa`: cada
  resultado da fase 2 recarregava o programa inteiro, SDK incluído (~70 ms
  por recarga no N=64). Por diferença, ~3 ms por recarga: 4513 → 218 ms;
* a **montagem** acumulada é quadrática de fato (2208 resultados montados
  para 128 expansões), mas custa 1–2% do total; fica como está (§4);
* o **início** (processo da VM, compilação do bootstrap, handshake) é de
  0,6–1,3 s e aparece em 1, 2 e 4; na 3 o executor nem é criado. O total de
  1, 2 e 4 inclui ainda criar o processo;
* com o cache, a edição de um campo reexecuta só as 2 expansões da classe
  editada (a de declarações dá a mesma saída: `reexecutadas_iguais` = 1) e
  revalida as outras refazendo as consultas (10–20 ms).

**Pendente** (registrado, não silencioso): o grafo de espera da fase 2 com
`MacroIntrospectionCycleException` (hoje a fase 2 roda na ordem do CFE, sem
espera), os erros de sombreamento (`:960-965`) e de macro aplicada no próprio
SCC (`elements/src/ciclos.rs`), `inferType`/subtipo genérico (dependem do
`crates/types`), a execução paralela na fase, o `dartforge dev`/LSP (P10,
onde o `CacheDeMacros` passa a viver entre as edições), o executor nativo
(P11) e, se a montagem crescer, a montagem incremental da fase 2.
