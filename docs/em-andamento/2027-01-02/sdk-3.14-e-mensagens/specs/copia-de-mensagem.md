# A cópia de uma mensagem entre isolados: N229 (#209), N231 (#220); N393 (#549) a seguir

Estado: N229 e N231 **escritos, nunca compilados**. `out/msgfam/n229.diff` sha256 dcb10bff86df sobre d4a36a17b; `out/msgfam/n231.diff` sha256 7025b06833fe por cima do N229. N141 e N260 já estão no `main`. N272 (o caminho até o objeto no texto da recusa) tem ficha própria.

## 1. A regra
Uma mensagem é uma cópia do que o remetente alcança, com o mesmo desenho: o que era um objeto só continua um só na cópia. Três coisas não são copiadas: o que **não muda** (é o mesmo valor dos dois lados), o que é **do programa** (constante, função, tipo), e o que **não pode ir** (a mensagem é recusada, N316). Tudo o que o objeto sabe fazer antes, a cópia sabe fazer depois: uma tabela acha as suas chaves, um texto em construção escreve só no dele.

Na VM: `runtime/vm/object_graph_copy.cc` da 3.14.5 (`ObjectCopy`, `CopyLinkedHashBase`, `CopyExpando`) e `_rehashObjects` em `compact_hash.dart`.

## 2. A tabela, por tipo de objeto
| objeto | o que vai | identidade na cópia | programa |
|---|---|---|---|
| `null`, `bool`, `int`, `double` | o valor | igual | 931 |
| texto | o mesmo texto; entre isolados, um igual | N393 | 931 |
| `StringBuffer` e quem o estende | cópia, **com um texto próprio** | nova | 931, 939 (N229) |
| lista, `Uint8List` e vistas | cópia; a vista continua sobre os mesmos bytes copiados | nova | 939 |
| objeto comum, registro, closure | cópia campo a campo; a closure na ordem da N316 | nova | 939, 1117 |
| `{…}` e `Map()` com chave de `hashCode` próprio, ou sem ele | cópia e índice refeito na chegada | nova | 938 (N231) |
| `Map.identity` e `Set.identity` | cópia e índice refeito na chegada | nova | 938, 1364 (N231) |
| `HashMap`, `HashSet` e os com `equals`/`hashCode` do programa | cópia do índice, **com os `hashCode` de identidade quando uma chave depende de um** | nova | 938, 969 a 979, 1364 (N231) |
| chave com `hashCode` que lança | o erro sai na entrega; no `spawn`, `IsolateSpawnException` | | 940 (N231) |
| chave cujo `hashCode` muda a tabela, ou lê outra da mensagem | a tabela fica certa | | 1338 (N231) |
| iterador a caminho com a coleção | os dois continuam de onde estavam | nova | 938 |
| fila, `SplayTreeMap`, `LinkedList`, `BytesBuilder`, iterador, vista | cópia | nova | 939 |
| `Expando`, `WeakReference`, `WeakProperty` | só o que a mensagem alcança por outro caminho | nova | 1095, 1119 |
| constante, enum, função, tipo | o do programa | igual | 1120 |
| porta de envio, `Capability`, `RegExp`, `StackTrace`, SIMD, `Pointer`, classe com `vm:deeply-immutable` | não muda: o mesmo valor | N393 | a seguir |
| porta de recepção, biblioteca nativa, `Finalizer`… | recusa, com o texto da N316 | | 1117 |

## 3. N229: causa e conserto
Uma mensagem ao próprio isolado divide os textos, porque um texto não muda. Um `StringBuffer` nosso muda: escreve no texto que guarda (o primeiro campo dele). O original e a cópia escreviam no mesmo. A tabela de classes passa a marcar `StringBuffer` e quem o estende (`U<classe> B`), e a cópia leva um texto próprio, só desse campo. Os outros textos do objeto continuam divididos.

## 4. N231: causa e conserto
**Causa.** Quatro tabelas guardam no índice o `hashCode` de identidade das chaves e chegavam com ele, mas as chaves copiadas tinham outro.
**Conserto.**
1. `Map.identity` e `Set.identity` passam a ser indexadas de novo na chegada, como `_Map` e `_Set`. Isso não chama código do programa.
2. `HashMap`, `HashSet` e as tabelas com funções do programa ficam com o que trouxeram (a VM também não pergunta nada às chaves delas). Para isso servir, a mensagem leva os `hashCode` de identidade já lidos (`Graph::hashes`, que já existia para o `Isolate.exit`), **só quando o cálculo de uma chave pode ler um**: a chave de uma dessas tabelas, ou algo que ela alcança, tem um já lido. O mesmo para uma chave de `_Map`/`_Set` com `hashCode` do programa (ou um registro) que alcança um: ela pode consultar uma tabela que ainda espera a vez, ou a própria. Nas outras mensagens as cópias têm `hashCode` próprio, como na VM: mil cópias do mesmo objeto numa tabela não podem colidir.
3. As tabelas são indexadas de novo na chegada sem mover os dados, num índice à parte, que só entra no fim. Até lá a tabela responde com o antigo. Chaves que ficaram iguais viram uma: a primeira chave, o último valor. Se um `hashCode` do programa muda a tabela, a conta recomeça uma vez.
4. Um `hashCode` que lança, ou que encerra o isolado, na primeira mensagem de um `spawn` faz o `spawn` falhar com `IsolateSpawnException`; antes o `Future` nunca completava.

**Onde ficamos melhores que a VM.** As duas VMs não acham as próprias chaves (UP127, já em `BUGS-DART-UPSTREAM.md`). Os casos 938, 940 e 1338 têm o cabeçalho `vm-wrong` e a resposta certa ao lado.

**Por que está certo.** O índice guarda `resumo(hashCode) ^ posição`. Com os mesmos `hashCode` e os mesmos dados, na mesma ordem, o índice copiado serve. As chaves com `hashCode` do valor (texto, número) já eram iguais. As com `hashCode` do programa que dependa da identidade de outro objeto da mensagem também servem, porque o `hashCode` daquele foi junto.

**Onde não vale.** Um `hashCode` do programa que dependa de algo fora da mensagem (uma variável do isolado) pode dar outro valor do outro lado, e um `HashMap` não acha a chave. A VM também não. Um `hashCode` que muda a tabela a cada chamada: na segunda vez o índice fica como estava. E o que fica diferente da VM: numa mensagem com um `HashMap` cujas chaves são por identidade, `identityHashCode` da cópia é igual ao do original. É permitido (dois objetos podem ter o mesmo), mas quem mandar a mesma chave milhares de vezes e juntar as cópias num conjunto por identidade terá um conjunto lento. Na VM esse `HashMap` chega sem achar as chaves.

Respostas às quatro perguntas: nenhuma asserção mudou; as saídas antecipadas novas são as do erro na entrega, que aparece no `spawn`; nenhuma otimização desligada; a regra é por tipo de tabela, não pelo programa da issue.

