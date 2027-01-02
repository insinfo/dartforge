# JS280 (#383): corpos `async`, `async*` e `sync*` lidos pela inferência

Base: árvore `70f5eb640052` (lote 5 v19 sobre o main `eb8cf7fec`, mais JS85, JS142 e JS230), e todos os diffs aplicam sem conflito. A série é refeita uma vez só, com `notes/rebase.sh`, sobre o lote 5 v21 mais JS85, JS263, JS142 e JS230, quando sair o sha final da JS142; esta linha muda então. Vem depois do `276_6_enums` e antes do `276_5_on_by_default`, que é sempre o último. Código: `target/tmp-js-infer/saved/276_7_async.diff`, no fim. Nada foi compilado: é texto. Nenhum diff em debate muda.

## 1. Causa

Na contagem de 23/12 (nove programas inteiros, com o SDK), 1.704 das 8.929 recusas têm o motivo "async or generator". Nascem em três lugares do *lowering*: `lower_function` (`crates/js_ir/src/lower.rs:93` da base), `closure` e `StmtKind::Yield` (`lower/statements.rs`), e mais `await` e `await for` nas expressões, comandos e coleções.

Um corpo recusado é lido por `mentions.rs`: tudo o que ele nomeia recebe "qualquer valor". Então um campo que só um método `async` escreve perde o tipo no programa inteiro, e também os parâmetros de tudo o que esse método chama. Num programa com rede ou com carga de dados isso atinge justamente o estado principal.

A forma `Expr::Await`, `Stmt::Yield` e `Stmt::ForIn { is_async }` já existe no `kernel.rs`, e o construtor do grafo já tem braço para as três. Faltava produzi-las.

## 2. Como o oficial faz

O inferrer do dart2js lê o Kernel **antes** de a função virar máquina de estados. Para ele o corpo é código comum.

| Forma | O que faz | Onde (3.14.5, `pkg/compiler/lib/src/inferrer/`) |
|---|---|---|
| chamada de função que para | `_Future`, `_ControllerStream` ou `_SyncStarIterable` exato, mais o que `return e` deu | `builder.dart:452-480`, `:848`; `typemasks/masks.dart:205-224` |
| `await e` | qualquer valor do tipo estático; `e` escapa | `builder.dart:2699-2708` |
| `yield e`, `yield* e` | `e` escapa; o comando não dá valor | `node_tracer.dart:200-210` |
| `await for` | construtor de `StreamIterator`, `moveNext()`, `current`, `cancel()` | `builder.dart:1387-1450` |
| variável escrita por closure e por corpo que para | caixa: um nó por variável, com todas as escritas | o mesmo das closures |
| variável só do corpo | fluxo comum, **sem nada especial na suspensão** | `locals_handler.dart` |

O que espera está em `pkg/compiler/test/inference/data/`: `async_marker.dart`, `await.dart`, `yield.dart`.

## 3. Regra

"O corpo de uma função `async`, `async*` ou `sync*` é lido como o de uma função comum. Chamá-la dá o objeto que o *runtime* faz. O que passa por `await`, `yield` e `return` sai do que se acompanha."

O *lowering* ganha `Input::asynchronous`. Com `true` (a inferência) converte essas funções; com `false` (a SSA) recusa como hoje, com o mesmo motivo. O emissor direto continua a escrever a máquina de estados, e a recebe do fonte: a saída com a inferência desligada é idêntica.

**O que é representado**

- `set_modifier`: a função guarda o modificador, o tipo `T` que emite (`Future<T>`, `FutureOr<T>`, `Stream<T>`, `Iterable<T>`; `dynamic` se o retorno é escrito de outro modo) e o que `return` recebe, `FutureOr<T>`.
- `await e`: `Expr::Await`, com o tipo estático da expressão inteira.
- `yield e`: convertido para `T`. `yield* e`: para o tipo de retorno.
- `await for`: o mesmo `Stmt::ForIn`, com `is_async`, e `Stream` no lugar de `Iterable`. Vale em comando, com rótulo e dentro de literal de coleção.
- `try/finally`, `break`, `continue`, `rethrow`, `switch`: os comandos de sempre.

**Por que é certa**

*A. A escrita feita entre a suspensão e a retomada entra no tipo.* Uma variável que o corpo lê depois do `await` só pode ter sido escrita por:

1. o próprio corpo: o fluxo comum já a tem, porque nenhum outro código alcança uma variável não capturada, e o corpo de **uma** chamada nunca corre em dois pontos ao mesmo tempo;
2. uma closure (outra função a captura e alguém escreve nela): então é membro de caixa. Toda leitura vem do nó único da variável, que recebe todas as escritas do programa (`record_field`), em qualquer ordem. `read_local` (`builder.rs:199`) lê sempre esse nó e nunca o estado do fluxo, e um teste (`x is int`, `x != null`) não estreita uma variável de caixa: `tested()` recusa. Portanto nada aprendido antes do `await` sobrevive a ele;
3. outro código que escreve num campo, estático ou de objeto: os nós são globais e não dependem de ordem. Testar um campo nunca estreita.

Ou seja, não há fato sobre uma variável escrita de fora que dependa da posição no corpo. O caso 1128 tem uma escrita de cada tipo no meio da espera.

*B. O valor de `await e` é qualquer valor do tipo estático.* O front end anota os `await` em que o objeto pode ser um `Future` de outro tipo (`UnitBodyTypes::awaits`), e o emissor escreve neles `async.awaitWithTypeCheck`, como o `runtimeCheckType` do oficial. Em `-O3`/`-O4` o valor pode violar o tipo, como em qualquer conversão tirada, e ali a inferência já responde pelo tipo declarado só onde o dart2js confia.

*C. O que sai escapa.* `await e`, `yield e`, `yield* e` e `return e` chamam `register_await`/`register_yield`: uma lista ou uma closure que passa por ali pode ser mudada ou chamada por quem a recebe. `dart:async` é do *runtime* (`is_runtime`), e por isso os parâmetros dos seus membros são "qualquer valor" sem mais: `StreamIterator`, completador, `_current`, `_datum`, `_yieldStar`.

