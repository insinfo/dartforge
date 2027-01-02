# JS279 (#382): o que os objetos de um `enum` guardam (a inferência não os lê)

Base: árvore `70f5eb640052` (lote 5 v19 sobre o main `eb8cf7fec`, mais JS85, JS142 e JS230), e todos os diffs aplicam sem conflito. A série é refeita uma vez só, com `notes/rebase.sh`, sobre o lote 5 v21 mais JS85, JS263, JS142 e JS230, quando sair o sha final da JS142; esta linha muda então. Vem depois do `276_4_planted_defect` e antes do `276_5_on_by_default` (ver ponto 3). Código: `target/tmp-js-infer/saved/276_6_enums.diff`, no fim. Nada foi compilado: é texto. Nenhum diff em debate muda.

## 1. Causa

Na contagem de 23/12 (nove programas inteiros, com o SDK), 2.765 das 8.929 recusas têm o motivo "variable without a declaration". A recusa nasce em `has_declaration` (`crates/js_infer/src/program.rs`, lida em `prepare`), que só aceita variável de topo e campo; o *lowering* também não tem o que converter (`lower_field`, `crates/js_ir/src/lower/members.rs:61`).

**O que são.** Duas coisas, e só elas:

1. **As constantes de um `enum`** (quase todas). Nos nossos elementos, `a` em `enum E { a }` é uma variável estática sem expressão de inicialização: o valor é uma chamada do construtor que o fonte não escreve.
2. O campo de representação de um tipo de extensão. Nos programas públicos são quatro, de `dart:js_interop` (`JSAny._jsAny`, `JSNumber._jsNumber`, `JSString._jsString`, `JSBoolean._jsBoolean`). Esse campo não tem inicializador nem objeto: o valor é o próprio receptor. Continua recusado, e só corpos também recusados o leem (ver "O que fica").

Três exemplos reais, do ngx_next: `NotificationSource.listener` (`src/core/view/change_detection_scheduler.dart`), `ProfilerEvent.componentStart` (`src/core/debug/profiler.dart`) e `ReactiveNodeKind.signal` (`src/core/signals/primitives/graph.dart`).

**O que se perde.** Medido com o compilador de 23/12 em `fichas/enum/official.dart` e `p2.dart`:

| Pergunta | Hoje | dart2js |
|---|---|---|
| `E.a.index` | `int` | `JSUInt31` |
| `E.values` | qualquer array ou `List` | array imutável de `E`, com o tamanho |
| campo `final List<int>? x` de um `enum` | qualquer array ou `List`, ou `null` | a união do que cada constante passa |
| construtor do `enum`: parâmetros | qualquer valor | o que cada constante passa |

Mais quatro recusas saem do mesmo lugar: o construtor de `enum` ("enum constructor", `members.rs:331`) e os acessores `index`, `name` e `values`, que nos nossos elementos existem sem nó de sintaxe ("no body").

**E um fato errado.** `_Enum.toString()` chama `_enumToString()`, que é abstrato em `_Enum`; o emissor escreve um em cada `enum`. Sem conhecer nenhum alvo, a inferência de 23/12 responde "nenhum valor" para `_Enum.toString()` em `p2.dart`. "Nenhum valor" quer dizer que a chamada nunca termina. A conferência em execução acusa; com a inferência ligada por padrão seria um defeito.

## 2. Como o oficial faz

- O CFE escreve tudo no Kernel. Cada construtor de `enum` ganha dois parâmetros obrigatórios à frente, `#index` e `#name` (`pkg/front_end/lib/src/fragment/constructor/encoding.dart:1233-1265`, 3.14.5); `values` é um campo estático `const`, e `_enumToString` é um método de cada `enum` (`source_enum_builder.dart:235-300`).
- Cada constante vira um `InstanceConstant`. O inferrer do dart2js grava em cada campo o tipo da constante que o objeto tem e dá à expressão a classe exata (`pkg/compiler/lib/src/inferrer/builder.dart:2824-2837`).
- O que ele espera está em `pkg/compiler/test/inference/data/enum.dart`: `enumIndex` é `JSUInt31`; `enumValues` é um array imutável de `Enum3` com dois elementos.

## 3. Regra

"Uma constante de `enum` é a chamada do construtor dela com a posição, o nome e os argumentos do fonte. Construtor, `index`, `name`, `values` e `_enumToString` têm o corpo que o CFE lhes dá."

`lower_enum` (`members.rs:110`) dá esses corpos e é uma função à parte, chamada só por `emit_js_production/src/infer.rs`. `lower_function` e `build::covers` ficam iguais: a SSA não vê nenhuma forma nova, porque quem escreve a classe de um `enum` é o emissor.

Formas:

- `second(base + 2, note: 'n')` → `E(1, "second", K, note: K)`. Cada argumento é uma constante opaca: o que é literal tem o valor; o resto responde pelo tipo estático, e o que ele nomeia fica com "qualquer argumento" (`Elements::opaque`, como nas constantes de classe).
- `enum` sem construtor → a chamada do construtor de `_Enum` e um objeto da classe do `enum`.
- construtor: os dois parâmetros primeiro; `this(...)` os repassa; o resto chama `_Enum(index, name)`.
- `values` → `ConstValue::EnumValues { class }`, uma lista imutável cujo elemento é a união das constantes.

**Por que é certa.**

