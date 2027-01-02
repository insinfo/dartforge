# Lote 5, do v18 para o v19

Esta é a leitura só do que mudou. Dez diffs ainda não aplicados no código do diretório atual: o "v18" já foi lido. O v19 responde às objeções. O código novo está no fim, com contexto; o que ele cita e não está no diretório atual (`never_a_future`, `check_alias`, `Type::Intersection { nullable }`, `_awaitUserFuture`) veio do v18. Ataque só estas mudanças.

# v19: o que mudou em relação ao v18

Não foi compilada. Só `fe81` continua com o mesmo sha256. Em `js141-names` e `docs` muda o texto em volta. Mais abaixo, "Código: do v18 para o v19" traz a diferença inteira.

| Diff | Arquivo | Mudança | Origem |
|---|---|---|---|
| js237 | `world/src/impact.rs` | `static_target` e `callee_of` chegam à classe e ao extension type pelo alias, também com prefixo, por `class_of_element` | neon 9, sonnet2 |
| fe80 | `elements/src/load.rs` | `resolve_relative_to_package` separa `?` e `#` antes de procurar `:` e `//` | neon 8 |
| fe80 | `elements/tests/unit_tests.rs` | duas formas novas no teste: `c.dart?x:y` e `c.dart#x:y` | neon 8 |
| n32 | `types/src/inference/types.rs` | `never_a_future` também para `Never` | neon 10 |
| n32 | `corpus/js/1032` | caso novo, da #299 e da #313 | a9a4 |
| fe11 | `types/src/ops.rs` | `normalize_` não manda `X? & B` para `normalize_nullable`; `non_nullable` tira o `?` de `X` e de `B` | neon 1 |
| fe11 | `types/src/inference/expr.rs` | `factor` tira só o `?` de `X`, e deixa a promoção quando o teste não exclui nada | auditoria |
| fe11 | `corpus/js/1062` | caso novo: promoções válidas que o v18 e o main recusam | auditoria |
| js141 | `emit_js/src/accessor_inline.rs`, `call_inline.rs` | o corpo escrito no lugar usa a política de testes do membro | neon 5 |
| js116 | `emit_js/src/sdk_patches.rs`, `lib.rs`, `async_machine.rs`, `body.rs`, `filter.rs`; `emit_js_production/src/filter.rs` | nada é escrito no erro: o `await` recebe o completador da função | neon 6, sonnet2 C |
| js116 | `emit_js/src/own_sdk.rs` | `extractTypeArguments` só chama direto uma função de topo com a mesma aridade, sem limite e sem parâmetro | neon 7 |
| js116 | `corpus/js/598`, `corpus/js/1047` | 598 ganha o erro trocado e o erro engolido no `catch`; 1047 relança o erro em outra função `async` | coordenador, sonnet2 C |
| fe30 | `types/src/bound_checks.rs` | `swap_written` entra em tipo de função, em registro e em alias sem argumentos; registro também é trocado na compilação | neon 4 |
| fe30 | `emit_js/tests/rejection/cfe_3_6_2.txt` | 13 linhas recusadas e um programa aceito | neon 4 |

## Auditoria de `Intersection` (fe11)

`is_declared_nullable` passou a responder por `X? & B`. Li todos os usos de `is_declared_nullable`, `without_nullable`, `non_nullable` e `nullable`:

| Onde | `X? & B` | Estado |
|---|---|---|
| `ops::normalize_` | ia para `normalize_nullable`, que chamava `normalize_` com o mesmo tipo, sem fim | corrigido: o braço de `Intersection` já cuidava dele |
| `ops::non_nullable` | com `T x` e `x is int?` (`T & int?`), não tirava o `?` de `int?` | corrigido |
| `inference/expr.rs::factor` | `x is! String` devolvia `T?` e perdia `int?`; `x is! Null` tirava também o `?` de `int?` | corrigido |
| `ops::nullable` | `(X & B)?` é `X?` | certo: nenhum tipo guardado contém uma promoção |
| `bounds.rs` (`up_depth`) | tratado antes do `?`, com o `?` de `X` | certo |
| `bounds.rs` (`down_depth`) | só recebe tipos de parâmetro de função | não chega: a promoção é retirada antes de o tipo ser gravado |
| `subtyping.rs`, `constraints.rs` | `X?` e `B`, cada um com o seu `?` | certo |
| `ops::top_merge`, `exhaustiveness.rs`, `js_ir`, `emit_native`, lints | tipos declarados, ou leem `bound` | certo |

Nos dois SDKs, `factor` muda só o `?` da variável (`factor_type.dart:17-18`; `IntersectionType.withDeclaredNullability`, `kernel/lib/src/ast/types.dart:2322`; `type_system.dart:388` no analisador).