*D. Iterador de `sync*`.* Cada iterador tem a sua cópia dos parâmetros escritos (JS118). A cópia começa com o valor do parâmetro e só o corpo a escreve: o tipo é o mesmo.

*E. Recomeço após exceção.* `await e` pode lançar. `catch` e `finally` partem da união dos estados de dentro do `try`, a regra de qualquer chamada que lança.

**Duas diferenças do original, de propósito**

1. `return e` num corpo que para **não** entra no que a chamada dá. No oficial entra (`builder.dart:848`), e a chamada de `Future<int> f() async => 1` responde a união de inteiro e `_Future`. É uma resposta mais larga que a verdade. A chamada dá só o objeto do *runtime*; aqui o valor escapa, e a resposta é `_Future` exato.
2. Uma função `async` ou `async*` tem todos os efeitos colaterais. Ao começar, a função pede à zona atual o `registerBinaryCallback`, e uma zona do programa roda qualquer código ali. O oficial deixa de fora. Hoje só quem lê `SideEffects` é a SSA futura; a diferença fica do lado seguro.

**Onde não vale.** Continuam recusados, cada um com o motivo próprio: laço com padrão (`await for (var (a, b) in s)`), laço que escreve num membro, elemento convertido para função, e `await` fora de função que para (erro do programa). Se a tabela de tipos não tem o `FutureOr<T>` de uma closure sem retorno escrito, o *lowering* não representa a conversão do `return`; o valor escapa de qualquer modo, e nada é afirmado a partir dele. `Stream<dynamic>` sempre existe: `Stream.eventTransformed` o nomeia nas duas versões.

## 4. Lugares afetados

| Lugar | Muda? |
|---|---|
| `js_ir`: `lower.rs`, `lower/statements.rs`, `lower/collections.rs`, `lower/lookup.rs`, `dump.rs` | sim; do dono a9a4, avisado |
| Quem constrói `Input` | os três: `emit_js/src/ssa.rs` (`false`), `emit_js_production/src/infer.rs` (`true`), `js_ir/tests/lower.rs` (`true`) |
| `iterable()`, `for_in()`, `element_type()` | assinatura nova; todos os que chamam estão no diff |
| `build::covers` e a SSA | não: nunca recebem função que para |
| `js_infer/src/builder.rs`, `program.rs` | `return` em corpo que para; objeto exato da chamada; efeitos |
| JS com a inferência desligada | idêntico, byte a byte |
| JS de `-O1` a `-O4` com ela, SSA ligada ou não | só onde um consumidor pergunta por um valor que antes era "qualquer" |
| Dev, recarga a quente, AOT, JIT, `--optimize`, modos de memória | não: não leem `js_infer` |
| `effects.tsv`, `ownership.tsv`, `runtime-indirect-calls.tsv`, manifesto do SDK, `sdk_patches.rs` | não |
| SDK 3.6.2 e 3.14.5 | `_Future`, `_ControllerStream` e `_SyncStarIterable` estão em `dart:async` nas duas; sem uma delas a resposta volta a "qualquer instância" |
| `production_levels.tsv` | uma linha, nível 3, para o caso 1128 |
| Navegadores antigos, Linux, Windows | sem diferença: a máquina de estados não muda |
| Testes | `kernel/order.dart`, `order.txt`, `dump.dart`; `emit_js_production/tests/infer.rs`; defeito plantado 43 em `scripts/mutate-js-ssa.py` |

## 5. Previsão

- O motivo "async or generator" desaparece das recusas da inferência. Ficam, dentro desses corpos, os motivos que qualquer corpo tem (padrão, membro de extensão).
- `_Future`, `_ControllerStream` e `_SyncStarIterable` exatos nas chamadas.
- O grafo cresce: cerca de 1.700 corpos a mais, somados os nove programas. Tempo e memória são medidos na fase 6, com o limite da JS245: abaixo do dart2js 3.6.2 e 3.14.5 nos mesmos programas, e abaixo de 6 GB.
- Nenhuma previsão de ganho antes de medir.

## 6. Teste de mesa

```dart
Future<int> variable() async {
  List<int> items = [1, 2, 3];
  void change() => items = Doubled(4);   // uma List que não é array
  final before = items[1] + items.length;
  scheduleMicrotask(change);
  await pause();
  var s = before * 100;
  for (var i = 0; i < items.length; i++) { s += items[i]; }
  return s;
}
```

1. `change` escreve em `items`: a variável é `CAPTURED` e `ASSIGNED`, portanto de caixa.
2. `items = [1, 2, 3]` e `items = Doubled(4)` chamam `record_field` no mesmo nó: array extensível ou `Doubled`.
3. As leituras **antes** do `await` também vêm do nó: `items[1]` já é "array ou `Doubled`", e chama o membro.
4. `await pause()`: `pause()` responde `_Future` exato; o valor do `await` é `void`, qualquer valor.
5. `items[i]` depois do `await` vem do nó: a leitura direta não é escrita. Saída: 516 em vez de `NaN`.

**Defeito plantado** (`scripts/mutate-js-ssa.py`, 43): a variável de caixa passa a ser lida do estado do fluxo. O passo 5 responde "array", o texto lê a propriedade, e o teste de cada receptor acusa com o caso 1128. Tem de ser acusado antes de qualquer medida, como o 39 a 42.

`Future<num> checked(dynamic d) async => d`: `emitted_type = num`; o retorno é `FutureOr<num>`; `d` é `dynamic`, então `As`. É a linha `(dynamic d)` que o CFE escreve para `unsure` em `order.txt`.

O texto de doze membros novos foi comparado linha a linha com o Kernel que o CFE 3.14.5 escreve (`kernel/order.txt`, gerado com `--enable-asserts` como as linhas antigas, que saem idênticas).

## 7. Como se acusa um tipo estreito demais

