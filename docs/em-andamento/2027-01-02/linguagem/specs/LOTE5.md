# Lote 5 v21: uma especificação curta por diff (código escrito e revisto antes da regra)

Issues que fecha: #255 (js237), #198 (fe80), #12 e #18 (fe11), #81 (N104, dentro do fe11, caso 578), #35 (js141 e js141-names), #5 e #6 (fe30), #299 e #313 (n32). Da #199 fecha só a primeira parte (fe81); a segunda está em `FE81-NOMES.md`.

**Código:** os dez diffs de `target/tmp-lang/saved/lote5-v21/` (árvore e55e3fe6), sobre eb8cf7fec, com o `.msg` de cada um e `SHA256SUMS`. O v21 tem o mesmo código do v20: só mudam dois comentários do js116, o `.msg` dele e os documentos. A seção "v20" diz o que mudou em relação ao v19. A seção "v19" diz o que mudou em relação ao v18, e a "v18", o que mudou em relação ao v17, que foi o conjunto provado. Ordem: js237, fe80, fe81, n32, fe11, js141, js116, js141-names, fe30, docs.

**Provado no v17, e não no v18, no v19, no v20 nem no v21:** longa 53143933696, 24 de 24; CircleCI f84e56ba; curtas 14d9d138 e cd756c3d; testes de crate 805b57f7; `changed_sdk` 3.6.2 limpo e 3.14.5 com as 24 linhas conhecidas. **Não rodado:** a comparação byte a byte em -O4 do js237 e a suíte oficial de linguagem; ficam para a fase 6.

Vale para todos: `effects.tsv`, `ownership.tsv`, os contratos e `selected_sdk_manifest.json` não mudam. Nenhum diff muda os quatro modos de memória, a saída legacy nem código próprio de Linux ou Windows.

## js237 (#255): factory que redireciona para extension type por um alias
1. **Causa.** `class_of_element` (`crates/world/src/impact.rs`) só reconhecia `Type::Interface` no tipo de um `typedef`. Com `typedef A = Target; factory F.x(int x) = A.make;`, a varredura não marcava `Target`, a poda o retirava e o programa parava com TypeError.
2. **Oficial.** No Kernel o destino do redirecionamento já é o construtor, sem o alias; não há função a portar.
3. **Regra.** O tipo de um alias leva à sua declaração, seja classe ou extension type, com ou sem prefixo, no redirecionamento, na chamada, no estático e no construtor guardado como valor. Não vale para alias de função, registro ou variável de tipo, que não têm construtor.
4. **Lugares.** JS de produção e nativo (a mesma poda, por `native_world.rs`). O JS de desenvolvimento não poda.
5. **Previsto.** Só cresce o conjunto de código mantido, e só em programa com alias de extension type, em redirecionamento ou em `new`/`const`. Ali a poda passa a conhecer o construtor chamado (`callee_of`, `world/src/impact.rs:322`), e o texto em volta pode mudar. Os outros programas devem ficar idênticos byte a byte; a comparação em -O4 ainda não rodou.
6. **Mesa.** Casos 981 (formas do redirecionamento), 983 (outras posições do alias) e 984 (alias atrás de prefixo, UP136).

## fe80 (#198): endereço de uma diretiva
1. **Causa.** O texto da diretiva era comparado sem a normalização de `Uri.parse`: `Package:p/a.dart` não começava com `package:`, e `#f` ia para o nome do arquivo.
2. **Oficial.** `Uri.parse` e `_removeDotSegments` de `dart:core`; `PackageConfig.resolve`.
3. **Regra.** `package_address` normaliza esquema, escapes e pontos, em `package:` e em `dart:`. Um endereço com fragmento não nomeia arquivo. Em `a.dart?q`, `a.dart/` e `package:/p/a.dart`, a compilação recusa e o `analyze` aceita, cada um como o seu par.
4. **Lugares.** `elements/src/load.rs` e `config.rs`, lidos por todos os comandos. Nenhum emissor muda.
5. **Previsto.** Endereço simples segue pelo caminho antigo sem cópia (`Cow::Borrowed`); nenhum texto gerado muda. Passam a ser recusados `#f` e `package:p/../lib/a.dart`.
6. **Mesa.** `package_addresses_as_the_official_tools_read_them`: endereços aceitos e recusados, de `lib/` e de `test/`, nos dois comandos.

