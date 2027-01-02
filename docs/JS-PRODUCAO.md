# Perfil de produção do backend JavaScript

O que o `dart2js` faz e nós ainda não fazíamos: pegar o programa inteiro,
provar o que dele é alcançável a partir de `main`, jogar fora o resto,
encurtar o que sobra e escrever **um arquivo**.

Este documento é o plano. Foi escrito **antes** do primeiro commit de
código, como manda `docs/historico/briefs/BRIEF-JS-PRODUCAO.md`, e traz junto as medições
que o justificam — elas mudaram a ordem de duas etapas e mostraram que uma
terceira é maior do que parecia.

> **Atualização (2026-10-01).** O piso do `dart_sdk.js` descrito aqui foi
> resolvido pelo plano seguinte, `docs/JS-PRODUCAO-SDK-PROPRIO.md`: o SDK
> passou a ser compilado pela nossa trilha, e isso é o padrão do
> `dartforge-jsprod`. O caminho deste documento continua disponível com
> `--sdk-ddc`. Os resultados estão na §12 de lá.

Referência estudada antes de escrever: `docs/PESQUISA-OTIMIZACAO.md` (a
bibliografia aplicada — RTA, Safe ICF, ThinLTO, Liška, HyFM),
`references/dart-sdk/pkg/compiler` (`universe/`, `js_backend/`,
`js_emitter/`, `deferred_load/`) e `references/oxc`. As citações de
arquivo:linha abaixo são desses fontes.

A regra que governa tudo o que vem a seguir está na primeira página da
pesquisa, e vale repetir aqui porque o perfil de produção é justamente
onde ela é fácil de quebrar:

> Compartilhar o texto, a árvore sintática ou a implementação de uma função
> **não é** a mesma coisa que transformar duas bibliotecas Dart em uma só.

Dois arquivos vendorizados byte a byte iguais têm estado global separado e
tipos de identidade distinta (`docs/PESQUISA-OTIMIZACAO.md` §3 traz o
contraexemplo pronto). O empacotador da §4 **concatena** módulos e nunca
funde bibliotecas: cada `var L$… = Object.create(dart.library)` continua
sendo uma biblioteca, com os seus símbolos privados e o seu cache de
constantes. Isso não é um detalhe de implementação, é o limite do que a
produção pode fazer.

---

## 0. O ponto de partida, medido

| o que | tamanho |
| --- | --- |
| `corpus/js/01_print.dart` pelo `dart2js -O4` | **34.923 B** |
| o mesmo pelo nosso perfil de desenvolvimento | 1.377 B de módulo **+ 7.087.858 B de `dart_sdk.js`** |

O módulo que emitimos já é menor que a saída do `dart2js`. **Todo** o
excesso é o `dart_sdk.js`, que hoje vai inteiro para o disco e inteiro para
o navegador. Qualquer conversa sobre tamanho no perfil de produção é, em
primeiro lugar, uma conversa sobre o `dart_sdk.js`.

Isso decide a ordem do trabalho e é a diferença estrutural entre nós e o
`dart2js`: **ele compila o SDK junto com o programa**. Confirmado na
referência — `dart:_js_helper`, `dart:_interceptors` e `dart:_rti` são
bibliotecas Dart comuns (`sdk/lib/_internal/js_runtime/lib/`, registradas
em `sdk/lib/libraries.json`) que passam pelo mesmo enqueuer e pelo mesmo
tree shaking do código do usuário; o que as mantém vivas são os "impactos"
declarados em `js_backend/backend_impact.dart:93`, não uma regra de
"sempre incluir". Nós ligamos contra um `dart_sdk.js` **já compilado pelo
DDC**, que é o que nos deu semântica exata de graça (`docs/EMISSAO-DDC.md`).
O preço é que o nosso mundo fechado tem de alcançar dentro de um artefato
JS pronto, não dentro de uma árvore de elementos Dart.

---

## 1. Mundo fechado

### 1.0 O algoritmo, na forma canônica: RTA

A referência mais antiga e mais direta é o **RTA** de Bacon (Berkeley,
1997), que `docs/PESQUISA-OTIMIZACAO.md` §5 põe em uma frase: **cruzar
métodos alcançáveis com classes efetivamente instanciadas, iterando até o
ponto fixo**. Tudo o que o `dart2js` faz em `universe/` é esse algoritmo
com precisão maior; tudo o que fazemos aqui é esse algoritmo sobre um
artefato JS. Os dois avisos que vêm junto são os que mais custam caro:

1. **"Não achei chamada direta" não prova que o método morreu.**
   `package:js`, tearoffs e despacho dinâmico exigem tratamento
   conservador. No nosso caso isso virou três regras concretas, e cada uma
   nasceu de um programa do corpus que quebrou: toda string que pareça um
   nome é tratada como seletor possível (porque `dart.dsend(o, "nome")`
   passa o seletor como dado); os nomes gerados pelo DDC com `#` e `|`
   contam como seletor (`C["_#new#tearOff"]`); e **operador nunca é podado
   por seletor**, porque o membro se declara `['+'](outro)` e quem chama
   escreve `p[$plus](x)` — o alias de `dartx['+']`, que não tem relação
   textual com `+`.
2. **Alcançabilidade de corpo executável, de dados e de informação de tipo
   são coisas separadas.** Uma classe pode precisar de identidade sem
   precisar de um construtor. A nossa classificação já reflete isso sem ter
   sido desenhada para: as entradas de `addRules` são alcançabilidade de
   **tipo**, as de `defineLazy(CT, …)` são de **dados** (constantes), e os
   membros de classe são de **corpo** — três condições diferentes sobre o
   mesmo símbolo.

### 1.1 O algoritmo, como o `dart2js` o faz

O `dart2js` roda um ponto fixo entre **dois conjuntos que só crescem**
(`universe/resolution_world_builder.dart:196`):

* **I** — classes instanciadas (`_instantiationInfo`, `:200`);
* **S** — seletores dinâmicos chamados, com a restrição de receptor
  (`_invokedNames`/`_invokedGetters`/`_invokedSetters`, `:214-216`).

A regra de casamento é: **um membro `m` de `C` está vivo se `C ∈ I` e
existe `s ∈ S` que se aplica a `m`**. O ponto fixo é dirigido por três
índices invertidos de pendência por nome (`:232-240`) — membros de classes
já instanciadas que ainda não foram vistos sendo chamados — para que cada
lado só consulte o outro quando muda. O laço externo
(`resolution/enqueuer.dart:283-302`) não para quando a fila esvazia: ele
reexamina as classes recém-instanciadas, porque `noSuchMethod` e as
constantes podem reabastecer a fila.

Isso é seguro porque toda aresta possível de execução vira um `*Use` num
`WorldImpact` **local** ao membro (`universe/world_impact.dart:22`), e a
única aproximação é para o lado conservador: receptor `dynamic` vira
`isAll = true`, "qualquer receptor" (`universe/world_builder.dart:187-195`).
O `dart2js` confere a invariante num modo seco
(`checkEnqueuerConsistency`, `enqueue.dart:142-156`) que refaz a descoberta
e falha por assert se achar um uso não enfileirado. **Vamos copiar essa
verificação desde o começo** — é a única forma prática de depurar um erro
de soundness num ponto fixo.

### 1.2 Onde o nosso mundo fechado vive

Duas camadas, porque temos dois corpos de código com naturezas diferentes:

**(a) Código do usuário e dos pacotes — sobre a nossa trilha semântica.**
`Program` + `OutlineTypes` + `BodyTypes` já dão tudo o que o ponto fixo
precisa: classes instanciadas (`new C(...)`, literais, `const`), membros
chamados com tipo estático conhecido, e o conjunto de nomes usados em
despacho dinâmico (que hoje o emissor já calcula quando decide entre
chamada direta, `dartx` e `dart.dsend` — `crates/emit_js/src/call.rs`).

**(b) O `dart_sdk.js` — sobre o texto JS, porque ele já está compilado.**
Essa é a decisão de projeto que este perfil introduz, e ela foi validada
por medição antes de ser escrita aqui.

### 1.3 O mundo fechado sobre o `dart_sdk.js`

O `dart_sdk.js` do DDC não é JS arbitrário: é saída de compilador, com uma
gramática pequena e regular. A varredura por caracteres (respeitando
strings, comentários e profundidade de `{}`/`()`/`[]`) parte os 7.087.858 B
em **14.735 declarações de topo, sem perder um byte** (soma das fatias =
tamanho do arquivo). Cada uma cai em uma destas formas:

| forma | o que é | símbolo |
| --- | --- | --- |
| `var core = Object.create(dart.library);` | espaço de nomes da biblioteca | `core` |
| `core.Object = class Object { … };` | classe | `core.Object` |
| `(core.Error.new = function(…){…}).prototype = …;` | construtor | liga em `core.Error` |
| `dart.addRtiResources(core.Uri, […]);` | metadado | liga no 1º argumento |
| `dart.setLibraryUri(C, I[14]);`, `dart.setMethodSignature(C, …)`, `dart.defineExtensionMethods(C, […])` | idem | idem |
| `dart.registerExtension("XMLHttpRequest", html$.HttpRequest);` | despacho nativo | liga no **2º** argumento |
| `dart.applyMixin(V, M);`, `(V[dart.mixinNew] = …)` | aplicação de mixin | liga em `V` |
| `var $length = dartx.length = Symbol("dartx.length");` | símbolo de membro de interceptador | `dartx.length` |
| `dart.defineLazy(ALVO, { get x(){…}, … })` | estáticos preguiçosos | **um por entrada**: `ALVO.x` |
| `dart.copyProperties(io, { … })` | idem | **um por propriedade** |
| `dart_rti._Universe.addRules(u, JSON.parse('{"core|List":{…},…}'))` | regras de subtipagem | **uma por chave**: `core.List` |

As três últimas linhas são sub-divisões obrigatórias: sem elas, três
declarações (o `defineLazy(CT, …)` das 549 constantes com 124 KB, o
`addRules` com 315 KB, o `copyProperties(io, …)`) referenciam o programa
inteiro e derrubam o alcance. Com elas, sobram **19.947 unidades** e apenas
**20 unidades "sempre vivas"** (6 KB), que são o `trackLibraries`, a linha
de `export` e um punhado de registros de erro do `rti`.

**Arestas.** De cada unidade se extrai o conjunto de símbolos referenciados:
identificadores qualificados `lib.Nome`, acesso por string `lib['A|b']`,
índices de constante `C[42]`/`CT.C42` e — este é o que mais importa — os
**nomes dentro de receitas rti**: a string `"core|List<core|int>"` é uma
referência a `core.List` e a `core.int` que nenhum analisador de JS enxerga,
porque `dart_rti._Universe.eval` resolve o tipo por nome em execução. É o
mesmo fenômeno que o `dart2js` trata com `type_reference.dart`; aqui ele
vira uma regra de extração de referências.

**Medição do alcance a partir de `core.print`** (o `01_print.dart`):

| granularidade | vivo |
| --- | --- |
| nada (hoje) | 6.922 KB |
| por declaração/classe | **1.546 KB** |
| por membro (protótipo, conservador) | **1.070 KB** |
| `dart2js -O4`, para referência | 35 KB |

### 1.4 Granularidade por membro, e por que ela é a mesma regra do dart2js

Na granularidade por declaração, uma classe é uma unidade só: `int` fica
vivo, logo todo o `_interceptors.JSNumber` fica vivo, logo
`core._BigIntImpl` (64 KB) entra porque algum método de `JSNumber` o usa.
Foi assim que o protótipo achou o maior desperdício — não por adivinhação,
por rastreio do caminho.

A correção é exatamente a regra da §1.1, escrita sobre o texto:

> uma unidade de membro vive se **(a classe vive)** **e** **(o seletor vive)**.

Um seletor fica vivo quando aparece numa unidade viva, em qualquer das
formas que o contrato do DDC usa: `x.nome`, `x[$nome]`, `dart.dsend(x,
"nome")`, `dart.dload`/`dput`/`dindex`. É um ponto fixo de duas condições
— a unidade só acende quando as duas acendem —, que é o mesmo mecanismo
dos `potential*` decrescentes de `universe/member_usage.dart:315-325`.

**Limite honesto**: o protótipo trata *toda string literal* de uma unidade
viva como possível seletor, o que é conservador demais e explica boa parte
dos 1.070 KB. Refinar isso é trabalho de precisão, não de arquitetura.

### 1.5 O que este plano NÃO promete

Com o `dart_sdk.js` do DDC como runtime, **o piso é da ordem de 1 MB**, não
de 35 KB. O `dart2js` chega a 35 KB porque compila o SDK do fonte com
inferência global: sem isso, cada classe do `dart_sdk.js` carrega tabela de
assinaturas, receitas rti e tabela de métodos de extensão que o DDC emite
para *qualquer* uso possível, e nós só podemos apagar a classe inteira ou
o membro inteiro — nunca a metade do metadado que sobra.

Fechar esses 30× exige compilar `dart:core` e companhia pela nossa própria
trilha (passo 4 do `PLANO.md`), o que está fora deste trabalho. **Isto é
uma conclusão do plano, não uma desculpa**: o brief pede que um passo maior
do que parecia seja dito, e este é ele. O que este perfil entrega é 6,5×
sobre o estado atual, com o mesmo `stdout`, e a arquitetura pronta para o
dia em que o SDK vier do nosso front-end — nesse dia a mesma máquina de
alcance passa a operar sobre elementos, com granularidade de membro real.

---

### 1.6 Resumos, e não o mundo na memória (ThinLTO)

Hoje cada compilação de produção lê os 7 MB do `dart_sdk.js`, classifica as
14.735 declarações em ~45 mil unidades e roda o ponto fixo. Num programa
pequeno isso domina o tempo; num projeto grande domina a memória. A
resposta está em `docs/PESQUISA-OTIMIZACAO.md` §6: **análise global por
resumos**, como o ThinLTO (CGO 2017) — não usar LLVM no caminho Dart→JS,
usar a arquitetura.

Duas aplicações concretas, nesta ordem:

1. **Índice do `dart_sdk.js` em cache.** A classificação do runtime só
   depende do arquivo, não do programa: é um índice (símbolo → unidades,
   unidade → referências e seletores) que deveria ser construído uma vez e
   lido do disco, como já se faz com o outline do SDK
   (`target/dartforge/sdk-<hash>.bin`, 5 ms para ler contra ~105 ms de
   reanálise — `ESTADO.md` §1.6). O ponto fixo em cima do índice é barato;
   construir o índice é que não é.
2. **Resumo por biblioteca do usuário**, para a etapa 5: declarações e
   assinaturas, referências, classes instanciadas, chamadas e efeitos,
   constantes relevantes. O índice global decide o que é alcançável e quais
   corpos merecem ser carregados. Com 7,7 GB de RAM na máquina do
   proprietário, isso deixa de ser elegância e vira requisito — e casa com
   a propriedade que o `dartforge dev` já tem (platô de memória em +0,00 MB
   depois de 20 edições).

A regra de higiene que vem junto (§2.1 da pesquisa): **nenhum cache cresce
sem política de descarte explícita.**

**Implementado (aplicação 1), 2026-09-27** — `crates/emit_js_production/src/cache.rs`.
O índice (`sdk::IndiceSdk`: fatias, unidades com condições, referências e
seletores internados, raízes do próprio arquivo, aliases exportados e os
seletores que o runtime chama por string) sai de `sdk::indexar` e fica em
`<cache>/jsprod-sdk-<chave>.bin` (o diretório do cache do SDK Dart,
`DARTFORGE_CACHE_DIR`). A poda por programa (`sdk::podar_com_indice`) corre
por cima dele.

* **Chave**: FNV-1a sobre a versão do formato, o texto inteiro do
  `dart_sdk.js`, `por_membro` e o código da classificação (`sdk.rs`,
  `varredura.rs`, `alcance.rs`, `bundle.rs`, embutidos). Outro runtime,
  outra granularidade ou outra versão da classificação não usam o índice.
* **Conferência ao ler**: o cabeçalho repete a chave, o tamanho e um
  segundo hash do texto; arquivo corrompido, de outro formato ou de outro
  texto é ignorado e reconstruído. Escrita atômica (temporário + `rename`),
  porque o diferencial compila em paralelo.
* **Descarte**: no máximo 4 índices no diretório; os mais antigos saem.
* `DARTFORGE_JSPROD_CACHE=0` desliga.

Medido no `01_print` (processo inteiro, com o cache do SDK Dart já quente):
455 ms construindo o índice (334 ms dele), **130 ms** lendo do cache (48 ms);
o bundle é byte a byte o mesmo com e sem cache. Testes em `cache.rs`: reuso,
runtime e configuração incompatíveis recusados, arquivo corrompido, descarte
e poda idêntica pelo índice lido.

A aplicação 2 (resumo por biblioteca do usuário) não foi feita: o mundo do
usuário (`crates/world`) custa 14 ms no `new_sali/core` e roda sobre o
`Program` já carregado; o custo dominante que sobra é carregar e inferir o
programa, que é do `dartforge dev`/`serve`, não deste perfil.

### 1.7 O mundo fechado sobre a nossa trilha — o contrato (etapa 5)

Implementado em `crates/world` (a análise, sem backend) e consumido por
`crates/emit_js_production` (as raízes do JS, o filtro, o verificador).

**Onde.** Sobre o modelo de elementos, **antes** da emissão. O emissor
recebe o mundo como filtro (`emit_js::filtro::Vivos`, `Ctx::filtro`) e não
emite o que está morto. Com `filtro: None` a emissão é byte a byte a de
antes; o teste `emit_js_production/tests/identidade.rs` e a comparação de
todo o corpus com o binário de `main` o provam. O texto não decide nada. Ele
só **fiscaliza** (abaixo).