1. *Todo valor de um campo entra.* Um campo de `enum` só é escrito por construtor generativo (os campos são `final` e não `late`, regra da linguagem; o `_Enum` tem só `index` e `_name`). Um construtor generativo de `enum` só é chamado por uma constante ou por outro construtor do mesmo `enum` (`new E()` é erro de compilação). As constantes estão todas em `enum_constants`, e as chamadas entre construtores são lidas.
2. *A posição é a certa.* É a posição em `enum_constants`, não a da declaração, para valer com `augment`. É o número que o emissor escreve.
3. *Ninguém mais escreve os campos.* `is_emitted` deixou de responder "sim" para o construtor, `index` e `_name` de `_Enum`. Busca feita em todos os modelos de JavaScript das duas versões do SDK e no emissor: nenhum texto escreve `.index` ou `._name` num objeto Dart. Os outros nomes de `_Enum` continuam como antes.
4. *Membro refletido, interop, `noSuchMethod`.* Um objeto de `enum` entregue ao JavaScript é opaco ou uma caixa; nada lá escreve um campo Dart `final`.

**Onde não vale:** extensão sobre `enum` é membro de extensão (recusa própria). Um argumento com tear-off instanciado implicitamente é constante opaca: a resposta é o tipo da função, sem o alvo; quem a chama continua sendo "qualquer chamador", porque `opaque` marca o que ela nomeia.

**Ordem.** Este diff entra **antes** do `276_5_on_by_default`, por causa do fato errado do ponto 1. O `276_5` continua o último.

## 4. Lugares afetados

| Lugar | Muda? |
|---|---|
| `js_ir`: `kernel.rs` (`ConstValue::EnumValues`), `lower.rs`, `lower/members.rs` | sim; do dono a9a4, avisado |
| Quem casa `ConstValue` inteiro | `builder.rs` (braço novo). `build.rs`, `dump.rs`, `verify.rs`, `inline.rs` têm braço geral ou só constroem; a SSA nunca recebe a forma |
| `js_infer/src/program.rs` | constante de `enum` tem valor; `_enumToString` deixa de ser abstrato; construtor ganha dois parâmetros |
| `emit_js_production/src/infer.rs` | chama `lower_enum`; `is_emitted` |
| JS com a inferência desligada | idêntico, byte a byte |
| JS de `-O1` a `-O4` com ela, SSA ligada ou não | só onde um consumidor pergunta por um valor de `enum` (`E.values[i]`, `.length`, campo que é lista) |
| Dev, recarga a quente, AOT, JIT, `--optimize`, modos de memória | não: não leem `js_infer` |
| `effects.tsv`, `ownership.tsv`, manifesto do SDK, `sdk_patches.rs` | não |
| SDK 3.6.2 e 3.14.5 | `_Enum` tem os mesmos três membros nas duas; conferido nos dois fontes |
| `production_levels.tsv` | não: o caso 1127 sai igual em todos os níveis (com os números de JavaScript) |
| Navegadores antigos, Linux, Windows | sem diferença |
| Testes | `js_ir/tests/lower.rs` e `kernel/order.*` (um `enum` com construtores; `order.txt` gerado pelo CFE 3.14.5), `emit_js_production/tests/infer.rs` (`what_an_enum_is`) |

## 5. Previsão

- As recusas "variable without a declaration" nos programas públicos ficam nas quatro de `dart:js_interop`; "enum constructor" vai a zero; "no body" perde as dos acessores de `enum`.
- Os tipos da tabela do ponto 1 passam a ser os do dart2js, com uma diferença: um argumento que não é literal (`base + 2`) responde `int` e não o valor, porque a constante não é calculada aqui.
- Nenhuma previsão de ganho em tempo antes de medir.

## 6. Teste de mesa

`enum Planet { first(1, 2.5, label: 'a'), second(base + 2, 3, note: 'n'), third.twice(4); … }`, campo `note`:

1. `prepare`: `Planet.first` tem `has_declaration` e `INITIALIZED`; o construtor tem `required = 2` mais os do fonte.
2. `first` → `Planet(0, "first", 1, 2.5, label: 'a')`. `note` não é passado: a entrada recebe o valor por omissão, `null`.
3. `second` → `note: 'n'`: a entrada recebe o texto `"n"`.
4. `third.twice(4)` → `Planet.twice(2, "third", 4)`, que redireciona `this(#index, #name, mass * 2, 1.5, label: 'twice')`: `note` recebe `null` de novo.
5. O nó do campo é a união: `"n"` ou `null`. Se o passo 4 faltasse, o tipo continuaria certo aqui; por isso o caso 1127 tem um campo que **só** o construtor redirecionado escreve.
6. `E.values[i]`: o receptor é array imutável com elemento `Planet` exato: leitura direta.

`p1.dart` (um `enum` simples, sem construtor nem *mixin*): o relatório mostra `_Enum.` no mundo, então os campos `index` e `_name` recebem valores.

## 7. Como se acusa um tipo estreito demais

- `corpus/js/1127_what_an_enum_holds.dart`: cada forma de constante, construtor que redireciona, campo que é lista em uma constante só, `enum` genérico, `index` de uma classe que implementa a interface, e o `add` em `values` que tem de lançar. Com a conferência em execução ligada, um valor que falte é `VIOLATION`.
- `js_ir/tests/lower.rs` compara o corpo de cada membro com o Kernel do CFE 3.14.5.

## 8. Discussão