## fe81 (parte da #199): `part` de outra biblioteca no `analyze`
1. **Causa.** Os três erros já eram calculados, mas não estavam na lista de códigos conferidos (`analysis/verified.txt`), e por isso não eram mostrados.
2. **Oficial.** `LibraryAnalyzer` do analisador, 3.6.2 e 3.14.5, em 17 formas de endereço.
3. **Regra.** `duplicate_part`, `part_of_different_library` e `part_of_unnamed_library` são publicados.
4. **Lugares.** Só a saída do `analyze`. Compilação, JS e nativo não mudam.
5. **Previsto.** Um projeto com esses erros passa a mostrá-los. Falta o "Undefined name" do que só essa parte declara (#199 continua aberta).
6. **Mesa.** `a_part_of_another_library_is_reported`, com biblioteca com nome e sem nome.

## n32: cinco respostas do front end (N32 a N36)
1. **Causa.** N32: a regra `flatten` estava escrita três vezes, e as cópias dos emissores perdiam o `?`. N33: num ciclo `X extends FutureOr<X>`, `is_subtype` respondia "sim" ao reencontrar a pergunta que ainda estava aberta (`types/src/subtyping.rs:58`). N34: a cláusula `Function` era guardada antes do 3.0. N35: as listas de palavras do parser não eram as do CFE. N36: `dynamic` e `Never` não têm elemento, e o prefixo e o `show`/`hide` não os viam.
2. **Oficial.** `TypeEnvironment.flatten` e `AwaitExpression.runtimeCheckType`; `checkAsyncAwaitYieldAsIdentifier`; `computeRest` (`type_info_impl.dart`).
3. **Regra.** A inferência grava o tipo do `await` e os emissores só o leem. O que as regras de subtipo não derivam é "não". Antes do 3.0, `Function` nessas cláusulas é `Object`.
4. **Lugares.** Parser, outline, tipos e os dois emissores (`expr.rs`, `async_sm.rs`).
5. **Previsto.** Muda o texto de um `await` cujo tipo ganhou `?` ou cujo valor precisa do teste. O `await` de `null`, de `Never`, de um record ou de uma função não ganha teste: nenhum valor desses tipos é um futuro, e o resultado é o mesmo (o CFE pede o teste ali também, `inference_visitor.dart:992-1003` no 3.14.5). Passam a ser recusados: `await` e `yield` como nome em corpo assíncrono, `dynamic` escondido e `Object o = x` no ciclo. A linha do caso 521 em `production_levels.tsv` segue o dart2js.
6. **Mesa.** Casos 520 a 524, 958, 959, 1032 e `bounds_that_name_their_variable`. Risco aceito: `await as int` e `Function() async {}` continuam aceitos (UP60).

## fe11 (#12, #18): tipos padrão, tipos de função genéricos e constantes
1. **Causa.** Cada lugar calculava os tipos padrão por conta própria e caía em `dynamic`; dois tipos de função iguais a menos dos nomes têm `TypeId` diferentes e eram comparados pelo identificador; `Type::Intersection` não guardava o `?`. Cada FE tem a sua causa em `docs/PENDENCIAS.md`.
2. **Oficial.** `calculateBounds` e `BuilderMixinInferrer.infer`, `FunctionType ==`, `inferRedirectingFactoryTypeArguments` e `_finishJoinedPatternVariables`, do CFE.
3. **Regra.** `default_types` (`types/src/ops.rs`) calcula uma vez, `TypeParameterData::default_type` guarda, e todos leem. `same_type` compara a menos dos nomes. Onde o oficial erra (UP30, UP31, UP43, UP45), seguimos a especificação, com `sdk-wrong` no caso.
4. **Lugares.** Parser, tipos, constantes, poda (`world/src/constants.rs`), JS e nativo. O nativo e o JS leem o mesmo dado. Encontro com a N257, que já está no main: o membro de extensão guardado como valor lê o tipo padrão da declaração, e a FE11 só muda como ele é calculado (caso 1008).
5. **Previsto.** Muda o texto de classe genérica crua, constante dobrada e chamada dinâmica sem argumentos de tipo. Em -O3 e -O4 os casos 571, 587, 590, 713 e 1008 diferem da VM, como no dart2js. Passam a ser recusados os programas da lista `rejection/cfe_3_6_2.txt`, todos com o veredito do CFE.
6. **Mesa.** Casos 525, 526, 570 a 592, 696, 713, 714, 719, 720, 982, 1008, 1062 e 1064.
7. **Caso 1008 contra o dart2js do mesmo nível** (3.6.2 e 3.14.5, iguais entre si). Em -O3 e -O4 ninguém lança `TypeError`, nem nós nem ele: por isso a linha em `production_levels.tsv`. Os tipos escritos diferem: nós damos o da VM (`List<int>`), e o dart2js dá `List<dynamic>`. Em -O1 o dart2js lança 45 `TypeError` e nós 6, os mesmos da VM.

## js141 (parte da #35): membro escrito no lugar da chamada
1. **Causa.** `inline_getter`, `inline_setter` e `call_inline` perguntavam `is_subtype`, que responde "sim" para `dynamic` e para `List<dynamic>` no lugar de `List<int>`; o corpo entrava sem o teste.
2. **Oficial.** O CFE já escreveu a conversão (`AsExpression`) no corpo do membro, então o dart2js a leva junto quando escreve o corpo no lugar da chamada.
3. **Regra.** Sem teste só quando `proves_subtype` prova o tipo, ou quando a função confia nas suas conversões (-O3, -O4). O corpo inteiro escrito no lugar usa a política do membro, e não a de quem chama.
4. **Lugares.** Cinco arquivos de `emit_js`. O nativo não usa este código.
5. **Previsto.** Alguns membros com `dynamic` deixam de ser escritos no lugar da chamada, e sobra a chamada com o teste. Com tipos provados, o texto é o mesmo. `proves_subtype` também responde "não" a relações verdadeiras que ele não sabe provar (função genérica com outros nomes de parâmetro, mais de 16 níveis): ali também sobra a chamada, correta e mais longa.
6. **Mesa.** Caso 699: getter, setter, método, closure e índice.

## js116: `await` de um futuro escrito pelo programa
1. **Causa.** `_awaitOnObject` passava ao `then` uma função `(dynamic) => void`; um `then` com valor de outro tipo seguia, e uma variável `String` ficava com um `int`.
2. **Oficial.** VM, `_SuspendState._awaitUserDefinedFuture` e `_handleException`. O dart2js aceita o valor errado (UP51).
3. **Regra.** Em -O1 e -O2 a função de continuação tem o tipo `(T) => dynamic` do próprio futuro: **nesses dois níveis somos mais estritos que o dart2js, de propósito.** Em -O3 e -O4, que tiram os testes implícitos, o valor não é conferido, como no dart2js. Em todos os níveis, depois que um `then` lança, a função termina na hora, com esse erro, com outro ou com um valor; se ela já terminou, o erro vai para a zona. Nada é escrito no erro. Não vale para `_Future`, cujo valor já é garantido.
4. **Lugares.** `sdk_patches.rs` (produção), `patch_dart_sdk` (desenvolvimento), `async_machine.rs` e `body.rs` (o completador no `await`), os dois `filter.rs` (`user_futures`), `own_sdk.rs` (`extractTypeArguments`), `production_levels.tsv`. Por tocar em `sdk_patches.rs`, exige `changed_sdk` no 3.6.2 e no 3.14.5. No nativo falta o mesmo (N95, caso 597).
5. **Previsto.** O `await` de um futuro do programa fica 16% a 27% mais lento que antes (cerca de 20 ns), e o caminho antigo dava resultado errado. **Contra o dart2js 3.14.5** (25/12, milissegundos para 300 mil `await` de um futuro do programa):

   | | antes | com o teste | dart2js |
   |---|---|---|---|
   | node -O2 | 38 | 44 | 55 |
   | Chrome -O2 | 33 | 39,5 | 54,6 |
   | node -O3 | 30 | 37 | 19 |
   | Chrome -O3 | 25 | 29,9 | 18 |
   | node -O4 | 30 | 38 | 19 |
   | Chrome -O4 | 25 | 30,6 | 18,8 |

   A medição nova, com 3.6.2 e 3.14.5 nos quatro níveis, está na fila e substitui esta tabela. O `await` dos futuros da biblioteca não muda.

   **Regra do coordenador.** Em -O1 e -O2 o teste fica, mesmo que a medição nova nos ponha atrás; nesse caso ele fica mais barato, e não sai. Em -O3 e -O4 só sai se o dart2js também não conferir o valor.

   **Prova pelo fonte do dart2js** (`lib/_internal/js_runtime/lib/async_patch.dart`): `_awaitOnObject` cria `FutureOr<dynamic> Function(dynamic) thenCallback` (`:286` no 3.6.2; `:312` no 3.14.5) e chama `object.then(thenCallback, onError: errorCallback)` (`:300`; `:328`). A função aceita qualquer valor, e nada ali depende do nível. **Prova pelo programa** (01/01, `Wrong.then` entrega `1` a um `await` de `Future<String>`):

   | | 3.6.2 | 3.14.5 |
   |---|---|---|
   | VM | `TypeError` | `TypeError` |
   | dart2js -O1, -O2, -O3, -O4 | aceita: um `int` numa variável `String` | aceita, igual |

   No mesmo programa, o nosso main aceita o valor de -O1 a -O4, e com o teste (-O1) dá `TypeError`, como a VM. O dart2js aceita o valor nos quatro níveis das duas versões; por isso a v18 tira o teste em -O3 e -O4.

   A lentidão em -O3 e -O4 que existe também sem o teste é outro defeito. A #34 (JS140) já o descreve, medida com futuros da biblioteca; falta comparar o JavaScript para saber se a causa é a mesma no futuro escrito pelo programa.
6. **Mesa.** Casos 597 (valor errado), 598 (`then` que lança, e o erro trocado ou engolido), 1013 (`then` que converte a continuação) e 1047 (o erro relançado em outra função).

## js141-names (fecha a #35): dois nomes para duas perguntas
1. **Causa.** Uma só função respondia "cabe, talvez com teste" e "está provado". Foi a origem da JS124 e da JS141.
2. **Oficial.** Não há par: é a organização do nosso emissor.
3. **Regra.** `fits_with_check` escolhe entre tipos; `proves_subtype` é a única que dispensa um teste.
4. **Lugares.** Trocam de pergunta, e não só de nome: `null as T` e a promoção local (`expr.rs`), o teste relacional de padrão (`pattern.rs`) e `covariance_stubs` (`own_sdk.rs`), que volta à pergunta antiga quando nada é provado.
5. **Previsto.** `null as T` não muda de texto. Na promoção local e no padrão pode aparecer um teste a mais, nunca um a menos. Em `covariance_stubs` muda qual assinatura é escolhida quando uma delas é provada menor que as outras. O resto é igual.
6. **Mesa.** Caso 700, com os 144 lugares em que a linguagem converte um `dynamic`.

## fe30 (#5): limites de um alias, e o nome usado no próprio valor inicial
1. **Causa.** O tipo gravado já vem expandido: `A<String>`, com `typedef A<T extends num> = List<T>`, era conferido como `List<String>`. `for (var x = x;;)` resolvia o valor antes de declarar o nome.
2. **Oficial.** `findTypeArgumentIssues` do Kernel, chamada pelo CFE sobre o tipo como foi escrito.
3. **Regra.** O alias é conferido pelo nome escrito (`check_alias`), também dentro de outro alias, de um tipo de função e de um registro, e nos nomes crus.
4. **Lugares.** `types/src/bound_checks.rs` e `inference/statements.rs`. O `analyze` já fazia isso com os tipos decorados e não muda. Nenhum texto gerado muda.
5. **Previsto.** Recusas novas, todas da lista do CFE; e três formas com registro que eram recusadas e o CFE aceita.
6. **Mesa.** `rejection/cfe_3_6_2.txt`: linhas recusadas, e os programas aceitos com `Never`, `dynamic`, `Object?`, `void` e nomes crus. Os aceitos são a defesa contra recusar programa válido.

## docs
Só texto: linhas de `PENDENCIAS.md` e entradas de `BUGS-DART-UPSTREAM.md`.

# v20: o que mudou em relação ao v19

Saiu da leitura do sonnet sobre o v19 (`LOTE5-V19.sonnet.md`). Mudam três diffs: `js237`, `fe80` e `docs` (só a linha da N303). Os outros sete têm o mesmo sha256. Não foi compilada.

| Diff | Arquivo | Mudança |
|---|---|---|
| js237 | `world/src/impact.rs`, `static_target` | um nome que resolve a parâmetro, variável local, parâmetro de tipo, membro ou membro de extensão não é classe, extensão nem prefixo; `p.C` só é estático quando `p` é mesmo o prefixo |
| js237 | `corpus/js/1074` | caso novo |
| fe80 | `elements/src/load.rs`, `has_scheme` (nova) e `resolve_relative_to_package` | `:` só marca um esquema antes do primeiro `/`, `?` ou `#` |
| fe80 | `parity/src/analysis.rs`: `uri_in_package`, `resolve_directive_uri`, `part_without_part_of`, `directive_without_target` | a mesma pergunta, no lugar de `contains(':')` |
| fe80 | `parity/tests/analyzer_rules.rs` | linha `uri_colon.dart` |

## Objeções do sonnet ao v19, uma a uma

| | Objeção | Resposta | Prova |
|---|---|---|---|
| A | js237: `p.A.nome()` com `p` parâmetro é lido como acesso à classe do import, e o método sai do programa | **Aceita, e é pior do que ele disse.** Já acontece no main com a classe direta (N303, #336), e o v19 passaria a errar também com o alias | no nativo do main, `NoSuchMethodError` em programa que a VM e o dart2js dos dois SDKs aceitam. Com `DARTFORGE_JSPROD_STATIC_SELECTORS=0`, que só desliga essa pergunta, o mesmo binário acerta no JIT. Em produção JavaScript o resultado está certo em -O1 a -O4: o verificador devolve o método ("selector `zzRun` used in the text and pruned") |
| B | js116: um `then` que lança depois de entregar o valor | **Sem mudança.** O resultado da função fica e o erro vai para a zona | rodado |
| 3a | fe80: o `analyze` tem testes próprios de `:`, e `c.dart#x:y` passa | **Aceita.** O meu teste só olhava o carregamento | os dois SDKs dão `URI_DOES_NOT_EXIST`; o main não dá nada |
| 3b | js116: as trocas no texto do SDK podem falhar caladas | **Sem mudança aqui.** O coordenador conferiu que cada uma casa uma vez nos dois SDKs. A do `dart_sdk.js` da 3.14.5 em desenvolvimento está com o accc | leitura do coordenador |
| 3c | fe11: `demote` e `ty_of` perderiam o `?` de `X` | **Recusada.** `demote` copia `nullable` da promoção (`types/src/ops.rs:2127`), e `ty_of` faz `with_nullable(true)` (`emit_js/src/ctx.rs`, braço de `Type::Intersection`) | `var y = x; y = null;` com `T?` e com `T`: mesma saída na VM, no dart2js e nos nossos dois binários |
| 1 | js237: `class_of_element` não veria extension type | **Recusada.** O braço `ExtensionType` está no diff desde o v17 | leitura |
| 5 | js116: passar sempre o completador | **Recusada.** Aumenta o texto de todo `await` de programa que não cria futuro próprio, sem ganho | |

**Consequência prevista da N303.** Em produção JavaScript o verificador passa a ter menos a devolver nesses programas; o texto dos outros não muda, porque um prefixo, uma classe ou uma extensão de verdade resolvem como antes. Nos corpos que o tipador não visita (`get_resolved` vazio) a procura pelo nome continua.

**Fica fora, com número próprio (FE99, #337):** o `analyze` aceita `http://…`, `x:y.dart`, `file:none.dart`, `:c.dart` e `1:c.dart`, e em `part` mostra outro endereço no texto do erro. Já é assim no main. Ficha separada.

## Leitura do v20

O sonnet leu só o que mudou (`LOTE5-V20.sonnet.md`) e não achou problema. Um efeito que ele notou: `import '//host:80/a.dart'`, inválido, que o `analyze` deixava passar, agora dá `URI_DOES_NOT_EXIST`. O neon lê quando a cota voltar.

**Rodado depois, no main:** com `DARTFORGE_JSPROD_STATIC_SELECTORS=0`, o caso 1074 dá o mesmo que a VM no JIT, no executável e no executável com `--optimize`. A causa da N303 está confirmada nos três. A linha `uri_colon.dart` também foi rodada nas duas versões do `dart analyze`: `URI_DOES_NOT_EXIST` em 1:8 (20 caracteres) e em 2:8 (12).

## Onde cada teste novo ou mudado rodou

| Teste | 3.6.2 | 3.14.5 | Nossos binários |
|---|---|---|---|
| 1062 | VM, dart2js -O1 a -O4 | VM, dart2js -O1 a -O4 | `all5` recusa (esperado: o v19 corrige) |
| 1064 | VM, dart2js | VM, dart2js | produção -O1 e -O4 certas; nativo errado no main (relato da af63) |
| 1074 | VM, `analyze`, dart2js -O1 a -O4 | VM, `analyze`, dart2js -O1 a -O4 | produção -O1 a -O4 certas; nativo errado no main (JIT, AOT e AOT `--optimize`) |
| blocos da fe30 (`every`, `accepted`) | `dart run` e `dart analyze` | `dart run` e `dart analyze` | `base5` e `all5`, antes da correção |
| `c.dart?x:y` e `c.dart#x:y` (carregamento) | VM e `analyze` | VM e `analyze` | não rodou |
| `uri_colon.dart` (analisador) | as três formas, no `analyze`, em arquivos separados | idem | não rodou com a correção |

Nenhum teste rodou com o código do v20: ele não foi compilado.

## Código: do v19 para o v20

~~~~diff
--- /dev/null
@@ -0,0 +1,9 @@
+class C {
+  static String twin(int x) => 'static $x';
+}
+
+typedef A = C;
+
+extension X on int {
+  static String twin(int x) => 'extension $x';
+}
--- /dev/null
@@ -0,0 +1,76 @@
+// A parameter, a local or a member hides the import prefix, the class, the alias or
+// the extension of the same name: `p.C.name` and `C.name` are then calls on an object.
+import 'lib.dart' as p;
+import 'lib.dart';
+
+class W {
+  void ofPrefix(int x) => print('ofPrefix $x');
+  void ofField(int x) => print('ofField $x');
+  void ofClass(int x) => print('ofClass $x');
+  void ofStatic(int x) => print('ofStatic $x');
+  void ofExtension(int x) => print('ofExtension $x');
+  void ofLocal(int x) => print('ofLocal $x');
+  void ofAlias(int x) => print('ofAlias $x');
+  void torn(int x) => print('torn $x');
+  String twin(int x, {String y = 'd'}) => 'instance $x $y';
+  int written = 0;
+}
+
+class K {
+  final C = W();
+  final A = W();
+  final X = W();
+}
+
+class Fields {
+  final dynamic p = K();
+  final dynamic C = W();
+  static final dynamic A = W();
+
+  void go() {
+    p.C.ofField(1);
+    C.ofClass(2);
+    A.ofStatic(3);
+    print(C.twin(4));
+  }
+}
+
+extension Hidden on K {
+  dynamic get p => this;
+  dynamic get A => W();
+
+  void go() {
+    p.C.ofExtension(5);
+    A.ofExtension(6);
+  }
+}
+
+void ofParameter(dynamic p) {
+  p.C.ofPrefix(7);
+  print(p.C.twin(8, y: 'e'));
+  print(p.A.twin(9, y: 'f'));
+  print(p.X.twin(10, y: 'g'));
+  final f = p.A.torn;
+  f(11);
+  p.C.written = 12;
+  print(p.C.written);
+}
+
+void ofLocals() {
+  final dynamic p = K();
+  p.A.ofLocal(13);
+  final dynamic A = W();
+  A.ofAlias(14);
+}
+
+void main() {
+  print(p.C() is A);
+  print('${p.C.twin(15)}, ${p.A.twin(16)}, ${p.X.twin(17)}');
+  print('${C.twin(18)}, ${A.twin(19)}, ${X.twin(20)}');
+  print(W().twin(21));
+  W().torn(22);
+  ofParameter(K());
+  Fields().go();
+  K().go();
+  ofLocals();
+}
--- crates/elements/src/load.rs
@@ -1453,24 +1453,37 @@ pub(crate) fn normalize(p: &Path) -> PathBuf {
 
 /// `uri` is an absolute `file:` address (`file:///p/a.dart`).
 fn names_a_file(uri: &str) -> bool {
     uri.get(..5)
         .is_some_and(|scheme| scheme.eq_ignore_ascii_case("file:"))
 }
 
 /// The error of an address that no file can have.
 pub(crate) fn no_file_at(uri: &str) -> String {
     format!("no file has the address '{uri}'")
 }
 
+/// Does the address `uri` have a scheme? A `:` after the first `/`, `?` or `#` is text
+/// of the path, the query or the fragment.
+///
+/// ```
+/// use dartforge_elements::load::has_scheme;
+/// assert!(has_scheme("dart:core") && has_scheme("x:y.dart"));
+/// assert!(!has_scheme("./x:y.dart") && !has_scheme("a.dart?x:y") && !has_scheme("a.dart#x:y"));
+/// ```
+pub fn has_scheme(uri: &str) -> bool {
+    uri.find([':', '/', '?', '#'])
+        .is_some_and(|at| uri[at..].starts_with(':'))
+}
+
 /// An address without its query and fragment, and these two with their marks.
 pub(crate) fn split_tail(uri: &str) -> (&str, &str) {
     uri.split_at(uri.find(['?', '#']).unwrap_or(uri.len()))
 }
 
 /// [`file_of_uri`] for a directive. An empty query or fragment (`a.dart?`) is none.
 /// With `by_uri` (a compilation), no file has an address with a query or with a `/`
 /// at the end, as in the official compiler; without it, `a.dart?q` and `a.dart/` are
 /// `a.dart`, as in `dart analyze`. A fragment never names a file.
 pub fn file_of_directive(dir: &Path, uri: &str, by_uri: bool) -> PathBuf {
     let (path, tail) = split_tail(uri);
     let (query, fragment) = tail.split_once('#').unwrap_or((tail, ""));
@@ -1984,25 +1997,25 @@ fn file_uri(canonical: &Path, package_config: &PackageConfig) -> String {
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
     let (rel, tail) = split_tail(rel);
-    if rel.contains(':') || rel.starts_with("//") {
+    if has_scheme(rel) || rel.starts_with("//") {
         return None;
     }
     let body_node = base.strip_prefix("package:")?;
     if rel.is_empty() {
         return Some(format!("{}{tail}", split_tail(base).0));
     }
     let (package, rest) = body_node.split_once('/')?;
     let mut segs: Vec<&str> = rest.split('/').collect();
     segs.pop(); // the base file
     // `/x.dart` in a `package:` library: the package root (the VM and the
     // 3.6.2 analyzer resolve `package:p/src/a.dart` + `/x.dart` as
     // `package:p/x.dart`; checked with `dart run` and `dart analyze`).
--- crates/parity/src/analysis.rs
@@ -1521,45 +1521,45 @@ pub fn is_part(text: &str) -> bool {
     }
     false
 }
 
 /// The `package:` address of `uri`, a relative one in a directive of a file of
 /// the directory `base`, when that directory is in the `lib/` of a package.
 fn uri_in_package(
     uri: &str,
     base: &Path,
     config: Option<&dartforge_elements::PackageConfig>,
 ) -> Option<String> {
     // The package needs no search for the other addresses.
-    if uri.contains(':') || uri.starts_with("//") {
+    if dartforge_elements::load::has_scheme(uri) || uri.starts_with("//") {
         return None;
     }
     let file = base.join("x.dart");
     let (package, rel) = config?.package_of_file(&file)?;
     let rel = rel.to_string_lossy().replace('\\', "/");
     dartforge_elements::load::resolve_relative_to_package(&format!("package:{package}/{rel}"), uri)
 }
 
 /// The path of a directive URI written in a file of the directory `base`, found
 /// as the loading does; `dart:` and the other schemes have none.
 fn resolve_directive_uri(
     uri: &str,
     base: &Path,
     config: Option<&dartforge_elements::PackageConfig>,
 ) -> Option<PathBuf> {
     let uri = &*dartforge_elements::load::package_address(uri);
     if uri.starts_with("package:") {
         return config?.resolve_package_uri(uri).ok();
     }
-    if uri.contains(':') {
+    if dartforge_elements::load::has_scheme(uri) {
         return None;
     }
     if let Some(named) = uri_in_package(uri, base, config) {
         return config?.resolve_package_uri(&named).ok();
     }
     Some(dartforge_elements::load::file_of_directive(
         base, uri, false,
     ))
 }
 
 /// [`resolve_directive_uri`] as a key of the open texts.
 fn directive_key(
@@ -3881,25 +3881,25 @@ impl Engine {
                         .directives,
                 )
             }
         };
         if part {
             return None;
         }
         if let Some(u) = loaded
             && !u.uri.is_empty()
         {
             return Some(u.uri.clone());
         }
-        if uri.contains(':') {
+        if dartforge_elements::load::has_scheme(uri) {
             return Some(uri.to_string());
         }
         let abs = k.to_string_lossy().replace('\\', "/");
         Some(format!(
             "file://{}{abs}",
             if abs.starts_with('/') { "" } else { "/" }
         ))
     }
 
     /// `URI_DOES_NOT_EXIST` / `URI_HAS_NOT_BEEN_GENERATED`
     /// (`library_analyzer.dart:670-720`): the directive's target does not exist.
     fn directive_without_target(
@@ -3921,44 +3921,44 @@ impl Engine {
                 // `dart:async/future.dart`: a file next to the `dart:async` library.
                 Some((lib, rest)) => self
                     .sdk
                     .libraries
                     .get(lib)
                     .and_then(|l| l.path.parent())
                     .is_some_and(|d| dartforge_elements::fs_cache::is_file(&d.join(rest))),
                 None => self.sdk_libraries.contains(name),
             }
         } else if address.starts_with("package:") {
             resolve_directive_uri(uri, base, config)
                 .is_some_and(|p| dartforge_elements::fs_cache::is_file(&p))
-        } else if uri.contains(':') {
+        } else if dartforge_elements::load::has_scheme(uri) {
             // Other schemes (`dart-ext:`, `http:`): out of scope.
             return None;
         } else {
             let target = directive_key(uri, base, config);
             dartforge_elements::fs_cache::is_file(&target)
                 || config.is_some_and(|c| generated_by_build(c, &target))
         };
         if exists {
             return None;
         }
         let code = if !address.starts_with("dart:") && is_generated(uri) {
             codes::compile_time_error::URI_HAS_NOT_BEEN_GENERATED
         } else {
             codes::compile_time_error::URI_DOES_NOT_EXIST
         };
         // In a `part` with a relative URI, the analyzer shows the resolved URI
         // (`package:p/a.dart` in a package, `file:///…/a.dart` outside one); in
         // `import`/`export`, the directive's text.
-        if part && !uri.contains(':') {
+        if part && !dartforge_elements::load::has_scheme(uri) {
             if let Some(named) = uri_in_package(uri, base, config) {
                 return Some(Diagnostic::with_code(code, span, [named.as_str()]));
             }
             let abs = directive_key(uri, base, config)
                 .to_string_lossy()
                 .replace('\\', "/");
             let file_uri = format!(
                 "file://{}{abs}",
                 if abs.starts_with('/') { "" } else { "/" }
             );
             return Some(Diagnostic::with_code(code, span, [file_uri.as_str()]));
         }
--- crates/parity/tests/analyzer_rules.rs
@@ -415,24 +415,33 @@ const CASES: &[AnalyzerCase] = &[
     ),
     (
         "condicao_2_14.dart",
         "// @dart=2.14\nvoid f({List<String>? join}) {\n  final bool b = join != null;\n  if (b) print(join!.length);\n  var c = join != null;\n  if (c) print(join!.length);\n}\n",
         &[("unnecessary_non_null_assertion", 4, 20, 1)],
     ),
     (
         "lib/src/a.dart",
         "import '/z.dart';\nimport '/nao.dart';\nvoid f() {}\n",
         &[("unused_import", 1, 8, 9), ("uri_does_not_exist", 2, 8, 11)],
     ),
     ("lib/z.dart", "class Z {}\n", &[]),
+    // A `:` after the first `/`, `?` or `#` is no scheme (3.6.2 and 3.14.5).
+    (
+        "uri_colon.dart",
+        "export 'uri_colon.dart#x:y';\nexport './x:y.dart';\nexport 'uri_colon.dart?x:y';\n",
+        &[
+            ("uri_does_not_exist", 1, 8, 20),
+            ("uri_does_not_exist", 2, 8, 12),
+        ],
+    ),
     (
         "privado_lib.dart",
         "class Class {\n  Class._constructor();\n  Class();\n}\n",
         &[("unused_element", 2, 9, 12)],
     ),
     (
         "privado_uso.dart",
         "import 'privado_lib.dart';\nimport 'privado_lib.dart' as p;\nmain() {\n  new Class._constructor();\n  new p.Class._constructor();\n  Class();\n}\n",
         &[
             ("new_with_undefined_constructor", 4, 13, 12),
             ("new_with_undefined_constructor", 5, 15, 12),
         ],
--- crates/world/src/impact.rs
@@ -2100,46 +2100,53 @@ fn apply_resolved(m: &mut Engine<'_>, r: &Resolved, receiver: Option<ClassId>) {
 }
 
 /// What `prefix` denotes when it is to the left of `.`: a class or an alias of one
 /// (statics and named constructors), an extension (statics) or an import prefix.
 fn static_target(m: &Engine<'_>, ctx: &Context, prefix: ExprId) -> Option<StaticTarget> {
     let e = m.e;
     let p = e.program;
     let ast = &p.unit(ctx.unit).ast;
     let body_unit = e.bodies.units.get(ctx.unit.0 as usize);
     match &ast.expr(prefix).kind {
         ExprKind::Identifier(n) => {
             match body_unit.and_then(|u| u.get_resolved(prefix)) {
-                Some(Resolved::Local(_)) | Some(Resolved::Parameter { .. }) => return None,
+                // They hide a class, an extension or a prefix of the same name.
+                Some(
+                    Resolved::Local(_)
+                    | Resolved::Parameter { .. }
+                    | Resolved::TypeParameter(_)
+                    | Resolved::Member { .. }
+                    | Resolved::ExtensionMember { .. },
+                ) => return None,
                 Some(Resolved::Element(Element::Class(c))) => return Some(StaticTarget::Class(*c)),
                 Some(Resolved::Element(Element::Extension(x))) => {
                     return Some(StaticTarget::Extension(*x));
                 }
                 Some(Resolved::Prefix(_)) => return Some(StaticTarget::Prefix(n.sym)),
                 _ => {}
             }
             match p.lookup(ctx.library, n.sym).and_then(|b| b.getter)? {
                 Element::Extension(x) => Some(StaticTarget::Extension(x)),
                 Element::Prefix(..) => Some(StaticTarget::Prefix(n.sym)),
                 element => class_of_element(m, element).map(StaticTarget::Class),
             }
         }
         // `C<int>.new`, `p.C<T>.name`
         ExprKind::TypeArguments { target, .. } => static_target(m, ctx, *target),
         ExprKind::Property { target, name, .. } => {
-            let ExprKind::Identifier(pre) = &ast.expr(*target).kind else {
+            let Some(StaticTarget::Prefix(pre)) = static_target(m, ctx, *target) else {
                 return None;
             };
             match p
-                .lookup_prefixed(ctx.library, pre.sym, name.sym)
+                .lookup_prefixed(ctx.library, pre, name.sym)
                 .and_then(|b| b.getter)?
             {
                 Element::Extension(x) => Some(StaticTarget::Extension(x)),
                 element => class_of_element(m, element).map(StaticTarget::Class),
             }
         }
         _ => None,
     }
 }
 
 /// `target.name` with a static target.
 fn static_member(
~~~~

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

# v18: o que mudou em relação ao v17 provado

Não foi compilada nem testada. js237, fe81, js141 e fe30 são idênticos byte a byte ao v17. fe11 muda só os índices do git, e js141-names só a posição da linha em `production_levels.tsv`.

| Diff | Arquivo | Mudança |
|---|---|---|
| fe80 | `elements/src/load.rs` | `package_address` lê também `dart:` (`Dart:math`, `dart:%6Dath`, `dart:./math`); `resolve_directive_target`: `dart:math/` existe só para o `analyze` |
| fe80 | `parity/src/analysis.rs`, `analysis/src/lints/rules17.rs`, `build/src/engine.rs` | `part_without_part_of`, `directive_without_target`, o lint `conditional_uri_does_not_exist` e `resolve_uri` leem o endereço do mesmo modo |
| fe80 | `elements/tests/unit_tests.rs` | teste novo `dart_addresses_as_the_official_tools_read_them`, nunca rodado |
| n32 | `types/src/inference/types.rs` | `await_type` não pede o teste para `null`, records e funções (`never_a_future`, novo). No v17 o `await null` ganhava um teste que o main não tem |
| js116 | `emit_js/src/sdk_patches.rs` | `_awaitUserFuture` passa a continuação sem tipo quando `JS_GET_FLAG('OMIT_IMPLICIT_CHECKS')` (-O3 e -O4) |
| js116 | `emit_js/src/sdk_patches.rs`, `emit_js/src/lib.rs` | `_asyncRethrow`: se a função já terminou, o erro vai para um futuro novo que ninguém escuta, e por ele à zona |
| js116 | `emit_js_production/tests/async_state_machine.rs` | teste novo `an_error_of_then_after_the_end_goes_to_the_zone`, nunca rodado |
| js116 | `corpus/js/598` | fica só com o `then` que lança, que vale nos quatro níveis |
| js116 | `corpus/js/1013_await_whose_continuation_is_cast.dart` | novo: a metade do 598 que converte a continuação, e que em -O3 deixa de lançar |
| js116 | `production_levels.tsv` | texto do 597 e linha do 1013, os dois a partir de -O3 |
| docs | `PENDENCIAS.md`, `BUGS-DART-UPSTREAM.md` | linhas da FE80 e da JS116 |

**A regressão do v17 que a revisão achou.** Se o `then` chama a continuação, a função termina, e só depois o `then` lança, a marca `$fromThen` completava na hora um futuro que já tinha um resultado pendente. O resultado era um `TypeError` interno (`'AsyncError' is not a subtype of '_FutureListener'`). O main não faz isso. No desenho novo o resultado da função fica e o erro vai para a zona.

Regra escrita, testada à mão no JavaScript gerado (binário com o js116 do v17), antes de ir para o diff:

| Programa | -O1 | -O3 | -O1 com asserts | desenvolvimento |
|---|---|---|---|---|
| `value` e `error` (o teste novo) | resultado fica, erro na zona | igual | igual | igual |
| 598 | igual à VM | igual à VM | igual à VM | igual à VM |
| 1013 | igual à VM | (usa o tipo do v17) | não rodado | igual à VM |

APIs: `JS_GET_FLAG` existe em `dart:_foreign_helper` (`js_dev_runtime/private/foreign_helper.dart:223` no 3.6.2; `:226` no 3.14.5) e entra no `show` de `async_patch.dart:12`. `OMIT_IMPLICIT_CHECKS` é lido em `emit_js/src/own_sdk.rs:2370`, já usado por três correções (`sdk_patches.rs:901`, `:907`, `:913`). `_AsyncAwaitCompleter()` e `isCompleted` em `js_dev_runtime/patch/async_patch.dart`, o arquivo que o nosso runtime usa (3.6.2 `:485`, `:510`; 3.14.5 `:488`, `:513`). `_Future._mayComplete` em `async/future_impl.dart:348` (3.6.2) e `:380` (3.14.5). `CoreTypes::null_class: Option<ClassId>` em `types/src/table.rs:1389`; `Type` em `types/src/table.rs:66`.

**Provas que deixam de valer:** todas as do conjunto (longa 53143933696, CircleCI f84e56ba, curtas 14d9d138 e cd756c3d, testes de crate 805b57f7 e os dois `changed_sdk`), porque a prova só vale para os diffs exatos. Precisam rodar: `changed_sdk` nos dois SDKs; produção de -O1 a -O4, desenvolvimento e nativo no corpus inteiro; os testes de `elements`, `types`, `parity`, `analysis`, `build`, `emit_js` e `emit_js_production`. O caso 1013 nunca rodou compilado pela v18.

# Discussão

Revisores: sonnet (`LOTE5.sonnet.md`, sem acesso aos diffs; segunda leitura, com o código na ficha, em `LOTE5.sonnet2.md`). O neon leu o v18 (`LOTE5.neon.md`); as respostas estão na seção "v19".

| Objeção | Resposta |
|---|---|
| js116, A: a função com tipo guardada na função `async` serviria a outro `await`, de outro `T` | **Recusada.** `_awaitUserFuture` cria a função a cada `await`, com `extractTypeArguments` do próprio objeto, e não usa o lugar guardado, que continua só para `_Future`. O caso 597 espera `Ints` (`int`) e `IntTask` (`List<int>`) na mesma função |
| js116, B: `then` que chama a função e depois lança | **Aceita: era defeito do v17.** Corrigido na v18 (acima) |
| js141, C: a política de testes é do membro ou de quem chama | **Aceita no v19.** Só a conversão do resultado usava a política do membro; o corpo usava a de quem chama. Sem diferença observável hoje: O programa dá o mesmo que o dart2js em -O1, -O2 e -O3 (`TypeError` e `TypeError`; em -O3 o segundo não lança, nem lá) |
| n32, D: limite novo `SUBTYPE_DEPTH` recusaria tipos fundos | **Recusada.** O limite é 1000 perguntas abertas ao mesmo tempo. O programa com 70 níveis compila e dá o mesmo que a VM e o dart2js |
| n32: a causa da N33 estava errada | **Aceita.** Texto corrigido: é a guarda de ciclo |
| fe11: os leitores de `Intersection` com `..` perderiam o `?` | **Recusada.** O diff mantém a regra de que `bound` guarda o seu `?` (`types/src/table.rs`, comentário do campo). Quem lê `bound` continua certo; quem troca a promoção pela variável (`ops.rs`, `ctx.rs`, `inference`) foi mudado no diff. Os `is_nullable` dos lints leem `bound` |
| js237: alias visível só pelo `import` de uma parte | **Não se aplica.** Parte com `import` é experimento, desligado nos dois SDKs |
| js237: usar `aliased_class_and_constructor` só em `:148` | **Recusada.** O caso 983 mostra que o alias também falha fora do redirecionamento |
| js237: o texto muda também em `new` e `const` | **Aceita.** Previsão corrigida |
| js141: "com tipos provados o texto é o mesmo" | **Aceita em parte.** Previsão corrigida: o que não é provado fica com a chamada |
| fe80: `import 'Dart:math'` | **Aceita.** Os dois SDKs aceitam, e nós recusávamos. Entrou no fe80 da v18, com `dart:%6Dath` e `dart:./math` |
| n32 (2ª leitura, A): `await null` ganha um teste novo | **Aceita.** `never_a_future` na v18. O resultado é o mesmo com ou sem o teste, então nenhum caso do corpus o vê |
| fe80 (2ª, B): `import 'b.dart?'` recusado em `lib/` e aceito em `test/` | **Recusada.** Dentro de `lib/`, a VM e o dart2js das duas versões recusam `'b.dart?'`, `'b.dart#'` e `'package:p/b.dart?'` ("Package URIs must not have a query part"). Hoje nós aceitamos, e o fe80 corrige |
| js116 (2ª, C): `catch` que engole o erro do `then` completa a função numa microtarefa, e a VM na hora | **Aceita no v19**: o completador da função guarda que ela já suspendeu |
| js237 (2ª): `static_target` só olha `Type::Interface` | **Aceita no v19**, sem diferença observável |
| fe80 (2ª): `build/src/engine.rs` lê o texto cru | **Aceita.** `resolve_uri` usa `package_address` na v18 |
| js141 (2ª): em -O3 e -O4 perde-se código escrito no lugar | **Recusada pela medida.** Em 27 arquivos de `bench/` compilados em -O3 por dois binários, um com e outro sem o js141, o texto só muda no `await` de um programa |
| fe80: outros leitores de texto de diretiva (`filters.rs`, `rules14.rs`, LSP) | **Aceita como pergunta aberta.** Só escolhem avisos e navegação; não mudam o que compila |
| fe81: o servidor de edição lê a mesma lista | **Aceita.** Os três erros aparecem também no editor |

# Lugares que mudam, por diff (fase 3)

Tirado dos próprios diffs; `topo do arquivo` é `use` ou comentário do módulo, e `(novo)` é código novo fora de função que já existia.

## js237
- `crates/world/src/impact.rs`: `class_of_element`, `callee_of`, `static_target`
- `corpus/`: 1074
- `docs/BUGS-DART-UPSTREAM.md`
- `docs/PENDENCIAS.md`
- `corpus/`: 981, 983, 984

## fe80
- `crates/elements/src/config.rs`: `resolve_package_uri`
- `crates/elements/src/load.rs`: `load_lenient_`, `names_a_file`, `no_file_at`, `split_tail`, `file_of_directive`, `package_address`, `resolve_relative_to_package`, `without_escapes`, `package_target`, `resolve_directive_target`, `part_of_names`
- `crates/elements/tests/unit_tests.rs`: `a_file_of_a_package_by_two_addresses`, `package_addresses_as_the_official_tools_read_them`, `dart_addresses_as_the_official_tools_read_them`
- `crates/parity/src/analysis.rs`: `resolve_directive_uri`, `part_without_part_of`, `directive_without_target`
- `crates/analysis/src/lints/rules17.rs`: `run`
- `crates/build/src/engine.rs`: `resolve_uri`

## fe81
- `crates/analysis/verified.txt`
- `crates/cli/tests/analyze_publication.rs`: `cannot_ignore_keeps_the_published_assignment_error`, `a_part_of_another_library_is_reported`

## n32
- `crates/differential/production_levels.tsv`
- `crates/elements/src/model.rs`: `Library`, `shown`, `lookup_prefixed_in_unit`, `core_type_visible`, `exports_core_type`
- `crates/elements/src/outline.rs`: `topo do arquivo`, `build_outline_from_reordered`, `forget_function_supertypes`
- `crates/emit_js/src/body.rs`: `resolve_type`
- `crates/emit_js/src/call.rs`: `flatten_future`
- `crates/emit_js/src/ctx.rs`: `resolve_param_bound`, `is_subtype_depth`
- `crates/emit_js/src/expr.rs`: `emit_expr_inner`, `emit_identifier`, `emit_element_get`, `core_type_literal`, `try_static_property`
- `crates/emit_native/src/lower/async_sm.rs`: `async_return`, `lower_await`, `await_check_type`
- `crates/emit_native/src/lower/expressions.rs`: `lower_expr_internal`
- `crates/emit_native/src/lower/fn_builder.rs`: `test_type`
- `crates/emit_native/src/lower/rti.rs`: `write_annotation`, `core_type_name`, `type_recipe_under`, `core_type_literal`, `annotation_needs_rti`
- `crates/emit_native/src/lower/sdk_source.rs`: `test_source_type`
- `crates/frontend/src/parser/declarations.rs`: `parse_function_or_variables`
- `crates/frontend/src/parser/expressions.rs`: `parse_arguments_inner`, `parse_symbol_literal`
- `crates/frontend/src/parser/mod.rs`: `identifier`, `check_await_yield_as_name`, `word`
- `crates/frontend/src/parser/patterns.rs`: `parse_identifier_pattern`
- `crates/frontend/src/parser/statements.rs`: `parse_statement_inner`, `parse_keyword_statement`, `parse_identifier_statement`, `parse_local_declaration`, `parse_typed_declaration`, `parse_variables_rest`, `prefix_without_semicolon`, `check_await_yield_as_name`, `parse_switch_cases`, `declaration_type_at`
- `crates/frontend/src/parser/types.rs`: `TrailingQuestion`, `parse_type_with`, `parse_type_before_name`, `parse_type_inner`, `parse_non_function_type`, `parse_record_type`, `at_function_tail`, `at_type_tail`, `ensure_type_variable_name`, `parse_formal_parameter`, `skip_type_at`, `skip_type_before_name`, `skip_type_with`, `looks_like_type_then_identifier_with`
- `crates/frontend/tests/recovery.rs`: `await_and_yield_as_name_in_async_body`, `await_and_yield_in_expressions_of_async_bodies`
- `crates/types/src/bounds.rs`: `up`, `BOUND_DEPTH`, `up_through_bound`, `up_depth`, `down_depth`
- `crates/types/src/const_eval/evaluation.rs`: `property`, `core_type_literal`, `constant_value`
- `crates/types/src/const_eval/potential.rs`: `identifier`
- `crates/types/src/inference/expr.rs`: `resolve_name`, `infer_at`, `property`
- `crates/types/src/inference/functions.rs`: `name_in_constructor_scope`
- `crates/types/src/inference/types.rs`: `as_instance_of`, `flatten`, `flatten_and_future`, `future_type`, `await_type`, `never_a_future`, `instance_of_future`, `derived_future_type`, `future_type_of_bounded`, `resolve_annotation_without_recording`
- `crates/types/src/resolve.rs`: `TypeContext`, `core_through_prefix`, `warn_type_name`, `visible_core`, `resolve_written_annotation`
- `crates/types/src/resolved.rs`: `UnitBodyTypes`, `new`, `is_fresh`, `get_resolved`, `prefixed_core_type`
- `crates/types/src/subtyping.rs`: `SubtypeEnv`, `SUBTYPE_DEPTH`, `new`, `is_subtype`
- `crates/types/tests/subtyping_cases.rs`: `topo do arquivo`, `test_table_60_normative_subtyping_cases`, `bounds_that_name_their_variable`, `check_bounds_that_name_their_variable`
- `corpus/`: 520, 521, 522, 523, 524, 958, 959, 1032

## fe11
- `.github/workflows/ci.yml`
- `.github/workflows/proof.yml`
- `crates/analysis/src/a_context.rs`: `type_list`
- `crates/analysis/src/c2_syntactic.rs`: `type_list`
- `crates/analysis/src/lints/rules15.rs`: `same_without_null`
- `crates/cli/tests/redirecting_factory.rs`: `(novo)`, `success`, `a_redirecting_factory_takes_the_arguments_of_an_alias`
- `crates/differential/production_levels.tsv`
- `crates/elements/src/outline.rs`: `build_outline_from_reordered`, `forget_function_supertypes`, `merge_binding_with`, `resolve_type_to_class`
- `crates/emit_js/src/ctx.rs`: `ty_of`
- `crates/emit_js/src/deferred.rs`: `topo do arquivo`, `deferred_check`, `prefix_check`, `redirect_check`
- `crates/emit_js/src/expr.rs`: `emit_expr`, `implicit_call_of_bound`, `factory_redirect_target`, `factory_redirect_target_type`, `factory_body_target`, `redirect_target_from`
- `crates/emit_js/src/extension_type.rs`: `extension_redirect_body`
- `crates/emit_js/src/module.rs`: `emit_factory`
- `crates/emit_js/src/type_check.rs`: `ty_from_table`
- `crates/emit_js/tests/programs/redirect_alias_arguments.dart`
- `crates/emit_js/tests/rejection.rs`: `a_part_sees_the_deferred_prefixes_of_its_library`, `ambiguous_names`, `FIRST`, `REFUSED`, `ACCEPTED`, `ambiguous_names_are_errors_where_they_are_used`
- `crates/emit_js/tests/rejection/cfe_3_6_2.txt`
- `crates/emit_js_production/tests/language_regressions.rs`: `assert_program`, `run_program`, `value`, `a_redirecting_factory_takes_the_arguments_of_an_alias`
- `crates/emit_native/src/finalizables.rs`: `limits_promotion_and_recursion_give_no_false_proof`
- `crates/emit_native/src/lower/deferred.rs`: `deferred_access`, `check_deferred_access`, `check_deferred_prefix`
- `crates/emit_native/src/lower/expressions.rs`: `lower_if_null`, `is_link`
- `crates/emit_native/src/lower/members.rs`: `redirected_target`, `redirects_to_deferred`, `instantiate_evaluated_with_rti`
- `crates/emit_native/src/lower/mod.rs`: `lower_one_function`
- `crates/emit_native/src/lower/sdk_source.rs`: `test_source_type`
- `crates/emit_native/src/lower/typed_entry.rs`: `mentions_params`
- `crates/frontend/src/comments.rs`: `identifier_part`, `between`, `string`, `delimiters_around_comments`
- `crates/frontend/src/parser/declarations.rs`: `check_abstract_in_extension`, `report_field_modifiers`
- `crates/frontend/src/parser/expressions.rs`: `type_after_is_or_as`, `parse_collection_element_inner`, `is_with_conditional_and_nullable_type`
- `crates/frontend/src/parser/statements.rs`: `parse_for_rest`, `parse_try`, `empty_classic_for_and_await_for`
- `crates/frontend/src/parser/types.rs`: `parse_type`, `parse_type_not_void`, `check_type_not_void`, `(novo)`, `parse_type_parameters_inner`
- `crates/js_ir/src/lower.rs`: `occurs_non_covariantly`
- `crates/js_ir/src/lower/members.rs`: `effective_target`, `redirect`
- `crates/lsp/src/assist_switch_expression.rs`: `always_exhaustive_in_lsp`
- `crates/types/src/bound_checks.rs`: `resolver`
- `crates/types/src/bounds.rs`: `topo do arquivo`, `up_depth`, `interface_lub`, `FnParts`, `align_generics`, `down_depth`
- `crates/types/src/const_eval/cycles.rs`: `redirection_target`
- `crates/types/src/const_eval/evaluation.rs`: `binary`, `equal_equal`, `identical`, `same_type`, `same_instantiation`, `default_types`, `int_equals_double`, `identical_state`, `compare`, `compare_states`, `constant_value`, `redirection_target`
- `crates/types/src/const_eval/exhaustiveness.rs`: `dart_non_null`, `always_exhaustive`
- `crates/types/src/const_eval/verifier.rs`: `const_forwarded_constructor`
- `crates/types/src/constraints.rs`: `try_match`
- `crates/types/src/dump.rs`: `display_string`
- `crates/types/src/extension_types.rs`: `cited`
- `crates/types/src/inference/calls.rs`: `instantiation`
- `crates/types/src/inference/collections.rs`: `literal`, `params_in_type`, `must_set`, `admits`, `shape_from_context`, `anticipatable`, `spreads_without_context`, `infer_spreads`, `visit`
- `crates/types/src/inference/expr.rs`: `topo do arquivo`, `NameRef`, `resolve_name`, `type_reference`, `identifier`, `property`, `ambiguous_import`, `ambiguous_written_type`, `name_write_type`, `property_write`, `the_condition`, `is_identical_form`, `is_condition_form`, `factor`
- `crates/types/src/inference/flow.rs`: `topo do arquivo`, `join`, `rebase_promotions`, `promote_tested_from`, `promote_factored`, `non_null_promotion`, `reapply`, `write_flow`, `join_properties`, `join_model`, `join_model_without_history`
- `crates/types/src/inference/functions.rs`: `redirecting_factory_target`, `cfe_redirect_arguments`, `redirect_arguments`, `function_literal`, `validate_annotation_at`, `annotation_arguments_in`
- `crates/types/src/inference/mod.rs`: `BodyInferrer`, `with_tables`
- `crates/types/src/inference/patterns/matching.rs`: `variables_missing_in_or`, `inconsistent_variables`, `type_check`, `the_case`, `irrefutable`
- `crates/types/src/inference/statements.rs`: `always_exhaustive`
- `crates/types/src/inference/types.rs`: `flatten_and_future`, `(novo)`, `resolve_annotation_without_recording`
- `crates/types/src/ops.rs`: `nullable`, `non_nullable`, `mentions_free`, `mentions_parameters`, `replace_rec`, `substitute`, `formals_with_bounds`, `runtime_types_equal`, `written_types_equal`, `same_structure`, `same_parameter`, `normalize_`, `top_merge_rec`, `erase_extension_type`, `without_display`, `same_type`, `contains_type`, `all`, `demote`
- `crates/types/src/redirection.rs`: `topo do arquivo`, `aliased_class_and_constructor`, `deferred_prefix`
- `crates/types/src/resolve.rs`: `keep_alias_bound`, `names_generic_alias`, `resolve_classes_and_hierarchy`, `infer_mixin`, `resolve_extensions`, `default_of_top_solutions`, `resolve_function_signature_in_scope`, `infer_override_return_type`, `resolve_written_annotation`, `ambiguous_type`, `container_of`
- `crates/types/src/subtyping.rs`: `is_subtype_inner`
- `crates/types/src/table.rs`: `Type`, `MAX_NESTING`, `is_declared_nullable`, `remap_type`, `contains_invalid_up_to`, `alloc_type_param`, `collect_params`, `referenced_parameters`, `format_with`
- `crates/types/src/typed_lints5.rs`: `erase`
- `crates/types/src/variance.rs`: `in_non_covariant_position`
- `crates/types/tests/bodies.rs`: `constants_of_declarations_in_constant_initializers`, `arguments_of_an_alias_in_a_redirecting_factory`
- `crates/types/tests/inference_groups.rs`: `the_format`
- `crates/world/src/constants.rs`: `topo do arquivo`, `variable`, `getter`, `block`, `annotation`, `converts`
- `crates/world/src/lib.rs`: `visit_type`
- `docs/BUGS-DART-UPSTREAM.md`
- `corpus/`: 1008, 1062, 1064, 441, 525, 526, 570, 571, 572, 573, 574, 575, 576, 577, 578, 579, 580, 581, 582, 583, 584, 585, 586, 587, 588, 589, 590, 591, 592, 608, 696, 713, 714, 719, 720, 982

## js141
- `crates/differential/production_levels.tsv`
- `crates/emit_js/src/accessor_inline.rs`: `late_field_read`, `fits_unchecked`, `inline_getter`, `inline_setter`, `in_body_of`
- `crates/emit_js/src/call_inline.rs`: `plain_arguments`, `inline_top_level_call`
- `crates/emit_js/src/closed_list_window.rs`: `window_field_constructor`
- `crates/emit_js/src/expr.rs`: `index_write_cast`
- `crates/emit_js/src/fresh_list_append.rs`: `fresh_append_fact`
- `corpus/`: 699

## js116
- `corpus/known-native-failures.txt`
- `crates/differential/production_levels.tsv`
- `crates/emit_js/src/lib.rs`: `write_with_options`, `patch_dart_sdk`
- `crates/emit_js/src/async_machine.rs`: `lower_async`, `Lower`, e o teste `an_await_hands_over_the_completer_when_the_program_writes_futures`
- `crates/emit_js/src/body.rs`: o corpo `async`, na chamada de `lower_async`
- `crates/emit_js/src/filter.rs`: `Liveness::user_futures`
- `crates/emit_js_production/src/filter.rs`: `Adapter::user_futures`
- `crates/emit_js/src/own_sdk.rs`: `new`, `takes_only_types`, `emit_intrinsic`
- `crates/emit_js/src/sdk_patches.rs`: `PATCHES`
- `crates/emit_js_production/tests/async_state_machine.rs`: `LATE`, `an_error_of_then_after_the_end_goes_to_the_zone`
- `corpus/`: 597, 598, 1013, 1047

## js141-names
- `crates/differential/production_levels.tsv`
- `crates/emit_js/src/accessor_inline.rs`: `fits_unchecked`
- `crates/emit_js/src/call.rs`: `constrain_by_bounds`, `emit_method_call`, `emit_function_expr`, `inferred_generator_return`
- `crates/emit_js/src/ctx.rs`: `is_ext_member`, `is_subtype`, `fits_with_check`, `proves_subtype`, `subtype_depth`, `is_subtype_depth`
- `crates/emit_js/src/expr.rs`: `refine_by_common`, `coerce_inferred`, `emit_expr_inner`, `find_extension_member`, `emit_assign_to`
- `crates/emit_js/src/own_sdk.rs`: `covariance_stubs`
- `crates/emit_js/src/pattern.rs`: `pattern_js`
- `corpus/`: 700

## fe30
- `crates/emit_js/tests/rejection/cfe_3_6_2.txt`
- `crates/types/src/bound_checks.rs`: `swap_top_and_bottom`, `arguments_out_of_bounds`, `check_parts`, `check`, `check_alias`, `swap_written`, `swap_at`, `swap_named`, `swap_function`, `swap_record`, `default_arguments`
- `crates/types/src/inference/statements.rs`: `for_initialization`

## docs
- `docs/PENDENCIAS.md`

# Código: do v18 para o v20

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
--- /dev/null
@@ -0,0 +1,9 @@
+class C {
+  static String twin(int x) => 'static $x';
+}
+
+typedef A = C;
+
+extension X on int {
+  static String twin(int x) => 'extension $x';
+}
--- /dev/null
@@ -0,0 +1,76 @@
+// A parameter, a local or a member hides the import prefix, the class, the alias or
+// the extension of the same name: `p.C.name` and `C.name` are then calls on an object.
+import 'lib.dart' as p;
+import 'lib.dart';
+
+class W {
+  void ofPrefix(int x) => print('ofPrefix $x');
+  void ofField(int x) => print('ofField $x');
+  void ofClass(int x) => print('ofClass $x');
+  void ofStatic(int x) => print('ofStatic $x');
+  void ofExtension(int x) => print('ofExtension $x');
+  void ofLocal(int x) => print('ofLocal $x');
+  void ofAlias(int x) => print('ofAlias $x');
+  void torn(int x) => print('torn $x');
+  String twin(int x, {String y = 'd'}) => 'instance $x $y';
+  int written = 0;
+}
+
+class K {
+  final C = W();
+  final A = W();
+  final X = W();
+}
+
+class Fields {
+  final dynamic p = K();
+  final dynamic C = W();
+  static final dynamic A = W();
+
+  void go() {
+    p.C.ofField(1);
+    C.ofClass(2);
+    A.ofStatic(3);
+    print(C.twin(4));
+  }
+}
+
+extension Hidden on K {
+  dynamic get p => this;
+  dynamic get A => W();
+
+  void go() {
+    p.C.ofExtension(5);
+    A.ofExtension(6);
+  }
+}
+
+void ofParameter(dynamic p) {
+  p.C.ofPrefix(7);
+  print(p.C.twin(8, y: 'e'));
+  print(p.A.twin(9, y: 'f'));
+  print(p.X.twin(10, y: 'g'));
+  final f = p.A.torn;
+  f(11);
+  p.C.written = 12;
+  print(p.C.written);
+}
+
+void ofLocals() {
+  final dynamic p = K();
+  p.A.ofLocal(13);
+  final dynamic A = W();
+  A.ofAlias(14);
+}
+
+void main() {
+  print(p.C() is A);
+  print('${p.C.twin(15)}, ${p.A.twin(16)}, ${p.X.twin(17)}');
+  print('${C.twin(18)}, ${A.twin(19)}, ${X.twin(20)}');
+  print(W().twin(21));
+  W().torn(22);
+  ofParameter(K());
+  Fields().go();
+  K().go();
+  ofLocals();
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
@@ -1453,24 +1453,37 @@ pub(crate) fn normalize(p: &Path) -> PathBuf {
 
 /// `uri` is an absolute `file:` address (`file:///p/a.dart`).
 fn names_a_file(uri: &str) -> bool {
     uri.get(..5)
         .is_some_and(|scheme| scheme.eq_ignore_ascii_case("file:"))
 }
 
 /// The error of an address that no file can have.
 pub(crate) fn no_file_at(uri: &str) -> String {
     format!("no file has the address '{uri}'")
 }
 
+/// Does the address `uri` have a scheme? A `:` after the first `/`, `?` or `#` is text
+/// of the path, the query or the fragment.
+///
+/// ```
+/// use dartforge_elements::load::has_scheme;
+/// assert!(has_scheme("dart:core") && has_scheme("x:y.dart"));
+/// assert!(!has_scheme("./x:y.dart") && !has_scheme("a.dart?x:y") && !has_scheme("a.dart#x:y"));
+/// ```
+pub fn has_scheme(uri: &str) -> bool {
+    uri.find([':', '/', '?', '#'])
+        .is_some_and(|at| uri[at..].starts_with(':'))
+}
+
 /// An address without its query and fragment, and these two with their marks.
 pub(crate) fn split_tail(uri: &str) -> (&str, &str) {
     uri.split_at(uri.find(['?', '#']).unwrap_or(uri.len()))
 }
 
 /// [`file_of_uri`] for a directive. An empty query or fragment (`a.dart?`) is none.
 /// With `by_uri` (a compilation), no file has an address with a query or with a `/`
 /// at the end, as in the official compiler; without it, `a.dart?q` and `a.dart/` are
 /// `a.dart`, as in `dart analyze`. A fragment never names a file.
 pub fn file_of_directive(dir: &Path, uri: &str, by_uri: bool) -> PathBuf {
     let (path, tail) = split_tail(uri);
     let (query, fragment) = tail.split_once('#').unwrap_or((tail, ""));
@@ -1983,29 +1996,29 @@ fn file_uri(canonical: &Path, package_config: &PackageConfig) -> String {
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
-    if rel.contains(':') || rel.starts_with("//") {
+    let (rel, tail) = split_tail(rel);
+    if has_scheme(rel) || rel.starts_with("//") {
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
--- crates/parity/src/analysis.rs
@@ -1521,45 +1521,45 @@ pub fn is_part(text: &str) -> bool {
     }
     false
 }
 
 /// The `package:` address of `uri`, a relative one in a directive of a file of
 /// the directory `base`, when that directory is in the `lib/` of a package.
 fn uri_in_package(
     uri: &str,
     base: &Path,
     config: Option<&dartforge_elements::PackageConfig>,
 ) -> Option<String> {
     // The package needs no search for the other addresses.
-    if uri.contains(':') || uri.starts_with("//") {
+    if dartforge_elements::load::has_scheme(uri) || uri.starts_with("//") {
         return None;
     }
     let file = base.join("x.dart");
     let (package, rel) = config?.package_of_file(&file)?;
     let rel = rel.to_string_lossy().replace('\\', "/");
     dartforge_elements::load::resolve_relative_to_package(&format!("package:{package}/{rel}"), uri)
 }
 
 /// The path of a directive URI written in a file of the directory `base`, found
 /// as the loading does; `dart:` and the other schemes have none.
 fn resolve_directive_uri(
     uri: &str,
     base: &Path,
     config: Option<&dartforge_elements::PackageConfig>,
 ) -> Option<PathBuf> {
     let uri = &*dartforge_elements::load::package_address(uri);
     if uri.starts_with("package:") {
         return config?.resolve_package_uri(uri).ok();
     }
-    if uri.contains(':') {
+    if dartforge_elements::load::has_scheme(uri) {
         return None;
     }
     if let Some(named) = uri_in_package(uri, base, config) {
         return config?.resolve_package_uri(&named).ok();
     }
     Some(dartforge_elements::load::file_of_directive(
         base, uri, false,
     ))
 }
 
 /// [`resolve_directive_uri`] as a key of the open texts.
 fn directive_key(
@@ -3881,25 +3881,25 @@ impl Engine {
                         .directives,
                 )
             }
         };
         if part {
             return None;
         }
         if let Some(u) = loaded
             && !u.uri.is_empty()
         {
             return Some(u.uri.clone());
         }
-        if uri.contains(':') {
+        if dartforge_elements::load::has_scheme(uri) {
             return Some(uri.to_string());
         }
         let abs = k.to_string_lossy().replace('\\', "/");
         Some(format!(
             "file://{}{abs}",
             if abs.starts_with('/') { "" } else { "/" }
         ))
     }
 
     /// `URI_DOES_NOT_EXIST` / `URI_HAS_NOT_BEEN_GENERATED`
     /// (`library_analyzer.dart:670-720`): the directive's target does not exist.
     fn directive_without_target(
@@ -3921,44 +3921,44 @@ impl Engine {
                 // `dart:async/future.dart`: a file next to the `dart:async` library.
                 Some((lib, rest)) => self
                     .sdk
                     .libraries
                     .get(lib)
                     .and_then(|l| l.path.parent())
                     .is_some_and(|d| dartforge_elements::fs_cache::is_file(&d.join(rest))),
                 None => self.sdk_libraries.contains(name),
             }
         } else if address.starts_with("package:") {
             resolve_directive_uri(uri, base, config)
                 .is_some_and(|p| dartforge_elements::fs_cache::is_file(&p))
-        } else if uri.contains(':') {
+        } else if dartforge_elements::load::has_scheme(uri) {
             // Other schemes (`dart-ext:`, `http:`): out of scope.
             return None;
         } else {
             let target = directive_key(uri, base, config);
             dartforge_elements::fs_cache::is_file(&target)
                 || config.is_some_and(|c| generated_by_build(c, &target))
         };
         if exists {
             return None;
         }
         let code = if !address.starts_with("dart:") && is_generated(uri) {
             codes::compile_time_error::URI_HAS_NOT_BEEN_GENERATED
         } else {
             codes::compile_time_error::URI_DOES_NOT_EXIST
         };
         // In a `part` with a relative URI, the analyzer shows the resolved URI
         // (`package:p/a.dart` in a package, `file:///…/a.dart` outside one); in
         // `import`/`export`, the directive's text.
-        if part && !uri.contains(':') {
+        if part && !dartforge_elements::load::has_scheme(uri) {
             if let Some(named) = uri_in_package(uri, base, config) {
                 return Some(Diagnostic::with_code(code, span, [named.as_str()]));
             }
             let abs = directive_key(uri, base, config)
                 .to_string_lossy()
                 .replace('\\', "/");
             let file_uri = format!(
                 "file://{}{abs}",
                 if abs.starts_with('/') { "" } else { "/" }
             );
             return Some(Diagnostic::with_code(code, span, [file_uri.as_str()]));
         }
--- crates/parity/tests/analyzer_rules.rs
@@ -415,24 +415,33 @@ const CASES: &[AnalyzerCase] = &[
     ),
     (
         "condicao_2_14.dart",
         "// @dart=2.14\nvoid f({List<String>? join}) {\n  final bool b = join != null;\n  if (b) print(join!.length);\n  var c = join != null;\n  if (c) print(join!.length);\n}\n",
         &[("unnecessary_non_null_assertion", 4, 20, 1)],
     ),
     (
         "lib/src/a.dart",
         "import '/z.dart';\nimport '/nao.dart';\nvoid f() {}\n",
         &[("unused_import", 1, 8, 9), ("uri_does_not_exist", 2, 8, 11)],
     ),
     ("lib/z.dart", "class Z {}\n", &[]),
+    // A `:` after the first `/`, `?` or `#` is no scheme (3.6.2 and 3.14.5).
+    (
+        "uri_colon.dart",
+        "export 'uri_colon.dart#x:y';\nexport './x:y.dart';\nexport 'uri_colon.dart?x:y';\n",
+        &[
+            ("uri_does_not_exist", 1, 8, 20),
+            ("uri_does_not_exist", 2, 8, 12),
+        ],
+    ),
     (
         "privado_lib.dart",
         "class Class {\n  Class._constructor();\n  Class();\n}\n",
         &[("unused_element", 2, 9, 12)],
     ),
     (
         "privado_uso.dart",
         "import 'privado_lib.dart';\nimport 'privado_lib.dart' as p;\nmain() {\n  new Class._constructor();\n  new p.Class._constructor();\n  Class();\n}\n",
         &[
             ("new_with_undefined_constructor", 4, 13, 12),
             ("new_with_undefined_constructor", 5, 15, 12),
         ],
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
@@ -2087,71 +2090,67 @@ fn apply_resolved(m: &mut Engine<'_>, r: &Resolved, receiver: Option<ClassId>) {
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
-                Some(Resolved::Local(_)) | Some(Resolved::Parameter { .. }) => return None,
+                // They hide a class, an extension or a prefix of the same name.
+                Some(
+                    Resolved::Local(_)
+                    | Resolved::Parameter { .. }
+                    | Resolved::TypeParameter(_)
+                    | Resolved::Member { .. }
+                    | Resolved::ExtensionMember { .. },
+                ) => return None,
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
-            let ExprKind::Identifier(pre) = &ast.expr(*target).kind else {
+            let Some(StaticTarget::Prefix(pre)) = static_target(m, ctx, *target) else {
                 return None;
             };
             match p
-                .lookup_prefixed(ctx.library, pre.sym, name.sym)
+                .lookup_prefixed(ctx.library, pre, name.sym)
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

# Código que decide, copiado dos diffs

Só os arquivos que levam a regra; testes, casos e docs ficam de fora. Os números de linha são os do diff sobre eb8cf7fec.

## Código: js237

~~~~diff
--- crates/world/src/impact.rs
@@ -372,8 +372,11 @@ fn callee_of(m: &Engine<'_>, ctx: &Context, id: ExprId) -> Callee {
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
@@ -696,7 +699,8 @@ fn class_of_element(m: &Engine<'_>, element: Element) -> Option<ClassId> {
         Element::Typedef(td) => {
             let tt = e.outline.typedefs.get(td.0 as usize)?.target_type;
             match e.table.get(tt) {
-                dartforge_types::table::Type::Interface { class, .. } => Some(*class),
+                dartforge_types::table::Type::Interface { class, .. }
+                | dartforge_types::table::Type::ExtensionType { decl: class, .. } => Some(*class),
                 _ => None,
             }
         }
@@ -2095,8 +2099,8 @@ fn apply_resolved(m: &mut Engine<'_>, r: &Resolved, receiver: Option<ClassId>) {
     }
 }
 
-/// What `prefix` denotes when it is to the left of `.`: a class (statics and
-/// named constructors), an extension (statics) or an import prefix.
+/// What `prefix` denotes when it is to the left of `.`: a class or an alias of one
+/// (statics and named constructors), an extension (statics) or an import prefix.
 fn static_target(m: &Engine<'_>, ctx: &Context, prefix: ExprId) -> Option<StaticTarget> {
     let e = m.e;
     let p = e.program;
@@ -2105,7 +2109,14 @@ fn static_target(m: &Engine<'_>, ctx: &Context, prefix: ExprId) -> Option<Static
     match &ast.expr(prefix).kind {
         ExprKind::Identifier(n) => {
             match body_unit.and_then(|u| u.get_resolved(prefix)) {
-                Some(Resolved::Local(_)) | Some(Resolved::Parameter { .. }) => return None,
+                // They hide a class, an extension or a prefix of the same name.
+                Some(
+                    Resolved::Local(_)
+                    | Resolved::Parameter { .. }
+                    | Resolved::TypeParameter(_)
+                    | Resolved::Member { .. }
+                    | Resolved::ExtensionMember { .. },
+                ) => return None,
                 Some(Resolved::Element(Element::Class(c))) => return Some(StaticTarget::Class(*c)),
                 Some(Resolved::Element(Element::Extension(x))) => {
                     return Some(StaticTarget::Extension(*x));
@@ -2114,34 +2125,23 @@ fn static_target(m: &Engine<'_>, ctx: &Context, prefix: ExprId) -> Option<Static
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
-            let ExprKind::Identifier(pre) = &ast.expr(*target).kind else {
+            let Some(StaticTarget::Prefix(pre)) = static_target(m, ctx, *target) else {
                 return None;
             };
             match p
-                .lookup_prefixed(ctx.library, pre.sym, name.sym)
+                .lookup_prefixed(ctx.library, pre, name.sym)
                 .and_then(|b| b.getter)?
             {
-                Element::Class(c) => Some(StaticTarget::Class(c)),
                 Element::Extension(x) => Some(StaticTarget::Extension(x)),
-                _ => None,
+                element => class_of_element(m, element).map(StaticTarget::Class),
             }
         }
         _ => None,
~~~~

## Código: fe80

~~~~diff
--- crates/elements/src/config.rs
@@ -439,6 +439,20 @@ impl PackageConfig {
         let remainder = uri
             .strip_prefix("package:")
             .ok_or_else(|| format!("expected the 'package:' prefix, got '{uri}'"))?;
+        // No file has an address with a fragment. One with a query has no file for the
+        // official compiler, and for `dart analyze` it is the file without the query, as
+        // `package:/p/a.dart` and `package:p/a.dart/` are `package:p/a.dart`.
+        let (path, tail) = crate::load::split_tail(remainder);
+        let plain = tail.is_empty() && !path.ends_with('/');
+        if tail.contains('#') || (self.libraries_by_uri && !plain) {
+            return Err(crate::load::no_file_at(uri));
+        }
+        let remainder = if self.libraries_by_uri {
+            remainder
+        } else {
+            let path = path.strip_prefix('/').unwrap_or(path);
+            path.strip_suffix('/').unwrap_or(path)
+        };
         let slash = remainder
             .find('/')
             .ok_or_else(|| format!("invalid package URI (no '/'): '{uri}'"))?;
--- crates/elements/src/load.rs
@@ -930,17 +930,25 @@ fn load_lenient_(
                         };
                         // `part 'package:p/x.dart'` (`diff_match_patch`): the URI is already
                         // absolute; the rest is relative to the library's.
-                        let absolute = uri.starts_with("package:").then(|| uri.clone());
+                        let absolute = Some(package_address(&uri))
+                            .filter(|u| u.starts_with("package:"))
+                            .map(std::borrow::Cow::into_owned);
                         let by_uri = absolute
                             .or_else(|| resolve_relative_to_package(&unit_uri, &uri))
                             .and_then(|u| {
-                                package_config.resolve_package_uri(&u).ok().map(|p| (p, u))
+                                let (u, file) = package_target(u, &package_config).ok()?;
+                                let file = match file {
+                                    Some(file) => file,
+                                    None => package_config.resolve_package_uri(&u).ok()?,
+                                };
+                                Some((file, u))
                             });
                         let (canonical_part, part_uri) = match by_uri {
                             Some(x) => x,
                             None => {
                                 let dir = base_path.parent().unwrap_or(Path::new("."));
-                                let p = file_of_uri(dir, &uri);
+                                let p =
+                                    file_of_directive(dir, &uri, package_config.libraries_by_uri);
                                 let u = file_uri(&p, &package_config);
                                 (p, u)
                             }
@@ -1449,6 +1457,114 @@ fn names_a_file(uri: &str) -> bool {
         .is_some_and(|scheme| scheme.eq_ignore_ascii_case("file:"))
 }
 
+/// The error of an address that no file can have.
+pub(crate) fn no_file_at(uri: &str) -> String {
+    format!("no file has the address '{uri}'")
+}
+
+/// Does the address `uri` have a scheme? A `:` after the first `/`, `?` or `#` is text
+/// of the path, the query or the fragment.
+///
+/// ```
+/// use dartforge_elements::load::has_scheme;
+/// assert!(has_scheme("dart:core") && has_scheme("x:y.dart"));
+/// assert!(!has_scheme("./x:y.dart") && !has_scheme("a.dart?x:y") && !has_scheme("a.dart#x:y"));
+/// ```
+pub fn has_scheme(uri: &str) -> bool {
+    uri.find([':', '/', '?', '#'])
+        .is_some_and(|at| uri[at..].starts_with(':'))
+}
+
+/// An address without its query and fragment, and these two with their marks.
+pub(crate) fn split_tail(uri: &str) -> (&str, &str) {
+    uri.split_at(uri.find(['?', '#']).unwrap_or(uri.len()))
+}
+
+/// [`file_of_uri`] for a directive. An empty query or fragment (`a.dart?`) is none.
+/// With `by_uri` (a compilation), no file has an address with a query or with a `/`
+/// at the end, as in the official compiler; without it, `a.dart?q` and `a.dart/` are
+/// `a.dart`, as in `dart analyze`. A fragment never names a file.
+pub fn file_of_directive(dir: &Path, uri: &str, by_uri: bool) -> PathBuf {
+    let (path, tail) = split_tail(uri);
+    let (query, fragment) = tail.split_once('#').unwrap_or((tail, ""));
+    let plain = fragment.is_empty() && (query.len() < 2 || !by_uri);
+    let file = file_of_uri(dir, if plain { path } else { uri });
+    if by_uri && path.ends_with('/') {
+        file.join("")
+    } else {
+        file
+    }
+}
+
+/// `uri` as `Uri.parse` writes it when it is a `package:` or `dart:` address, in any
+/// case of letters: the scheme in lower case, the escapes of plain characters replaced
+/// (`%70` is `p`) and the `.` and `..` resolved from the start, where the name
+/// of the package is a folder like the others. Another address stays as it is.
+///
+/// ```
+/// use dartforge_elements::load::package_address;
+/// assert_eq!(package_address("Package:%70/src/../a.dart"), "package:p/a.dart");
+/// assert_eq!(package_address("package:p/../lib/a.dart"), "package:/lib/a.dart");
+/// assert_eq!(package_address("package:p/a%20b%2fc.dart"), "package:p/a%20b%2Fc.dart");
+/// assert_eq!(package_address("Dart:%6Dath"), "dart:math");
+/// assert_eq!(package_address("../a.dart"), "../a.dart");
+/// ```
+pub fn package_address(uri: &str) -> std::borrow::Cow<'_, str> {
+    use std::borrow::Cow;
+    let parts = ["package:", "dart:"].into_iter().find_map(|name| {
+        let (scheme, path) = uri.split_at_checked(name.len())?;
+        scheme
+            .eq_ignore_ascii_case(name)
+            .then_some((name, scheme, path))
+    });
+    let Some((name, scheme, path)) = parts else {
+        return Cow::Borrowed(uri);
+    };
+    let dots = |path: &str| path.split('/').any(|s| matches!(s, "." | ".."));
+    if scheme == name && !path.contains('%') && !dots(path) {
+        return Cow::Borrowed(uri);
+    }
+    let (path, rest) = split_tail(path);
+    let mut plain = String::with_capacity(path.len());
+    let mut from = 0;
+    for (at, _) in path.match_indices('%') {
+        let code = path.get(at + 1..at + 3);
+        let Some(byte) = code.and_then(|c| u8::from_str_radix(c, 16).ok()) else {
+            continue;
+        };
+        plain.push_str(&path[from..at]);
+        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
+            plain.push(char::from(byte));
+        } else {
+            plain.push_str(&format!("%{byte:02X}"));
+        }
+        from = at + 3;
+    }
+    plain.push_str(&path[from..]);
+    if dots(&plain) {
+        // `_removeDotSegments` of `dart:core`.
+        let mut kept: Vec<&str> = Vec::new();
+        let mut folder = false;
+        for segment in plain.split('/') {
+            folder = matches!(segment, "." | "..");
+            match segment {
+                "." => {}
+                ".." => {
+                    if kept.pop().is_some() && kept.is_empty() {
+                        kept.push("");
+                    }
+                }
+                _ => kept.push(segment),
+            }
+        }
+        if folder {
+            kept.push("");
+        }
+        plain = kept.join("/");
+    }
+    Cow::Owned(format!("{name}{plain}{rest}"))
+}
+
 /// The file that `uri`, a relative address or a `file:` one, names in a
 /// directive of a file of the directory `dir`, as `Uri.resolve` finds it,
 /// without a look at the disk: `%20` is a space. An address that no file can
@@ -1889,10 +2005,14 @@ fn file_uri(canonical: &Path, package_config: &PackageConfig) -> String {
 /// in `package:x/a.dart` is `package:x/b.dart`), so that no path reaches a file
 /// outside `lib/`. `None` if `rel` has a scheme.
 pub fn resolve_relative_to_package(base: &str, rel: &str) -> Option<String> {
-    if rel.contains(':') || rel.starts_with("//") {
+    let (rel, tail) = split_tail(rel);
+    if has_scheme(rel) || rel.starts_with("//") {
         return None;
     }
     let body_node = base.strip_prefix("package:")?;
+    if rel.is_empty() {
+        return Some(format!("{}{tail}", split_tail(base).0));
+    }
     let (package, rest) = body_node.split_once('/')?;
     let mut segs: Vec<&str> = rest.split('/').collect();
     segs.pop(); // the base file
@@ -1918,18 +2038,40 @@ pub fn resolve_relative_to_package(base: &str, rel: &str) -> Option<String> {
         out.push('/');
         out.push_str(s);
     }
+    // `a.dart/` asks for a folder.
+    if rel.ends_with('/') {
+        out.push('/');
+    }
+    out.push_str(tail);
     Some(out)
 }
 
-/// The `package:` URI of a library as its file gives it: `a%20b.dart` and
-/// `a b.dart` are one library.
-fn without_escapes(uri: String, package_config: &PackageConfig) -> (String, Option<PathBuf>) {
+/// The library or part at the `package:` address `uri`, with the file when it is known.
+/// Only the package is checked, and the path is computed once, when the library leaves
+/// the queue ([`library_path`]), unless the address has another spelling (`%20`, and in
+/// the analysis `a.dart?q`), which has to give the same library.
+fn package_target(
+    uri: String,
+    package_config: &PackageConfig,
+) -> Result<(String, Option<PathBuf>), String> {
+    let path = uri.strip_prefix("package:").unwrap_or(&uri);
+    let odd = path.contains(['?', '#']) || path.starts_with('/') || path.ends_with('/');
+    let name = path.split('/').next().unwrap_or("");
+    if odd || !package_config.packages.contains_key(name) {
+        let file = package_config.resolve_package_uri(&uri)?;
+        let uri = if odd && !package_config.libraries_by_uri {
+            canonical_file_uri(&file, package_config)
+        } else {
+            uri
+        };
+        return Ok((uri, Some(file)));
+    }
     if uri.contains('%')
-        && let Ok(path) = package_config.resolve_package_uri(&uri)
+        && let Ok(file) = package_config.resolve_package_uri(&uri)
     {
-        return (canonical_file_uri(&path, package_config), Some(path));
+        return Ok((canonical_file_uri(&file, package_config), Some(file)));
     }
-    (uri, None)
+    Ok((uri, None))
 }
 
 fn resolve_directive_target(
@@ -1946,7 +2088,13 @@ fn resolve_directive_target(
     if uri_str.is_empty() {
         return Ok((base_uri.to_string(), base_path.map(Path::to_path_buf)));
     }
+    let uri_str = &*package_address(uri_str);
     if let Some(sdk_name) = uri_str.strip_prefix("dart:") {
+        // `dart:math/`: a library for `dart analyze`, none for the compilation.
+        let sdk_name = match sdk_name.strip_suffix('/') {
+            Some(name) if !package_config.libraries_by_uri => name,
+            _ => sdk_name,
+        };
         // Check access before availability, as the CFE does on the VM.
         if sdk.refuses_private_imports
             && sdk_name.starts_with('_')
@@ -1968,18 +2116,10 @@ fn resolve_directive_target(
                 "the Dart library 'dart:{sdk_name}' is not available on this platform"
             ))
         }
-    } else if let Some(package_path) = uri_str.strip_prefix("package:") {
-        // Only validates the package; the path is computed once, when the library
-        // leaves the queue (`library_path`), not per directive.
-        let name_ = package_path.split('/').next().unwrap_or("");
-        if package_config.packages.contains_key(name_) {
-            Ok(without_escapes(uri_str.to_string(), package_config))
-        } else {
-            let file_path = package_config.resolve_package_uri(uri_str)?;
-            Ok((uri_str.to_string(), Some(file_path)))
-        }
+    } else if uri_str.starts_with("package:") {
+        package_target(uri_str.to_string(), package_config)
     } else if let Some(uri) = resolve_relative_to_package(base_uri, uri_str) {
-        Ok(without_escapes(uri, package_config))
+        package_target(uri, package_config)
     } else {
         // Relative to the base file. If the base is in a package (real or
         // generated), resolves through the `package:` URI so that generated and
@@ -1993,7 +2133,7 @@ fn resolve_directive_target(
                 // `package:` is not hierarchical for `url`: joined by hand.
                 let mut segs: Vec<&str> = rest.split('/').collect();
                 segs.pop();
-                for part in uri_str.split('/') {
+                for part in split_tail(uri_str).0.split('/') {
                     match part {
                         "." | "" => {}
                         ".." => {
@@ -2021,7 +2161,11 @@ fn resolve_directive_target(
             .and_then(|p| p.parent())
             .unwrap_or(Path::new("."));
         // Lexical, like `Uri.resolve`; a nonexistent file fails when read.
-        let canonical = file_of_uri(base, uri_str);
+        let by_uri = package_config.libraries_by_uri;
+        if by_uri && split_tail(uri_str).0.ends_with('/') {
+            return Err(no_file_at(uri_str));
+        }
+        let canonical = file_of_directive(base, uri_str, by_uri);
         let canonical_uri = file_uri(&canonical, package_config);
         // Outside `lib/` (`test/`, `web/`), the `build_runner` generated file takes
         // the place of the missing file, with the place's URI.
@@ -2217,7 +2361,7 @@ fn verify_augment_library(
 fn part_of_names(uri: &str, part: &Unit, including: &Unit, config: &PackageConfig) -> bool {
     let named = match resolve_relative_to_package(&part.uri, uri) {
         Some(named) => named,
-        None => uri.to_string(),
+        None => package_address(uri).into_owned(),
     };
     if named == including.uri {
         return true;
--- crates/parity/src/analysis.rs
@@ -1530,7 +1530,7 @@ fn uri_in_package(
     config: Option<&dartforge_elements::PackageConfig>,
 ) -> Option<String> {
     // The package needs no search for the other addresses.
-    if uri.contains(':') || uri.starts_with("//") {
+    if dartforge_elements::load::has_scheme(uri) || uri.starts_with("//") {
         return None;
     }
     let file = base.join("x.dart");
@@ -1546,16 +1546,19 @@ fn resolve_directive_uri(
     base: &Path,
     config: Option<&dartforge_elements::PackageConfig>,
 ) -> Option<PathBuf> {
+    let uri = &*dartforge_elements::load::package_address(uri);
     if uri.starts_with("package:") {
         return config?.resolve_package_uri(uri).ok();
     }
-    if uri.contains(':') {
+    if dartforge_elements::load::has_scheme(uri) {
         return None;
     }
     if let Some(named) = uri_in_package(uri, base, config) {
         return config?.resolve_package_uri(&named).ok();
     }
-    Some(dartforge_elements::load::file_of_uri(base, uri))
+    Some(dartforge_elements::load::file_of_directive(
+        base, uri, false,
+    ))
 }
 
 /// [`resolve_directive_uri`] as a key of the open texts.
@@ -3840,13 +3843,12 @@ impl Engine {
         program: &dartforge_elements::model::Program,
         texts: &HashMap<std::path::PathBuf, String>,
     ) -> Option<String> {
+        let uri = &*dartforge_elements::load::package_address(uri);
         let path = if let Some(name) = uri.strip_prefix("dart:") {
             match name.split_once('/') {
                 Some((lib, rest)) => self.sdk.libraries.get(lib)?.path.parent()?.join(rest),
                 None => self.sdk.libraries.get(name)?.path.clone(),
             }
-        } else if uri.starts_with("package:") {
-            config?.resolve_package_uri(uri).ok()?
         } else {
             resolve_directive_uri(uri, base, config)?
         };
@@ -3888,7 +3890,7 @@ impl Engine {
         {
             return Some(u.uri.clone());
         }
-        if uri.contains(':') {
+        if dartforge_elements::load::has_scheme(uri) {
             return Some(uri.to_string());
         }
         let abs = k.to_string_lossy().replace('\\', "/");
@@ -3912,8 +3914,10 @@ impl Engine {
             // `import ''` resolves to the library itself, which exists.
             return None;
         }
-        let exists = if let Some(name) = uri.strip_prefix("dart:") {
+        let address = dartforge_elements::load::package_address(uri);
+        let exists = if let Some(name) = address.strip_prefix("dart:") {
             match name.split_once('/') {
+                Some((lib, "")) => self.sdk_libraries.contains(lib),
                 // `dart:async/future.dart`: a file next to the `dart:async` library.
                 Some((lib, rest)) => self
                     .sdk
@@ -3923,12 +3927,10 @@ impl Engine {
                     .is_some_and(|d| dartforge_elements::fs_cache::is_file(&d.join(rest))),
                 None => self.sdk_libraries.contains(name),
             }
-        } else if uri.starts_with("package:") {
-            match config.map(|c| c.resolve_package_uri(uri)) {
-                Some(Ok(p)) => dartforge_elements::fs_cache::is_file(&p),
-                _ => false,
-            }
-        } else if uri.contains(':') {
+        } else if address.starts_with("package:") {
+            resolve_directive_uri(uri, base, config)
+                .is_some_and(|p| dartforge_elements::fs_cache::is_file(&p))
+        } else if dartforge_elements::load::has_scheme(uri) {
             // Other schemes (`dart-ext:`, `http:`): out of scope.
             return None;
         } else {
@@ -3939,7 +3941,7 @@ impl Engine {
         if exists {
             return None;
         }
-        let code = if !uri.starts_with("dart:") && is_generated(uri) {
+        let code = if !address.starts_with("dart:") && is_generated(uri) {
             codes::compile_time_error::URI_HAS_NOT_BEEN_GENERATED
         } else {
             codes::compile_time_error::URI_DOES_NOT_EXIST
@@ -3947,7 +3949,7 @@ impl Engine {
         // In a `part` with a relative URI, the analyzer shows the resolved URI
         // (`package:p/a.dart` in a package, `file:///…/a.dart` outside one); in
         // `import`/`export`, the directive's text.
-        if part && !uri.contains(':') {
+        if part && !dartforge_elements::load::has_scheme(uri) {
             if let Some(named) = uri_in_package(uri, base, config) {
                 return Some(Diagnostic::with_code(code, span, [named.as_str()]));
             }
~~~~

## Código: js141

~~~~diff
--- crates/emit_js/src/accessor_inline.rs
@@ -712,6 +712,15 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         Some(Js::prim(format!("({}[{store}] ?? {js})", recv.code)))
     }
 
+    /// The body of `fid` gives a value of type `got` where it needs a `want`
+    /// with no check: the type proves it, or the function trusts its implicit
+    /// casts. `dynamic`, alone or inside a type, proves nothing (JS141).
+    fn fits_unchecked(&self, fid: FunctionElementId, got: &Ty, want: &Ty) -> bool {
+        self.ctx.proves_subtype(got, want)
+            || (!crate::checks::Checks::of_function(self.ctx, fid).downcasts
+                && self.ctx.is_subtype(got, want))
+    }
+
     /// `recv.name` through the getter of `m` (of type `ty`), written in place
     /// when it is trivial and the only target.
     pub(crate) fn inline_getter(
@@ -741,9 +750,10 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             return None;
         }
         let this_ty = self.ctx.as_super(&recv_ty.non_null(), m.class)?;
-        let (js, got) =
-            self.in_body_of(g.unit, m.class, |s| s.inline_expr(g.expr, recv, &this_ty))?;
-        self.ctx.is_subtype(&got, ty).then(|| (js, ty.clone()))
+        let (js, got) = self.in_body_of(g.unit, fid, m.class, |s| {
+            s.inline_expr(g.expr, recv, &this_ty)
+        })?;
+        self.fits_unchecked(fid, &got, ty).then(|| (js, ty.clone()))
     }
 
     /// `recv.name = v` through a setter, written in place when it is trivial
@@ -787,7 +797,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         }
         let this_ty = self.ctx.as_super(&recv_ty.non_null(), m.class)?;
         let param_ty = self.ctx.member_ty(&m);
-        self.in_body_of(s.unit, m.class, |e| {
+        self.in_body_of(s.unit, fid, m.class, |e| {
             let ast = &e.ctx.program.unit(e.unit).ast;
             let (chain, chain_ty, field) = match &ast.expr(s.target).kind {
                 ExprKind::Identifier(n) => (recv.clone(), this_ty.clone(), n.sym),
@@ -822,7 +832,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             if !same_declaration(e.ctx, target.kind, *member) {
                 return why("another field declaration", name);
             }
-            if !e.ctx.is_subtype(&param_ty, &e.ctx.member_ty(&target)) {
+            if !e.fits_unchecked(fid, &param_ty, &e.ctx.member_ty(&target)) {
                 return why("value type", name);
             }
             if let Some(js) = e.inline_setter(&chain, &chain_ty, &field, v) {
@@ -855,21 +865,23 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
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
 
--- crates/emit_js/src/call_inline.rs
@@ -399,14 +399,14 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             let Some(at) = self.common_type(a.value) else {
                 return why("a-type", self.ctx, fid);
             };
-            if at.is_dynamic() || !self.ctx.is_subtype(&at, t) {
+            if at.is_dynamic() || !self.ctx.proves_subtype(&at, t) {
                 return why("a4", self.ctx, fid);
             }
         }
         let mut emitted = Vec::new();
         for (a, t) in arguments.args.iter().zip(&declared) {
             let (js, at) = self.emit_expr(a.value, Some(t));
-            let ty = if !at.is_dynamic() && self.ctx.is_subtype(&at, t) {
+            let ty = if !at.is_dynamic() && self.ctx.proves_subtype(&at, t) {
                 at
             } else {
                 t.clone()
@@ -539,7 +539,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         let bool_ty = self.ctx.t_bool();
         let fits = |e: &Self, x: ExprId, t: &Ty| {
             e.common_type(x)
-                .is_some_and(|xt| !xt.is_dynamic() && e.ctx.is_subtype(&xt, t))
+                .is_some_and(|xt| !xt.is_dynamic() && e.ctx.proves_subtype(&xt, t))
         };
         let typed =
             body.guards.iter().all(|g| fits(self, g.0, &bool_ty)) && fits(self, body.result, &ret);
@@ -554,8 +554,8 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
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
@@ -563,6 +563,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         );
         self.unit = body.unit;
         self.lib = self.ctx.program.function(fid).library;
+        self.checks = crate::checks::Checks::of_function(self.ctx, fid);
         self.inline_depth += 1;
         self.push_scope();
         // Every value is a literal, a temporary or a read without effect.
@@ -601,7 +602,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         self.pop_scope();
         self.inline_pure.truncate(pure_mark);
         self.inline_depth -= 1;
-        (self.unit, self.lib) = saved;
+        (self.unit, self.lib, self.checks) = saved;
         (self.class, self.extension_this, self.current_extension) = saved_scope;
         if !guarded {
             if effects.is_empty() {
--- crates/emit_js/src/closed_list_window.rs
@@ -199,7 +199,7 @@ impl FnEmitter<'_, '_> {
             );
         }
 
-        if !self.ctx.is_subtype(&Ty::iface(class), element)
+        if !self.ctx.proves_subtype(&Ty::iface(class), element)
             || self.ctx.program.library(c.library).uri.starts_with("dart:")
             || !c.type_params.is_empty()
             || !c.mixins.is_empty()
--- crates/emit_js/src/expr.rs
@@ -5742,9 +5742,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         if !self.checks.downcasts || !self.common_type(index)?.is_dynamic() {
             return None;
         }
-        // `is_subtype` says yes of `dynamic`.
-        let fits =
-            |write: &Ty| read.is_some_and(|r| !r.is_dynamic() && self.ctx.is_subtype(&r, write));
+        let fits = |write: &Ty| read.is_some_and(|r| self.ctx.proves_subtype(&r, write));
         write.filter(|w| !fits(w))
     }
 
--- crates/emit_js/src/fresh_list_append.rs
@@ -443,7 +443,7 @@ impl FnEmitter<'_, '_> {
         {
             return None;
         }
-        if !self.ctx.is_subtype(&Ty::iface(class), &fact.element) {
+        if !self.ctx.proves_subtype(&Ty::iface(class), &fact.element) {
             return None;
         }
         Some(fact)
~~~~

## Código: js116

~~~~diff
--- crates/emit_js/src/async_machine.rs
@@ -47,11 +47,15 @@ type Refusal = &'static str;
 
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
@@ -130,6 +134,7 @@ pub(crate) fn lower_async(
         loop_depth: 0,
         inline_returns: Vec::new(),
         try_starts: Vec::new(),
+        user_futures,
     };
     // Bindings of the blocks that need states, with their renames, before
     // anything is rendered (a closure may name a binding declared later).
@@ -354,6 +359,8 @@ struct Lower<'s> {
     inline_returns: Vec<InlineReturn>,
     /// Starts of the `try`s that need states, sorted.
     try_starts: Vec<u32>,
+    /// [`lower_async`].
+    user_futures: bool,
 }
 
 /// Where the `return` of an inlined IIFE goes.
@@ -1267,8 +1274,13 @@ impl Lower<'_> {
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
@@ -1867,7 +1879,23 @@ mod tests {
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
--- crates/emit_js/src/body.rs
@@ -1896,7 +1896,17 @@ return async._asyncStartSync(t$body, t$completer);\n}}"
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
--- crates/emit_js/src/filter.rs
@@ -132,6 +132,11 @@ pub trait Liveness {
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
--- crates/emit_js/src/lib.rs
@@ -1418,6 +1418,9 @@ pub fn write_with_options(
 ///   `unicode: true`, and steps over a whole pair after an empty match; from there,
 ///   `String.indexOf` does not go below its start (JS209; the production profile
 ///   patches `regexp_helper.dart` and `js_string.dart`, `sdk_patches`).
+/// * `await` on a future written by the user hands its `then` a function of
+///   the type of that future, and an error thrown there completes the function
+///   at once (JS116; the production profile patches `async_patch.dart`).
 ///
 /// ```
 /// let line = r#"      genericContext[$add]("T" + dart.strSafe(offset + i));"#;
@@ -1551,6 +1554,37 @@ pub fn patch_dart_sdk(text: &str) -> std::borrow::Cow<'_, str> {
             "firstMatchAfter(re, this, start);\n      return match == null ? -1 : match.start;",
             "firstMatchAfter(re, this, start);\n      return match == null ? -1 : match.start < start ? start : match.start;",
         ),
+        // JS116: the continuation of an `await` on a future written by the
+        // user takes the type argument of that future, and the error that its
+        // `then` throws completes the function at once, or goes to the zone when
+        // the function has ended (see `sdk_patches`).
+        // The development output calls these helpers, those of dart2js, and
+        // not the `async.async` of DDC.
+        (
+            r#"    object.then(dart_rti._Universe.eval(dart_rti._theUniverse(), "@", true), thenCallback, {onError: errorCallback});
+"#,
+            r#"    try {
+      object.then(dart_rti._Universe.eval(dart_rti._theUniverse(), "@", true), dart.fn(value => thenCallback(value), dart_rti.evalInInstance(object, "@(Future.T)")), {onError: errorCallback});
+    } catch (e) {
+      if (completer != null) completer.isSync = true;
+      throw e;
+    }
+"#,
+        ),
+        (
+            "async._asyncRethrow = function _asyncRethrow(object, completer) {\n",
+            r#"async._asyncRethrow = function _asyncRethrow(object, completer) {
+  if (completer.isCompleted) completer = async._makeAsyncAwaitCompleter(dart_rti._Universe.eval(dart_rti._theUniverse(), "@", true));
+"#,
+        ),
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
--- crates/emit_js/src/own_sdk.rs
@@ -518,6 +518,7 @@ impl SdkMode {
                 match n {
                     "extensionSymbol" => Some(Intrinsic::ExtensionSymbol),
                     "_jsInstanceOf" => Some(Intrinsic::InstanceOf),
+                    "extractTypeArguments" => Some(Intrinsic::ExtractTypeArguments),
                     _ => None,
                 }
             } else if lib == js_helper {
@@ -2264,6 +2265,24 @@ pub fn js_statement(e: &mut FnEmitter, x: ExprId) -> Option<String> {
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
@@ -2520,30 +2539,38 @@ pub fn emit_intrinsic(
             let Ty::Iface { class, .. } = t else {
                 return None;
             };
-            let cname = e.ctx.class_name(class).to_string();
             let params: Vec<String> = e.ctx.class_params[class.0 as usize]
                 .iter()
                 .map(|p| p.name.clone())
                 .collect();
             let (inst, _) = e.emit_expr(*pos.first()?, None);
-            let (f, _) = e.emit_expr(*pos.get(1)?, None);
+            // A known function that takes only these type arguments: the call is
+            // direct, without its type and the dynamic calls.
+            let callee = *pos.get(1)?;
+            let direct = called_function(e, callee)
+                .is_some_and(|f| takes_only_types(e.ctx, f, params.len()));
+            let f = if direct {
+                foreign_arg(e, callee)
+            } else {
+                e.emit_expr(callee, None).0
+            };
             let tmp = e.temp();
             let extracted: Vec<String> = params
                 .iter()
                 .map(|p| {
                     format!(
                         "dart_rti.evalInInstance({tmp}, {})",
-                        js::string_literal(&format!("{cname}.{p}"))
+                        js::string_literal(&e.ctx.type_var_key(class, p))
                     )
                 })
                 .collect();
+            let call = if direct {
+                format!("{}({})", f.code, extracted.join(", "))
+            } else {
+                format!("dart.dgcall({}, [{}], [])", f.code, extracted.join(", "))
+            };
             Some((
-                Js::prim(format!(
-                    "({tmp} = {}, dart.dgcall({}, [{}], []))",
-                    inst.code,
-                    f.code,
-                    extracted.join(", ")
-                )),
+                Js::prim(format!("({tmp} = {}, {call})", inst.code)),
                 Ty::Dynamic,
             ))
         }
--- crates/emit_js/src/sdk_patches.rs
@@ -1451,6 +1451,88 @@ void _startMicrotaskLoop() {
         "    future._thenAwait(thenCallback, errorCallback);\n",
         "    future._thenAwaitDynamic(thenCallback, errorCallback);\n",
     ),
+    // JS116. The continuation of an `await` received by the `then` of a future
+    // written by the user takes the type argument of that future, as on the VM
+    // (`_SuspendState._awaitUserDefinedFuture`): `then` cannot cast it to
+    // `Function(dynamic)` nor call it dynamically with a value of another
+    // type. dart2js gives a `(dynamic) => void` and the ill-typed value goes on
+    // (UP51). A library future already guarantees its value: its branch is
+    // the same, and this one is a function of its own. It names the function of
+    // `dart:_runtime`, which the emitter writes in place: the text of the one of
+    // `dart:_internal` calls it, and nothing defines it. At `-O3` and `-O4`, which
+    // drop the implicit checks, the value is not checked, as in dart2js.
+    //
+    // An error that `then` throws leaves the function through the `await`;
+    // on the VM the function has already suspended, so from then on its future
+    // completes at once and not in a microtask (`_SuspendState._handleException`):
+    // the `await` takes the completer of the function, which the `async*` ones do
+    // not have. When `then` has already run the function to its end, and only then
+    // throws, its future has a result: the error goes to one that nobody listens
+    // to, which hands it to the zone.
+    (
+        None,
+        "_internal/js_dev_runtime/patch/async_patch.dart",
+        "    show JS, JS_RAW_EXCEPTION, JSExportName, RAW_DART_FUNCTION_REF;\n",
+        "    show JS, JS_GET_FLAG, JS_RAW_EXCEPTION, JSExportName, RAW_DART_FUNCTION_REF, TYPE_REF;\n",
+    ),
+    (
+        None,
+        "_internal/js_dev_runtime/patch/async_patch.dart",
+        "    object.then(thenCallback, onError: errorCallback);\n",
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
+    ),
+    (
+        None,
+        "_internal/js_dev_runtime/patch/async_patch.dart",
+        "  completer.completeError(dart.getThrown(object)!, dart.stackTrace(object));\n",
+        "  if (completer.isCompleted) completer = _AsyncAwaitCompleter();\n  completer.completeError(dart.getThrown(object)!, dart.stackTrace(object));\n",
+    ),
+    (
+        None,
+        "_internal/js_dev_runtime/patch/async_patch.dart",
+        "typedef _WrappedAsyncBody = void Function(int errorCode, Object? result);\n",
+        r#"typedef _WrappedAsyncBody = void Function(int errorCode, Object? result);
+
+/// `await` on a future that is not a [_Future], in the function of [completer].
+void _awaitUserFuture(Future object, Function next, Function onError,
+    _AsyncAwaitCompleter? completer) {
+  try {
+    object.then(
+        unsafeCast(JS_GET_FLAG('OMIT_IMPLICIT_CHECKS')
+            ? next
+            : dart.fn(JS('', '(value) => #(value)', next),
+                dart.extractTypeArguments<Future>(object, _continuationType))),
+        onError: onError);
+  } catch (_) {
+    if (completer != null) completer.isSync = true;
+    rethrow;
+  }
+}
+
+/// The type of the function that continues an `await` on a `Future<T>`.
+Object? _continuationType<T>() => TYPE_REF<dynamic Function(T)>();
+"#,
+    ),
     // In the root zone, `registerBinaryCallback` returns its callback: the
     // body of every `async` invocation was a `dart.fn` closure (with its
     // rti) around the protected step, made through `Zone.current`'s
--- crates/emit_js_production/src/filter.rs
@@ -318,6 +318,14 @@ impl Liveness for Adapter<'_> {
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
~~~~

## Código: js141-names

~~~~diff
--- crates/emit_js/src/accessor_inline.rs
@@ -718,7 +718,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
     fn fits_unchecked(&self, fid: FunctionElementId, got: &Ty, want: &Ty) -> bool {
         self.ctx.proves_subtype(got, want)
             || (!crate::checks::Checks::of_function(self.ctx, fid).downcasts
-                && self.ctx.is_subtype(got, want))
+                && self.ctx.fits_with_check(got, want))
     }
 
     /// `recv.name` through the getter of `m` (of type `ty`), written in place
--- crates/emit_js/src/call.rs
@@ -582,7 +582,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             {
                 continue;
             }
-            if self.ctx.is_subtype(&s, &p.bound.subst(subst)) {
+            if self.ctx.fits_with_check(&s, &p.bound.subst(subst)) {
                 continue;
             }
             self.match_type(&p.bound, &s, free, subst);
@@ -1131,7 +1131,9 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                         // type the common inference gave the read.
                         let mty = match implicit_this.or(node).and_then(|n| self.common_type(n)) {
                             Some(t)
-                                if !t.is_dynamic() && t != mty && self.ctx.is_subtype(&t, &mty) =>
+                                if !t.is_dynamic()
+                                    && t != mty
+                                    && self.ctx.fits_with_check(&t, &mty) =>
                             {
                                 t
                             }
@@ -2198,7 +2200,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                     (Some(e), AsyncKind::None)
                         if !e.is_dynamic()
                             && !e.mentions_params()
-                            && self.ctx.is_subtype(&i, e)
+                            && self.ctx.fits_with_check(&i, e)
                             && !matches!(i, Ty::Never) =>
                     {
                         if matches!(e, Ty::Void) {
@@ -2315,7 +2317,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             .and_then(|c| self.ctx.as_super(&r.non_null(), c))
             .and_then(|s| s.args().first().cloned());
         match e {
-            Some(e) if !self.ctx.is_subtype(&inferred, &e) => r.clone(),
+            Some(e) if !self.ctx.fits_with_check(&inferred, &e) => r.clone(),
             _ => inferred,
         }
     }
--- crates/emit_js/src/ctx.rs
@@ -3787,12 +3787,13 @@ impl<'a> Ctx<'a> {
     // Approximate subtyping and LUB
     // -----------------------------------------------------------------------
 
-    /// Whether `a` may be used where `b` is expected: a `dynamic` is accepted as
-    /// any type, also inside another one (`List<dynamic>` as `List<int>`). It
-    /// chooses types; it does not prove that a value has the type `b`
-    /// ([`Self::proves_subtype`]).
-    pub fn is_subtype(&self, a: &Ty, b: &Ty) -> bool {
-        self.is_subtype_depth(a, b, 0, false)
+    /// Whether an `a` may be used where a `b` is expected, perhaps after a check
+    /// at run time: a `dynamic` fits any type, also inside another one
+    /// (`List<dynamic>` where a `List<int>` is). It only chooses between types.
+    /// Before leaving out a check, or writing a body where it is called, the
+    /// question is [`Self::proves_subtype`] (JS124, JS141).
+    pub fn fits_with_check(&self, a: &Ty, b: &Ty) -> bool {
+        self.subtype_depth(a, b, 0, false)
     }
 
     /// Whether every value of the static type `a` has the type `b`, by the
@@ -3801,10 +3802,10 @@ impl<'a> Ctx<'a> {
     /// type test, the test of a pattern. "No" may also mean "not known": the
     /// test then stays.
     pub fn proves_subtype(&self, a: &Ty, b: &Ty) -> bool {
-        self.is_subtype_depth(a, b, 0, true)
+        self.subtype_depth(a, b, 0, true)
     }
 
-    fn is_subtype_depth(&self, a: &Ty, b: &Ty, depth: u32, proof: bool) -> bool {
+    fn subtype_depth(&self, a: &Ty, b: &Ty, depth: u32, proof: bool) -> bool {
         // A cycle of bounds (`X extends FutureOr<X>`) derives nothing, as in
         // `dartforge_types::subtyping`: the value is tested at run time.
         if depth > 24 {
@@ -3819,7 +3820,7 @@ impl<'a> Ctx<'a> {
                 Ty::Iface {
                     class, nullable, ..
                 } => *nullable && Some(*class) == self.object,
-                Ty::FutureOr { arg, .. } => self.is_subtype_depth(a, arg, depth + 1, proof),
+                Ty::FutureOr { arg, .. } => self.subtype_depth(a, arg, depth + 1, proof),
                 _ => false,
             },
             (Ty::Dynamic, _) => true,
@@ -3836,15 +3837,15 @@ impl<'a> Ctx<'a> {
                     return false;
                 }
                 let an = a.non_null();
-                self.is_subtype_depth(&an, arg, depth + 1, proof)
-                    || self.is_subtype_depth(&an, &self.t_future((**arg).clone()), depth + 1, proof)
+                self.subtype_depth(&an, arg, depth + 1, proof)
+                    || self.subtype_depth(&an, &self.t_future((**arg).clone()), depth + 1, proof)
             }
             (Ty::FutureOr { arg, nullable }, b) => {
                 if *nullable && !b.is_nullable() {
                     return false;
                 }
-                self.is_subtype_depth(arg, b, depth + 1, proof)
-                    && self.is_subtype_depth(&self.t_future((**arg).clone()), b, depth + 1, proof)
+                self.subtype_depth(arg, b, depth + 1, proof)
+                    && self.subtype_depth(&self.t_future((**arg).clone()), b, depth + 1, proof)
             }
             (Ty::Param { id, nullable, .. }, b) => {
                 if let Ty::Param {
@@ -3861,7 +3862,7 @@ impl<'a> Ctx<'a> {
                     return false;
                 }
                 let bound = self.bound_of(*id);
-                self.is_subtype_depth(&bound, b, depth + 1, proof)
+                self.subtype_depth(&bound, b, depth + 1, proof)
             }
             (_, Ty::Param { .. }) => false,
             (
@@ -3888,7 +3889,7 @@ impl<'a> Ctx<'a> {
                 sargs
                     .iter()
                     .zip(args2.iter())
-                    .all(|(x, y)| self.is_subtype_depth(x, y, depth + 1, proof))
+                    .all(|(x, y)| self.subtype_depth(x, y, depth + 1, proof))
             }
             (
                 Ty::Iface {
@@ -3940,7 +3941,7 @@ impl<'a> Ctx<'a> {
                 {
                     return false;
                 }
-                if !self.is_subtype_depth(ret, r2, depth + 1, proof) {
+                if !self.subtype_depth(ret, r2, depth + 1, proof) {
                     return false;
                 }
                 if pos.len() > p2.len() || pos.len() + opt.len() < p2.len() + o2.len() {
@@ -3952,14 +3953,14 @@ impl<'a> Ctx<'a> {
                     } else {
                         &opt[i - pos.len()]
                     };
-                    if !self.is_subtype_depth(t2, t1, depth + 1, proof) {
+                    if !self.subtype_depth(t2, t1, depth + 1, proof) {
                         return false;
                     }
                 }
                 for (n, t2, _) in n2 {
                     match named.iter().find(|(m, _, _)| m == n) {
                         Some((_, t1, _)) => {
-                            if !self.is_subtype_depth(t2, t1, depth + 1, proof) {
+                            if !self.subtype_depth(t2, t1, depth + 1, proof) {
                                 return false;
                             }
                         }
@@ -3986,9 +3987,9 @@ impl<'a> Ctx<'a> {
                     && pos
                         .iter()
                         .zip(p2)
-                        .all(|(x, y)| self.is_subtype_depth(x, y, depth + 1, proof))
+                        .all(|(x, y)| self.subtype_depth(x, y, depth + 1, proof))
                     && named.iter().zip(n2).all(|((a, x), (b, y))| {
-                        a == b && self.is_subtype_depth(x, y, depth + 1, proof)
+                        a == b && self.subtype_depth(x, y, depth + 1, proof)
                     })
             }
             (
--- crates/emit_js/src/expr.rs
@@ -747,7 +747,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             {
                 ty
             }
-            Some(c) if !c.is_dynamic() && c != ty && self.ctx.is_subtype(&c, &ty) => c,
+            Some(c) if !c.is_dynamic() && c != ty && self.ctx.fits_with_check(&c, &ty) => c,
             _ => ty,
         }
     }
@@ -1186,7 +1186,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             // `null as dynamic`: only a type that may refuse `null` checks it.
             let may_fail = js.code != "null"
                 || matches!(expected, Ty::Param { .. })
-                || !self.ctx.is_subtype(&Ty::Null, expected);
+                || !self.ctx.proves_subtype(&Ty::Null, expected);
             if needs_cast && may_fail && self.checks.downcasts {
                 return (self.as_cast(&js, expected), expected.clone());
             }
@@ -1974,7 +1974,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                 // Local variable promotion.
                 if let ExprKind::Identifier(n) = &self.expr(*value).kind {
                     if self.lookup_local(n.sym).is_some()
-                        && (self.ctx.is_subtype(&t, &vty) || vty.is_dynamic())
+                        && (self.ctx.proves_subtype(&t, &vty) || vty.is_dynamic())
                     {
                         if *negated {
                             self.negated_promotions.push((n.sym, t.clone()));
@@ -4386,7 +4386,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                 continue;
             }
             let on_s = on.subst(&subst);
-            if !self.ctx.is_subtype(recv_nn, &on_s) && !recv_nn.is_dynamic() {
+            if !self.ctx.fits_with_check(recv_nn, &on_s) && !recv_nn.is_dynamic() {
                 continue;
             }
             // The inferred arguments must satisfy the bounds
@@ -4399,7 +4399,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                 subst.get(&p.id).is_none_or(|a| {
                     a.is_dynamic()
                         || matches!(a, Ty::Fn { type_params, .. } if !type_params.is_empty())
-                        || self.ctx.is_subtype(a, &p.bound.subst(&subst))
+                        || self.ctx.fits_with_check(a, &p.bound.subst(&subst))
                 })
             });
             if !within_bounds {
@@ -4432,7 +4432,10 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                         .with_tops(&top);
                     let on_s = on_s.with_tops(&top);
                     let order = |a: &Ty, b: &Ty| {
-                        let (ab, ba) = (self.ctx.is_subtype(a, b), self.ctx.is_subtype(b, a));
+                        let (ab, ba) = (
+                            self.ctx.fits_with_check(a, b),
+                            self.ctx.fits_with_check(b, a),
+                        );
                         ab.cmp(&ba)
                     };
                     order(&on_s, &bon)
@@ -6985,7 +6988,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                         // Promotion by assignment: a `dynamic`/nullable local takes the value's type when compatible.
                         if lty.is_nullable()
                             && !lty.is_dynamic()
-                            && self.ctx.is_subtype(vty, &lty)
+                            && self.ctx.fits_with_check(vty, &lty)
                             && !vty.is_dynamic()
                             && !matches!(vty, Ty::Null)
                         {
--- crates/emit_js/src/own_sdk.rs
@@ -1458,8 +1458,13 @@ pub fn covariance_stubs(ctx: &Ctx, c: ClassId) -> Vec<CovarianceStub> {
                     .filter_map(|st| ctx.lookup_member(st, &name, false, library))
                     .map(|m| ctx.member_ty(&m))
                     .collect();
+                // Two generic functions are not proved to agree.
                 sigs.iter()
-                    .find(|t| sigs.iter().all(|u| ctx.is_subtype(t, u)))
+                    .find(|t| sigs.iter().all(|u| ctx.proves_subtype(t, u)))
+                    .or_else(|| {
+                        sigs.iter()
+                            .find(|t| sigs.iter().all(|u| ctx.fits_with_check(t, u)))
+                    })
                     .or_else(|| sigs.first())
                     .cloned()
                     .unwrap_or(Ty::Dynamic)
--- crates/emit_js/src/pattern.rs
@@ -896,7 +896,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                         // (`visitRelationalPattern`): `-O3` and `-O4` keep it.
                         let bool_ = self.ctx.t_bool();
                         let test = if self.checks.explicit_casts
-                            && (ty.is_dynamic() || !self.ctx.is_subtype(&ty, &bool_))
+                            && !self.ctx.proves_subtype(&ty, &bool_)
                         {
                             self.as_cast(&test, &bool_)
                         } else {
~~~~

## Código: fe30

~~~~diff
--- crates/types/src/bound_checks.rs
@@ -143,6 +143,16 @@ pub fn arguments_out_of_bounds(
                 continue;
             }
             let super_allowed = !without_super.contains(&id);
+            // Without the display decoration, a recorded type does not say that
+            // it came from an alias: its bounds are those of the written name.
+            // (The table may still have decorated types: the alias bounds of
+            // `TypeTable::alias_bounds`.)
+            if !v.table.preserve_decoration
+                && let Some(Element::Typedef(alias)) = v.element(name)
+            {
+                v.check_alias(alias, t.span, args, super_allowed, &mut out);
+                continue;
+            }
             match inferred_mixins
                 .get(&id)
                 .copied()
@@ -269,6 +279,27 @@ fn swap_top_and_bottom(v: &mut Verifier<'_>, t: TypeId, va: Variance_) -> TypeId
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
@@ -571,12 +602,15 @@ impl Verifier<'_> {
             return;
         }
         let mut inv = Vec::with_capacity(types.len());
-        for (&x, &p) in types.iter().zip(params.iter()) {
+        for (i, (&x, &p)) in types.iter().zip(params.iter()).enumerate() {
             let va = match alias_target {
                 Some(tgt) => variance_in(self.table, tgt, p, Variance_::Co).combine(Variance_::Co),
                 None => Variance_::Co,
             };
-            inv.push(swap_top_and_bottom(self, x, va));
+            inv.push(match written_ones.get(i) {
+                Some(&node) => self.swap_written(node, x, va),
+                None => swap_top_and_bottom(self, x, va),
+            });
         }
         context.push(format!("The inverted type '{the_name}<{}>' is also not regular-bounded, so the type is not well-bounded.", list(self, &inv)));
         for (i, &p) in params.iter().enumerate() {
@@ -848,6 +882,226 @@ impl Verifier<'_> {
         self.check_parts(t, parts, typ, args, super_allowed, out);
     }
 
+    /// A written alias, with or without arguments, by its element.
+    fn check_alias(
+        &mut self,
+        alias: dartforge_elements::model::TypedefId,
+        typ: Span,
+        args: &[ast::TypeId],
+        super_allowed: bool,
+        out: &mut Vec<Diagnostic>,
+    ) {
+        let el = Element::Typedef(alias);
+        let Some((params, tgt)) = self.parameters(el) else {
+            return;
+        };
+        let types = if args.is_empty() {
+            self.default_arguments(&params, tgt)
+        } else if params.len() == args.len()
+            && let Some(types) = args.iter().map(|&x| self.node_type(x)).collect()
+        {
+            types
+        } else {
+            return;
+        };
+        if let Some((t, parts)) = self.assemble(el, tgt, &params, types) {
+            self.check_parts(t, parts, typ, args, super_allowed, out);
+        }
+    }
+
+    /// [`swap_top_and_bottom`] of the type `t` written at `node`, whose names
+    /// tell the aliases inside it that `t` lost without the display decoration.
+    fn swap_written(&mut self, node: ast::TypeId, t: TypeId, va: Variance_) -> TypeId {
+        let swapped = swap_top_and_bottom(self, t, va);
+        let whole = (va == Variance_::Contra && swapped == self.core.object_nullable)
+            || (va != Variance_::Contra && swapped == self.core.never);
+        if whole || self.table.preserve_decoration {
+            return swapped;
+        }
+        let no = self.ast().ty(node);
+        let is_nullable = no.nullable;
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
+        };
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
+        // `FutureOr` is a class by its name alone.
+        let class = matches!(
+            self.table.get(t),
+            Type::Interface { .. } | Type::ExtensionType { .. }
+        );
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
+        };
+        if types.len() != params.len() {
+            return None;
+        }
+        let mut new_ = Vec::with_capacity(types.len());
+        for (&(node, x), &p) in types.iter().zip(params.iter()) {
+            let vp = tgt.map_or(Variance_::Co, |tgt| {
+                variance_in(self.table, tgt, p, Variance_::Co)
+            });
+            new_.push(self.swap_at(node, x, vp.combine(va)));
+        }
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
+        }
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
+    }
+
     /// The type `el<types>` and its parts.
     fn assemble(
         &mut self,
--- crates/types/src/inference/statements.rs
@@ -1454,6 +1454,10 @@ pub(crate) fn for_initialization(inf: &mut BodyInferrer<'_>, cx: &mut Body, init
             if let Some(v) = vl.variables.first() {
                 validate_loop_annotations(inf, cx, v.name.span.start);
             }
+            // As in a block, a name hides the outer one before its declaration.
+            for v in vl.variables.iter() {
+                cx.declare_forward(v.name.sym, v.name.span);
+            }
             variable_declaration(inf, cx, vl);
         }
         ast::ForInit::Expression(e) => {
~~~~

## Código: n32

Não copiados: `elements/src/model.rs`, `elements/src/outline.rs`, `emit_js/src/body.rs`, `emit_js/src/call.rs`, `emit_js/src/ctx.rs`, `emit_native/src/lower/expressions.rs`, `emit_native/src/lower/fn_builder.rs`, `emit_native/src/lower/rti.rs`, `emit_native/src/lower/sdk_source.rs`, `frontend/src/parser/declarations.rs`, `frontend/src/parser/expressions.rs`, `frontend/src/parser/mod.rs`, `frontend/src/parser/patterns.rs`, `frontend/src/parser/types.rs`, `types/src/const_eval/evaluation.rs`, `types/src/const_eval/potential.rs`, `types/src/inference/expr.rs`, `types/src/inference/functions.rs`, `types/src/resolve.rs`, `types/src/resolved.rs`.

~~~~diff
--- crates/emit_js/src/expr.rs
@@ -2075,65 +2075,27 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             }
             ExprKind::Await(inner) => {
                 let (v, vty) = self.emit_expr(*inner, None);
-                // A type variable promoted to a future type (`X & Future<A>`)
-                // flattens as that type.
-                let vty = self
-                    .promoted_bound(*inner)
-                    .filter(|b| {
-                        matches!(b, Ty::FutureOr { .. })
-                            || self
-                                .ctx
-                                .future_
-                                .and_then(|f| self.ctx.as_super(b, f))
-                                .is_some()
-                    })
-                    .unwrap_or(vty);
-                let ty = match &vty {
-                    Ty::FutureOr { arg, .. } => (**arg).clone(),
-                    Ty::Iface { .. } => {
-                        match self.ctx.future_.and_then(|f| self.ctx.as_super(&vty, f)) {
-                            Some(ft) => ft.args().first().cloned().unwrap_or(Ty::Dynamic),
-                            None => vty.clone(),
-                        }
-                    }
-                    // `flatten(X)` is that of its bound when the bound is a
-                    // future type (`X extends FutureOr<A>` flattens to `A`).
-                    Ty::Param { .. } => match self.ctx.resolve_param_bound(&vty) {
-                        Ty::FutureOr { arg, .. } => (*arg).clone(),
-                        bound => {
-                            match self.ctx.future_.and_then(|f| self.ctx.as_super(&bound, f)) {
-                                Some(ft) => ft.args().first().cloned().unwrap_or(Ty::Dynamic),
-                                None => vty.clone(),
-                            }
-                        }
-                    },
-                    _ => Ty::Dynamic,
-                };
-                // A value whose static type is not a future is awaited only if
-                // it is a `Future<flatten(S)>` (the CFE's runtime check type):
-                // `await o` with `Object o = Future<Object?>…` keeps the future.
-                let needs_check = match &vty {
-                    Ty::FutureOr { .. } => true,
-                    Ty::Param { .. } => self
-                        .ctx
-                        .future_
-                        .and_then(|f| self.ctx.as_super(&vty, f))
-                        .is_none(),
-                    Ty::Iface { class, .. } => {
-                        self.ctx
-                            .future_
-                            .and_then(|f| self.ctx.as_super(&vty, f))
-                            .is_none()
-                            && ![
-                                self.ctx.int_,
-                                self.ctx.double_,
-                                self.ctx.num_,
-                                self.ctx.bool_,
-                                self.ctx.string_,
-                            ]
-                            .contains(&Some(*class))
+                // The type of the value and whether it must be tested before it is
+                // awaited (the CFE's runtime check type: `await o` with `Object o =
+                // Future<Object?>…` keeps the future).
+                let awaited = self
+                    .ctx
+                    .bodies
+                    .units
+                    .get(self.unit.0 as usize)
+                    .and_then(|u| u.awaits.get(&e).copied());
+                let (ty, needs_check) = match awaited {
+                    Some((t, tested)) => {
+                        let in_scope = self.common_ty_in_scope(t);
+                        // The type comes from the static type of the value, which only
+                        // names the variables of the declarations around it.
+                        debug_assert!(
+                            in_scope.is_some() || !tested,
+                            "the type of an `await` names a type variable out of scope"
+                        );
+                        (in_scope.unwrap_or_else(|| self.ctx.ty_of(t)), tested)
                     }
-                    _ => false,
+                    None => (self.flatten_future(&vty), false),
                 };
                 let v = match self.ctx.future_ {
                     Some(future) if needs_check => {
@@ -3631,16 +3593,8 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                     }
                 }
                 // Special type literals.
-                let special = match n.as_str() {
-                    "dynamic" => Some(Ty::Dynamic),
-                    "Never" => Some(Ty::Never),
-                    _ => None,
-                };
-                if let Some(t) = special {
-                    return (
-                        Js::prim(format!("dart_rti.createRuntimeType({})", self.rti(&t))),
-                        self.ctx.t_type(),
-                    );
+                if let Some(literal) = self.core_type_literal(&n) {
+                    return literal;
                 }
                 // Nothing in the lexical scope, the imports or the outline has
                 // the name: the program is invalid (the VM's `Undefined name`).
@@ -3653,6 +3607,17 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         }
     }
 
+    /// The type literal `dynamic` or `Never`, `dart:core`'s names without an element.
+    fn core_type_literal(&mut self, name: &str) -> Option<(Js, Ty)> {
+        let t = match name {
+            "dynamic" => Ty::Dynamic,
+            "Never" => Ty::Never,
+            _ => return None,
+        };
+        let js = Js::prim(format!("dart_rti.createRuntimeType({})", self.rti(&t)));
+        Some((js, self.ctx.t_type()))
+    }
+
     pub fn emit_element_get(&mut self, el: Element, n: &str) -> (Js, Ty) {
         match el {
             Element::Function(fid) => {
@@ -5258,10 +5223,10 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                         ));
                     }
                     let sym = self.ctx.sym(name)?;
-                    let b = self
-                        .ctx
-                        .program
-                        .lookup_prefixed_in_unit(self.unit, p, sym)?;
+                    let Some(b) = self.ctx.program.lookup_prefixed_in_unit(self.unit, p, sym)
+                    else {
+                        return self.core_type_literal(name);
+                    };
                     let el = b.getter.or(b.setter)?;
                     Some(self.emit_element_get(el, name))
                 }
--- crates/emit_native/src/lower/async_sm.rs
@@ -1054,8 +1054,14 @@ impl<'a, 'c> FnBuilder<'a, 'c> {
         self.terminate_raw(Operand::Constant(Constant::Null));
     }
 
-    /// `await e` (specification §17.34): suspends until the `Future` completes.
-    pub fn lower_await(&mut self, ast: &ast::Ast, e: ast::ExprId, span: Span) -> Operand {
+    /// `await e`, the expression `whole` (specification §17.34): suspends until the `Future` completes.
+    pub fn lower_await(
+        &mut self,
+        ast: &ast::Ast,
+        whole: ast::ExprId,
+        e: ast::ExprId,
+        span: Span,
+    ) -> Operand {
         if !self
             .async_state
             .as_ref()
@@ -1064,73 +1070,23 @@ impl<'a, 'c> FnBuilder<'a, 'c> {
             return self.unsupported("await outside an async function", span);
         }
         let v = self.lower_expr(ast, e);
-        let check = self.await_check_type(e);
+        let check = self.await_check_type(whole);
         self.await_value_checked(v, check, span)
     }
 
-    /// The CFE's runtime check type of `await e` (`AwaitExpression.runtimeCheckType`,
-    /// the VM's `_awaitWithTypeCheck`): when the static type `S` of `e` is not a
-    /// future type, the value is awaited only if it is a `Future<flatten(S)>`, and
-    /// otherwise it is the result itself — `await o` with `Object o =
-    /// Future<Object?>.value()` keeps the future, which is no `Future<Object>`.
-    /// `None` when no check is needed: `S` is a future type, `dynamic`, or a
-    /// class that cannot implement `Future`.
+    /// The CFE's runtime check type of the `await` expression `e`
+    /// (`AwaitExpression.runtimeCheckType`, the VM's `_awaitWithTypeCheck`): the
+    /// operand is awaited only if it is a `Future<flatten(S)>`, and otherwise it is
+    /// the result itself — `await o` with `Object o = Future<Object?>.value()` keeps
+    /// the future, which is no `Future<Object>`. `None` when inference found that no
+    /// test is needed (`BodyInferrer::await_type`).
     fn await_check_type(&self, e: ast::ExprId) -> Option<super::rti::Recipe> {
-        use dartforge_types::table::Type as T;
         let future = self.ctx.core.future_class?;
-        // An extension type awaits as its erasure (`ExtensionFuture`
-        // implementing `Future<String?>` is a future type).
-        let s = self.ctx.erase(self.ctx.get_type(self.unit_id, e)?);
-        let flattened = match self.ctx.table.get(s) {
-            T::FutureOr { arg, .. } => *arg,
-            T::Interface { class, args, .. } => {
-                let core = &self.ctx.core;
-                let sealed = [
-                    core.int_class,
-                    core.double_class,
-                    core.num_class,
-                    core.bool_class,
-                    core.string_class,
-                    core.null_class,
-                ];
-                if self.future_argument(*class, args).is_some() || sealed.contains(&Some(*class)) {
-                    return None;
-                }
-                s
-            }
-            T::TypeParameter { param, .. } | T::Intersection { param, .. } => {
-                // A promoted variable (`X & B`) flattens as its promotion,
-                // an unpromoted one as its bound when that is a future type.
-                let mut bound = match self.ctx.table.get(s) {
-                    T::Intersection { bound, .. } => *bound,
-                    _ => self.ctx.table.param(*param).bound,
-                };
-                // A bound that is another variable (`X extends Y`, `Y extends
-                // Future<int>`) flattens as that variable's bound.
-                for _ in 0..16 {
-                    bound = self.ctx.erase(bound);
-                    match self.ctx.table.get(bound) {
-                        T::TypeParameter { param, .. } => {
-                            bound = self.ctx.table.param(*param).bound
-                        }
-                        T::Intersection { bound: b, .. } => bound = *b,
-                        _ => break,
-                    }
-                }
-                match self.ctx.table.get(bound) {
-                    T::FutureOr { arg, .. } => *arg,
-                    T::Interface { class, args, .. } => {
-                        if self.future_argument(*class, args).is_some() {
-                            return None;
-                        }
-                        s
-                    }
-                    _ => s,
-                }
-            }
-            _ => return None,
+        let types = self.ctx.bodies.units.get(self.unit_id.0 as usize)?;
+        let &(flattened, true) = types.awaits.get(&e)? else {
+            return None;
         };
-        let inner = self.type_recipe(flattened);
+        let inner = self.type_recipe(self.ctx.erase(flattened));
         Some(super::rti::Recipe {
             text: format!("C{}<{}>", self.ctx.id_rti(future), inner.text),
             variables: inner.variables,
--- crates/frontend/src/parser/statements.rs
@@ -332,7 +332,7 @@ impl<'s, 'i> Parser<'s, 'i> {
         if self.at_label() {
             let mut labels = Vec::new();
             while self.at_label() {
-                labels.push(self.identifier());
+                labels.push(self.expect_identifier()?);
                 self.advance();
             }
             let body = self.parse_statement()?;
@@ -397,7 +397,7 @@ impl<'s, 'i> Parser<'s, 'i> {
             Keyword::Break => {
                 self.advance();
                 let label = if self.at_identifier() {
-                    Some(self.identifier())
+                    Some(self.expect_identifier()?)
                 } else {
                     None
                 };
@@ -407,7 +407,7 @@ impl<'s, 'i> Parser<'s, 'i> {
             Keyword::Continue => {
                 self.advance();
                 let label = if self.at_identifier() {
-                    Some(self.identifier())
+                    Some(self.expect_identifier()?)
                 } else {
                     None
                 };
@@ -481,8 +481,15 @@ impl<'s, 'i> Parser<'s, 'i> {
                 self.advance();
                 return self.parse_for_rest(start, true);
             }
-            // `await e;` (and `await` as a plain name) is always an expression.
-            return self.parse_expression_statement(start);
+            // In a plain synchronous body `await` is a name (`await(a) {}` is a local
+            // function, `await x;` with a type `await` a variable), except where what
+            // follows looks like an operand: an expression with the error at `await`.
+            if self.in_async
+                || self.in_generator
+                || self.looks_like_expression_after_await(self.pos, false)
+            {
+                return self.parse_expression_statement(start);
+            }
         }
         if self.at_ident("yield") && self.looks_like_yield_statement() {
             return self.parse_yield(start);
@@ -593,7 +600,7 @@ impl<'s, 'i> Parser<'s, 'i> {
             const_ = true;
         }
         let ty = if !var_ && self.declaration_type_at(self.pos, false) {
-            Some(self.parse_type()?)
+            Some(self.parse_type_before_name()?)
         } else {
             None
         };
@@ -636,7 +643,7 @@ impl<'s, 'i> Parser<'s, 'i> {
     /// Declaration starting with a type (`int x = 1;`, `void f() {}`,
     /// `List<int> Function() g() => ...;`).
     fn parse_typed_declaration(&mut self, start: Span) -> PResult<StmtId> {
-        let ty = self.parse_type()?;
+        let ty = self.parse_type_before_name()?;
         if self.looks_like_local_function(self.pos) {
             return self.parse_local_function(start, Some(ty));
         }
@@ -660,7 +667,6 @@ impl<'s, 'i> Parser<'s, 'i> {
         let mut variables = Vec::new();
         loop {
             let name = self.local_variable_name()?;
-            self.check_await_yield_as_name(name.span);
             let initializer = self.parse_initializer_opt()?;
             variables.push(Variable { name, initializer });
             if !self.eat_op(Op::Comma) {
@@ -763,17 +769,6 @@ impl<'s, 'i> Parser<'s, 'i> {
         Some(s)
     }
 
-    /// `checkAsyncAwaitYieldAsIdentifier` (`identifier_context_impl.dart:1387`):
-    /// outside a plain synchronous body, `await`/`yield` as a declared name is
-    /// `ASYNC_KEYWORD_USED_AS_IDENTIFIER`.
-    pub(crate) fn check_await_yield_as_name(&mut self, name: Span) {
-        if (self.in_async || self.in_generator)
-            && matches!(&self.source[name.start..name.end], "await" | "yield")
-        {
-            self.error_at(codes::parser::ASYNC_KEYWORD_USED_AS_IDENTIFIER, name, &[]);
-        }
-    }
-
     /// Optional `= e` after a variable name.
     fn parse_initializer_opt(&mut self) -> PResult<Option<crate::ast::ExprId>> {
         if self.eat_op(Op::Assign) {
@@ -976,7 +971,7 @@ impl<'s, 'i> Parser<'s, 'i> {
             let case_start = self.span();
             let mut labels = Vec::new();
             while self.at_label() {
-                labels.push(self.identifier());
+                labels.push(self.expect_identifier()?);
                 self.advance();
             }
             // `parseSwitchCase` (`parser_impl.dart:9044`): `case` after `default` is
@@ -1279,7 +1274,10 @@ impl<'s, 'i> Parser<'s, 'i> {
                 }
                 match self.kind_of(pos + 1) {
                     Kind::Ident => {
-                        if self.is_expression_continuation(pos + 1) {
+                        // `int as() => 1;`: a local function named by a built-in.
+                        if self.is_expression_continuation(pos + 1)
+                            && !self.looks_like_local_function(pos + 1)
+                        {
                             return false;
                         }
                         self.looks_like_type_then_identifier(pos)
--- crates/types/src/bounds.rs
@@ -383,11 +383,38 @@ pub fn up(t1: TypeId, t2: TypeId, env: &mut SubtypeEnv) -> TypeId {
     up_depth(t1, t2, env, 0)
 }
 
+/// The nesting of UP and DOWN: every level but that of a type variable
+/// ([`up_through_bound`]) takes a type constructor off the operands, so only a type
+/// nested deeper than this is approximated, by a type that is still a bound of it.
+const BOUND_DEPTH: u32 = 256;
+
+/// **UP** of the `pair` whose type variable `param` neither side bounds: that of the
+/// greatest closure of its bound with respect to it. Variables bounded by each other
+/// (`X extends FutureOr<Y>`, `Y extends FutureOr<X>`) may come back to the same pair,
+/// and then UP has no finite value: `Object?` stands for that occurrence.
+fn up_through_bound(
+    pair: (TypeId, TypeId),
+    param: TypeParamId,
+    env: &mut SubtypeEnv,
+    depth: u32,
+    up: impl FnOnce(TypeId, &mut SubtypeEnv, u32) -> TypeId,
+) -> TypeId {
+    if env.bounding.contains(&pair) {
+        return env.core.object_nullable;
+    }
+    env.bounding.push(pair);
+    let bound = env.table.param(param).bound;
+    let bound = greatest_closure(bound, &[param], env);
+    let r = up(bound, env, depth + 1);
+    env.bounding.pop();
+    r
+}
+
 fn up_depth(t1: TypeId, t2: TypeId, env: &mut SubtypeEnv, depth: u32) -> TypeId {
     if t1 == t2 {
         return t1;
     }
-    if depth > 32 {
+    if depth > BOUND_DEPTH {
         return env.core.object_nullable;
     }
     // Esquemas: UP(T, _) = T.
@@ -497,9 +524,9 @@ fn up_depth(t1: TypeId, t2: TypeId, env: &mut SubtypeEnv, depth: u32) -> TypeId
         if sub_up(t2, t1, env) {
             return t1;
         }
-        let b = env.table.param(param).bound;
-        let b = greatest_closure(b, &[param], env);
-        return up_depth(b, t2, env, depth + 1);
+        return up_through_bound((t1, t2), param, env, depth, |b, env, depth| {
+            up_depth(b, t2, env, depth)
+        });
     }
     if let Type::TypeParameter { param, .. } = ty2 {
         if sub_up(t1, t2, env) {
@@ -508,9 +535,9 @@ fn up_depth(t1: TypeId, t2: TypeId, env: &mut SubtypeEnv, depth: u32) -> TypeId
         if sub_up(t2, t1, env) {
             return t1;
         }
-        let b = env.table.param(param).bound;
-        let b = greatest_closure(b, &[param], env);
-        return up_depth(t1, b, env, depth + 1);
+        return up_through_bound((t1, t2), param, env, depth, |b, env, depth| {
+            up_depth(t1, b, env, depth)
+        });
     }
     // Functions.
     let function_class = env.core.function_class;
@@ -1005,7 +1032,7 @@ fn down_depth(t1: TypeId, t2: TypeId, env: &mut SubtypeEnv, depth: u32) -> TypeI
     if t1 == t2 {
         return t1;
     }
-    if depth > 32 {
+    if depth > BOUND_DEPTH {
         return env.core.never;
     }
     if env.core.is_unknown(env.table, t1) {
--- crates/types/src/inference/types.rs
@@ -202,118 +202,109 @@ impl<'a> BodyInferrer<'a> {
         }
     }
 
-    /// `flatten(T)` (specification, "Function Expressions"; the analyzer's
-    /// `TypeSystemImpl.flatten`, through the future type that `T` derives).
+    /// `flatten(T)` (specification, "Function Expressions"; the CFE's
+    /// `TypeEnvironment.flatten`): the type of `await e` with `e` of type `T`.
     pub(crate) fn flatten(&mut self, t: TypeId) -> TypeId {
-        let ty = self.table.get(t).clone();
-        match ty {
-            Type::Dynamic | Type::Void => t,
-            // `flatten(S?) = flatten(S)?`.
-            _ if ty.is_declared_nullable() => {
-                let s = self.non_null(t);
-                let f = self.flatten(s);
-                self.nullable(f)
-            }
-            // `X & S`: through the future type of `S`, else `flatten(X)`.
-            Type::Intersection { param, bound } => match self.future_type(bound) {
-                Some(f) => self.flatten(f),
-                None => {
+        self.flatten_and_future(t).0
+    }
+
+    /// [`Self::flatten`] and the future type it came through.
+    fn flatten_and_future(&mut self, t: TypeId) -> (TypeId, Option<TypeId>) {
+        // `X & S`: through the future type of `S`, else `flatten(X)`.
+        let f = match *self.table.get(t) {
+            Type::Intersection { param, bound } => {
+                self.derived_future_type(bound, 0).or_else(|| {
                     let x = self.table.intern(Type::TypeParameter {
                         param,
                         nullable: false,
                     });
-                    self.flatten(x)
-                }
-            },
+                    self.derived_future_type(x, 0)
+                })
+            }
+            _ => self.derived_future_type(t, 0),
+        };
+        let (arg, nullable) = match f.map(|f| self.table.get(f)) {
+            Some(Type::FutureOr { arg, nullable }) => (*arg, *nullable),
+            Some(Type::Interface { args, nullable, .. }) => (args[0], *nullable),
             _ => {
-                let Some(f) = self.future_type(t) else {
-                    return t;
-                };
-                match self.table.get(f).clone() {
-                    Type::FutureOr { arg, nullable } => {
-                        if nullable {
-                            self.nullable(arg)
-                        } else {
-                            arg
-                        }
-                    }
-                    Type::Interface {
-                        class,
-                        args,
-                        nullable,
-                    } if Some(class) == self.core.future_class && args.len() == 1 => {
-                        if nullable {
-                            self.nullable(args[0])
-                        } else {
-                            args[0]
-                        }
-                    }
+                let t = match *self.table.get(t) {
+                    Type::Intersection { param, .. } => self.table.intern(Type::TypeParameter {
+                        param,
+                        nullable: false,
+                    }),
                     _ => t,
-                }
+                };
+                return (t, None);
             }
-        }
+        };
+        (if nullable { self.nullable(arg) } else { arg }, f)
     }
 
-    /// The future type that `t` derives (the analyzer's
-    /// `TypeSystemImpl.futureType`): `Future<U>` among the superinterfaces of
-    /// a non-nullable type, else `FutureOr<U>`, `Future<U>?` or `FutureOr<U>?`
-    /// through the bounds.
-    fn future_type(&mut self, t: TypeId) -> Option<TypeId> {
-        if !self.table.get(t).is_declared_nullable()
-            && let Some(f) = self.instance_of_future(t, 0)
-        {
-            return Some(f);
-        }
-        self.future_type_of_bounded(t, 0)
+    /// The type of the value of `await e`, with `e` of type `t`, and whether the
+    /// value of `e` must be tested before it is awaited: the CFE's
+    /// `AwaitExpression.runtimeCheckType`, `Future<flatten(t)>`. `Object o =
+    /// Future<Object?>.value()` is not awaited, for it is no `Future<Object>`. No test
+    /// is needed when every future in `t` is one of that type, nor when no value of
+    /// `t` is a future (the CFE asks for it there too; the answer is the same).
+    pub(crate) fn await_type(&mut self, t: TypeId) -> (TypeId, bool) {
+        let (flat, future) = self.flatten_and_future(t);
+        let tested = !matches!(
+            future.map(|f| self.table.get(f)),
+            Some(Type::Interface { .. })
+        ) && !bounds::is_top(flat, &self.env())
+            && !self.never_a_future(t);
+        (flat, tested)
     }
 
-    /// `T.asInstanceOf(Future)` in the analyzer: `Future<U>` itself (with its
-    /// nullability), a superinterface `Future<U>`, or that of the bound of a
-    /// type variable.
-    fn instance_of_future(&mut self, t: TypeId, depth: u32) -> Option<TypeId> {
-        if depth > 64 {
-            return None;
-        }
-        let future = self.core.future_class?;
-        match self.table.get(t).clone() {
-            Type::Interface { class, args, .. } if class == future && args.len() == 1 => Some(t),
-            Type::Interface { .. } | Type::ExtensionType { .. } => {
-                let args = self.as_instance_of(t, Some(future))?;
-                let arg = *args.first()?;
-                Some(self.future(arg))
-            }
-            Type::TypeParameter { param, .. } if param != self.core.unknown_param => {
-                let b = self.table.param(param).bound;
-                self.instance_of_future(b, depth + 1)
+    /// No value of type `t` is a future: `null`, `Never`, records, functions and the
+    /// classes that no future implements.
+    fn never_a_future(&self, t: TypeId) -> bool {
+        match self.table.get(t) {
+            Type::Null | Type::Never | Type::Record { .. } | Type::Function { .. } => true,
+            Type::Interface { class, .. } => {
+                let c = self.core;
+                [
+                    c.int_class,
+                    c.double_class,
+                    c.num_class,
+                    c.bool_class,
+                    c.string_class,
+                    c.null_class,
+                ]
+                .contains(&Some(*class))
             }
-            Type::Intersection { bound, .. } => self.instance_of_future(bound, depth + 1),
-            _ => None,
+            _ => false,
         }
     }
 
-    /// `_futureTypeOfBounded` (analyzer `type_system.dart`): `FutureOr<U>`,
-    /// `Future<U>?` or `FutureOr<U>?`, also through the bound and then the
-    /// promoted bound of a type variable.
-    fn future_type_of_bounded(&mut self, t: TypeId, depth: u32) -> Option<TypeId> {
-        if depth > 64 {
+    /// The future type that `t` derives (`tests/language/async/derive_future_type_test`):
+    /// `Future<U>` for an interface or extension type with that superinterface,
+    /// `FutureOr<U>` itself, the one of the bound for a type variable, and `F?` for
+    /// `S?` when `S` derives `F` — also in the bounds: `X extends Y?` with `Y extends
+    /// Future<int>` derives `Future<int>?`. Chains of bounds are as long as the
+    /// program declares them; the limit only stops the cyclic ones, which are errors.
+    fn derived_future_type(&mut self, t: TypeId, depth: u32) -> Option<TypeId> {
+        if depth > 1000 {
             return None;
         }
-        match self.table.get(t).clone() {
+        let ty = self.table.get(t).clone();
+        if ty.is_declared_nullable() {
+            let s = self.non_null(t);
+            let f = self.derived_future_type(s, depth + 1)?;
+            return Some(self.nullable(f));
+        }
+        match ty {
             Type::FutureOr { .. } => Some(t),
-            Type::Interface {
-                class,
-                nullable: true,
-                ..
-            } if Some(class) == self.core.future_class => Some(t),
-            Type::TypeParameter { param, .. } if param != self.core.unknown_param => {
-                let b = self.table.param(param).bound;
-                self.future_type_of_bounded(b, depth + 1)
+            Type::Interface { .. } | Type::ExtensionType { .. } => {
+                let future = self.core.future_class;
+                let arg = *self.as_instance_of(t, future)?.first()?;
+                Some(self.future(arg))
             }
-            Type::Intersection { param, bound } => {
-                let b = self.table.param(param).bound;
-                self.future_type_of_bounded(b, depth + 1)
-                    .or_else(|| self.future_type_of_bounded(bound, depth + 1))
+            Type::TypeParameter { param, .. } if param != self.core.unknown_param => {
+                let bound = self.table.param(param).bound;
+                self.derived_future_type(bound, depth + 1)
             }
+            Type::Intersection { bound, .. } => self.derived_future_type(bound, depth + 1),
             _ => None,
         }
     }
@@ -679,12 +670,10 @@ impl<'a> BodyInferrer<'a> {
                     }
                 }
                 if name.len() == 2
-                    && crate::resolve::core_through_prefix(
-                        self.program,
-                        unit,
-                        name[0].sym,
-                        name[1].sym,
-                    )
+                    && matches!(self.interner.resolve(name[1].sym), "dynamic" | "Never")
+                    && self
+                        .program
+                        .core_type_visible(unit, Some(name[0].sym), name[1].sym)
                 {
                     if self.interner.lookup("dynamic") == Some(name[1].sym) {
                         return self.core.dynamic_;
@@ -753,28 +742,18 @@ impl<'a> BodyInferrer<'a> {
                         self.warning_units.push(self.current_unit);
                         return self.table.invalid(self.core.dynamic_);
                     }
-                    if matches!(self.interner.resolve(sym), "dynamic" | "Never")
-                        && self
-                            .program
-                            .lookup_in_unit(unit, sym)
+                    let core_type = matches!(self.interner.resolve(sym), "dynamic" | "Never")
+                        && (self.program.lookup_in_unit(unit, sym))
                             .and_then(|b| b.getter)
                             .is_none()
-                        && !args.is_empty()
-                    {
+                        && self.program.core_type_visible(unit, None, sym);
+                    if core_type && !args.is_empty() {
                         self.report_type_arguments(&text, 0, args.len(), span);
                     }
                     match self.interner.resolve(sym) {
-                        "dynamic" if self.program.lookup_in_unit(unit, sym).is_none() => {
-                            return self.core.dynamic_;
-                        }
+                        "dynamic" if core_type => return self.core.dynamic_,
                         "void" => return self.core.void_,
-                        "Never"
-                            if self
-                                .program
-                                .lookup_in_unit(unit, sym)
-                                .and_then(|b| b.getter)
-                                .is_none() =>
-                        {
+                        "Never" if core_type => {
                             return if is_nullable {
                                 self.table.decorate(
                                     self.core.null,
@@ -880,33 +859,16 @@ impl<'a> BodyInferrer<'a> {
                         )
                     }
                     _ => {
-                        let the_name = self.interner.resolve(name[name.len() - 1].sym);
-                        match the_name {
-                            "dynamic" if name.len() == 1 => return self.core.dynamic_,
-                            "Never" if name.len() == 1 => {
-                                return if is_nullable {
-                                    self.table.decorate(
-                                        self.core.null,
-                                        crate::table::DisplayDecoration::NeverNullable,
-                                    )
-                                } else {
-                                    self.core.never
-                                };
-                            }
-                            "Null" if name.len() == 1 => return self.core.null,
-                            _ => {
-                                // A name that does not resolve to a type (`NamedTypeResolver`); a
-                                // synthetic recovery name (without width) and an ambiguous reference
-                                // (reported separately) are left out.
-                                let ambiguous = binding.is_some_and(|b| b.ambiguous);
-                                if range.start != range.end && !ambiguous {
-                                    let found = binding.is_some_and(|b| b.getter.is_some());
-                                    self.report_type_name(context, found, &text, range);
-                                }
-                                // The recovery type: `InvalidType`.
-                                self.table.invalid(self.core.dynamic_)
-                            }
+                        // A name that does not resolve to a type (`NamedTypeResolver`); a
+                        // synthetic recovery name (without width) and an ambiguous reference
+                        // (reported separately) are left out.
+                        let ambiguous = binding.is_some_and(|b| b.ambiguous);
+                        if range.start != range.end && !ambiguous {
+                            let found = binding.is_some_and(|b| b.getter.is_some());
+                            self.report_type_name(context, found, &text, range);
                         }
+                        // The recovery type: `InvalidType`.
+                        self.table.invalid(self.core.dynamic_)
                     }
                 }
             }
--- crates/types/src/subtyping.rs
@@ -16,8 +16,16 @@ pub struct SubtypeEnv<'a> {
     pub hierarchy: &'a ClassHierarchy,
     pub core: &'a CoreTypes,
     visiting: HashSet<(TypeId, TypeId)>,
+    /// The type variable steps of the upper bound in progress (`bounds::up`).
+    pub(crate) bounding: Vec<(TypeId, TypeId)>,
 }
 
+/// The nesting at which a query is given up: each level takes off one type constructor,
+/// one bound or one superinterface, so a type of a real program is far below it, and a
+/// query that gets there is one that grows (`class C<X> implements D<C<C<X>>>`, with a
+/// contravariant `D`), for which the rules have no answer either.
+const SUBTYPE_DEPTH: usize = 1000;
+
 impl<'a> SubtypeEnv<'a> {
     pub fn new(
         table: &'a mut TypeTable,
@@ -29,6 +37,7 @@ impl<'a> SubtypeEnv<'a> {
             hierarchy,
             core,
             visiting: HashSet::new(),
+            bounding: Vec::new(),
         }
     }
 }
@@ -55,9 +64,11 @@ pub fn is_subtype(t0: TypeId, t1: TypeId, env: &mut SubtypeEnv) -> bool {
         return true;
     }
 
-    if !env.visiting.insert((t0, t1)) {
-        // Avoids infinite recursion in cyclic F-bounds
-        return true;
+    // `T0 <: T1` holds when the rules derive it: a derivation that needs itself is
+    // none. With `X extends FutureOr<X>`, `X <: Object` asks for `FutureOr<X> <:
+    // Object` and that for `X <: Object`; the answer is no, since `X` may be `int?`.
+    if env.visiting.len() >= SUBTYPE_DEPTH || !env.visiting.insert((t0, t1)) {
+        return false;
     }
 
     let result = is_subtype_inner(t0, t1, env);
~~~~

## Código: fe11

Não copiados: `analysis/src/a_context.rs`, `analysis/src/c2_syntactic.rs`, `analysis/src/lints/rules15.rs`, `elements/src/outline.rs`, `emit_js/src/ctx.rs`, `emit_js/src/expr.rs`, `emit_js/src/extension_type.rs`, `emit_js/src/module.rs`, `emit_js/src/type_check.rs`, `emit_native/src/finalizables.rs`, `emit_native/src/lower/expressions.rs`, `emit_native/src/lower/members.rs`, `emit_native/src/lower/mod.rs`, `emit_native/src/lower/sdk_source.rs`, `emit_native/src/lower/typed_entry.rs`, `frontend/src/comments.rs`, `frontend/src/parser/declarations.rs`, `frontend/src/parser/expressions.rs`, `frontend/src/parser/statements.rs`, `frontend/src/parser/types.rs`, `js_ir/src/lower.rs`, `js_ir/src/lower/members.rs`, `lsp/src/assist_switch_expression.rs`, `types/src/bound_checks.rs`, `types/src/const_eval/cycles.rs`, `types/src/const_eval/evaluation.rs`, `types/src/const_eval/exhaustiveness.rs`, `types/src/const_eval/verifier.rs`, `types/src/dump.rs`, `types/src/extension_types.rs`, `types/src/inference/calls.rs`, `types/src/inference/collections.rs`, `types/src/inference/expr.rs`, `types/src/inference/flow.rs`, `types/src/inference/functions.rs`, `types/src/inference/mod.rs`, `types/src/inference/patterns/matching.rs`, `types/src/inference/statements.rs`, `types/src/inference/types.rs`, `types/src/redirection.rs`, `types/src/resolve.rs`, `types/src/typed_lints5.rs`, `types/src/variance.rs`, `world/src/lib.rs`.

~~~~diff
--- crates/emit_js/src/deferred.rs
@@ -7,7 +7,7 @@ use crate::body::FnEmitter;
 use crate::expr::IdentTarget;
 use crate::js::{self, Js};
 use crate::ty::Ty;
-use dartforge_frontend::ast::{ExprId, ExprKind, TypeKind};
+use dartforge_frontend::ast::{self, ExprId, ExprKind, TypeKind};
 use dartforge_intern::SymbolId;
 
 /// The function of the runtime that checks a deferred prefix.
@@ -84,11 +84,24 @@ impl FnEmitter<'_, '_> {
         if let Some(inner) = inner {
             self.deferred_checked.insert(inner);
         }
-        Some(format!(
+        Some(self.prefix_check(p))
+    }
+
+    /// `dart.checkDeferredIsLoaded(library, prefix)`.
+    fn prefix_check(&self, p: SymbolId) -> String {
+        format!(
             "{DEFERRED_CHECK}({}, {})",
             js::string_literal(&self.ctx.program.library(self.lib).uri),
             js::string_literal(self.name(p))
-        ))
+        )
+    }
+
+    /// The statement that starts the body of a redirecting factory whose target
+    /// is in a deferred library (`factory C() = p.D;`); empty for the others.
+    pub(crate) fn redirect_check(&self, redirect: &ast::RedirectTarget) -> String {
+        dartforge_types::redirection::deferred_prefix(self.ctx.program, self.unit, redirect)
+            .map(|p| format!("{}; ", self.prefix_check(p)))
+            .unwrap_or_default()
     }
 
     /// `p.loadLibrary()`: the runtime's `loadLibrary`, which marks the prefix
--- crates/emit_native/src/lower/deferred.rs
@@ -47,7 +47,11 @@ impl FnBuilder<'_, '_> {
     /// `p.x = v`, `p.x++`, `p.C.x`, `new p.C()`), with the inner expression that
     /// is lowered on its own and so must not check again; `p.loadLibrary()` is
     /// not an access.
-    pub(super) fn deferred_access(&self, ast: &ast::Ast, e: ExprId) -> Option<(SymbolId, Option<ExprId>)> {
+    pub(super) fn deferred_access(
+        &self,
+        ast: &ast::Ast,
+        e: ExprId,
+    ) -> Option<(SymbolId, Option<ExprId>)> {
         match &ast.expr(e).kind {
             ExprKind::Property { target, name, .. } => {
                 if let Some(p) = self.deferred_prefix_of(ast, *target) {
@@ -117,6 +121,12 @@ impl FnBuilder<'_, '_> {
         if let Some(inner) = inner {
             self.deferred_checked.insert(inner);
         }
+        self.check_deferred_prefix(p, ast.expr(e).span);
+    }
+
+    /// Throws `_DeferredNotLoadedError` when the deferred prefix `p` of the
+    /// current library has not loaded yet.
+    pub(super) fn check_deferred_prefix(&mut self, p: SymbolId, span: Span) {
         let flag = self.deferred_flag(p);
         let loaded = self.emit(
             Instruction::LoadGlobal {
@@ -141,7 +151,6 @@ impl FnBuilder<'_, '_> {
             Instruction::Const(Constant::String(self.ctx.symbol_name(p).to_string())),
             Type::Ref,
         );
-        let span = ast.expr(e).span;
         self.call_support("_dartforgeDeferredNotLoaded", vec![name], span);
         if !self.is_terminated() {
             self.terminate(Terminator::Branch(b_ok));
--- crates/types/src/bounds.rs
@@ -7,7 +7,7 @@
 //! The rules are evaluated top to bottom, in the order of the document; the
 //! first one that matches decides.
 
-use crate::ops::{non_nullable, nullable};
+use crate::ops::{contains_type, non_nullable, nullable, same_type};
 use crate::subtyping::{SubtypeEnv, is_subtype};
 use crate::table::{Type, TypeId, TypeParamId, Variance};
 use std::collections::HashMap;
@@ -411,7 +411,7 @@ fn up_through_bound(
 }
 
 fn up_depth(t1: TypeId, t2: TypeId, env: &mut SubtypeEnv, depth: u32) -> TypeId {
-    if t1 == t2 {
+    if same_type(t1, t2, env.table) {
         return t1;
     }
     if depth > BOUND_DEPTH {
@@ -445,11 +445,13 @@ fn up_depth(t1: TypeId, t2: TypeId, env: &mut SubtypeEnv, depth: u32) -> TypeId
         return t1;
     }
     // X1 & B1: handled before nullability (changelog of 2023.10.27).
-    if let Type::Intersection { param, bound } = env.table.get(t1).clone() {
-        let x1 = env.table.intern(Type::TypeParameter {
-            param,
-            nullable: false,
-        });
+    if let Type::Intersection {
+        param,
+        bound,
+        nullable,
+    } = env.table.get(t1).clone()
+    {
+        let x1 = env.table.intern(Type::TypeParameter { param, nullable });
         if sub_up(x1, t2, env) {
             return t2;
         }
@@ -459,11 +461,13 @@ fn up_depth(t1: TypeId, t2: TypeId, env: &mut SubtypeEnv, depth: u32) -> TypeId
         let b = greatest_closure(bound, &[param], env);
         return up_depth(b, t2, env, depth + 1);
     }
-    if let Type::Intersection { param, bound } = env.table.get(t2).clone() {
-        let x2 = env.table.intern(Type::TypeParameter {
-            param,
-            nullable: false,
-        });
+    if let Type::Intersection {
+        param,
+        bound,
+        nullable,
+    } = env.table.get(t2).clone()
+    {
+        let x2 = env.table.intern(Type::TypeParameter { param, nullable });
         if sub_up(t1, x2, env) {
             return x2;
         }
@@ -791,7 +795,7 @@ fn interface_lub(t1: TypeId, t2: TypeId, env: &mut SubtypeEnv) -> TypeId {
                         env.table.get(si),
                         Type::Interface { .. } | Type::ExtensionType { .. }
                     )
-                    && !out.contains(&si)
+                    && !contains_type(&out, si, env.table)
                 {
                     out.push(si);
                 }
@@ -814,7 +818,10 @@ fn interface_lub(t1: TypeId, t2: TypeId, env: &mut SubtypeEnv) -> TypeId {
     };
     let s1 = supers(t1, env);
     let s2 = supers(t2, env);
-    let common: Vec<TypeId> = s1.into_iter().filter(|x| s2.contains(x)).collect();
+    let common: Vec<TypeId> = s1
+        .into_iter()
+        .filter(|&x| contains_type(&s2, x, env.table))
+        .collect();
     let mut by_depth: HashMap<u32, Vec<TypeId>> = HashMap::new();
     for c in common {
         // Depth: `Object?` 0, `Object` 1, the others their hierarchy depth + 1
@@ -854,7 +861,8 @@ type FnParts<'x> = (
     &'x [(dartforge_intern::SymbolId, TypeId, bool)],
 );
 
-/// Renames the type parameters of `b` to those of `a` (same bounds).
+/// Renames the type parameters of `b` to those of `a`, whose bounds have to be
+/// subtypes of each other (`dynamic`, `Object?` and no bound are).
 fn align_generics(
     a: &[TypeParamId],
     b: &[TypeParamId],
@@ -875,7 +883,7 @@ fn align_generics(
         let ba = env.table.param(pa).bound;
         let bb = env.table.param(pb).bound;
         let bb = crate::ops::substitute(bb, &map, env.table);
-        if ba != bb {
+        if !(ba == bb || (is_subtype(ba, bb, env) && is_subtype(bb, ba, env))) {
             return None;
         }
     }
@@ -1029,7 +1037,7 @@ pub fn down(t1: TypeId, t2: TypeId, env: &mut SubtypeEnv) -> TypeId {
 }
 
 fn down_depth(t1: TypeId, t2: TypeId, env: &mut SubtypeEnv, depth: u32) -> TypeId {
-    if t1 == t2 {
+    if same_type(t1, t2, env.table) {
         return t1;
     }
     if depth > BOUND_DEPTH {
--- crates/types/src/constraints.rs
@@ -152,32 +152,36 @@ impl GenericInferrer {
         }
         let tp = env.table.get(p).clone();
         let tq = env.table.get(q).clone();
-        // Q is FutureOr<Q0>.
-        if let Type::FutureOr {
-            arg: q0,
-            nullable: false,
-        } = tq
+        if matches!(tp, Type::Function { .. }) && crate::ops::same_type(p, q, env.table) {
+            return true;
+        }
+        // Q is FutureOr<Q0>. The CFE does not look at the `?` of a `FutureOr`
+        // here (`enableDiscrepantObliviousnessOfNullabilitySuffixOfFutureOr`,
+        // `type_analyzer_operations.dart:875-889`): `f<T>(FutureOr<T>? x)` called
+        // with an `int?` is `f<int?>`, and `f<int>` for the analyzer.
+        let oblivious = env.table.for_compile;
+        if let Type::FutureOr { arg: q0, nullable } = tq
+            && (oblivious || !nullable)
         {
-            if let Type::FutureOr {
-                arg: p0,
-                nullable: false,
-            } = tp
+            if let Type::FutureOr { arg: p0, nullable } = tp
+                && (oblivious || !nullable)
                 && self.sub(p0, q0, left, env)
             {
                 return true;
             }
-            if let Some(fq0) = future_of(q0, env) {
+            let matched = if let Some(fq0) = future_of(q0, env) {
                 let mark = self.constraints.len();
                 if self.try_match(p, fq0, left, env) && self.constraints.len() > mark {
                     return true;
                 }
                 self.constraints.truncate(mark);
-                if self.sub(p, q0, left, env) {
-                    return true;
-                }
-                return self.sub(p, fq0, left, env);
+                self.sub(p, q0, left, env) || self.sub(p, fq0, left, env)
+            } else {
+                self.sub(p, q0, left, env)
+            };
+            if matched || !nullable {
+                return matched;
             }
-            return self.sub(p, q0, left, env);
         }
         // Q is Q0?.
         if tq.is_declared_nullable() {
@@ -363,10 +367,24 @@ impl GenericInferrer {
             if tp0.len() != tp1.len() {
                 return false;
             }
-            // Generics: renames the parameters of Q to those of P.
-            let map: HashMap<TypeParamId, TypeId> = tp1
+            // Generics: the bounds match in both directions (`f<T>(void
+            // Function<X extends T>() g)` called with a `void Function<X extends
+            // num>()` is `f<num>`), and then the parameters of the side with
+            // those of `L` are renamed to the ones of the other side, whose
+            // bounds mention none of `L`.
+            let start = self.constraints.len();
+            for (a, b) in tp0.iter().zip(tp1.iter()) {
+                let b0 = env.table.param(*a).bound;
+                let b1 = env.table.param(*b).bound;
+                if !self.try_match(b0, b1, left, env) || !self.try_match(b1, b0, !left, env) {
+                    self.constraints.truncate(start);
+                    return false;
+                }
+            }
+            let (from, to) = if left { (tp0, tp1) } else { (tp1, tp0) };
+            let map: HashMap<TypeParamId, TypeId> = from
                 .iter()
-                .zip(tp0.iter())
+                .zip(to.iter())
                 .map(|(b, a)| {
                     (
                         *b,
@@ -377,14 +395,24 @@ impl GenericInferrer {
                     )
                 })
                 .collect();
+            // Neither side mentions the parameters of the other: renaming both is
+            // renaming the one.
             let s = |t: TypeId, env: &mut SubtypeEnv| substitute(t, &map, env.table);
-            let r1 = s(*r1, env);
-            let p1: Vec<TypeId> = p1.iter().map(|t| s(*t, env)).collect();
-            let o1: Vec<TypeId> = o1.iter().map(|t| s(*t, env)).collect();
-            let n1: Vec<_> = n1.iter().map(|(n, t, r)| (*n, s(*t, env), *r)).collect();
+            let all = |ts: &[TypeId], env: &mut SubtypeEnv| {
+                ts.iter().map(|t| s(*t, env)).collect::<Vec<TypeId>>()
+            };
+            let (r0, r1) = (s(*r0, env), s(*r1, env));
+            let (p0, p1) = (all(p0, env), all(p1, env));
+            let (o0, o1) = (all(o0, env), all(o1, env));
+            let mut by_name = |ns: &[(dartforge_intern::SymbolId, TypeId, bool)]| {
+                ns.iter()
+                    .map(|(n, t, r)| (*n, s(*t, env), *r))
+                    .collect::<Vec<_>>()
+            };
+            let (n0, n1) = (by_name(n0), by_name(n1));
             let mark = self.constraints.len();
             let ok = (|| {
-                if !self.try_match(*r0, r1, left, env) {
+                if !self.try_match(r0, r1, left, env) {
                     return false;
                 }
                 if n0.is_empty() && n1.is_empty() {
@@ -428,7 +456,18 @@ impl GenericInferrer {
                 true
             })();
             if !ok {
-                self.constraints.truncate(mark);
+                self.constraints.truncate(start);
+            } else if env.table.for_compile && !to.is_empty() {
+                // The closure of the constraints with respect to the bound
+                // variables, which mean nothing outside the type (the analyzer
+                // 6.11 leaves them in: "TODO(scheglov): do closure").
+                for i in mark..self.constraints.len() {
+                    let Constraint { lower, upper, .. } = self.constraints[i];
+                    let lower = crate::bounds::greatest_closure(lower, to, env);
+                    let upper = crate::bounds::least_closure(upper, to, env);
+                    self.constraints[i].lower = lower;
+                    self.constraints[i].upper = upper;
+                }
             }
             return ok;
         }
--- crates/types/src/ops.rs
@@ -28,7 +28,11 @@ pub fn nullable(ty: TypeId, table: &mut TypeTable) -> TypeId {
     let t = table.get(ty).clone();
     match t {
         Type::Dynamic | Type::Void | Type::Null => ty,
-        Type::Intersection { param, .. } => table.intern(Type::TypeParameter {
+        Type::Intersection {
+            param,
+            nullable: false,
+            ..
+        } => table.intern(Type::TypeParameter {
             param,
             nullable: true,
         }),
@@ -171,6 +175,15 @@ pub fn non_nullable(ty: TypeId, table: &mut TypeTable) -> TypeId {
             args,
             nullable: false,
         }),
+        // `NonNull(X & B)` is `NonNull(X) & NonNull(B)`, also when only `B` has the `?`.
+        Type::Intersection { param, bound, .. } => {
+            let bound = non_nullable(bound, table);
+            table.intern(Type::Intersection {
+                param,
+                bound,
+                nullable: false,
+            })
+        }
         _ => ty,
     }
 }
@@ -183,12 +196,12 @@ pub(crate) fn mentions_free(
     allowed: &std::collections::HashSet<TypeParamId>,
     prof: u32,
 ) -> bool {
-    if prof > 32 {
+    if prof > crate::table::MAX_NESTING {
         return false;
     }
     match table.get(t) {
         Type::TypeParameter { param, .. } => !allowed.contains(param),
-        Type::Intersection { param, bound } => {
+        Type::Intersection { param, bound, .. } => {
             !allowed.contains(param) || mentions_free(table, *bound, allowed, prof + 1)
         }
         Type::Interface { args, .. } | Type::ExtensionType { args, .. } => args
@@ -235,7 +248,7 @@ pub(crate) fn mentions_free(
 pub fn mentions_parameters(t: TypeId, params: &[TypeParamId], table: &TypeTable) -> bool {
     match table.get(t) {
         Type::TypeParameter { param, .. } => params.contains(param),
-        Type::Intersection { param, bound } => {
+        Type::Intersection { param, bound, .. } => {
             params.contains(param) || mentions_parameters(*bound, params, table)
         }
         Type::Interface { args, .. } | Type::ExtensionType { args, .. } => {
@@ -561,12 +574,23 @@ fn replace_rec(
     }
     let t = table.canonical(t);
     match table.get(t).clone() {
-        // `visitTypeParameterType` returns the replacement itself.
-        Type::TypeParameter { param, .. } => match subs.get(&param) {
-            Some(&(_, lower)) if position == Position::Contravariant => lower,
-            Some(&(u, _)) => u,
-            None => t,
-        },
+        // `visitTypeParameterType` of the analyzer returns the replacement
+        // itself; the CFE keeps the `?` of `X?`.
+        Type::TypeParameter {
+            param,
+            nullable: is_null,
+        } => {
+            let by = match subs.get(&param) {
+                Some(&(_, lower)) if position == Position::Contravariant => lower,
+                Some(&(u, _)) => u,
+                None => return t,
+            };
+            if is_null && table.for_compile {
+                nullable(by, table)
+            } else {
+                by
+            }
+        }
         Type::Interface {
             class,
             args,
@@ -706,15 +730,27 @@ pub fn substitute(
     let t = table.get(ty).clone();
     match t {
         Type::Dynamic | Type::Void | Type::Never | Type::Null => ty,
-        Type::Intersection { param, bound } => {
+        Type::Intersection {
+            param,
+            bound,
+            nullable: is_null,
+        } => {
             if let Some(&replacement) = mapping.get(&param) {
-                replacement
+                if is_null {
+                    nullable(replacement, table)
+                } else {
+                    replacement
+                }
             } else {
                 let b = substitute(bound, mapping, table);
                 if b == bound {
                     ty
                 } else {
-                    table.intern(Type::Intersection { param, bound: b })
+                    table.intern(Type::Intersection {
+                        param,
+                        bound: b,
+                        nullable: is_null,
+                    })
                 }
             }
         }
@@ -823,43 +859,11 @@ pub fn substitute(
                     .map(|&b| substitute(b, &active_mapping, table))
                     .collect();
                 if new_bounds != limits {
-                    let key = (type_params.clone(), new_bounds.into_boxed_slice());
-                    let fresh = match table.fresh_formals.get(&key) {
-                        Some(f) => f.clone(),
-                        None => {
-                            let fresh: Box<[TypeParamId]> = type_params
-                                .iter()
-                                .map(|&p| {
-                                    let d = table.param(p).clone();
-                                    let n = table
-                                        .alloc_type_param(d.name, d.owner, d.bound, d.variance);
-                                    table.param_mut(n).explicit = d.explicit;
-                                    n
-                                })
-                                .collect();
-                            let mut renaming = active_mapping.clone().into_owned();
-                            for (&o, &n) in type_params.iter().zip(fresh.iter()) {
-                                let tn = table.intern(Type::TypeParameter {
-                                    param: n,
-                                    nullable: false,
-                                });
-                                renaming.insert(o, tn);
-                            }
-                            for (&b, &n) in limits.iter().zip(fresh.iter()) {
-                                let nb = substitute(b, &renaming, table);
-                                table.param_mut(n).bound = nb;
-                            }
-                            table.fresh_formals.insert(key, fresh.clone());
-                            fresh
-                        }
-                    };
-                    for (&o, &n) in type_params.iter().zip(fresh.iter()) {
-                        let tn = table.intern(Type::TypeParameter {
-                            param: n,
-                            nullable: false,
-                        });
-                        active_mapping.to_mut().insert(o, tn);
-                    }
+                    let change =
+                        |t: TypeId, table: &mut TypeTable| substitute(t, &active_mapping, table);
+                    let (fresh, renaming) =
+                        formals_with_bounds(&type_params, new_bounds, &change, table);
+                    active_mapping.to_mut().extend(renaming);
                     type_params = fresh;
                     formals_changed = true;
                 }
@@ -947,6 +951,53 @@ pub fn substitute(
     }
 }
 
+/// Fresh formals of a generic function type, with `bounds` (written in terms of
+/// `formals`) for bounds, and the renaming of the old ones to them. `change` is
+/// what made `bounds` of the old ones; the recorded default types take it too. The
+/// same question always gives the same formals.
+fn formals_with_bounds(
+    formals: &[TypeParamId],
+    bounds: Vec<TypeId>,
+    change: &dyn Fn(TypeId, &mut TypeTable) -> TypeId,
+    table: &mut TypeTable,
+) -> (Box<[TypeParamId]>, HashMap<TypeParamId, TypeId>) {
+    let key: (Box<[TypeParamId]>, Box<[TypeId]>) = (formals.into(), bounds.into_boxed_slice());
+    let known = table.fresh_formals.get(&key).cloned();
+    let is_known = known.is_some();
+    let fresh: Box<[TypeParamId]> = known.unwrap_or_else(|| {
+        formals
+            .iter()
+            .map(|&p| {
+                let d = table.param(p).clone();
+                let default_type = d.default_type.map(|t| change(t, table));
+                let n = table.alloc_type_param(d.name, d.owner, d.bound, d.variance);
+                let fresh = table.param_mut(n);
+                fresh.explicit = d.explicit;
+                fresh.default_type = default_type;
+                n
+            })
+            .collect()
+    });
+    let renaming: HashMap<TypeParamId, TypeId> = formals
+        .iter()
+        .zip(fresh.iter())
+        .map(|(&o, &n)| {
+            let renamed = Type::TypeParameter {
+                param: n,
+                nullable: false,
+            };
+            (o, table.intern(renamed))
+        })
+        .collect();
+    if !is_known {
+        for (&b, &n) in key.1.iter().zip(fresh.iter()) {
+            table.param_mut(n).bound = substitute(b, &renaming, table);
+        }
+        table.fresh_formals.insert(key, fresh.clone());
+    }
+    (fresh, renaming)
+}
+
 /// Normalizes semantic types according to the rules of the Dart
 /// specification.
 ///
@@ -968,143 +1019,7 @@ pub fn normalize(ty: TypeId, table: &mut TypeTable, core: &CoreTypes) -> TypeId
 /// generic function type.
 pub fn runtime_types_equal(a: TypeId, b: TypeId, table: &mut TypeTable, core: &CoreTypes) -> bool {
     let (a, b) = (normalize(a, table, core), normalize(b, table, core));
-    same_structure(a, b, table, &mut Vec::new())
-}
-
-/// Whether `a` and `b` are written the same (the analyzer's `==` of types),
-/// whatever the names of the type parameters of a generic function type.
-pub fn written_types_equal(a: TypeId, b: TypeId, table: &TypeTable) -> bool {
-    same_structure(a, b, table, &mut Vec::new())
-}
-
-/// Whether two types are written the same; `formals` pairs the type
-/// parameters of the generic function types around them.
-fn same_structure(
-    a: TypeId,
-    b: TypeId,
-    table: &TypeTable,
-    formals: &mut Vec<(TypeParamId, TypeParamId)>,
-) -> bool {
-    let (a, b) = (table.canonical(a), table.canonical(b));
-    if a == b && formals.is_empty() {
-        return true;
-    }
-    let all = |x: &[TypeId], y: &[TypeId], formals: &mut Vec<(TypeParamId, TypeParamId)>| {
-        x.len() == y.len() && (x.iter().zip(y)).all(|(&x, &y)| same_structure(x, y, table, formals))
-    };
-    match (table.get(a), table.get(b)) {
-        (Type::Dynamic, Type::Dynamic)
-        | (Type::Void, Type::Void)
-        | (Type::Never, Type::Never)
-        | (Type::Null, Type::Null) => true,
-        (
-            Type::Interface {
-                class: c,
-                args: x,
-                nullable: m,
-            },
-            Type::Interface {
-                class: d,
-                args: y,
-                nullable: n,
-            },
-        )
-        | (
-            Type::ExtensionType {
-                decl: c,
-                args: x,
-                nullable: m,
-            },
-            Type::ExtensionType {
-                decl: d,
-                args: y,
-                nullable: n,
-            },
-        ) => c == d && m == n && all(x, y, formals),
-        (
-            Type::FutureOr {
-                arg: x,
-                nullable: m,
-            },
-            Type::FutureOr {
-                arg: y,
-                nullable: n,
-            },
-        ) => m == n && same_structure(*x, *y, table, formals),
-        (
-            Type::TypeParameter {
-                param: p,
-                nullable: m,
-            },
-            Type::TypeParameter {
-                param: q,
-                nullable: n,
-            },
-        ) => m == n && same_parameter(*p, *q, formals),
-        (Type::Intersection { param: p, bound: x }, Type::Intersection { param: q, bound: y }) => {
-            same_parameter(*p, *q, formals) && same_structure(*x, *y, table, formals)
-        }
-        (
-            Type::Record {
-                positional: x,
-                named: s,
-                nullable: m,
-            },
-            Type::Record {
-                positional: y,
-                named: t,
-                nullable: n,
-            },
-        ) => {
-            m == n
-                && all(x, y, formals)
-                && s.len() == t.len()
-                && (s.iter().zip(t))
-                    .all(|(x, y)| x.0 == y.0 && same_structure(x.1, y.1, table, formals))
-        }
-        (
-            Type::Function {
-                type_params: p,
-                ret: r,
-                positional: x,
-                optional: o,
-                named: s,
-                nullable: m,
-            },
-            Type::Function {
-                type_params: q,
-                ret: u,
-                positional: y,
-                optional: v,
-                named: t,
-                nullable: n,
-            },
-        ) => {
-            if m != n || p.len() != q.len() || s.len() != t.len() {
-                return false;
-            }
-            let outer = formals.len();
-            formals.extend(p.iter().copied().zip(q.iter().copied()));
-            let same = (p.iter().zip(q)).all(|(&p, &q)| {
-                same_structure(table.param(p).bound, table.param(q).bound, table, formals)
-            }) && same_structure(*r, *u, table, formals)
-                && all(x, y, formals)
-                && all(o, v, formals)
-                && (s.iter().zip(t)).all(|(x, y)| {
-                    x.0 == y.0 && x.2 == y.2 && same_structure(x.1, y.1, table, formals)
-                });
-            formals.truncate(outer);
-            same
-        }
-        _ => false,
-    }
-}
-
-/// Whether `p`, of the left type, and `q`, of the right one, are the same
-/// parameter: the innermost pair that has either of them decides.
-fn same_parameter(p: TypeParamId, q: TypeParamId, formals: &[(TypeParamId, TypeParamId)]) -> bool {
-    let pair = formals.iter().rev().find(|(x, y)| *x == p || *y == q);
-    pair.map_or(p == q, |&(x, y)| x == p && y == q)
+    same_type(a, b, table)
 }
 
 /// `NormalizeHelper` (`analyzer/lib/src/dart/element/normalize.dart` from
@@ -1119,7 +1034,8 @@ fn normalize_(
         return ty;
     }
     let t = table.get(ty).clone();
-    if t.is_declared_nullable() && !matches!(t, Type::Null) {
+    // The `?` of `X? & B` is of `X`: its own case keeps it.
+    if t.is_declared_nullable() && !matches!(t, Type::Null | Type::Intersection { .. }) {
         return normalize_nullable(ty, table, core, in_progress);
     }
     match t {
@@ -1179,20 +1095,21 @@ fn normalize_(
                 ty
             }
         }
-        Type::Intersection { param, bound } => {
+        Type::Intersection {
+            param,
+            bound,
+            nullable,
+        } => {
             // `NORM(X & T)`.
             let s = normalize_(bound, table, core, in_progress);
             if matches!(table.get(s), Type::Never) {
                 return core.never;
             }
-            let x = table.intern(Type::TypeParameter {
-                param,
-                nullable: false,
-            });
+            let x = table.intern(Type::TypeParameter { param, nullable });
             if is_top_norm(table, core, s) {
                 return x;
             }
-            if matches!(table.get(s), Type::TypeParameter { param: q, nullable: false } if *q == param)
+            if matches!(table.get(s), Type::TypeParameter { param: q, nullable: n } if *q == param && *n == nullable)
             {
                 return x;
             }
@@ -1208,7 +1125,11 @@ fn normalize_(
             if s == bound {
                 return ty;
             }
-            table.intern(Type::Intersection { param, bound: s })
+            table.intern(Type::Intersection {
+                param,
+                bound: s,
+                nullable,
+            })
         }
         Type::Interface { class, args, .. } => {
             let new_: Vec<TypeId> = args
@@ -1544,7 +1465,7 @@ fn top_merge_rec(
     s: TypeId,
     prof: u32,
 ) -> Option<TypeId> {
-    if prof > 32 {
+    if prof > crate::table::MAX_NESTING {
         return None;
     }
     let (tt, st) = (table.get(t).clone(), table.get(s).clone());
@@ -1844,6 +1765,33 @@ pub fn erase_extension_type(
             named,
             nullable: is_null,
         } => {
+            let limits: Vec<TypeId> = type_params.iter().map(|&p| table.param(p).bound).collect();
+            let erased_bounds: Vec<TypeId> = limits
+                .iter()
+                .map(|&b| erase_extension_type(b, table, rep_fn))
+                .collect();
+            if erased_bounds != limits {
+                let change =
+                    |t: TypeId, table: &mut TypeTable| erase_extension_type(t, table, rep_fn);
+                let (fresh, renaming) =
+                    formals_with_bounds(&type_params, erased_bounds, &change, table);
+                let of = |t: TypeId, table: &mut TypeTable| {
+                    let e = erase_extension_type(t, table, rep_fn);
+                    substitute(e, &renaming, table)
+                };
+                let new_type = Type::Function {
+                    type_params: fresh,
+                    ret: of(ret, table),
+                    positional: positional.iter().map(|&p| of(p, table)).collect(),
+                    optional: optional.iter().map(|&p| of(p, table)).collect(),
+                    named: named
+                        .iter()
+                        .map(|&(sym, t, req)| (sym, of(t, table), req))
+                        .collect(),
+                    nullable: is_null,
+                };
+                return table.intern(new_type);
+            }
             let new_ret = erase_extension_type(ret, table, rep_fn);
             let mut pos_changed = false;
             let mut new_pos = Vec::with_capacity(positional.len());
@@ -1989,17 +1937,185 @@ pub fn without_display(ty: TypeId, table: &mut TypeTable) -> TypeId {
             named: named.iter().map(|&(n, a, r)| (n, f(a, table), r)).collect(),
             nullable,
         },
-        Type::Intersection { param, bound } => Type::Intersection {
+        Type::Intersection {
+            param,
+            bound,
+            nullable,
+        } => Type::Intersection {
             param,
             bound: f(bound, table),
+            nullable,
         },
         _ => return c,
     };
     table.intern(the_new_)
 }
 
+/// Whether `a` and `b` are the same type: equal, or generic function types that
+/// only differ in the names of their type parameters, at any depth (`==` of the
+/// CFE's `FunctionType` and of the analyzer's `FunctionTypeImpl`, which compare the
+/// bounds too). The table gives such types two ids, since each parameter has its
+/// own.
+pub fn same_type(a: TypeId, b: TypeId, table: &TypeTable) -> bool {
+    a == b
+        // Only a type with parameters inside has another id of its own.
+        || (table.has_parameters(a)
+            && table.has_parameters(b)
+            && same_structure(a, b, &mut Vec::new(), table))
+}
+
+/// [`same_type`] of any type of `list` and `t`.
+pub fn contains_type(list: &[TypeId], t: TypeId, table: &TypeTable) -> bool {
+    list.contains(&t) || (table.has_parameters(t) && list.iter().any(|&x| same_type(x, t, table)))
+}
+
+/// `renamed`: the formals of the generic function types around, of `a` and of `b`.
+fn same_structure(
+    a: TypeId,
+    b: TypeId,
+    renamed: &mut Vec<(TypeParamId, TypeParamId)>,
+    table: &TypeTable,
+) -> bool {
+    if table.is_invalid(a) || table.is_invalid(b) {
+        return a == b;
+    }
+    let (a, b) = (table.canonical(a), table.canonical(b));
+    if a == b && renamed.is_empty() {
+        return true;
+    }
+    let same_parameter = |p: TypeParamId,
+                          q: TypeParamId,
+                          renamed: &[(TypeParamId, TypeParamId)]| {
+        match renamed.iter().rev().find(|(x, y)| *x == p || *y == q) {
+            Some(&(x, y)) => x == p && y == q,
+            None => p == q,
+        }
+    };
+    let all = |xs: &[TypeId], ys: &[TypeId], renamed: &mut Vec<(TypeParamId, TypeParamId)>| {
+        xs.len() == ys.len()
+            && xs
+                .iter()
+                .zip(ys)
+                .all(|(&x, &y)| same_structure(x, y, renamed, table))
+    };
+    match (table.get(a), table.get(b)) {
+        (
+            Type::Interface {
+                class: c,
+                args: x,
+                nullable: n,
+            },
+            Type::Interface {
+                class: d,
+                args: y,
+                nullable: m,
+            },
+        )
+        | (
+            Type::ExtensionType {
+                decl: c,
+                args: x,
+                nullable: n,
+            },
+            Type::ExtensionType {
+                decl: d,
+                args: y,
+                nullable: m,
+            },
+        ) => c == d && n == m && all(x, y, renamed),
+        (
+            Type::FutureOr {
+                arg: x,
+                nullable: n,
+            },
+            Type::FutureOr {
+                arg: y,
+                nullable: m,
+            },
+        ) => n == m && same_structure(*x, *y, renamed, table),
+        (
+            Type::Record {
+                positional: x,
+                named: xn,
+                nullable: n,
+            },
+            Type::Record {
+                positional: y,
+                named: yn,
+                nullable: m,
+            },
+        ) => {
+            n == m
+                && all(x, y, renamed)
+                && xn.len() == yn.len()
+                && xn
+                    .iter()
+                    .zip(yn)
+                    .all(|(p, q)| p.0 == q.0 && same_structure(p.1, q.1, renamed, table))
+        }
+        (
+            Type::TypeParameter {
+                param: p,
+                nullable: n,
+            },
+            Type::TypeParameter {
+                param: q,
+                nullable: m,
+            },
+        ) => n == m && same_parameter(*p, *q, renamed),
+        (
+            Type::Intersection {
+                param: p,
+                bound: x,
+                nullable: n,
+            },
+            Type::Intersection {
+                param: q,
+                bound: y,
+                nullable: m,
+            },
+        ) => n == m && same_parameter(*p, *q, renamed) && same_structure(*x, *y, renamed, table),
+        (
+            Type::Function {
+                type_params: f,
+                ret: r,
+                positional: x,
+                optional: xo,
+                named: xn,
+                nullable: n,
+            },
+            Type::Function {
+                type_params: g,
+                ret: s,
+                positional: y,
+                optional: yo,
+                named: yn,
+                nullable: m,
+            },
+        ) => {
+            if n != m || f.len() != g.len() || xn.len() != yn.len() {
+                return false;
+            }
+            let around = renamed.len();
+            renamed.extend(f.iter().copied().zip(g.iter().copied()));
+            let same = f.iter().zip(g).all(|(&p, &q)| {
+                let (x, y) = (table.param(p).bound, table.param(q).bound);
+                same_structure(x, y, renamed, table)
+            }) && same_structure(*r, *s, renamed, table)
+                && all(x, y, renamed)
+                && all(xo, yo, renamed)
+                && xn.iter().zip(yn).all(|(p, q)| {
+                    p.0 == q.0 && p.2 == q.2 && same_structure(p.1, q.1, renamed, table)
+                });
+            renamed.truncate(around);
+            same
+        }
+        _ => a == b,
+    }
+}
+
 /// `demoteType` (`type_demotion.dart`): every promoted type variable `X & B`
-/// becomes `X`. Inferred type arguments and the declared type of a local
+/// becomes `X` (`X? & B?`, `X?`). Inferred type arguments and the declared type of a local
 /// inferred from its initializer are demoted (`_demoteTypes` of
 /// `GenericInferrer`). A type without intersections is returned as is.
 pub fn demote(ty: TypeId, table: &mut TypeTable) -> TypeId {
@@ -2008,10 +2124,9 @@ pub fn demote(ty: TypeId, table: &mut TypeTable) -> TypeId {
         (ys.as_slice() != xs).then(|| ys.into_boxed_slice())
     }
     let the_new_ = match table.get(ty).clone() {
-        Type::Intersection { param, .. } => Type::TypeParameter {
-            param,
-            nullable: false,
-        },
+        Type::Intersection {
+            param, nullable, ..
+        } => Type::TypeParameter { param, nullable },
         Type::Interface {
             class,
             args,
--- crates/types/src/subtyping.rs
@@ -106,18 +106,22 @@ fn is_subtype_inner(t0_id: TypeId, t1_id: TypeId, env: &mut SubtypeEnv) -> bool
     }
 
     // Promoted variables `X & S` (subtyping.md, "Right/Left Promoted Variable").
-    if let Type::Intersection { param, bound } = t1 {
-        let x1 = env.table.intern(Type::TypeParameter {
-            param,
-            nullable: false,
-        });
+    if let Type::Intersection {
+        param,
+        bound,
+        nullable,
+    } = t1
+    {
+        let x1 = env.table.intern(Type::TypeParameter { param, nullable });
         return is_subtype(t0_id, x1, env) && is_subtype(t0_id, bound, env);
     }
-    if let Type::Intersection { param, bound } = t0 {
-        let x0 = env.table.intern(Type::TypeParameter {
-            param,
-            nullable: false,
-        });
+    if let Type::Intersection {
+        param,
+        bound,
+        nullable,
+    } = t0
+    {
+        let x0 = env.table.intern(Type::TypeParameter { param, nullable });
         return is_subtype(x0, t1_id, env) || is_subtype(bound, t1_id, env);
     }
 
--- crates/types/src/table.rs
@@ -106,22 +106,34 @@ pub enum Type {
         nullable: bool,
     },
     /// Promoted type variable `X & B` (`flow-analysis.md`, "promote"): only
-    /// exists as the static type of a promoted read; never nullable.
-    Intersection { param: TypeParamId, bound: TypeId },
+    /// exists as the static type of a promoted read.
+    ///
+    /// `nullable`: the variable is `X?` and the promoted type accepts `null` too (`x is
+    /// int?`, with `T? x`): `bound` keeps its `?`, and the type without the promotion
+    /// is `X?`.
+    Intersection {
+        param: TypeParamId,
+        bound: TypeId,
+        nullable: bool,
+    },
 }
 
+/// How deep a walk over the structure of a type, or up an inheritance chain, goes
+/// before it gives up. Such a walk ends by itself; the limit is there for programs
+/// with cycles that another check reports, and is far above what a real program has.
+pub const MAX_NESTING: u32 = 512;
+
 impl Type {
     /// Tells whether the type was explicitly annotated as nullable with `?`.
     pub fn is_declared_nullable(&self) -> bool {
         match self {
-            Type::Dynamic | Type::Void | Type::Null | Type::Never | Type::Intersection { .. } => {
-                false
-            }
+            Type::Dynamic | Type::Void | Type::Null | Type::Never => false,
             Type::Interface { nullable, .. }
             | Type::Function { nullable, .. }
             | Type::Record { nullable, .. }
             | Type::TypeParameter { nullable, .. }
             | Type::FutureOr { nullable, .. }
+            | Type::Intersection { nullable, .. }
             | Type::ExtensionType { nullable, .. } => *nullable,
         }
     }
@@ -365,9 +377,14 @@ fn remap_type(t: &Type, f: &dyn Fn(TypeId) -> TypeId) -> Type {
             arg: f(*arg),
             nullable: *nullable,
         },
-        Type::Intersection { param, bound } => Type::Intersection {
+        Type::Intersection {
+            param,
+            bound,
+            nullable,
+        } => Type::Intersection {
             param: *param,
             bound: f(*bound),
+            nullable: *nullable,
         },
         other => other.clone(),
     }
@@ -506,7 +523,7 @@ impl TypeTable {
         if self.is_invalid(t) {
             return true;
         }
-        if prof > 32 {
+        if prof > MAX_NESTING {
             return false;
         }
         match self.get(t) {
@@ -659,6 +676,7 @@ impl TypeTable {
         if let Some(id) = self.free_params.pop() {
             self.type_params[id.0 as usize] = data;
             self.param_epochs[id.0 as usize] = self.epoch;
+            self.alias_bounds.remove(&id);
             return id;
         }
         let id = TypeParamId(self.type_params.len() as u32);
@@ -840,13 +858,16 @@ impl TypeTable {
                 param_live[u.0 as usize] = true;
             }
         }
-        stack.extend(
-            self.type_params
-                .iter()
-                .zip(&param_live)
-                .filter(|(_, l)| **l)
-                .flat_map(|(p, _)| std::iter::once(p.bound).chain(p.default_type)),
-        );
+        let types_of = |p: TypeParamId| {
+            let data = &self.type_params[p.0 as usize];
+            let alias = self.alias_bounds.get(&p).copied();
+            [Some(data.bound), data.default_type, alias]
+                .into_iter()
+                .flatten()
+        };
+        for (i, _) in param_live.iter().enumerate().filter(|(_, l)| **l) {
+            stack.extend(types_of(TypeParamId(i as u32)));
+        }
         let mut children: Vec<TypeId> = Vec::new();
         while let Some(t) = stack.pop() {
             let i = t.0 as usize;
@@ -863,9 +884,7 @@ impl TypeTable {
                     && !*l
                 {
                     *l = true;
-                    let data = &self.type_params[p.0 as usize];
-                    stack.push(data.bound);
-                    stack.extend(data.default_type);
+                    stack.extend(types_of(p));
                 }
             };
             match &self.types[i] {
@@ -943,6 +962,8 @@ impl TypeTable {
             })
             .collect();
         self.without_default_type.retain(param_kept);
+        self.alias_bounds.retain(|p, _| param_kept(p));
+        self.alias_bounds.values_mut().for_each(|t| *t = f(*t));
         self.free_params.clear();
         for (i, p) in self.type_params.iter_mut().enumerate() {
             if param_live[i] {
@@ -1036,7 +1057,7 @@ impl TypeTable {
     /// `collectTypeParameters`: the type parameters referenced in `ty` (bounds
     /// of function formals, parameters, return, arguments).
     fn referenced_parameters(&self, ty: TypeId, out: &mut Vec<TypeParamId>, prof: u32) {
-        if prof > 32 {
+        if prof > MAX_NESTING {
             return;
         }
         match self.get(ty) {
@@ -1314,7 +1335,11 @@ impl TypeTable {
                 let name = interner.resolve(self.param(*param).name);
                 format!("{name}{q}")
             }
-            Type::Intersection { param, bound } => {
+            Type::Intersection {
+                param,
+                bound,
+                nullable,
+            } => {
                 // The promoted parameter uses the renamed name, when there is one.
                 let the_name = ren
                     .iter()
@@ -1322,8 +1347,9 @@ impl TypeTable {
                     .find(|(p, _)| p == param)
                     .map(|(_, n)| n.as_str())
                     .unwrap_or(interner.resolve(self.param(*param).name));
+                let q = if *nullable { "?" } else { "" };
                 format!(
-                    "{the_name} & {}",
+                    "{the_name}{q} & {}",
                     self.format_with(*bound, interner, program, style, ren)
                 )
             }
--- crates/world/src/constants.rs
@@ -36,6 +36,7 @@ use dartforge_elements::model::{
 use dartforge_frontend::ast::{self, BinaryOp, ExprId, ExprKind, FunctionBody, StmtKind, UnaryOp};
 use dartforge_intern::SymbolId;
 use dartforge_types::resolved::{MemberRef, Resolved};
+use dartforge_types::table::{Type, TypeId};
 use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
 use std::cell::RefCell;
 use std::rc::Rc;
@@ -977,7 +978,10 @@ impl<'a> Constants<'a> {
             let outer = self.in_const.replace(l.const_);
             let value = self.expr(u, init, &HashMap::default(), depth + 1);
             self.in_const.set(outer);
-            value
+            let declared = self.e.outline.variables.get(v.0 as usize);
+            value.filter(|x| {
+                l.ty.is_none() || self.converts(u, init, x, declared.and_then(|d| d.declared_type))
+            })
         })();
         self.memo_var.borrow_mut().insert(v, r.clone());
         r
@@ -1015,9 +1019,15 @@ impl<'a> Constants<'a> {
             if fun.modifier != ast::AsyncModifier::None {
                 return None;
             }
+            let returned = fun
+                .return_type
+                .and(self.e.outline.functions.get(f.0 as usize))
+                .map(|d| d.return_type);
             match fun.body {
-                FunctionBody::Expression(x) => self.expr(unit, x, &HashMap::default(), depth + 1),
-                FunctionBody::Block(b) => self.block(unit, b, depth),
+                FunctionBody::Expression(x) => self
+                    .expr(unit, x, &HashMap::default(), depth + 1)
+                    .filter(|v| returned.is_none() || self.converts(unit, x, v, returned)),
+                FunctionBody::Block(b) => self.block(unit, b, returned, depth),
                 _ => None,
             }
         })();
@@ -1027,8 +1037,16 @@ impl<'a> Constants<'a> {
 
     /// `{ var a = lit; …; assert(…); return e; }` — the `assert` disappears
     /// only with asserts disabled; with them enabled, any `assert` makes the
-    /// body unknown (it may write to a local).
-    fn block(&self, u: UnitId, b: ast::StmtId, depth: u32) -> Option<Value> {
+    /// body unknown (it may write to a local). So does a value that its
+    /// declared type refuses: the body throws. `returned` is the written
+    /// return type.
+    fn block(
+        &self,
+        u: UnitId,
+        b: ast::StmtId,
+        returned: Option<TypeId>,
+        depth: u32,
+    ) -> Option<Value> {
         let ast = &self.e.program.unit(u).ast;
         let StmtKind::Block(ss) = &ast.stmt(b).kind else {
             return None;
@@ -1040,18 +1058,64 @@ impl<'a> Constants<'a> {
                     for v in l.variables.iter() {
                         let x = v.initializer?;
                         let val = self.expr(u, x, &locals, depth + 1)?;
+                        if let Some(t) = l.ty
+                            && !self.converts(u, x, &val, self.annotation(u, t))
+                        {
+                            return None;
+                        }
                         locals.insert(v.name.sym, val);
                     }
                 }
                 StmtKind::Assert { .. } if self.no_asserts => {}
                 StmtKind::Return(Some(x)) if i + 1 == ss.len() => {
-                    return self.expr(u, *x, &locals, depth + 1);
+                    return self
+                        .expr(u, *x, &locals, depth + 1)
+                        .filter(|v| returned.is_none() || self.converts(u, *x, v, returned));
                 }
                 _ => return None,
             }
         }
         None
     }
+
+    fn annotation(&self, u: UnitId, t: ast::TypeId) -> Option<TypeId> {
+        let body = self.e.bodies.units.get(u.0 as usize);
+        body.and_then(|b| b.annotation_types.get(&t))
+            .or_else(|| self.e.outline.written_types.get(&(u, t)))
+            .copied()
+    }
+
+    /// Whether `v`, the value of `x`, becomes a value of the declared type
+    /// `t` without an error. Only a `dynamic` expression is converted at run
+    /// time, and with the checks omitted (`-O3`, `-O4`) no value is refused,
+    /// as in dart2js. `false` also when it is not known.
+    fn converts(&self, u: UnitId, x: ExprId, v: &Value, t: Option<TypeId>) -> bool {
+        let static_type = (self.e.bodies.units.get(u.0 as usize)).and_then(|b| b.get_type(x));
+        let is_dynamic = static_type.is_none_or(|s| matches!(self.e.table.get(s), Type::Dynamic));
+        if !is_dynamic || self.omit_implicit_checks.get() {
+            return true;
+        }
+        let Some(t) = t else { return false };
+        match self.e.table.get(t) {
+            Type::Dynamic | Type::Void => true,
+            Type::Null => *v == Value::Null,
+            Type::Interface {
+                class, nullable, ..
+            } => {
+                let p = self.e.program;
+                let class = p.class(*class);
+                let name = self.e.interner.resolve(class.name);
+                match v {
+                    Value::Null => *nullable,
+                    _ if Some(class.library) != p.core => false,
+                    Value::Bool(_) => matches!(name, "bool" | "Object"),
+                    Value::Int(_) => matches!(name, "int" | "num" | "Object"),
+                    Value::Str(_) => matches!(name, "String" | "Object"),
+                }
+            }
+            _ => false,
+        }
+    }
 }
 
 /// Records the identifier that `x` (through parentheses) writes.
~~~~