**O algoritmo** é o do `ResolutionWorldBuilder` (§1.1). Os seletores são por
nome, com espécie e com restrição pelo tipo do receptor:

* um membro de instância vive se a classe é **instanciada** e a sua chave é
  **seletor vivo para ela** — `foo` para leitura e chamada, `foo_=` para
  escrita, as mesmas chaves do `instance_members`;
* cada uso registra o cone do receptor: `x.foo` com `x: T` mantém `foo` vivo
  nas classes alcançáveis de `T` — ela mesma, as superclasses que ela herda
  (o membro mora no dono, não no receptor), as subclasses que a sobrescrevem
  e a hierarquia que um subtipo instanciado de `T` traz; `nome` solto usa a
  classe envolvente (`this` implícito) e só em despacho real (local,
  parâmetro, topo e estático não viram seletor de instância);
  receptor `dynamic` ou desconhecido (lacuna de inferência) registra o
  seletor irrestrito, que vale para toda classe instanciada;
* a escrita exata vem do alvo do `Assign` simples (`=` puro), desembrulhado
  de parênteses; composto (`+=`), `++`/`--` e alvo de `for-in` registram as
  duas espécies; o `Resolved` já distingue getter de setter onde existe;
* nomes vindos de fora do programa (o runtime chamando por string:
  `dsend`/`dput`…) valem para as duas espécies;
* instanciar sobe a cadeia de superclasses e os mixins aplicados;
* o impacto de cada elemento é calculado quando ele entra na fila, então
  código morto nunca é percorrido.

A classe tem três níveis: morta, **só tipo** (casca, `addRtiResources`,
regras rti, estáticos vivos) e instanciada.

**Conservadorismo deliberado** (onde a análise não pode ser mais precisa
que o emissor):

* restrição pelo tipo **só com tipo conhecido e nominal** (`C`, `C?`,
  extensão). Receptor `dynamic`, `void`, função, record, `FutureOr`,
  variável de tipo sem classe no limite e tipo não inferido valem o seletor
  irrestrito: nunca se poda por falta de informação. Acesso estático
  (`C.nome`) também é irrestrito;
* todo nome de membro escrito na AST vira seletor (exceto `nome` solto que o
  `Resolved` mostra não ser despacho em instância), qualquer que seja o
  resto da resolução, e os usos estáticos vêm do `Resolved` **e** da resolução por
  nome no escopo;
* extensões por nome;
* operadores, membros de `Object` e `call` sempre vivos em classe
  instanciada;
* campos de classe viva sempre inicializados.

**Raízes e fronteira com o `dart_sdk.js`:**

* `main`;
* (i) a implementação de todo membro declarado num **supertipo do SDK** da
  classe instanciada (`compareTo`, `iterator`, `listen`…);
* (ii) membros de `Object`, `call` e operadores;
* (iii) os nomes que o runtime chama **por string**: `dsend`, `dgsend`,
  `dload`, `dput` e `bind` no `dart_sdk.js` inteiro, pelo contrato do DDC
  (`dev_compiler/lib/src/kernel/compiler.dart:6102-6126`);
* o test runner não tem caso especial: as closures de `test()` nascem no
  corpo de `main`.

**Verificador do texto, sempre ligado** (`verificar.rs`). Confere três
coisas:

* nenhuma referência `L$x.Nome`/`L$x.C.m`/`L$x['k']` pendente;
* nenhuma receita rti `"x|Nome"` sem a classe;
* nenhum nome usado como membro no texto (`.x`, `[$x]`, strings de
  `dsend`) que seja membro podado de classe instanciada — a cura é por
  (tipo, seletor): só volta como raiz irrestrita o que o mundo diz viver em
  toda parte ou o que ninguém registrou; membro podado pela restrição do
  receptor não é curado (é o desenho, e o modo stub denuncia se morder).

O que falta volta como raiz, e o mundo é recalculado: o resultado é ponto
fixo do mundo **e** do texto. Cada cura é uma lacuna da análise e sai no
relatório. `DARTFORGE_JSPROD_ROUNDS=1` mostra as lacunas sem curar.

Custo medido:

* `new_sali/core`: 28-36 ms de 1,4-1,7 s;
* `limitless_ui/example`: 574 ms de 14 s;
* corpus: menos de 1 ms.

**Modo *stub*** (`--verify-stub` ou `DARTFORGE_JSPROD_VERIFY=stub`): o
que o mundo diz morto vira `dart_podado("uri::C.m")`, que escreve
`DARTFORGE-PODADO:` no stderr e sai com 97. É uma chamada a código podado
pega na execução, com o nome.
`scripts/verify-js-pruning.ps1` compila sem poda, com poda e em stub, e
compara as três execuções.
O modo *stub* só existe com o `dart_sdk.js` podado do DDC. O compilador
recusa `--own-sdk` depois de `--verify-stub`, e `--own-sdk` com
`DARTFORGE_JSPROD_VERIFY=stub`. `--verify-stub` depois de `--own-sdk` volta ao DDC, como antes.

**Diagnóstico:**

* `DARTFORGE_JSPROD_WHY=Nome` imprime a cadeia de causas até a raiz;
* `DARTFORGE_JSPROD_CHECK=1` roda a conferência a seco
  (`checkEnqueuerConsistency`);
* `--no-user-prune` desliga a etapa.

## 2. Despacho

Hoje o emissor decide entre três formas (`crates/emit_js/src/call.rs`):
chamada direta quando o tipo estático do receptor é uma classe Dart, o
símbolo `dartx` quando é um tipo nativo (`int`, `String`, `List`…), e
`dart.dsend`/`dload`/`dput` quando o tipo é desconhecido. A terceira é
sempre correta e sempre a pior.

Com mundo fechado, a regra do `dart2js` é
`locateSingleMember` (`inferrer/typemasks/flat_type_mask.dart:762-801`), e
ela tem **três guardas, todas necessárias**:

1. o seletor não pode ser `call` de closure (não é modelável por membro);
2. o conjunto de alvos tem de ter **exatamente um** elemento;
3. o alvo tem de estar implementado em **todas** as classes do cone do
   receptor (`everySubtypeIsSubclassOfOrMixinUseOf` / `isSubclassOf`).

E há uma quarta no consumidor (`ssa/optimize.dart:1059-1062`): a aridade da
chamada tem de bater **exatamente** com a assinatura, porque a chamada
direta não aplica valores padrão de parâmetros opcionais.

A elegância que vale copiar: `noSuchMethod` **não é caso especial**. Ele
entra no conjunto de alvos como qualquer outro membro
(`universe/function_set.dart:81-90`), então um sítio de chamada que pudesse
cair em `noSuchMethod` já tem ≥ 2 alvos e a guarda (2) o rejeita sozinha.

**O que faremos, e quando.** O conjunto de alvos de um seletor é
exatamente o que o mundo fechado da §1 calcula. A troca de `dart.dsend(o,
"foo", a)` por `o.foo(a)` quando `foo` tem alvo único é, portanto, uma
consequência do mundo fechado, não um trabalho separado — e é por isso que
ela vem **depois** dele na ordem da §6. Quando o receptor é `dynamic` e o
seletor tem mais de um alvo, fica `dart.dsend`: correto, mais lento, e é o
que o perfil de desenvolvimento já faz.