## 5. Quem lê depois
| quem | efeito |
|---|---|
| recarga | uma mensagem que espera leva a época das classes (`Graph::epoch`, N275): troca campos de lugar, não os nós nem os `hashCode`. `StringBuffer` é do SDK, que a recarga não muda |
| três memórias e ARC | os nós novos entram em `found` e `nodes` como os outros; nada aloca durante a cópia |
| caches | `HASHES` e `WRITES_ITS_TEXT` são por isolado, cheias com a tabela de tipos; `message_state.rs` lista as duas |
| listas de fontes do SDK | `compact_hash.dart` muda: as duas `selected_sdk_manifest` têm o resumo novo; `sdklist.py` confere |
| AOT, JIT, `--optimize`, três sistemas | o mesmo runtime |
| JS e WebAssembly | sem isolados |

## 6. Medido e previsto
As VMs 3.6.2 e 3.14.5, e o nosso binário do f50d5d421. Linhas que diferem do esperado:

| caso | linhas | VM | nosso hoje | previsto |
|---|---|---|---|---|
| 931 textos em construção | 18 | 0 | 9 | 0 |
| 939 objetos com estado | 18 | 0 | 1 | 0 |
| 938 tabelas | 350 | 328 (defeito dela) | 328 | 0 |
| 940 `hashCode` que lança | 90 | 1 (defeito dela) | 9 | 0 |
| 1338 chaves que mudam | 5 | para com erro | 1 | 0 |
| 1364 `hashCode` das cópias | 16 | 0 | 4 (o `spawn` não completa) | 0 |
| 969 a 979 por onde a mensagem entra | 14 | 0 | 0 | 0 |

## 7. Teste de mesa
- `[buffer, buffer.toString()]` para si mesmo: nó 0 a lista, 1 o `StringBuffer`. O primeiro campo é um texto dividido: vira o nó 2, um texto novo com o mesmo conteúdo. O segundo elemento continua dividido. Escrever no original não muda a cópia.
- Um campo texto de uma subclasse: só `fields.first_mut()` é olhado; os outros ficam divididos.
- `Map.identity()` com a chave `k`, `hashCode` 77: nenhuma linha `U`; `hashes` vazio; na chegada `k'` ganha outro e `_dartforgeRebuildCopiedIndex` refaz o índice com `identityHashCode`.
- `HashMap` com a chave `k` sem `hashCode` próprio: a entrada é `Y`, `k` já foi lido: `hashes` leva (nó de `k`, 77), `k'` recebe 77 antes de qualquer código Dart e a entrada copiada serve.
- `HashMap` com `Named('b')`: a chave alcança só um texto: nada vai junto.
- `{key: 7, Reads(map, key): 1}`: `Reads` é `Q`; alcança o mapa, os dados, `key`, já lido: os `hashCode` vão; `table[key]` na chegada lê o índice antigo, que serve, e dá 7.
- `{k: 1}` com `k` sem `hashCode` próprio: nada vai; o índice é refeito com o novo.
- `{a: 0, b: 1}` com `a == b` na chegada: `b` acha `a` no índice novo; `data[1] = 1`, a entrada de `b` é apagada, `_deletedKeys` sobe, `length` é 1.
- `hashCode` que faz `map[x] = 1`: `_isModifiedSince` é verdade; `continue again`; a segunda volta lê os dados já com `x`.
- `spawn(f, mapaQueLança)`: `materialize` deixa o erro pendente; `with_isolate_entry` volta `Err("arguments")`; o erro é limpo e a porta de pronto recebe o texto.