(a fazer)

## O que fica

"extension type member" e "extension member" somam 1.076 recusas; o campo de representação é parte delas. É outra lacuna, com outra regra (o receptor vira argumento), e proponho especificação própria depois destas duas.

**Achado ao rodar os casos:** o argumento de uma constante de `enum` é escrito sem o tipo do parâmetro, e uma função genérica chega crua ao campo. É a JS289 (#384), com ficha e diff próprios (`fichas/JS289.md`). O caso 1127 usa `limit(math.max)`, e por isso a JS289 entra **antes** deste diff.

O crate `js_infer` entra no main pelo diff `276_1_inference` (ficha da JS245) e não está na árvore publicada de hoje; `js_ir` e os emissores estão.

## APIs usadas (árvore da série)

- `lower_enum` `crates/js_ir/src/lower/members.rs:110` `pub fn lower_enum(input: Input<'_>, owner: Owner) -> Option<Lowered<Body>> {`
- `is_enum_to_string` `crates/js_ir/src/lower/members.rs:152` `pub fn is_enum_to_string(input: Input<'_>, f: FunctionElementId) -> bool {`
- `enum_base` `crates/js_ir/src/lower/members.rs:138` `fn enum_base(input: Input<'_>) -> Lowered<ClassId> {`
- `enum_value` `crates/js_ir/src/lower/members.rs:160` `fn enum_value(`
- `enum_getter` `crates/js_ir/src/lower/members.rs:252` `fn enum_getter(input: Input<'_>, f: FunctionElementId, class: ClassId) -> Lowered<Body> {`
- `enum_to_string` `crates/js_ir/src/lower/members.rs:270` `fn enum_to_string(`
- `constructor_of` `crates/js_ir/src/lower/members.rs:318` `fn constructor_of(`
- `own_field` `crates/js_ir/src/lower/members.rs:513` `fn own_field(&self, class: ClassId, name: SymbolId) -> Lowered<VariableId> {`
- `find_constructor` `crates/js_ir/src/lower/members.rs:521` `fn find_constructor(`
- `initializer_args` `crates/js_ir/src/lower/members.rs:619` `fn initializer_args(&mut self, source: &[(Option<SymbolId>, ExprId)]) -> ArgsId {`
- `lower_function` `crates/js_ir/src/lower.rs:75` `pub fn lower_function(input: Input<'_>, f: FunctionElementId) -> Lowered<Body> {`
- `Input` `crates/js_ir/src/lower.rs:61` `pub struct Input<'a> {`
- `coerce` `crates/js_ir/src/lower.rs:444` `fn coerce(&mut self, value: ExprId, to: TypeId) -> ExprId {`
- `implicit_this` `crates/js_ir/src/lower.rs:397` `fn implicit_this(&mut self, offset: u32) -> Lowered<ExprId> {`
- `read` `crates/js_ir/src/lower.rs:438` `fn read(&mut self, var: VarId, ty: TypeId, offset: u32) -> ExprId {`
- `type_of` `crates/js_ir/src/lower.rs:160` `fn type_of(&self, e: ast::ExprId) -> Lowered<TypeId> {`
- `is_dynamic` `crates/js_ir/src/lower.rs:170` `fn is_dynamic(&self, t: TypeId) -> bool {`
- `set_parameters` `crates/js_ir/src/lower.rs:577` `fn set_parameters(&mut self, positional: &[VarId], required: u32, named: &[VarId]) {`
- `constant` `crates/js_ir/src/lower.rs:374` `fn constant(&mut self, value: ConstValue, source: Option<ast::ExprId>, ty: TypeId) -> ExprId {`
- `synthetic` `crates/js_ir/src/lower.rs:425` `fn synthetic(&mut self, value: ExprId) -> VarId {`
- `arguments` `crates/js_ir/src/lower.rs:1198` `fn arguments(`
- `add_call_args` `crates/js_ir/src/kernel.rs:898` `pub fn add_call_args(`
- `wrap_lets` `crates/js_ir/src/kernel.rs:942` `pub fn wrap_lets(&mut self, lets: &[(VarId, ExprId)], body: ExprId) -> ExprId {`
- `add_var` `crates/js_ir/src/kernel.rs:878` `pub fn add_var(&mut self, v: Var) -> VarId {`
- `add_expr` `crates/js_ir/src/kernel.rs:838` `pub fn add_expr(&mut self, e: Expr, ty: TypeId, offset: u32) -> ExprId {`
- `add_stmt` `crates/js_ir/src/kernel.rs:874` `pub fn add_stmt(&mut self, s: Stmt) -> StmtId {`
- `add_list` `crates/js_ir/src/kernel.rs:986` `pub fn add_list<T: Pooled>(&mut self, items: &[T]) -> List<T> {`
- `ConstValue` `crates/js_ir/src/kernel.rs:743` `pub enum ConstValue {`
- `Initializer` `crates/js_ir/src/kernel.rs:697` `pub enum Initializer {`
- `static_call` `crates/js_infer/src/builder.rs:1448` `fn static_call(`
- `concrete` `crates/js_infer/src/builder.rs:163` `fn concrete(&mut self, v: Value) -> NodeId {`
- `phi` `crates/js_infer/src/engine.rs:463` `pub fn phi(&mut self, branch: u32, input: NodeId, is_try: bool) -> NodeId {`
- `add_phi_input` `crates/js_infer/src/engine.rs:471` `pub fn add_phi_input(&mut self, phi: NodeId, input: NodeId) {`
- `simplify_phi` `crates/js_infer/src/engine.rs:476` `pub fn simplify_phi(&self, phi: NodeId) -> NodeId {`
- `allocate_list` `crates/js_infer/src/engine.rs:491` `pub fn allocate_list(`
- `enum_constants` `crates/elements/src/model.rs:651` `pub enum_constants: Vec<VariableId>,`
- `abstract_` `crates/elements/src/model.rs:721` `pub abstract_: bool,`
- `declared` `crates/elements/src/model.rs:528` `pub declared: Namespace,`
- `core` `crates/elements/src/model.rs:98` `pub core: Option<LibraryId>,`
- `parameter_types` `crates/types/src/resolved.rs:237` `pub parameter_types: std::collections::HashMap<ast::ExprId, TypeId>,`
- `lookup` `crates/intern/src/lib.rs:86` `pub fn lookup(&self, text: &str) -> Option<SymbolId> {`
- `resolve` `crates/intern/src/lib.rs:146` `pub fn resolve(&self, id: SymbolId) -> &str {`
- `is_emitted` `crates/emit_js_production/src/infer.rs:75` `fn is_emitted(&self, library: LibraryId, class: Option<ClassId>, name: &str) -> bool {`
- `VariableRef::EnumConstant` `crates/elements/src/model.rs:757` `{ unit, decl, index }`

## Arquivos

- `corpus/js/1127_what_an_enum_holds.dart`
- `crates/emit_js_production/src/infer.rs`
- `crates/emit_js_production/tests/infer.rs`
- `crates/js_infer/src/builder.rs`
- `crates/js_infer/src/program.rs`
- `crates/js_ir/src/kernel.rs`
- `crates/js_ir/src/lower.rs`
- `crates/js_ir/src/lower/lookup.rs`
- `crates/js_ir/src/lower/members.rs`
- `crates/js_ir/tests/kernel/order.dart`
- `crates/js_ir/tests/kernel/order.txt`
- `crates/js_ir/tests/lower.rs`

## Anexo

```diff
### 276_6_enums
diff --git a/crates/emit_js_production/src/infer.rs b/crates/emit_js_production/src/infer.rs
--- a/crates/emit_js_production/src/infer.rs
+++ b/crates/emit_js_production/src/infer.rs
@@ -16,7 +16,7 @@ use dartforge_js_ir::dump;
 use dartforge_js_ir::effects::SideEffects;
 use dartforge_js_ir::global::GlobalInference;
 use dartforge_js_ir::kernel::{Member, Owner};
-use dartforge_js_ir::lower::{Facts, Input, lower_field, lower_function};
+use dartforge_js_ir::lower::{Facts, Input, lower_enum, lower_field, lower_function};
 use dartforge_js_ir::value::{Classes, RuntimeClasses};
 use dartforge_world::{ClassLevel, Constants, Roots, World};
 use rustc_hash::{FxHashMap, FxHashSet};
@@ -83,6 +83,11 @@ impl WorldReach<'_> {
             return uri == "dart:core" && name.starts_with('_');
         };
         let class_name = self.a.interner.resolve(program.class(class).name);
+        // The constructors that run are in the bodies (`lower_enum`), and no text
+        // writes the fields, whose names it may have for others (`match.index`).
+        if (uri, class_name) == ("dart:core", "_Enum") && matches!(name, "" | "index" | "_name") {
+            return false;
+        }
         EMITTED.contains(&(uri, class_name))
             // The text of the program is in the bodies.
             || uri.starts_with("dart:") && self.names.contains(name)
@@ -213,9 +218,11 @@ pub(crate) fn infer(
         bodies: a.bodies,
         facts: &facts,
     };
-    let lower = |o: Owner| match o {
-        Owner::Function(f) => lower_function(input, f),
-        Owner::Field(v) => lower_field(input, v),
+    let lower = |o: Owner| {
+        lower_enum(input, o).unwrap_or_else(|| match o {
+            Owner::Function(f) => lower_function(input, f),
+            Owner::Field(v) => lower_field(input, v),
+        })
     };
     // The last emission left blocks of other sizes than the graph's.
     crate::timing::give_back();
diff --git a/crates/js_infer/src/builder.rs b/crates/js_infer/src/builder.rs
--- a/crates/js_infer/src/builder.rs
+++ b/crates/js_infer/src/builder.rs
@@ -1732,6 +1732,25 @@ impl<'e, 'w, 'b> Builder<'e, 'w, 'b> {
             ConstValue::String(s) => self.engine.domain.text(s.clone()),
             ConstValue::Type => Value::of(kind::TYPE),
             ConstValue::Symbol => self.static_value(e),
+            ConstValue::EnumValues { class } => {
+                let values = &self.elements.input.program.class(*class).enum_constants;
+                let mut phi = None;
+                for &v in values {
+                    let get = SelectorKind::Getter;
+                    let n = self.static_call(Member::Field(v), get, None, 0, NO_SITE);
+                    match phi {
+                        None => phi = Some(self.engine.phi(0, n, false)),
+                        Some(p) => self.engine.add_phi_input(p, n),
+                    }
+                }
+                let element = match phi {
+                    Some(p) => self.engine.simplify_phi(p),
+                    None => self.concrete(Value::EMPTY),
+                };
+                let length = Some(values.len() as u32);
+                let list = Value::of(kind::UNMODIFIABLE_ARRAY);
+                return self.engine.allocate_list(list, element, length, e.0);
+            }
             ConstValue::TearOff { target } => {
                 let target = Member::Function(*target);
                 return self.static_call(target, SelectorKind::Getter, None, 0, e.0);
diff --git a/crates/js_infer/src/program.rs b/crates/js_infer/src/program.rs
--- a/crates/js_infer/src/program.rs
+++ b/crates/js_infer/src/program.rs
@@ -29,7 +29,7 @@ use dartforge_js_ir::global::RecordShape;
 use dartforge_js_ir::kernel::{
     self, Body, ExprId, FuncId, Owner, SourceAccess, Stmt, SwitchId, VarFlags, VarId,
 };
-use dartforge_js_ir::lower::{Input, Refusal};
+use dartforge_js_ir::lower::{Input, Refusal, is_enum_name, is_enum_to_string};
 use dartforge_js_ir::numbers;
 use dartforge_js_ir::value::{Classes, ConeKind, RuntimeClasses, Value, kind};
 use dartforge_types::constant::{integer_literal, real_literal};
@@ -618,7 +618,7 @@ pub fn initializer_of(input: &Input, v: VariableId) -> Option<(UnitId, ast::Expr
 fn has_declaration(input: &Input, v: VariableId) -> bool {
     matches!(
         input.program.variable(v).node,
-        VariableRef::TopLevel { .. } | VariableRef::Field { .. }
+        VariableRef::TopLevel { .. } | VariableRef::Field { .. } | VariableRef::EnumConstant { .. }
     )
 }
 
@@ -787,7 +787,12 @@ impl<'a> Preparation<'a> {
                 )
             });
         let initializer = initializer.filter(|_| !is_null);
-        flags.set(MemberFlags::INITIALIZED, initializer.is_some());
+        // The lowering writes what a value of an enum is.
+        let is_enum_value = matches!(element.node, VariableRef::EnumConstant { .. });
+        flags.set(
+            MemberFlags::INITIALIZED,
+            initializer.is_some() || is_enum_value,
+        );
         flags.set(MemberFlags::LATE, element.late);
         let lazy = initializer.is_some_and(|(unit, e)| {
             !element.const_ && (is_static || element.late) && !is_eager(&self.input, unit, e)
@@ -844,7 +849,11 @@ impl<'a> Preparation<'a> {
                 || is_extension_type);
         let mut flags = MemberFlags::EMPTY;
         flags.set(MemberFlags::STATIC, is_static);
-        flags.set(MemberFlags::ABSTRACT, element.abstract_ && !body.external);
+        let is_abstract = element.abstract_ && !body.external;
+        flags.set(
+            MemberFlags::ABSTRACT,
+            is_abstract && !is_enum_to_string(self.input, f),
+        );
         let (is_native, modifier) = match body.node {
             FunctionRef::Function { unit, function } => {
                 let a = program.unit(unit).ast.function(function);
@@ -928,6 +937,15 @@ impl<'a> Preparation<'a> {
                 positional.push((None, ty, ParameterFlags::EMPTY));
             }
         }
+        // The index and the name of an enum, which the lowering adds
+        // (`lower_enum`).
+        let is_of_enum = |c: ClassId| program.class(c).kind == ClassKind::Enum;
+        if kind == MemberKind::Constructor && element.class.is_some_and(is_of_enum) {
+            let core = self.input.core;
+            required = 2;
+            positional.push((None, core.int, ParameterFlags::EMPTY));
+            positional.push((None, core.string, ParameterFlags::EMPTY));
+        }
         // A redirecting factory gives its arguments to another constructor as they are.
         let redirects = match body.node {
             FunctionRef::Constructor { unit, member } => matches!(
@@ -1298,7 +1316,7 @@ pub fn prepare<'a>(
             continue;
         }
         // A patch is the member it replaces.
-        if f.public_declaration.is_some() {
+        if f.public_declaration.is_some() || is_enum_name(input, id) {
             continue;
         }
         let is_live = reach.function(id) || f.patched_by.is_some_and(|p| reach.function(p));
@@ -1318,8 +1336,7 @@ pub fn prepare<'a>(
         let m = MemberId(i as u32);
         let member = p.members[i];
         let owner = p.owners[i].expect("the members of the program have one");
-        // A constant of an `enum` and the field of an extension type have a value
-        // that no initializer writes.
+        // The field of an extension type is the value that has the type.
         let has_body = match owner {
             Owner::Field(v) if !has_declaration(&input, v) => {
                 sources.push(None);
diff --git a/crates/js_ir/src/kernel.rs b/crates/js_ir/src/kernel.rs
--- a/crates/js_ir/src/kernel.rs
+++ b/crates/js_ir/src/kernel.rs
@@ -770,6 +770,10 @@ pub enum ConstValue {
     Instance {
         class: ClassId,
     },
+    /// The list of the objects that the constants of the enum hold.
+    EnumValues {
+        class: ClassId,
+    },
     /// Static function, constructor or instantiation.
     TearOff {
         target: FunctionElementId,
diff --git a/crates/js_ir/src/lower.rs b/crates/js_ir/src/lower.rs
--- a/crates/js_ir/src/lower.rs
+++ b/crates/js_ir/src/lower.rs
@@ -33,7 +33,7 @@ mod place;
 mod statements;
 
 use lookup::ElementType;
-pub use members::lower_field;
+pub use members::{is_enum_name, is_enum_to_string, lower_enum, lower_field};
 use place::{Operand, Operator, Use, operator_text};
 
 /// Why a member keeps the direct emitter: a construct or a missing fact. The
@@ -144,6 +144,9 @@ struct Lower<'a> {
     catches: u32,
     return_type: TypeId,
     uses_this: bool,
+    /// The index and the name that a generative constructor of an enum gets
+    /// before its own parameters.
+    enum_parameters: Option<[VarId; 2]>,
 }
 
 impl<'a> Lower<'a> {
diff --git a/crates/js_ir/src/lower/lookup.rs b/crates/js_ir/src/lower/lookup.rs
--- a/crates/js_ir/src/lower/lookup.rs
+++ b/crates/js_ir/src/lower/lookup.rs
@@ -51,6 +51,7 @@ impl<'a> Lower<'a> {
             let c = program.class(queue[next]);
             if let Some(&f) = c.instance_members.get(&key)
                 && (!private || c.library == library)
+                && !members::is_enum_name(self.input, f)
             {
                 return Ok(self.function_member(f));
             }
diff --git a/crates/js_ir/src/lower/members.rs b/crates/js_ir/src/lower/members.rs
--- a/crates/js_ir/src/lower/members.rs
+++ b/crates/js_ir/src/lower/members.rs
@@ -44,6 +44,7 @@ impl<'a> Lower<'a> {
             catches: 0,
             return_type,
             uses_this: false,
+            enum_parameters: None,
         })
     }
 
@@ -99,6 +100,210 @@ pub fn lower_field(input: Input<'_>, v: VariableId) -> Lowered<Body> {
     Ok(l.body)
 }
 
+/// The members of an enum that the source does not have in full, as the front end
+/// of Dart writes them (`source_enum_builder.dart`): the values, which are calls of
+/// a constructor; the constructors, which get the index and the name first; and
+/// `index`, `values` and `_enumToString`. `None`: it is no such member.
+///
+/// Apart from [`lower_function`] because only the inference reads them: the emitter
+/// writes the class of an enum itself.
+pub fn lower_enum(input: Input<'_>, owner: Owner) -> Option<Lowered<Body>> {
+    let program = input.program;
+    let is_enum = |c: &ClassId| program.class(*c).kind == ClassKind::Enum;
+    match owner {
+        Owner::Field(v) => match program.variable(v).node {
+            VariableRef::EnumConstant { unit, decl, index } => {
+                Some(enum_value(input, v, unit, decl, index))
+            }
+            _ => None,
+        },
+        Owner::Function(f) => {
+            let element = program.function(f);
+            let class = element.class?;
+            match element.node {
+                FunctionRef::Constructor { unit, member } if is_enum(&class) => {
+                    Some(constructor_of(input, f, unit, member, true))
+                }
+                FunctionRef::None if is_enum(&class) && element.variable.is_none() => {
+                    Some(enum_getter(input, f, class))
+                }
+                FunctionRef::Function { unit, .. } if is_enum_to_string(input, f) => {
+                    Some(enum_to_string(input, f, class, unit))
+                }
+                _ => None,
+            }
+        }
+    }
+}
+
+/// `_Enum`, the superclass of every enum.
+fn enum_base(input: Input<'_>) -> Lowered<ClassId> {
+    let program = input.program;
+    let name = input.interner.lookup("_Enum");
+    let declared = name.zip(program.core).and_then(|(name, core)| {
+        let bindings = &program.library(core).declared;
+        bindings.get(&name)?.getter
+    });
+    match declared {
+        Some(Element::Class(c)) => Ok(c),
+        _ => refuse("the SDK lacks a name of the language"),
+    }
+}
+
+/// `_Enum._enumToString`, which is abstract: the emitter writes one in each enum.
+pub fn is_enum_to_string(input: Input<'_>, f: FunctionElementId) -> bool {
+    let element = input.program.function(f);
+    element.abstract_
+        && input.interner.resolve(element.name) == "_enumToString"
+        && enum_base(input).is_ok_and(|c| element.class == Some(c))
+}
+
+/// The `name` that the elements give to each enum and that no object has: what reads
+/// it is the extension `EnumName`, and a class or a mixin of the program may have
+/// another one.
+pub fn is_enum_name(input: Input<'_>, f: FunctionElementId) -> bool {
+    let element = input.program.function(f);
+    let of_enum = |c: ClassId| input.program.class(c).kind == ClassKind::Enum;
+    matches!(element.node, FunctionRef::None)
+        && element.variable.is_none()
+        && element.class.is_some_and(of_enum)
+        && input.interner.resolve(element.name) == "name"
+}
+
+/// `a` of `enum E { a(…) }`: `E(0, "a", …)`. Each argument is a constant.
+fn enum_value(
+    input: Input<'_>,
+    v: VariableId,
+    unit: UnitId,
+    decl: ast::DeclId,
+    index: usize,
+) -> Lowered<Body> {
+    let element = input.program.variable(v);
+    let class = element
+        .class
+        .ok_or(Refusal("enum constant without a class"))?;
+    let ast::DeclKind::Enum(e) = &input.program.unit(unit).ast.decl(decl).kind else {
+        return refuse("enum constant without a declaration");
+    };
+    let constant = e
+        .constants
+        .get(index)
+        .ok_or(Refusal("enum constant without a declaration"))?;
+    // Not the position in the declaration: an augmentation adds to the others.
+    let values = &input.program.class(class).enum_constants;
+    let index = values
+        .iter()
+        .position(|&x| x == v)
+        .ok_or(Refusal("enum constant without a class"))?;
+    let data = &input.outline.variables[v.0 as usize];
+    let ty = data
+        .declared_type
+        .or(data.inferred)
+        .ok_or(Refusal("variable without a type"))?;
+    let mut l = Lower::new(input, Owner::Field(v), unit, None, ty)?;
+    let core = input.core;
+    let name = input.interner.resolve(element.name);
+    let mut source = vec![
+        (
+            None,
+            l.constant(ConstValue::Int(index as i64), None, core.int),
+        ),
+        (
+            None,
+            l.constant(ConstValue::String(name.into()), None, core.string),
+        ),
+    ];
+    let written: &[ast::Argument] = constant.arguments.as_ref().map_or(&[], |a| &a.args);
+    for a in written {
+        let of = l.type_of(a.value)?;
+        let value = l.constant(ConstValue::Opaque, Some(a.value), of);
+        let value = match l.types.parameter_types.get(&a.value) {
+            Some(&to) => l.coerce(value, to),
+            None if l.is_dynamic(of) => return refuse("argument without parameter type"),
+            None => value,
+        };
+        source.push((a.name.map(|n| n.sym), value));
+    }
+    let offset = constant.span.start as u32;
+    let generative = l.find_constructor(class, constant.constructor);
+    let generative = generative.filter(|&f| !input.program.function(f).factory);
+    let value = match generative {
+        Some(target) => {
+            let types: &[TypeId] = match l.get(ty) {
+                Type::Interface { class: c, args, .. } if *c == class => args,
+                _ => return refuse("enum constant without a type"),
+            };
+            let c = l.body.add_call_args(l.function, None, types, &source);
+            let call = Expr::ConstructorInvocation {
+                target,
+                args: c.args,
+            };
+            let call = l.body.add_expr(call, ty, offset);
+            l.body.wrap_lets(&c.lets, call)
+        }
+        // Without a constructor in the source the one that the front end adds only
+        // calls that of the superclass.
+        None if constant.constructor.is_none() && written.is_empty() => {
+            let (_, target) = l.enum_super()?;
+            let c = l.body.add_call_args(l.function, None, &[], &source);
+            let call = Expr::ConstructorInvocation {
+                target,
+                args: c.args,
+            };
+            let value = l.body.add_expr(call, core.object, offset);
+            let var = l.synthetic(value);
+            let body = l.constant(ConstValue::Instance { class }, None, ty);
+            l.body.add_expr(Expr::Let { var, value, body }, ty, offset)
+        }
+        None => return refuse("constructor not recorded"),
+    };
+    l.body.value = Some(value);
+    Ok(l.body)
+}
+
+/// `index` reads what the constructor of `_Enum` wrote; `values` is a constant list.
+fn enum_getter(input: Input<'_>, f: FunctionElementId, class: ClassId) -> Lowered<Body> {
+    let element = input.program.function(f);
+    let unit = input.program.class(class).decl;
+    let unit = unit.ok_or(Refusal("enum without a declaration"))?.unit;
+    let ty = input.outline.functions[f.0 as usize].return_type;
+    let this_class = (!element.static_).then_some(class);
+    let mut l = Lower::new(input, Owner::Function(f), unit, this_class, ty)?;
+    let value = match (input.interner.resolve(element.name), element.static_) {
+        ("values", true) => l.constant(ConstValue::EnumValues { class }, None, ty),
+        ("index", false) => l.enum_field("index", ty)?,
+        _ => return refuse("no body"),
+    };
+    let s = l.body.add_stmt(Stmt::Return(Some(value)));
+    Ok(l.finish(s))
+}
+
+/// `"E." + this._name`, in the superclass: the text before the name is of each enum.
+fn enum_to_string(
+    input: Input<'_>,
+    f: FunctionElementId,
+    class: ClassId,
+    unit: UnitId,
+) -> Lowered<Body> {
+    let ty = input.core.string;
+    let mut l = Lower::new(input, Owner::Function(f), unit, Some(class), ty)?;
+    let name = input.interner.lookup("_name");
+    let name = name.ok_or(Refusal("the SDK lacks a name of the language"))?;
+    let target = Member::Field(l.own_field(class, name)?);
+    let receiver = l.implicit_this(0)?;
+    let get = Expr::InstanceGet {
+        receiver,
+        target,
+        kind: Access::Instance,
+    };
+    let before = l.constant(ConstValue::Opaque, None, ty);
+    let name = l.body.add_expr(get, ty, 0);
+    let parts = l.body.add_list(&[before, name]);
+    let value = l.body.add_expr(Expr::StringConcatenation(parts), ty, 0);
+    let s = l.body.add_stmt(Stmt::Return(Some(value)));
+    Ok(l.finish(s))
+}
+
 /// The constructor that the elements give to a class without one.
 pub(super) fn synthetic_constructor(input: Input<'_>, f: FunctionElementId) -> Lowered<Body> {
     let class = input.program.function(f).class;
@@ -118,6 +323,16 @@ pub(super) fn constructor(
     f: FunctionElementId,
     unit: UnitId,
     member: ast::MemberId,
+) -> Lowered<Body> {
+    constructor_of(input, f, unit, member, false)
+}
+
+fn constructor_of(
+    input: Input<'_>,
+    f: FunctionElementId,
+    unit: UnitId,
+    member: ast::MemberId,
+    of_enum: bool,
 ) -> Lowered<Body> {
     let element = input.program.function(f);
     let class = element
@@ -125,7 +340,7 @@ pub(super) fn constructor(
         .ok_or(Refusal("constructor without a class"))?;
     match input.program.class(class).kind {
         ClassKind::ExtensionType => return refuse("extension type member"),
-        ClassKind::Enum => return refuse("enum constructor"),
+        ClassKind::Enum if !of_enum => return refuse("enum constructor"),
         _ => {}
     }
     let ast::MemberKind::Constructor(k) = &input.program.unit(unit).ast.member(member).kind else {
@@ -153,6 +368,9 @@ pub(super) fn constructor(
         return Ok(l.finish(body));
     }
     l.uses_this = true;
+    if of_enum {
+        l.add_enum_parameters();
+    }
     l.initializers(class, k)?;
     // The body sees the fields that `this.x` and `super.x` name, not them.
     let hidden: Vec<SymbolId> = k
@@ -182,10 +400,63 @@ fn source_is_async(program: &Program, unit: UnitId, k: &ast::Constructor) -> boo
 }
 
 impl<'a> Lower<'a> {
+    /// `#index` and `#name`, before the parameters of the source
+    /// (`EnumConstructorEncodingStrategy.createFormals`).
+    fn add_enum_parameters(&mut self) {
+        let core = self.input.core;
+        let [index, name] = [core.int, core.string].map(|ty| {
+            self.body.add_var(Var {
+                name: None,
+                ty,
+                kind: VarKind::Positional,
+                flags: VarFlags::FINAL,
+                function: self.function,
+                default: None,
+                offset: 0,
+            })
+        });
+        let function = self.body.functions[0];
+        let mut positional = vec![index, name];
+        positional.extend(self.body.list(function.positional));
+        let named = self.body.list(function.named).to_vec();
+        self.set_parameters(&positional, function.required + 2, &named);
+        self.enum_parameters = Some([index, name]);
+    }
+
+    /// What [`Self::add_enum_parameters`] added, for the next constructor.
+    fn enum_arguments(&mut self) -> Vec<(Option<SymbolId>, ExprId)> {
+        let vars = self.enum_parameters.into_iter().flatten();
+        vars.map(|v| {
+            let ty = self.body.var(v).ty;
+            (None, self.read(v, ty, 0))
+        })
+        .collect()
+    }
+
+    /// The superclass of an enum, and its constructor: the elements give none to the
+    /// enum, whose source may not call one.
+    fn enum_super(&self) -> Lowered<(ClassId, FunctionElementId)> {
+        let base = enum_base(self.input)?;
+        let target = self.find_constructor(base, None);
+        Ok((base, target.ok_or(Refusal("constructor not recorded"))?))
+    }
+
+    /// The field `name` of `_Enum`, on `this`: by name it would be the getter that
+    /// the elements give to each enum.
+    fn enum_field(&mut self, name: &str, ty: TypeId) -> Lowered<ExprId> {
+        let base = enum_base(self.input)?;
+        let name = self.input.interner.lookup(name);
+        let name = name.ok_or(Refusal("the SDK lacks a name of the language"))?;
+        let target = Member::Field(self.own_field(base, name)?);
+        self.uses_this = true;
+        Ok(self.body.add_expr(Expr::SuperGet { target }, ty, 0))
+    }
+
     fn initializers(&mut self, class: ClassId, k: &'a ast::Constructor) -> Lowered<()> {
         let positional = self.body.functions[0].positional;
         let named = self.body.functions[0].named;
-        let mut vars: Vec<VarId> = self.body.list(positional).to_vec();
+        let added = self.enum_parameters.map_or(0, |p| p.len());
+        let mut vars: Vec<VarId> = self.body.list(positional)[added..].to_vec();
         vars.extend(self.body.list(named));
         // The positional parameters come first in the source too.
         let parameters: Vec<(&ast::Parameter, VarId)> = k.parameters.iter().zip(vars).collect();
@@ -237,7 +508,8 @@ impl<'a> Lower<'a> {
                     let target = self
                         .find_constructor(class, *constructor)
                         .ok_or(Refusal("constructor not recorded"))?;
-                    let source = self.arguments(arguments, true)?;
+                    let mut source = self.enum_arguments();
+                    source.extend(self.arguments(arguments, true)?);
                     let args = self.initializer_args(&source);
                     let i = Initializer::Redirecting { target, args };
                     self.body.initializers.push(i);
@@ -280,6 +552,17 @@ impl<'a> Lower<'a> {
         args: Option<&'a ast::Arguments>,
         supers: &[(&ast::Parameter, VarId)],
     ) -> Lowered<()> {
+        if self.enum_parameters.is_some() {
+            let (class, target) = self.enum_super()?;
+            let source = self.enum_arguments();
+            let args = self.initializer_args(&source);
+            self.body.initializers.push(Initializer::Super {
+                class,
+                target: Some(target),
+                args,
+            });
+            return Ok(());
+        }
         // `Object` has no superclass.
         let Some(class) = self.input.program.class(class).supertype_class else {
             return Ok(());
```