- `corpus/js/1128_what_changes_while_a_body_waits.dart`: variável capturada, campo e estático escritos durante a espera; valor testado antes; `try/finally` com escrita no `finally`; `await for` com `break`, cancelamento e exceção; `yield*` recursivo; dois iteradores da mesma chamada; listas devolvidas e mudadas por quem espera. A conferência em execução olha parâmetros, campos e, com `--receivers`, cada receptor lido como array, também dentro desses corpos. Ela não olha o resultado da **chamada** de uma função que para; o objeto exato é provado pela leitura do *runtime* (`_makeAsyncAwaitCompleter`, `_streamOfController`, `_makeSyncStarIterable`, `emit_js/src/body.rs:1885-2045`) e aparece nela quando vai para um campo ou parâmetro.
- Rodado hoje com binários já prontos: VM 3.6.2, VM 3.14.5, dart2js 3.6.2 e 3.14.5 em `-O1`, e o nosso main em `-O1` e `-O2` dão a mesma saída. Em `-O3` e `-O4` as conversões de `return d` e `yield d` somem, no nosso e nos dois oficiais; por isso a linha em `production_levels.tsv`.
- `what_an_asynchronous_body_reads_and_gives` (`emit_js_production/tests/infer.rs`) compara as respostas uma a uma.

## 8. Discussão

(a fazer)

## Trechos do `276_1` de que a prova depende

O crate `js_infer` entra no main pelo diff `276_1_inference` (ficha da JS245); não está na árvore publicada de hoje.

```rust
// builder.rs:199
    fn read_local(&mut self, v: VarId) -> NodeId {
        if let Some(m) = self.boxed(v) {
            let n = self.engine.member_node(m, false);
            let var = self.body.var(v);
            if !var.flags.has(VarFlags::LATE) {
                return n;
            }
            let declared = self.value_of(var.ty);
            return self.engine.narrow(n, declared, true);
        }
        match self.flow.local(self.state, v) {
            Some(n) => n,
            None => self.engine.top(),
        }
    }
// builder.rs:215
    fn set_local(&mut self, state: StateId, v: VarId, n: NodeId) {
        match self.boxed(v) {
            Some(m) => self.engine.record_field(m, n),
            None => self.flow.set_local(self.engine, state, v, n),
        }
    }
// builder.rs:1665
    fn tested(&self, e: ExprId) -> Option<VarId> {
        let v = self.variable_of(e).filter(|_| self.accumulate)?;
        self.boxed(v).is_none().then_some(v)
    }
```

## APIs usadas (árvore da série)

- `Input` `crates/js_ir/src/lower.rs:61` `pub struct Input<'a> {`
- `set_modifier` `crates/js_ir/src/lower/statements.rs:443` `pub(super) fn set_modifier(&mut self, modifier: ast::AsyncModifier) {`
- `is_asynchronous` `crates/js_ir/src/lower/statements.rs:474` `pub(super) fn is_asynchronous(&self) -> bool {`
- `yielded_type` `crates/js_ir/src/lower/statements.rs:482` `fn yielded_type(&self, star: bool) -> TypeId {`
- `iterable` `crates/js_ir/src/lower/statements.rs:300` `pub(super) fn iterable(&mut self, e: ast::ExprId, is_async: bool) -> Lowered<Walked> {`
- `for_in` `crates/js_ir/src/lower/statements.rs:339` `pub(super) fn for_in(`
- `closure` `crates/js_ir/src/lower/statements.rs:515` `pub(super) fn closure(&mut self, f: ast::FunctionId, ty: TypeId) -> Lowered<FuncId> {`
- `inside_loop` `crates/js_ir/src/lower/statements.rs:209` `pub(super) fn inside_loop(`
- `Walked` `crates/js_ir/src/lower/lookup.rs:17` `pub(super) struct Walked {`
- `element_type` `crates/js_ir/src/lower/lookup.rs:99` `pub(super) fn element_type(&self, t: TypeId, of: ClassId) -> Option<ElementType> {`
- `in_literal` `crates/js_ir/src/lower/collections.rs:144` `fn in_literal(`
- `coerced` `crates/js_ir/src/lower.rs:461` `fn coerced(&mut self, e: ast::ExprId, to: TypeId) -> Lowered<ExprId> {`
- `coerce` `crates/js_ir/src/lower.rs:444` `fn coerce(&mut self, value: ExprId, to: TypeId) -> ExprId {`
- `is_top` `crates/js_ir/src/lower.rs:174` `fn is_top(&self, t: TypeId) -> bool {`
- `is_dynamic` `crates/js_ir/src/lower.rs:170` `fn is_dynamic(&self, t: TypeId) -> bool {`
- `non_null` `crates/js_ir/src/lower.rs:193` `fn non_null(&self, t: TypeId) -> TypeId {`
- `type_of` `crates/js_ir/src/lower.rs:160` `fn type_of(&self, e: ast::ExprId) -> Lowered<TypeId> {`
- `get` `crates/js_ir/src/lower.rs:166` `fn get(&self, t: TypeId) -> &'a Type {`
- `modifier` `crates/js_ir/src/kernel.rs:221` `pub modifier: ast::AsyncModifier,`
- `emitted_type` `crates/js_ir/src/kernel.rs:234` `pub emitted_type: TypeId,`
- `return_type` `crates/js_ir/src/kernel.rs:231` `pub return_type: TypeId,`
- `Expr` `crates/js_ir/src/kernel.rs:376` `pub enum Expr {`
- `Stmt` `crates/js_ir/src/kernel.rs:591` `pub enum Stmt {`
- `intern_lookup` `crates/types/src/table.rs:1004` `pub fn intern_lookup(&self, ty: Type) -> Option<TypeId> {`
- `future_class` `crates/types/src/table.rs:1399` `pub future_class: Option<ClassId>,`
- `stream_class` `crates/types/src/table.rs:1413` `pub stream_class: Option<ClassId>,`
- `iterable_class` `crates/types/src/table.rs:1400` `pub iterable_class: Option<ClassId>,`
- `dynamic_` `crates/types/src/table.rs:1380` `pub dynamic_: TypeId,`
- `awaits` `crates/types/src/resolved.rs:272` `pub awaits: std::collections::HashMap<ast::ExprId, (TypeId, bool)>,`
- `register_await` `crates/js_infer/src/engine.rs:788` `pub fn register_await(&mut self, argument: NodeId, result: Value) -> NodeId {`
- `register_yield` `crates/js_infer/src/engine.rs:794` `pub fn register_yield(&mut self, argument: NodeId) -> NodeId {`
- `add_side_effects` `crates/js_infer/src/engine.rs:1107` `pub fn add_side_effects(&mut self, effects: SideEffects) {`
- `add_return` `crates/js_infer/src/engine.rs:875` `pub fn add_return(&mut self, m: MemberId, value: NodeId) -> NodeId {`
- `record_return` `crates/js_infer/src/engine.rs:863` `pub fn record_return(&mut self, m: MemberId, value: NodeId) {`
- `async_result` `crates/js_infer/src/program.rs:358` `pub fn async_result(&self, modifier: AsyncModifier) -> Value {`
- `literal` `crates/js_infer/src/program.rs:369` `fn literal(&self, classes: &[ClassId], declared: Value) -> Value {`
- `find_class` `crates/js_infer/src/program.rs:1192` `fn find_class(input: &Input, uri: &str, name: &str) -> Option<ClassId> {`
- `objects` `crates/js_ir/src/value.rs:642` `pub fn objects(&self, class: ClassId, kind: ConeKind) -> Value {`
- `instances` `crates/js_ir/src/value.rs:650` `pub fn instances(&self, class: ClassId) -> Value {`
- `AsyncModifier` `crates/frontend/src/ast.rs:608` `pub enum AsyncModifier {`
- `is_runtime` `crates/emit_js_production/src/infer.rs:47` `fn is_runtime(uri: &str) -> bool {`