## 8. Código
### N229
```diff
diff --git a/crates/emit_native/src/lower/unsendable.rs b/crates/emit_native/src/lower/unsendable.rs
index 570b631e83616696d544e3bcc7af9e4e37b928fa..9831f743e9cb74c40401adac4e736eba3e34bb2d 100644
--- a/crates/emit_native/src/lower/unsendable.rs
+++ b/crates/emit_native/src/lower/unsendable.rs
@@ -19,6 +19,9 @@
 //! sets, typed data, ports and the types of those (`MessageSerializer::Trace`,
 //! `runtime/vm/message_snapshot.cc`).
 //!
+//! `StringBuffer` and the classes that extend it write into the string that they hold: a
+//! message copies that one, also where it shares every other string.
+//!
 //! The compiler knows the whole hierarchy, so it writes one line per such class
 //! in the RTI table (`U<class> <kind> …`, read by `runtime/src/ports.rs`) and
 //! sending a message costs the one lookup by class it already did.
@@ -65,6 +68,7 @@ const TYPES_THAT_LEAVE: &[(&str, &str)] = &[
 /// * `U<class> S <kind>`: the same, only while the first field is not `null`;
 /// * `U<class> I [kind]`: its instances cannot change, and do not leave the group when they
 ///   are a `kind`;
+/// * `U<class> B`: sent, with a copy of the string of its first field;
 /// * `U<class> E`: sent, and the copy of an `Expando` finds its entries again;
 /// * `U<class> N <kind>`: sent, but does not leave the group;
 /// * `U<class> X`: its instances leave the group;
@@ -112,6 +116,9 @@ pub(super) fn line(ctx: &Context, c: ClassId) -> Option<String> {
         || extends(ctx, c, "dart:nativewrappers", "NativeFieldWrapperClass1")
         || ancestors.is_some_and(|d| d.supertypes.keys().any(|&s| is_marked(ctx, s)));
     if !marked {
+        if extends(ctx, c, "dart:core", "StringBuffer") {
+            return Some(format!("U{id} B\n"));
+        }
         return has_pragma(ctx, c, "vm:deeply-immutable").then(|| format!("U{id} I\n"));
     }
     // The VM declares its timer in `dart:isolate`.
diff --git a/crates/runtime/src/ports.rs b/crates/runtime/src/ports.rs
index 7019c29cd42b34ae3b78ee5fd4c95fc4218049e3..939f20dc1a9e1b695bc07db3af0f9faea284cc4b 100644
--- a/crates/runtime/src/ports.rs
+++ b/crates/runtime/src/ports.rs
@@ -449,6 +449,17 @@ impl Reached {
             Held::AtItsTurn if class == cid::CONTEXT => self.captured(heap, x, instantiation),
             Held::AtItsTurn => self.value(heap, x),
         });
+        if let GNode::Instance { cid, fields } = &mut no
+            && let Some((text @ GValue::Same(_), _)) = fields.first_mut()
+            && let GValue::Same(buffer) = *text
+            && heap.is_string(buffer)
+            && WRITES_ITS_TEXT.with(|w| w.borrow().contains(&i64::from(*cid)))
+        {
+            *text = GValue::No(self.nodes.len());
+            self.nodes
+                .push((block_node(heap, buffer, &mut GValue::Word), 0));
+            self.found.push(0);
+        }
         // The mark of an initializer that is running (an index below -1) stays: it
         // does not run in the copy.
         if let GNode::Instance { cid, fields } = &no {
@@ -618,6 +629,9 @@ thread_local! {
     static IMMUTABLE: RefCell<crate::hash::HashSet<i64>> = RefCell::new(crate::hash::HashSet::default());
     /// What leaves the isolate group, and the name of what does not, by the same lines.
     static OUTSIDE: RefCell<crate::hash::HashMap<i64, Outside>> = RefCell::new(crate::hash::HashMap::default());
+    /// The classes that write into the string of their first field, a `StringBuffer`, by the
+    /// same lines. Any other string is a value, which a message to the same isolate shares.
+    static WRITES_ITS_TEXT: RefCell<crate::hash::HashSet<i64>> = RefCell::new(crate::hash::HashSet::default());
     /// The class of the `Expando`s, registered by the same lines.
     static EXPANDOS: RefCell<crate::hash::HashSet<i64>> = RefCell::new(crate::hash::HashSet::default());
     /// The description of the last refused message.
@@ -668,6 +682,10 @@ fn register_unsendable_class(class: i64, line: &str) {
     if matches!(kind, "I" | "N" | "X" | "T") {
         return;
     }
+    if kind == "B" {
+        WRITES_ITS_TEXT.with(|w| w.borrow_mut().insert(class));
+        return;
+    }
     if kind == "E" {
         EXPANDOS.with(|e| e.borrow_mut().insert(class));
         return;
@@ -2214,6 +2232,51 @@ mod tests_owners_materialization {
         });
     }
 
+    /// A `StringBuffer` writes into the string that it holds, so its copy has one of its own;
+    /// the other strings are shared, also those of its other fields.
+    #[test]
+    fn the_text_an_object_writes_into_is_copied() {
+        const BUFFER: i64 = 9_000_001;
+        const OTHER: i64 = 9_000_002;
+        register_unsendable_class(BUFFER, "B");
+        let previous = HEAP.with(|h| h.replace(Heap::new(true)));
+        let nodes = |class: i64| {
+            let (frame, list) = HEAP.with(|h| {
+                let mut h = h.borrow_mut();
+                let frame = h.push_frame_with_slots(3);
+                let text = h.allocate_str("written");
+                h.set_root(frame, 0, text);
+                let name = h.allocate_str("a field of a subclass");
+                h.set_root(frame, 1, name);
+                let object = h.new_object(class, &[(text, true), (name, true)]);
+                h.set_root(frame, 2, object);
+                let after = h.new_object(OTHER, &[(name, true)]);
+                h.set_root(frame, 0, after);
+                (
+                    frame,
+                    h.ref_list(crate::layout::cid::LIST, &[object, after]),
+                )
+            });
+            let nodes = copy_to_graph(list, Carry::Share).ok().unwrap().nodes;
+            HEAP.with(|h| h.borrow_mut().pop_frame(frame));
+            nodes
+        };
+        // The list, the object, the one after it, and the text.
+        let buffer = nodes(BUFFER);
+        assert!(matches!(&buffer[1].0, GNode::Instance { fields, .. }
+            if matches!(fields[..], [(GValue::No(3), true), (GValue::Same(_), true)])));
+        assert!(matches!(&buffer[2].0, GNode::Instance { cid, .. } if i64::from(*cid) == OTHER));
+        assert!(matches!(&buffer[3].0, GNode::Text(t) if t.to_dart_string() == "written"));
+        let other = nodes(OTHER);
+        assert_eq!(other.len(), 3);
+        assert!(matches!(&other[1].0, GNode::Instance { fields, .. }
+            if fields.iter().all(|f| matches!(f.0, GValue::Same(_)))));
+        WRITES_ITS_TEXT.with(|w| w.borrow_mut().remove(&BUFFER));
+        HEAP.with(|h| {
+            h.replace(previous);
+        });
+    }
+
     #[test]
     fn sender_with_old_clone_does_not_publish_after_shutdown() {
         let queue = QUEUE.with(|f| f.clone());
diff --git a/crates/runtime/tests/message_state.rs b/crates/runtime/tests/message_state.rs
index ca4c3c6bafd44c840302968855e74a41c32b9760..e4fd7966573ed858771f852385de3c4e41063e1b 100644
--- a/crates/runtime/tests/message_state.rs
+++ b/crates/runtime/tests/message_state.rs
@@ -155,6 +155,7 @@ const NOT_ABOUT_OBJECTS: &[&str] = &[
     "ports.rs static OUTSIDE",
     "ports.rs static R",
     "ports.rs static T",
+    "ports.rs static WRITES_ITS_TEXT",
     "selectors.rs static METHODS",
     "selectors.rs static N",
     "space.rs ObjectSpace.map",
```
### N231
```diff
diff --git a/crates/emit_native/src/lower/double_identity/selected_sdk_manifest.json b/crates/emit_native/src/lower/double_identity/selected_sdk_manifest.json
index 7ce0e1e67e4969eefb9a7d54e209c63fdf21fed7..aa1554711eaff872918d226274a1baf7a6599a56 100644
--- a/crates/emit_native/src/lower/double_identity/selected_sdk_manifest.json
+++ b/crates/emit_native/src/lower/double_identity/selected_sdk_manifest.json
@@ -6,7 +6,7 @@
     {
       "library": "dart:_compact_hash",
       "role": 1,
-      "source_blake3": "b349d4590dd2fc5d1eff25e826ac714a308d4853c71666b126e239ee2a77b407"
+      "source_blake3": "f20e90e688dba3e68d64dc07969b3edf7d5b5a37b72cc49fda25c9c7fffe7195"
     },
     {
       "library": "dart:_http",
diff --git a/crates/emit_native/src/lower/double_identity/selected_sdk_manifest_3_14.json b/crates/emit_native/src/lower/double_identity/selected_sdk_manifest_3_14.json
index 65101552dcadbdbb61ffde22c8d4fc20f0e322f0..8abc5ee31af0d56dd386e729caf0520b2cc41c26 100644
--- a/crates/emit_native/src/lower/double_identity/selected_sdk_manifest_3_14.json
+++ b/crates/emit_native/src/lower/double_identity/selected_sdk_manifest_3_14.json
@@ -6,7 +6,7 @@
     {
       "library": "dart:_compact_hash",
       "role": 1,
-      "source_blake3": "4a3a40bcf717175bf7381bab5af97cbe2eb024d961e09fce396bbfd9f2b62431"
+      "source_blake3": "152b508cbfc2a106f34edb9ae291fbf03ee66145524c8ab758632d293197c4f0"
     },
     {
       "library": "dart:_http",
diff --git a/crates/emit_native/src/lower/unsendable.rs b/crates/emit_native/src/lower/unsendable.rs
index 9831f743e9cb74c40401adac4e736eba3e34bb2d..227e89ae26c83165820e60f7ee7e8f3035186aca 100644
--- a/crates/emit_native/src/lower/unsendable.rs
+++ b/crates/emit_native/src/lower/unsendable.rs
@@ -22,6 +22,11 @@
 //! `StringBuffer` and the classes that extend it write into the string that they hold: a
 //! message copies that one, also where it shares every other string.
 //!
+//! A hash table finds the keys without a hash code of their own by their identity hash, and a
+//! copy has another one. A table that only needs that is indexed again where the message
+//! arrives; the runtime needs to know what reads the hashes in another way: the entries of a
+//! `HashMap`, the tables with functions of the program and the classes with a `hashCode` of it.
+//!
 //! The compiler knows the whole hierarchy, so it writes one line per such class
 //! in the RTI table (`U<class> <kind> …`, read by `runtime/src/ports.rs`) and
 //! sending a message costs the one lookup by class it already did.
@@ -69,9 +74,15 @@ const TYPES_THAT_LEAVE: &[(&str, &str)] = &[
 /// * `U<class> I [kind]`: its instances cannot change, and do not leave the group when they
 ///   are a `kind`;
 /// * `U<class> B`: sent, with a copy of the string of its first field;
+/// * `U<class> H <n>`: sent, a hash table with functions of the program, which keeps its index
+///   in a copy; with a key at each `n` positions of its data, or 0 (its keys are in entries);
+/// * `U<class> Y`: sent, an entry of a `HashMap` or `HashSet`: the key, its first field, and
+///   its hash code;
+/// * `U<class> Q`: sent, a class with a `hashCode` of the program;
 /// * `U<class> E`: sent, and the copy of an `Expando` finds its entries again;
 /// * `U<class> N <kind>`: sent, but does not leave the group;
-/// * `U<class> X`: its instances leave the group;
+/// * `U<class> X [n]`: its instances leave the group; the copy of one with `n`, a hash table
+///   with a key at each `n` positions of its data, is indexed again;
 /// * `U<class> T`: a type of the class leaves the group.
 pub(super) fn line(ctx: &Context, c: ClassId) -> Option<String> {
     let id = ctx.class_id_of(c)?;
@@ -103,7 +114,13 @@ pub(super) fn line(ctx: &Context, c: ClassId) -> Option<String> {
             ("dart:core", "_WeakReference") => "N WeakReference",
             ("dart:core", "_WeakProperty") => "N WeakProperty",
             ("dart:ffi", "Pointer") => "I Pointer",
-            ("dart:_compact_hash", "_Map" | "_ConstMap" | "_Set" | "_ConstSet") => "X",
+            ("dart:_compact_hash", "_Map") => "X 2",
+            ("dart:_compact_hash", "_Set") => "X 1",
+            ("dart:_compact_hash", "_ConstMap" | "_ConstSet") => "X",
+            ("dart:_compact_hash", "CompactLinkedCustomHashMap") => "H 2",
+            ("dart:_compact_hash", "CompactLinkedCustomHashSet") => "H 1",
+            ("dart:collection", "_CustomHashMap" | "_CustomHashSet") => "H 0",
+            ("dart:collection", "_HashMapEntry" | "_HashSetEntry") => "Y",
             _ if TYPES_THAT_LEAVE.contains(&(library.uri.as_str(), name)) => "T",
             _ => "",
         };
@@ -116,10 +133,16 @@ pub(super) fn line(ctx: &Context, c: ClassId) -> Option<String> {
         || extends(ctx, c, "dart:nativewrappers", "NativeFieldWrapperClass1")
         || ancestors.is_some_and(|d| d.supertypes.keys().any(|&s| is_marked(ctx, s)));
     if !marked {
+        let mut lines = String::new();
         if extends(ctx, c, "dart:core", "StringBuffer") {
-            return Some(format!("U{id} B\n"));
+            lines = format!("U{id} B\n");
+        } else if has_pragma(ctx, c, "vm:deeply-immutable") {
+            lines = format!("U{id} I\n");
+        }
+        if ctx.sends_messages && has_hash_code_of_the_program(ctx, c) {
+            lines += &format!("U{id} Q\n");
         }
-        return has_pragma(ctx, c, "vm:deeply-immutable").then(|| format!("U{id} I\n"));
+        return (!lines.is_empty()).then_some(lines);
     }
     // The VM declares its timer in `dart:isolate`.
     let uri = match (library.uri.as_str(), name) {
@@ -129,6 +152,17 @@ pub(super) fn line(ctx: &Context, c: ClassId) -> Option<String> {
     Some(format!("U{id} M {uri} {name}\n"))
 }
 
+/// The `hashCode` of class `c`, or one on the way to it, is declared by the program.
+fn has_hash_code_of_the_program(ctx: &Context, c: ClassId) -> bool {
+    ctx.interner.lookup("hashCode").is_some_and(|name| {
+        let chain = super::members::full_linearization(ctx, c);
+        chain.iter().any(|k| {
+            let class = &ctx.program.classes[k.0 as usize];
+            !ctx.program.library(class.library).is_sdk && class.instance_members.contains_key(&name)
+        })
+    })
+}
+
 /// `c` is the class `name` of the SDK library `uri` or extends it.
 fn extends(ctx: &Context, c: ClassId, uri: &str, name: &str) -> bool {
     std::iter::successors(Some(c), |c| {
diff --git a/crates/runtime/src/isolates.rs b/crates/runtime/src/isolates.rs
index e081ec85fa5841f0b3f98bddc3a74f686100cc53..9f537886856ea39a8ba1976ed15c269019d8090c 100644
--- a/crates/runtime/src/isolates.rs
+++ b/crates/runtime/src/isolates.rs
@@ -561,7 +561,8 @@ mod tests_control_owner {
         let (input, message) = with_isolate_entry(&input, &message, |input, message, _| {
             dartforge_exception_throw(input, 3);
             (input, message)
-        });
+        })
+        .expect("nothing of the program runs");
         HEAP.with(|h| {
             let mut h = h.borrow_mut();
             h.collect();
@@ -600,7 +601,8 @@ mod tests_control_owner {
                     ready_flag
                 });
                 (input, message, ready_flag)
-            });
+            })
+            .expect("nothing of the program runs");
         HEAP.with(|h| {
             let mut h = h.borrow_mut();
             h.collect();
@@ -1053,19 +1055,28 @@ struct IsolateRequest {
 
 /// Materializes the entry and the argument keeping owners until the call returns.
 /// The third slot belongs to the ready message produced by the handling.
+///
+/// # Errors
+/// What did not arrive, in the words of the VM: a `hashCode` of the program that a hash table
+/// of the message asked for threw, and its error is pending.
 fn with_isolate_entry<R>(
     input: &Graph,
     message: &Graph,
     handle_it: impl FnOnce(i64, i64, i64) -> R,
-) -> R {
+) -> Result<R, &'static str> {
     let frame = HEAP.with(|h| h.borrow_mut().push_owning_frame(3));
-    let input = materialize(input);
-    HEAP.with(|h| h.borrow_mut().set_root(frame, 0, input));
-    let message = materialize(message);
-    HEAP.with(|h| h.borrow_mut().set_root(frame, 1, message));
-    let result = handle_it(input, message, frame);
+    let mut values = [0; 2];
+    for (slot, graph) in [input, message].into_iter().enumerate() {
+        values[slot] = materialize(graph);
+        HEAP.with(|h| h.borrow_mut().set_root(frame, slot, values[slot]));
+        if dartforge_exception_pending() != 0 {
+            HEAP.with(|h| h.borrow_mut().pop_frame(frame));
+            return Err(["entrypoint", "arguments"][slot]);
+        }
+    }
+    let result = handle_it(values[0], values[1], frame);
     HEAP.with(|h| h.borrow_mut().pop_frame(frame));
-    result
+    Ok(result)
 }
 
 /// The life of an isolate created by `Isolate.spawn`, on its thread.
@@ -1113,7 +1124,7 @@ fn run_entry_and_loop(
     pause: i64,
     termination: i64,
 ) {
-    with_isolate_entry(&p.input, &p.message, |input, message, frame| {
+    let entered = with_isolate_entry(&p.input, &p.message, |input, message, frame| {
         // SAFETY: registered by the `dart:isolate` overlay with the signatures
         // (`int`, `int`, `int`) → `List` and (`Function`, `Object?`) → `void`.
         let ready_flag = {
@@ -1134,6 +1145,17 @@ fn run_entry_and_loop(
         }
         start(input, message);
     });
+    if let Err(what) = entered {
+        // Only the isolate that asked for this one hears of it: none was made.
+        dartforge_exception_clear();
+        with_state(|e| {
+            e.exit_listeners = Listeners::default();
+            e.error_listeners = Listeners::default();
+        });
+        let text = format!("Failed to deserialize the passed {what} to the new isolate.");
+        post(p.ready_flag, Portable::Str(text).to_graph());
+        return;
+    }
     dartforge_event_loop(call);
     write_worker_error();
 }
diff --git a/crates/runtime/src/ports.rs b/crates/runtime/src/ports.rs
index 939f20dc1a9e1b695bc07db3af0f9faea284cc4b..a55cd24e8b8b8e6f9751052ce45c0b975a628684 100644
--- a/crates/runtime/src/ports.rs
+++ b/crates/runtime/src/ports.rs
@@ -145,6 +145,23 @@ impl GNode {
     }
 }
 
+impl GNode {
+    /// Visits the nodes that the node holds.
+    fn visit_held(&self, visit: &mut dyn FnMut(usize)) {
+        let mut value = |v: &GValue| {
+            if let GValue::No(i) = *v {
+                visit(i);
+            }
+        };
+        match self {
+            GNode::Instance { fields, .. } => fields.iter().for_each(|(v, _)| value(v)),
+            GNode::Refs { refs, .. } => refs.iter().for_each(value),
+            GNode::View { base, .. } => value(base),
+            _ => {}
+        }
+    }
+}
+
 /// A copied message: the nodes (with the RTI metadata of each) and the root.
 #[derive(Clone)]
 pub struct Graph {
@@ -171,7 +188,8 @@ pub struct Graph {
     weak: Vec<WeakEdge>,
     /// The identity hashes already read of the objects that are the same in the destination:
     /// in the last message of `Isolate.exit` all of them, and the constants it reaches; in a
-    /// copy those that the isolates of the VM share ([`shared_in_the_vm`]).
+    /// copy those that the isolates of the VM share ([`shared_in_the_vm`]), and all when the
+    /// hash code of a key may read one ([`Reached::a_key_reads_identity_hashes`]).
     hashes: Vec<(GValue, u32)>,
     /// The last message of `Isolate.exit`: its objects are the same ones in the destination.
     moved: bool,
@@ -582,6 +600,113 @@ impl Reached {
         }
     }
 
+    /// Whether the hash code of a key of this message may come from an identity hash in
+    /// another way than the key being a key by identity. The copies take the identity hashes
+    /// along then, so that the index a table came with stays right:
+    ///
+    /// * an entry of a `HashMap` keeps the hash code of its key, and a table with functions of
+    ///   the program its index: nothing makes them again;
+    /// * a `_Map` and a `_Set` are indexed again ([`redo_copied_indices`]), but the `hashCode`
+    ///   of a key can read a table that still waits for its turn, or its own.
+    ///
+    /// In any other message a copy has a hash of its own, as in the VM: many copies of one
+    /// object, kept in one table, must not collide.
+    fn a_key_reads_identity_hashes(&self, heap: &Heap) -> bool {
+        // Those whose hash code counts, and those that only count by what they hold.
+        let (mut pending, mut own) = (Vec::new(), Vec::new());
+        HASHES.with(|t| {
+            let t = t.borrow();
+            let mut last = (0, None);
+            for (no, _) in &self.nodes {
+                let GNode::Instance { cid, fields } = no else {
+                    continue;
+                };
+                if last.0 != *cid {
+                    last = (*cid, t.get(&i64::from(*cid)).copied());
+                }
+                match last.1 {
+                    Some(Hashes::IndexedAgain(step)) => {
+                        own.extend(self.keys(fields, step).filter(|&k| match &self.nodes[k].0 {
+                            GNode::Instance { cid, .. } => {
+                                *cid as u32 >= crate::layout::SHAPE_BASE_ID
+                                    || t.get(&i64::from(*cid)) == Some(&Hashes::OfTheProgram)
+                            }
+                            GNode::Refs { cid, .. } => *cid == crate::layout::cid::RECORD,
+                            _ => false,
+                        }));
+                    }
+                    Some(Hashes::Kept(step)) => {
+                        if step != 0 {
+                            pending.extend(self.keys(fields, step));
+                        }
+                        // What the functions of the program hold.
+                        pending.extend(fields.iter().filter_map(|(v, _)| match *v {
+                            GValue::No(i) if self.is_closure(i) => Some(i),
+                            _ => None,
+                        }));
+                    }
+                    Some(Hashes::Entry) => {
+                        if let Some(&(GValue::No(key), _)) = fields.first() {
+                            pending.push(key);
+                        }
+                    }
+                    Some(Hashes::OfTheProgram) | None => {}
+                }
+            }
+        });
+        for i in own {
+            self.nodes[i].0.visit_held(&mut |k| pending.push(k));
+        }
+        if pending.is_empty() {
+            return false;
+        }
+        let mut read = vec![false; self.nodes.len()];
+        for (&h, &i) in &self.map {
+            read[i] = heap.read_identity_hash(h).is_some();
+        }
+        let mut seen = vec![false; self.nodes.len()];
+        while let Some(i) = pending.pop() {
+            if read[i] {
+                return true;
+            }
+            if !std::mem::replace(&mut seen[i], true) {
+                self.nodes[i].0.visit_held(&mut |k| pending.push(k));
+            }
+        }
+        false
+    }
+
+    fn is_closure(&self, i: usize) -> bool {
+        matches!(self.nodes[i].0, GNode::Instance { cid, .. } if cid == crate::layout::cid::CLOSURE)
+    }
+
+    /// The nodes of the keys of a table with these `fields`, one of which is the list of its
+    /// entries, with a key at each `step` positions. A removed key is the list itself.
+    fn keys<'a>(
+        &'a self,
+        fields: &'a [(GValue, bool)],
+        step: usize,
+    ) -> impl Iterator<Item = usize> + 'a {
+        fields
+            .iter()
+            .filter_map(move |(v, _)| match *v {
+                GValue::No(list) => Some((list, &self.nodes[list].0)),
+                _ => None,
+            })
+            .flat_map(move |(list, no)| {
+                let refs: &[GValue] = match no {
+                    GNode::Refs { cid, refs, .. } if crate::layout::cid::is_fixed_list(*cid) => {
+                        refs
+                    }
+                    _ => &[],
+                };
+                refs.iter().step_by(step).filter_map(move |key| match *key {
+                    GValue::No(k) if k != list => Some(k),
+                    _ => None,
+                })
+            })
+    }
+
     /// What is only refused at the turn of the object.
     fn check(&mut self, heap: &Heap, h: i64) -> Result<(), IllegalMessage> {
         if self.carry == Carry::Move {
@@ -632,6 +757,9 @@ thread_local! {
     /// The classes that write into the string of their first field, a `StringBuffer`, by the
     /// same lines. Any other string is a value, which a message to the same isolate shares.
     static WRITES_ITS_TEXT: RefCell<crate::hash::HashSet<i64>> = RefCell::new(crate::hash::HashSet::default());
+    /// The classes of the hash tables that ask a hash code to the program, and the classes
+    /// with one, by the same lines.
+    static HASHES: RefCell<crate::hash::HashMap<i64, Hashes>> = RefCell::new(crate::hash::HashMap::default());
     /// The class of the `Expando`s, registered by the same lines.
     static EXPANDOS: RefCell<crate::hash::HashSet<i64>> = RefCell::new(crate::hash::HashSet::default());
     /// The description of the last refused message.
@@ -660,6 +788,21 @@ enum Outside {
     Kind(String),
 }
 
+/// What a class has to do with the hash codes of the keys of a table.
+#[derive(Clone, Copy, PartialEq)]
+enum Hashes {
+    /// A `_Map` or a `_Set`, with a key at each so many positions of its data: where a message
+    /// arrives, its index is made again with the hash codes of the keys.
+    IndexedAgain(usize),
+    /// A table with functions of the program, whose copy keeps the index; 0 when its keys are
+    /// in entries.
+    Kept(usize),
+    /// An entry of a `HashMap` or a `HashSet`, which keeps the hash code of its first field.
+    Entry,
+    /// The `hashCode` of its instances is of the program.
+    OfTheProgram,
+}
+
 /// Registers a class that no message carries or whose instances a message treats in another
 /// way, from its line of the RTI table (`emit_native/src/lower/unsendable.rs`). The
 /// description is the VM's without the private library suffix and without the retaining path.
@@ -676,10 +819,20 @@ fn register_unsendable_class(class: i64, line: &str) {
     if let Some(outside) = outside {
         OUTSIDE.with(|o| o.borrow_mut().insert(class, outside));
     }
+    let hashes = match kind {
+        "X" => rest.parse().ok().map(Hashes::IndexedAgain),
+        "H" => rest.parse().ok().map(Hashes::Kept),
+        "Y" => Some(Hashes::Entry),
+        "Q" => Some(Hashes::OfTheProgram),
+        _ => None,
+    };
+    if let Some(hashes) = hashes {
+        HASHES.with(|t| t.borrow_mut().insert(class, hashes));
+    }
     if kind == "I" {
         IMMUTABLE.with(|i| i.borrow_mut().insert(class));
     }
-    if matches!(kind, "I" | "N" | "X" | "T") {
+    if matches!(kind, "I" | "N" | "X" | "T" | "H" | "Y" | "Q") {
         return;
     }
     if kind == "B" {
@@ -992,9 +1145,10 @@ fn copy_to_graph(root: i64, carry: Carry) -> Result<Graph, IllegalMessage> {
                 .collect();
         }
         // What the VM shares has one hash, here and there.
+        let all = reached.a_key_reads_identity_hashes(&heap);
         let shared = reached.map.iter().filter_map(|(&h, &i)| {
             let hash = heap.read_identity_hash(h)?;
-            shared_in_the_vm(&heap, h).then_some((GValue::No(i), hash))
+            (all || shared_in_the_vm(&heap, h)).then_some((GValue::No(i), hash))
         });
         let hashes = shared.collect();
         for &(i, target) in &reached.references {
@@ -1925,13 +2079,13 @@ fn redo_copied_expandos(g: &Graph, handles: &[i64]) {
     HEAP.with(|heap| heap.borrow_mut().pop_frame(frame));
 }
 
-/// Copied `_Map`/`_Set` arrive with the source's `_index`, computed with
-/// the identity hashes there (here the hash is the address, `heap.rs`
-/// `identity_hash`): like the VM (`runtime/vm/object_graph_copy.cc`,
+/// Copied `_Map`/`_Set` and identity tables arrive with the source's `_index`, computed with
+/// the identity hashes there (a copy gets its own, `heap.rs` `identity_hash`, unless
+/// [`Reached::a_key_reads_identity_hashes`]): like the VM (`runtime/vm/object_graph_copy.cc`,
 /// `CopyLinkedHashBase` + `_rehashObjects`), the index is rebuilt at the destination
 /// when some key may have another hash. The decision and the rebuild belong to
 /// Dart (`_dartforgeRebuildCopiedIndex`, `native_sdk/collection/
