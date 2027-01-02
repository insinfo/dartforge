# EXTNEW: o construtor escrito `new`, e as constantes feitas com o construtor primário (FE87, FE88, FE89, FE100, FE108, FE110, FE126, JS238, JS332, N263, N356)

Issues que fecha: #258 (FE87), #259 (JS238), #260 (FE88), #261 (N263), #262 (FE89), #341 (FE100), #369 (FE108), #371 (FE110), #467 (JS332), #468 (N356), #471 (FE126). As três últimas saíram da leitura do astra: duas são no mesmo lugar do código (`emit_extension_type` e `build_te`), e a FE126 é nas mesmas linhas da criação constante.

Diff: `target/tmp-lang/saved/extnew-main/extnew.diff`, sha256 `606f01814cdd12da33046ea5226f6b9bc621d2ea9dbc31cb92d3376cd05cc6c3`, com o `.msg` ao lado, sobre o main `809eb965f` (com FE101, FE96, FE97 e FE90). Não compilado. Refeito só por contexto a partir do `fab32616`, que foi o debatido: as linhas com + e com - são iguais, comparadas por programa. Três arquivos tiveram conflito, todos de texto acrescentado no mesmo lugar dos dois lados (`cfe_3_6_2.txt`, `BUGS-DART-UPSTREAM.md`, `PENDENCIAS.md`), e ficaram os dois textos.

Substitui o diff `42ae24c7`, sobre o lote 5 v21. As leituras daquela versão são `EXTNEW.sonnet.md` e `EXTNEW.astra63.md`; as da versão sobre a FE97 (`9ca71d32`) são `EXTNEW.2.sonnet.md` e `EXTNEW.2.astra63.md`. Todas estão respondidas no ponto 9.

Ordem: FE101, FE96, FE97, EXTNEW, FE109.

## 1. Causa provada

O construtor `C` e o construtor `C.new` são o mesmo. O outline guarda os do corpo com a chave `""`, mas quem procura usa o nome escrito, e cada lugar faz, ou esquece, a troca de `new` por `""`. O construtor primário de um extension type não é um elemento: cada leitor olha a árvore e compara nomes por conta própria. As duas coisas explicam FE87, FE88, FE89, FE108, FE110, JS238 e N263. FE100, FE126, JS332 e N356 têm causa própria, dita em cada uma.

- **FE87:** `extension type E.new(int v)` guarda `constructor = Some("new")`; `constructor_or_primary` compara com `""` e recusa `E(1)`.
- **JS238 e N263:** os dois emissores procuram com o nome cru. No JavaScript, `E.new` do corpo não sai e `: this.new(x)` dá `null` sem erro; no executável a chamada é recusada.
- **Constantes com `super.new(x)` ou `this.new(x)`:** o avaliador procura a chave `new`, não acha, e cria o objeto sem a parte da superclasse. `const <A>{B(1), B(2)}` dá "elementos iguais"; um `assert` da superclasse não roda; um ciclo por `super.new()` não é visto, e o programa compilado estoura a pilha ao rodar.
- **FE88 e a criação constante pelo primário:** `p.E(1)`, `p.G<int>(1)`, `const E._(1)` e `const A.nome(1)` não eram reconhecidos; por alias, só na compilação. E o que era reconhecido devolvia o argumento sem nenhuma verificação: `const dynamic d = 's'; const Object? a = E(d);` passava.
- **FE108:** `follow_redirections` só anda por elementos. Uma `const factory … = E;` que chega ao primário para ali, e o valor fica desconhecido. Além disso os argumentos de tipo só eram trocados quando o dono era uma classe (`Type::Interface`), e não um extension type.
- **FE110:** a conferência do prefixo adiado olhava classes. Um membro de extension type, e o primário, passavam.
- **FE89:** `super_constructor` devolve `None` para `new`, para copiar o analisador 3.6.2 (UP138), também na compilação.
- **FE100:** `super_parameters` acha o construtor de `A<T>` atravessando `class C = A<int> with M`, mas troca os parâmetros de tipo pelos de `C`. `B(int super.x)` compara `int` com `T` e recusa um programa válido.
- **N356:** `const .new([1])` fora de contexto constante guarda o `const` na forma curta, não na lista. `build_te` (`emit_native/src/lower/extension_types.rs`) gera o argumento do primário sem olhar essa palavra, e a lista sai comum: nova a cada vez e mutável. No contexto constante, e em `const E([1])`, já era certo. O verificador e o grafo tinham o mesmo engano: só olhavam a criação dentro de um contexto constante, e `final E x = const .new(bad)` passava, com `bad` de outro tipo, não constante, ou com construtor sem `const`. Vale também para classes.
- **JS332:** o construtor primário do objeto de apoio recebe os parâmetros de tipo, com o nome do Dart, e um parâmetro fixo `v`. `extension type Box<v>(v value)` dá dois parâmetros `v`, e o arquivo inteiro não carrega (`SyntaxError`).
- **FE126:** `creation_args` marca os argumentos posicionais de qualquer criação. O analisador 3.14.5 não conta os de uma forma curta (não é um `InstanceCreationExpression`) e conta também os nomeados. Só muda o código do erro no `analyze`.

## 2. Como o oficial faz

- O CFE troca `new` por `''` ao guardar (`front_end/lib/src/source/fragment_factory_impl.dart:1431`) e ao procurar (`builder/declaration_builder.dart:97`, `source_class_builder.dart:673`, `source_extension_type_declaration_builder.dart:1042`, `type_alias_builder.dart:627`), 3.14.5.
- No analisador a criação pelo primário é um `InstanceCreationExpression` como outro qualquer: `_checkParameters` confere o argumento (3.6.2 `analyzer/lib/src/dart/constant/evaluation.dart:2870`), e o valor é o da representação (`:2575`). `isConstConstructor`, `followConstantRedirectionChain` e a avaliação andam pelo primário como por qualquer outro.
- `_checkForConstDeferredClass` (3.6.2 `generated/error_verifier.dart:2922`) olha o prefixo de toda criação constante. Uma leitura `p.C.new` com `p` adiado não é olhada por ele: o CFE recusa (`front_end/lib/src/kernel/expression_generator.dart:6332`, 3.14.5), o `dart analyze` aceita (UP161, registrado).
- `visitDotShorthandConstructorInvocation2` (3.14.5 `analyzer/lib/src/dart/constant/constant_verifier.dart:246`) confere toda forma curta com `const` escrito, dentro ou fora de contexto constante.
- `InvalidConstant.genericError` (3.14.5 `constant/value.dart:2544-2565`) dá `constWithNonConstantArgument` só quando a lista de argumentos é de uma `ConstructorInvocation` constante; olha através de `NamedArgument`. No 3.6.2, só o argumento direto.

## 3. Regra que passa a valer

1. **O mapa de construtores sabe que `new` é o sem nome.** `ClassElement::constructors` passa a ser o tipo `Constructors`: `get`, `contains_key`, `insert` e `entry` recebem o nome escrito. É correto porque `new` é palavra reservada: nenhum outro membro pode ter esse nome. Quem só percorre recebe o mapa por leitura (`Deref`); não há `DerefMut`, então toda escrita passa pela troca. O primário e as buscas pela árvore usam `ast::constructor_key`.
2. **A criação constante pelo primário é a de uma classe:** argumento avaliado no contexto, tipo conferido com o da representação já com os argumentos de tipo, `const` exigido, prefixo adiado e parâmetro de tipo conferidos, nome privado só na própria biblioteca. Vale igual na chamada, com `const`, em `: this(x)`, por alias, por prefixo e no fim de uma cadeia de fábricas constantes.
3. **O que não se sabe não é erro.** A conferência usa `matches_type` da FE97, que só responde "não" quando é certo. Um argumento que só se conhece na execução fica desconhecido e é aceito.
4. **Prefixo adiado:** na compilação, `p.C.new` e qualquer membro de extension type atrás de `p` não são constantes. No `analyze`, o prefixo de um construtor não é olhado, e o de um campo é, como nos dois oficiais.
5. **`super.new()` é `super()`**, menos no `analyze` com a referência 3.6.2.
6. **`const .id(…)` é uma criação constante em qualquer lugar**: o construtor tem de ser `const`, os argumentos são conferidos, e no executável são gerados como constantes. Sem `const` escrito e fora de contexto constante (`E a = .new([1])`), nada muda: a lista é nova.
7. **Fábrica constante por apelido (`= A`, com `typedef A = E`)**: o destino é o da inferência também no `analyze`. Sem apelido, o `analyze` continua lendo o tipo escrito.
8. **O tipo de `super.x`** é visto pela classe que declara o construtor (`forwarding_superclass`, que já existia).

Onde não vale: as mensagens, os lints e o editor continuam com o nome escrito, que fica na árvore.

Fora desta ficha:

- o corpo de um construtor primário da linguagem 3.13 (`this { … }`) num extension type, que os emissores ignoram: número próprio, ponto 9;
- o construtor de uma anotação (`@P(d)`) avaliado ao compilar: FE34;
- ciclos entre construtores constantes, inclusive por aplicação de mixin: FE109;
- limites fixos de percurso (16, 64): FE111 (#373), da a641;
- variável de tipo dentro de um registro, num tipo literal ou num `is` constante: FE125 (#469), minha. Não é só do primário: vale para classes, e a regra da compilação ali é outra (também recusa três programas válidos). Por isso tem ficha própria;
- `const <int>[1 as Q<T>]` no nativo: N357 (#470), minha;
- argumento nomeado escrito antes de um posicional que o muda, no JavaScript: JS225 (#211), já escrita e aprovada na ficha `tmp-js-ssa/fichas/JS85.md`. O programa `ext2/b1.dart` é a mesma causa.

## 4. Lugares

| Lugar | Muda? |
|---|---|
| `phase_deprecated.rs`, LSP | Sem mudar de texto: passam a achar o construtor pelo mapa |
| `types/src/resolve.rs` (`super_param_type_raw`) | Sem mudar de texto. Passa a achar o construtor de `super.new()`, também no `analyze` 3.6.2. O tipo de `super.x` ali já era o da superclasse nos dois Darts: `B(super.x) : super.new() { x.foo(); }` dá "`foo` não existe em `int`" no 3.6.2, no 3.14.5 e no nosso `analyze` de hoje (programa `ext2/h1.dart`) |
| `const_eval/cycles.rs` | O mapa, e os argumentos de `const .id(…)` do primário vistos como constantes |
| `const_eval/verifier.rs` | `const .id(…)` conferido fora de contexto constante; `constant_creation` e `referenced_constructor` com o primário |
| `ngx_generator/src/metadata.rs` e `scanner/parser.rs` | `super.new(` é o construtor sem nome, e o primário escrito `E.new` também. Antes, o tipo de um `super.service` injetado não era achado. Teste em `tests/probe.rs` |
| `elements/src/augmentation.rs` | `augment C.new()` aumenta `C()`, e `augment C()` aumenta `C.new()`, pela mesma chave |
| `ng_generator/src/metadata.rs` | As duas buscas pela árvore (`c.name.is_none()`) aceitam `C.new`: antes uma classe com um construtor de nome antes do `C.new` usava o errado |
| `potential.rs` | A leitura do primário passa pela pergunta do prefixo adiado, como a de uma classe; uma criação pelo primário dentro de um contexto constante não é mais "não constante" |
| `inference/expr.rs::const_primary` | Mesma leitura de nomes (prefixo, argumentos de tipo, alias, `new`), para constantes locais |
| `analysis/verified.txt` | Entram `const_deferred_class` e `invalid_annotation_from_deferred_library`: sem isso, `const a = q.P(1)` com `q` adiado passaria em silêncio no `analyze`. As 16 formas de criação e de anotação dão o mesmo que o 3.14.5, no lugar exato |
| JS de desenvolvimento e de produção, -O1 a -O4, legacy | `emit_js/extension_type.rs`, comum a todos |
| AOT, JIT, `--optimize`, quatro modos de memória, Linux, Windows | Rebaixamento comum; nenhum modo tem código próprio aqui |
| `effects.tsv`, `ownership.tsv`, contratos, manifesto, `sdk_patches.rs`, `production_levels.tsv` | Não |
| Bibliotecas dos SDKs 3.6.2 e 3.14.5 | Nenhuma escreve `X.new(` como primário, `: this.new(` ou `: super.new(` |
| FE97 | `checked_representation` devolve `expected(v, expected)`, que é como a FE97 guarda o tipo pedido de um valor que não se conhece |

## 5. Resultado previsto antes de rodar

- Casos 986 a 991, 1081, 1094, 1116, 1220 e o moderno 1219: iguais à VM em todos os modos. 1219 hoje difere no JIT e no executável; 1220 hoje não carrega em JavaScript.
- `cfe_3_6_2.txt`: `j1` recusado nas 14 linhas (9 a 22), `j2` nas linhas 4, 5 e 6, mais quatro recusas e duas aceitações por apelido.
- `analyze` com o 3.14.5: `ext6/j1.dart`, `j4.dart` e `j5.dart` iguais ao oficial, código e lugar. Não há teste automático nosso para o `analyze` do 3.14.5; rodo os três à mão na fase 6.
- `primary_constants.dart` (33 erros), `deferred_tear_offs.dart` (nenhum), `assert_behind_super_new.dart`, `cycle_through_super_new.dart`, `deferred.dart` (18 erros), `primary_targets.dart` (7 erros) e `aliased_targets.dart` (4 erros) no `analyze`: iguais ao 3.6.2, código e lugar.
- Lista de vereditos do CFE: recusadas as 26 linhas de `primary_constants`, as 18 de `deferred_tear_offs`, as 12 de `deferred`, as 6 de `primary_targets` e os quatro programas de uma recusa só.
- Passam a ser recusados só programas que o CFE recusa.
- Texto gerado igual em todo programa que já compilava e não usa `.new` em extension type nem constante com `super.new`/`this.new`. Tempo de execução igual.
- **Custo da compilação.** Cada classe faz duas buscas a mais no interner quando o mapa nasce e guarda oito bytes; cada procura de construtor faz uma comparação de inteiro a mais. Uma criação constante pelo primário passa a custar o que custa a de uma classe: o argumento é avaliado, o tipo da representação é montado com os argumentos de tipo, e os dois são comparados. Uma criação dentro de outra é avaliada uma vez por nível de fora, como já é com classes: uma corrente de `n` níveis custa `n(n+1)/2` avaliações só do verificador. Não há teto para uma lista com muitas criações lado a lado: o custo é a soma das correntes. O limite de 400 níveis vale para a profundidade de uma avaliação, não para o total.
- **Execução.** O N356 não cria chamada nenhuma: o argumento é lido do lugar das constantes em vez de ser criado. Os outros não mudam texto de programa que já rodava certo.
- Corpus do analisador: nenhum código publicado piora; `const_deferred_class` ganha acertos. Conferir o placar `dartforge-parity` antes e depois.

## 6. Teste de mesa

- `P(text)` com `text` `dynamic`: `value_of` dá a string; `matches_type(String, int)` falso; o tipo estático do argumento é `dynamic`, logo `exception`; `format_constructor_error` põe `CONST_EVAL_THROWS_EXCEPTION` em toda a criação. Oficial: `8:12`, tamanho 7. Igual.
- `const G<T>(1)`: o tipo é `T`, o argumento `int`; `exception` falso; erro no argumento e mais `CONST_WITH_TYPE_PARAMETERS`. Oficial: os dois. Igual.
- `P(x)` com `x` variável: o argumento está em `creation_args`, e o erro é `CONST_WITH_NON_CONSTANT_ARGUMENT` no `x`. Igual.
- `N(1)` sem `const`: erro na criação; com a palavra `const`, na palavra. Igual.
- `P()`: sem argumento posicional, valor desconhecido; só fica o erro da inferência. Igual.
- `q.P(1)`: o verificador dá `CONST_DEFERRED_CLASS` em `q.P`; `q.G<int>(1)` em `q.G<int>`; `q.P.new(1)` em `q.P.new`. Igual.
- `: this(a)` em `const P.r`: o valor do argumento, com os parâmetros do construtor já avaliados; erro do `P.r(text)` em toda a criação. Igual.
- `E._(1)` de outra biblioteca: o nome é privado de lá; segue o caminho de antes, e os dois erros oficiais ficam.
- **Cadeia de fábricas (1116).** `Wide.wrap('x')`: `follow_redirections` acha `Wide.raw`, que não é elemento; `constant_target` responde `Primary(Wide)`; `representation_of` dá `Object?`; o valor é `'x'`. `E<int>.make('s')`: `redirection_target` troca `T` por `int`, porque agora aceita `ExtensionType`; `E<int>.pass` leva a `: this(x)`, e `primary_value` confere `String` com `int`: erro. Igual aos dois oficiais.
- **Argumento que só a execução conhece:** `const dynamic d = identical(1, 1.0) ? (1 as Object) : (2 as Object); const Object? a = P(d);`. Com a FE97, `d` tem valor conhecido em cada alvo. Se não tivesse, `matches_type` contaria o desconhecido e responderia "pode ser". Aceito nos dois casos.
- `q.E.zero`: o alvo `q.E` não é um nome simples e está atrás de um prefixo adiado; o erro sai no nome do tipo (`2:13`), como em `q.C.zero` (`3:13`).
- **Augmentation:** `augment A.new(int x)` com `A(int x)` no corpo: `constructor_key` dá `""`; `get("")` acha; `insert("")` troca. Antes, `get("new")` não achava, e o programa válido era recusado.
- **Prova por comparação:** o mesmo arquivo `primary_constants.dart` escrito com classes dá, no oficial, a mesma lista (menos a chave repetida, que só existe com a representação), e o nosso `analyze` de hoje já dá a lista oficial inteira para classes, menos a linha 25 (`@N(1)`, da FE34). O código novo usa as mesmas funções.
- `B(int super.x)` atrás de `class C = A<int> with M`: `forwarding_superclass(C, [])` responde `(A, [int])`; o mapa é `T → int`; `int <: int`. Atrás de duas aplicações (`class Twice = C with N`) o laço desce duas vezes. Sem aplicação, responde a própria classe: nada muda.
- **`const .new([1])` no nativo:** `canonical_constant(e)`: explícito, sem chave (o primário não tem função); `canonical_without_key` responde nada para esta chamada; segue para `lower_call_internal`, `creation_te` responde `(E, "")`, `build_te` vê `const_shorthand` e gera `[1]` com `in_const_context`; a lista tem chave, e o valor é o objeto único e imutável. `const .new(1)`: o literal inteiro é igual nos dois contextos, sem objeto. `.new([1])` dentro de `const [ … ]`: o contexto já é constante, `lower_expr` como antes.
- **`final Q k = const .new(1)`** com `Q` sem `const`: `called_extension_primary` responde `(Q, false)`; `extension_primary` dá `CONST_WITH_NON_CONST` na palavra `const` (`19:15`, tamanho 5). Oficial: igual.
- **`final P e = const .new(y)`:** `mark_creation_arguments` não marca, `generic` responde `INVALID_CONSTANT` no `y`. Oficial 3.14.5: `13:26`. Igual.
- **`C<int>.f(text)` com `= B<T>`, `typedef B<X> = C<X>`, no `analyze`:** `class_and_constructor` responde nada, porque o nome é um apelido; `redirect_types` tem `C<T>`; `T` vira `int`; `String` não é `int`: erro em `16:19`, tamanho 14. Oficial: igual.
- **`Box<v, v$>(v value)`:** `tps = [v, v$]`; `value` passa por `v`, `v$` e para em `v$$`. Sem colisão, o nome continua `v`, e o texto de todo programa de hoje fica igual.
- **Coletor:** o objeto do N356 é uma constante guardada pelo programa, como a de `const E([1])`; não há objeto novo a contar. Exceção, `async`, isolado e limites de número: não entram.

## 7. Onde cada teste rodou

| Teste | VM 3.6.2 e 3.14.5 | `dart analyze` dos dois | dart2js dos dois | Nosso |
|---|---|---|---|---|
| 986, 990 | sim | sim | não | diff antigo, sobre o v17 |
| 987, 988, 989, 991, 1081 | sim, iguais | sim; 987 dá no 3.6.2 os dois erros da UP138 | não | as linhas novas, não |
| 1094 | sim, iguais | sim, sem erro | -O1 e -O4, iguais | as mesmas formas sem `const` e sem `new`: JIT, -O1 e -O4 do main, iguais |
| 1116 | sim, iguais | sim, sem erro | -O4, iguais | main: recusado (é o defeito) |
| `primary_constants`, `deferred_tear_offs`, `c`, `g` | sim | sim | não | `analyze` do main, para a comparação com classes |
| 1219 | 3.14.5: sim | 3.14.5: sim, sem erro | -O1 e -O4 do 3.14.5, iguais à VM | main: as mesmas formas, JIT e executável diferem (é o defeito), JavaScript igual |
| 1220 | sim, iguais | 3.14.5: sim, sem erro | -O1 e -O4 do 3.14.5, iguais à VM | main: JIT e executável certos com `Box<v>`, JavaScript não carrega |
| `aliased_targets`, `j1`, `j2`, `g1` a `g4` | sim | sim | não | main: aceita o que os oficiais recusam |
| `a_written_super_new_is_the_unnamed_constructor` (`ngx_generator`) | não se aplica | não | não | não rodou |
| `deferred`, `primary_targets` | sim | sim, iguais nos dois | não | main: compilação e `analyze`; difere nas linhas que esta ficha corrige |
| `super_parameters_with_a_written_super_new` | sim, as quatro formas | sim | não | não |
| `augmentation_of_a_constructor_written_as_new` | 3.14.5, com os experimentos: roda | 3.14.5: nenhum erro; com `augment B.other`, que não existe, erro em `6:3`, e o programa não compila | não | não |

O diff não foi compilado, e nenhum teste rodou com ele.

## 8. Código

```diff
diff --git a/crates/elements/src/augmentation.rs b/crates/elements/src/augmentation.rs
index 5040634d5c..0dcf49e2a1 100644
--- a/crates/elements/src/augmentation.rs
+++ b/crates/elements/src/augmentation.rs
@@ -31,7 +31,7 @@ use dartforge_diagnostics::{Diagnostic, Span};
 use dartforge_frontend::ast::{self, DeclKind, FunctionBody, MemberKind};
 use dartforge_frontend::features::Feature;
 use dartforge_intern::{Interner, SymbolId};
-use std::collections::{BTreeMap, HashMap};
+use std::collections::HashMap;
 
 /// What the merge needs to read and write, besides the elements.
 pub(crate) struct Merge<'a> {
@@ -325,7 +325,7 @@ fn apply_members(
                 let c = &pools.classes[cid.0 as usize];
                 let exists_ = match &m.kind {
                     MemberKind::Constructor(k) => {
-                        let s = k.name.map(|n| n.sym).unwrap_or(f.empty_sym);
+                        let s = ast::constructor_key(k.name, f.interner).unwrap_or(f.empty_sym);
                         c.constructors.get(&s).is_some_and(|id| {
                             pools.functions[id.0 as usize].kind
                                 != FunctionKind::SyntheticConstructor
@@ -402,7 +402,7 @@ fn apply_members(
                 }
             }
             MemberKind::Constructor(k) => {
-                let sym = k.name.map(|n| n.sym).unwrap_or(f.empty_sym);
+                let sym = ast::constructor_key(k.name, f.interner).unwrap_or(f.empty_sym);
                 let span = k.name.map(|n| n.span).unwrap_or(k.class_name.span);
                 let Some(&old) = pools.classes[cid.0 as usize].constructors.get(&sym) else {
                     f.error(
@@ -619,7 +619,7 @@ fn empty_class(library: LibraryId, name: SymbolId) -> ClassElement {
         instance_members: HashMap::new(),
         shadowed_instance_members: Vec::new(),
         static_members: HashMap::new(),
-        constructors: BTreeMap::new(),
+        constructors: crate::model::Constructors::default(),
         fields: Vec::new(),
         enum_constants: Vec::new(),
         representation: None,
diff --git a/crates/elements/src/model.rs b/crates/elements/src/model.rs
index cf1f63c073..a7fe3c694d 100644
--- a/crates/elements/src/model.rs
+++ b/crates/elements/src/model.rs
@@ -12,7 +12,7 @@
 use dartforge_diagnostics::Span;
 use dartforge_frontend::LibraryFeatures;
 use dartforge_frontend::ast::{self, Ast, CompilationUnit, DeclId, FunctionId, MemberId};
-use dartforge_intern::SymbolId;
+use dartforge_intern::{Interner, SymbolId};
 use std::collections::{BTreeMap, HashMap, HashSet};
 use std::path::PathBuf;
 
@@ -612,6 +612,68 @@ pub struct TypeParameterElement {
     pub bound: Option<(UnitId, ast::TypeId)>,
 }
 
+/// The constructors of a class by key. The constructor `C` and the constructor `C.new` are
+/// the same one, with the key `""`: [`Constructors::get`] and [`Constructors::contains_key`]
+/// take the name as it is written.
+#[derive(Debug, Default)]
+pub struct Constructors {
+    by_key: BTreeMap<SymbolId, FunctionElementId>,
+    /// The symbols `new` and `""`.
+    names: Option<(SymbolId, SymbolId)>,
+}
+
+impl Constructors {
+    pub fn new(names: &mut Interner) -> Constructors {
+        Constructors {
+            by_key: BTreeMap::new(),
+            names: Some((names.intern("new"), names.intern(""))),
+        }
+    }
+
+    fn key(&self, name: SymbolId) -> SymbolId {
+        match self.names {
+            Some((new, unnamed)) if name == new => unnamed,
+            _ => name,
+        }
+    }
+
+    pub fn get(&self, name: &SymbolId) -> Option<&FunctionElementId> {
+        self.by_key.get(&self.key(*name))
+    }
+
+    pub fn contains_key(&self, name: &SymbolId) -> bool {
+        self.get(name).is_some()
+    }
+
+    pub fn insert(&mut self, name: SymbolId, f: FunctionElementId) -> Option<FunctionElementId> {
+        self.by_key.insert(self.key(name), f)
+    }
+
+    pub fn entry(
+        &mut self,
+        name: SymbolId,
+    ) -> std::collections::btree_map::Entry<'_, SymbolId, FunctionElementId> {
+        self.by_key.entry(self.key(name))
+    }
+
+    pub fn retain(&mut self, keep: impl FnMut(&SymbolId, &mut FunctionElementId) -> bool) {
+        self.by_key.retain(keep);
+    }
+
+    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut FunctionElementId> {
+        self.by_key.values_mut()
+    }
+}
+
+/// The map itself: its walks and its size.
+impl std::ops::Deref for Constructors {
+    type Target = BTreeMap<SymbolId, FunctionElementId>;
+
+    fn deref(&self) -> &Self::Target {
+        &self.by_key
+    }
+}
+
 #[derive(Debug)]
 pub struct ClassElement {
     pub name: SymbolId,
@@ -643,12 +705,12 @@ pub struct ClassElement {
     /// (`_visitPropertyFirst`), with the last one winning.
     pub shadowed_instance_members: Vec<(SymbolId, FunctionElementId)>,
     pub static_members: HashMap<SymbolId, FunctionElementId>,
-    /// Constructors by name; the unnamed one uses the empty symbol `""`. The key
-    /// is the `SymbolId`, whose order is that of **interning**: in a resident
+    /// Constructors by name; the unnamed one uses the empty symbol `""`. The order
+    /// is that of the `SymbolId`s, which is that of **interning**: in a resident
     /// session (`dartforge dev`) it depends on the order of the edits, so
     /// walking the map directly makes a recompilation's output diverge from a
     /// clean compilation's. Emitters walk [`ClassElement::constructors`].
-    pub constructors: BTreeMap<SymbolId, FunctionElementId>,
+    pub constructors: Constructors,
     /// Instance and static fields, in declaration order.
     pub fields: Vec<VariableId>,
     /// Constants of an `enum`, in order.
diff --git a/crates/elements/src/outline.rs b/crates/elements/src/outline.rs
index e13f2ff48b..911b1f26c6 100644
--- a/crates/elements/src/outline.rs
+++ b/crates/elements/src/outline.rs
@@ -1265,7 +1265,7 @@ fn create_class_element(
         instance_members: HashMap::new(),
         shadowed_instance_members: Vec::new(),
         static_members: HashMap::new(),
-        constructors: std::collections::BTreeMap::new(),
+        constructors: crate::model::Constructors::new(interner),
         fields: Vec::new(),
         enum_constants: Vec::new(),
         representation: None,
@@ -1344,7 +1344,7 @@ fn create_mixin_element(
         instance_members: HashMap::new(),
         shadowed_instance_members: Vec::new(),
         static_members: HashMap::new(),
-        constructors: std::collections::BTreeMap::new(),
+        constructors: crate::model::Constructors::new(interner),
         fields: Vec::new(),
         enum_constants: Vec::new(),
         representation: None,
@@ -1393,7 +1393,7 @@ fn create_enum_element(
         instance_members: HashMap::new(),
         shadowed_instance_members: Vec::new(),
         static_members: HashMap::new(),
-        constructors: std::collections::BTreeMap::new(),
+        constructors: crate::model::Constructors::new(interner),
         fields: Vec::new(),
         enum_constants: Vec::new(),
         representation: None,
@@ -1769,7 +1769,7 @@ fn create_extension_type_element(
         instance_members: HashMap::new(),
         shadowed_instance_members: Vec::new(),
         static_members: HashMap::new(),
-        constructors: std::collections::BTreeMap::new(),
+        constructors: crate::model::Constructors::new(interner),
         fields: vec![rep_id],
         enum_constants: Vec::new(),
         representation: Some(rep_id),
diff --git a/crates/emit_js/src/extension_type.rs b/crates/emit_js/src/extension_type.rs
index 60431654e2..3a7f017c94 100644
--- a/crates/emit_js/src/extension_type.rs
+++ b/crates/emit_js/src/extension_type.rs
@@ -121,11 +121,10 @@ pub fn has_constructor(ctx: &Ctx, c: ClassId, name: &str) -> bool {
 pub(crate) fn primary_constructor_name(ctx: &Ctx, c: ClassId) -> Option<String> {
     let decl = ctx.program.class(c).decl?;
     match &ctx.program.unit(decl.unit).ast.decl(decl.decl).kind {
-        DeclKind::ExtensionType(ed) => Some(
-            ed.constructor
-                .map(|n| ctx.name(n.sym).to_string())
-                .unwrap_or_default(),
-        ),
+        DeclKind::ExtensionType(ed) => {
+            let key = ed.constructor_key(ctx.interner);
+            Some(key.map_or("", |k| ctx.name(k)).to_string())
+        }
         _ => None,
     }
 }
@@ -1105,10 +1104,15 @@ pub(crate) fn emit_extension_type(ctx: &Ctx, m: &ModState, c: ClassId, w: &mut W
             .constructor
             .map(|n| ctx.name(n.sym).to_string())
             .unwrap_or_default();
+        // A type parameter may have any name, and two parameters cannot share one.
+        let mut value = "v".to_string();
+        while tps.contains(&value) {
+            value.push('$');
+        }
         let mut ps = tps.clone();
-        ps.push("v".into());
+        ps.push(value.clone());
         cw.line(&format!(
-            "static {}({}) {{ return v; }}",
+            "static {}({}) {{ return {value}; }}",
             js::prop_key(&constructor_js_name(&primary)),
             ps.join(", ")
         ));
@@ -1194,8 +1198,8 @@ pub(crate) fn emit_extension_type(ctx: &Ctx, m: &ModState, c: ClassId, w: &mut W
                     }
                     continue;
                 }
-                let sym = ctor.name.map(|n| n.sym).or(ctx.empty_sym);
-                let Some(fid) = sym.and_then(|s| class.constructors.get(&s).copied()) else {
+                let key = ast::constructor_key(ctor.name, ctx.interner);
+                let Some(fid) = key.and_then(|s| class.constructors.get(&s).copied()) else {
                     continue;
                 };
                 if !live(fid) {
@@ -1492,9 +1496,8 @@ pub(crate) fn constructor_text(
                 arguments,
                 ..
             } => {
-                let n = constructor
-                    .map(|n| ctx.name(n.sym).to_string())
-                    .unwrap_or_default();
+                let n = ast::constructor_key(*constructor, ctx.interner);
+                let n = n.map_or("", |k| ctx.name(k));
                 let args: Vec<Ty> = ctx.class_params[c.0 as usize]
                     .iter()
                     .map(|p| Ty::Param {
@@ -1503,7 +1506,7 @@ pub(crate) fn constructor_text(
                         nullable: false,
                     })
                     .collect();
-                let (js, _) = e.ext_type_construct(c, args, true, &n, arguments, None);
+                let (js, _) = e.ext_type_construct(c, args, true, n, arguments, None);
                 flush_stmts(&mut e, &mut body);
                 crate::emit_line!(body, "$this = {};", js.code);
             }
diff --git a/crates/emit_native/src/lower/calls.rs b/crates/emit_native/src/lower/calls.rs
index 2b60fe549b..bbc444073d 100644
--- a/crates/emit_native/src/lower/calls.rs
+++ b/crates/emit_native/src/lower/calls.rs
@@ -1170,7 +1170,10 @@ impl<'a, 'c> FnBuilder<'a, 'c> {
 
     /// The name under which the class keeps the constructor written `C.name`:
     /// `C.new` is the unnamed one.
-    fn constructor_key(&self, name: dartforge_intern::SymbolId) -> dartforge_intern::SymbolId {
+    pub(super) fn constructor_key(
+        &self,
+        name: dartforge_intern::SymbolId,
+    ) -> dartforge_intern::SymbolId {
         if self.ctx.symbol_name(name) == "new" {
             return self.ctx.interner.lookup("").unwrap_or(name);
         }
diff --git a/crates/emit_native/src/lower/expressions.rs b/crates/emit_native/src/lower/expressions.rs
index d14efb4d4f..31a61516f5 100644
--- a/crates/emit_native/src/lower/expressions.rs
+++ b/crates/emit_native/src/lower/expressions.rs
@@ -1846,7 +1846,7 @@ impl<'a, 'c> FnBuilder<'a, 'c> {
                                     _ => self.ctx.interner.lookup(""),
                                 },
                             };
-                            match name_str {
+                            match name_str.map(|n| self.constructor_key(n)) {
                                 Some(n) => {
                                     self.build_te(ast, expr_id, decl, n, &arguments.args, expr.span)
                                 }
diff --git a/crates/emit_native/src/lower/extension_types.rs b/crates/emit_native/src/lower/extension_types.rs
index c207259245..b23defe72d 100644
--- a/crates/emit_native/src/lower/extension_types.rs
+++ b/crates/emit_native/src/lower/extension_types.rs
@@ -51,10 +51,7 @@ pub fn instance_owner(ctx: &Context, fid: usize) -> Option<ClassId> {
 pub fn primary_name(ctx: &Context, c: ClassId) -> Option<SymbolId> {
     let decl = ctx.program.class(c).decl?;
     match &ctx.program.unit(decl.unit).ast.decl(decl.decl).kind {
-        DeclKind::ExtensionType(ed) => match ed.constructor {
-            Some(n) => Some(n.sym),
-            None => ctx.interner.lookup(""),
-        },
+        DeclKind::ExtensionType(ed) => ed.constructor_key(ctx.interner),
         _ => None,
     }
 }
@@ -246,11 +243,12 @@ impl<'a, 'c> FnBuilder<'a, 'c> {
             return None;
         };
         let c = self.named_extension_type(ast, *target)?;
-        let is_constructor = primary_name(self.ctx, c) == Some(name.sym)
+        let name = self.constructor_key(name.sym);
+        let is_constructor = primary_name(self.ctx, c) == Some(name)
             || self.ctx.program.classes[c.0 as usize]
                 .constructors
-                .contains_key(&name.sym);
-        is_constructor.then_some((c, name.sym))
+                .contains_key(&name);
+        is_constructor.then_some((c, name))
     }
 
     /// `E.name(args)` (`expr` is the creation, whose static type gives the
@@ -269,7 +267,17 @@ impl<'a, 'c> FnBuilder<'a, 'c> {
             let Some(a) = args.first() else {
                 return self.unsupported("primary constructor without an argument", span);
             };
-            let v = self.lower_expr(ast, a.value);
+            // `const .new([1])`: the keyword makes the argument a constant too. In a
+            // constant context it already is.
+            let const_shorthand = matches!(
+                &ast.expr(expr).kind,
+                ExprKind::Call { target, .. } if super::constants::const_shorthand(ast, *target)
+            );
+            let v = if const_shorthand {
+                self.lower_in_const_context(ast, a.value)
+            } else {
+                self.lower_expr(ast, a.value)
+            };
             self.implicit_argument_cast(a.value, &v);
             if self.is_terminated() {
                 return v;
@@ -534,7 +542,7 @@ impl<'a, 'c> FnBuilder<'a, 'c> {
                     span,
                 } => {
                     let name_str = match constructor {
-                        Some(n) => Some(n.sym),
+                        Some(n) => Some(self.constructor_key(n.sym)),
                         None => self.ctx.interner.lookup(""),
                     };
                     val_ref = Some(match name_str {
diff --git a/crates/frontend/src/ast.rs b/crates/frontend/src/ast.rs
index 24f0d4ce0a..87808b07f4 100644
--- a/crates/frontend/src/ast.rs
+++ b/crates/frontend/src/ast.rs
@@ -454,6 +454,24 @@ pub struct ExtensionTypeDecl {
     pub members: Vec<MemberId>,
 }
 
+impl ExtensionTypeDecl {
+    /// The name under which the primary constructor is looked up: the empty one for
+    /// `extension type E(int x)` and for `extension type E.new(int x)`, which declare the same
+    /// constructor. `None` when `names` has no empty name.
+    pub fn constructor_key(&self, names: &dartforge_intern::Interner) -> Option<SymbolId> {
+        constructor_key(self.constructor, names)
+    }
+}
+
+/// The name under which a constructor declared as `C` or `C.name` is looked up: the empty one for
+/// `C` and for `C.new`. `None` when `names` has no empty name.
+pub fn constructor_key(name: Option<Name>, names: &dartforge_intern::Interner) -> Option<SymbolId> {
+    match name {
+        Some(n) if names.resolve(n.sym) != "new" => Some(n.sym),
+        _ => names.lookup(""),
+    }
+}
+
 #[derive(Debug, serde::Serialize, serde::Deserialize)]
 pub struct TypedefDecl {
     pub name: Name,
diff --git a/crates/ng_generator/src/metadata.rs b/crates/ng_generator/src/metadata.rs
index 4478930df4..121d87605d 100644
--- a/crates/ng_generator/src/metadata.rs
+++ b/crates/ng_generator/src/metadata.rs
@@ -1204,6 +1204,11 @@ impl<'r, 'a> MetadataReader<'r, 'a> {
         g
     }
 
+    /// `C(…)` and `C.new(…)` declare the same constructor.
+    fn is_unnamed(&self, c: &ast::Constructor) -> bool {
+        c.name.is_none_or(|n| self.name(&n) == "new")
+    }
+
     /// The dependencies of the unnamed constructor (or the first one), like
     /// `CompileTypeMetadataVisitor.unnamedConstructor`.
     fn dependencies(&self, decl: &Declaration<'a>, d: &mut Directive) {
@@ -1218,7 +1223,7 @@ impl<'r, 'a> MetadataReader<'r, 'a> {
         }
         let Some(ctor) = constructors
             .iter()
-            .find(|c| c.name.is_none())
+            .find(|c| self.is_unnamed(c))
             .or(constructors.first())
         else {
             return;
@@ -2163,7 +2168,7 @@ impl<'r, 'a> MetadataReader<'r, 'a> {
                 constructors.push(k);
             }
         }
-        let unnamed = constructors.iter().find(|k| k.name.is_none()).copied();
+        let unnamed = constructors.iter().find(|k| self.is_unnamed(k)).copied();
         let chosen = if !decl.is_abstract && (unnamed.is_some() || constructors.is_empty()) {
             unnamed
         } else {
diff --git a/crates/ngx_generator/src/metadata.rs b/crates/ngx_generator/src/metadata.rs
index 9462ae39f0..cbf302182a 100644
--- a/crates/ngx_generator/src/metadata.rs
+++ b/crates/ngx_generator/src/metadata.rs
@@ -1079,7 +1079,8 @@ fn source<'a>(lib: &'a Library, e: &ConstExpr) -> &'a str {
     &lib.source[e.offset..e.end]
 }
 
-/// The named superclass constructor that the initializers of `ctor` call.
+/// The named superclass constructor that the initializers of `ctor` call; `super.new(…)` calls
+/// the unnamed one.
 fn super_constructor<'a>(unit: &'a Library, ctor: &Constructor) -> Option<&'a str> {
     let (start, end) = ctor.initializers?;
     let text = unit.source.get(start..end)?;
@@ -1105,7 +1106,7 @@ fn super_constructor<'a>(unit: &'a Library, ctor: &Constructor) -> Option<&'a st
                 .trim_start_matches(names::is_trimmed)
                 .starts_with('(')
         {
-            return Some(&rest[..length]);
+            return Some(&rest[..length]).filter(|&name| name != "new");
         }
     }
     None
diff --git a/crates/ngx_generator/src/scanner/parser.rs b/crates/ngx_generator/src/scanner/parser.rs
index 1b22724cc7..8d775dd76f 100644
--- a/crates/ngx_generator/src/scanner/parser.rs
+++ b/crates/ngx_generator/src/scanner/parser.rs
@@ -952,7 +952,7 @@ impl<'a> Parser<'a> {
             i = self.type_params(i + 1, &mut type_parameters);
             let mut ctor_name = None;
             if self.k(i) == Tk::Dot && self.id(i + 1) {
-                ctor_name = Some(self.lex(i + 1).to_string());
+                ctor_name = Some(self.lex(i + 1).to_string()).filter(|n| n != "new");
                 i += 2;
             }
             let mut primary = None;
diff --git a/crates/types/src/const_eval/cycles.rs b/crates/types/src/const_eval/cycles.rs
index 3195a97cc2..3cebfb9629 100644
--- a/crates/types/src/const_eval/cycles.rs
+++ b/crates/types/src/const_eval/cycles.rs
@@ -1258,13 +1258,16 @@ impl<'p, 'a> Walk<'p, 'a> {
                 self.creation(e, is_const, in_const, arguments);
             }
             ExprKind::Call { target, arguments } => {
-                if matches!(self.m.resolved(u, e), Some(Resolved::Constructor(_))) {
-                    // Implicit creation: constant in a constant context
-                    // (or with the dot shorthand's `const`).
-                    let const_shorthand = matches!(
-                        a.expr(*target).kind,
-                        ExprKind::DotShorthand { const_: true, .. }
-                    );
+                // Implicit creation: constant in a constant context (or with the
+                // dot shorthand's `const`). The primary constructor of an
+                // extension type is no function, only its argument matters.
+                let const_shorthand = matches!(
+                    a.expr(*target).kind,
+                    ExprKind::DotShorthand { const_: true, .. }
+                );
+                if matches!(self.m.resolved(u, e), Some(Resolved::Constructor(_)))
+                    || const_shorthand && self.m.called_extension_primary(u, *target).is_some()
+                {
                     self.creation(e, in_const || const_shorthand, in_const, arguments);
                     return;
                 }
diff --git a/crates/types/src/const_eval/evaluation.rs b/crates/types/src/const_eval/evaluation.rs
index 32eb221911..4a7f0b993d 100644
--- a/crates/types/src/const_eval/evaluation.rs
+++ b/crates/types/src/const_eval/evaluation.rs
@@ -1237,25 +1237,13 @@ impl<'a> Engine<'a> {
                     }
                     // `const E(0)` through the primary constructor of an extension
                     // type (without a function in the model): the representation.
-                    let static_ = self
-                        .body
-                        .units
-                        .get(u.0 as usize)
-                        .and_then(|b| b.get_type(e));
-                    if let Some(t) = static_
-                        && let Type::ExtensionType { decl: k, .. } = self.table.get(t).clone()
-                        && let Some(r) = self.extension_primary(
-                            cx,
-                            e,
-                            k,
-                            constructor.map(|n| n.sym),
-                            arguments,
-                            true,
-                        )
-                    {
-                        return r;
-                    }
-                    return self.inv(u, e, c::INVALID_CONSTANT);
+                    return match self.created_extension_primary(u, e, name.map(|n| n.sym)) {
+                        Some(primary) => {
+                            let kw = self.creation_keyword(u, e, keyword.is_some());
+                            self.extension_primary(cx, e, primary, arguments, kw)
+                        }
+                        None => self.inv(u, e, c::INVALID_CONSTANT),
+                    };
                 };
                 let kw = self.creation_keyword(u, e, keyword.is_some());
                 let r = self.call_constructor(cx, e, *f, arguments, kw, None);
@@ -1298,14 +1286,12 @@ impl<'a> Engine<'a> {
                 // `A.n(1)`), which the model does not keep as a function: the creation
                 // is worth the representation (`_fieldMap[representation]`, 3.6.2
                 // `evaluation.dart:2573-2578`), the evaluated argument.
-                if let Some(r) = self.creation_via_extension_primary(
-                    cx,
-                    e,
-                    tgt,
-                    arguments,
-                    in_const || explicit_const,
-                ) {
-                    return r;
+                if let Some(primary) = self.called_extension_primary(u, tgt) {
+                    if !in_const && !explicit_const {
+                        return self.generic(u, e, false);
+                    }
+                    let keyword = self.creation_keyword(u, e, explicit_const);
+                    return self.extension_primary(cx, e, primary, arguments, keyword);
                 }
                 // `assert(…)` as an expression is a `FunctionExpressionInvocation`
                 // (the generic `visitNode`), not a `MethodInvocation`.
@@ -3116,9 +3102,27 @@ impl<'a> Engine<'a> {
         in_const: bool,
     ) -> R {
         let u = cx.unit;
+        // `p.C.new` with a deferred `p`: to the front end it is no constant, with the error of
+        // `p.C`; the analyzer does not look at the prefix of a constructor.
+        let deferred = self.behind_deferred_prefix(u, e);
+        if deferred
+            && self.table.for_compile
+            && let Constant::Invalid(i) = self.evaluate(cx, tgt, in_const)
+        {
+            return Constant::Invalid(i);
+        }
         if let Some(k) = self.extension_primary_tearoff(u, e) {
             return Constant::Value(self.constructor_reference(cx, e, Function::Primary(k)));
         }
+        if deferred
+            && !self.table.for_compile
+            && matches!(
+                self.resolved(u, e),
+                Some(Resolved::Constructor(_) | Resolved::ForwardedConstructor { .. })
+            )
+        {
+            return self.constant_value(cx, e, e, true);
+        }
         let a = self.ast(u);
         let simple_target = matches!(a.expr(tgt).kind, ExprKind::Identifier(_));
         let res_target = self.resolved(u, tgt).cloned();
@@ -3157,6 +3161,10 @@ impl<'a> Engine<'a> {
             && self.program.class(*k).kind == ClassKind::ExtensionType
             && !simple_target
         {
+            // `p.E.zero` with a deferred `p`: the error is at the type, as for a class.
+            if deferred && let ExprKind::Property { name: written, .. } = &a.expr(tgt).kind {
+                return self.deferred_library_error(u, e, written.span);
+            }
             return self.constant_value(cx, e, e, true);
         }
         let prefix = match self.evaluate(cx, tgt, in_const) {
@@ -3235,23 +3243,17 @@ impl<'a> Engine<'a> {
     }
 
     /// The extension type whose primary constructor `e` tears off (`X.new`),
-    /// which is not an element and stays unresolved. Only for a compiler: a
-    /// constant for the CFE, not for the analyzer.
+    /// which is not an element and stays unresolved.
     pub fn extension_primary_tearoff(&self, u: UnitId, e: ExprId) -> Option<ClassId> {
-        if !self.table.for_compile || self.resolved(u, e).is_some() {
+        if self.resolved(u, e).is_some() {
             return None;
         }
         let a = self.ast(u);
         let ExprKind::Property { target, name, .. } = &a.expr(e).kind else {
             return None;
         };
-        let target = match &a.expr(*target).kind {
-            ExprKind::TypeArguments { target, .. } => target,
-            _ => target,
-        };
-        self.resolved(u, *target)
-            .and_then(|r| self.extension_type_named(r))
-            .filter(|k| self.extension_primary_of(*k, Some(name.sym)).is_some())
+        self.named_class(u, *target)
+            .filter(|k| self.extension_primary_of(u, *k, Some(name.sym)).is_some())
     }
 
     /// Is `e` a constant that a declaration has without a `const` variable: the
@@ -3296,7 +3298,7 @@ impl<'a> Engine<'a> {
             Some(Resolved::Element(Element::Class(_) | Element::Typedef(_))) => {
                 self.later_analyzer(u)
             }
-            _ => false,
+            _ => !self.table.for_compile && self.extension_primary_tearoff(u, e).is_some(),
         }
     }
 
@@ -3317,12 +3319,11 @@ impl<'a> Engine<'a> {
         is_prefix && self.deferred_prefix(u, root)
     }
 
-    /// The class that `r` names; for a compiler, also through a `typedef` of an
-    /// extension type.
+    /// The class that `r` names, also through a `typedef` of an extension type.
     fn extension_type_named(&self, r: &Resolved) -> Option<ClassId> {
         match r {
             Resolved::Element(Element::Class(k)) => Some(*k),
-            Resolved::Element(Element::Typedef(t)) if self.table.for_compile => {
+            Resolved::Element(Element::Typedef(t)) => {
                 match self
                     .table
                     .get(self.outline.typedefs[t.0 as usize].target_type)
@@ -3550,8 +3551,9 @@ impl<'a> Engine<'a> {
             ExprKind::InstanceCreation { .. } => {
                 Some(c::CONST_CONSTRUCTOR_CONSTANT_FROM_DEFERRED_LIBRARY)
             }
-            ExprKind::Call { .. }
-                if matches!(self.resolved(u, p), Some(Resolved::Constructor(_))) =>
+            ExprKind::Call { target, .. }
+                if matches!(self.resolved(u, p), Some(Resolved::Constructor(_)))
+                    || self.called_extension_primary(u, *target).is_some() =>
             {
                 Some(c::CONST_CONSTRUCTOR_CONSTANT_FROM_DEFERRED_LIBRARY)
             }
@@ -3616,31 +3618,51 @@ impl<'a> Engine<'a> {
         Some(Constant::Invalid(Box::new(i)))
     }
 
-    /// `tgt(args)` that creates through the primary constructor of an extension
-    /// type: the target is the type (`A`) or `A.the_name` with the primary's name.
-    /// Outside a constant context it is the generic one; the primary without
-    /// `const`, too.
-    fn creation_via_extension_primary(
-        &mut self,
-        cx: &Ctx,
-        e: ExprId,
+    /// The class that the expression `e` names, with or without an import prefix and
+    /// type arguments: `E`, `p.E`, `E<int>`.
+    fn named_class(&self, u: UnitId, e: ExprId) -> Option<ClassId> {
+        let e = match &self.ast(u).expr(e).kind {
+            ExprKind::TypeArguments { target, .. } => *target,
+            _ => e,
+        };
+        self.extension_type_named(self.resolved(u, e)?)
+    }
+
+    /// The extension type whose primary constructor, which is not an element, a call of
+    /// `tgt` invokes, and whether it is `const`: `E(1)`, `p.E(1)`, `E<int>(1)`, `E.name(1)`,
+    /// `.name(1)`.
+    pub(super) fn called_extension_primary(
+        &self,
+        u: UnitId,
         tgt: ExprId,
-        arguments: &ast::Arguments,
-        in_const: bool,
-    ) -> Option<R> {
-        let u = cx.unit;
-        let a = self.ast(u);
-        let (cls, the_name) = match &a.expr(tgt).kind {
-            ExprKind::Identifier(_) => (self.resolved(u, tgt).cloned(), None),
+    ) -> Option<(ClassId, bool)> {
+        let (k, the_name) = match &self.ast(u).expr(tgt).kind {
+            // The declaration is the context's.
+            ExprKind::DotShorthand { name, .. } => (self.named_class(u, tgt)?, Some(name.sym)),
+            _ if let Some(k) = self.named_class(u, tgt) => (k, None),
             ExprKind::Property { target, name, .. } => {
-                (self.resolved(u, *target).cloned(), Some(name.sym))
+                (self.named_class(u, *target)?, Some(name.sym))
             }
-            // `.new(1)`, `.name(1)`: the declaration is the context's.
-            ExprKind::DotShorthand { name, .. } => (self.resolved(u, tgt).cloned(), Some(name.sym)),
             _ => return None,
         };
-        let k = self.extension_type_named(cls.as_ref()?)?;
-        self.extension_primary(cx, e, k, the_name, arguments, in_const)
+        (self.extension_primary_of(u, k, the_name)).map(|et| (k, et.const_))
+    }
+
+    /// [`Self::called_extension_primary`] of the creation `e` with a keyword, whose
+    /// written constructor is `the_name`.
+    pub(super) fn created_extension_primary(
+        &self,
+        u: UnitId,
+        e: ExprId,
+        the_name: Option<SymbolId>,
+    ) -> Option<(ClassId, bool)> {
+        if self.resolved(u, e).is_some() {
+            return None;
+        }
+        let Type::ExtensionType { decl, .. } = self.table.get(self.the_static(u, e)) else {
+            return None;
+        };
+        (self.extension_primary_of(u, *decl, the_name)).map(|et| (*decl, et.const_))
     }
 
     /// The type that the class `k` with `args` denotes when it is written as an
@@ -3712,10 +3734,11 @@ impl<'a> Engine<'a> {
         (!crate::ops::mentions_free(self.table, t, &Default::default(), 0)).then_some(t)
     }
 
-    /// The declaration of extension type `k`, when `the_name` (that of a written
-    /// constructor) names its primary constructor.
-    fn extension_primary_of(
+    /// The declaration of extension type `k`, when `the_name` (that of a constructor
+    /// written in unit `u`) names its primary constructor.
+    pub(super) fn extension_primary_of(
         &self,
+        u: UnitId,
         k: ClassId,
         the_name: Option<SymbolId>,
     ) -> Option<&'a ast::ExtensionTypeDecl> {
@@ -3723,34 +3746,127 @@ impl<'a> Engine<'a> {
         let ast::DeclKind::ExtensionType(et) = &self.ast(d.unit).decl(d.decl).kind else {
             return None;
         };
-        let of_primary = match (the_name, et.constructor) {
-            (None, None) => true,
-            (Some(n), Some(c)) => n == c.sym,
-            (Some(n), None) => self.interner.resolve(n) == "new",
-            (None, Some(_)) => false,
-        };
-        of_primary.then_some(et)
+        let written = the_name.filter(|n| self.interner.resolve(*n) != "new");
+        // A private name is that of its library.
+        if written.is_some_and(|n| self.interner.resolve(n).starts_with('_'))
+            && self.program.class(k).library != self.program.unit(u).library
+        {
+            return None;
+        }
+        let key = written.or_else(|| self.interner.lookup(""));
+        (et.constructor_key(self.interner) == key).then_some(et)
     }
 
-    /// The creation through the primary constructor of extension type `k`
-    /// (`the_name`: that of the written constructor): it is worth the
-    /// representation, the evaluated argument.
+    /// The arguments of the constant creation `e` that `InvalidConstant.genericError`
+    /// gives a code of their own: none of a dot shorthand, which is no
+    /// `InstanceCreationExpression`, and the named ones only after 3.6.
+    fn mark_creation_arguments(&mut self, u: UnitId, e: ExprId, arguments: &ast::Arguments) {
+        let a = self.ast(u);
+        if let ExprKind::Call { target, .. } = &a.expr(e).kind
+            && matches!(a.expr(*target).kind, ExprKind::DotShorthand { .. })
+        {
+            return;
+        }
+        let named_too = self.later_analyzer(u);
+        for arg in arguments.args.iter() {
+            if arg.name.is_none() || named_too {
+                self.creation_args.insert((u, arg.value));
+            }
+        }
+    }
+
+    /// The constant creation `e`, with the keyword at `keyword`, through the primary
+    /// constructor of the extension type `k`, which is `const` or not.
     fn extension_primary(
         &mut self,
         cx: &Ctx,
         e: ExprId,
+        (k, const_): (ClassId, bool),
+        arguments: &ast::Arguments,
+        keyword: Option<Span>,
+    ) -> R {
+        let u = cx.unit;
+        if !const_ {
+            let span = keyword.unwrap_or_else(|| self.span(u, e));
+            let error = self.error(u, span, c::CONST_WITH_NON_CONST);
+            return Constant::Invalid(Box::new(error));
+        }
+        self.mark_creation_arguments(u, e, arguments);
+        let typ = self.the_static(u, e);
+        let r = self.primary_value(cx, k, typ, arguments, true);
+        self.format_constructor_error(u, e, r)
+    }
+
+    /// The object of type `typ` that the primary constructor of the extension type `k`
+    /// creates: it is worth its representation, the only argument, which is checked as the
+    /// argument of any constructor (`_checkParameters`).
+    fn primary_value(
+        &mut self,
+        cx: &Ctx,
         k: ClassId,
-        the_name: Option<SymbolId>,
+        typ: TypeId,
         arguments: &ast::Arguments,
         in_const: bool,
-    ) -> Option<R> {
+    ) -> R {
         let u = cx.unit;
-        let et = self.extension_primary_of(k, the_name)?;
-        if !in_const || !et.const_ {
-            return Some(self.generic(u, e, false));
+        let Some(arg) = arguments.args.iter().find(|x| x.name.is_none()) else {
+            return Constant::Value(self.unknown(typ));
+        };
+        let expected = self.representation_of(k, typ);
+        let v = match self.value_of(cx, arg.value, expected, in_const) {
+            Constant::Value(v) => v,
+            i => return i,
+        };
+        let at = ErrorAt {
+            unit: u,
+            span: self.span(u, arg.value),
+        };
+        let static_ = self.the_static(u, arg.value);
+        self.checked_representation(v, expected, at, Some(static_))
+    }
+
+    /// The declared type of the representation of `typ`, an instance of the extension type
+    /// `k`: that of the parameter of its primary constructor.
+    fn representation_of(&mut self, k: ClassId, typ: TypeId) -> TypeId {
+        let params = self.outline.classes[k.0 as usize].type_params.as_slice();
+        let declared = (self.program.class(k).representation)
+            .and_then(|v| self.outline.variables[v.0 as usize].declared_type);
+        let args = match self.table.get(typ) {
+            Type::ExtensionType { decl, args, .. } if *decl == k && args.len() == params.len() => {
+                args.to_vec()
+            }
+            _ if params.is_empty() => Vec::new(),
+            _ => return self.core.dynamic_,
+        };
+        match declared {
+            Some(t) => {
+                let map = params.iter().copied().zip(args).collect();
+                crate::ops::substitute(t, &map, self.table)
+            }
+            None => self.core.dynamic_,
         }
-        let x = arguments.args.iter().find(|x| x.name.is_none())?;
-        Some(self.evaluate(cx, x.value, true))
+    }
+
+    /// The argument `v` of a primary constructor, checked as `_checkParameters` does: the
+    /// object is worth it. `static_` is the type of its expression, at `at`.
+    fn checked_representation(
+        &mut self,
+        v: Value,
+        expected: TypeId,
+        at: ErrorAt,
+        static_: Option<TypeId>,
+    ) -> R {
+        if !self.matches_type(&v, expected) {
+            let exception = static_.is_some_and(|t| self.assignable(t, expected));
+            let mut e = self.error(at.unit, at.span, c::CONST_CONSTRUCTOR_PARAM_TYPE_MISMATCH);
+            e.args = vec![
+                self.format_without_alias(v.ty),
+                self.format_without_alias(expected),
+            ];
+            e.exception = exception;
+            return Constant::Invalid(Box::new(e));
+        }
+        Constant::Value(self.expected(v, expected))
     }
 
     /// The implicit instantiation of tear-off `e` (`typeArgumentTypes` of a
@@ -4875,11 +4991,7 @@ impl<'a> Engine<'a> {
             unit: u,
             span: self.span(u, e),
         };
-        for arg in args.args.iter() {
-            if arg.name.is_none() {
-                self.creation_args.insert((u, arg.value));
-            }
-        }
+        self.mark_creation_arguments(u, e, args);
         let r = self.evaluate_call(
             cx,
             error,
@@ -4993,7 +5105,19 @@ impl<'a> Engine<'a> {
             }
         }
         // `const` factory redirections up to a constructor that is not one.
-        let (f, typ) = self.follow_redirections(f, typ);
+        let (f, typ) = match self.follow_redirections(f, typ) {
+            (Function::Element(f), typ) => (f, typ),
+            (Function::Primary(k), typ) => {
+                let Some(v) = positional_args.into_iter().next() else {
+                    return Constant::Value(self.unknown(typ));
+                };
+                let (unit, span, static_) = (positional_targets.first().copied().flatten())
+                    .map_or((error.unit, error.span, None), |(u, s, t)| (u, s, Some(t)));
+                let expected = self.representation_of(k, typ);
+                return self.checked_representation(v, expected, ErrorAt { unit, span }, static_);
+            }
+            (_, typ) => return Constant::Value(self.unknown(typ)),
+        };
         // The constructor is not cycle-free (`isCycleFree`,
         // `evaluation.dart:3090-3099`): an unknown of the type, without an error.
         if self.graph.constructors_in_cycle.contains(&f) {
@@ -5043,7 +5167,7 @@ impl<'a> Engine<'a> {
         &mut self,
         mut f: FunctionElementId,
         mut typ: TypeId,
-    ) -> (FunctionElementId, TypeId) {
+    ) -> (Function, TypeId) {
         let mut seen = vec![f];
         loop {
             let fe = self.program.function(f);
@@ -5060,6 +5184,10 @@ impl<'a> Engine<'a> {
             let Some((g, t)) = self.redirection_target(f, typ) else {
                 break;
             };
+            let g = match g {
+                Function::Element(g) => g,
+                primary => return (primary, t),
+            };
             if !self.program.function(self.program.public(g)).const_ || seen.contains(&g) {
                 break;
             }
@@ -5067,7 +5195,24 @@ impl<'a> Engine<'a> {
             f = g;
             typ = t;
         }
-        (f, typ)
+        (Function::Element(f), typ)
+    }
+
+    /// The constructor of the class `k` with the key `key`, as the target of a constant
+    /// factory: one of its elements, or the primary of an extension type, when `const`.
+    fn constant_target(&self, k: ClassId, key: SymbolId) -> Option<Function> {
+        if let Some((g, _)) = self.program.constructor_or_forwarded(k, key) {
+            return Some(Function::Element(g));
+        }
+        let d = self.program.class(k).decl?;
+        let ast::DeclKind::ExtensionType(et) = &self.ast(d.unit).decl(d.decl).kind else {
+            return None;
+        };
+        let written = match self.interner.resolve(key) {
+            "new" => self.interner.lookup(""),
+            _ => Some(key),
+        };
+        (et.const_ && et.constructor_key(self.interner) == written).then_some(Function::Primary(k))
     }
 
     /// The constructor that factory `f` redirects to (`= C.the_name`), and the
@@ -5076,7 +5221,7 @@ impl<'a> Engine<'a> {
         &mut self,
         f: FunctionElementId,
         typ: TypeId,
-    ) -> Option<(FunctionElementId, TypeId)> {
+    ) -> Option<(Function, TypeId)> {
         let FunctionRef::Constructor { unit, member } = self.program.function(f).node else {
             return None;
         };
@@ -5085,13 +5230,17 @@ impl<'a> Engine<'a> {
         };
         let r = k.redirect.as_ref()?;
         // The type that the inference gave the target, in the type parameters of
-        // the factory's class.
+        // the factory's class. The analyzer reads the written type, except that
+        // of an alias (`= Alias.name`), which only the inference expands.
         if let Some(&target) = self
             .body
             .units
             .get(unit.0 as usize)
             .and_then(|b| b.redirect_types.get(&r.ty))
-            .filter(|_| self.table.for_compile)
+            .filter(|_| {
+                self.table.for_compile
+                    || crate::redirection::class_and_constructor(self.program, unit, r).is_none()
+            })
         {
             let (tgt, name) = crate::redirection::aliased_class_and_constructor(
                 self.program,
@@ -5104,13 +5253,14 @@ impl<'a> Engine<'a> {
                 Some(n) => n.sym,
                 None => self.interner.lookup("")?,
             };
-            let (g, _) = self.program.constructor_or_forwarded(tgt, key)?;
+            let g = self.constant_target(tgt, key)?;
             let owner = self.program.function(f).class?;
             let params = &self.outline.classes[owner.0 as usize].type_params;
             let map = match self.table.get(typ) {
-                Type::Interface { class, args, .. } if *class == owner => {
-                    params.iter().copied().zip(args.iter().copied()).collect()
-                }
+                Type::Interface { class, args, .. }
+                | Type::ExtensionType {
+                    decl: class, args, ..
+                } if *class == owner => params.iter().copied().zip(args.iter().copied()).collect(),
                 _ => HashMap::new(),
             };
             return Some((g, crate::ops::substitute(target, &map, self.table)));
@@ -5140,7 +5290,7 @@ impl<'a> Engine<'a> {
             Some(n) => n,
             None => self.interner.lookup("")?,
         };
-        let (g, _) = self.program.constructor_or_forwarded(tgt, the_key)?;
+        let g = self.constant_target(tgt, the_key)?;
         // The type arguments go through the declaration
         // (`ConstructorMember.redirectedConstructor`): a written target whose
         // arguments are type parameters of the factory's class
@@ -5148,18 +5298,17 @@ impl<'a> Engine<'a> {
         // of the original type when the class is the same; otherwise, raw.
         let raw = |m: &mut Self| {
             let n = m.program.class(tgt).type_params.len();
-            m.table.intern(Type::Interface {
-                class: tgt,
-                args: vec![m.core.dynamic_; n].into_boxed_slice(),
-                nullable: false,
-            })
+            m.created_type(tgt, vec![m.core.dynamic_; n])
         };
         let written_args: Vec<ast::TypeId> = match &self.ast(unit).ty(r.ty).kind {
             ast::TypeKind::Named { args, .. } => args.to_vec(),
             _ => Vec::new(),
         };
         let t = match self.table.get(typ).clone() {
-            Type::Interface { class, args, .. } if !written_args.is_empty() => {
+            Type::Interface { class, args, .. }
+            | Type::ExtensionType {
+                decl: class, args, ..
+            } if !written_args.is_empty() => {
                 let params = &self.program.class(class).type_params;
                 let mapped: Option<Vec<TypeId>> = written_args
                     .iter()
@@ -5180,21 +5329,40 @@ impl<'a> Engine<'a> {
                     .collect();
                 match mapped {
                     Some(a) if a.len() == self.program.class(tgt).type_params.len() => {
-                        self.table.intern(Type::Interface {
-                            class: tgt,
-                            args: a.into_boxed_slice(),
-                            nullable: false,
-                        })
+                        self.created_type(tgt, a)
                     }
                     _ => raw(self),
                 }
             }
-            Type::Interface { class, .. } if class == tgt => typ,
+            Type::Interface { class, .. } | Type::ExtensionType { decl: class, .. }
+                if class == tgt =>
+            {
+                typ
+            }
             _ => raw(self),
         };
         Some((g, t))
     }
 
+    /// The type of an object that a constructor of `k` creates.
+    fn created_type(&mut self, k: ClassId, args: Vec<TypeId>) -> TypeId {
+        let (args, nullable) = (args.into_boxed_slice(), false);
+        self.table
+            .intern(if self.program.class(k).kind == ClassKind::ExtensionType {
+                Type::ExtensionType {
+                    decl: k,
+                    args,
+                    nullable,
+                }
+            } else {
+                Type::Interface {
+                    class: k,
+                    args,
+                    nullable,
+                }
+            })
+    }
+
     /// The field formals of core's `pragma` and of the interop annotations
     /// (`JS`, `JSExport`) need no SDK body inference. A changed body,
     /// initializer, default or inheritance keeps the constructor opaque.
@@ -5831,6 +5999,14 @@ impl<'a> Engine<'a> {
                             );
                             return Generator::ready(r);
                         }
+                        // `: this(x)` to the primary constructor of an extension type.
+                        if tgt.is_none()
+                            && (self.extension_primary_of(cu, k, constructor.map(|n| n.sym)))
+                                .is_some_and(|et| et.const_)
+                        {
+                            let r = self.primary_value(&cxi, k, typ, arguments, false);
+                            return Generator::ready(r);
+                        }
                     }
                     ast::Initializer::Assert {
                         condition,
diff --git a/crates/types/src/const_eval/potential.rs b/crates/types/src/const_eval/potential.rs
index b430870035..e58aae3373 100644
--- a/crates/types/src/const_eval/potential.rs
+++ b/crates/types/src/const_eval/potential.rs
@@ -57,7 +57,9 @@ pub fn collect_into(
             ) {
                 return;
             }
-            if let Some(Resolved::Constructor(_)) = m.resolved(u, e) {
+            if matches!(m.resolved(u, e), Some(Resolved::Constructor(_)))
+                || m.called_extension_primary(u, *target).is_some()
+            {
                 if !in_const {
                     nodes.push(span);
                 }
@@ -146,9 +148,6 @@ pub fn collect_into(
         }
         ExprKind::Property { target, name, .. } => {
             // What the CFE evaluates besides (see `Engine::property`).
-            if m.extension_primary_tearoff(u, e).is_some() {
-                return;
-            }
             if m.is_cfe_access(u, e) {
                 collect_into(m, cx, *target, params_list, in_const, nodes);
                 return;
@@ -160,7 +159,7 @@ pub fn collect_into(
             let is_constructor = matches!(
                 m.resolved(u, e),
                 Some(Resolved::Constructor(_) | Resolved::ForwardedConstructor { .. })
-            );
+            ) || m.extension_primary_tearoff(u, e).is_some();
             if is_constructor || m.is_constant_of_declaration(u, e) {
                 return;
             }
diff --git a/crates/types/src/const_eval/verifier.rs b/crates/types/src/const_eval/verifier.rs
index 4b4d56d8cf..7907b50299 100644
--- a/crates/types/src/const_eval/verifier.rs
+++ b/crates/types/src/const_eval/verifier.rs
@@ -493,8 +493,7 @@ impl Verifier<'_, '_> {
         let d = program.class(class).decl?;
         match &program.unit(d.unit).ast.decl(d.decl).kind {
             ast::DeclKind::ExtensionType(et) => {
-                let written = et.constructor.map(|n| n.sym);
-                (written.or_else(|| self.m.interner.lookup("")) == Some(name)).then_some(et.const_)
+                (et.constructor_key(self.m.interner) == Some(name)).then_some(et.const_)
             }
             _ => None,
         }
@@ -1840,6 +1839,10 @@ impl Verifier<'_, '_> {
                         && !self.non_const_forwarded(*ty, *constructor, a.expr(e).span)
                         && (self.m)
                             .forwarded_constructor(u, e, name.map(|n| n.sym))
+                            .is_some()
+                    || const_
+                        && (self.m)
+                            .created_extension_primary(u, e, name.map(|n| n.sym))
                             .is_some();
                 // `visitInstanceCreationExpression` (`isConst`: `const`, or
                 // without a keyword in a constant context).
@@ -1858,9 +1861,16 @@ impl Verifier<'_, '_> {
                 }
             }
             ExprKind::Call { target, arguments } => {
-                if in_const
+                // `const .id(…)` is a constant creation outside a constant
+                // context too (`visitDotShorthandConstructorInvocation`).
+                let const_shorthand = matches!(
+                    a.expr(*target).kind,
+                    ExprKind::DotShorthand { const_: true, .. }
+                );
+                if (in_const || const_shorthand)
                     && (matches!(self.m.resolved(u, e), Some(Resolved::Constructor(_)))
-                        || self.m.forwarded_call(u, e, *target).is_some())
+                        || self.m.forwarded_call(u, e, *target).is_some()
+                        || self.m.called_extension_primary(u, *target).is_some())
                 {
                     // The `NamedType` of the creation without `new`: the call's type
                     // arguments or those of the `C<T>` before `.the_name`.
@@ -2657,6 +2667,7 @@ impl Verifier<'_, '_> {
             Some(the_name.sym)
         };
         the_key.is_some_and(|k| program.class(c).constructors.contains_key(&k))
+            || (self.m.extension_primary_of(u, c, Some(the_name.sym))).is_some()
     }
 
     fn annotation_type(&self, x: ast::TypeId) -> Option<TypeId> {
diff --git a/crates/types/src/inference/calls.rs b/crates/types/src/inference/calls.rs
index e943f31d80..2e439ab929 100644
--- a/crates/types/src/inference/calls.rs
+++ b/crates/types/src/inference/calls.rs
@@ -2942,7 +2942,7 @@ impl<'a> BodyInferrer<'a> {
         let d = cl.decl?;
         match &self.program.unit(d.unit).ast.decl(d.decl).kind {
             ast::DeclKind::ExtensionType(et)
-                if et.constructor.map(|n| n.sym).or(self.sym.empty) == Some(the_name) =>
+                if et.constructor_key(self.interner) == Some(the_name) =>
             {
                 Some(None)
             }
diff --git a/crates/types/src/inference/expr.rs b/crates/types/src/inference/expr.rs
index 49addedc76..9c48da31da 100644
--- a/crates/types/src/inference/expr.rs
+++ b/crates/types/src/inference/expr.rs
@@ -8427,21 +8427,42 @@ impl<'a> BodyInferrer<'a> {
     fn const_primary(&self, cx: &Body, tgt: ExprId) -> bool {
         let a = ast(self, cx);
         let bt = &self.body_types.units[cx.unit.0 as usize];
-        let (cls, the_name) = match &a.expr(tgt).kind {
-            ExprKind::Identifier(_) => (tgt, self.sym.empty),
-            ExprKind::Property { target, name, .. } => (*target, Some(name.sym)),
-            _ => return false,
+        // The class that an expression names, with or without an import prefix and type
+        // arguments: `E`, `p.E`, `E<int>`.
+        let named = |e: ExprId| {
+            let e = match &a.expr(e).kind {
+                ExprKind::TypeArguments { target, .. } => *target,
+                _ => e,
+            };
+            match bt.get_resolved(e)? {
+                Resolved::Element(Element::Class(c)) => Some(*c),
+                Resolved::Element(Element::Typedef(t)) => {
+                    match self
+                        .table
+                        .get(self.outline.typedefs[t.0 as usize].target_type)
+                    {
+                        Type::ExtensionType { decl, .. } => Some(*decl),
+                        _ => None,
+                    }
+                }
+                _ => None,
+            }
         };
-        let Some(Resolved::Element(Element::Class(c))) = bt.get_resolved(cls) else {
-            return false;
+        let (c, the_name) = match &a.expr(tgt).kind {
+            // The declaration is the context's.
+            ExprKind::DotShorthand { name, .. } => (named(tgt), Some(name.sym)),
+            _ if named(tgt).is_some() => (named(tgt), None),
+            ExprKind::Property { target, name, .. } => (named(*target), Some(name.sym)),
+            _ => return false,
         };
-        let Some(the_name) = the_name else {
+        let the_name = the_name.filter(|n| Some(*n) != self.sym.new_);
+        let (Some(c), Some(the_name)) = (c, the_name.or(self.sym.empty)) else {
             return false;
         };
-        if self.constructor_or_primary(*c, the_name) != Some(None) {
+        if self.constructor_or_primary(c, the_name) != Some(None) {
             return false;
         }
-        let Some(d) = self.program.class(*c).decl else {
+        let Some(d) = self.program.class(c).decl else {
             return false;
         };
         matches!(&self.program.unit(d.unit).ast.decl(d.decl).kind, ast::DeclKind::ExtensionType(et) if et.const_)
diff --git a/crates/types/src/inference/functions.rs b/crates/types/src/inference/functions.rs
index fcbdfe7fbf..a8962499ed 100644
--- a/crates/types/src/inference/functions.rs
+++ b/crates/types/src/inference/functions.rs
@@ -1912,9 +1912,18 @@ fn super_constructor(
         })
         .flatten();
     let (s, st) = analyzer_supertype(inf, c)?;
-    let key = the_name.or(inf.sym.empty)?;
+    let mut key = the_name.or(inf.sym.empty)?;
     if Some(key) == inf.sym.new_ {
-        return None;
+        // `super.new()` is `super()`. The analyzer 3.6.2 does not find it and refuses every
+        // `super.x` of the constructor (UP138); the front end and the later analyzers do.
+        let unit = inf.program.class(c).decl.map(|d| d.unit);
+        let old = unit.is_none_or(|u| {
+            inf.program.reference(u) == dartforge_diagnostics::AnalyzerReference::V3_6
+        });
+        if old && !inf.table.for_compile {
+            return None;
+        }
+        key = inf.sym.empty?;
     }
     let mut current = s;
     let mut passed_on = false;
@@ -1993,9 +2002,12 @@ fn super_parameters(
     let (positional_args, named_args): (Vec<TypeId>, Vec<(dartforge_intern::SymbolId, TypeId)>) =
         match associated {
             Some((s, st, k)) => {
+                // Its types are in terms of the class that declares it, which is not `s`
+                // when `s` is a mixin application (`class S = A<int> with M;`).
                 let map = match inf.table.get(st).clone() {
                     Type::Interface { args, .. } => {
-                        let ps = inf.outline.classes[s.0 as usize].type_params.clone();
+                        let (owner, args) = forwarding_superclass(inf, s, args);
+                        let ps = inf.outline.classes[owner.0 as usize].type_params.clone();
                         (ps.len() == args.len()).then(|| inf.map(&ps, &args))
                     }
                     _ => None,
```

## 9. Resposta às leituras da versão anterior

| Objeção | Resposta |
|---|---|
| astra A: valor desconhecido vira erro de tipo | **Aceita.** Era uma regressão. Resolvida pela FE97 (`type_match` responde "não sei") e pela regra 3. O programa dela é o caso 1115, da FE97 |
| astra B e C, sonnet A: fábrica constante até o primário, e troca de `T` com dono extension type | **Aceitas.** Viraram a FE108: `constant_target`, `created_type`, caso 1116 e dois programas recusados |
| astra 3A, sonnet B: `insert` grava a chave crua | **Aceita.** Não há mais `DerefMut`; `insert` e `entry` trocam. Teste `augmentation_of_a_constructor_written_as_new` |
| astra 3B: `q.E.new` do corpo de um extension type | **Aceita.** É a FE110; `deferred.dart` |
| astra 3C: `G<T>.new` do primário sem o erro de parâmetro de tipo | **Aceita.** `referenced_constructor` pergunta também pelo primário; `primary_targets.dart`, linha 18 |
| astra 3D: argumento adiado dentro de `P(q.value)` | **Aceita.** `deferred_library_code` usa `called_extension_primary`; `deferred.dart`, linhas 6, 8 e 10 |
| astra 3E: ciclo por aplicação de mixin | Verdadeira e anterior a esta mudança. É a FE109 (#370) |
| astra 3F: `ng_generator` procura pela árvore | **Aceita.** As duas buscas foram corrigidas |
| astra 3G: limites de 16, 32 e 64 | Verdadeira e anterior. `super_constructor`, `forwarding_superclass` e `constructors_class` estão na lista da FE111 (#373) |
| astra D: criações aninhadas são avaliadas uma vez por nível | Verdadeira, e é o mesmo caminho das classes. O custo está dito no ponto 5; não mudo só para o primário |
| astra: 19 linhas de `deferred_tear_offs`, e são 18 | Certo. A ficha dizia 19 |
| astra e sonnet: o texto do custo estava errado | Certo. Refeito no ponto 5 |
| sonnet: `const f = E.new;` passa a valer no `analyze` 3.6.2 | É o certo: `dart analyze` 3.6.2 e 3.14.5 aceitam (programa da #260) |
| sonnet: emissores comparam o nome cru de um lado | Conferido um por um: `extension_type.rs` (declaração e `: this.new`), `extension_types.rs` (chamada, `: this.new`) e `expressions.rs` (`const E.new(1)`) usam a mesma troca dos dois lados |
| astra 5.2: um tipo único `ConstructorTarget` com `Declared`, `Forwarded` e `Primary` | Não nesta mudança. `Function::{Element, Primary}` já leva essa resposta nos dois lugares que precisam dela, a leitura e a cadeia de fábricas. Trocar os outros leitores mudaria código que está certo |
| astra E (versão do v17): corpo do primário da linguagem 3.13 | Verdadeira e anterior. Número e ficha próprios |
| astra F (versão do v17): conjunto com muitos construtores diferentes é quadrático | Vale para qualquer constante desse tipo, também de classe. Sem mudança |

Leituras da versão sobre a FE97 (`EXTNEW.2.astra63.md`, `EXTNEW.2.sonnet.md`). Todos os programas foram rodados nas duas VMs, nos dois `dart analyze` e no nosso main (`target/tmp-lang/ext2` a `ext6`).

| Objeção | Resposta |
|---|---|
| sonnet: `Interner` sem `use` em `model.rs`, e o diff não compila | **Aceita.** Erro meu. `debug_ctor.rs` e `subtyping_cases.rs` já estão no diff; a ficha só mostrava o código de `src` |
| sonnet e astra 3C: o segundo gerador (`ngx_generator`) | **Aceita.** Três lugares, e um teste que compara o texto gerado com `super.new()` e sem ele |
| sonnet: fábrica por apelido até o primário | **Aceita em parte.** Na compilação a FE97 já expande o apelido (`redirect_types`). No `analyze` faltava: regra 7, e programas `g1` a `g4` |
| sonnet: `resolve.rs` muda o tipo de `super.x` sem olhar a versão | O tipo já é esse nos dois Darts e no nosso main (`h1.dart`). Entrou no ponto 4 |
| astra A: `const .new([1])` mutável no nativo | **Aceita.** É a N356 |
| astra 3A: `const .new(bad)` fora de contexto constante | **Aceita**, no verificador e no grafo. Ao conferir achei mais três formas aceitas por engano, também com classes: argumento não constante, construtor sem `const`, e por apelido (`j1.dart`) |
| astra B: argumento nomeado lido tarde no JavaScript | **Confirmada**, anterior e de toda chamada, não só de tipos de extensão. É a JS225 (#211), já aprovada em outra ficha |
| astra C: parâmetro de tipo `v` | **Aceita.** É a JS332 |
| astra 3B: variável de tipo dentro de um registro | **Confirmada**, e maior do que a objeção: FE125 (#469), com ficha própria |
| astra D e as previsões de custo | **Aceitas.** O teto de 80.200 estava errado, e o custo por classe também. Ponto 5 refeito. Não mudo a visita só para o primário: seria diferente da de classes |
| astra 3D: `Constructors::default()` sem nomes, e `Deref` deixa ler com a chave crua | Verdade, sem efeito hoje: `default` só ocupa o lugar do mapa enquanto ele é tirado e devolvido em `augmentation.rs`, e ninguém usa índice, `range` ou `get_key_value` nele (procurei em toda a árvore). `keys()` é usado em três lugares do LSP e dá a chave `""`, que é a certa. Fica como está |
| astra 3E: `constant_target` não confere o nome privado | Certo. Quem chega ali já passou pela inferência, que recusa o destino privado de outra biblioteca. Conferir de novo não muda nenhum programa |
| astra 4: "argumento desconhecido é sempre aceito" é forte demais | Certo na leitura do `analyze`: ali vale a regra do analisador. A regra 3 fala da compilação |
| astra 5.1 e sonnet 5: gravar o primário no `ClassElement`, ou uma resolução própria na inferência | É um desenho melhor, e não entra aqui: troca os leitores que estão certos, em quatro crates, sem mudar o resultado de nenhum programa. Com as cinco perguntas desta ficha (`called_extension_primary`, `created_extension_primary`, `extension_primary_of`, `constructor_key`, `creation_te`) todos os leitores conhecidos respondem igual |

## 10. Definições abertas e conferidas (árvore desta ficha, sobre a FE97)

| Arquivo | Nome e linha |
|---|---|
| `types/src/const_eval/evaluation.rs` | `span` :353, `the_static` :380, `resolved` :388, `format_without_alias` :414, `matches_type` :439, `type_match` :449, `expected` :496, `assignable` :705, `unknown` :714, `error` :740, `generic` :844 |
| `types/src/const_eval/evaluation.rs` | `constructor_reference` :999, `creation_keyword` :1557, `format_constructor_error` :1575, `property` :3096, `later_analyzer` :3285, `behind_deferred_prefix` :3307, `extension_type_named` :3323, `deferred_prefix` :3342, `deferred_library_error` :3370, `constant_value` :3897 |
| `types/src/const_eval/evaluation.rs` | `named_class` :3623, `called_extension_primary` :3634, `created_extension_primary` :3653, `extension_primary_of` :3739, `extension_primary` :3780, `mark_creation_arguments` :3763, `primary_value` :3803, `representation_of` :3830, `checked_representation` :3852 |
| `types/src/const_eval/evaluation.rs` | `forwarded_call` :4934, `value_of` :5152, `follow_redirections` :5166, `constant_target` :5203, `redirection_target` :5220, `created_type` :5348 |
| `types/src/const_eval/verifier.rs` | `constant_creation` :2340 |
| `types/src/redirection.rs` | `class_and_constructor` :20, `aliased_class_and_constructor` :33 |
| `emit_native/src/lower/constants.rs` | `lower_in_const_context` :1086, `const_shorthand` :1095, `canonical_constant` :700, `canonical_without_key` :737 |
| `emit_native/src/lower/extension_types.rs` | `creation_te` :225, `build_te` :257 |
| `emit_js/src/extension_type.rs` | `emit_extension_type` :1079 |
| `types/src/ops.rs` | `substitute` :695 |
| `types/src/inference/functions.rs` | `super_constructor` :1901, `super_parameters` :1960, `forwarding_superclass` :2251 |
| `types/src/inference/calls.rs` | `constructor_or_primary` :2930 |
| `types/src/inference/expr.rs` | `const_primary` :8427 |
| `types/src/resolved.rs` | `get_resolved` :488 |
| `elements/src/model.rs` | `constructor_or_forwarded` :870, `reference` :993, `written_constructor` :1305 |
| `elements/src/model.rs` | `Constructors` :619 |
| `frontend/src/ast.rs` | `constructor_key` :461 |
| `emit_native/src/lower/calls.rs` | `constructor_key` :1173 |
| `intern/src/lib.rs` | `lookup` :86, `intern` :117, `resolve` :146 |

## 11. Arquivos que mudam (fase 3)

- `corpus/js/1081_typed_super_parameter_through_a_mixin_application.dart`
- `corpus/js/1094_constants_of_primary_constructors_behind_a_prefix/lib.dart`
- `corpus/js/1094_constants_of_primary_constructors_behind_a_prefix/main.dart`
- `corpus/js/1116_constant_factories_to_a_primary_constructor.dart`
- `corpus/js/1220_type_parameter_named_as_a_primary_parameter.dart`
- `corpus/js/986_extension_type_constructors_written_as_new.dart`
- `corpus/js/987_class_constructors_written_as_new.dart`
- `corpus/js/988_primary_constructor_declared_as_new.dart`
- `corpus/js/989_constants_of_primary_constructors.dart`
- `corpus/js/990_extension_type_body_constructor_named_new.dart`
- `corpus/js/991_extension_type_new_behind_a_prefix/lib.dart`
- `corpus/js/991_extension_type_new_behind_a_prefix/main.dart`
- `corpus/modern/1219_const_shorthand_of_a_primary_constructor.dart`
- `crates/analysis/verified.txt`
- `crates/elements/src/augmentation.rs`
- `crates/elements/src/model.rs`
- `crates/elements/src/outline.rs`
- `crates/emit_js/examples/debug_ctor.rs`
- `crates/emit_js/src/extension_type.rs`
- `crates/emit_js/tests/rejection/cfe_3_6_2.txt`
- `crates/emit_native/src/lower/calls.rs`
- `crates/emit_native/src/lower/expressions.rs`
- `crates/emit_native/src/lower/extension_types.rs`
- `crates/frontend/src/ast.rs`
- `crates/ng_generator/src/metadata.rs`
- `crates/ngx_generator/src/metadata.rs`
- `crates/ngx_generator/src/scanner/parser.rs`
- `crates/ngx_generator/tests/probe.rs`
- `crates/parity/tests/analyzer_rules.rs`
- `crates/types/src/const_eval/cycles.rs`
- `crates/types/src/const_eval/evaluation.rs`
- `crates/types/src/const_eval/potential.rs`
- `crates/types/src/const_eval/verifier.rs`
- `crates/types/src/inference/calls.rs`
- `crates/types/src/inference/expr.rs`
- `crates/types/src/inference/functions.rs`
- `crates/types/tests/bodies.rs`
- `crates/types/tests/subtyping_cases.rs`
- `docs/BUGS-DART-UPSTREAM.md`
- `docs/PENDENCIAS.md`