## Arquivos

- `corpus/js/1128_what_changes_while_a_body_waits.dart`
- `crates/differential/production_levels.tsv`
- `crates/emit_js/src/ssa.rs`
- `crates/emit_js_production/src/infer.rs`
- `crates/emit_js_production/tests/infer.rs`
- `crates/js_infer/src/builder.rs`
- `crates/js_infer/src/program.rs`
- `crates/js_ir/src/dump.rs`
- `crates/js_ir/src/lower.rs`
- `crates/js_ir/src/lower/collections.rs`
- `crates/js_ir/src/lower/lookup.rs`
- `crates/js_ir/src/lower/statements.rs`
- `crates/js_ir/tests/kernel/dump.dart`
- `crates/js_ir/tests/kernel/order.dart`
- `crates/js_ir/tests/kernel/order.txt`
- `crates/js_ir/tests/lower.rs`
- `docs/JS-IR-E-INFERENCIA.md`
- `scripts/mutate-js-ssa.py`

## Anexo

```diff
### 276_7_async
diff --git a/crates/differential/production_levels.tsv b/crates/differential/production_levels.tsv
--- a/crates/differential/production_levels.tsv
+++ b/crates/differential/production_levels.tsv
@@ -92,3 +92,4 @@
 3	1099_function_shaped_parameters	dynamic-call argument check	the lines with `refused` are dynamic calls with a function of another type, which no longer throw `TypeError`, as in dart2js
 3	699_checks_of_inlined_members	implicit downcast	a `dynamic` value read or written as another type by a getter, a setter, a method, a closure or an index is no longer checked
 3	700_dynamic_values_in_every_place	implicit downcast	the implicit conversion of a `dynamic` value is no longer checked; the explicit casts, the patterns and the tests still are
+3	1128_what_changes_while_a_body_waits	implicit downcast of `return d` and of `yield d`	catches the `TypeError` of a `String` where the function gives numbers; `dart2js -O3` checks neither
diff --git a/crates/emit_js/src/ssa.rs b/crates/emit_js/src/ssa.rs
--- a/crates/emit_js/src/ssa.rs
+++ b/crates/emit_js/src/ssa.rs
@@ -94,6 +94,7 @@ fn input<'c, 'a>(ctx: &'c Ctx<'a>, facts: &'c dyn Facts) -> Input<'c> {
         outline: ctx.outline,
         bodies: ctx.bodies,
         facts,
+        asynchronous: false,
     }
 }
 
diff --git a/crates/emit_js_production/src/infer.rs b/crates/emit_js_production/src/infer.rs
--- a/crates/emit_js_production/src/infer.rs
+++ b/crates/emit_js_production/src/infer.rs
@@ -217,6 +217,7 @@ pub(crate) fn infer(
         outline: a.outline,
         bodies: a.bodies,
         facts: &facts,
+        asynchronous: true,
     };
     let lower = |o: Owner| {
         lower_enum(input, o).unwrap_or_else(|| match o {
diff --git a/crates/js_infer/src/builder.rs b/crates/js_infer/src/builder.rs
--- a/crates/js_infer/src/builder.rs
+++ b/crates/js_infer/src/builder.rs
@@ -319,6 +319,14 @@ impl<'e, 'w, 'b> Builder<'e, 'w, 'b> {
     /// `visitFunctionNode`.
     fn function(&mut self) {
         let function = self.body.function(self.context.function);
+        if matches!(
+            function.modifier,
+            AsyncModifier::Async | AsyncModifier::AsyncStar
+        ) {
+            // The start asks the zone of who calls, which may run any code
+            // (`_wrapJsFunctionForAsync`). The original leaves it out.
+            self.engine.add_side_effects(SideEffects::ALL);
+        }
         self.parameters();
         if let Some(body) = function.body {
             self.stmt(body);
@@ -559,8 +567,15 @@ impl<'e, 'w, 'b> Builder<'e, 'w, 'b> {
                     Some(e) => self.visit(e),
                     None => self.concrete(Value::NULL),
                 };
-                self.engine.add_return(self.context.member, n);
-                self.context.has_return = true;
+                let function = self.body.function(self.context.function);
+                if function.modifier == AsyncModifier::None {
+                    self.engine.add_return(self.context.member, n);
+                    self.context.has_return = true;
+                } else {
+                    // It goes to who awaits the future, and a call never gives it.
+                    // The original adds it to what the call gives (builder.dart:848).
+                    self.engine.register_yield(n);
+                }
                 self.flow.set_return_or_throw(self.state);
                 self.flow.return_from(self.state);
             }
diff --git a/crates/js_infer/src/program.rs b/crates/js_infer/src/program.rs
--- a/crates/js_infer/src/program.rs
+++ b/crates/js_infer/src/program.rs
@@ -166,6 +166,9 @@ pub struct Elements<'a> {
     /// The classes of the literals of sets and of maps.
     sets: Vec<ClassId>,
     maps: Vec<ClassId>,
+    /// What the runtime makes for a call of an `async` function, of an `async*` and of
+    /// a `sync*` one.
+    asynchronous: [Vec<ClassId>; 3],
     values: RefCell<FxHashMap<TypeId, Declared>>,
     declared: usize,
     pub mentions: OnceCell<Mentions>,
@@ -349,16 +352,19 @@ impl<'a> Elements<'a> {
             self.classes.objects(c, ConeKind::Exact)
         }
     }
-    /// The object that a call of an `async` function or of a generator gives.
+    /// The object that a call of an `async` function or of a generator gives
+    /// (`asyncFutureType`, `asyncStarStreamType` and `syncStarIterableType`,
+    /// masks.dart:209).
     pub fn async_result(&self, modifier: AsyncModifier) -> Value {
         let core = self.input.core;
-        let class = match modifier {
-            AsyncModifier::Async => core.future_class,
-            AsyncModifier::AsyncStar => core.stream_class,
-            AsyncModifier::SyncStar => core.iterable_class,
-            AsyncModifier::None => None,
+        let (class, made) = match modifier {
+            AsyncModifier::Async => (core.future_class, &self.asynchronous[0]),
+            AsyncModifier::AsyncStar => (core.stream_class, &self.asynchronous[1]),
+            AsyncModifier::SyncStar => (core.iterable_class, &self.asynchronous[2]),
+            AsyncModifier::None => return self.classes.any(),
         };
-        class.map_or(self.classes.any(), |c| self.classes.instances(c))
+        let any = class.map_or(self.classes.any(), |c| self.classes.instances(c));
+        self.literal(made, any)
     }
     fn literal(&self, classes: &[ClassId], declared: Value) -> Value {
         let mut v = Value::EMPTY;
@@ -1257,6 +1263,8 @@ pub fn prepare<'a>(
             .map(|i| LibraryId(i as u32)),
         sets: of_literals(&["LinkedSet", "IdentitySet"]),
         maps: of_literals(&["LinkedMap", "IdentityMap"]),
+        asynchronous: ["_Future", "_ControllerStream", "_SyncStarIterable"]
+            .map(|n| find_class(&input, "dart:async", n).into_iter().collect()),
         values: RefCell::default(),
         declared: 0,
         mentions: OnceCell::new(),
diff --git a/crates/js_ir/src/dump.rs b/crates/js_ir/src/dump.rs
--- a/crates/js_ir/src/dump.rs
+++ b/crates/js_ir/src/dump.rs
@@ -516,9 +516,10 @@ impl<'a> Dumper<'a> {
                 var,
                 iterable,
                 body,
-                ..
+                is_async,
             } => format!(
-                "for {} in {} {}",
+                "{}for {} in {} {}",
+                if is_async { "await " } else { "" },
                 self.var(var),
                 self.expr(iterable),
                 self.stmt(body)
@@ -565,7 +566,10 @@ impl<'a> Dumper<'a> {
                 }
                 s
             }
-            Stmt::Yield { value, .. } => format!("yield {};", self.expr(value)),
+            Stmt::Yield { value, star } => {
+                let star = if star { "*" } else { "" };
+                format!("yield{star} {};", self.expr(value))
+            }
             Stmt::Variable { var, value } => {
                 debug_assert!(self.body.var(var).kind != VarKind::LocalFunction);
                 format!("var {} {};", self.var(var), self.optional(value))
diff --git a/crates/js_ir/src/lower.rs b/crates/js_ir/src/lower.rs
--- a/crates/js_ir/src/lower.rs
+++ b/crates/js_ir/src/lower.rs
@@ -32,7 +32,7 @@ mod members;
 mod place;
 mod statements;
 
-use lookup::ElementType;
+use lookup::{ElementType, Walked};
 pub use members::{is_enum_to_string, lower_enum, lower_field};
 use place::{Operand, Operator, Use, operator_text};
 
@@ -66,6 +66,9 @@ pub struct Input<'a> {
     pub outline: &'a OutlineTypes,
     pub bodies: &'a BodyTypes,
     pub facts: &'a dyn Facts,
+    /// Converts the `async` bodies and the generators too. The inference reads them;
+    /// the SSA pipeline has no state machine and would refuse each one later.
+    pub asynchronous: bool,
 }
 
 /// The body of a top-level function, method, accessor, operator or constructor.
@@ -90,7 +93,7 @@ pub fn lower_function(input: Input<'_>, f: FunctionElementId) -> Lowered<Body> {
         return refuse("extension type member");
     }
     let source = input.program.unit(unit).ast.function(function);
-    if source.modifier != ast::AsyncModifier::None {
+    if source.modifier != ast::AsyncModifier::None && !input.asynchronous {
         return refuse("async or generator");
     }
     let data = &input.outline.functions[f.0 as usize];
@@ -103,6 +106,7 @@ pub fn lower_function(input: Input<'_>, f: FunctionElementId) -> Lowered<Body> {
         data.return_type,
     )?;
     l.body.functions[0].generic = !data.type_params.is_empty();
+    l.set_modifier(source.modifier);
     l.parameters(
         source.parameters.as_deref().unwrap_or(&[]),
         f,
@@ -142,6 +146,7 @@ struct Lower<'a> {
     tries: u32,
     /// How many `catch` clauses of [`Self::function`] are open.
     catches: u32,
+    /// What `return` takes ([`Self::set_modifier`]).
     return_type: TypeId,
     uses_this: bool,
     /// The index and the name that a generative constructor of an enum gets
@@ -874,7 +879,13 @@ impl<'a> Lower<'a> {
             }
             ExprKind::PatternAssign { .. } => refuse("pattern"),
             ExprKind::Switch { value, cases } => self.switch_expression(e, *value, cases),
-            ExprKind::Await(_) => refuse("await"),
+            // Anywhere else it is an error of the program.
+            ExprKind::Await(_) if !self.is_asynchronous() => refuse("await"),
+            ExprKind::Await(x) => {
+                let value = self.expr(*x)?;
+                let ty = self.type_of(e)?;
+                Ok(self.body.add_expr(Expr::Await(value), ty, offset))
+            }
             // Only the clause of the same function: a closure has none.
             ExprKind::Rethrow if self.catches == 0 => refuse("rethrow outside a catch"),
             ExprKind::Rethrow => Ok(self.body.add_expr(Expr::Rethrow, core.never, offset)),
diff --git a/crates/js_ir/src/lower/collections.rs b/crates/js_ir/src/lower/collections.rs
--- a/crates/js_ir/src/lower/collections.rs
+++ b/crates/js_ir/src/lower/collections.rs
@@ -179,8 +179,10 @@ impl<'a> Lower<'a> {
                     },
                 },
             },
-            CollectionElement::For { await_: true, .. }
-            | CollectionElement::ForIn { await_: true, .. } => return refuse("await for"),
+            CollectionElement::For { await_: true, .. } => return refuse("await for"),
+            CollectionElement::ForIn { await_: true, .. } if !self.is_asynchronous() => {
+                return refuse("await for");
+            }
             CollectionElement::For {
                 init,
                 condition,
@@ -193,15 +195,13 @@ impl<'a> Lower<'a> {
                 })
             })?,
             CollectionElement::ForIn {
+                await_,
                 target,
                 iterable,
                 body,
-                ..
             } => {
-                let (iterable, dynamic) = self.iterable(*iterable)?;
-                self.inside_loop(|l| {
-                    l.for_in(target, iterable, dynamic, &mut |l| l.in_literal(body, leaf))
-                })?
+                let source = self.iterable(*iterable, *await_)?;
+                self.inside_loop(|l| l.for_in(target, source, &mut |l| l.in_literal(body, leaf)))?
             }
             CollectionElement::Expression(_)
             | CollectionElement::NullAwareExpression(_)
@@ -226,7 +226,9 @@ impl<'a> Lower<'a> {
             }
             CollectionElement::Spread { value, null_aware } => {
                 let value = l.expr(*value)?;
-                match l.element_type(l.body.ty(value)) {
+                let iterable = l.input.core.iterable_class;
+                let iterable = iterable.ok_or(Refusal("name not in the program"))?;
+                match l.element_type(l.body.ty(value), iterable) {
                     Some(ElementType::Is(t)) => l.check_spread(t, element)?,
                     Some(ElementType::Composite) => {}
                     None => return refuse("spread of dynamic"),
diff --git a/crates/js_ir/src/lower/lookup.rs b/crates/js_ir/src/lower/lookup.rs
--- a/crates/js_ir/src/lower/lookup.rs
+++ b/crates/js_ir/src/lower/lookup.rs
@@ -12,6 +12,16 @@ pub(super) enum ElementType {
     Composite,
 }
 
+/// What a `for`-in goes through.
+#[derive(Clone, Copy)]
+pub(super) struct Walked {
+    pub iterable: ExprId,
+    /// Its elements are `dynamic`.
+    pub dynamic: bool,
+    /// It is a stream.
+    pub is_async: bool,
+}
+
 impl<'a> Lower<'a> {
     pub(super) fn symbol(&self, text: &str) -> Lowered<SymbolId> {
         self.input
@@ -85,17 +95,17 @@ impl<'a> Lower<'a> {
         }
     }
 
-    /// The `E` of the `Iterable<E>` that `t` implements.
-    pub(super) fn element_type(&self, t: TypeId) -> Option<ElementType> {
+    /// The `E` of the `of<E>` that `t` implements: an `Iterable` or a `Stream`.
+    pub(super) fn element_type(&self, t: TypeId, of: ClassId) -> Option<ElementType> {
         let (class, args) = match self.get(t) {
             Type::Interface { class, args, .. } => (*class, args),
             Type::TypeParameter { param, .. } => {
-                return self.element_type(self.input.table.param(*param).bound);
+                return self.element_type(self.input.table.param(*param).bound, of);
             }
-            Type::Intersection { bound, .. } => return self.element_type(*bound),
+            Type::Intersection { bound, .. } => return self.element_type(*bound, of),
             _ => return None,
         };
-        if Some(class) == self.input.core.iterable_class {
+        if class == of {
             return args.first().map(|&a| ElementType::Is(a));
         }
         let data = &self.input.outline.classes[class.0 as usize];
@@ -105,7 +115,7 @@ impl<'a> Lower<'a> {
             .chain(data.mixins.iter())
             .chain(data.interfaces.iter())
             .chain(data.on.iter())
-            .find_map(|&s| self.element_type(s))?;
+            .find_map(|&s| self.element_type(s, of))?;
         let ElementType::Is(e) = found else {
             return Some(found);
         };
diff --git a/crates/js_ir/src/lower/statements.rs b/crates/js_ir/src/lower/statements.rs
--- a/crates/js_ir/src/lower/statements.rs
+++ b/crates/js_ir/src/lower/statements.rs
@@ -82,7 +82,9 @@ impl<'a> Lower<'a> {
                 },
             },
             StmtKind::For { await_: true, .. } => return refuse("await for"),
-            StmtKind::ForIn { await_: true, .. } => return refuse("await for"),
+            StmtKind::ForIn { await_: true, .. } if !self.is_asynchronous() => {
+                return refuse("await for");
+            }
             StmtKind::For { .. }
             | StmtKind::ForIn { .. }
             | StmtKind::While { .. }
@@ -93,11 +95,14 @@ impl<'a> Lower<'a> {
             StmtKind::Labeled { labels, body } => {
                 let names = labels.iter().map(|n| n.sym).collect();
                 return match &self.ast.stmt(*body).kind {
-                    StmtKind::For { await_: false, .. }
-                    | StmtKind::ForIn { await_: false, .. }
+                    StmtKind::For { await_: true, .. } => refuse("await for"),
+                    StmtKind::ForIn { await_: true, .. } if !self.is_asynchronous() => {
+                        refuse("await for")
+                    }
+                    StmtKind::For { .. }
+                    | StmtKind::ForIn { .. }
                     | StmtKind::While { .. }
                     | StmtKind::DoWhile { .. } => self.a_loop(*body, names),
-                    StmtKind::ForIn { .. } | StmtKind::For { .. } => refuse("await for"),
                     StmtKind::Switch { value, cases } => self.a_switch(*value, cases, names),
                     _ => {
                         let leave = (self.body.add_label(), false);
@@ -152,7 +157,10 @@ impl<'a> Lower<'a> {
             StmtKind::Empty => Stmt::Empty,
             StmtKind::PatternVariables { .. } => return refuse("pattern"),
             StmtKind::Function(f) => self.local_function(*f)?,
-            StmtKind::Yield { .. } => return refuse("async or generator"),
+            StmtKind::Yield { star, value } => Stmt::Yield {
+                value: self.coerced(*value, self.yielded_type(*star))?,
+                star: *star,
+            },
             StmtKind::Try {
                 body,
                 catches,
@@ -178,7 +186,9 @@ impl<'a> Lower<'a> {
     fn a_loop(&mut self, s: ast::StmtId, names: Vec<SymbolId>) -> Lowered<StmtId> {
         // It runs before the loop, outside its scope.
         let source = match &self.ast.stmt(s).kind {
-            StmtKind::ForIn { iterable, .. } => Some(self.iterable(*iterable)?),
+            StmtKind::ForIn {
+                iterable, await_, ..
+            } => Some(self.iterable(*iterable, *await_)?),
             _ => None,
         };
         let leave = (self.body.add_label(), false);
@@ -217,7 +227,7 @@ impl<'a> Lower<'a> {
     }
 
     /// `source` is the iterable of a `for`-in.
-    fn loop_stmt(&mut self, s: ast::StmtId, source: Option<(ExprId, bool)>) -> Lowered<Stmt> {
+    fn loop_stmt(&mut self, s: ast::StmtId, source: Option<Walked>) -> Lowered<Stmt> {
         Ok(match &self.ast.stmt(s).kind {
             StmtKind::While { condition, body } => Stmt::While {
                 condition: self.condition(*condition)?,
@@ -240,8 +250,8 @@ impl<'a> Lower<'a> {
                 l.loop_body(*body)
             })?,
             StmtKind::ForIn { target, body, .. } => {
-                let (iterable, dynamic) = source.ok_or(Refusal("loop"))?;
-                self.for_in(target, iterable, dynamic, &mut |l| l.loop_body(*body))?
+                let source = source.ok_or(Refusal("loop"))?;
+                self.for_in(target, source, &mut |l| l.loop_body(*body))?
             }
             _ => return refuse("loop"),
         })
@@ -286,8 +296,8 @@ impl<'a> Lower<'a> {
         })
     }
 
-    /// The iterable of a `for`-in, and whether its elements are `dynamic`.
-    pub(super) fn iterable(&mut self, e: ast::ExprId) -> Lowered<(ExprId, bool)> {
+    /// What a `for`-in goes through: a stream in an `await for`.
+    pub(super) fn iterable(&mut self, e: ast::ExprId, is_async: bool) -> Lowered<Walked> {
         // Each element becomes a function before the variable takes it.
         if self.types.written_functions.contains_key(&e) {
             return refuse("converted loop element");
@@ -295,12 +305,19 @@ impl<'a> Lower<'a> {
         let value = self.expr(e)?;
         self.body.add_walk(e, value);
         let ty = self.body.ty(value);
+        let walked = |iterable, dynamic| Walked {
+            iterable,
+            dynamic,
+            is_async,
+        };
+        let core = self.input.core;
+        let class = if is_async {
+            core.stream_class
+        } else {
+            core.iterable_class
+        };
+        let class = class.ok_or(Refusal("name not in the program"))?;
         if self.is_dynamic(ty) {
-            let class = self
-                .input
-                .core
-                .iterable_class
-                .ok_or(Refusal("name not in the program"))?;
             let iterable = self
                 .input
                 .table
@@ -310,11 +327,11 @@ impl<'a> Lower<'a> {
                     nullable: false,
                 })
                 .ok_or(Refusal("type of a dynamic iterable"))?;
-            return Ok((self.coerce(value, iterable), true));
+            return Ok(walked(self.coerce(value, iterable), true));
         }
-        match self.element_type(ty) {
-            Some(ElementType::Is(t)) => Ok((value, self.is_dynamic(t))),
-            Some(ElementType::Composite) => Ok((value, false)),
+        match self.element_type(ty, class) {
+            Some(ElementType::Is(t)) => Ok(walked(value, self.is_dynamic(t))),
+            Some(ElementType::Composite) => Ok(walked(value, false)),
             None => refuse("for-in over something else"),
         }
     }
@@ -322,10 +339,14 @@ impl<'a> Lower<'a> {
     pub(super) fn for_in(
         &mut self,
         target: &'a ForInTarget,
-        iterable: ExprId,
-        dynamic: bool,
+        source: Walked,
         body: &mut dyn FnMut(&mut Self) -> Lowered<StmtId>,
     ) -> Lowered<Stmt> {
+        let Walked {
+            iterable,
+            dynamic,
+            is_async,
+        } = source;
         // The variable written, its type, and the one the source declares.
         let (written, ty, declared) = match target {
             ForInTarget::Declared {
@@ -349,7 +370,7 @@ impl<'a> Lower<'a> {
                         var,
                         iterable,
                         body,
-                        is_async: false,
+                        is_async,
                     });
                 }
                 (var, ty, true)
@@ -409,12 +430,71 @@ impl<'a> Lower<'a> {
             var: element,
             iterable,
             body: self.body.add_stmt(Stmt::Block(both)),
-            is_async: false,
+            is_async,
         })
     }
 
     // --- Functions ----------------------------------------------------------
 
+    /// Says that the function being lowered has `modifier`. Its `return` and its `yield`
+    /// then take something else than the declared type (`BodyInferenceContext` of the
+    /// front end); what is not written as a `Future`, a `Stream` or an `Iterable`
+    /// (`Object`, `dynamic`) takes any value.
+    pub(super) fn set_modifier(&mut self, modifier: ast::AsyncModifier) {
+        let core = self.input.core;
+        let class = match modifier {
+            ast::AsyncModifier::None => return,
+            ast::AsyncModifier::Async => core.future_class,
+            ast::AsyncModifier::AsyncStar => core.stream_class,
+            ast::AsyncModifier::SyncStar => core.iterable_class,
+        };
+        let emitted = match self.get(self.return_type) {
+            Type::FutureOr { arg, .. } if modifier == ast::AsyncModifier::Async => *arg,
+            Type::Interface { class: c, args, .. } if Some(*c) == class && args.len() == 1 => {
+                args[0]
+            }
+            _ => core.dynamic_,
+        };
+        let function = &mut self.body.functions[self.function.index()];
+        function.modifier = modifier;
+        function.emitted_type = emitted;
+        // A value or a future of it. Without that type in the table nobody checks the
+        // value here: less is said of it.
+        let either = self.input.table.intern_lookup(Type::FutureOr {
+            arg: emitted,
+            nullable: false,
+        });
+        self.return_type = match either {
+            Some(t) if !self.is_top(emitted) => t,
+            _ => core.dynamic_,
+        };
+    }
+
+    /// Whether the function being lowered may `await`.
+    pub(super) fn is_asynchronous(&self) -> bool {
+        matches!(
+            self.body.function(self.function).modifier,
+            ast::AsyncModifier::Async | ast::AsyncModifier::AsyncStar
+        )
+    }
+
+    /// What `yield`, or `yield*` with `star`, takes in the function being lowered.
+    fn yielded_type(&self, star: bool) -> TypeId {
+        let function = self.body.function(self.function);
+        if !star {
+            return function.emitted_type;
+        }
+        let core = self.input.core;
+        match self.get(function.return_type) {
+            Type::Interface { class, .. }
+                if [core.iterable_class, core.stream_class].contains(&Some(*class)) =>
+            {
+                self.non_null(function.return_type)
+            }
+            _ => core.dynamic_,
+        }
+    }
+
     fn local_function(&mut self, f: ast::FunctionId) -> Lowered<Stmt> {
         let name = self
             .ast
@@ -434,7 +514,7 @@ impl<'a> Lower<'a> {
     /// A closure or local function of static type `ty`.
     pub(super) fn closure(&mut self, f: ast::FunctionId, ty: TypeId) -> Lowered<FuncId> {
         let source = self.ast.function(f);
-        if source.modifier != ast::AsyncModifier::None {
+        if source.modifier != ast::AsyncModifier::None && !self.input.asynchronous {
             return refuse("async or generator");
         }
         let Type::Function {
@@ -466,6 +546,7 @@ impl<'a> Lower<'a> {
         );
         let targets = std::mem::take(&mut self.targets);
         let guards = std::mem::take(&mut self.guards);
+        self.set_modifier(source.modifier);
         let body = self.scoped(|l| {
             l.closure_parameters(source.parameters.as_deref().unwrap_or(&[]))?;
             l.function_body(&source.body)
diff --git a/scripts/mutate-js-ssa.py b/scripts/mutate-js-ssa.py
--- a/scripts/mutate-js-ssa.py
+++ b/scripts/mutate-js-ssa.py
@@ -64,6 +64,7 @@ DEFECTS = {
     40: "the inference forgets what the last test of a loop assigns",
     41: "the inference forgets the calls of a closure that it does not follow",
     42: "an array that cannot be written taken for one that can",
+    43: "the inference forgets what a closure writes while a body waits",
 }
 ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
 
@@ -131,6 +132,8 @@ pub mod assemble;''')
     sub('js_infer/src/engine.rs','''            // The arguments stay, for when the closure is traced.
             return Some(false);''','''            // The arguments stay, for when the closure is traced.
             return if dartforge_js_ir::mutant(41) { None } else { Some(false) };''')
+    sub('js_infer/src/builder.rs','Some(m) => self.engine.record_field(m, n),','Some(m) => { if dartforge_js_ir::mutant(43) { self.flow.set_local(self.engine, state, v, n); } self.engine.record_field(m, n) }')
+    sub('js_infer/src/builder.rs','if let Some(m) = self.boxed(v) {','if let Some(m) = self.boxed(v).filter(|_| !dartforge_js_ir::mutant(43) || self.flow.local(self.state, v).is_none()) {')
     sub(a,'if self.world.is_uninhabited(t) {','if self.world.is_uninhabited(t) || crate::mutant(32) {')
 
 
@@ -144,10 +147,12 @@ FIXED = {
     # Below `-O3`, a write is always a call.
     42: ("1019_known_list_receivers.dart", "-O4"),
 }
-# The programs whose run has a value out of what the inference says.
+# The programs whose run has a value out of what the inference says, and the option of
+# the check that looks there: the other looks at no local variable.
 CHECKED = {
-    40: "1061_assignments_that_the_flow_must_keep.dart",
-    41: "1031_functions_that_lose_their_type.dart",
+    40: ("1061_assignments_that_the_flow_must_keep.dart",),
+    41: ("1031_functions_that_lose_their_type.dart",),
+    43: ("1128_what_changes_while_a_body_waits.dart", "--receivers"),
 }
 # Those of the consumers, which the test of each receiver must tell too, at any level.
 RECEIVERS = {39, 42}
@@ -214,7 +219,8 @@ def main():
     for n in map(int, a.only.split(",")):
         if n in INFERRED:
             if n in CHECKED:
-                shown = violates(CHECKED[n], target, out, n)
+                program, *options = CHECKED[n]
+                shown = violates(program, target, out, n, *options)
             else:
                 shown = differs(*FIXED[n], target, out, n, not a.no_verify) and violates(FIXED[n][0], target, out, n, "--receivers")
             print(f"defect {n:2}: {'shown' if shown else 'NOT SHOWN'}  {DEFECTS[n]}", flush=True)
@@ -231,7 +237,7 @@ def main():
         shown = [f for f in fixed if differs(*f, target, out, n, not a.no_verify)]
         print(f"defect {n:2}: {len(seen):3} of {a.count} programs  {DEFECTS[n]}" + f", {len(shown)} of {len(fixed)} of the corpus" * bool(fixed), flush=True)
         if n == 0:
-            shown += [f for f in CHECKED.values() if violates(f, target, out, n)]
+            shown += [f for f, *options in CHECKED.values() if violates(f, target, out, n, *options)]
             shown += [f for f in {FIXED[k][0] for k in RECEIVERS} if violates(f, target, out, n, "--receivers")]
         if not ran or bool(seen or shown) != (n != 0) or n and len(shown) < len(fixed):
             missed.append(n)
```