**Fica de fora, e já está assim no main:** `void f<T>(T? x) { if (x is! Null) { Object i = x; } }`. O CFE aceita, o `dart analyze` recusa nas duas versões, e nós recusamos. Com `x is int?` antes, o v18 aceitava por engano, e o v19 volta a recusar, como o main. Vai para a ficha da FE92 (#300), que relê a análise de fluxo inteira.

## js116: a saída escolhida

Das duas saídas do neon (passar o completador, ou guardar o erro numa variável do módulo), **escolhi passar o completador**. A função `async` já o tem numa variável própria (`t$completer`).

- `_asyncAwait(objeto, corpo, completador)` → `_awaitOnObject(…, completador)` → `_awaitUserFuture(…, completador)`.
- Se o `then` lança, `_awaitUserFuture` faz `completador.isSync = true` e relança. O erro não é lido nem escrito: serve congelado, texto, número ou `null`.
- `_asyncRethrow` só pergunta se o completador já terminou.
- Uma função `async*` não tem esse completador: recebe `null`.
- O terceiro argumento só entra no texto de produção quando o programa cria um futuro próprio (`Liveness::user_futures`). Sem isso, o texto é o de antes.

**Por que nada sobra para outra função.** O completador nasce em cada chamada da função (`const t$completer = …`) e só o código dela o recebe. Não há variável do módulo nem propriedade no erro. Um erro guardado e relançado em outra função `async` leva só ele mesmo: o completador de lá é outro, com `isSync` falso até ela suspender. O valor `true` só quer dizer "esta chamada já suspendeu", que é o que o runtime oficial escreve ao fim da parte síncrona (`_asyncStartSync`, `async_patch.dart`). O caso 1047 testa isso com erro do Dart e com erro do JavaScript.

**Variante recusada:** marcar o completador antes de chamar o `then`. Se o `then` chama a continuação na hora, um erro que o dart2js entrega a quem espera ia para a zona.

## Respostas ao neon

Cada programa rodou na VM 3.6.2 e na 3.14.5, no dart2js e nos nossos dois binários: `base5` (sem o lote 5) e `all5` (parte do lote 5 no v17). Nenhum binário tem o v18 ou o v19.

| | Objeção | Resposta | Prova |
|---|---|---|---|
| 1 | fe11: `T? & int?` derruba o compilador | **Aceita.** Corrigida, com a auditoria acima | O programa dado não chega lá: compila e roda no `all5`. A repetição sem fim é certa pela leitura. A auditoria achou recusas de programa válido, que rodam no caso 1062 |
| 2 | fe11: `take(x)` com `FutureOr<int>?` | **Recusada** | As duas versões do CFE recusam as três linhas ("can't be assigned to the parameter type"). `all5` recusa as mesmas |
| 3 | fe11: função genérica com limite em si mesma | **Recusada** | As duas versões imprimem `dynamic` nos três casos. `all5` também; `base5` dá `int` |
| 4 | fe30: `with MA` sem argumentos | **Recusada** | As duas versões recusam o programa, e `all5` também |
| 4b | fe30: `swap_written` pula tipo de função, registro e alias sem argumentos | **Aceita.** Corrigida | 13 linhas que o CFE recusa e `all5` aceita; e três com registro (`R<(dynamic,)>`) que o CFE aceita e `all5` recusa |
| 5 | js141: a política é de quem chama | **Aceita**, sem diferença observável | Os programas dados e um terceiro, com `prefer-inline`, dão o mesmo que o dart2js de -O1 a -O4. Uma função com essas marcas não é escrita no lugar hoje; a correção vale para quando for |
| 6 | js116: marca em objeto congelado, texto e `null` | **Aceita.** Trocada pelo completador | `all5` entregava o próprio erro, como o dart2js, mas a marca se perdia ou vazava. A troca acaba com a dúvida |
| 7 | js116: atalho de `extractTypeArguments` | **Aceita** | Só o SDK chama essa função, e nenhuma chamada de hoje cai no caso errado |
| 8a | fe80: `'a.dart#'` e `'a.dart?'` a partir de `test/` | **Recusada** | VM e `dart analyze` das duas versões aceitam os dois |
| 8b | fe80: `'a.dart#f'` em `lib/` | **Recusada** | Já era recusado: o endereço de pacote leva o `#f` |
| 8c | fe80: `package:p/..?q` | **Recusada** | Nomeia uma pasta, e nunca um arquivo: nada é lido fora de `lib/` |
| 8d | fe80: `'a.dart?x:y'` em `lib/` | **Aceita para `#x:y`** | VM recusa e `analyze` aceita o `?x:y`, como já fazíamos; o `#x:y` passava no `analyze`, e os dois oficiais o recusam |
| 9 | js237: `A.make`, `A.s()` e prefixo | **Aceita**, sem diferença observável | `base5` e `all5` dão o certo de -O1 a -O4. Sobravam seletores a mais na poda |
| 10 | n32: `await null`, função e registro | **Já corrigida no v18**; `Never` entrou no v19 | O dart2js das duas versões embrulha os três num futuro, mais trabalho que o nosso. O main não testa nenhum dos quatro, e o v19 também não |

Lugares "esquecidos": `part_of_names` usa `file_of_uri`, e a #199 (`FE81-NOMES.md`) já o troca. `_asyncStarHelper` está tratado acima. `null as T` (js141-names, item 5): o neon tem razão, o texto não muda nesse ponto; previsão corrigida.

## Respostas ao sonnet2

| | Objeção | Resposta | Prova |
|---|---|---|---|
| A | n32: `await null` ganha um teste | **Aceita**, no v18 | Como acima |
| B | fe80: `'b.dart?'` recusado em `lib/` e aceito em `test/` | **Recusada** | As duas VMs fazem exatamente isso |
| C | js116: o erro engolido no `catch`, ou trocado por outro, ainda completa numa microtarefa | **Aceita**, e corrigida pelo desenho novo | A VM imprime `m` e depois `g`. Com o JavaScript editado à mão, o nosso também. O dart2js e o dartdevc dão a ordem contrária (o caso 598 já tem o cabeçalho) |

# Código: do v18 para o v19

A diferença inteira entre os dois conjuntos aplicados, com contexto.

~~~~diff
--- /dev/null
@@ -0,0 +1,118 @@
+// The type of `await x` keeps the `?` of a future type: `Object?` for a
+// `FutureOr<Object>?`, which waits for a `Future<Object?>`, and `int?` for a
+// `Future<int>?`, whose value may be `null`.
+import 'dart:async';
+
+Future<void> object(FutureOr<Object>? x) async {
+  final r = await x;
+  print('${r is Future} $r');
+}
+
+Future<void> numbers(Future<int>? a, FutureOr<int>? b) async {
+  print('${await a} ${await b}');
+  print('${(await a) ?? 5} ${(await b) ?? 6}');
+  print('${(await a)?.isEven} ${(await b)?.isEven}');
+  print(switch (await a) { null => 'none', _ => 'some' });
+  try {
+    print((await a)! + 1);
+  } catch (_) {
+    print('no value');
+  }
+  try {
+    print((await b)! + 1);
+  } catch (_) {
+    print('no value');
+  }
+}
+
+Future<void> texts(
+    Future<String>? s, Future<bool>? t, Future<List<int>>? l) async {
+  print('${await s} ${(await s)?.length} ${await t} ${(await l)?.length}');
+  final x = await s;
+  print(x == null ? 'none' : x + x);
+}
+
+Future<void>
+    variables<X extends Future<int>?, Y extends FutureOr<Object>?, Z extends Y>(
+        X x, Y y, Z z) async {
+  final a = await x, b = await y, c = await z;
+  print('$a ${a == null} ${b is Future} $b ${c is Future} $c');
+}
+
+Future<void> variable<X extends FutureOr<Object>>(X? x) async {
+  final a = await x;
+  print('${a is Future} $a');
+}
+
+class Both implements Future<Object> {
+  final Future<Object> inner;
+  Both(this.inner);
+  @override
+  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
+  @override
+  Future<R> then<R>(FutureOr<R> Function(Object) onValue,
+          {Function? onError}) =>
+      inner.then(onValue, onError: onError);
+}
+
+class Kind {}
+
+class BothOfKind extends Both implements Kind {
+  BothOfKind(super.inner);
+}
+
+// The promotion is no future type: the type of the value is that of the bound.
+Future<void> promoted<X extends FutureOr<Object>>(X x) async {
+  if (x is Kind) {
+    final a = await x;
+    print('${a is Future} ${a is Kind} ${a is Kind ? '' : a}');
+  }
+}
+
+class Whole implements Future<int> {
+  @override
+  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
+  @override
+  Future<R> then<R>(FutureOr<R> Function(int) onValue, {Function? onError}) =>
+      Future.value(12).then(onValue, onError: onError);
+}
+
+Future<void> bounded<X extends Whole?>(X x) async {
+  try {
+    print((await x)! + 1);
+  } catch (_) {
+    print('no value');
+  }
+}
+
+Future<void> nested(FutureOr<FutureOr<Object>?> x, FutureOr<Object?> y) async {
+  final a = await x, b = await y;
+  print('${a is Future} ${b is Future}');
+}
+
+Future<void> main() async {
+  await object(Future<Object?>.value(1));
+  await object(Future<Object?>.value(null));
+  await object(Future<Object>.value(2));
+  await object(Future<int?>.value(3));
+  await object(Both(Future.value(4)));
+  await object(null);
+  await object(5);
+  await numbers(null, null);
+  await numbers(Future.value(1), Future.value(2));
+  await numbers(Future.value(1), 3);
+  await texts(null, null, null);
+  await texts(Future.value('a'), Future.value(true), Future.value([1]));
+  await variables<Future<int>?, FutureOr<Object>?, Future<Object?>?>(
+      null, null, Future<Object?>.value(6));
+  await variables<Future<int>, FutureOr<Object>?, FutureOr<Object>>(
+      Future.value(7), Future<Object?>.value(8), Future<Object>.value(9));
+  await variable<FutureOr<Object>>(Future<Object>.value(10));
+  await variable<Object>(null);
+  await promoted<FutureOr<Object>>(BothOfKind(Future.value(11)));
+  await promoted<BothOfKind>(BothOfKind(Future.value(11)));
+  await promoted<Object>(Kind());
+  await bounded<Whole?>(null);
+  await bounded<Whole>(Whole());
+  await nested(Future<Object?>.value(1), Future<Object?>.value(1));
+}
--- /dev/null
@@ -0,0 +1,70 @@
+// JS116. The error that `then` of a `Future` written by the program throws is an
+// object like any other: thrown again by another `async` function that has not
+// suspended, it completes the future of that one in a microtask.
+import 'dart:async';
+
+class Throwing implements Future<int> {
+  final Object error;
+  Throwing(this.error);
+
+  Future<R> then<R>(FutureOr<R> Function(int) onValue, {Function? onError}) {
+    if (error == 'of JavaScript') {
+      // On the web, an error of the JavaScript engine.
+      dynamic nothing;
+      nothing.missing();
+    }
+    throw error;
+  }
+
+  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
+}
+
+late Object kept;
+late StackTrace trace;
+
+Future<void> again() async => throw kept;
+Future<void> withItsTrace() async => Error.throwWithStackTrace(kept, trace);
+
+Future<void> keep(Object error) async {
+  try {
+    await Throwing(error);
+  } catch (e, s) {
+    kept = e;
+    trace = s;
+  }
+}
+
+Future<void> inside(Object error) async {
+  try {
+    await Throwing(error);
+  } catch (e, s) {
+    kept = e;
+    trace = s;
+    watch('inside, again', again);
+    watch('inside, with its trace', withItsTrace);
+  }
+}
+
+String kind(Object e) => switch (e) {
+      String() => e,
+      NoSuchMethodError() => 'NoSuchMethodError',
+      _ => 'another error',
+    };
+
+void watch(String name, Future<void> Function() body) {
+  runZonedGuarded(() {
+    body();
+    print('$name: after the call');
+  }, (e, s) => print('$name: zone: ${kind(e)}'));
+}
+
+Future<void> main() async {
+  for (final error in ['text', StateError('state'), 'of JavaScript']) {
+    await keep(error);
+    watch('again', again);
+    watch('with its trace', withItsTrace);
+    await Future<void>.delayed(Duration.zero);
+    await inside(error);
+    await Future<void>.delayed(Duration.zero);
+  }
+}
--- /dev/null
@@ -0,0 +1,30 @@
+// `x is int?` keeps its promotion through a later `is!`, and a null check also
+// removes the `?` of the promoted bound.
+Type k<S>(S x) => S;
+void s<T>(T? x) {
+  if (x is int?) {
+    if (x is! String) { int? i = x; print(i); print(k(x)); }
+    if (x is String) {} else { int? i = x; print(i); }
+    if (x is! Null) { T t = x; int? i = x; print([t, i]); }
+  }
+}
+void t<T>(T x) {
+  if (x is int?) {
+    int? i = x;
+    print(i);
+    if (x != null) { int j = x; print(j); print(k(x)); }
+    if (x case final y?) { int j = y; print(j); }
+    print(x?.isEven);
+    print(switch (x) { null => 0, int z => z });
+    if (x is! String) { int? j = x; print(j); }
+    print(x! + 1);
+  }
+}
+void u<T extends Object?>(T x) {
+  if (x is List<T>?) { print([...?x].length); for (final e in x ?? <T>[]) { print(e); } }
+  if (x is Null) { if (x != null) { print('never'); } else { print('null'); } }
+}
+void main() {
+  s<num>(1); t<num?>(1); t<Object>(2); u<Object?>([1]); u<Object?>(null);
+  try { t<num?>(null); } catch (e) { print(e is TypeError); }
+}
--- /dev/null
@@ -0,0 +1,6 @@
+import 'dart:async' as a;
+bool f(Object? x) => x is a.FutureOr;
+bool g(Object? x) => x is a.FutureOr<dynamic>;
+void main() {
+  print('${f(1)} ${f(null)} ${g('hi')}');
+}
--- corpus/js/598_await_of_a_future_whose_then_throws.dart
@@ -1,22 +1,23 @@
 // ddc-wrong: dartdevc 3.6.2 completes with the errors of `then` in a microtask; the VM does not.
 //
 // JS116. What `then` of a `Future` written by the program throws leaves the
 // function through the `await`. The function has already suspended, so its
 // own future completes with the error at once, not in a later microtask: with
 // nobody listening yet, the zone receives it before the caller goes on.
 import 'dart:async';
 
 class Throwing implements Future<String> {
-  Future<R> then<R>(FutureOr<R> Function(String) onValue, {Function? onError}) =>
+  Future<R> then<R>(FutureOr<R> Function(String) onValue,
+          {Function? onError}) =>
       throw 'from then';
 
   dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
 }
 
 Future<void> plain(Future<String> f) async {
   await f;
   print('not reached');
 }
 
 Future<void> caught(Future<String> f) async {
   try {
@@ -27,30 +28,51 @@ Future<void> caught(Future<String> f) async {
   }
 }
 
 Future<void> again(Future<String> f) async {
   try {
     await f;
   } catch (e) {
     print('again: $e');
     rethrow;
   }
 }
 
+Future<void> replaced(Future<String> f) async {
+  try {
+    await f;
+  } catch (e) {
+    throw 'instead of: $e';
+  }
+}
+
+Future<int> swallowed(Future<String> f) async {
+  try {
+    await f;
+  } catch (e) {
+    print('swallowed: $e');
+  }
+  return 1;
+}
+
 Future<void> before() async => throw 'before any await';
 
 Future<void> main() async {
   await caught(Throwing());
-  for (final body in [plain, again]) {
+  for (final body in [plain, again, replaced]) {
     runZonedGuarded(() {
       body(Throwing());
       print('after the call');
     }, (e, s) => print('zone: $e'));
     await Future<void>.delayed(Duration.zero);
   }
+  final result = swallowed(Throwing());
+  scheduleMicrotask(() => print('a microtask of before'));
+  result.then((v) => print('value: $v'));
+  await Future<void>.delayed(Duration.zero);
   runZonedGuarded(() {
     before();
     print('after the call');
   }, (e, s) => print('zone: $e'));
   await Future<void>.delayed(Duration.zero);
   print('end');
 }
--- crates/elements/src/load.rs
@@ -1983,29 +1983,29 @@ fn file_uri(canonical: &Path, package_config: &PackageConfig) -> String {
     if package_config.libraries_by_uri {
         plain_file_uri(&crate::config::without_verbatim(canonical.to_path_buf()))
     } else {
         canonical_file_uri(canonical, package_config)
     }
 }
 
 /// Resolves `rel` (without a scheme) against `base` (`package:x/a/b.dart`)
 /// with text only, like `Uri.resolve`: `..` stops at the package's root (`../b.dart`
 /// in `package:x/a.dart` is `package:x/b.dart`), so that no path reaches a file
 /// outside `lib/`. `None` if `rel` has a scheme.
 pub fn resolve_relative_to_package(base: &str, rel: &str) -> Option<String> {
+    let (rel, tail) = split_tail(rel);
     if rel.contains(':') || rel.starts_with("//") {
         return None;
     }
     let body_node = base.strip_prefix("package:")?;
-    let (rel, tail) = split_tail(rel);
     if rel.is_empty() {
         return Some(format!("{}{tail}", split_tail(base).0));
     }
     let (package, rest) = body_node.split_once('/')?;
     let mut segs: Vec<&str> = rest.split('/').collect();
     segs.pop(); // the base file
     // `/x.dart` in a `package:` library: the package root (the VM and the
     // 3.6.2 analyzer resolve `package:p/src/a.dart` + `/x.dart` as
     // `package:p/x.dart`; checked with `dart run` and `dart analyze`).
     if rel.starts_with('/') {
         segs.clear();
     }
--- crates/elements/tests/unit_tests.rs
@@ -935,36 +935,38 @@ fn package_addresses_as_the_official_tools_read_them() {
                 assert!(!found(&format!("import '{address}';\n")), "{address}");
                 assert!(!found(&format!("export '{address}';\n")), "{address}");
             }
             // The official compiler finds no file here, and `dart analyze` does.
             let relative = if folder == "test" { "../lib" } else { ".." };
             for address in [
                 "package:p3/c.dart?q",
                 "package:p3/c.dart/",
                 "package:/p3/c.dart",
                 "package:p3/../p3/c.dart",
                 &format!("{relative}/c.dart?q"),
                 &format!("{relative}/c.dart?q/../x"),
+                &format!("{relative}/c.dart?x:y"),
                 &format!("{relative}/c.dart/"),
             ] {
                 let directive = format!("import '{address}';\n");
                 assert_eq!(found(&directive), !by_uri, "{address}");
             }
         }
     }
     // The part, its `part of` and a relative address with a fragment.
     fs::write(proj.join("lib/l.dart"), "part 'Package:p3/q.dart';\n").unwrap();
     fs::write(proj.join("lib/q.dart"), "part of 'PACKAGE:%703/l.dart';\n").unwrap();
     fs::write(proj.join("lib/r.dart"), "import 'c.dart#f';\n").unwrap();
-    for (entry, errors) in [("lib/l.dart", 0), ("lib/r.dart", 1)] {
+    fs::write(proj.join("lib/s.dart"), "import 'c.dart#x:y';\n").unwrap();
+    for (entry, errors) in [("lib/l.dart", 0), ("lib/r.dart", 1), ("lib/s.dart", 1)] {
         let mut names = Interner::new();
         let (_, found) = dartforge_elements::load::load_lenient(
             &proj.join(entry),
             &sdk,
             Some(&config),
             &mut names,
         );
         assert_eq!(found.len(), errors, "{entry}: {found:?}");
     }
 }
 
 /// The address of a library of the SDK is read as `Uri.parse` does too. Only `dart
--- crates/emit_js/src/accessor_inline.rs
@@ -741,26 +741,27 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             return None;
         }
         // The body reads the receiver again after a getter that may assign the
         // variable that holds it.
         if g.this_after_code && !matches!(recv.code.as_str(), "this" | "t$this") {
             return None;
         }
         let name = self.ctx.program.function(fid).name;
         if !single_target(self.ctx, recv_ty, m.class, &[name]) {
             return None;
         }
         let this_ty = self.ctx.as_super(&recv_ty.non_null(), m.class)?;
-        let (js, got) =
-            self.in_body_of(g.unit, m.class, |s| s.inline_expr(g.expr, recv, &this_ty))?;
+        let (js, got) = self.in_body_of(g.unit, fid, m.class, |s| {
+            s.inline_expr(g.expr, recv, &this_ty)
+        })?;
         self.fits_unchecked(fid, &got, ty).then(|| (js, ty.clone()))
     }
 
     /// `recv.name = v` through a setter, written in place when it is trivial
     /// and the only target.
     pub(crate) fn inline_setter(
         &mut self,
         recv: &Js,
         recv_ty: &Ty,
         name: &str,
         v: &Js,
     ) -> Option<Js> {
@@ -787,25 +788,25 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         {
             return why("covariant parameter", name);
         }
         let names: Vec<SymbolId> = [self.ctx.sym(&format!("{name}_=")), self.ctx.sym(name)]
             .into_iter()
             .flatten()
             .collect();
         if names.len() != 2 || !single_target(self.ctx, recv_ty, m.class, &names) {
             return why("not the single target", name);
         }
         let this_ty = self.ctx.as_super(&recv_ty.non_null(), m.class)?;
         let param_ty = self.ctx.member_ty(&m);
-        self.in_body_of(s.unit, m.class, |e| {
+        self.in_body_of(s.unit, fid, m.class, |e| {
             let ast = &e.ctx.program.unit(e.unit).ast;
             let (chain, chain_ty, field) = match &ast.expr(s.target).kind {
                 ExprKind::Identifier(n) => (recv.clone(), this_ty.clone(), n.sym),
                 ExprKind::Property {
                     target,
                     name: written,
                     ..
                 } => {
                     let (target, field) = (*target, written.sym);
                     let Some((j, t)) = e.inline_stable_chain(target, recv, &this_ty) else {
                         return why("chain", name);
                     };
@@ -855,39 +856,41 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             return None;
         };
         if !accessors_on(self.ctx) || !pure_receiver(recv) || self.ctx.is_js_member_kind(&m.kind) {
             return None;
         }
         if !has_empty_body(self.ctx, fid) {
             return None;
         }
         let name = self.ctx.program.function(fid).name;
         single_target(self.ctx, recv_ty, m.class, &[name]).then(|| Js::prim("void 0"))
     }
 
-    /// Runs `f` with the body of a member of `class` in `unit` as the source of
-    /// names: private names are that library's.
+    /// Runs `f` with the body of the member `fid` of `class` in `unit` as the source
+    /// of names, where private names are that library's, and with the checks of `fid`.
     fn in_body_of<R>(
         &mut self,
         unit: UnitId,
+        fid: FunctionElementId,
         class: ClassId,
         f: impl FnOnce(&mut Self) -> Option<R>,
     ) -> Option<R> {
-        let saved = (self.unit, self.lib);
+        let saved = (self.unit, self.lib, self.checks);
         self.unit = unit;
         self.lib = self.ctx.lib_of_class(class);
+        self.checks = crate::checks::Checks::of_function(self.ctx, fid);
         self.inline_depth += 1;
         let r = f(self);
         self.inline_depth -= 1;
-        (self.unit, self.lib) = saved;
+        (self.unit, self.lib, self.checks) = saved;
         r
     }
 
     /// The receiver chain of an inlined setter: reads of stable fields only.
     fn inline_stable_chain(&mut self, e: ExprId, recv: &Js, this_ty: &Ty) -> Option<(Js, Ty)> {
         let ast = &self.ctx.program.unit(self.unit).ast;
         let (target, name) = match &ast.expr(e).kind {
             ExprKind::Parenthesized(x) => return self.inline_stable_chain(*x, recv, this_ty),
             ExprKind::This => return Some((recv.clone(), this_ty.clone())),
             ExprKind::Identifier(n) => (None, n.sym),
             ExprKind::Property {
                 target,
--- crates/emit_js/src/async_machine.rs
@@ -38,29 +38,33 @@ use oxc_ast_visit::{Visit, walk};
 use oxc_semantic::Scoping;
 use oxc_span::{GetSpan, Span};
 use oxc_syntax::operator::{LogicalOperator, UnaryOperator};
 use oxc_syntax::scope::ScopeFlags;
 use oxc_syntax::symbol::SymbolId;
 use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
 
 /// Why the generator stays (diagnostics: `DARTFORGE_JSPROD_ASYNC_MACHINE_DEBUG=1`).
 type Refusal = &'static str;
 
 /// The text that replaces the generator, from the completer to the
 /// `_asyncStartSync` (the caller writes the head and the prologue).
+///
+/// `user_futures`: each `await` hands over the completer, which only the `await` of
+/// a future written by the program reads (`_awaitUserFuture`, `sdk_patches`).
 pub(crate) fn lower_async(
     body: &str,
     rti: &str,
     outer_text: &str,
     mutable_free: &HashSet<String>,
+    user_futures: bool,
 ) -> Result<String, Refusal> {
     let src = format!("(function*() {{\n{body}}})");
     let allocator = oxc_allocator::Allocator::default();
     let parsed = oxc_parser::Parser::new(&allocator, &src, oxc_span::SourceType::cjs()).parse();
     if !parsed.diagnostics.is_empty() {
         return Err("parse");
     }
     let Some(Statement::ExpressionStatement(es)) = parsed.program.body.first() else {
         return Err("shape");
     };
     let mut callee = &es.expression;
     while let Expression::ParenthesizedExpression(p) = callee {
@@ -121,24 +125,25 @@ pub(crate) fn lower_async(
         handler: 0,
         top_handler: 0,
         finallies: Vec::new(),
         targets: Vec::new(),
         targets_floor: 0,
         in_finally_body: 0,
         pending_labels: Vec::new(),
         temp_pool: Vec::new(),
         temps_taken: Vec::new(),
         loop_depth: 0,
         inline_returns: Vec::new(),
         try_starts: Vec::new(),
+        user_futures,
     };
     // Bindings of the blocks that need states, with their renames, before
     // anything is rendered (a closure may name a binding declared later).
     lw.has_try = lw.plan(&fbody.statements, 0)?;
     lw.try_starts.sort_unstable();
     if lw.has_try {
         lw.top_handler = lw.state();
         lw.handler = lw.top_handler;
     }
     lw.out.push_str("case 0:\n");
     for s in &fbody.statements {
         lw.stmt(s)?;
@@ -345,24 +350,26 @@ struct Lower<'s> {
     /// Jumps from a `finally` body must stay inside it (`t$next` would keep
     /// a stale continuation).
     targets_floor: usize,
     in_finally_body: u32,
     pending_labels: Vec<String>,
     temp_pool: Vec<String>,
     temps_taken: Vec<String>,
     loop_depth: u32,
     /// The inlined IIFEs being lowered, innermost last: their `return`.
     inline_returns: Vec<InlineReturn>,
     /// Starts of the `try`s that need states, sorted.
     try_starts: Vec<u32>,
+    /// [`lower_async`].
+    user_futures: bool,
 }
 
 /// Where the `return` of an inlined IIFE goes.
 struct InlineReturn {
     result: String,
     end: u32,
     fdepth: usize,
     finally_level: u32,
 }
 
 impl Lower<'_> {
     fn text(&self, span: Span) -> &str {
@@ -1258,26 +1265,31 @@ impl Lower<'_> {
             Expression::YieldExpression(y) if y.delegate => {
                 let Some(body) = y.argument.as_ref().and_then(inline_iife) else {
                     return Err("yield*");
                 };
                 self.inline(body)?
             }
             Expression::YieldExpression(y) => {
                 let v = match &y.argument {
                     Some(a) => self.expr(a)?,
                     None => "void 0".into(),
                 };
                 let k = self.state();
+                let completer = if self.user_futures {
+                    ", t$completer"
+                } else {
+                    ""
+                };
                 self.emit(&format!(
-                    "t$goto = {k}; return async._asyncAwait({v}, t$body);"
+                    "t$goto = {k}; return async._asyncAwait({v}, t$body{completer});"
                 ));
                 self.reachable = false;
                 self.label(k);
                 "t$res".into()
             }
             Expression::SequenceExpression(sq) => {
                 let n = sq.expressions.len();
                 let mut last = String::new();
                 for (i, x) in sq.expressions.iter().enumerate() {
                     let v = self.expr(x)?;
                     if i + 1 == n {
                         last = v;
@@ -1858,25 +1870,41 @@ impl<'a> Visit<'a> for Render<'_, '_> {
         self.local_finally -= 1;
         if let Some(f) = &it.finalizer {
             self.visit_block_statement(f);
         }
     }
 }
 
 #[cfg(test)]
 mod tests {
     use super::*;
 
     fn lower(body: &str) -> Result<String, Refusal> {
-        lower_async(body, "|n", "function f(i) {", &HashSet::default())
+        lower_async(body, "|n", "function f(i) {", &HashSet::default(), false)
+    }
+
+    #[test]
+    fn an_await_hands_over_the_completer_when_the_program_writes_futures() {
+        let out = lower_async(
+            "return (yield L$m.leaf(i));\n",
+            "|n",
+            "function f(i) {",
+            &HashSet::default(),
+            true,
+        )
+        .unwrap();
+        assert!(
+            out.contains("return async._asyncAwait(L$m.leaf(i), t$body, t$completer);"),
+            "{out}"
+        );
     }
 
     #[test]
     fn straight_awaits_need_no_loop() {
         let out = lower(
             "let a = (yield L$m.leaf(i));\nlet b = (yield L$m.leaf(i + 1));\nreturn a + b;\n",
         )
         .unwrap();
         assert!(out.contains("switch (t$goto) {\ncase 0:\n"), "{out}");
         assert!(!out.contains("while (true)"), "{out}");
         assert!(
             out.contains("t$goto = 1; return async._asyncAwait(L$m.leaf(i), t$body);"),
--- crates/emit_js/src/body.rs
@@ -1887,25 +1887,35 @@ return async._asyncStartSync(t$body, t$completer);\n}}"
                 {
                     // Locals of the enclosing functions a closure here may
                     // share: a value read from one before an `await` is kept.
                     // Its own parameters change only in its body.
                     let own = head_parameters(head);
                     let mutable_free: HashSet<String> = self
                         .scopes
                         .iter()
                         .flat_map(|s| s.values().map(|l| l.js.clone()))
                         .filter(|n| !own.contains(&n.as_str()))
                         .collect();
                     let outer = format!("{head}\n{prologue}");
-                    match crate::async_machine::lower_async(body, &rti, &outer, &mutable_free) {
+                    let user_futures = match (self.ctx.filter, self.ctx.core.future_class) {
+                        (Some(f), Some(future)) => f.user_futures(future),
+                        _ => true,
+                    };
+                    match crate::async_machine::lower_async(
+                        body,
+                        &rti,
+                        &outer,
+                        &mutable_free,
+                        user_futures,
+                    ) {
                         Ok(lowered) => return format!("{head}\n{prologue}{lowered}}}"),
                         Err(why) => {
                             if dartforge_elements::env_switch!(
                                 "DARTFORGE_JSPROD_ASYNC_MACHINE_DEBUG"
                             )
                             .is_some()
                             {
                                 eprintln!("async machine: generator kept ({why}): {head}");
                             }
                         }
                     }
                 }
--- crates/emit_js/src/call_inline.rs
@@ -545,33 +545,34 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             body.guards.iter().all(|g| fits(self, g.0, &bool_ty)) && fits(self, body.result, &ret);
         (self.unit, self.lib) = saved;
         if !typed {
             return why("implicit cast", self.ctx, fid);
         }
         let mut late = vec![false; params.len()];
         let mut called = false;
         for e in body.guards.iter().map(|g| g.0).chain([body.result]) {
             reads_after_call(self.ctx, body.unit, params, e, &mut called, &mut late);
         }
         // Every `None` of `plain_arguments` comes before it emits anything.
         let (mut effects, values) = self.plain_arguments(fid, params, arguments, &late)?;
-        // The body is the function's: its library, no class, no extension.
-        let saved = (self.unit, self.lib);
+        // The body is the function's: its library, its checks, no class, no extension.
+        let saved = (self.unit, self.lib, self.checks);
         let saved_scope = (
             self.class.take(),
             self.extension_this.take(),
             self.current_extension.take(),
         );
         self.unit = body.unit;
         self.lib = self.ctx.program.function(fid).library;
+        self.checks = crate::checks::Checks::of_function(self.ctx, fid);
         self.inline_depth += 1;
         self.push_scope();
         // Every value is a literal, a temporary or a read without effect.
         let pure_mark = self.inline_pure.len();
         for (p, (js, ty)) in params.iter().zip(values) {
             let name = p.name.expect("named parameter");
             self.inline_pure.push(js.clone());
             self.declare_js(name.sym, js, ty);
         }
         let (result, _) = self.emit_expr(body.result, Some(&ret));
         let guarded = !body.guards.is_empty();
         // After a guard, the result is an operand of `&&` or `||`: anything
@@ -592,25 +593,25 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             };
             code = match (lit, code.as_str()) {
                 (false, "true") => format!("!({})", cjs.code),
                 (true, "false") => format!("({})", cjs.code),
                 (false, _) => format!("!({}) && {tail}", cjs.code),
                 (true, _) => format!("({}) || {tail}", cjs.code),
             };
             paren = true;
         }
         self.pop_scope();
         self.inline_pure.truncate(pure_mark);
         self.inline_depth -= 1;
-        (self.unit, self.lib) = saved;
+        (self.unit, self.lib, self.checks) = saved;
         (self.class, self.extension_this, self.current_extension) = saved_scope;
         if !guarded {
             if effects.is_empty() {
                 return Some((result, ret));
             }
             code = result.into_at(P_ASSIGN);
         }
         effects.push(code);
         Some((Js::prim(format!("({})", effects.join(", "))), ret))
     }
 
     /// `a === b || f(a, b)` for a top-level function whose first statement
--- crates/emit_js/src/filter.rs
@@ -123,24 +123,29 @@ pub trait Liveness {
     }
     /// The program's `assert`s are emitted (the production profile turns them
     /// off by default, like `dart2js`).
     fn keep_asserts(&self) -> bool {
         true
     }
     /// No object of class `c` or of a subtype of it exists in the closed world:
     /// `x is C` is false. Only for classes of the program (not of the SDK, whose
     /// native objects the browser creates).
     fn never_instantiated(&self, _c: dartforge_elements::model::ClassId) -> bool {
         false
     }
+    /// A future written by the program may exist: an object of a class of the
+    /// program below `future` (`Future`). Without a filter, always.
+    fn user_futures(&self, _future: ClassId) -> bool {
+        true
+    }
     /// Marks where the statements of each class, top-level function and
     /// variable start (`//@dartforge:c12`, `f34`, `v5`; `r` for what belongs to
     /// the library), so that the production profile groups them by unit of
     /// the file in parts (`docs/JS-PRODUCAO-TAMANHO.md` §24). Only when the
     /// program has a deferred import.
     fn unit_markers(&self) -> bool {
         false
     }
     /// The filter folds conditions as the world does, the literal ones included
     /// (`dartforge_world::impact::constant_condition`): a filter that only marks
     /// everything live emits what no filter does.
     fn folds_conditions(&self) -> bool {
--- crates/emit_js/src/lib.rs
@@ -1557,36 +1557,43 @@ pub fn patch_dart_sdk(text: &str) -> std::borrow::Cow<'_, str> {
         // JS116: the continuation of an `await` on a future written by the
         // user takes the type argument of that future, and the error that its
         // `then` throws completes the function at once, or goes to the zone when
         // the function has ended (see `sdk_patches`).
         // The development output calls these helpers, those of dart2js, and
         // not the `async.async` of DDC.
         (
             r#"    object.then(dart_rti._Universe.eval(dart_rti._theUniverse(), "@", true), thenCallback, {onError: errorCallback});
 "#,
             r#"    try {
       object.then(dart_rti._Universe.eval(dart_rti._theUniverse(), "@", true), dart.fn(value => thenCallback(value), dart_rti.evalInInstance(object, "@(Future.T)")), {onError: errorCallback});
     } catch (e) {
-      Object(e).$fromThen = true;
+      if (completer != null) completer.isSync = true;
       throw e;
     }
 "#,
         ),
         (
             "async._asyncRethrow = function _asyncRethrow(object, completer) {\n",
             r#"async._asyncRethrow = function _asyncRethrow(object, completer) {
   if (completer.isCompleted) completer = async._makeAsyncAwaitCompleter(dart_rti._Universe.eval(dart_rti._theUniverse(), "@", true));
-  else if (Object(object).$fromThen === true) completer.isSync = true;
 "#,
         ),
+        (
+            "async._asyncAwait = function _asyncAwait(object, bodyFunction, completer) {\n  async._awaitOnObject(object, bodyFunction);\n",
+            "async._asyncAwait = function _asyncAwait(object, bodyFunction, completer) {\n  async._awaitOnObject(object, bodyFunction, completer);\n",
+        ),
+        (
+            "async._awaitOnObject = function _awaitOnObject(object, bodyFunction) {\n",
+            "async._awaitOnObject = function _awaitOnObject(object, bodyFunction, completer) {\n",
+        ),
     ];
     let mut out = std::borrow::Cow::Borrowed(text);
     for (old, new) in EDITS {
         if out.contains(old) {
             out = std::borrow::Cow::Owned(out.replacen(old, new, 1));
         }
     }
     out
 }
 
 /// Path of the `dart_sdk.js` generated by `scripts/generate-dart-sdk.ps1`: the
 /// distribution's (`dartforge_elements::distribution`), otherwise the repository's.
--- crates/emit_js/src/own_sdk.rs
@@ -2261,24 +2261,42 @@ pub fn js_statement(e: &mut FnEmitter, x: ExprId) -> Option<String> {
         return None;
     };
     let starts = match lit.parts.first() {
         Some(StringPart::Text(t)) => t.to_string_lossy().trim_start().starts_with("throw "),
         _ => false,
     };
     if !starts {
         return None;
     }
     js_text(e, arguments)
 }
 
+/// The top-level function `f` takes `count` type arguments, without bounds to check,
+/// and nothing else.
+fn takes_only_types(ctx: &Ctx, f: FunctionElementId, count: usize) -> bool {
+    let function = ctx.program.function(f);
+    let FunctionRef::Function { unit, function: of } = function.node else {
+        return false;
+    };
+    let node = ctx.program.unit(unit).ast.function(of);
+    function.class.is_none()
+        && function.extension.is_none()
+        && !function.external
+        && function.patched_by.is_none()
+        && !no_reify_generic_fn(ctx, f)
+        && node.type_params.len() == count
+        && node.type_params.iter().all(|p| p.bound.is_none())
+        && (node.parameters.as_ref()).is_some_and(|parameters| parameters.is_empty())
+}
+
 /// The top-level function called by `callee(...)` (`f` or `prefix.f`).
 pub(crate) fn called_function(e: &FnEmitter, callee: ExprId) -> Option<FunctionElementId> {
     match &e.expr(callee).kind {
         ExprKind::Identifier(id) => match e.ident_target(id.sym, callee) {
             crate::expr::IdentTarget::Element(Element::Function(f)) => Some(f),
             _ => None,
         },
         ExprKind::Property { target, name, .. } => {
             let ExprKind::Identifier(id) = &e.expr(*target).kind else {
                 return None;
             };
             let crate::expr::IdentTarget::Prefix(pf) = e.ident_target(id.sym, *target) else {
@@ -2522,44 +2540,45 @@ pub fn emit_intrinsic(
             Some((js, ty))
         }
         Intrinsic::ExtractTypeArguments => {
             let t = e.resolve_type(*args.type_args.first()?);
             let Ty::Iface { class, .. } = t else {
                 return None;
             };
             let params: Vec<String> = e.ctx.class_params[class.0 as usize]
                 .iter()
                 .map(|p| p.name.clone())
                 .collect();
             let (inst, _) = e.emit_expr(*pos.first()?, None);
-            // A function named in the source takes its type arguments first: the
-            // call is direct, without its type and the dynamic calls.
+            // A known function that takes only these type arguments: the call is
+            // direct, without its type and the dynamic calls.
             let callee = *pos.get(1)?;
-            let named = matches!(e.expr(callee).kind, ExprKind::Identifier(_));
-            let f = if named {
+            let direct = called_function(e, callee)
+                .is_some_and(|f| takes_only_types(e.ctx, f, params.len()));
+            let f = if direct {
                 foreign_arg(e, callee)
             } else {
                 e.emit_expr(callee, None).0
             };
             let tmp = e.temp();
             let extracted: Vec<String> = params
                 .iter()
                 .map(|p| {
                     format!(
                         "dart_rti.evalInInstance({tmp}, {})",
                         js::string_literal(&e.ctx.type_var_key(class, p))
                     )
                 })
                 .collect();
-            let call = if named {
+            let call = if direct {
                 format!("{}({})", f.code, extracted.join(", "))
             } else {
                 format!("dart.dgcall({}, [{}], [])", f.code, extracted.join(", "))
             };
             Some((
                 Js::prim(format!("({tmp} = {}, {call})", inst.code)),
                 Ty::Dynamic,
             ))
         }
         Intrinsic::Spread => {
             let a = foreign_arg(e, *pos.first()?);
             Some((Js::prim(format!("...{}", a.at(P_PRIMARY))), Ty::Dynamic))
--- crates/emit_js/src/sdk_patches.rs
@@ -1454,72 +1454,86 @@ void _startMicrotaskLoop() {
     // JS116. The continuation of an `await` received by the `then` of a future
     // written by the user takes the type argument of that future, as on the VM
     // (`_SuspendState._awaitUserDefinedFuture`): `then` cannot cast it to
     // `Function(dynamic)` nor call it dynamically with a value of another
     // type. dart2js gives a `(dynamic) => void` and the ill-typed value goes on
     // (UP51). A library future already guarantees its value: its branch is
     // the same, and this one is a function of its own. It names the function of
     // `dart:_runtime`, which the emitter writes in place: the text of the one of
     // `dart:_internal` calls it, and nothing defines it. At `-O3` and `-O4`, which
     // drop the implicit checks, the value is not checked, as in dart2js.
     //
     // An error that `then` throws leaves the function through the `await`;
-    // on the VM the function has already suspended, so its future completes
-    // at once and not in a microtask (`_SuspendState._handleException`): the
-    // error carries the mark that `_asyncRethrow` reads. When `then` has already
-    // run the function to its end, and only then throws, its future has a result:
-    // the error goes to one that nobody listens to, which hands it to the zone.
+    // on the VM the function has already suspended, so from then on its future
+    // completes at once and not in a microtask (`_SuspendState._handleException`):
+    // the `await` takes the completer of the function, which the `async*` ones do
+    // not have. When `then` has already run the function to its end, and only then
+    // throws, its future has a result: the error goes to one that nobody listens
+    // to, which hands it to the zone.
     (
         None,
         "_internal/js_dev_runtime/patch/async_patch.dart",
         "    show JS, JS_RAW_EXCEPTION, JSExportName, RAW_DART_FUNCTION_REF;\n",
         "    show JS, JS_GET_FLAG, JS_RAW_EXCEPTION, JSExportName, RAW_DART_FUNCTION_REF, TYPE_REF;\n",
     ),
     (
         None,
         "_internal/js_dev_runtime/patch/async_patch.dart",
         "    object.then(thenCallback, onError: errorCallback);\n",
-        "    _awaitUserFuture(object, thenCallback, errorCallback);\n",
+        "    _awaitUserFuture(object, thenCallback, errorCallback, completer);\n",
+    ),
+    (
+        None,
+        "_internal/js_dev_runtime/patch/async_patch.dart",
+        "{\n  _awaitOnObject(object, bodyFunction);\n",
+        "{\n  _awaitOnObject(object, bodyFunction, completer);\n",
+    ),
+    (
+        None,
+        "_internal/js_dev_runtime/patch/async_patch.dart",
+        "}\n\n  _awaitOnObject(object, bodyFunction);\n",
+        "}\n\n  _awaitOnObject(object, bodyFunction, null);\n",
+    ),
+    (
+        None,
+        "_internal/js_dev_runtime/patch/async_patch.dart",
+        "void _awaitOnObject(Object? object, _WrappedAsyncBody bodyFunction) {\n",
+        "void _awaitOnObject(Object? object, _WrappedAsyncBody bodyFunction,\n    _AsyncAwaitCompleter? completer) {\n",
     ),
     (
         None,
         "_internal/js_dev_runtime/patch/async_patch.dart",
         "  completer.completeError(dart.getThrown(object)!, dart.stackTrace(object));\n",
-        r#"  if (completer.isCompleted) {
-    completer = _AsyncAwaitCompleter();
-  } else if (JS<bool>('!', 'Object(#).\$fromThen === true', object)) {
-    completer.isSync = true;
-  }
-  completer.completeError(dart.getThrown(object)!, dart.stackTrace(object));
-"#,
+        "  if (completer.isCompleted) completer = _AsyncAwaitCompleter();\n  completer.completeError(dart.getThrown(object)!, dart.stackTrace(object));\n",
     ),
     (
         None,
         "_internal/js_dev_runtime/patch/async_patch.dart",
         "typedef _WrappedAsyncBody = void Function(int errorCode, Object? result);\n",
         r#"typedef _WrappedAsyncBody = void Function(int errorCode, Object? result);
 
-/// `await` on a future that is not a [_Future].
-void _awaitUserFuture(Future object, Function next, Function onError) {
+/// `await` on a future that is not a [_Future], in the function of [completer].
+void _awaitUserFuture(Future object, Function next, Function onError,
+    _AsyncAwaitCompleter? completer) {
   try {
     object.then(
         unsafeCast(JS_GET_FLAG('OMIT_IMPLICIT_CHECKS')
             ? next
             : dart.fn(JS('', '(value) => #(value)', next),
                 dart.extractTypeArguments<Future>(object, _continuationType))),
         onError: onError);
   } catch (_) {
-    JS('', 'Object(#).\$fromThen = true', JS_RAW_EXCEPTION());
+    if (completer != null) completer.isSync = true;
     rethrow;
   }
 }
 
 /// The type of the function that continues an `await` on a `Future<T>`.
 Object? _continuationType<T>() => TYPE_REF<dynamic Function(T)>();
 "#,
     ),
     // In the root zone, `registerBinaryCallback` returns its callback: the
     // body of every `async` invocation was a `dart.fn` closure (with its
     // rti) around the protected step, made through `Zone.current`'s
     // getter. There the protected step itself is the body; another zone
--- crates/emit_js/tests/rejection/cfe_3_6_2.txt
@@ -6934,12 +6934,61 @@ void main() async {
   print([for (@k int y in l) y]);
   print({for (@c var y = 0; y < 1; y++) y: 1});
   await for (@k var y in Stream.value(1)) print(y);
   switch (c as Object) { case const (C.new): print(1); case const C(): print(2); }
 }
 === every 2 3 4 5
 void main() {
   print(_);
   _ = 1;
   _();
   for (_ in [1]) {}
 }
+=== every 13 14 15 16 17 18 19 20 21 22 23 24 25
+typedef Inv<X> = X Function(X);
+typedef Id<X> = X;
+typedef W = Inv<Never>;
+typedef WD = Inv<dynamic>;
+typedef Dyn = dynamic;
+class A<T extends Object? Function(int)> {}
+class B<T extends Object? Function(int) Function()> {}
+class R<T extends (Object? Function(int),)> {}
+class RN<T extends ({Object? Function(int) f})> {}
+class N<T extends Never Function(int)> {}
+class NF<T extends Never Function(int) Function()> {}
+class FC<T extends void Function(int)> {}
+A<Inv<Never>>? a;
+A<W>? a1;
+A<Id<Inv<Never>>>? a2;
+B<Inv<Never> Function()>? b;
+R<(Inv<Never>,)>? r;
+RN<({Inv<Never> f})>? rn;
+N<Inv>? n;
+N<Inv<dynamic>>? n1;
+N<WD>? n2;
+NF<Inv Function()>? nf;
+NF<Inv<dynamic> Function()>? nf1;
+List<B<Inv<Never> Function()>>? lb;
+FC<void Function(void Function(Dyn))>? c;
+void main() {}
+=== accepted
+import 'dart:async';
+typedef Id<X> = X;
+typedef Con<X> = void Function(X);
+class N<T extends num> {}
+class R<T extends (num,)> {}
+class RN<T extends ({num f})> {}
+class RR<T extends (num, List<num>)> {}
+class L<T extends List<num>> {}
+class F<T extends num Function()> {}
+class FC<T extends void Function(int)> {}
+class FF<T extends FutureOr<num>> {}
+N<dynamic>? n;
+R<(dynamic,)>? r;
+RN<({dynamic f})>? rn;
+RR<(dynamic, List<dynamic>)>? rr;
+L<List<Id<Object?>>>? l;
+F<dynamic Function()>? f;
+FC<Con<Never>>? c;
+FC<void Function(Never)>? c1;
+FF<FutureOr<dynamic>>? o;
+void main() {}
--- crates/emit_js_production/src/filter.rs
@@ -309,24 +309,32 @@ impl Liveness for Adapter<'_> {
     }
     fn folds_conditions(&self) -> bool {
         true
     }
     fn unit_markers(&self) -> bool {
         self.round.unit_markers
     }
     fn never_instantiated(&self, c: ClassId) -> bool {
         let class = self.program.class(c);
         !self.program.library(class.library).is_sdk
             && self.world.instantiated_subtypes(c).is_empty()
     }
+    fn user_futures(&self, future: ClassId) -> bool {
+        self.stub
+            || self
+                .world
+                .instantiated_subtypes(future)
+                .iter()
+                .any(|&k| !self.program.library(self.program.class(k).library).is_sdk)
+    }
     fn const_bool(
         &self,
         u: dartforge_elements::model::UnitId,
         x: dartforge_frontend::ast::ExprId,
     ) -> Option<bool> {
         self.constants?.bool_of(u, x)
     }
     fn named_key_of(&self, name: &str) -> Option<&str> {
         self.named_args?.map.get(name).map(String::as_str)
     }
     fn omit_implicit_checks(&self) -> bool {
         self.omit_implicit_checks
--- crates/types/src/bound_checks.rs
@@ -270,24 +270,45 @@ fn swap_top_and_bottom(v: &mut Verifier<'_>, t: TypeId, va: Variance_) -> TypeId
                 .iter()
                 .map(|&(n, x, r)| (n, swap_top_and_bottom(v, x, against), r))
                 .collect();
             v.table.intern(Type::Function {
                 type_params,
                 ret,
                 positional: positional.into_boxed_slice(),
                 optional: optional.into_boxed_slice(),
                 named: named.into_boxed_slice(),
                 nullable,
             })
         }
+        // The CFE goes into a record too (`ReplacementVisitor.visitRecordType`); the
+        // analyzer does not, and refuses `C<(dynamic,)>` where `(num,)` is the bound.
+        Type::Record {
+            positional,
+            named,
+            nullable,
+        } if v.table.for_compile => {
+            let positional: Vec<TypeId> = positional
+                .iter()
+                .map(|&x| swap_top_and_bottom(v, x, va))
+                .collect();
+            let named: Vec<(SymbolId, TypeId)> = named
+                .iter()
+                .map(|&(n, x)| (n, swap_top_and_bottom(v, x, va)))
+                .collect();
+            v.table.intern(Type::Record {
+                positional: positional.into_boxed_slice(),
+                named: named.into_boxed_slice(),
+                nullable,
+            })
+        }
         _ => t,
     }
 }
 
 /// `enum_instantiated_to_bounds_is_not_well_bounded`
 /// (`ErrorVerifier._checkForEnumInstantiatedToBoundsIsNotWellBounded`,
 /// `analyzer/lib/src/generated/error_verifier.dart:3239-3256`): the type
 /// argument of the `values` field (`List<E<instantiated to bounds>>`) goes
 /// through `isWellBounded(…, allowSuperBounded: true)`, which only checks the
 /// inverted one (`_isSuperBounded`: the regular result is discarded). At the
 /// enum name.
 pub fn enum_instantiated_to_bounds(
@@ -866,87 +887,228 @@ impl Verifier<'_> {
         &mut self,
         alias: dartforge_elements::model::TypedefId,
         typ: Span,
         args: &[ast::TypeId],
         super_allowed: bool,
         out: &mut Vec<Diagnostic>,
     ) {
         let el = Element::Typedef(alias);
         let Some((params, tgt)) = self.parameters(el) else {
             return;
         };
         let types = if args.is_empty() {
-            let typedefs = &self.outline.typedefs;
-            let aliases = |td: dartforge_elements::model::TypedefId| {
-                let d = typedefs.get(td.0 as usize)?;
-                Some((d.type_params.to_vec(), d.target_type))
-            };
-            crate::ops::default_types(&params, tgt, &aliases, self.table, self.core)
+            self.default_arguments(&params, tgt)
         } else if params.len() == args.len()
             && let Some(types) = args.iter().map(|&x| self.node_type(x)).collect()
         {
             types
         } else {
             return;
         };
         if let Some((t, parts)) = self.assemble(el, tgt, &params, types) {
             self.check_parts(t, parts, typ, args, super_allowed, out);
         }
     }
 
     /// [`swap_top_and_bottom`] of the type `t` written at `node`, whose names
     /// tell the aliases inside it that `t` lost without the display decoration.
     fn swap_written(&mut self, node: ast::TypeId, t: TypeId, va: Variance_) -> TypeId {
         let swapped = swap_top_and_bottom(self, t, va);
-        let a = self.ast();
-        let no = a.ty(node);
-        let TypeKind::Named { name, args } = &no.kind else {
-            return swapped;
-        };
         let whole = (va == Variance_::Contra && swapped == self.core.object_nullable)
             || (va != Variance_::Contra && swapped == self.core.never);
-        if args.is_empty() || whole || self.table.preserve_decoration {
+        if whole || self.table.preserve_decoration {
             return swapped;
         }
+        let no = self.ast().ty(node);
         let is_nullable = no.nullable;
-        let args = args.clone();
-        let Some(el) = self.element(name) else {
-            return swapped;
+        let result = match &no.kind {
+            TypeKind::Void => None,
+            TypeKind::Named { name, args } => {
+                let (name, args) = (name.clone(), args.clone());
+                self.swap_named(&name, &args, t, va)
+            }
+            TypeKind::Function {
+                return_type,
+                parameters,
+                ..
+            } => {
+                let ret = *return_type;
+                // The old form, `int f(int x)`, has no type of its own.
+                let parameters: Vec<_> = (parameters.iter())
+                    .map(|p| {
+                        let ty = p.ty.filter(|_| p.function_parameters.is_none());
+                        (p.kind, p.name.map(|n| n.sym), ty)
+                    })
+                    .collect();
+                self.swap_function(ret, &parameters, t, va)
+            }
+            TypeKind::Record { positional, named } => {
+                let positional = positional.clone();
+                let named: Vec<_> = named.iter().map(|(n, ty)| (n.sym, *ty)).collect();
+                self.swap_record(&positional, &named, t, va)
+            }
         };
+        match result {
+            Some(t) if is_nullable => crate::ops::nullable(t, self.table),
+            Some(t) => t,
+            None => swapped,
+        }
+    }
+
+    /// [`Self::swap_written`] where the type may have no node of its own.
+    fn swap_at(&mut self, node: Option<ast::TypeId>, t: TypeId, va: Variance_) -> TypeId {
+        match node {
+            Some(node) => self.swap_written(node, t, va),
+            None => swap_top_and_bottom(self, t, va),
+        }
+    }
+
+    /// [`Self::swap_written`] of `name<args>`.
+    fn swap_named(
+        &mut self,
+        name: &[ast::Name],
+        args: &[ast::TypeId],
+        t: TypeId,
+        va: Variance_,
+    ) -> Option<TypeId> {
+        let el = self.element(name)?;
+        let (params, tgt) = self.parameters(el)?;
         // `FutureOr` is a class by its name alone.
         let class = matches!(
             self.table.get(t),
             Type::Interface { .. } | Type::ExtensionType { .. }
         );
-        let Some((params, tgt)) = self.parameters(el) else {
-            return swapped;
+        if tgt.is_none() && (!class || args.is_empty()) {
+            return None;
+        }
+        // Only the arguments of an alias change: not what its declaration says.
+        if params.is_empty() {
+            return Some(t);
+        }
+        let types: Vec<(Option<ast::TypeId>, TypeId)> = if args.is_empty() {
+            let types = self.default_arguments(&params, tgt);
+            types.into_iter().map(|t| (None, t)).collect()
+        } else {
+            (args.iter())
+                .map(|&x| Some((Some(x), self.node_type(x)?)))
+                .collect::<Option<_>>()?
         };
-        if params.len() != args.len() || (tgt.is_none() && !class) {
-            return swapped;
+        if types.len() != params.len() {
+            return None;
         }
-        let mut new_ = Vec::with_capacity(args.len());
-        for (&x, &p) in args.iter().zip(params.iter()) {
-            let Some(t) = self.node_type(x) else {
-                return swapped;
-            };
+        let mut new_ = Vec::with_capacity(types.len());
+        for (&(node, x), &p) in types.iter().zip(params.iter()) {
             let vp = tgt.map_or(Variance_::Co, |tgt| {
                 variance_in(self.table, tgt, p, Variance_::Co)
             });
-            new_.push(self.swap_written(x, t, vp.combine(va)));
+            new_.push(self.swap_at(node, x, vp.combine(va)));
         }
-        match self.assemble(el, tgt, &params, new_) {
-            Some((t, _)) if is_nullable => crate::ops::nullable(t, self.table),
-            Some((t, _)) => t,
-            None => swapped,
+        Some(self.assemble(el, tgt, &params, new_)?.0)
+    }
+
+    /// [`Self::swap_written`] of a function type, without its `?`.
+    fn swap_function(
+        &mut self,
+        return_type: Option<ast::TypeId>,
+        parameters: &[(ParameterKind, Option<SymbolId>, Option<ast::TypeId>)],
+        t: TypeId,
+        va: Variance_,
+    ) -> Option<TypeId> {
+        let Type::Function {
+            type_params,
+            ret,
+            positional,
+            optional,
+            named,
+            ..
+        } = self.table.get(t).clone()
+        else {
+            return None;
+        };
+        let against = va.combine(Variance_::Contra);
+        let nodes = |kind: ParameterKind| {
+            (parameters.iter())
+                .filter(move |p| p.0 == kind)
+                .map(|p| p.2)
+                .collect::<Vec<_>>()
+        };
+        let mut swap_all = |nodes: Vec<Option<ast::TypeId>>, types: &[TypeId]| {
+            (nodes.len() == types.len()).then(|| {
+                (nodes.into_iter().zip(types))
+                    .map(|(node, &x)| self.swap_at(node, x, against))
+                    .collect::<Vec<TypeId>>()
+            })
+        };
+        let positional = swap_all(nodes(ParameterKind::Required), &positional)?;
+        let optional = swap_all(nodes(ParameterKind::Optional), &optional)?;
+        let named: Vec<(SymbolId, TypeId, bool)> = (named.iter())
+            .map(|&(n, x, required)| {
+                let node = (parameters.iter())
+                    .find(|p| p.0 == ParameterKind::Named && p.1 == Some(n))
+                    .and_then(|p| p.2);
+                (n, self.swap_at(node, x, against), required)
+            })
+            .collect();
+        let ret = self.swap_at(return_type, ret, va);
+        Some(self.table.intern(Type::Function {
+            type_params,
+            ret,
+            positional: positional.into_boxed_slice(),
+            optional: optional.into_boxed_slice(),
+            named: named.into_boxed_slice(),
+            nullable: false,
+        }))
+    }
+
+    /// [`Self::swap_written`] of a record type, without its `?`.
+    fn swap_record(
+        &mut self,
+        positional_nodes: &[ast::TypeId],
+        named_nodes: &[(SymbolId, ast::TypeId)],
+        t: TypeId,
+        va: Variance_,
+    ) -> Option<TypeId> {
+        let Type::Record {
+            positional, named, ..
+        } = self.table.get(t).clone()
+        else {
+            return None;
+        };
+        if positional_nodes.len() != positional.len() {
+            return None;
         }
+        let positional: Vec<TypeId> = (positional_nodes.iter().zip(positional.iter()))
+            .map(|(&node, &x)| self.swap_written(node, x, va))
+            .collect();
+        let named: Vec<(SymbolId, TypeId)> = (named.iter())
+            .map(|&(n, x)| {
+                let node = named_nodes.iter().find(|f| f.0 == n).map(|f| f.1);
+                (n, self.swap_at(node, x, va))
+            })
+            .collect();
+        Some(self.table.intern(Type::Record {
+            positional: positional.into_boxed_slice(),
+            named: named.into_boxed_slice(),
+            nullable: false,
+        }))
+    }
+
+    /// The arguments of the raw `C` or alias with `params`.
+    fn default_arguments(&mut self, params: &[TypeParamId], tgt: Option<TypeId>) -> Vec<TypeId> {
+        let typedefs = &self.outline.typedefs;
+        let aliases = |td: dartforge_elements::model::TypedefId| {
+            let d = typedefs.get(td.0 as usize)?;
+            Some((d.type_params.to_vec(), d.target_type))
+        };
+        crate::ops::default_types(params, tgt, &aliases, self.table, self.core)
     }
 
     /// The type `el<types>` and its parts.
     fn assemble(
         &mut self,
         el: Element,
         tgt: Option<TypeId>,
         params: &[TypeParamId],
         types: Vec<TypeId>,
     ) -> Option<(TypeId, Parts)> {
         match (el, tgt) {
             (Element::Typedef(td), Some(tgt)) => {
--- crates/types/src/inference/expr.rs
@@ -8281,28 +8281,41 @@ fn type_test(
 pub(crate) fn factor(inf: &mut BodyInferrer<'_>, t: TypeId, s: TypeId) -> TypeId {
     if inf.sub(t, s) {
         return inf.core.never;
     }
     let n = inf.core.null;
     match inf.table.get(t).clone() {
         ty if ty.is_declared_nullable() => {
             let r = match ty {
                 Type::FutureOr { arg, .. } => inf.table.intern(Type::FutureOr {
                     arg,
                     nullable: false,
                 }),
+                // Only the `?` of `X?`: `x is! Null` leaves `X & int?` of `X? & int?`.
+                Type::Intersection { param, bound, .. } => inf.table.intern(Type::Intersection {
+                    param,
+                    bound,
+                    nullable: false,
+                }),
                 _ => inf.non_null(t),
             };
             let f = factor(inf, r, s);
-            if inf.sub(n, s) { f } else { inf.nullable(f) }
+            if inf.sub(n, s) {
+                f
+            } else if f == r && matches!(inf.table.get(t), Type::Intersection { .. }) {
+                // Nothing left: the promotion stays.
+                t
+            } else {
+                inf.nullable(f)
+            }
         }
         Type::FutureOr {
             arg,
             nullable: false,
         } => {
             let fut = inf.future(arg);
             if inf.sub(fut, s) {
                 factor(inf, arg, s)
             } else if inf.sub(arg, s) {
                 factor(inf, fut, s)
             } else {
                 t
--- crates/types/src/inference/types.rs
@@ -245,29 +245,29 @@ impl<'a> BodyInferrer<'a> {
     /// is needed when every future in `t` is one of that type, nor when no value of
     /// `t` is a future (the CFE asks for it there too; the answer is the same).
     pub(crate) fn await_type(&mut self, t: TypeId) -> (TypeId, bool) {
         let (flat, future) = self.flatten_and_future(t);
         let tested = !matches!(
             future.map(|f| self.table.get(f)),
             Some(Type::Interface { .. })
         ) && !bounds::is_top(flat, &self.env())
             && !self.never_a_future(t);
         (flat, tested)
     }
 
-    /// No value of type `t` is a future: `null`, records, functions and the
+    /// No value of type `t` is a future: `null`, `Never`, records, functions and the
     /// classes that no future implements.
     fn never_a_future(&self, t: TypeId) -> bool {
         match self.table.get(t) {
-            Type::Null | Type::Record { .. } | Type::Function { .. } => true,
+            Type::Null | Type::Never | Type::Record { .. } | Type::Function { .. } => true,
             Type::Interface { class, .. } => {
                 let c = self.core;
                 [
                     c.int_class,
                     c.double_class,
                     c.num_class,
                     c.bool_class,
                     c.string_class,
                     c.null_class,
                 ]
                 .contains(&Some(*class))
             }
--- crates/types/src/ops.rs
@@ -166,29 +166,26 @@ pub fn non_nullable(ty: TypeId, table: &mut TypeTable) -> TypeId {
             arg,
             nullable: false,
         }),
         Type::ExtensionType {
             decl,
             args,
             nullable: true,
         } => table.intern(Type::ExtensionType {
             decl,
             args,
             nullable: false,
         }),
-        Type::Intersection {
-            param,
-            bound,
-            nullable: true,
-        } => {
+        // `NonNull(X & B)` is `NonNull(X) & NonNull(B)`, also when only `B` has the `?`.
+        Type::Intersection { param, bound, .. } => {
             let bound = non_nullable(bound, table);
             table.intern(Type::Intersection {
                 param,
                 bound,
                 nullable: false,
             })
         }
         _ => ty,
     }
 }
 
 /// `t` mentions a type parameter that is not in `allowed` and is not a
@@ -1028,25 +1025,26 @@ pub fn runtime_types_equal(a: TypeId, b: TypeId, table: &mut TypeTable, core: &C
 /// `NormalizeHelper` (`analyzer/lib/src/dart/element/normalize.dart` from
 /// 3.6.2): `NORM(T)`.
 fn normalize_(
     ty: TypeId,
     table: &mut TypeTable,
     core: &CoreTypes,
     in_progress: &mut Vec<TypeParamId>,
 ) -> TypeId {
     if table.is_invalid(ty) {
         return ty;
     }
     let t = table.get(ty).clone();
-    if t.is_declared_nullable() && !matches!(t, Type::Null) {
+    // The `?` of `X? & B` is of `X`: its own case keeps it.
+    if t.is_declared_nullable() && !matches!(t, Type::Null | Type::Intersection { .. }) {
         return normalize_nullable(ty, table, core, in_progress);
     }
     match t {
         // Primitivos.
         Type::Dynamic | Type::Void | Type::Never | Type::Null => ty,
         Type::Interface { ref args, .. } if args.is_empty() => ty,
         Type::FutureOr { arg, .. } => {
             // `NORM(FutureOr<T>)`.
             let s = normalize_(arg, table, core, in_progress);
             if is_top_norm(table, core, s) {
                 return s;
             }
--- crates/world/src/impact.rs
@@ -363,26 +363,29 @@ fn callee_of(m: &Engine<'_>, ctx: &Context, id: ExprId) -> Callee {
             ..
         } => match static_target(m, ctx, *receiver) {
             Some(StaticTarget::Class(c)) => match p.class(c).static_members.get(&name.sym) {
                 Some(f) => Callee::Direct(*f),
                 None => constructor(c, m.e.interner.resolve(name.sym)),
             },
             Some(StaticTarget::Prefix(pre)) => {
                 match p
                     .lookup_prefixed(ctx.library, pre, name.sym)
                     .and_then(|b| b.getter)
                 {
                     Some(Element::Function(f)) => Callee::Direct(f),
-                    Some(Element::Class(c)) => constructor(c, ""),
-                    _ => Callee::Untracked,
+                    Some(element) => match class_of_element(m, element) {
+                        Some(c) => constructor(c, ""),
+                        None => Callee::Untracked,
+                    },
+                    None => Callee::Untracked,
                 }
             }
             Some(StaticTarget::Extension(_)) => Callee::Untracked,
             None => Callee::Name(name.sym),
         },
         _ => Callee::Untracked,
     }
 }
 
 pub(crate) fn of_variable(m: &mut Engine<'_>, v: VariableId) {
     let e = m.e;
     let var = e.program.variable(v);
@@ -2087,71 +2090,60 @@ fn apply_resolved(m: &mut Engine<'_>, r: &Resolved, receiver: Option<ClassId>) {
         } => {
             let name = m.name(m.e.program.function(*constructor).name).to_string();
             m.create(*application, &name, false);
         }
         Resolved::Local(_)
         | Resolved::Parameter { .. }
         | Resolved::TypeParameter(_)
         | Resolved::Prefix(_)
         | Resolved::Dynamic => {}
     }
 }
 
-/// What `prefix` denotes when it is to the left of `.`: a class (statics and
-/// named constructors), an extension (statics) or an import prefix.
+/// What `prefix` denotes when it is to the left of `.`: a class or an alias of one
+/// (statics and named constructors), an extension (statics) or an import prefix.
 fn static_target(m: &Engine<'_>, ctx: &Context, prefix: ExprId) -> Option<StaticTarget> {
     let e = m.e;
     let p = e.program;
     let ast = &p.unit(ctx.unit).ast;
     let body_unit = e.bodies.units.get(ctx.unit.0 as usize);
     match &ast.expr(prefix).kind {
         ExprKind::Identifier(n) => {
             match body_unit.and_then(|u| u.get_resolved(prefix)) {
                 Some(Resolved::Local(_)) | Some(Resolved::Parameter { .. }) => return None,
                 Some(Resolved::Element(Element::Class(c))) => return Some(StaticTarget::Class(*c)),
                 Some(Resolved::Element(Element::Extension(x))) => {
                     return Some(StaticTarget::Extension(*x));
                 }
                 Some(Resolved::Prefix(_)) => return Some(StaticTarget::Prefix(n.sym)),
                 _ => {}
             }
             match p.lookup(ctx.library, n.sym).and_then(|b| b.getter)? {
-                Element::Class(c) => Some(StaticTarget::Class(c)),
                 Element::Extension(x) => Some(StaticTarget::Extension(x)),
                 Element::Prefix(..) => Some(StaticTarget::Prefix(n.sym)),
-                Element::Typedef(td) => {
-                    let tt = e.outline.typedefs.get(td.0 as usize)?.target_type;
-                    match e.table.get(tt) {
-                        dartforge_types::table::Type::Interface { class, .. } => {
-                            Some(StaticTarget::Class(*class))
-                        }
-                        _ => None,
-                    }
-                }
-                Element::Function(_) | Element::Variable(_) => None,
+                element => class_of_element(m, element).map(StaticTarget::Class),
             }
         }
         // `C<int>.new`, `p.C<T>.name`
         ExprKind::TypeArguments { target, .. } => static_target(m, ctx, *target),
         ExprKind::Property { target, name, .. } => {
             let ExprKind::Identifier(pre) = &ast.expr(*target).kind else {
                 return None;
             };
             match p
                 .lookup_prefixed(ctx.library, pre.sym, name.sym)
                 .and_then(|b| b.getter)?
             {
-                Element::Class(c) => Some(StaticTarget::Class(c)),
                 Element::Extension(x) => Some(StaticTarget::Extension(x)),
-                _ => None,
+                element => class_of_element(m, element).map(StaticTarget::Class),
             }
         }
         _ => None,
     }
 }
 
 /// `target.name` with a static target.
 fn static_member(
     m: &mut Engine<'_>,
     ctx: &Context,
     target: StaticTarget,
     name: dartforge_intern::SymbolId,
~~~~