Vale registrar o que já sabemos: no `limitless_ui/example` a compilação
emite **74.332 avisos de inferência de corpos**, e cada um é um sítio que
recuou para despacho dinâmico (`docs/EMISSAO-DDC.md`, "Pedido ao
`crates/types`"). O maior ganho de despacho do perfil de produção não vem
da desvirtualização — vem de fechar essas lacunas de inferência.

**Estado em 2026-09-27 (etapa 6, parcial).** O despacho segue o tipo do
receptor, e o tipo agora é o da inferência comum
(`docs/INFERENCIA-JS-ALINHAMENTO.md` §9): leitura promovida, instanciação de
chamadas genéricas e refinamento de nós deixaram de cair em `dynamic`, e a
classe chamável (`soma5(10)`) sai como `soma5.call(10)` em vez de
`dart.dcall`. Chamadas genéricas do DDC (`dsend`, `dgsend`, `dload`,
`dput`, `dcall`) no JS do `corpus/js`: **214 → 198**. As que restam têm
receptor de tipo estático `dynamic` ou `Function` pela especificação
(`Iterable.generate(20)` é `Iterable<dynamic>`, `Map.fromIterable` dá
`dynamic` aos parâmetros das closures, os programas `dynamic_*`).

A troca de `dart.dsend(o, "foo", a)` por `o.foo(a)` com alvo único **não**
foi feita, e não é só questão de prova de alcance: no contrato do DDC a
chamada dinâmica confere aridade, nomeados e o **tipo de cada argumento**
contra a assinatura do alvo (`dart.dsend` → `_checkAndCall` →
`_argumentErrors`, que faz `requiredRti[_as](passedValue)` para cada
argumento), e o corpo do
método chamado direto não confere o que a chamada tipada já provou. Com
receptor `dynamic`, os argumentos também costumam ser `dynamic`: a troca
tiraria a conferência que lança `TypeError`, e um valor de outra classe (ou
`null`) sairia como `TypeError` do JS em vez de `NoSuchMethodError`. Fazê-la
exige as três guardas de `locateSingleMember` **mais** argumentos
estaticamente atribuíveis aos parâmetros do alvo único e um receptor
provado não nulo e da classe — nada disso existe no corpus hoje (os 198
sítios são dinâmicos de propósito). No mundo fechado, o receptor `X & B`
(variável de tipo promovida) passou a restringir o seletor pelo cone de
`B`.

---

### 2.1 Quem é `this` numa função do JavaScript (JS211, JS215)

Uma função do JavaScript guardada num campo, numa lista ou num registro do Dart
é chamada sem `this`, como no dart2js: `(0, h.f)(x)`. Só o membro chamado direto
num objeto do JavaScript recebe esse objeto. Por `dynamic`, um objeto cru do
JavaScript tem só os membros de `Object` e os membros `external` de instância
das classes de `package:js` do programa, como no dart2js (JS158): `o.f()` chama
`f` com o objeto como `this` quando uma dessas classes declara o método `f` (com
esse número de argumentos posicionais) ou um *getter* ou campo `f`; sem
declaração, lança `NoSuchMethodError` sem ler a propriedade. O *tear-off*
`call` de uma função crua do JavaScript também lança. A lista vem no
*bootstrap* (`dart.foreignMembers`), e o *runtime* só a consulta depois de não
achar membro Dart: a chamada a um objeto do Dart não faz pergunta nenhuma a mais.

## 3. Nomes

### 3.1 O esquema, e a invariante que o torna possível

Minificar membros só funciona por causa de uma propriedade do esquema de
nomes do `dart2js` (`js_backend/namer.dart:703-737`): a chave de
disambiguação é

```
<chaveDaBiblioteca>@<nomeOriginal>@<sufixoDeAridade>@<nomeados…>
```

com `chaveDaBiblioteca` vazia para nomes públicos. Logo **todo `foo`
público do programa inteiro, com a mesma aridade, recebe o mesmo nome
curto** — e é isso que faz `x.foo()` continuar funcionando sem saber o tipo
de `x`. Definição e sítio de chamada convergem *por construção*, sem tabela.
`@` é o separador porque não pode aparecer num identificador Dart.

Nomes anotados (`get$x`, `set$x`, `$isC`, `call$2`) são **concatenação em
tempo de execução** dentro do `js_helper`, então o prefixo não pode ser
minificado em separado — só encurtado globalmente (`get$`→`g`, `set$`→`s`,
`$is`→`$i`). Daí a regra `hasBannedMinifiedPrefix` (`namer.dart:2712-2715`):
**nenhum nome de instância minificado pode começar por `g` ou `s`**.

Dois conjuntos de reservados, e a assimetria importa: propriedades usam o
conjunto pequeno (`jsReserved` = keywords + `__proto__`/`prototype`/
`constructor`/`call`/`eval`/`arguments`, `namer.dart:2699`); variáveis locais
usam a união de cinco listas (`namer.dart:2002`). `x.if` é ilegal, `x.Array`
não é.

### 3.2 A lista de fugas — nomes que não podem ser minificados

| fuga | por quê | critério de segurança |
| --- | --- | --- |
| **`@JS` / `dart:js_interop` / `@staticInterop`** | o nome existe num objeto JS que não controlamos | `NativeData.isJsInteropMember`, `native_data.dart:848-867`; o nome entra como **texto do template**, nunca como nome gerenciado (`ssa/codegen.dart:2902-2960`). No nosso emissor já é o que `Ctx::is_js_member`/`js_interop_member_name` decidem (`crates/emit_js/src/ctx.rs`). |
| **`@Native` / `@JSName` / tags de dispatch** | propriedade real do DOM | `native_data.dart:437,805-806`. Nós já temos `Ctx::native_set` e `native_member_names` (`module.rs:1611`). |
| **campos de classe que estende nativa** | um objeto nativo pode ter qualquer propriedade | `namer.dart:545-552,588-591`: o campo recebe `<Classe>_<campo>` ou prefixo `$$`. |
| **`noSuchMethod` / `Invocation.memberName`** | o nome de origem é observável | **não existe tabela**: o `dart2js` embute a string fonte literal em cada stub (`class_stub_generator.dart:185`), e passa o nome minificado só como segundo argumento. Custo em bytes, não em corretude. |
| **`#foo` / `const Symbol`** | mesma codificação do anterior | `constants/constant_system.dart:253-264` — o campo `_name` é a string fonte (`"_foo@<uri>"` se privado). Por isso `invocation.memberName == #foo` funciona sem tradução. |
| **propriedades nativas curtas** | `x.at()` num `String` chamaria `String.prototype.at` **em silêncio** em vez de lançar `NoSuchMethodError` | a lista de ~250 nomes de `minify_namer.dart:72-104`, queimada no escopo **antes** da primeira alocação. Exceção deliberada: **campos** podem reusá-las (`field_naming_mixin.dart:62-80`), porque um campo só é acessado de receptor estaticamente conhecido. |
| **`Type.toString()`** | — | o `dart2js` **degrada de propósito**: só 10 classes (`int`, `double`, `num`, `String`, `bool`, `Null`, `List`, `Object`, `Map`, `JSObject`) vão para `MANGLED_GLOBAL_NAMES` (`fragment_emitter.dart:1956-1990`); o resto vira `"minified:xY"`. |
| **`dart:mirrors`** | — | **não implementar nada.** Não existe mais: `MirrorsData` foi removido do `pkg/compiler`, e `MANGLED_NAMES` é emitido **vazio** (`fragment_emitter.dart:2043-2052`), com o comentário de que a tabela custava tamanho demais. |

A decisão de arquitetura a copiar: o namer **nunca** verifica um nome
depois de gerá-lo. Reservados, prefixos banidos, sugestões e nomes nativos
são pré-carregados no escopo antes da primeira alocação
(`reserveBackendNames`, `frequency_namer.dart:21-34`) — o que torna
impossível esquecer uma verificação num caminho novo.

### 3.3 O que o `oxc` resolve e o que não resolve

`references/oxc` tem `oxc_parser`, `oxc_codegen`, `oxc_minifier`
(`Compressor`, peephole, DCE), `oxc_mangler` e — o achado útil —
`oxc_minifier::PropertyMangler`
(`crates/oxc_minifier/src/property_mangler.rs`), com API de três fases
(`collect` → `assign` → `rewrite`) feita justamente para **consistência
entre vários arquivos**, e um `ManglePropertyCache` que permite **fixar**
mapeamentos.

O que ele **não** resolve, e é o essencial: ele é puramente sintático.
Colapsa por string (não sabe que `A.foo` e `B.foo` são membros distintos,
nem que dois membros que não colidem na hierarquia poderiam dividir o mesmo
nome curto), escolhe o que minificar por *regex*, e não enxerga acesso
dinâmico, interop nem `noSuchMethod`. Essa inteligência é a do mundo
fechado, e tem de vir de nós.

**Decisão**: não escrever um minificador do zero **e** não deixar o `oxc`
escolher nomes. O mapeamento nome→nome é calculado por nós (onde temos a
hierarquia e a lista de fugas) e injetado via `ManglePropertyCache`; o
`oxc` entra como **reescritor** (`PropertyMangler::rewrite`, que não é
idempotente — exatamente uma aplicação por programa) e como impressor. O
mangler de escopo (`oxc_mangler`) cuida dos locais, onde não há fuga
possível.

**Estado em 2026-09-27 (etapa 7, parcial): compactação sem renomear.**
`crates/emit_js_production/src/minificar.rs`, ligada por padrão
(`--no-minify` desliga): tira comentários e o espaço que não separa
tokens, mantém toda quebra de linha (a inserção automática de ponto e
vírgula depende dela) e copia cadeias, *template literals* e regex byte a
byte. Não muda nome nenhum, então nenhuma fuga da §3.2 entra em jogo. Medido
(`gzip -9`):

| programa | bruto | gzip |
| --- | ---: | ---: |
| `01_print` | 1.564.373 → 1.369.664 (−12,4%) | 189.750 → 176.422 (−7,0%) |
| `40_classes_basico` | 1.574.696 → 1.379.359 (−12,4%) | 191.208 → 177.852 (−7,0%) |
| `120_convert_json` | 1.769.753 → 1.551.514 (−12,3%) | 215.465 → 200.550 (−6,9%) |
| runtime inteiro (`--no-prune`) | 7.089.142 → 6.264.543 (−11,6%) | 838.855 → 786.993 (−6,2%) |

Mesma saída no Node com e sem compactação; o runtime inteiro compactado
passa no `node --check` e executa; `corpus/js` 229/229 e `corpus/modern`
22/26 (+4 pendentes) no perfil de produção com ela ligada, e o
`determinism --production` idêntico com 1, 4 e 8 trabalhadores.

A renomeação (locais pelo escopo, propriedades pelo mapeamento com a lista
de fugas) **não** foi feita: exige um analisador de JS com escopos sobre o
`dart_sdk.js` do DDC (o `oxc` da decisão acima não é dependência do
projeto, e a varredura de `varredura.rs` não é parser), e o que ela mexe é
justamente onde o erro é invisível — um nome de membro que escapa por
`dsend`/`dload`, `noSuchMethod`, interop ou pelas regras rti por nome. Fica
com a decisão acima e com o verificador em modo *stub* como rede.

---

### 3.4 Emissão pensada para a engine

`docs/PESQUISA-OTIMIZACAO.md` §8 acrescenta três coisas que não são sobre
tamanho, e sim sobre o que o V8 faz com o que emitimos:

* **Shapes / hidden classes** — inicializar **sempre as mesmas propriedades
  na mesma ordem, dentro do construtor**. Atribuição condicional fora dele
  degrada o inline cache de monomórfico para megamórfico. Vale conferir
  contra o que o nosso `emit_constructor` faz hoje: os campos são
  inicializados no construtor (`emit_field_inits`), o que é o certo, mas
  `late` e campos de mixin merecem ser medidos.
* **Despacho plano** para o que sobrar polimórfico, em vez de cadeias
  longas de protótipo.
* **Minificação por frequência** — os símbolos mais frequentes recebem os
  nomes mais curtos. É o `FrequencyBasedNamer` do dart2js
  (`frequency_namer.dart:72-86`), que descarta os nomes de refcount zero
  **antes** de alocar; a pesquisa confirma a regra por outro caminho.

### 3.4.1 Um nome privado é de uma biblioteca

`_x` da biblioteca A e `_x` da biblioteca B são membros diferentes, mesmo quando
uma classe de B estende uma de A. Toda busca de membro que passa por mais de uma
classe recebe a biblioteca de onde o nome é escrito:

- `Ctx::lookup_member(tipo, nome, setter, biblioteca)` procura um membro, nos
  dois modos;
- `Ctx::declared_for(classe, nome, biblioteca)` diz o que uma classe declara. A
  covariância de parâmetros a usa (`own_sdk.rs`), e a classe ganha um *stub* para
  cada biblioteca que precisa de um.

A busca só pelo nome gerava código errado sem aviso:

| Caso | Modo | Resultado errado |
|---|---|---|
| acessor pequeno escrito no lugar da chamada | produção | o corpo do acessor da outra biblioteca |
| `super._x`, com um campo `_x` na classe da outra biblioteca | os dois | recursão sem fim |
| `_m(T x)` coberto por um `_m` da outra biblioteca | os dois | `TypeError` a mais, ou a menos |

Uma classe com `implements` de uma classe de outra biblioteca não tem os membros
privados dela: ninguém pode declará-los ali, e o acesso lança
`NoSuchMethodError`. Por isso ser subtipo não basta para escrever um membro no
lugar da chamada: a cadeia de superclasses de toda classe com objetos tem de
chegar à classe que o declara (`accessor_inline::inherits_from`). Sem isso, a
produção lia o corpo do getter num objeto que não o tem.

Uma busca só pelo nome continua certa onde achar demais só faz recusar uma
otimização, como em `accessor_inline::single_target`.

Um setter privado herdado de outra biblioteca que precisaria de um *stub* continua
sem ele no modo dev, como no DDC. O perfil de produção o cria, como a VM.

Casos: `corpus/js/411` a `413`.

## 3.5 Deduplicação de funções

Fica para depois da minificação, e **não se faz sobre o texto JavaScript**.
Essa é a lição do SalSSA (`docs/PESQUISA-OTIMIZACAO.md` §13): não
simplificar um passe destruindo informação que os seguintes terão de
reconstruir. No texto JS já se perdeu o acesso direto a símbolos, tipos e
efeitos — que é exatamente o que a verificação de equivalência precisa. A
comparação e a fusão são na trilha tipada.

Vale marcar a fronteira, porque o resto deste documento faz o contrário: a
poda do `dart_sdk.js` opera sobre texto **porque não há alternativa** — o
runtime já vem compilado pelo DDC e não temos IR dele. É uma concessão
delimitada a um artefato de terceiros, não um método.

`docs/PESQUISA-OTIMIZACAO.md` §4 e §12 dão o algoritmo que evita o erro
caro:

1. **candidatos baratos primeiro** — agrupar por assinatura, estrutura de
   controle e sequência de operações normalizada; com 100 mil funções, todos
   contra todos seriam ~5 bilhões de pares;
2. **normalizar nomes locais, nunca identidades externas** —
   `proximo() => ++contador` só é equivalente a outra se o `contador`
   resolver para o **mesmo** armazenamento;
3. **refinamento de partição até estabilizar**, como o ICF do `gold`/`mold`:
   duas funções idênticas que chamam símbolos diferentes só são
   equivalentes se os alvos também forem — e recursão mútua exige tratar
   componentes fortemente conexos, que hash recursivo ingênuo não resolve;
4. **hash igual é candidato, não prova** — depois do hash, comparação
   estrutural completa;
5. **preservar identidade observável** (Safe ICF, 2010): se a referência da
   função escapa para comparação (`identical`, `==`), manter declarações
   separadas com **corpo compartilhado**.

E as quatro identidades que têm de ficar distintas
(`docs/PESQUISA-OTIMIZACAO.md` §12) — duas declarações podem compartilhar
`BodyId` sem compartilhar o resto:

```text
DefinitionId → a declaração
TypeId       → identidade e representação do tipo
StorageId    → o armazenamento de estado
BodyId       → a implementação executável
```

Equivalência é **no grafo, não no arquivo**: `validar_publicado` chamando
`normalizar_publicado` e `validar_vendor` chamando `normalizar_vendor` são
equivalentes se as duas versões de `normalizar` também forem. Comparar
incluindo os identificadores dos alvos rejeita cedo demais.

Fusão de funções *parecidas* (Sequence Alignment, CGO 2019; HyFM, LCTES
2021) é modo orientado a tamanho, com **orçamento explícito de tempo e
memória e desistência antecipada** (§14): filtro barato → candidatos
compatíveis → estimativa de economia → análise detalhada só dos
promissores → transformação → verificação. O modelo de custo é nosso:
**bytes emitidos, bytes comprimidos, adaptadores necessários e execução no
navegador** — nunca instruções removidas de uma IR. A memória se mede em
quatro categorias (programa carregado, caches, temporário do passe, pico do
processo), e não se cita o número do artigo como se fosse do compilador
inteiro: os 48 MB do HyFM são do passe avaliado.

**Fora deste plano, e registrado para não se perder tempo**: o BOLT (§15)
não otimiza `.js` — ele otimizaria o nosso `dartforge.exe`, e só aceita ELF
x86-64/AArch64, o que exclui o `.exe` de Windows. Acelerar o compilador é
PGO do `rustc`, e é outro trabalho.

## 4. Saída

**Um arquivo**, sem `import`/`export`, sem `dart_sdk.js` ao lado.

O `dart2js` monta o seu com um preâmbulo de ~350 linhas escritas à mão
(`js_emitter/startup_emitter/fragment_emitter.dart:36`, `_mainBoilerplate`)
e uma ordem de fases fixa (`:387-441`): holders → protótipos → tear-offs →
herança → regras de tipo → constantes → estáticos → `invokeMain`. Os
"holders" não são conceito do modelo: são resolvidos tarde, por um
finalizador (`js_backend/deferred_holder_expression.dart:394`), e nomeados
**por frequência de referência** (`:702-740`) — daí os `A`, `B`, `C` da
saída minificada.

Nós não precisamos de holders nem de preâmbulo próprio: o preâmbulo já é o
`dart_sdk.js` (a parte dele que sobreviver à §1), e a ordem de fases já
está resolvida pela ordem topológica dos módulos que o emissor calcula.
O bundle é:

```
[ dart_sdk.js podado, sem a linha `export { … }` ]
[ preâmbulo (globalThis.self) ]
var L$a = Object.create(dart.library);      // um por biblioteca, no topo
var L$b = Object.create(dart.library);
(function () { …corpo do módulo A, sem import/export… })();   // ordem topológica
(function () { …corpo do módulo B… })();
L$main.main();
```

**Por que IIFE por módulo, e não concatenação.** Cada módulo declara no
preâmbulo `var`s locais com nomes gerados (`var _foo$ = dart.privateName(L$x,
"_foo")`, os aliases `dartx`, `_is`/`_as`/`_eval`). Esses nomes são únicos
**dentro** do módulo, não entre módulos: concatenar faria a segunda
declaração de `_foo$` sobrescrever a primeira, e dois `_foo` de bibliotecas
diferentes são símbolos **diferentes** — seria um defeito silencioso de
privacidade. Renomear por prefixo seria reescrita de texto sobre código que
usa esses nomes como chaves computadas: arriscado e desnecessário. A IIFE
resolve por escopo, custa 20 bytes por módulo, e mantém no topo exatamente
o que precisa ser compartilhado (os `L$…`, que o emissor já declara na
primeira linha de cada módulo).

Carregamento diferido fica **fora deste plano**. O `dart2js` o faz
particionando por `ImportSet` (`deferred_load/deferred_load.dart:5-60`) e
emitindo `.part.js` que se registram num global; é uma etapa inteira, e o
brief não a pede.

### 4.1 Navegadores antigos (`--legacy-browsers`)

O arquivo padrão usa `??=`, `??`, `?.` e a cópia de objeto com `...`: precisa
do Chrome 85, do Firefox 79 ou do Safari 14. A opção `--legacy-browsers`
escreve um arquivo para navegadores mais velhos. Sem ela, a saída não muda
em nenhum byte.

**O que a opção garante**

- **Sintaxe:** nada mais novo que ES2017. O rebaixamento é do emissor e do
  minificador, não uma reescrita do texto pronto. O alvo de `a.b ??= c` e de
  `a[i()] ??= c` é avaliado uma vez só.
- **`globalThis`**, definido quando o navegador não tem.
- **Funções da biblioteca**, definidas só quando faltam e só as que o arquivo
  usa: `at`, `flat`, `flatMap`, `trimStart`, `trimEnd`, `Object.fromEntries`,
  `Promise.prototype.finally`, `queueMicrotask` e `Symbol.asyncIterator`.
  `Math.round` e `trim` são trocadas quando o navegador erra o resultado
  (Safari 11). Todas juntas somam cerca de 1,3 KB com gzip. Um membro Dart com
  um desses nomes não as traz.
- **Expressões regulares** que o navegador recusa, como as com lookbehind:
  rodam num motor nosso (`regexp_engine.js`, cerca de 4,5 KB com gzip). O
  `RegExp` do navegador é sempre tentado primeiro. O motor só entra no arquivo
  se alguma expressão pode precisar dele: uma que não é constante, ou uma
  constante com sintaxe mais nova que ES2017. O que o motor também recusa
  lança a mesma `FormatException`.

**O que a opção não fornece**

- **Qualquer outra API que o próprio programa chame por interop.** Por
  exemplo, `replaceAll`: um `external JSString replaceAll(…)` do programa
  chama o do navegador e falha onde ele não existe (antes do Chrome 85, do
  Firefox 77 e do Safari 13.1). O `String.replaceAll` do Dart não depende
  dele e funciona. Valem a mesma regra `matchAll`, `Promise.allSettled`,
  `Object.hasOwn` e as APIs do DOM, como `PerformanceObserver` e
  `Element.getAnimations`: a página pode carregar o polyfill antes do
  programa.
- **`BigInt` do JavaScript e `structuredClone`**, que não têm definição fiel
  em JavaScript. O `BigInt` do Dart não depende deles.
- **As tabelas de `\p{…}`:** a classe é perguntada ao `RegExp` do navegador, e
  a expressão continua recusada onde ele não a conhece.

Só o SDK próprio tem a opção: com `--sdk-ddc` ou `--verify-stub` ela é
recusada.

### 4.2 Objetos do JavaScript que não são desta janela (JS190, JS191)

O runtime do DDC lê os membros e a classe de um objeto por símbolos no próprio
objeto. Um array de outra janela não tem esses símbolos, e um `Proxy` responde
a qualquer um. Por isso, num programa que pode ter um valor escolhido pela página
(`JS_GET_FLAG('HOST_VALUES')`), a classe de um objeto que não é do Dart é a que o
motor diz (`Array.isArray`, o tipo interno de um dado tipado) ou a da etiqueta, e
os membros são lidos do protótipo. Quem faz isso são as operações do runtime:
`is`, a conversão conferida, `==`, `hashCode`, `toString`, `runtimeType` e a chamada
dinâmica. Um programa sem interop e sem DOM não tem nada disso. Um programa só com
DOM só tem se lê um membro cujo valor a página escolhe, como `CustomEvent.detail`.

Um objeto do navegador recebe a classe no uso, como no `getInterceptor` do
`dart2js`, e não na carga (JS240, JS219): um membro nativo é lido pelo nome do
JavaScript, sem classe (`Ctx::host_member`); um membro com corpo em Dart procura a
classe do receptor (`Ctx::adopts_receiver`), mas só quando a primeira leitura não
acha o membro (`FnEmitter::native_read`, `native_callee`); uma lista recebe a classe
no membro que a dá (`Ctx::adopts_result`), e o `length`, o índice e o `for`-`in`
dela são os do JavaScript (`Ctx::host_list`). O `length` sai do laço quando o corpo
só lê a página (`page_reads.rs`), como no `dart2js`. Nada é posto em `window`: a
página vê as classes globais que tem.

Uma conversão que o nível não confere (a implícita em `-O3` e `-O4`, e o `as` com
`dart2js:as:trust`) passa por `dart.adoptCast` ou `dart.adoptValue`, que só acham a
classe do valor e nunca lançam (JS353). Só quando o tipo pode ser o de um objeto do
JavaScript (`Ctx::adoption`), e só num programa com `HOST_VALUES`.

Um valor que o JavaScript dá ao programa num tipo que aceita qualquer objeto
(`Object?`, `dynamic`, `JSAny`, `JSObject`, `JSArray`, um dado tipado de
`dart:js_interop`, ou um `T` com um desses limites) passa por `dart.adoptHost` no lugar
em que entra, em todos os níveis (JS370, `Ctx::admits_any_object`): dali ele pode chegar
sem conversão nenhuma a um parâmetro ou campo que uma subclasse estreita. Os lugares são
o membro `external`, `dart:js_util`, `dart:js_interop_unsafe`, a leitura e a chamada
dinâmicas de um objeto do JavaScript, o argumento de uma função que ele chama, o
`catch` e o membro do DOM de tipo `dynamic` ou `Object`. Só array e dado tipado de outra
janela recebem a classe: as duas perguntas (`Array.isArray`, `ArrayBuffer.isView`) não
leem nada de um `Proxy` de outro objeto. Os membros vão para o protótipo daquela janela, e
o objeto, que pode só passar pelo programa, fica como veio: um sem protótipo, ou com ele
congelado, só recebe a classe no primeiro uso como lista.

Diferenças do `dart2js`, de propósito: em todas o nosso dá o que o motor diz.

- Um `Proxy` de um `Uint8Array` não é lista. No `dart2js` ele só vira lista depois
  que o programa usou outros bytes, e o `length` lança.
- Dado tipado de outra janela com o protótipo congelado é lista. No `dart2js` todo
  uso lança.
- Uma subclasse de `Uint8Array` com a etiqueta `"Float64Array"` é `Uint8List`. O
  `dart2js` acredita na etiqueta: `Float64List`.
- Perguntar por `Object.create(Uint16Array.prototype)` de outra janela não tira da
  lista os `Uint16Array` de lá. No `dart2js` tira.
- Um dado tipado com o protótipo trocado pelo de outro tipo (`Object.setPrototypeOf`)
  continua a ser a lista que o motor diz. No `dart2js` a resposta depende da ordem
  em que o programa usou os dois tipos.
- O `hashCode` de um objeto do JavaScript sem classe (`{}`) é um número por objeto,
  igual ao `identityHashCode` dele. No `dart2js` é 0 em todos. Um objeto que não
  guarda o número (congelado, ou um `Proxy` que recusa a escrita) tem 0 aqui também.

- Um `Proxy` que conta as próprias leituras vê uma a mais numa conversão não
  conferida: a marca que `dart.adoptCast` e `dart.adoptValue` leem. Ele vê também a
  consulta do seu protótipo, na conversão e como argumento de uma chamada dinâmica. O de
  um array vê a mesma leitura também onde entra no programa.

Falta:

- JS385: uma lista de outra janela que o programa só vê dentro de um array desta
  janela, ou num tipo de extensão sobre `JSObject`, e um `ArrayBuffer` ou uma lista do
  DOM de outra janela, que chegam sem conversão a um parâmetro ou campo que uma
  subclasse estreita.
- JS262: um membro de lista chamado num `Proxy` de array que inventa membros, um array
  congelado de outra janela cujo `Array.prototype` também está congelado, e o
  `hashCode` de um `Proxy` de função ou de array que inventa um número novo a cada
  leitura.

---

## 5. Verificação

Nada entra sem passar por aqui.

1. **`corpus/js` inteiro, mesmo `stdout` byte a byte.** `crates/differential`
   ganha `--production`: um quarto executor, ao lado de `dart run`,
   `dartdevc`+Node e do nosso desenvolvimento. O relatório compara
   **VM × desenvolvimento × produção** e falha se qualquer um divergir. O
   placar de produção vai para o `ESTADO.md`.
2. **`node --check`** no arquivo único antes de executá-lo: um bundle que
   nem parseia tem de falhar com mensagem própria, não com um erro de
   execução a dez quadros de profundidade.
3. **Tamanho e tempo contra o oficial**, nos dois projetos reais
   (`new_sali/frontend` e `limitless_ui/example`), com
   `dart compile js -O4` do SDK 3.6.2 como régua. O `limitless_ui` tem
   suíte e2e (26/26) e a sonda das 53 rotas: o bundle de produção tem de
   passar nas duas, como a saída oficial passa.
4. **Auto-teste do alcance**, no espírito de `checkEnqueuerConsistency`
   (`enqueue.dart:142-156`): um modo que, depois do ponto fixo, refaz a
   descoberta a seco e falha se achar unidade alcançável não marcada. Sem
   isso, um erro de soundness aparece como "um programa do corpus quebrou"
   três etapas depois.

5. **Determinismo, desde já** (`docs/PESQUISA-OTIMIZACAO.md` §11). Mesmas
   entradas e mesma configuração têm de dar **o mesmo arquivo** com 1, 4 e
   8 trabalhadores — inclusive nomes gerados, ordem de diagnósticos e hash
   do módulo. A razão é prática e visível: o `dartforge serve` recarrega
   por geração, e geração que muda à toa é um defeito que o usuário vê.

   Onde estamos: o perfil de produção hoje é determinístico por
   construção — a classificação é sequencial, as unidades são reemitidas na
   ordem do arquivo e nenhuma decisão depende de endereço ou de ordem de
   conclusão. Isso **é uma propriedade a preservar**, não um acaso. Duas
   consequências para o que vem:
   * quando a classificação for paralelizada, o paralelismo é **dentro** da
     etapa, com as etapas em sequência, cada trabalhador publicando
     resultado local — nunca um `Mutex` sobre o índice disputado por todos;
   * a minificação por frequência precisa de **desempate canônico e
     estável** (o dart2js desempata pela chave do seletor,
     `frequency_namer.dart:72-86`); sem isso, dois builds iguais geram
     nomes diferentes.

   O teste já existe no `crates/differential`, trazido pelo backend nativo, e
   o perfil de produção entra nele:

   ```
   dartforge-differential determinism --production --workers 1,4,8
   ```

   Verificado: saída idêntica com 1, 4 e 8. Duas peças do relatório
   precisaram ser as mesmas dos dois executores para isso valer — a chave de
   agrupamento de falhas normaliza o id de thread de um pânico do Rust e usa
   a segunda linha do stderr, senão o texto do relatório mudaria sozinho
   entre execuções.

6. **Os cenários de `docs/PESQUISA-OTIMIZACAO.md` §9**, que são mais do que
   o corpus mede. Os que este perfil tem de responder:

   | cenário | o que medir |
   | --- | --- |
   | compilação de produção sem cache | tempo por fase, pico de RAM, alocações |
   | pacote copiado 1, 2, 4 e 8 vezes | crescimento do JS emitido — é o teste que prova que a deduplicação funciona **e** que a identidade de biblioteca foi preservada |
   | identidade de tipos e estado global | dois arquivos vendorizados iguais continuam sendo duas bibliotecas (o contraexemplo do §3 da pesquisa vira caso de corpus) |

   Para deduplicação o teste é de **comportamento**, não de texto:
   identidade de tipos, estado independente, funções como valores,
   inicialização, exceções e referências vindas de código gerado. Onde o
   Dart admite mais de um resultado válido (identidade de closures), o
   teste aceita o conjunto, não uma implementação.

7. **Relatório de poda, não só um número.** `docs/PESQUISA-OTIMIZACAO.md`
   §10 pede que a saída explique o resultado. O `--no-prune`/`--no-members`
   e o `DARTFORGE_JSPROD_WHO`/`_CAMINHO`/`_GATILHO` já são a metade
   diagnóstica disso; falta a metade narrativa:

   ```text
   runtime 6.922 KB -> 1.474 KB (8.450 de 44.965 unidades)
   maiores sobreviventes: core._BigIntImpl 64 KB, async.Stream 47 KB
   core._BigIntImpl vivo por: _interceptors.JSNumber -> sel:toRadixString
   ```

Regra que não muda: **compilar é confirmação, não método de descoberta.**
Cada etapa abaixo tem o placar do corpus como critério de saída.

---

## 6. Ordem de trabalho

Por quanto cada passo destrava, com o corpus como placar em cada um.

| # | etapa | destrava | placar-alvo |
| --- | --- | --- | --- |
| 1 | **Bundle de arquivo único** — remover `import`/`export`, IIFE por módulo, ordem topológica, `dart_sdk.js` embutido, `main()` no fim. | tudo o que vem depois: passa a existir **um** programa para analisar. Sozinho já troca N+1 arquivos por 1. | corpus 214/214, tamanho ainda ~7 MB |
| 2 | **Alcance no `dart_sdk.js` por declaração** — segmentação, classificação, referências (inclusive receitas rti), ponto fixo, poda. | o único eixo de tamanho que existe hoje. | corpus 214/214, ~1,5 MB |
| 3 | **`--production` no `crates/differential`** — VM × desenvolvimento × produção, e o auto-teste de alcance. | torna 1 e 2 verificáveis em vez de plausíveis. Vem aqui, e não no fim, porque as etapas seguintes sem ele são tentativa e erro. | o próprio placar |
| 4 | **Granularidade por membro** — classe partida por membro, seletores vivos, ponto fixo de duas condições. | ~30% a mais de poda; e é a mesma regra que o mundo fechado sobre elementos vai usar. | corpus 214/214, ~1,0 MB |
| 5 | **Mundo fechado sobre a nossa trilha** — o ponto fixo da §1.1 sobre `Program`/`OutlineTypes`, podando classes e membros do usuário e dos pacotes antes de emitir. | pouco no corpus (programas pequenos); **muito** nos projetos reais, onde hoje se emitem 48 MB. | corpus 214/214 + `limitless_ui` 26/26 |
| 6 | **Despacho direto por alvo único** — as três guardas de `locateSingleMember` mais a de aridade. | velocidade, e tamanho pela queda dos sítios `dart.dsend`. | corpus 214/214 |
| 7 | **Minificação** — mapeamento calculado por nós com a lista de fugas da §3.2, aplicado pelo `PropertyMangler` do `oxc`; locais pelo `oxc_mangler`. | tamanho; entra por último porque é a etapa cujo erro é mais difícil de ver (um nome errado só aparece num caminho raro). | corpus 214/214 |

Fora deste plano, e registrado como tal: carregamento diferido (`deferred`
→ `import()`), divisão em chunks, e compilar o SDK pelo nosso front-end —
que é o único caminho para fechar os 30× que faltam para o `dart2js` (§1.5).

### 6.2 Como isto se encaixa na ordem geral (`PESQUISA-OTIMIZACAO.md` §17)

A pesquisa dá cinco etapas para o projeto inteiro. As sete deste documento
são o recorte do backend JS, e caem assim:

| etapa geral (§17) | o que deste plano a cumpre |
| --- | --- |
| 1. medição e determinismo | §0 (a medição que ordena o trabalho) e §5.5 (o teste de 1/4/8 trabalhadores) |
| 2. representações e incrementalidade | §1.6 — índice do `dart_sdk.js` em cache e resumo por biblioteca |
| 3. alcançabilidade e fusão conservadora | etapas 1–5 aqui (mundo fechado, poda, granularidade por membro) |
| 4. fusão por grafo e código semelhante | §3.5, depois da minificação (etapa 7) |
| 5. PGO do compilador | fora deste plano (§3.5, nota sobre BOLT) |

E os dois modos que a pesquisa exige que fiquem separados já existem: o
`dartforge serve` é o de incrementalidade e previsibilidade; o
`dartforge-jsprod` é o de trabalho global. Nenhuma otimização de produção
entra no caminho do `serve`.

---

## 6.0 O placar, medido

`cargo run --release -p dartforge-differential -- --production`:

```
DartForge desenvolvimento: 214/214 ok
DartForge produção:        214/214 ok
```

Mesmo `stdout` da VM, byte a byte, nos dois perfis.

Tamanho e tempo contra o `dart compile js -O4` do SDK 3.6.2
(`pwsh scripts/measure-js-production.ps1`):

| programa | dart2js | jsprod | razão | dart2js | jsprod |
| --- | ---: | ---: | ---: | ---: | ---: |
| `01_print` | 34,1 KB | 1.527 KB | 45× | 2,58 s | 0,88 s |
| `20_if_else_encadeado` | 6,3 KB | 1.530 KB | 245× | 1,97 s | 0,57 s |
| `40_classes_basico` | 34,4 KB | 1.538 KB | 45× | 2,32 s | 0,60 s |
| `60_list_basico` | 45,1 KB | 1.533 KB | 34× | 3,98 s | 0,76 s |
| `80_async_await_basico` | 48,3 KB | 1.534 KB | 32× | 3,32 s | 0,68 s |
| `100_records_basico` | 43,2 KB | 1.537 KB | 36× | 2,12 s | 0,42 s |
| `120_convert_json` | 57,2 KB | 1.728 KB | 30× | 1,81 s | 0,41 s |

Duas leituras, e as duas importam:

* **somos 3 a 5× mais rápidos** que o `dart2js` — e isso com a
  classificação do runtime refeita do zero a cada compilação, que é
  justamente o que a §1.6 diz para pôr em cache;
* **o tamanho tem piso fixo de ~1,5 MB**, qualquer que seja o programa.
  O `20_if_else_encadeado` não usa quase nada do SDK e mesmo assim paga
  1.530 KB. Isso confirma a §1.5 por medição: o que sobra não é código do
  programa, é o mínimo do `dart_sdk.js` do DDC sob a nossa granularidade.
  As próximas etapas deste plano (mundo fechado sobre a nossa trilha,
  minificação) mexem na parte pequena da conta; o que mexe na grande é
  compilar o SDK pela nossa trilha.

### Num projeto real

`new_sali/core`, `test/arvore_processo_item_test.dart` (`package:test`,
351 módulos), pelo perfil de produção: **a suíte passa, com a mesma saída
do `dart run`**, num arquivo só de 32.003 KB, em 15 s. O runtime foi de
6.922 KB para 2.121 KB.

Esse número mostra onde o trabalho está, e inverte a leitura do corpus: no
corpus o runtime é 100% do arquivo; aqui ele é 6,6%, e os outros 30 MB são
**código do usuário e dos pacotes, emitido inteiro**. É exatamente a
etapa 5 — o mundo fechado sobre a nossa trilha — e é ela que vale para os
projetos do proprietário, não a poda do runtime.

### Depois da etapa 5 (mundo fechado sobre a nossa trilha, §1.7)

Os 7 testes do `new_sali/core` que rodam na web, todos com a **mesma saída
do `dart run`**, com o ponto fixo fechado numa rodada e nenhum stub
executado. "Antes" é o mesmo binário com `--no-user-prune`, que é byte a
byte o binário de `main`:

| teste | antes | depois | compilação |
| --- | ---: | ---: | ---: |
| `arvore_processo_item` | 32.003 KB | **4.463 KB** | 4,31 s → 1,43 s |
| `atributo_protocolo` | 32.005 KB | 4.476 KB | 4,34 s → 1,45 s |
| `documento_despacho_model` | 32.016 KB | 4.834 KB | 4,28 s → 1,43 s |
| `documento_validacao` | 32.002 KB | 4.579 KB | 4,02 s → 1,45 s |
| `permissao_constants` | 32.005 KB | 4.494 KB | 4,75 s → 1,41 s |
| `processo_tramite_resumo` | 32.006 KB | 4.584 KB | 5,11 s → 1,70 s |
| `table_aware_delta_parser` | 4.448 KB | 3.020 KB | 0,81 s → 0,61 s |

No `arvore_processo_item`, 220 das 3.719 classes são instanciadas, 66 são só
tipo e 2.382 das 52.794 funções vivem. O código do usuário e dos pacotes foi
de ~30 MB para 2.556 KB, e o runtime de 2.121 KB para 1.900 KB, porque as
raízes do `dart_sdk.js` vêm do texto já podado. A compilação ficou **3×
mais rápida** porque o código morto não é emitido. O mundo custa 14 ms e o
verificador 28 ms.

No corpus o ganho é nulo por construção (1-30 KB de código do usuário por
programa): o critério ali é não regredir, e não regrediu em tamanho nem em
tempo.

No `limitless_ui/example` (ngdart, 482 módulos) o ganho é pequeno:
48.226 KB → 45.113 KB (−6,5%). 1.705 das 2.123 classes são instanciadas e
90% das funções vivem. A galeria alcança quase tudo, e com seletor só por
nome (19 mil nomes vivos) um membro de nome comum vive em toda classe
instanciada. Fechar isso é a restrição pelo tipo do receptor (§2), que
depende de fechar as lacunas de inferência. A suíte e2e com o bundle de
produção foi executada no GitHub Actions em 24/09/2026: **26/26 testes
Puppeteer passaram** ([rodada 35971652262](https://github.com/insinfo/dartforge/actions/runs/35971652262)).
O navegador montou a galeria sem exceções e a suíte exercitou seleção,
pickers, overlays e a tabela com zoom de 110%.

Essa validação expôs quatro ligações que o corpus pequeno não exercitava:
os aliases exportados `html$ as html` e `svg$ as svg` precisam continuar
disponíveis no bundle; getters do SDK declarados como `get [S.$head]()`
precisam casar com o seletor `head`; referências a entradas privadas das
tabelas `S`, `S$`, `S$0` etc. precisam manter a entrada inteira, e não só
o prefixo da tabela; e o `NodeList` nativo de `querySelectorAll` precisa
receber os métodos simbolizados de `List` que o DDC usa em `dart:html`
(`every`, `firstWhere` etc.). O perfil de produção instalava essa ponte
depois do SDK e antes dos módulos do programa; ela saiu (JS170), porque a
classe `NodeList` do `dart:html` já se registra com esses métodos e a ponte
punha a `JSArray` no lugar dela.

## 6.1 O que já está implementado

Etapas 1 a 5 do quadro acima, em `crates/emit_js_production`
(`dartforge-jsprod`) e `crates/world`. Em `crates/emit_js` a etapa 5 só
acrescentou o filtro opcional: `filtro.rs`, o campo `Ctx::filtro`,
`compilar_com`/`Analise::emitir` e guardas em `module.rs` que valem
"tudo vivo" sem filtro.

| módulo | o que faz |
| --- | --- |
| `mundo/src/lib.rs` | o ponto fixo do RTA sobre elementos (§1.7): níveis de classe, seletores por nome, pendentes por nome, protocolo do SDK, conferência a seco, causas. |
| `mundo/src/impacto.rs` | o impacto de um elemento, com percurso exaustivo da AST (sem braço `_`), `Resolved` e resolução por nome no escopo. |
| `filtro.rs` / `verificar.rs` | o mundo visto pelo emissor (e o modo stub); o verificador do texto e a tradução do que falta em elementos. |
| `varredura.rs` | parte JS de compilador em declarações de topo, entradas de objeto e membros de classe. Não é parser: é um leitor de caracteres que respeita strings, comentários e profundidade. O teste exige **conservação**: a concatenação das fatias é byte a byte a entrada. |
| `bundle.rs` | separa cada módulo em namespaces içáveis, dependências e corpo; ordena topologicamente pelo grafo de `import` lido do próprio texto; monta o arquivo único com uma IIFE por módulo. |
| `sdk.rs` | classifica as 14.735 declarações do `dart_sdk.js`, extrai referências (inclusive as das receitas rti) e seletores, e reemite as unidades vivas na ordem do arquivo, recolocando as vírgulas dos grupos. |
| `alcance.rs` | o ponto fixo: uma unidade acende quando **algum** gatilho está vivo e **todos** os requisitos estão. A conjunção é o que dá granularidade de membro. |
| `cache.rs` | o índice do `dart_sdk.js` em disco, com chave pelo texto, pela granularidade e pelo código da classificação, conferência ao ler e descarte (§1.6). |
| `minificar.rs` | a compactação do arquivo final: comentários e espaço, sem renomear (§3, etapa 7 parcial). |

Três defeitos que a medição pegou — e que o diagnóstico embutido
(`DARTFORGE_JSPROD_WHO`, `_CAMINHO`, `_GATILHO`) localizou em vez de
adivinhar. Cada um virou teste de regressão:

1. **`dart.applyMixin(V, M);` lida como declaração de `dart.applyMixin`.**
   Esse símbolo só é referenciado pelos próprios sítios de chamada: um
   laço que se apaga sozinho. As 93 aplicações de mixin sumiam, e
   `defineExtensionAccessors` depois procurava no protótipo um getter que
   não existia mais. Correção: `lib.Nome` só é declaração quando vem `=`
   ou `[` depois.
2. **`dart.defineLazy(html$.Event, {…})` com o alvo lido como `html$`.**
   O espaço de nomes está sempre vivo e a cabeça do grupo cita a classe,
   então `dart:html` inteiro entrava num programa que só faz `print`:
   4.845 KB contra 1.650 KB.
3. **Classes ligadas por `registerExtension` a tipos embutidos do JS.**
   `"olá"` é um `String` do JS e só vira `core.String` porque
   `registerExtension("String", _interceptors.JSString)` rodou — nenhum
   nome do programa cita a classe. São raiz, como os impactos de
   `js_backend/backend_impact.dart:93` declaram no dart2js.

## 7. Território

Crate novo `crates/emit_js_production`, com o binário `dartforge-jsprod`
(`crates/cli/src/main.rs` é de outro agente e não é tocado). Em
`crates/emit_js` **só se acrescenta**, porque o `dartforge serve` depende
do que já existe. `crates/differential` ganha o modo `--production`.