-/// compact_hash.dart`): -1 for an object that is not a `_Map`/`_Set` (the whole class
+/// compact_hash.dart`): -1 for an object that is none of them (the whole class
 /// is left out from then on). The nodes stay rooted in the
 /// frame of [`materialize`].
 ///
@@ -2232,6 +2386,71 @@ mod tests_owners_materialization {
         });
     }
 
+    /// A copy has the identity hashes of the original only when the hash code of a key may
+    /// come from one.
+    #[test]
+    fn the_identity_hashes_go_with_the_keys_that_read_them() {
+        use crate::layout::cid;
+        const PLAIN: i64 = 9_000_007;
+        const OWN: i64 = 9_000_008;
+        const MAP: i64 = 9_000_009;
+        const CUSTOM: i64 = 9_000_010;
+        const ENTRY: i64 = 9_000_011;
+        register_unsendable_class(OWN, "Q");
+        register_unsendable_class(MAP, "X 2");
+        register_unsendable_class(CUSTOM, "H 2");
+        register_unsendable_class(ENTRY, "Y");
+        let previous = HEAP.with(|h| h.replace(Heap::new(true)));
+        // How many hashes go with a table of one entry whose key is of class `key` and holds
+        // an object whose hash was read.
+        let hashes = |table: i64, key: i64| {
+            let (frame, table) = HEAP.with(|h| {
+                let mut h = h.borrow_mut();
+                let frame = h.push_frame_with_slots(3);
+                let read = h.new_object(PLAIN, &[(0, false)]);
+                h.set_root(frame, 0, read);
+                h.identity_hash(read).expect("object");
+                let key = if key == 0 {
+                    h.allocate_str("key")
+                } else {
+                    h.new_object(key, &[(read, true)])
+                };
+                h.set_root(frame, 1, key);
+                let held = if table == ENTRY {
+                    key
+                } else {
+                    h.ref_list(cid::LIST, &[key, read])
+                };
+                h.set_root(frame, 2, held);
+                (frame, h.new_object(table, &[(held, true)]))
+            });
+            let graph = copy_to_graph(table, Carry::Copy).ok().unwrap();
+            HEAP.with(|h| h.borrow_mut().pop_frame(frame));
+            graph.hashes.len()
+        };
+        for (table, key, expected) in [
+            (PLAIN, OWN, 0),
+            (MAP, 0, 0),
+            (MAP, PLAIN, 0),
+            (MAP, OWN, 1),
+            (CUSTOM, 0, 0),
+            (CUSTOM, PLAIN, 1),
+            (ENTRY, PLAIN, 1),
+        ] {
+            assert_eq!(hashes(table, key), expected, "{table} {key}");
+        }
+        HASHES.with(|t| {
+            let mut t = t.borrow_mut();
+            for class in [OWN, MAP, CUSTOM, ENTRY] {
+                t.remove(&class);
+            }
+        });
+        OUTSIDE.with(|o| o.borrow_mut().remove(&MAP));
+        HEAP.with(|h| {
+            h.replace(previous);
+        });
+    }
+
     /// A `StringBuffer` writes into the string that it holds, so its copy has one of its own;
     /// the other strings are shared, also those of its other fields.
     #[test]
diff --git a/crates/runtime/tests/message_state.rs b/crates/runtime/tests/message_state.rs
index e4fd7966573ed858771f852385de3c4e41063e1b..4b364fe4783d96a14c85bf6ec8d32e75185a8836 100644
--- a/crates/runtime/tests/message_state.rs
+++ b/crates/runtime/tests/message_state.rs
@@ -93,7 +93,7 @@ const ABOUT_OBJECTS: &[(&str, &str)] = &[
     ),
     (
         "layout.rs flags::HASHED",
-        "not copied, as in the VM; `Isolate.exit` moves it (`Graph::hashes`)",
+        "`Graph::hashes`: when the hash code of a key may read it; always in `Isolate.exit`",
     ),
     (
         "layout.rs flags::OUT_OF_LINE",
@@ -105,7 +105,7 @@ const ABOUT_OBJECTS: &[(&str, &str)] = &[
     ),
     (
         "space.rs Page.hashes",
-        "not copied, as in the VM; `Isolate.exit` moves it (`Graph::hashes`)",
+        "`Graph::hashes`: when the hash code of a key may read it; always in `Isolate.exit`",
     ),
     (
         "types.rs static TYPE_OBJECTS",
@@ -149,6 +149,7 @@ const NOT_ABOUT_OBJECTS: &[&str] = &[
     "natives_developer.rs static EXTENSIONS",
     "natives_lists.rs static HELPERS",
     "ports.rs static EXPANDOS",
+    "ports.rs static HASHES",
     "ports.rs static IMMUTABLE",
     "ports.rs static NOT_SENDABLE",
     "ports.rs static OPEN_PORTS",
diff --git a/docs/BUGS-DART-UPSTREAM.md b/docs/BUGS-DART-UPSTREAM.md
index 3f2f0247dd74440e6ded70ee7f1753d4da3ec32b..ea39298f5bb741bc1635ce0b0bbd3171ceafba6b 100644
--- a/docs/BUGS-DART-UPSTREAM.md
+++ b/docs/BUGS-DART-UPSTREAM.md
@@ -2523,8 +2523,8 @@ void main() async {
 
 - **Expected:** `[true, 1, true]`: the message copies the map and its keys, and a key of the copied map is in it.
 - **Actual:** The VM 3.6.2 and 3.14.5 print `[false, null, false]`.
-- **Notes:** The keys have no `hashCode` of their own. The same happens with `HashMap<Key, int>()`, and when the message goes to the isolate that sent it. A map literal and a `SplayTreeMap` with the same keys find them. The lookup of a key fails; the iteration is right.
-- *Origem:* 31/12/2026, um programa da rodada 3 (r75). O dartforge responde o mesmo que a VM.
+- **Notes:** The keys have no `hashCode` of their own. The same happens with `HashMap<Key, int>()`, and when the message goes to the isolate that sent it. A map literal and a `SplayTreeMap` with the same keys find them. The lookup of a key fails; the iteration is right. A map or set literal is indexed again on arrival, one table after the other, and that fails too: a `hashCode` that reads another map of the same message, which comes after its own, throws `NoSuchMethodError: The getter 'length' was called on null`; a `hashCode` that adds to its own map loses its key; an iterator of a set literal, sent with the set, throws `ConcurrentModificationError` at the first `moveNext()`.
+- *Origem:* 31/12/2026, um programa da rodada 3 (r75). No dartforge todos acham as próprias chaves (N231; `corpus/native/938`, `940` e `1338`).
 
 ### UP128
 
diff --git a/native_sdk/collection/compact_hash.dart b/native_sdk/collection/compact_hash.dart
index 8ed2a7056e5047e7971264d739317b45e28327d9..963b1a07c45d1098e66829b5e1c30f2ce29203a3 100644
--- a/native_sdk/collection/compact_hash.dart
+++ b/native_sdk/collection/compact_hash.dart
@@ -107,36 +107,94 @@ void _rehashObjects(List objects) {
 // origin's `_index`. Like the VM (`object_graph_copy.cc`,
 // `CopyLinkedHashBase` with `MightNeedReHashing`, and `_rehashObjects` above),
 // the index is rebuilt when some key may have another hash at the destination
-// — strings, numbers, bool and null have a structural hash. Returns -1 for an
-// object that is not a `_Map`/`_Set`, 1 when it rebuilt and 0 when it did not need to.
+// — strings, numbers, bool and null have a structural hash. Until it is whole, the
+// table answers with the one it came with. So is that of an identity table.
+// Returns -1 for an object that is none of them, 1 when it rebuilt and 0 when it did
+// not need to.
 @pragma("vm:entry-point")
 int _dartforgeRebuildCopiedIndex(Object object) {
   final int step;
+  bool byIdentity = false;
   if (object is _Map) {
     step = 2;
   } else if (object is _Set) {
     step = 1;
+  } else if (object is CompactLinkedIdentityHashMap) {
+    step = 2;
+    byIdentity = true;
+  } else if (object is CompactLinkedIdentityHashSet) {
+    step = 1;
+    byIdentity = true;
   } else {
     return -1;
   }
-  final h = internal.unsafeCast<_HashVMBase>(object);
-  final data = h._data;
-  final used = h._usedData;
-  for (int i = 0; i < used; i += step) {
-    final keyArg = data[i];
-    if (_HashBase._isDeleted(data, keyArg) ||
-        keyArg == null ||
-        keyArg is String ||
-        keyArg is num ||
-        keyArg is bool) {
-      continue;
+  final table = internal.unsafeCast<_HashBase>(object);
+  // A `hashCode` or an `==` of the program may change the table, which then has the
+  // change in the index it came with: that one is read again, once.
+  again:
+  for (int turn = 0; turn < 2; turn++) {
+    final List data = table._data;
+    final int used = table._usedData;
+    int first = 0;
+    while (first < used) {
+      final Object? key = data[first];
+      if (!_HashBase._isDeleted(data, key) &&
+          key != null &&
+          key is! String &&
+          key is! num &&
+          key is! bool) {
+        break;
+      }
+      first += step;
+    }
+    if (first >= used) return turn;
+    final int size = table._index.length;
+    final int sizeMask = size - 1;
+    final int maxEntries = size >> 1;
+    final int hashMask = table._hashMask;
+    final index = new Uint32List(size);
+    int checkSum = table._checkSum;
+    // The data stay where they are: an iterator that came along goes on.
+    for (int d = 0; d < used; d += step) {
+      final Object? key = data[d];
+      if (_HashBase._isDeleted(data, key)) continue;
+      final int fullHash = byIdentity ? identityHashCode(key) : key.hashCode;
+      if (table._isModifiedSince(data, checkSum)) continue again;
+      final int hashPattern = _HashBase._hashPattern(fullHash, hashMask, size);
+      int i = _HashBase._firstProbe(fullHash, sizeMask);
+      int same = -1;
+      for (int pair = index[i];
+          pair != _HashBase._UNUSED_PAIR;
+          pair = index[i]) {
+        final int entry = hashPattern ^ pair;
+        if (entry < maxEntries) {
+          final Object? other = data[entry * step];
+          final bool equal = byIdentity ? identical(key, other) : key == other;
+          if (table._isModifiedSince(data, checkSum)) continue again;
+          if (equal) {
+            same = entry * step;
+            break;
+          }
+        }
+        i = _HashBase._nextProbe(i, sizeMask);
+      }
+      if (same < 0) {
+        index[i] = hashPattern | (d >> (step - 1));
+        continue;
+      }
+      // Equal to one before it, like a second store: the first key, the last value.
+      if (step == 2) {
+        data[same + 1] = data[d + 1];
+        _HashBase._setDeletedAt(data, d + 1);
+      }
+      _HashBase._setDeletedAt(data, d);
+      ++table._deletedKeys;
+      checkSum = table._checkSum;
     }
-    h._hashMask = _HashBase._UNINITIALIZED_HASH_MASK;
-    h._deletedKeys = 0;
-    internal.unsafeCast<_HashBase>(object)._regenerateIndex();
+    table._index = index;
     return 1;
   }
-  return 0;
+  return 1;
 }
 
 // Common interface for [_HashFieldBase] and [_HashVMBase].
```
APIs, na árvore com os dois:
- `copy_to_graph`, `Graph::hashes`: `crates/runtime/src/ports.rs:1082`
- `Reached::a_key_reads_identity_hashes`, `keys` (novos): `crates/runtime/src/ports.rs:614`
- `GNode::visit_held` (novo): `crates/runtime/src/ports.rs:150`
- `has_hash_code_of_the_program` (novo): `crates/emit_native/src/lower/unsendable.rs:156`
- `full_linearization`: `crates/emit_native/src/lower/members.rs:90`
- `register_unsendable_class`: `crates/runtime/src/ports.rs:809`
- `redo_copied_indices`: `crates/runtime/src/ports.rs:2094`
- `shared_in_the_vm`: `crates/runtime/src/ports.rs:240`
- `materialize`: `crates/runtime/src/ports.rs:1796`
- `with_isolate_entry`: `crates/runtime/src/isolates.rs:1062`
- `Heap::read_identity_hash`: `crates/runtime/src/heap.rs:4027`
- `line` das classes: `crates/emit_native/src/lower/unsendable.rs:87`
- `_dartforgeRebuildCopiedIndex`: `native_sdk/collection/compact_hash.dart:115`

## 9. Discussão
Uma leitura da sonnet (`fichas/copia-de-mensagem.sonnet.md`), CHANGE, feita numa cópia mais antiga da árvore. Rodei os programas dela nas duas VMs (`out/msg/revA.dart`, `revB.dart`, `revC.dart`).

| ponto | resposta |
|---|---|
| A. com um `HashMap` só de textos, ou duas tabelas, todas as cópias de um objeto ficavam com o mesmo `hashCode`: num conjunto por identidade, lento | **certo**. Nas VMs cada cópia tem o seu. A regra agora é estreita (seção 4) e os mapas por identidade são refeitos na chegada. Caso 1364 |
| B. uma tabela só, cuja chave lê a própria tabela | **certo**: as VMs acham a chave, o desenho anterior não. A regra nova olha o que a chave alcança, e não quantas tabelas há. Caso 1364 |
| `found.push(0)` cai em `block_node` | não na nossa base: a volta pula o 0 (`if h != 0`, `copy_to_graph`) |
| `Isolate.exit` ou `kill` dentro de um `hashCode` no `spawn` seria dado como "Failed to deserialize" | as duas VMs dizem exatamente isso, e o `Isolate.exit` ainda entrega a mensagem. Hoje o nosso `spawn` nunca completa. Caso 1364 |
| recarga: uma classe que deixa de estender `StringBuffer` continua marcada | certo, e inofensivo: um texto é copiado onde podia ser dividido |
| índice de tamanho 1 com a tabela cheia faria a volta não acabar | não existe: toda tabela com entrada tem índice de 8 ou mais (`_init`, `_quickCopy` e `_regenerateIndex`) |
| comentário velho sobre o endereço | corrigido |

