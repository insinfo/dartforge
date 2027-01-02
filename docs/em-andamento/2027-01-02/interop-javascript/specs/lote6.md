# N264, JS236, JS266, JS216, JS215 com JS211, JS255 com JS258, JS217, JS231, JS265, JS233

Dez diffs, um commit cada, nesta ordem: `n264` (#263), `js236` (#252), `js266` (#330), `js216` (#195), `js215` (fecha #194 e #187), `js255` (fecha #306 e #305), `js217` (#196), `js231` (fecha #230 e #434), `js265` (#329), `js233` (#246). Base: lote 5 v21 (as linhas citadas são as de eb8cf7fec). Aplicam em ordem e dão exatamente a árvore de trabalho (`git rev-parse HEAD^{tree}` comparado antes e depois de separar os commits). O código do compilador está inteiro na seção 10; os casos e testes estão nos arquivos `lot6/*.diff`.

**Nada aqui foi compilado depois da prova antiga da nuvem** (curta 76d22ce3 e CircleCI 038828ca verdes, GitHub 53151206460 cancelada com 10 trabalhos verdes). Só N264 e JS236 são iguais ao que essa prova viu. O que foi medido nesta ficha rodou com o compilador do main (`h7/bin-f0`), com a VM e com o dart2js 3.6.2 e 3.14.5.

## N264 (#263): getter de extensão chamado só pelo nome, no nativo
1. **Causa.** `crates/emit_native/src/lower/calls.rs` 143–158: todo `Resolved::ExtensionMember` avalia os argumentos e chama `call_extension`. São dois erros:
   - getter de instância: `call_armed_extension` (`extensions.rs` 86–89) lê o getter e chama o valor, mas os argumentos já foram avaliados. Só a ordem está errada;
   - getter estático: `extensions.rs` 76–78 volta antes desse teste. A função que o getter dá é devolvida sem ser chamada. Um **campo** estático já chega como `Element::Variable` (`types/src/inference/expr.rs` 297–305) e está certo no main.
2. **Oficial.** O CFE escreve leitura e depois `FunctionInvocation`: o valor é lido antes dos argumentos nos dois casos. As chamadas qualificadas do nosso emissor já fazem assim: `E.g(x)` estática em `calls.rs` 375–399, `this.g(x)` em 980–994.
3. **Regra.** Só um método é chamado direto. Getter estático: `read_static_member`, argumentos, `call_function_value`. Getter de instância: `read_extension`, argumentos, `call_function_value`. Não vale para membro de `extension type`, que tem ramo próprio (caso 993).
4. **Lugares.** Só esse ramo; AOT, JIT, `--optimize` e os quatro modos de memória usam o mesmo `lower`. JS não muda.
5. **Previsto.** 992 e 993 iguais à VM em todos os modos; no main, 992 erra nas duas formas.
6. **Mesa.** Getter estático, campo estático e `late`, `const` com `call`, getter genérico, `dynamic`, chamada em fechamento e dentro da classe, argumento nomeado, `maybe?.call(x)`, `await` no argumento.
7. **APIs.** `read_static_member` members.rs 1148; `read_extension` extensions.rs 140; `evaluate_args` members.rs 1600; `call_function_value` closures.rs 1117; `implicit_receiver` extension_types.rs 91; `FunctionKind` `elements/src/model.rs` 681.
8. **Lista exata.** `calls.rs`, `FnBuilder::lower_call`, um ramo; casos `corpus/js/992`, `993`.

## JS236 (#252): ordem de `g(f())` dentro de extensão, no JS
1. **Causa.** `crates/emit_js/src/call.rs` 1120–1129: a condição `explicit` só aceita `this` implícito de classe ou `Property`. Numa extensão o alvo chega como `Identifier`, e o getter era lido antes dos argumentos.
2. **Oficial.** VM e dart2js avaliam os argumentos antes de ler o getter de instância do tipo estendido (`ssa/builder.dart` 7241–7284, 3.14.5).
3. **Regra.** O getter do tipo estendido, chamado pelo nome, segue o caminho da JS198. Getter estático, de biblioteca e da própria extensão não chegam a esse ponto e continuam lidos antes, como no oficial.
4. **Lugares.** Desenvolvimento e produção, com e sem SSA. Nativo não muda.
5. **Previsto.** Muda o texto de `g(f())` e também o de `g()` sem argumento quando `g` é `dynamic` ou `Function` de um objeto do JavaScript: passa a `$this.g()`, com o objeto como `this`. Medido no dart2js -O2 (`h7/zero/z.dart`, sete formas: `d()`, `this.d()`, `f()`, `this.f()`, `g()`, `this.g()`, `d(1)`): `this` é o objeto em todas.
6. **Mesa.** `await` no argumento, argumento que lança (o getter não é lido), `Callable`, `dynamic`; record estendido: o campo é imutável, a ordem da leitura não se vê.
7. **APIs.** `is_js_member_kind` `ctx.rs` 1468.
8. **Lista exata.** `call.rs`, `emit_method_call`, uma condição; caso `967`. Sozinha, esta mudança leva para a extensão um erro que a JS198 já tem (variável mudada por um argumento posterior). Por isso a JS255 entra no mesmo lote. Um getter cujo tipo é um parâmetro de tipo não entra por esta condição: é a JS266, logo abaixo.

## JS266 (#330): getter cujo tipo é um parâmetro de tipo
1. **Causa.** O caminho que avalia os argumentos antes (`emit_method_call`, `call.rs` 1140–1182) olha o tipo do membro. `T get g`, com `T extends void Function(int)`, tem tipo `Ty::Param`, que não é nenhum dos conhecidos. Cai em `emit_fn_value_call`, que escreve `dart.dcall(this.g, [f()])`: o getter roda antes de `f()`. Se `f()` lança, o getter não podia ter rodado.
2. **Oficial.** VM e dart2js, 3.6.2 e 3.14.5: argumentos, depois getter (`h7/l2/dd.dart`, 32 linhas iguais nos quatro).
3. **Regra.** O tipo usado para decidir e para chamar é o limite do parâmetro (`resolve_param_bound`, que já resolve cadeias e ciclos). A conferência da leitura (`contravariant_read_check`) continua a receber o tipo declarado. Não vale para tipo que não é parâmetro: nada muda.
4. **Lugares.** Classe e extensão, `g(x)`, `this.g(x)`; limite função, classe com `call`, `Function` e `dynamic`. Desenvolvimento e produção. Nativo: `h7/l2/dd.dart` roda certo na VM; o AOT nosso entra no corpus com o caso 1073.
5. **Previsto.** 1073 igual à VM (no main, 12 linhas trocadas em O1, O2 e O4). Onde o limite é uma função, `dart.dcall(o.g, [x])` vira `o.g(x)`: menos bytes e sem a conferência dinâmica, como o dart2js. O tipo estático já garante os argumentos: o valor é de um subtipo do limite.
6. **Mesa.** `T extends void Function(int)` com argumento que lança: `(t = fail(), this.g(t))`, o getter não roda. `C extends Call`: `this.k.call(t)`. `F extends Function`: `dart.dcall` com o argumento já guardado. `T extends void Function(T)`: o limite é uma função, o laço para no primeiro passo.
7. **APIs.** `Ctx::resolve_param_bound` `ctx.rs` 2328; `Ty::Param` `ty.rs`; `contravariant_read_check` `expr.rs` 5024.
8. **Lista exata.** `call.rs` `emit_method_call`; caso `1073`.

## JS216 (#195): chamada dinâmica que chegava ao JavaScript
1. **Causa.** `callMethod` lê `obj[nome]` (`operations.dart` 499 na 3.6.2, 876 na 3.14.5) e `_checkAndCall`, sem assinatura, chama o que achou (342–363; 598–). Um objeto Dart herda do JavaScript `valueOf`, `hasOwnProperty` etc. (`Object.prototype`); uma função herda também `bind`, `apply`, `constructor` (`Function.prototype`). Em `dload`, o ramo do record (145; 294) aceita qualquer valor definido.
2. **Oficial.** dart2js e VM: `NoSuchMethodError` ou o `noSuchMethod` da classe. O dartdevc erra igual (UP116), e o caso fica marcado `ddc-wrong`.
3. **Regra.** Recusa só o que o objeto Dart **herda do JavaScript**: o nome está em `Object.prototype` (ou, numa função, em `Function.prototype`), nenhum protótipo abaixo desses dois o declara **e** a função achada é a dessa propriedade, pelo descritor: nada dos dois é lido, e um getter posto ali não roda. Assim um campo, um getter ou um campo de record que guarda essa mesma função continua sendo um membro. Objeto cru do JavaScript continua livre, como no main. Numa função **do Dart**, `caller` e `arguments` lançam ao serem lidos: a leitura não é feita, e o membro falta; uma função do JavaScript é lida como no main.
   - Num record, os campos são getters da classe da forma (`records.dart` 181–205): vale o que essa classe declara.
4. **Lugares.** `PATCHES` (produção) e `patch_dart_sdk` (desenvolvimento), nas duas bibliotecas. Nativo não muda.
5. **Previsto.** Caso 767 igual à VM. Lista, texto, número e bool já acertam no main (`h7/objs/o.dart`: `l.push(2)`, `s.charAt(0)`, `n.toFixed(2)` dão `NoSuchMethodError`): o nome de um membro deles é um símbolo. Custo: a pergunta sobre a função herdada só é feita sem assinatura, e o passeio pelos protótipos só quando o nome é um dos do JavaScript; `callMethod` ganha um `typeof` por chamada dinâmica (menos de 1 ns em 25 ns ou mais). A medida antiga (-8,6% a +1,1%) é sem esse `typeof`: medir de novo na fase 6.
6. **Mesa.** Classe com `valueOf`, `caller` e `arguments` próprios, `noSuchMethod` próprio, record com campo `valueOf`, lista, mapa, `null`, função solta, função de método; record com o campo `valueOf` que guarda `Object.prototype.valueOf`; função do JavaScript com `caller` próprio (42, como no main; teste `legacy_interop_realm`).
7. **APIs.** `isJsInterop` (`operations.dart`), `callNSM` (local de `_checkAndCall`, 310), `JS(...)` (`foreign_helper`).
8. **Lista exata.** `sdk_patches.rs` `PATCHES`: três entradas de `operations.dart`; `lib.rs` `patch_dart_sdk`: três trocas e o comentário; caso `767`.

## JS215 com JS211 (#194, #187): função do JavaScript guardada ou arrancada

A parte da JS211 foi escrita primeiro pelo agente af63 (`target/tmp-hunt/fichas/JS211.md`); os sete pontos dela estão aqui, com um diff só.

1. **Causa.** São quatro, todas com o mesmo sintoma (a função vê um `this` que o dart2js não dá):
   - **chamada de valor.** `emit_fn_value_call` (`call.rs` 320–352) e o caminho da JS198 (`call.rs` 1239–1243) escrevem `h.f(x)`. Em JavaScript, `h.f(x)` entrega `h` à função;
   - **tear-off.** `dart.tearoffInterop` (`types.dart` 165–192 do runtime) devolve um invólucro em código frouxo: o `this` dele é o objeto global, e ele o repassa;
   - **chamada por `dynamic`.** `_checkAndCall` (`operations.dart` 361, 3.6.2; 620, 3.14.5) faz `f.apply(obj, args)` com a função que achou num campo de um objeto do Dart;
   - **textos montados depois.** O valor separado volta a ser um membro em três lugares: a máquina de estados joga fora o `0` de `(0, (yield …).f)` (`async_machine.rs` 1277–1288, 1423–1431); o embutidor da produção troca um parâmetro, um resultado ou uma variável local pelo texto `(o.m)` (`inline.rs` 401–438, 905–975); e o marcador `\u{1}0\u{1}` de um campo final só vira `this.f` no fim (`accessor_inline.rs` 1012–1050).

   Uma função do JavaScript chega a um tipo de função do Dart por uma conversão (`x as int Function()`): as duas `rti.dart` aceitam (3.6.2: 3506; 3.14.5: 3655). Por isso `dart:js_interop` também conta, e um programa com a biblioteca do navegador também: `CustomEvent.detail` e as leituras por `dynamic` dão qualquer valor.
2. **Oficial.** dart2js: o valor é chamado por `valor.call$1(x)` (`ssa/codegen.dart` 2305, `visitInvokeClosure`), e `Function.prototype.call$1` faz `this(x)` (`js_backend/js_interop_analysis.dart` 32–59). O dono não aparece em forma nenhuma. O tear-off é a própria função, sem checagem. Só um getter de um objeto **do JavaScript**, chamado nesse objeto, mantém `this` (`program_builder.dart` 544–556).
3. **Regra única.** *Em produção, um tear-off ou uma função do JavaScript guardada num campo, lista, record ou biblioteca é chamada sem objeto, a não ser onde o dart2js faz o mesmo: o membro chamado direto num objeto do JavaScript.* Em partes:
   - o valor chamado que é uma referência a um membro é escrito `(0, h.f)(x)`, só em programa que pode ter uma função dessas (`has_javascript_functions`). Sem isso, uma função é sempre do Dart e não lê `this`;
   - só duas formas de JavaScript entregam um objeto: um membro e um membro entre parênteses. `is_member_reference` responde a essa pergunta para qualquer texto: nome depois de `.` ou `#`, `]`, o marcador, e os mesmos entre parênteses. Na dúvida diz sim: `(0, v)()` de um valor qualquer é igual a `v()`;
   - o membro de um objeto do JavaScript (`on_object`) é decidido **antes** de tudo. No main, `object.f()` com `object` numa biblioteca perde o dono em `-O4`; passa a manter;
   - a máquina de estados e o embutidor refazem `(0, …)` quando o que volta é um membro;
   - tear-off de método de um **objeto**: a própria função. De método **estático ou de biblioteca** (`Promise.resolve`): a seta `(...args) => caminho(...args)`, que mantém o dono do caminho. Ela é **um objeto só no programa** (`constant_tear_off`, a tabela da JS111, com a biblioteca, a classe ou extensão, o nome e o caminho na chave); antes era uma por biblioteca, e `identical` dava `false`. Vale também em desenvolvimento;
   - `dynamic`: `_checkAndCall` só deixa de passar o objeto quando ele é um objeto **do Dart** (`obj instanceof` a classe `Object` do núcleo, ou uma lista). Sem objeto, a chamada é `f(...args)`, que não lê a propriedade `apply` da função. Um objeto cru do JavaScript ou do navegador continua a ser passado, como no main. Aqui o dart2js faz diferente (ele lança `NoSuchMethodError` ou não passa nada): é a diferença decidida com o coordenador, com uma linha em `docs/JS-PRODUCAO.md`;
   - `_checkAndCall` reconhece função por `typeof`, não por `instanceof Function`: a função de outra página não é deste `Function`, e sem o invólucro deixaria de ser chamada. Isso vale também em desenvolvimento.

   **Não vale** em desenvolvimento: lá a chamada tipada e a dinâmica continuam como no dartdevc (UP121), e `called_value` pergunta `production()`.
4. **Lugares.** Ver a lista. O código do SDK passa pelo mesmo emissor e ganha a mesma forma (`[1].map(h.g)` chama a função guardada no iterador). `--sdk-ddc` usa o runtime pronto e não recebe a troca de `_checkAndCall`. Nativo não muda.
5. **Previsto.**
   - Caso 1011: 76 linhas iguais ao dart2js 3.6.2 e 3.14.5 (as duas saídas são iguais). No main, 50, 56 e 60 linhas dão `owner` em O1, O2 e O4. O número sobe com o nível: é o embutidor que refaz a referência.
   - `legacy_interop_receivers`, `legacy_interop_realm` e `legacy_interop_getters` nos oito modos. Conferido contra o dart2js 3.6.2 e o 3.14.5: `receivers` igual; em `realm`, as linhas da função de outra página já lida do objeto são 42 aqui e erro lá (defeito dele, UP158), e a leitura de `caller` por `dynamic` segue a diferença aceita.
   - Programa sem interop e sem a biblioteca do navegador: nenhuma chamada do programa ganha `(0, …)` pela regra. Mudam mesmo assim o texto de `_checkAndCall` (`typeof`, e `f(...args)` quando não há objeto), o `((await r).f)(x)` da máquina de estados, que mantém o `0`, e, no embutidor, `(0, a)` quando o valor embutido é chamado e é um membro. O `(h.f)(1)` entre parênteses já sai como `(0, h.f)(1)` no main e agora pode ser embutido.
   - Tamanho: 4 bytes sem espaços (5 com) por chamada de função guardada num membro, só com interop ou navegador. Contado em sete aplicações de navegador compiladas a `-O2` com o main (505 KB a 3,5 MB; `h7/fc/count.py`, no texto com os nomes inteiros): de 17 a 85 chamadas, ou seja, 68 a 340 bytes, entre 0,010 % e 0,029 % do arquivo. Ficam fora da conta os nomes que são campo numa classe e método em outra, que a contagem por nome não separa (são quase todos métodos: `write`, `pop`, `close`).
   - Tempo por chamada, medido sozinho na máquina, 15 rodadas (ns; `target/tmp-hunt/logs/js211.out`):

     | Destinos | `h.f(x)` (main) | `(0, h.f)(x)` (novo) | `h.f.call$1(x)` (dart2js) |
     |---|---|---|---|
     | 1 | 0,871 | 0,873 | 0,997 |
     | 4 | 3,983 | 4,112 | 4,199 |
     | 64 | 4,341 | 4,445 | 4,520 |

     O novo fica à frente do dart2js nas três linhas. O embutidor aceita `(0, e)`, então nenhuma função deixa de ser embutida por causa da forma nova; o texto maior conta no limite de tamanho dele, e isso é medido na fase 6.
6. **Mesa.**

   | Programa | Texto depois | `this` |
   |---|---|---|
   | `h.f()`, `h.g(1)` | `(0, h.f)()`, `(0, h.g)(1)` | nada |
   | `(h.f)()`, `((h.g))(1)` | os parênteses são tirados na árvore; `(0, h.f)()` | nada |
   | `(h.f).call()` | o texto é `(h.f)`; referência; `(0, (h.f))()` | nada |
   | `h.maybe?.call()`, `h.maybe!()` | o teste de nulo guarda o valor ou é uma chamada `dart.nullCheck(…)`: não é referência | nada |
   | `_f.call()` com `_f` final | marcador; `(0, \u{1}0\u{1})()`; no fim `(0, this.f)()` | nada |
   | `(await r).f()` | `t$res` na volta; a sequência devolve `t$res.f`; `(0, t$res.f)()` | nada |
   | `(await r).g(await k())` | receptor e argumento em temporários, depois `(0, t1.g)(t2)`: o membro é lido **depois** do segundo `await`, como no oficial | nada |
   | `final v = h.f; return v();` embutido | `v` é o chamado e `h.f` é membro: `(0, h.f)()` | nada |
   | `U.of(h)()` embutido | o resultado `((h).f)` é referência: `(0, ((h).f))()` | nada |
   | `pick(f)()`, `pick(x) => (x)` com `prefer-inline` | o embutidor do Dart devolve `(this.f)`; referência: `(0, …)` | nada |
   | `[h.f][0]()`, `(h.f, 1).$1()` | `]` e nome depois de `.`: referência | nada |
   | `o.f()`, `o.g(1)`, `(o.f)()`; `o` do JavaScript | `on_object` na chamada direta; com parênteses ou `.call`, valor | dono; nada |
   | `object.f()`, `object` global do JavaScript | `on_object` vem antes de `dart.global.` | dono |
   | `o.m == o.m`, `[1].map(o.m)` | a própria função | nada |
   | `identical(f, a.ofF())`, `f` externa de topo ou `static`, destacada em duas bibliotecas | a mesma seta, da tabela do programa | o do caminho |
   | `(h as dynamic).f()`, `(l as dynamic).first()` | `_checkAndCall`, `h instanceof Object` do Dart ou lista: `f(...args)` | nada |
   | `f(x)` com `f` dinâmico e `f.apply` trocado | `dcall` não tem objeto: `f(...args)` | nada |
   | `(cru as dynamic).toggleAttribute('x')` | nome sem declaração: a busca usa o símbolo e já dá `NoSuchMethodError` no main | igual |
   | `h.f(troca(h))`, com `troca` que muda `h.f` | o argumento roda antes, o campo é lido depois: função nova | nada |
   | `h.f(x)` com `h.f` nulo ou que lança | `(0, h.f)` lê no mesmo ponto: mesmo erro | — |
   | `super.f()` com `f` campo | `super.f` é referência: `(0, super.f)()` é válido em JavaScript | nada |
7. **APIs.** `without_receiver` `call.rs` 311; `emit_fn_value_call` `call.rs` 320; `is_js_member_kind` `ctx.rs` 1468; `is_js_member`, `is_js_class` `ctx.rs` 1407, 1400; `js_null_checkable` `ctx.rs` 1577; `constant_tear_off` `expr.rs` 1612, `TEAR_OFF_HELPER` `module.rs` 956, `write_single_constants` `constant_sites.rs` 59 (a seta tem a forma que ela lê: chave de 16 algarismos e `() => `); `ExtensionElement::name` `model.rs` 669; `has_web_library` `model.rs` 926; `Js::at` `js.rs` 56; `in_order`, `paren` `async_machine.rs` 1235, 1595; `this_field_read` `accessor_inline.rs` 1012; `emit_intrinsic` `own_sdk.rs` 2298; `Visit for Sites`, `inline` `inline.rs` 878, 918; `Expression::get_inner_expression` `oxc_ast` 0.155.0 `ast_impl/js.rs` 237; `SequenceExpression`, `ChainExpression` `ast/js.rs` 993, 1031; `JS_GET_FLAG` `foreign_helper.dart` 236 (3.14.5: 253); `JS_CLASS_REF` 337 (348). O minificador do `oxc` não põe um membro no lugar de uma variável chamada (`minimize_statements.rs` 1589, 1642, lido).
8. **Lista exata.** `elements/src/model.rs` `Program::has_javascript_functions` (nova). `world/src/constants.rs` e `emit_js/src/own_sdk.rs` `emit_intrinsic`: chave `JAVASCRIPT_FUNCTIONS`. `ctx.rs` `Facts::javascript_functions`. `js.rs` `is_member_reference` (nova). `call.rs` `called_value`, `emit_fn_value_call_on` (novas), `emit_fn_value_call`, `emit_method_call`. `expr.rs` `js_method_tearoff` (nova), `js_static_tearoff`, dois lugares de `tearoffInterop`. `async_machine.rs` ramo `_` da chamada. `ssa/generate.rs` chamada de valor. `emit_js_production/src/inline.rs` `Body::expr`, `fused_return`, `first_evaluated`, `detached`, `is_member`, `is_callee` (novas), `Sites::visit_call_expression`, `Sites::inline`. `sdk_patches.rs`: duas entradas em `_checkAndCall` (a do objeto só troca a chamada, então as mensagens de erro continuam com o objeto); `patch_dart_sdk`: uma. Testes: caso `1011`, `legacy_interop_getters`, `legacy_interop_receivers`, `legacy_interop_realm`, dois testes de unidade do embutidor. `docs/JS-PRODUCAO.md`: a linha do objeto cru.

## JS255 com JS258 (#306, #305): variável mudada por uma parte posterior da chamada
1. **Causa.** O emissor guarda em temporário só o argumento cujo texto não é um nome (`is_simple`, `expr.rs` 9472). Um nome também muda: `o.g(x, x = 2)` vira `(t = x = 2, o.g(x, t))` e passa `2, 2`; em `named(c: x, b: x = 3, x)` o nomeado `c` é lido por último; `o.g(x)` com um getter que muda `x` passa o valor novo; em `h.f(swap())` o receptor `h` é lido depois. Lugares: `call.rs`, `emit_args_plain` ~433, `emit_args_infer` ~779 e o caminho da JS198 ~1205–1260.
2. **Oficial.** VM e dart2js dão o mesmo valor: cada parte é avaliada na ordem do texto, e o getter é lido depois dos argumentos (`ssa/builder.dart` 7241–7284).
3. **Regra.** `keeps_value(e, texto, argumentos)`: só fica no lugar um **texto** que é literal (algarismos, `true`, `false`, `null`, também o de uma constante: `C.max`), `this` ou uma variável que **nada que roda entre a leitura dela e a chamada escreve**. O resto vai para um temporário, na ordem receptor, argumentos, leitura do membro. Entre a leitura e a chamada só rodam os argumentos que vêm depois e o getter. Então `UnitFacts::may_change` diz que a variável pode mudar quando:
   - está escrita dentro do texto que vai dela ao fim dos argumentos; ou
   - é da função cujo corpo se está escrevendo, e alguma função de dentro desta a escreve. O valor de uma variável `late` conta como função: roda na primeira leitura, que pode ser a do getter (`late final y = x++; a.change = () => y;`); ou
   - é de uma função de fora, e qualquer coisa no membro a escreve, também o corpo que se está escrevendo: o getter pode chamar a mesma função de novo.

   Uma variável que só o corpo da própria função escreve (o `i` de um `for`, um acumulador) fica no lugar: enquanto o getter roda, esse corpo está parado na chamada, e outra chamada da mesma função tem as suas variáveis. Vale igual em `async`, `sync*` e `async*`. A declaração não conta, também a de um padrão (`final (a, b) = …`); a atribuição por padrão (`(a, b) = …`) conta. Uma variável local só é vista dentro do membro que a declara. De quem é a variável o emissor sabe pelo escopo (`declared_in_this_function`); as escritas são procuradas pelo nome, e outra variável de mesmo nome escrita numa função de dentro custa um temporário a mais, nunca um valor errado.
   - Não vale onde o texto do JavaScript já está na ordem certa: chamada comum `f(x, x = 2)`, listas, operadores, interpolação. `h7/ord/shapes.dart` mede cerca de 70 formas contra a VM: só estas duas erram.
4. **Lugares.** Desenvolvimento e produção, O1 a O4. SSA e nativo não mudam: têm a ordem na forma própria.
5. **Previsto.** Caso 1028 igual à VM e ao dart2js (no main, errado em muitas linhas em O1, O2 e O4). Programa em que os argumentos são literais, `this` ou variáveis que só o próprio corpo escreve, o laço com `h.f(i)` entre eles: texto igual. Com uma variável que uma função de dentro escreve, `o.g(x)` vira `(t = x, o.g(t))`: bytes a mais, e o tempo está na última tabela da seção 9. Os dois efeitos são medidos na fase 6, com as aplicações grandes.
6. **Mesa.** `await` no argumento; `x!`, `x as T` e extension type (o texto é um nome, mas a expressão não é `Identifier`: conta como escrita); parênteses; `?.`; cascata; `for (var i…)`; a mesma letra escrita em outro método (`++x` em `unrelated` não muda `calculate`); variável escrita só numa função anônima do mesmo método (conta); `for (var i…)` com `h.f(i)` (fica no lugar); o mesmo com uma função anônima no laço que muda `i` (temporário); variável de fora escrita no corpo da função anônima que chama (temporário); cópia de uma variável de fora com tipo promovido (o emissor a declara de novo no escopo de dentro com o mesmo nome do JavaScript, e por isso ela conta como de fora); construtor com parâmetro escrito na lista de inicializadores (o membro é o construtor inteiro); classe com `call`; `untyped`; `switch`, `if (x case …)`, `for` e função anônima que declaram o mesmo nome dentro do argumento (o emissor já dá outro nome ou outro bloco: nove formas rodadas); nomeado antes do posicional; argumentos de tipo (não entram na contagem dos posicionais); `void 0` de preenchimento (não é `is_simple`, como hoje).
7. **APIs.** `names_written_in` `body.rs` 3692; `enter_fn`, `exit_fn`, `SavedFn` `body.rs` 604, 629, 64 (`enter_fn` é chamada num lugar só, `call.rs` 2251); `Ast::functions`, `Function::span`, `VariableList::late` `frontend/src/ast.rs` 50, 582, 484; `UnitFacts` `body.rs` 3657; `Ast::{decls, members, exprs, stmts, patterns}` `frontend/src/ast.rs`; `partition_point` (std); `unit_facts` `ctx.rs` 1127; `FnEmitter::ast` `body.rs` 410; `temp` `body.rs` 565; `Js::at`, `P_ASSIGN` `js.rs` 56, 18; `Span` `diagnostics/src/lib.rs` 25; `OnceLock::get_or_init` (std).
8. **Lista exata.** `body.rs` `UnitFacts::{may_change, new}`, `Writes`, `Frame` e `FrameKind` (novos), `FnEmitter::{fn_scope, declared_in_this_function}` (novos), `SavedFn::fn_scope`, `names_written_in`, `each_name_written_in` (nova, com a pergunta sobre os padrões que declaram: os outros usos contam todos, como hoje); `call.rs` `keeps_value` (nova), `emit_args_plain`, `emit_args_infer`, `emit_method_call`; caso `1028`. Aplica depois da `js215`, que muda as mesmas linhas.

## JS217 (#196): interface escondida abaixo de uma global
1. **Causa.** `FileWriter` do Chrome não tem construtor global e herda de `EventTarget`, que tem: o marcador herdado (`_extensionType`) dava `EventTarget` e a busca pela etiqueta não corria (`classes.dart` 389–408).
2. **Oficial.** dart2js acha a classe pela etiqueta do próprio objeto (`interceptors.dart` 133 na 3.6.2, 201 na 3.14.5).
3. **Regra.** Quando falta o construtor de uma classe nativa, o marcador da interface acima vira um getter que olha primeiro a etiqueta do objeto, para todas as chaves do runtime (`_extensionType` e, em produção, `_objectType`). A falta de qualquer construtor faz o mesmo com `EventTarget`, a base do que um navegador acrescenta. As outras interfaces mantêm o marcador simples. Quando o protótipo do objeto já tem classe, a busca responde na hora, **mas só se ele tem todas as chaves**: o protótipo de `Number` tem `_extensionType` e não tem `_objectType`, e sem essa condição `new Number(42)` por `dynamic` faria `dload` chamar a si mesmo sem fim.
4. **Lugares.** O mesmo texto nos dois perfis. Nativo não muda.
5. **Previsto.** Produção sem biblioteca web: igual (`WEB_PEERS` falso). Desenvolvimento: o runtime muda sempre; o programa só nota com objeto do navegador. `fileapi_file_entry_test` passa.
6. **Mesa.** `new Number(42)`, `new String("a")` por `dynamic` (teste `native_classes`, linhas `wrapped number`): `own(first, "_objectType")` é falso, segue pela etiqueta, que a lista de tipos da linguagem exclui, e a resposta é a de hoje; em desenvolvimento há uma chave só, e `isJsInterop` já responde não para quem herda `_extensionType` (`classes.dart` 181), então a repetição não chega a ocorrer. Subinterface que chega depois da superinterface; interface sem classe conhecida (fica em `unknown`; as classes são registradas ao carregar a biblioteca, antes do primeiro objeto); objeto de outra janela: `applyAllExtensions` (`js_helper.dart` 780) registra as interfaces globais da outra janela como hoje, e uma interface **escondida** dela continua com a classe de cima, como no main. A JS234 elimina esse resto: instala a cadeia na primeira busca, sem perguntar por janela.
7. **APIs.** `_applyExtension`, `_extensionMap` (`classes.dart`); `write_by_content` `sdk_patches.rs` 3010; `reverse_and_roundtrip` 2961.
8. **Lista exata.** `sdk_patches.rs`: `native_class_by_tag!` (`look`, `share`, `registered`), quatro entradas de `PATCHES`, `apply`, `original_if_current_patch`, um teste; `lib.rs` `patch_dart_sdk`: quatro trocas; testes `native_classes.{dart,cjs}`. Ordem com os outros donos: JS217, JS190 e JS191, JS234, JS240 e JS219.

## JS231 (#230): prefixo adiado no SSA da produção
1. **Causa.** A forma do SSA (`crates/js_ir/src/lower.rs`) transforma `p.f()`, `p.v` e `p.C()` no elemento já resolvido e perde o prefixo; a checagem já falta aí, antes de qualquer embutimento. O emissor direto escreve `checkDeferredIsLoaded` (`deferred.rs` 28–91), menos quando a leitura é dobrada para uma constante: é a JS265.
2. **Oficial.** Erro antes de `loadLibrary()`; o dart2js escreve a checagem (`ssa/builder.dart` 2374–2387).
3. **Regra.** Função, construtor ou inicializador de campo com acesso por prefixo adiado fica com o emissor direto. Esse emissor, e o nativo, seguem o acesso até o prefixo também através dos argumentos de tipo de uma classe (`p.Box<int>.named()`, JS314): os dois `deferred_access` paravam ali e não conferiam. Um local com o nome do prefixo também recusa: só perde a otimização.
4. **Lugares.** `js_ir` (o SSA é desligado por padrão) e, pela JS314, os três emissores: produção, desenvolvimento e nativo.
5. **Previsto.** Sem a chave, texto do programa igual, menos a checagem que faltava em `p.C<T>.nome()`; o relatório do SSA muda. A procura olha as expressões da unidade uma vez cada vez que a função passa à forma do SSA (também no relatório e no embutimento), só em biblioteca com importação adiada e só com o SSA ou o relatório ligado. Caso 768 igual com e sem SSA.
6. **Mesa.** Local que esconde o prefixo, `new p.C()`, campo estático, laço vazio, ramo não tomado, inicializador de construtor (`C() : x = p.value`, dentro do trecho do construtor).
7. **APIs.** `Library::imports` `{deferred, prefix}` e `Program::{library, unit, variable}` `model.rs` 951, 821, 972; `Ast::{expr, member, ty}` `frontend/src/ast.rs` 111, 126, 117; `refuse` `lower.rs` 46.
8. **Lista exata.** `lower.rs` `lower_function` (dois pontos) e `through_a_deferred_prefix` (nova); `lower/members.rs` `lower_field` (hoje só os testes de `js_ir` a chamam; a recusa fica pronta para quem usar); `emit_js_production/tests/ssa.rs`; `deferred_access` em `emit_js/src/deferred.rs` e em `emit_native/src/lower/deferred.rs`, um ramo cada (`ExprKind::TypeArguments` `frontend/src/ast.rs` 1056); caso `768`.

## JS265 (#329): constante lida através de um prefixo adiado
1. **Causa.** `world/src/constants.rs` 843–846 resolve `p.enabled` direto para o elemento e dobra o valor; `expr.rs` 790–798 escreve `true` e volta antes de `deferred_check` (822). O mundo também deixa de anotar a dependência da biblioteca adiada (`impact.rs` 2329–2337). Um segundo caminho: o getter trivial que a produção escreve no lugar da chamada (`accessor_inline.rs` `shape`, 400–412) aceita uma constante `static` sem olhar por onde ela é lida, e `inline_read` (960–977) escreve o valor. Não tem relação com o SSA.
2. **Oficial.** VM, dart2js 3.6.2 e 3.14.5: antes de `loadLibrary()`, erro; depois, o valor (`h7/l2/g.dart` e `h7/l2/k/`, saídas iguais). Conferido para os outros tipos: o dart2js 3.6.2 e o 3.14.5 dão erro para `const` e `final` de `bool`, `int`, `double`, `String`, lista, mapa, objeto, enum, record, símbolo, tipo e função.
3. **Regra.** Nada que passa por um prefixo adiado é constante para quem lê. No main, a leitura direta errava só com `bool`, o único valor que o emissor dobra por aí; o getter escrito no lugar errava com qualquer constante. A pergunta é a mesma para todos. Não vale para um nome local igual ao prefixo (`local.enabled`): continua a dobrar.
4. **Lugares.** Uma função de `BodyTypes`, lida pelo mundo (ramos mortos, dependências), pelo emissor (texto) e pelo embutidor de acessores. Só produção: o desenvolvimento e o nativo não dobram por ela.
5. **Previsto.** Caso 1072 igual à VM em O1 a O4, com e sem SSA. No main, 26 das 88 linhas erram, em O1, O2 e O4. O dart2js erra duas **depois** do carregamento (UP172), e por isso o caso segue a VM. Um `if (p.debug)` deixa de sumir do texto: o ramo fica vivo, com a checagem. Programa sem `deferred`: nada muda e nada custa (a pergunta para na lista de importações).
6. **Mesa.** `p.enabled` (`final` e `const`); `p.C.flag`, campo estático; `!p.enabled && x`; getter `=> true` da biblioteca; `p.record.$1`; prefixo igual a um parâmetro; `show`/`hide`; dois prefixos adiados da mesma biblioteca; `bool get flag => p.C.fixed` numa classe, e o mesmo com `int`, `String` e valor de enum (o getter deixa de ser escrito no lugar e continua a ser chamado, com a checagem dentro); a própria biblioteca adiada lê `enabled` sem prefixo e continua a dobrar.
7. **APIs.** `UnitBodyTypes::get_resolved` `resolved.rs` 477; `BodyTypes::units` `resolved.rs` 506; `WorldInput::{program, bodies}` `world/src/lib.rs` 229; `Ctx::{program, bodies}` `ctx.rs` 237; `shape`, `const_static` `accessor_inline.rs` 372, 297; `Library::imports`, `Import::{deferred, prefix}` `model.rs` 434; `Program::{unit, library}` `model.rs` 972, 951; `Resolved::{Local, Parameter}` `types/src/resolved.rs`.
8. **Lista exata.** `types/src/resolved.rs` `BodyTypes::through_deferred_prefix` (nova); `world/src/constants.rs`: um ramo; `accessor_inline.rs` `shape`: uma condição; caso `1072`; entrada UP172. Aplica depois da `js231`; são independentes.

## JS233 (#246): `FontFaceSet` em todo `EventTarget`
1. **Causa.** `polyfill` (`runtime.dart` 120; 122 na 3.14.5) usa `Object.getPrototypeOf(document.fonts).constructor`. Sem a interface global, o construtor é o herdado, `EventTarget`.
2. **Oficial.** Defeito do dartdevc (UP134); o dart2js usa a etiqueta e acerta.
3. **Regra.** Se o construtor não é o desse protótipo, a classe vai para uma função nova com esse protótipo, e o protótipo ganha `constructor` próprio: o runtime acha as assinaturas por `obj.constructor` (`classes.dart` 137–145), e sem isso `fonts.status` por `dynamic` falhava.
4. **Lugares.** Os dois perfis, 3.6.2 e 3.14.5. Nativo não muda.
5. **Previsto.** Navegador com `FontFaceSet` global: nada muda.
6. **Mesa.** Página sem `document.fonts` (já era pulado), `speechSynthesis` por `dynamic`, `fonts.status` por `dynamic`.
7. **APIs.** `Object.defineProperty`, `Object.getPrototypeOf` (ECMAScript).
8. **Lista exata.** `sdk_patches.rs` uma entrada; `lib.rs` `patch_dart_sdk` uma troca; testes `native_classes_fonts.{dart,cjs}` em `native_classes.rs`. Se a JS240 for aprovada, a entrada de `PATCHES` sai e fica só a troca do desenvolvimento.

## Comum
- Nenhum muda `effects.tsv`, `ownership.tsv`, `production_levels.tsv` nem `selected_sdk_manifest.json`. Só a N264 e a JS314 chegam ao nativo.
- **Base.** Os dez diffs aplicam em ordem sobre o lote 5 v21 (`e55e3fe6236fd663489b50a06818d3b6be37eec4`), conferido num índice à parte; a árvore que sai é `d58626a469a2a10acddbe23198d93cd1f110fbd4` (com `lot6/docs.diff` por cima, `4cf12e802e6bb6f5c7d276c48e63dcd9f779acc7`). As linhas citadas são as de eb8cf7fec.
- **Bibliotecas.** As nove entradas novas de `PATCHES` acham o seu texto exatamente uma vez na 3.6.2 e uma vez na 3.14.5 (contado nos dois diretórios `lib`). As 26 entradas antigas que não casam na 3.14.5 têm a forma própria na série 3.14.5 (`js116-3-14.diff`). Falta um teste que olhe **todas** as entradas nas duas versões: é a JS261 (#324), à parte.
- **`--sdk-ddc` e `DARTFORGE_JSPROD_SDK=ddc`** usam o runtime pronto, sem nenhuma das correções de `PATCHES`, antigas ou novas. É um caminho de diagnóstico; não piora.
- **`fresh_list_sdk_sources.rs`** confere a fonte desfazendo as trocas: as novas têm textos de saída diferentes entre si e voltam ao original.
- `--legacy-browsers`: as trocas passam pelo mesmo rebaixamento de sintaxe; a única sintaxe nova é `f(...args)`, da mesma edição (2015) que as classes que o arquivo já usa.

## 9. Discussão
### Primeira revisão (`lote6.astra63.v1.md`, `lote6.sonnet.v1.md`)

| Objeção | Resposta |
|---|---|
| N264: o getter de instância já é chamado | Aceita. A causa foi reescrita com os dois erros; o diff já tratava os dois separados |
| N264: nomes em fechamentos, tuplas genéricas | O ramo usa as mesmas funções de leitura que `E.g(x)`; 992 cobre fechamento e getter genérico |
| JS236 A e B: variável mudada pelo argumento ou pelo getter | Aceita. Era erro antigo da JS198, confirmado em nove linhas contra a VM. Corrigido na JS255, no mesmo lote |
| JS236: `g()` sem argumento passa a `$this.g()` | Aceita no previsto. É o resultado do dart2js (medido, sete formas) |
| JS236: record e `ExtThisMember` | Recusada: campo de record é imutável, a ordem não se vê |
| JS216: regra ampla demais, campo com função sem assinatura | O diff já comparava com a função herdada; o texto da regra estava errado. Corrigido; o teste `realm` tem o record e o campo com função crua |
| JS216: caminho quente | Aceita. O texto agora diz o custo; a medida será refeita |
| JS216: poda das assinaturas vira requisito | Não: sem assinatura só é recusada a função que é a do JavaScript, nunca um membro da classe |
| JS216 D: `--sdk-ddc` | Registrado em "Comum" |
| JS215: `Promise.resolve` | O diff mantém a seta; a regra agora diz |
| JS215 E: função de outra página | Aceita. `typeof` no lugar de `instanceof`, teste novo `legacy_interop_realm` |
| JS215: outras formas de chamada, bibliotecas fora da lista | Formas na mesa e no teste `receivers`. `dart:html` e `dart:js_interop`: comportamento de hoje, sem perda |
| JS215: o programa sem as bibliotecas não muda | Aceita em parte: o runtime muda de `instanceof` para `typeof`. O embutidor escreve `(0, o.m)(…)` só onde um parâmetro chamado recebe um membro; isso independe da biblioteca e só acrescenta 3 bytes nesse lugar |
| JS217: `applyAllExtensions`, `_objectType`, cache negativo, `html` com duas trocas | Respondidas na mesa; o diff já cobre `_objectType` (`more`) e a soma com a troca da superclasse, com teste |
| JS217: o desenvolvimento muda sem biblioteca web | Aceita; previsto corrigido |
| JS231: a perda é na descida, não ao embutir | Aceita; causa corrigida |
| JS231: construtores e campos | O diff já cobria construtores; `lower_field` ganhou a mesma recusa |
| JS231: operação própria de checagem no SSA | Recusada agora: o SSA é desligado por padrão e a recusa é correta. Fica para o dono do SSA |
| JS233 F: leitura por `dynamic` | Aceita. `constructor` próprio nos dois perfis; o teste imprime `status` por `dynamic` |
| Teste que confere as trocas e CRLF | Aceita: a afirmação era falsa. JS261 |

### Segunda revisão (`lote6.astra63.v2.md`, `lote6.sonnet.v2.md`)
Cada contraexemplo sobre o comportamento de hoje foi rodado na VM 3.6.2 e 3.14.5, no dart2js das duas e no main, antes da resposta. Os que falam só do código novo (JS217 A, JS215 F, a fusão) foram seguidos no texto do diff, porque nada pode ser compilado.

| Objeção | Resposta |
|---|---|
| N264: campo estático da extensão; linhas da chamada qualificada | Aceitas. Textos corrigidos; o diff não muda |
| JS236 D: getter com tipo `T extends void Function(int)` | Aceita, confirmada (`h7/l2/dd.dart`: VM e dart2js iguais, main errado em O1, O2 e O4). É a JS266 |
| JS216 B: record com `valueOf` que guarda a função de `Object.prototype` | Aceita. A regra agora pergunta **quem declara** o nome, não só que função é |
| JS216 C: função do JavaScript com `caller` próprio | Aceita, confirmada no main (42). A guarda só vale para função do Dart; teste em `legacy_interop_realm` |
| JS216 (sonnet a): `l.push(2)`, `s.charAt(0)`, `n.toFixed(2)` | Recusada com programa: `h7/objs/o.dart` dá `NoSuchMethodError` no main, como na VM e no dart2js |
| JS216 (sonnet c): leitura de `f.apply` e `f.caller` | Recusada com o mesmo programa: a leitura por `dload` já acerta; só as chamadas e `toLocaleString` erram |
| JS215 E: `(o.m).call()` | Aceita. `is_member_reference` vê através dos parênteses |
| JS215 F: marcador de campo final | Aceita. O marcador é uma referência |
| JS215: variável local fundida, função identidade embutida | Aceitas. `fused_return`, resultado chamado, testes de unidade |
| JS215: o desenvolvimento muda | Aceita. `called_value` e a troca do `this` só em produção |
| JS215 (sonnet b): `e.toggleAttribute('hidden')` por `dynamic` | O exemplo já dá `NoSuchMethodError` no main (a busca usa o símbolo). O ponto geral foi aceito: só objeto do Dart deixa de ser passado |
| JS217 A: `new Number(42)` por `dynamic` com recursão sem fim | Aceita. O atalho exige todas as chaves; teste `native_classes` |
| JS231 G: `bool` adiado dobrado antes da checagem | Aceita, confirmada sem SSA (`h7/l2/g.dart`). É a JS265 |
| JS231: custo da procura | Aceita no texto: uma passada por função, só com importação adiada e SSA ligado (desligado por padrão). Guardar os lugares por unidade fica para quando o SSA for o padrão |
| JS231 (sonnet): construtor sintético, inicializador de campo | O SSA só emite corpo de função (`module.rs` 1535, 1592); o construtor e os campos são do emissor direto, que escreve a checagem. O `ok` do relatório para um construtor não muda o texto |
| JS255 H: nome escrito em outro método | Aceita. A pergunta é por membro |
| O teste do SSA compara só as nossas duas saídas | O caso 768 está no `corpus/js`, que compara com a VM em todos os níveis; `tests/ssa.rs` só garante que ligar o SSA não muda nada |
| CRLF na volta | É a JS261 |
| Custos abaixo de 1 ns, tempo da JS255 | Aceita: são hipóteses até a medida da fase 6. A única medida feita é a da JS215 com JS211 |
| Desenho: marcar a referência em `Js` em vez de olhar o texto | Recusada agora: três dos quatro lugares montam texto depois que `Js` acabou (máquina de estados, embutidor, marcador). Uma pergunta só, que erra para o lado que não muda o resultado |

### Revisões da ficha JS211 (`target/tmp-hunt/fichas/JS211.{astra63,sonnet}.md`)

| Objeção | Resposta |
|---|---|
| D está mal explicada: `f()` não passa pelo marcador | Aceita. A mesa usa `_f.call()` |
| A mudança do SSA já está no diff | Aceita; repetição retirada |
| 2.1 `(h.f).call()`; 2.2 `final v = h.f; return v()`; 2.3 `pick(f)()` com `prefer-inline` | Aceitas. As três estão no caso 1011 (`call`, `stored`, `picked`) |
| 2.4 `object.f()` com `object` global do JavaScript, em `-O4` | Aceita, confirmada (`h7/l2/recv.dart`: o main dá `false`, o dart2js `true`). `on_object` vem primeiro; três linhas novas em `legacy_interop_receivers` |
| 2.5 o desenvolvimento muda | Aceita |
| 2.6 e sonnet b: programa sem interop muda no `(h.f)(1)` | Aceita no previsto: esse texto já é o do main; o que muda é poder embutir |
| 2.7 e sonnet: `h.f(change(h))` lê o campo depois | Aceita; a mesa foi corrigida |
| `dart:html` fora da lista | Aceita: `has_web_library` conta |
| Sonnet c: `final h = b.h; return h.f();` deixa de ser embutida | Aceita. `first_evaluated` olha dentro de `(0, e)` |
| O minificador pode desfazer `const t = o.f; t()` | Lido no `oxc`: ele não põe um membro no lugar de uma variável chamada |
| `+4 bytes` e decisões de embutir | Aceita: a conta está no previsto, e o efeito no embutidor é medido na fase 6 |
| `E` com argumentos nomeados no dart2js | Lá a chamada lança, porque só existe `call$N` posicional. No nosso, antes e depois, a função recebe um objeto com os nomes. Este lote não muda isso |

### Terceira revisão (`lote6.astra63.v3.md`, `lote6.sonnet.v3.md`)
Cada contraexemplo foi rodado na VM 3.6.2 e 3.14.5, no dart2js das duas e no main (`h7/l6r3/{b,c,d,e}`), menos o A, que fala do código novo e foi seguido no texto.

| Objeção | Resposta |
|---|---|
| A. JS216: `f.caller()` de uma função do JavaScript com `caller` próprio lança, porque a segunda guarda lê `Function.prototype.caller` | **Aceita.** O nosso próprio teste `legacy_interop_realm` ia falhar. `Function.prototype[nome]` não é mais lido para `caller` e `arguments`, nos dois perfis (conferido no Node: a leitura lança `TypeError`) |
| B. JS265: o getter que a produção escreve no lugar (`r.flag` com `=> p.Flags.enabled`) não pergunta pelo prefixo | **Aceita**, confirmada: no main, com `bool`, `int` e `String`, em O1, O2 e O4. A pergunta passou para `BodyTypes::through_deferred_prefix`, usada pelo mundo e por `accessor_inline::shape`; nove linhas novas no caso 1072 |
| O dart2js erra depois do carregamento em `if (p.enabled)` e `!p.enabled` | Achado meu, ao rodar o caso B: é a UP172. O caso 1072 ganhou a marca `prod-follows-vm` |
| C. JS215: a função externa destacada em duas bibliotecas deixa de ser um objeto só | **Aceita**, e já era errado no main com `@JS('Math.max')` e com função `static`. A seta fica agora na tabela única do programa que os construtores destacados já usam (`constant_tear_off`, JS111). Duas declarações da mesma função do JavaScript são dois objetos, como no dart2js |
| D. JS266: cadeia de mais de nove limites | Não vale nesta base: o lote 5 já levou `resolve_param_bound` a 100 voltas, e a inferência para em 64 (`members.rs` 1131). O main de hoje erra nesse programa (`h7/l6r3/d`) |
| E e sonnet: JS255 cria temporário para `1e21`, `C.max`, `C.flag` | Aceita. Um texto que é um literal fica no lugar, qualquer que seja a expressão |
| Sonnet: variável **declarada** num padrão conta como escrita | Aceita. Só a atribuição por padrão (`(a, b) = e`) conta. Nove programas com padrões rodados (`h7/l6r3/e`): a única forma que muda a variável é essa, e ela erra no main. Estão no caso 1028 |
| JS215: a mensagem do erro de argumentos de tipo mostra `undefined` no lugar do objeto | Aceita. O objeto só é trocado no `apply` |
| JS216: o campo do record é lido antes da pergunta | Aceita. Pergunta primeiro, lê depois, nos dois perfis |
| JS217: uma classe sem construtor registrada antes da de cima | Aceita por segurança: hoje a classe de cima é sempre registrada antes, porque a definição da de baixo precisa dela. `share` guarda também a classe que ainda não tem construtor |
| JS217: a falta de qualquer construtor muda também `EventTarget` | É assim de propósito: é a base do que um navegador acrescenta. O texto da regra dizia menos |
| CRLF na volta de `reverse_and_roundtrip` | Aceita. A volta troca os fins de linha como a ida |
| JS231: o relatório do SSA e a repetição também fazem a procura | Aceita no texto |
| JS231 e JS265 são comparadas só entre as nossas saídas | Os casos 768 e 1072 estão no `corpus/js`, que compara com a VM em todos os níveis |
| JS233: o teste não chama `getVoices` | Aceita. Uma linha nova, com a saída conferida nos dois dart2js |
| N264: a linha de `docs/PENDENCIAS.md` fala de campo `static`, e o caso 993 não está todo certo no main | Aceita. Texto corrigido |
| JS215: "nunca recebe `this`" | O texto da regra diz agora o que é: a função é chamada sem objeto. Uma função frouxa do JavaScript vê então o global, como no dart2js |
| Sonnet: falta a checagem de covariância em `f(1.5)` dentro de uma extensão sobre `A<num>` | Confirmada, e `this.f(1.5)` também erra no main em O1 e O2. É anterior a este lote e tem outra causa (`contravariant_read_check` toma o `this` da extensão pelo da classe): é a JS296, com especificação própria |
| Desenho: o acesso adiado como parte do elemento resolvido | Recusada agora: mudaria a inferência e todos os que leem `Resolved`. Uma pergunta só, no mesmo lugar dos dados, serve aos três leitores |

### Quarta revisão (`lote6.astra63.v4.md`, `lote6.sonnet.v4.md`)
Cada contraexemplo foi rodado na VM 3.6.2 e 3.14.5, no dart2js das duas, no main e, quando existe lá, no nativo (`h7/l6r3/r4`). As correções do runtime foram também postas à mão no JavaScript que o main gera (`r4/hand.py`), e os programas rodados assim: o caso 767 fica igual à VM em O1 e O2, os programas A, E e da lista dão o resultado do dart2js, e `legacy_interop_receivers` só difere nas linhas que dependem do emissor.

| Objeção | Resposta |
|---|---|
| A. JS216: a pergunta lê `Object.prototype[nome]`, e um getter posto ali roda | **Aceita.** Nada desses dois protótipos é lido agora: `nome in Object.prototype`, o passeio pelos protótipos e o descritor da propriedade. Cai também a exceção para `caller` e `arguments`, que só existia por causa da leitura. A pergunta só é feita a uma função sem assinatura; uma função do Dart guardada num campo tem assinatura e não chega lá. Tempo no Node, com o texto posto à mão, sem diferença mensurável (um alvo 50 a 53 ns nas duas formas; função do JavaScript 31 a 34 ns). Essa medida não foi solo |
| Sonnet: `[f].first()` por `dynamic` ainda entrega a lista em `this` | **Aceita**, confirmada: main `true`, dart2js `false`. A condição conta também `Array.isArray(obj)`. O nome de um membro de lista é um símbolo, então a função achada veio sempre de um getter do Dart. Linha nova em `legacy_interop_receivers` |
| E. JS215: a função com uma propriedade `apply` própria não é chamada | **Aceita**, confirmada: main lança, dart2js dá 42. Sem `this`, a chamada é `f(...args)`, que não lê `apply`; vale também para `f(x)` com `f` dinâmico. Duas linhas novas no mesmo teste, iguais nos dois dart2js. Com o objeto cru do JavaScript o `apply` continua: ali o dart2js lança `NoSuchMethodError`, e o main fica como estava |
| C. JS231: `p.Box<int>.named()` não confere o prefixo no emissor direto | **Aceita**, confirmada em produção e no nativo: o objeto é criado antes de `loadLibrary()`. É a JS314 (#434). `deferred_access` passa a atravessar os argumentos de tipo, uma linha em cada emissor, e `through_deferred_prefix` (JS265) também. Quatro funções novas no caso 768. O destaque `p.Box<int>.named`, sem chamada, é recusado pelo CFE das duas versões (UP114), e não entra no caso |
| F. JS255: procura quadrática nas atribuições por padrão | **Aceita.** Os trechos são ordenados uma vez e a procura é binária. Um padrão só tem constantes dentro, então um trecho nunca contém outro |
| B. JS236 e N264: `g(x)` em que o valor do getter tem `call` de extensão, ou é um tipo de extensão com `call` | **Confirmada**, e maior do que o dito: `a.g(x)` erra igual, fora de extensão, na web e no nativo. Passa por outro caminho (`implicit_call_extension`, antes do código que estes diffs mudam), já errava no main e não muda aqui. Tem issue própria, JS315 (#435), e especificação própria depois. O texto de N264 e JS236 não promete esse caso |
| D. JS216: campo de record com `undefined` vira membro que falta | Não se confirma: `r.valueOf == null` e `r.other == null` dão `true` no dart2js e no main (`r4/d`). O valor chega ao record já como `null`, e o teste `value !== void 0` é o de hoje |
| JS217: a troca de `FileSystem.root` não casa nos runtimes 3.13.4 e 3.13.5 | São diretórios locais fora do repositório (`git ls-files runtime/ddc` é vazio). A falta calada de uma troca no desenvolvimento é anterior; o aviso para a produção é a JS261 |
| Em desenvolvimento, duas declarações de topo da mesma função são um objeto só | É o que o dartdevc faz (`types.dart` 162–191), e por isso fica. A regra da tabela vale para a produção e para as que têm caminho com ponto |
| `DARTFORGE_JSPROD_SDK_PATCHES=0` mistura as duas formas | É uma chave de diagnóstico, como `--sdk-ddc`; está dito em "Comum" |
| JS215: há um terceiro texto que muda sem interop, `((await r).f)(x)` | Aceita no texto: a máquina de estados mantém agora o `0` que o emissor escreveu. Com `f` uma função do Dart o resultado é o mesmo |
| JS215: são cinco bytes, não quatro | Aceita: cinco sem encurtar espaços, quatro depois |
| JS266 depende do lote 5 | Está em "Base": estes diffs entram sobre o lote 5 v21, que já tem o limite de 100 |
| JS265: "não custa nada" sem `deferred` | O texto já dizia que a pergunta para na lista de importações; é um passeio por essa lista |
| Desenho: usar `behind_deferred_prefix` da avaliação de constantes | O laço é agora o mesmo. Juntar as duas pediria levar a avaliação de constantes do tipador ao emissor; fica como está |
| Desenho: um auxiliar para as duas formas de N264 | Opcional para o revisor; a JS315 mexe nesses dois lugares e é onde ele cabe |

### Leitura do coordenador e segunda leitura curta (`h7/l6r3/ask/a.md`)
| Ponto | Resposta |
|---|---|
| JS255: a variável de um `for` é sempre escrita, e `s += h.f(i)` ganhava um temporário no laço quente | **Aceita.** Com a regra antiga isso acontecia. A regra agora pergunta **quem** escreve (seção da JS255, ponto 3): a variável que só o corpo da própria função escreve fica no lugar, e esse laço sai com o texto de hoje. Casos novos no 1028: laço, `late` cujo valor escreve a variável, função que se chama de novo por dentro do getter, parâmetro escrito numa função anônima. VM e dart2js das duas versões iguais; o main erra neles |
| JS255: medir a forma nova contra a atual e os dois dart2js, em node e Chrome, sozinho na fila | Programa `h7/l6r3/keep/b.dart` (campo com função, getter, objeto com `call`; 1 e 4 destinos; O1 e O4), com o temporário posto à mão em `hoist.py`. Não muda a decisão, porque o laço não tem mais o temporário; diz quanto custa quando ele é necessário. O resultado entra aqui quando a fila rodar. |
| A mesma medida mostrou outra lentidão | Uma chamada de valor de função que recebe de duas a quatro funções de textos diferentes custa 4 a 6 ns aqui e 1 a 2,4 no dart2js, com ou sem esta mudança. É a JS327 (#445), aberta agora; não é deste lote |
| JS216: a troca de `caller` e `arguments` não achava o texto na saída do main | Era o meu roteiro que procurava outra forma (`!(obj == null) ? (obj[symbol]) : null`). Corrigido, e exercitada: no main, `o.caller(1)` e `o.arguments(1)` de uma função do Dart dão o erro `TypeError: 'caller', 'callee', and 'arguments' properties may not be accessed…`; com a troca, `NoSuchMethodError`, como na VM e nos dois dart2js. Como os dois erros são `NoSuchMethodError` para o `on`, o caso 767 não via a diferença: agora ele confere o texto. Com todas as trocas postas à mão, o caso 767 fica igual à VM em O1 e O2 (no main, 15 linhas erradas) |
| Segunda leitura, sonnet: `1.valueOf()`, `'a'.valueOf()` e `true.valueOf()` acham o de `Number.prototype` | Não se confirma: o caso 767 tem essas linhas para `int`, `double`, `bool`, `String` e lista, e com as trocas postas à mão o resultado é o da VM. Nesses valores o nome passa por `dartx` (`_canonicalMember`), não acha membro e nunca chega à leitura da propriedade |
| Segunda leitura, sonnet: JS215, JS231 com JS314 e JS255 | Nada achado |

## 10. Código do compilador

### n264
```diff
diff --git a/crates/emit_native/src/lower/calls.rs b/crates/emit_native/src/lower/calls.rs
index b1e184527..f10108f25 100644
--- a/crates/emit_native/src/lower/calls.rs
+++ b/crates/emit_native/src/lower/calls.rs
@@ -141,12 +141,31 @@ impl<'a, 'c> FnBuilder<'a, 'c> {
             // Top-level function, implicit member (`m()` = `this.m()`) or
             // static: through the resolved element of the target.
             if let Some(Resolved::ExtensionMember { member, .. }) = resolved {
-                let evaluated = self.evaluate_args(ast, &arguments.args);
+                let f = &self.ctx.program.functions[member.0 as usize];
+                let static_ = f.static_;
+                let method = f.kind == dartforge_elements::model::FunctionKind::Function
+                    && f.variable.is_none();
+                // A static getter or field of the extension: its value is read
+                // before the arguments, then called.
+                if static_ && !method {
+                    let v = self.read_static_member(MemberRef::Function(member), expr.span);
+                    let evaluated = self.evaluate_args(ast, &arguments.args);
+                    return self.call_function_value(v, &evaluated);
+                }
                 let this = self
                     .this_param
                     .clone()
                     .unwrap_or(Operand::Constant(Constant::Null));
                 let receiver = self.implicit_receiver();
+                // An instance getter, as in `this.g(…)` ([`Self::call_extension_member`]).
+                if !method {
+                    self.extension_access = Some(ExtensionSite::Expression(*target));
+                    let v = self.read_extension(this, member.0 as usize, receiver, expr.span);
+                    self.extension_access = None;
+                    let evaluated = self.evaluate_args(ast, &arguments.args);
+                    return self.call_function_value(v, &evaluated);
+                }
+                let evaluated = self.evaluate_args(ast, &arguments.args);
                 self.extension_access = Some(ExtensionSite::Expression(*target));
                 return self.call_extension(
                     this,
```

### js236
```diff
diff --git a/crates/emit_js/src/call.rs b/crates/emit_js/src/call.rs
index cf9c52964..be69f1147 100644
--- a/crates/emit_js/src/call.rs
+++ b/crates/emit_js/src/call.rs
@@ -1118,14 +1118,20 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                     }
                     _ => {
                         // Getter/field returning a function. On an instance
-                        // (`a.m(arg)`, `m(arg)` with implicit `this`) the VM
-                        // evaluates the arguments before reading the member;
+                        // (`a.m(arg)`, `m(arg)` with implicit `this`, also the
+                        // one of an extension) the VM evaluates the arguments
+                        // before reading the member;
                         // `super`, statics and top-level getters read it first.
                         let explicit = !is_super
                             && (implicit_this.is_some()
-                                || node.is_some_and(|n| {
-                                    matches!(&self.expr(n).kind, ExprKind::Property { target, .. }
-                                        if !matches!(self.expr(*target).kind, ExprKind::Super))
+                                || node.is_some_and(|n| match &self.expr(n).kind {
+                                    ExprKind::Property { target, .. } => {
+                                        !matches!(self.expr(*target).kind, ExprKind::Super)
+                                    }
+                                    // Only a member of the extended type comes here
+                                    // with its name alone: a static getter, one of a
+                                    // library and one of the extension do not.
+                                    kind => matches!(kind, ExprKind::Identifier(_)),
                                 }));
                         // A promoted private field (`if (_a is B) _a(x)`): the
                         // type the common inference gave the read.
```

### js266
```diff
diff --git a/crates/emit_js/src/call.rs b/crates/emit_js/src/call.rs
index be69f1147..eb693643a 100644
--- a/crates/emit_js/src/call.rs
+++ b/crates/emit_js/src/call.rs
@@ -1145,8 +1145,17 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                             }
                             _ => mty,
                         };
+                        // `T get f` is called as what its bound is.
+                        let member = mty;
+                        let bound;
+                        let mty = if matches!(member, Ty::Param { .. }) {
+                            bound = self.ctx.resolve_param_bound(&member);
+                            &bound
+                        } else {
+                            &member
+                        };
                         let dynamic_call = mty.is_dynamic()
-                            || matches!(&mty, Ty::Iface { class, .. } if Some(*class) == self.ctx.function_);
+                            || matches!(mty, Ty::Iface { class, .. } if Some(*class) == self.ctx.function_);
                         let typed_call = matches!(
                             mty,
                             Ty::Fn {
@@ -1167,20 +1176,20 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                         }
                         // An object of a class with a `call` method: the text
                         // that reads the method, and its type.
-                        let callable = match &mty {
+                        let callable = match mty {
                             Ty::Iface {
                                 class,
                                 nullable: false,
                                 ..
                             } if Some(*class) != self.ctx.function_ => self
                                 .ctx
-                                .lookup_member(&mty, "call", false, self.lib)
+                                .lookup_member(mty, "call", false, self.lib)
                                 .filter(|m| {
                                     matches!(m.kind, MemberKind::Method(_))
                                         && !self.ctx.is_js_member_kind(&m.kind)
                                 })
                                 .map(|m| {
-                                    let access = self.member_access(&mty, "call", false);
+                                    let access = self.member_access(mty, "call", false);
                                     (access, self.ctx.member_ty(&m))
                                 }),
                             _ => None,
@@ -1191,7 +1200,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                         {
                             let signature = match &callable {
                                 Some((_, call)) => Some(call),
-                                None => typed_call.then_some(&mty),
+                                None => typed_call.then_some(mty),
                             };
                             let (targs, args, named, ret) = if let Some(signature) = signature {
                                 let (args, ret, targs) =
@@ -1241,7 +1250,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                                         &self.expr(node).kind
                                 {
                                     getter = self.contravariant_read_check(
-                                        getter, *r, recv_ty, name, &mty, false,
+                                        getter, *r, recv_ty, name, &member, false,
                                     );
                                 }
                                 let call = if signature.is_some() || on_receiver {
@@ -1275,10 +1284,11 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                             && let ExprKind::Property { target: r, .. } = &self.expr(node).kind
                             && !matches!(self.expr(*r).kind, ExprKind::Super)
                         {
-                            getter = self
-                                .contravariant_read_check(getter, *r, recv_ty, name, &mty, false);
+                            getter = self.contravariant_read_check(
+                                getter, *r, recv_ty, name, &member, false,
+                            );
                         }
-                        self.emit_fn_value_call(&getter, &mty, arguments, expected)
+                        self.emit_fn_value_call(&getter, mty, arguments, expected)
                     }
                 }
             }
```

### js216
```diff
diff --git a/crates/emit_js/src/lib.rs b/crates/emit_js/src/lib.rs
index b98bb8846..19edd1952 100644
--- a/crates/emit_js/src/lib.rs
+++ b/crates/emit_js/src/lib.rs
@@ -1411,6 +1411,8 @@ pub fn write_with_options(
 ///   a `NoSuchMethodError`, as in dart2js and DDC, which lower it so; a Dart
 ///   object keeps its member `call` (JS158; the production profile patches
 ///   `operations.dart`, `sdk_patches`);
+/// * a dynamic call of a name that only JavaScript gives to every object, like
+///   `valueOf`, finds no member of a Dart object, as in dart2js (JS216);
 /// * `Uri.base` throws where there is no `location`, as in the production profile;
 /// * an object of a host interface whose constructor is not a global, or of
 ///   another frame, gets its native class by its tag, as in dart2js (JS183);
@@ -1542,6 +1544,18 @@ pub fn patch_dart_sdk(text: &str) -> std::borrow::Cow<'_, str> {
             "  let ftype = dart.getMethodType(obj, symbol);\n",
             "  let ftype = dart.getMethodType(obj, symbol);\n  if (ftype == null && dart.isJsInterop(obj) && dart._nativeClassByTag(obj) != null) return dart.callMethod(obj, name, typeArgs, args, named, displayName);\n",
         ),
+        (
+            "  if (ftype == null) {\n    if (typeArgs != null) {\n",
+            "  if (ftype == null) {\n    if (obj !== void 0 && (displayName in Object.prototype || typeof obj == \"function\" && displayName in Function.prototype) && !dart.isJsInterop(obj) && ((o) => {\n      while (o !== null && !Object.prototype.hasOwnProperty.call(o, displayName)) o = Object.getPrototypeOf(o);\n      if (o !== Object.prototype && o !== Function.prototype) return false;\n      const member = Object.getOwnPropertyDescriptor(o, displayName);\n      return member.get !== void 0 || member.value === f;\n    })(obj)) return callNSM(\"Dynamic call of null.\");\n    if (typeArgs != null) {\n",
+        ),
+        (
+            "  let f = obj != null ? obj[symbol] : null;\n",
+            "  let f = obj == null || typeof obj == \"function\" && (symbol == \"caller\" || symbol == \"arguments\") && !dart.isJsInterop(obj) ? null : obj[symbol];\n",
+        ),
+        (
+            "      let value = obj[f];\n      if (value !== void 0) return value;",
+            "      let value = Object.prototype.hasOwnProperty.call(Object.getPrototypeOf(obj), f) ? obj[f] : void 0;\n      if (value !== void 0) return value;",
+        ),
         (
             "    if (!!dart.global.location) {\n      return dart.global.location.href;\n    }\n    return \"\";",
             "    return dart.global.location?.href ?? null;",
diff --git a/crates/emit_js/src/sdk_patches.rs b/crates/emit_js/src/sdk_patches.rs
index d9440fb8a..85290ff67 100644
--- a/crates/emit_js/src/sdk_patches.rs
+++ b/crates/emit_js/src/sdk_patches.rs
@@ -234,6 +234,51 @@ const PATCHES: &[(Option<&str>, &str, &str, &str)] = &[
         "      return (match == null) ? -1 : match.start;\n    }\n    var length = this.length;",
         "      return (match == null)\n          ? -1\n          : match.start < start\n              ? start\n              : match.start;\n    }\n    var length = this.length;",
     ),
+    // A dynamic call of a name that only JavaScript gives to every object or
+    // function (`valueOf`, `hasOwnProperty`, `bind`) finds no member of the Dart
+    // object, as in dart2js; the same for a dynamic read from a record, whose
+    // fields are getters of the class of its shape. It is asked only after the
+    // function has no signature, where no call of a Dart function gets, and a
+    // field that holds that very function of JavaScript is still a field.
+    // Nothing of those two prototypes is read, which could run a getter.
+    // The development profile has the same correction (`patch_dart_sdk`).
+    (
+        None,
+        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
+        "  if (ftype == null) {\n    // TODO(leafp): Allow JS objects to go through?\n",
+        r##"  if (ftype == null) {
+    if (JS<bool>('!', '''# !== void 0 && (# in Object.prototype ||
+            typeof # == "function" && # in Function.prototype)''',
+            obj, displayName, obj, displayName) &&
+        !isJsInterop(obj) &&
+        JS<bool>('!', '''((o) => {
+          while (o !== null && !Object.prototype.hasOwnProperty.call(o, #)) o = Object.getPrototypeOf(o);
+          if (o !== Object.prototype && o !== Function.prototype) return false;
+          const member = Object.getOwnPropertyDescriptor(o, #);
+          return member.get !== void 0 || member.value === #;
+        })(#)''', displayName, displayName, f, obj)) {
+      return callNSM('Dynamic call of null.');
+    }
+"##,
+    ),
+    // Two names of the functions of Dart throw when they are read.
+    (
+        None,
+        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
+        "  var f = obj != null ? JS('', '#[#]', obj, symbol) : null;\n",
+        r##"  var f = JS<bool>('!', '# == null || typeof # == "function" && (# == "caller" || # == "arguments")',
+              obj, obj, symbol, symbol) &&
+          (obj == null || !isJsInterop(obj))
+      ? null
+      : JS('', '#[#]', obj, symbol);
+"##,
+    ),
+    (
+        None,
+        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
+        "      var value = JS('', '#.#', obj, f);\n",
+        "      var value = JS('', 'Object.prototype.hasOwnProperty.call(Object.getPrototypeOf(#), #) ? #[#] : void 0', obj, f, obj, f);\n",
+    ),
     // `dart:developer` in production, as in the `developer_patch.dart` of
     // dart2js (3.6.2 and 3.14.5): `inspect` and `log` print nothing, an
     // extension is registered without a debugger attached (twice is an error),
```

### js215
```diff
diff --git a/crates/elements/src/model.rs b/crates/elements/src/model.rs
index dc0486ff7..a50a28c27 100644
--- a/crates/elements/src/model.rs
+++ b/crates/elements/src/model.rs
@@ -939,6 +939,29 @@ impl Program {
             )
         })
     }
+    /// Whether a value of a Dart function type can be a plain function of
+    /// JavaScript: a library of the program imports one of those of JavaScript
+    /// interop, or the program has the browser's, whose objects give any value
+    /// of JavaScript to a `dynamic` read. A cast to a function type accepts such
+    /// a function, so the types do not tell.
+    pub fn has_javascript_functions(&self) -> bool {
+        let interop = |library: LibraryId| {
+            matches!(
+                self.library(library).uri.as_str(),
+                "dart:_js_annotations"
+                    | "dart:js_util"
+                    | "dart:js"
+                    | "dart:js_interop"
+                    | "dart:js_interop_unsafe"
+            )
+        };
+        self.has_web_library()
+            || self.libraries.iter().any(|library| {
+                !library.is_sdk
+                    && (library.imports.iter().any(|i| interop(i.library))
+                        || library.exports.iter().any(|e| interop(e.library)))
+            })
+    }
     pub fn library(&self, id: LibraryId) -> &Library {
         &self.libraries[id.0 as usize]
     }
diff --git a/crates/emit_js/src/async_machine.rs b/crates/emit_js/src/async_machine.rs
index d176125e9..8b510c4da 100644
--- a/crates/emit_js/src/async_machine.rs
+++ b/crates/emit_js/src/async_machine.rs
@@ -1433,12 +1433,18 @@ impl Lower<'_> {
                         return Err("callee with yield");
                     }
                     _ => {
-                        // As written: `(0, o.f)(…)` stays in parentheses.
+                        // As written: `(0, o.f)(…)` stays in parentheses. With a
+                        // `yield` in `o` only the value of the sequence comes
+                        // back, `t$res.f`, which would be called on its object.
                         let mut items = vec![&c.callee];
                         items.extend(args.iter().copied());
                         let mut v = self.in_order(&items)?;
                         let f = v.remove(0);
-                        (paren(&f), v)
+                        if crate::js::is_member_reference(&f) {
+                            (format!("(0, {f})"), v)
+                        } else {
+                            (paren(&f), v)
+                        }
                     }
                 };
                 format!("{head}({})", join_args(&values, &spread))
diff --git a/crates/emit_js/src/call.rs b/crates/emit_js/src/call.rs
index eb693643a..4c7b05ef8 100644
--- a/crates/emit_js/src/call.rs
+++ b/crates/emit_js/src/call.rs
@@ -316,6 +316,21 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         }
     }
 
+    /// Production: `f`, a function value about to be called. Read from a member
+    /// of a Dart object, a list or a library it must not get that object as
+    /// `this` where it may be a plain function of JavaScript, as in dart2js.
+    pub(crate) fn called_value(&self, f: Js) -> Js {
+        if self.ctx.javascript_functions
+            && self.ctx.production()
+            && f.prec == P_PRIMARY
+            && js::is_member_reference(&f.code)
+        {
+            Js::prim(format!("(0, {})", f.code))
+        } else {
+            f
+        }
+    }
+
     /// Call of a function value.
     pub fn emit_fn_value_call(
         &mut self,
@@ -323,6 +338,19 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         fty: &Ty,
         arguments: &ast::Arguments,
         expected: Option<&Ty>,
+    ) -> (Js, Ty) {
+        self.emit_fn_value_call_on(f, fty, arguments, expected, false)
+    }
+
+    /// [`Self::emit_fn_value_call`]; with `on_object`, `f` is the member of a
+    /// JavaScript object, which is called on that object.
+    fn emit_fn_value_call_on(
+        &mut self,
+        f: &Js,
+        fty: &Ty,
+        arguments: &ast::Arguments,
+        expected: Option<&Ty>,
+        on_object: bool,
     ) -> (Js, Ty) {
         match fty {
             Ty::Fn {
@@ -337,7 +365,12 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                 // `await`. In a state machine, `o.f(…)` is the call of a
                 // method, which is read after it; `(0, o.f)(…)` is the call of
                 // a value.
-                let callee = if f.code.starts_with("dart.global.") {
+                let callee = if on_object {
+                    // Before the two rules that take the object away: it may be
+                    // a global (`dart.global.o.f`), and with an `await` this is
+                    // the call of a method, which keeps it.
+                    f.at(P_PRIMARY).into_owned()
+                } else if f.code.starts_with("dart.global.") {
                     self.without_receiver(f.clone()).at(P_PRIMARY).into_owned()
                 } else if self.ctx.production()
                     && args.contains("yield")
@@ -345,7 +378,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                 {
                     format!("(0, {})", f.at(P_ASSIGN))
                 } else {
-                    f.at(P_PRIMARY).into_owned()
+                    self.called_value(f.clone()).at(P_PRIMARY).into_owned()
                 };
                 (Js::prim(format!("{callee}({args})")), ret)
             }
@@ -1257,6 +1290,9 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                                     let mut all = targs;
                                     all.extend(args);
                                     let access = callable.as_ref().map_or("", |(a, _)| a);
+                                    if access.is_empty() && !self.ctx.is_js_member_kind(&m.kind) {
+                                        getter = self.called_value(getter);
+                                    }
                                     format!("{}{access}({})", getter.at(P_PRIMARY), all.join(", "))
                                 } else {
                                     let named = named.map(|n| format!(", {n}")).unwrap_or_default();
@@ -1288,7 +1324,8 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                                 getter, *r, recv_ty, name, &member, false,
                             );
                         }
-                        self.emit_fn_value_call(&getter, mty, arguments, expected)
+                        let on_object = self.ctx.is_js_member_kind(&m.kind);
+                        self.emit_fn_value_call_on(&getter, mty, arguments, expected, on_object)
                     }
                 }
             }
diff --git a/crates/emit_js/src/ctx.rs b/crates/emit_js/src/ctx.rs
index 93fa916c0..a39a3e35e 100644
--- a/crates/emit_js/src/ctx.rs
+++ b/crates/emit_js/src/ctx.rs
@@ -119,6 +119,9 @@ pub struct Facts {
     /// `dart:js_interop`: the `external` members of its extension types
     /// (`JSArray.from`, `JSArray`'s `[]`) are lowered as those of a program's.
     pub sdk_interop_lib: Option<LibraryId>,
+    /// A Dart function may be a plain one of JavaScript, which sees the `this`
+    /// it is called with ([`Program::has_javascript_functions`]).
+    pub javascript_functions: bool,
     /// Some interop class of the program, or renamed member of
     /// `dart:js_interop`: a member access has to look for the JS name.
     pub interop_names: bool,
@@ -795,6 +798,7 @@ impl<'a> Ctx<'a> {
         self.facts_mut().js_interop_vars = js_interop_vars;
         self.facts_mut().js_interop_libs = js_interop_libs;
         let sdk = self.sdk_interop_lib;
+        self.facts_mut().javascript_functions = self.program.has_javascript_functions();
         self.facts_mut().interop_names = (self.js_classes.keys())
             .any(|&c| Some(self.program.class(c).library) != sdk)
             || self.fn_js.keys().any(|&f| {
diff --git a/crates/emit_js/src/expr.rs b/crates/emit_js/src/expr.rs
index 743dc16da..32bc83af6 100644
--- a/crates/emit_js/src/expr.rs
+++ b/crates/emit_js/src/expr.rs
@@ -1605,7 +1605,8 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
     }
 
     /// The constant tear-off of the constructor `name` of the class or type
-    /// alias `declared` of `library`, made by `closure`: one object for the
+    /// alias `declared` of `library`, or of an external function of JavaScript
+    /// ([`Self::js_static_tearoff`]), made by `closure`: one object for the
     /// whole program ([`crate::module::TEAR_OFF_HELPER`]). Production writes the
     /// key as a hash, since the text of the names says nothing there. The
     /// closure has no free name of the function around it.
@@ -3744,15 +3745,31 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         }
     }
 
+    /// Tear-off of a method of a JavaScript object: the function itself in
+    /// production, as in dart2js, which checks neither its arguments nor its
+    /// result; the DDC's wrapper, which does, in development.
+    fn js_method_tearoff(&self, read: String, kind: &MemberKind) -> Js {
+        if self.ctx.production() {
+            return Js::prim(read);
+        }
+        let check = self.ctx.js_null_checkable(kind);
+        Js::prim(format!("dart.tearoffInterop({read}, {check})"))
+    }
+
     /// Calling through the path preserves the JS receiver and the actual arity.
+    /// The function is one object for the whole program, whatever library tears
+    /// it off ([`Self::constant_tear_off`]), and two declarations of the same
+    /// JavaScript function are two.
     fn js_static_tearoff(
-        &self,
+        &mut self,
         fid: dartforge_elements::model::FunctionElementId,
         path: &str,
     ) -> Js {
         let check = self.ctx.js_null_checkable(&MemberKind::Method(fid));
         let f = self.ctx.program.function(fid);
-        if f.class.is_none()
+        let production = self.ctx.production();
+        if !production
+            && f.class.is_none()
             && !self
                 .ctx
                 .js_libs
@@ -3767,12 +3784,19 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         {
             return Js::prim(format!("dart.tearoffInterop({path}, {check})"));
         }
-        self.m.note_const_record(self.lib);
-        let lib = self.lib_var(self.lib);
-        Js::prim(format!(
-            "{lib}.$C({}, () => dart.tearoffInterop((...args) => {path}(...args), {check}))",
-            js::string_literal(&format!("interop:{path}"))
-        ))
+        let mut closure = format!("(...args) => {path}(...args)");
+        if !production {
+            closure = format!("dart.tearoffInterop({closure}, {check})");
+        }
+        let owner = match (f.class, f.extension) {
+            (Some(c), _) => Some(self.ctx.program.class(c).name),
+            (None, Some(x)) => self.ctx.program.extension(x).name,
+            (None, None) => None,
+        };
+        let owner = owner.map_or("", |n| self.ctx.interner.resolve(n));
+        let declared = format!("{path} {owner}");
+        let name = self.ctx.interner.resolve(f.name);
+        self.constant_tear_off(f.library, &declared, name, &closure)
     }
 
     /// Tearoff of a static/top-level function: `dart.fn(f, rti)` or `dart.gFn`.
@@ -4047,13 +4071,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         if self.ctx.is_js_member_kind(&m.kind) {
             // Interop: direct property; `tearoffInterop` for methods.
             return match m.kind {
-                MemberKind::Method(_) => (
-                    Js::prim(format!(
-                        "dart.tearoffInterop({js}, {})",
-                        self.ctx.js_null_checkable(&m.kind)
-                    )),
-                    ty,
-                ),
+                MemberKind::Method(_) => (self.js_method_tearoff(js, &m.kind), ty),
                 _ => (self.js_null_check(Js::prim(js), &m.kind, &ty), ty),
             };
         }
@@ -4187,11 +4205,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                     ))
                 }
                 FunctionKind::Function => {
-                    let checkable = self.ctx.js_null_checkable(&MemberKind::Method(fid));
-                    Some((
-                        Js::prim(format!("dart.tearoffInterop({read}, {checkable})")),
-                        ty,
-                    ))
+                    Some((self.js_method_tearoff(read, &MemberKind::Method(fid)), ty))
                 }
                 _ => None,
             };
diff --git a/crates/emit_js/src/js.rs b/crates/emit_js/src/js.rs
index d0119eada..fb14f92de 100644
--- a/crates/emit_js/src/js.rs
+++ b/crates/emit_js/src/js.rs
@@ -76,6 +76,25 @@ impl Js {
     }
 }
 
+/// Whether the expression `code` is a reference to a member (`a.b`, `a[0]`,
+/// `((a.b))`): called as it is, it gives its object to the function as `this`.
+/// Besides a name, only a member in any number of parentheses is a reference,
+/// and a member ends with its name or with `]`. The placeholder of a final
+/// field of `this` (`crate::accessor_inline`) may become `this.f`. The answer
+/// may be yes for a value in parentheses that ends like a member.
+pub fn is_member_reference(code: &str) -> bool {
+    let mut code = code.trim();
+    if code.ends_with(')') {
+        // A call, or a value that is already separated from its object.
+        if !code.starts_with('(') || code.starts_with("(0, ") {
+            return false;
+        }
+        code = code.trim_end_matches([')', ' ']);
+    }
+    let name = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
+    code.ends_with([']', '\u{1}']) || code.trim_end_matches(name).ends_with(['.', '#'])
+}
+
 /// JS string literal from UTF-16 code units (lone surrogates become `\uXXXX`).
 pub fn string_literal_units(units: impl Iterator<Item = u16>) -> String {
     let mut out = String::with_capacity(16);
diff --git a/crates/emit_js/src/lib.rs b/crates/emit_js/src/lib.rs
index 19edd1952..a4152c890 100644
--- a/crates/emit_js/src/lib.rs
+++ b/crates/emit_js/src/lib.rs
@@ -1413,6 +1413,8 @@ pub fn write_with_options(
 ///   `operations.dart`, `sdk_patches`);
 /// * a dynamic call of a name that only JavaScript gives to every object, like
 ///   `valueOf`, finds no member of a Dart object, as in dart2js (JS216);
+/// * a function of JavaScript made in another page is a function, although it
+///   is not an `instanceof` the `Function` of this one (JS215);
 /// * `Uri.base` throws where there is no `location`, as in the production profile;
 /// * an object of a host interface whose constructor is not a global, or of
 ///   another frame, gets its native class by its tag, as in dart2js (JS183);
@@ -1552,6 +1554,10 @@ pub fn patch_dart_sdk(text: &str) -> std::borrow::Cow<'_, str> {
             "  let f = obj != null ? obj[symbol] : null;\n",
             "  let f = obj == null || typeof obj == \"function\" && (symbol == \"caller\" || symbol == \"arguments\") && !dart.isJsInterop(obj) ? null : obj[symbol];\n",
         ),
+        (
+            "  if (!(f instanceof Function)) {\n",
+            "  if (typeof f != \"function\") {\n",
+        ),
         (
             "      let value = obj[f];\n      if (value !== void 0) return value;",
             "      let value = Object.prototype.hasOwnProperty.call(Object.getPrototypeOf(obj), f) ? obj[f] : void 0;\n      if (value !== void 0) return value;",
diff --git a/crates/emit_js/src/module.rs b/crates/emit_js/src/module.rs
index a03a50463..584042b1c 100644
--- a/crates/emit_js/src/module.rs
+++ b/crates/emit_js/src/module.rs
@@ -945,7 +945,8 @@ pub(crate) const RECORD_CONSTANT_NAME: &str = "t$constRecord";
 
 /// The tear-off of a constructor that has no function of its own to be: the
 /// one of a generic class, of a named mixin application or of a type alias that
-/// is not a proper rename. `f` makes the closure on the first read of the key
+/// is not a proper rename. An external function of JavaScript that is torn off
+/// is here too (JS215). `f` makes the closure on the first read of the key
 /// `k`, which names the class or alias, its library and the constructor
 /// (`FnEmitter::constant_tear_off`). The table is one for the whole program, on
 /// `dart`: with one per library, the same constant written in two libraries was
diff --git a/crates/emit_js/src/own_sdk.rs b/crates/emit_js/src/own_sdk.rs
index d0ab249f9..9ec6407ca 100644
--- a/crates/emit_js/src/own_sdk.rs
+++ b/crates/emit_js/src/own_sdk.rs
@@ -2403,6 +2403,8 @@ pub fn emit_intrinsic(
                         .is_some_and(|f| f.named_source_table().is_some())
             } else if name == "WEB_PEERS" {
                 e.ctx.production() && e.ctx.program.has_web_library()
+            } else if name == "JAVASCRIPT_FUNCTIONS" {
+                e.ctx.javascript_functions
             } else {
                 SdkMode::flag(&name)?
             };
diff --git a/crates/emit_js/src/sdk_patches.rs b/crates/emit_js/src/sdk_patches.rs
index 85290ff67..b9cc4f75c 100644
--- a/crates/emit_js/src/sdk_patches.rs
+++ b/crates/emit_js/src/sdk_patches.rs
@@ -279,6 +279,36 @@ const PATCHES: &[(Option<&str>, &str, &str, &str)] = &[
         "      var value = JS('', '#.#', obj, f);\n",
         "      var value = JS('', 'Object.prototype.hasOwnProperty.call(Object.getPrototypeOf(#), #) ? #[#] : void 0', obj, f, obj, f);\n",
     ),
+    // A function of JavaScript may come from another page, whose `Function` is
+    // not this one. The development profile has the same correction.
+    (
+        None,
+        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
+        "  if (!JS<bool>('!', '# instanceof Function', f)) {\n",
+        "  if (!JS<bool>('!', 'typeof # == \"function\"', f)) {\n",
+    ),
+    // A dynamic call of a field of a Dart object, or of a getter of a list, that
+    // holds a function of JavaScript does not pass that object as `this`, as in
+    // dart2js. Only a program that may have such a function pays for it. The
+    // objects of JavaScript, the browser's among them, are still passed. A call
+    // without `this` does not read the property `apply`, which may be the
+    // function's own. In development the DDC's own call
+    // passes every object, like its typed one.
+    (
+        None,
+        "_internal/js_dev_runtime/private/ddc_runtime/operations.dart",
+        "    return JS('', '#.apply(#, #)', f, obj, args);\n  }\n\n  // Apply type arguments if needed.\n",
+        r##"    if (JS<bool>('!', '# === void 0', obj)) return JS('', '#(...#)', f, args);
+    if (JS_GET_FLAG('JAVASCRIPT_FUNCTIONS') &&
+        JS<bool>('!', '(# instanceof # || Array.isArray(#))', obj, JS_CLASS_REF(Object), obj)) {
+      return JS('', '#(...#)', f, args);
+    }
+    return JS('', '#.apply(#, #)', f, obj, args);
+  }
+
+  // Apply type arguments if needed.
+"##,
+    ),
     // `dart:developer` in production, as in the `developer_patch.dart` of
     // dart2js (3.6.2 and 3.14.5): `inspect` and `log` print nothing, an
     // extension is registered without a debugger attached (twice is an error),
diff --git a/crates/emit_js/src/ssa/generate.rs b/crates/emit_js/src/ssa/generate.rs
index b6b158e90..483280eaf 100644
--- a/crates/emit_js/src/ssa/generate.rs
+++ b/crates/emit_js/src/ssa/generate.rs
@@ -1160,9 +1160,19 @@ impl Generator<'_, '_, '_> {
             ) {
                 return refuse("ssa: call of a value");
             }
+            // `o.f(x)` of an object of JavaScript calls `f` on `o`, which the
+            // graph does not tell from `(o.f)(x)`.
+            if let Op::Getter(c) = self.g.op(node.inputs[0])
+                && let Some(getter) = self.g.calls[c.index()].callee.function()
+                && (ctx.is_js_member(getter)
+                    || (ctx.program.function(getter).class).is_some_and(|c| ctx.is_js_class(c)))
+            {
+                return refuse("ssa: call of a member of JavaScript");
+            }
             let mut texts = texts.into_iter();
             let f = texts.next().ok_or(Refusal("ssa: callee"))?;
             let args = self.arguments(call, texts);
+            let f = self.e.called_value(f);
             return Ok(Js::prim(format!("{}({args})", f.at(P_PRIMARY))));
         }
         let f = call.callee.function().ok_or(Refusal("ssa: callee"))?;
diff --git a/crates/emit_js_production/src/inline.rs b/crates/emit_js_production/src/inline.rs
index e98e02c1c..25d3e9c4e 100644
--- a/crates/emit_js_production/src/inline.rs
+++ b/crates/emit_js_production/src/inline.rs
@@ -284,6 +284,11 @@ impl Body<'_> {
                 true
             }
             Expression::ParenthesizedExpression(p) => self.expr(&p.expression),
+            // `(0, o.f)`: the value of `o.f`, to be called without `o`.
+            Expression::SequenceExpression(s) => match detached(s) {
+                Some(e) => self.expr(e),
+                None => false,
+            },
             Expression::ArrayExpression(a) => a.elements.iter().all(|x| match x {
                 ArrayExpressionElement::SpreadElement(_) | ArrayExpressionElement::Elision(_) => {
                     false
@@ -430,12 +435,33 @@ fn fused_return(source: &str, body: &FunctionBody<'_>) -> Option<String> {
     }
     let bs = b.span();
     let at = |x: u32| x as usize;
+    let text = &source[at(bs.start)..at(bs.end)];
+    let (start, end) = (
+        at(first.span.start - bs.start),
+        at(first.span.end - bs.start),
+    );
+    // `v()` has no receiver, and `(o.f)()` has.
+    let value = if is_callee(text, start, end) && is_member(a) {
+        "0, "
+    } else {
+        ""
+    };
     let a = &source[at(a.span().start)..at(a.span().end)];
-    Some(format!(
-        "{}({a}){}",
-        &source[at(bs.start)..at(first.span.start)],
-        &source[at(first.span.end)..at(bs.end)]
-    ))
+    Some(format!("{}({value}{a}){}", &text[..start], &text[end..]))
+}
+
+/// The value of `(0, e)`, the form that separates a function from its object.
+fn detached<'b, 'a>(s: &'b oxc_ast::ast::SequenceExpression<'a>) -> Option<&'b Expression<'a>> {
+    match &s.expressions[..] {
+        [Expression::NumericLiteral(_), e] => Some(e),
+        _ => None,
+    }
+}
+
+/// Whether `e`, in parentheses or not, is a member of an object.
+fn is_member(e: &Expression<'_>) -> bool {
+    let e = e.get_inner_expression();
+    e.is_member_expression() || matches!(e, Expression::ChainExpression(_))
 }
 
 /// The leftmost leaf `e` evaluates first, when it is a name.
@@ -443,6 +469,7 @@ fn first_evaluated<'b>(e: &'b Expression<'_>) -> Option<&'b oxc_ast::ast::Identi
     match e {
         Expression::Identifier(i) => Some(i),
         Expression::ParenthesizedExpression(p) => first_evaluated(&p.expression),
+        Expression::SequenceExpression(s) => first_evaluated(detached(s)?),
         Expression::StaticMemberExpression(m) => first_evaluated(&m.object),
         Expression::ComputedMemberExpression(m) => first_evaluated(&m.object),
         Expression::CallExpression(c) => first_evaluated(&c.callee),
@@ -910,6 +937,20 @@ impl<'a> Visit<'a> for Sites<'_> {
             self.covered = it.span.end;
             return;
         }
+        // `pick(o)()` with `pick(o)` inlined as `((o).f)`: the function that the
+        // call returned has no receiver.
+        if let Expression::CallExpression(c) = it.callee.get_inner_expression()
+            && c.span.start >= self.covered
+            && let Some(mut new) = self.inline(c, false)
+        {
+            if dartforge_emit_js::js::is_member_reference(&new) {
+                new = format!("(0, {new})");
+            }
+            self.edits.push((c.span.start, c.span.end, new));
+            self.covered = c.span.end;
+            self.visit_arguments(&it.arguments);
+            return;
+        }
         walk::walk_call_expression(self, it);
     }
 }
@@ -965,6 +1006,10 @@ impl Sites<'_> {
             out.push_str(&d.text[pos as usize..s as usize]);
             let a = args[k].span();
             out.push('(');
+            // `f(1)` of the parameter `f` has no receiver, and `(o.m)(1)` has.
+            if is_callee(&d.text, s as usize, e as usize) && is_member(args[k]) {
+                out.push_str("0, ");
+            }
             out.push_str(&self.source[a.start as usize..a.end as usize]);
             out.push(')');
             pos = e;
@@ -1012,6 +1057,16 @@ impl Sites<'_> {
     }
 }
 
+/// Whether the expression at `start..end` of `text`, in parentheses or not, is
+/// what a call calls (or the argument of a call whose result is called).
+fn is_callee(text: &str, start: usize, end: usize) -> bool {
+    let (mut before, mut after) = (text[..start].trim_end(), text[end..].trim_start());
+    while let (Some(b), Some(a)) = (before.strip_suffix('('), after.strip_prefix(')')) {
+        (before, after) = (b.trim_end(), a.trim_start());
+    }
+    after.starts_with('(')
+}
+
 /// Applies `edits` (sorted, not overlapping) to `source`.
 fn rewrite(source: &str, mut edits: Vec<(u32, u32, String)>) -> String {
     edits.sort_by_key(|e| e.0);
@@ -1338,6 +1393,26 @@ mod tests {
         assert!(out.contains("h(f(x))"), "{out}");
     }
 
+    #[test]
+    fn a_called_parameter_has_no_receiver() {
+        let src = wrap("f = function(a, b) { return a(b); };\nh(f(x.m, 1));\nh(f(x, 1));");
+        let out = apply(&src).unwrap();
+        assert!(out.contains("h(((0, x.m)((1))))"), "{out}");
+        assert!(out.contains("h(((x)((1))))"), "{out}");
+    }
+
+    #[test]
+    fn a_called_result_has_no_receiver() {
+        let src = wrap(
+            "f = function(a) { return a.m; };\ng = function(a) { return (0, a.m)(2); };\nk = function(a) { let v = a.m; return v(); };\nh(f(x)(1));\nh(g(x));\nh(k(x));\nh(f(x));",
+        );
+        let out = apply(&src).unwrap();
+        assert!(out.contains("h((0, ((x).m))(1))"), "{out}");
+        assert!(out.contains("h(((0, (x).m)(2)))"), "{out}");
+        assert!(out.contains("((0, (x).m)())"), "{out}");
+        assert!(out.contains("h(((x).m))"), "{out}");
+    }
+
     #[test]
     fn fuses_a_local_returned_right_away() {
         let src = wrap("C = class C0 { static k(r) { let s = r.kind; return (s); } };\nh(C.k(x));");
diff --git a/crates/world/src/constants.rs b/crates/world/src/constants.rs
index d8d7f5c95..8a2b7f7f1 100644
--- a/crates/world/src/constants.rs
+++ b/crates/world/src/constants.rs
@@ -335,6 +335,7 @@ impl<'a> Constants<'a> {
             "OMIT_IMPLICIT_CHECKS" => Some(Value::Bool(self.omit_implicit_checks.get())),
             "NAMED_SOURCE_NAMES" => Some(Value::Bool(self.named_source_names.get())),
             "WEB_PEERS" => Some(Value::Bool(p.has_web_library())),
+            "JAVASCRIPT_FUNCTIONS" => Some(Value::Bool(p.has_javascript_functions())),
             "MINIFIED" | "LEGACY" | "EXTRA_NULL_SAFETY_CHECKS" | "PRINT_LEGACY_STARS" => {
                 Some(Value::Bool(false))
             }
```

### js255
```diff
diff --git a/crates/emit_js/src/body.rs b/crates/emit_js/src/body.rs
index 7f8c77cc8..d17d18104 100644
--- a/crates/emit_js/src/body.rs
+++ b/crates/emit_js/src/body.rs
@@ -74,6 +74,7 @@ pub struct SavedFn {
     is_static: bool,
     switch_labels: Vec<(Option<String>, usize)>,
     checks: crate::checks::Checks,
+    fn_scope: usize,
 }
 
 pub struct FnEmitter<'m, 'a> {
@@ -87,6 +88,8 @@ pub struct FnEmitter<'m, 'a> {
     pub class: Option<ClassId>,
     pub is_static: bool,
     pub scopes: Vec<HashMap<SymbolId, Local>>,
+    /// Where the scopes of the function being written begin in `scopes`.
+    fn_scope: usize,
     /// Function type parameters in scope (innermost first): (id, JS name).
     pub fn_type_params: Vec<(u32, String)>,
     pub temps: Vec<String>,
@@ -330,6 +333,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             class,
             is_static,
             scopes: vec![HashMap::default()],
+            fn_scope: 0,
             fn_type_params: Vec::new(),
             temps: Vec::new(),
             temp_counter: 0,
@@ -554,6 +558,17 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         }
         None
     }
+    /// The local variable `sym` is of the function being written, not of one
+    /// around it. The copy of a variable with a promoted type
+    /// ([`Self::declare_promoted`]) has the JavaScript name of the variable.
+    pub(crate) fn declared_in_this_function(&self, sym: SymbolId) -> bool {
+        let (around, own) = self.scopes.split_at(self.fn_scope);
+        let local = own.iter().rev().find_map(|s| s.get(&sym));
+        local.is_some_and(|l| {
+            let mut outer = around.iter().filter_map(|s| s.get(&sym));
+            !outer.any(|o| o.js == l.js)
+        })
+    }
     pub fn set_local_ty(&mut self, sym: SymbolId, ty: Ty) {
         for s in self.scopes.iter_mut().rev() {
             if let Some(l) = s.get_mut(&sym) {
@@ -615,6 +630,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             is_static: self.is_static,
             switch_labels: std::mem::take(&mut self.switch_labels),
             checks: self.checks,
+            fn_scope: std::mem::replace(&mut self.fn_scope, self.scopes.len()),
         };
         // A closure has the level's checks, not its member's pragmas (as in
         // `dart2js`, where it is a member of its own).
@@ -646,6 +662,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         self.switch_labels = saved.switch_labels;
         self.fresh_list_append = saved.fresh_lists;
         self.checks = saved.checks;
+        self.fn_scope = saved.fn_scope;
         (body, returns)
     }
 
@@ -3672,6 +3689,94 @@ fn is_reserved_property(name: &str) -> bool {
 pub(crate) struct UnitFacts {
     /// The `switch` statements with case labels and an unlabeled `continue`.
     pub continued_switches: Vec<dartforge_diagnostics::Span>,
+    /// What [`Self::may_change`] looks at.
+    writes: std::sync::OnceLock<Writes>,
+}
+
+/// The writes of variables in a unit, apart from their declarations.
+struct Writes {
+    /// Where each name is written, in the order of the text.
+    places: HashMap<SymbolId, Vec<usize>>,
+    /// How many of them each frame has, without those of the frames inside it.
+    direct: HashMap<(SymbolId, usize), usize>,
+    /// By start, the outer one first.
+    frames: Vec<Frame>,
+}
+
+/// A part of the text of a unit that runs on its own.
+struct Frame {
+    span: dartforge_diagnostics::Span,
+    kind: FrameKind,
+    /// The innermost one around it.
+    parent: Option<usize>,
+}
+
+#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
+enum FrameKind {
+    /// A declaration or a member of a class: no local variable is seen out of
+    /// the innermost one.
+    Owner,
+    Function,
+    /// The value of a `late` variable, which the first read computes.
+    Late,
+}
+
+impl Writes {
+    fn new(ast: &Ast) -> Self {
+        let owners = (ast.decls.iter().map(|d| d.span)).chain(ast.members.iter().map(|m| m.span));
+        let functions = ast.functions.iter().map(|f| f.span);
+        let late = ast.stmts.iter().filter_map(|s| match &s.kind {
+            StmtKind::Variables(list) if list.late => Some(&list.variables),
+            _ => None,
+        });
+        let late = late.flatten().filter_map(|v| v.initializer);
+        let mut spans: Vec<_> = (owners.map(|s| (s, FrameKind::Owner)))
+            .chain(functions.map(|s| (s, FrameKind::Function)))
+            .chain(late.map(|e| (ast.expr(e).span, FrameKind::Late)))
+            .collect();
+        spans.sort_unstable_by_key(|(s, kind)| (s.start, std::cmp::Reverse(s.end), *kind));
+        let mut frames: Vec<Frame> = Vec::with_capacity(spans.len());
+        for (span, kind) in spans {
+            let mut parent = frames.len().checked_sub(1);
+            while let Some(i) = parent.filter(|&i| frames[i].span.end < span.end) {
+                parent = frames[i].parent;
+            }
+            frames.push(Frame { span, kind, parent });
+        }
+        let mut writes = Writes {
+            places: HashMap::default(),
+            direct: HashMap::default(),
+            frames,
+        };
+        let unit = dartforge_diagnostics::Span {
+            start: 0,
+            end: usize::MAX,
+        };
+        each_name_written_in(ast, unit, false, &mut |name, at| {
+            writes.places.entry(name).or_default().push(at);
+            if let Some(frame) = writes.frame_at(at, |_| true) {
+                *writes.direct.entry((name, frame)).or_default() += 1;
+            }
+        });
+        for places in writes.places.values_mut() {
+            places.sort_unstable();
+        }
+        writes
+    }
+
+    /// The innermost frame around `at` of a kind that `wanted` accepts.
+    fn frame_at(&self, at: usize, wanted: impl Fn(FrameKind) -> bool) -> Option<usize> {
+        let before = self.frames.partition_point(|f| f.span.start <= at);
+        let mut frame = before.checked_sub(1);
+        while let Some(i) = frame {
+            let f = &self.frames[i];
+            if at < f.span.end && wanted(f.kind) {
+                break;
+            }
+            frame = f.parent;
+        }
+        frame
+    }
 }
 
 impl UnitFacts {
@@ -3691,7 +3796,46 @@ impl UnitFacts {
                     .any(|s| matches!(s.kind, StmtKind::Continue(None)) && inside(s.span, *span))
             })
             .collect();
-        UnitFacts { continued_switches }
+        UnitFacts {
+            continued_switches,
+            writes: std::sync::OnceLock::new(),
+        }
+    }
+
+    /// The local variable called `name` that is read at the start of `later` may
+    /// have another value at its end, and after a getter called there: an
+    /// expression in `later` writes it, or a function or the value of a `late`
+    /// variable, which the getter may run. `own`: it is a variable of the
+    /// innermost function around, whose own statements do not run then; one of a
+    /// function around that may be written by another call of this one. Another
+    /// variable of the same name counts as this one.
+    pub(crate) fn may_change(
+        &self,
+        ast: &Ast,
+        name: SymbolId,
+        later: std::ops::Range<usize>,
+        own: bool,
+    ) -> bool {
+        let writes = self.writes.get_or_init(|| Writes::new(ast));
+        let Some(places) = writes.places.get(&name) else {
+            return false;
+        };
+        let count = |start: usize, end: usize| {
+            places.partition_point(|&at| at < end) - places.partition_point(|&at| at < start)
+        };
+        if count(later.start, later.end) > 0 {
+            return true;
+        }
+        let scope = writes.frame_at(later.start, |kind| match own {
+            true => kind != FrameKind::Late,
+            false => kind == FrameKind::Owner,
+        });
+        let Some(scope) = scope else {
+            return true;
+        };
+        let direct = writes.direct.get(&(name, scope)).filter(|_| own);
+        let span = writes.frames[scope].span;
+        count(span.start, span.end) > direct.copied().unwrap_or(0)
     }
 
     /// The loop `span` has one of those `switch` statements inside.
@@ -3705,12 +3849,28 @@ impl UnitFacts {
 /// The names that some node inside `span` writes: assignments, `++` and `--`,
 /// the variables of patterns and the target of a `for (x in …)`.
 fn names_written_in(ast: &Ast, span: dartforge_diagnostics::Span) -> HashSet<SymbolId> {
-    fn target(ast: &Ast, e: ExprId, out: &mut HashSet<SymbolId>) {
+    let mut out = HashSet::default();
+    each_name_written_in(ast, span, true, &mut |name, _| {
+        out.insert(name);
+    });
+    out
+}
+
+/// [`names_written_in`]: each name with the place of the write. Without
+/// `declared`, the variables that a pattern declares do not count, only those
+/// that a pattern assignment (`(a, b) = e`) writes.
+fn each_name_written_in(
+    ast: &Ast,
+    span: dartforge_diagnostics::Span,
+    declared: bool,
+    out: &mut dyn FnMut(SymbolId, usize),
+) {
+    fn target(ast: &Ast, e: ExprId, out: &mut dyn FnMut(SymbolId, usize)) {
         if let ExprKind::Identifier(n) = &ast.expr(e).kind {
-            out.insert(n.sym);
+            out(n.sym, ast.expr(e).span.start);
         }
     }
-    fn element(ast: &Ast, e: &CollectionElement, out: &mut HashSet<SymbolId>) {
+    fn element(ast: &Ast, e: &CollectionElement, out: &mut dyn FnMut(SymbolId, usize)) {
         match e {
             CollectionElement::If { then, else_, .. } => {
                 element(ast, then, out);
@@ -3731,18 +3891,19 @@ fn names_written_in(ast: &Ast, span: dartforge_diagnostics::Span) -> HashSet<Sym
         }
     }
     let inside = |s: dartforge_diagnostics::Span| span.start <= s.start && s.end <= span.end;
-    let mut out = HashSet::default();
+    let mut assignments: Vec<dartforge_diagnostics::Span> = Vec::new();
     for e in ast.exprs.iter().filter(|e| inside(e.span)) {
         match &e.kind {
-            ExprKind::Assign { target: t, .. } => target(ast, *t, &mut out),
+            ExprKind::Assign { target: t, .. } => target(ast, *t, out),
+            ExprKind::PatternAssign { pattern, .. } => assignments.push(ast.pattern(*pattern).span),
             ExprKind::Unary {
                 op:
                     UnaryOp::PrefixInc | UnaryOp::PrefixDec | UnaryOp::PostfixInc | UnaryOp::PostfixDec,
                 operand,
-            } => target(ast, *operand, &mut out),
+            } => target(ast, *operand, out),
             ExprKind::List { elements, .. } | ExprKind::SetOrMap { elements, .. } => {
                 for e in elements.iter() {
-                    element(ast, e, &mut out);
+                    element(ast, e, out);
                 }
             }
             _ => {}
@@ -3754,15 +3915,22 @@ fn names_written_in(ast: &Ast, span: dartforge_diagnostics::Span) -> HashSet<Sym
             ..
         } = &s.kind
         {
-            target(ast, *e, &mut out);
+            target(ast, *e, out);
         }
     }
+    // Only constants are in a pattern, so none of these is inside another.
+    assignments.sort_unstable_by_key(|s| s.start);
     for p in ast.patterns.iter().filter(|p| inside(p.span)) {
-        if let PatternKind::Variable { name, .. } = &p.kind {
-            out.insert(name.sym);
+        let assigned = || {
+            let next = assignments.partition_point(|s| s.start <= p.span.start);
+            next > 0 && p.span.end <= assignments[next - 1].end
+        };
+        if let PatternKind::Variable { name, .. } = &p.kind
+            && (declared || assigned())
+        {
+            out(name.sym, p.span.start);
         }
     }
-    out
 }
 
 /// Property name of a top-level element (the same as in Dart).
diff --git a/crates/emit_js/src/call.rs b/crates/emit_js/src/call.rs
index 4c7b05ef8..777c4d329 100644
--- a/crates/emit_js/src/call.rs
+++ b/crates/emit_js/src/call.rs
@@ -463,7 +463,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             match a.name {
                 Some(n) => {
                     let value = if last_positional.is_some_and(|l| i < l)
-                        && !crate::expr::is_simple(&js.code)
+                        && !self.keeps_value(a.value, &js.code, arguments)
                     {
                         let t = self.temp();
                         pending.push(format!("{t} = {}", js.at(P_ASSIGN)));
@@ -493,6 +493,33 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         (pos, named_obj, tys)
     }
 
+    /// `code`, the text of `e`, has the same value after the expressions that
+    /// come later in the call of `arguments`: a literal, also the one that a
+    /// constant became (`C.max`), `this`, or a variable that neither those
+    /// expressions nor a function inside its own writes. An expression that
+    /// became the name of a variable (`x!`, `x as T`,
+    /// a constructor of an extension type) counts as one that is written.
+    fn keeps_value(&self, e: ExprId, code: &str, arguments: &ast::Arguments) -> bool {
+        let mut e = e;
+        while let ExprKind::Parenthesized(inner) = &self.expr(e).kind {
+            e = *inner;
+        }
+        let literal = code.starts_with(|c: char| c.is_ascii_digit())
+            || matches!(code, "true" | "false" | "null");
+        crate::expr::is_simple(code)
+            && match &self.expr(e).kind {
+                _ if literal => true,
+                ExprKind::Identifier(name) => {
+                    let last = arguments.args.last().map_or(e, |a| a.value);
+                    let later = self.expr(e).span.start..self.expr(last).span.end;
+                    let own = self.declared_in_this_function(name.sym);
+                    !(self.ctx.unit_facts(self.unit)).may_change(self.ast(), name.sym, later, own)
+                }
+                ExprKind::This => true,
+                _ => false,
+            }
+    }
+
     /// Emits arguments for a known function type; returns (JS args, substituted return type, rtis of the type arguments).
     pub fn emit_args_for(
         &mut self,
@@ -808,14 +835,15 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             let js = out[i].clone().unwrap_or_else(|| "null".into());
             match a.name {
                 Some(nm) => {
-                    let value =
-                        if last_positional.is_some_and(|l| i < l) && !crate::expr::is_simple(&js) {
-                            let t = self.temp();
-                            pending.push(format!("{t} = {js}"));
-                            t
-                        } else {
-                            js
-                        };
+                    let value = if last_positional.is_some_and(|l| i < l)
+                        && !self.keeps_value(a.value, &js, arguments)
+                    {
+                        let t = self.temp();
+                        pending.push(format!("{t} = {js}"));
+                        t
+                    } else {
+                        js
+                    };
                     let name = self.name(nm.sym);
                     let key = if anonymous {
                         js::legacy_literal_key(name)
@@ -1252,21 +1280,34 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                                 let (args, named, _) = self.emit_args_plain(arguments);
                                 (targs, args, named, Ty::Dynamic)
                             };
-                            let reorder = args
-                                .iter()
-                                .chain(named.iter())
-                                .any(|a| !crate::expr::is_simple(a));
+                            // A variable that a later argument or the getter may
+                            // change is read before them.
+                            let mut positional = arguments.args.iter().filter(|a| a.name.is_none());
+                            let keeps: Vec<bool> = (args.iter())
+                                .map(|a| match positional.next() {
+                                    Some(written) => self.keeps_value(written.value, a, arguments),
+                                    None => crate::expr::is_simple(a),
+                                })
+                                .collect();
+                            let receiver_keeps = match node.map(|n| &self.expr(n).kind) {
+                                Some(ExprKind::Property { target, .. }) => {
+                                    self.keeps_value(*target, &recv.code, arguments)
+                                }
+                                _ => crate::expr::is_simple(&recv.code),
+                            };
+                            let reorder = keeps.contains(&false)
+                                || named.as_ref().is_some_and(|a| !crate::expr::is_simple(a));
                             {
                                 let mut seq = Vec::new();
-                                let receiver = if !reorder || crate::expr::is_simple(&recv.code) {
+                                let receiver = if !reorder || receiver_keeps {
                                     recv.code.clone()
                                 } else {
                                     let r = self.temp();
                                     seq.push(format!("{r} = {}", recv.at(P_ASSIGN)));
                                     r
                                 };
-                                let mut late = |seq: &mut Vec<String>, a: String| {
-                                    if !reorder || crate::expr::is_simple(&a) {
+                                let mut late = |seq: &mut Vec<String>, a: String, keeps| {
+                                    if !reorder || keeps {
                                         a
                                     } else {
                                         let t = self.temp();
@@ -1274,9 +1315,10 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                                         t
                                     }
                                 };
-                                let args: Vec<String> =
-                                    args.into_iter().map(|a| late(&mut seq, a)).collect();
-                                let named = named.map(|n| late(&mut seq, n));
+                                let args: Vec<String> = (args.into_iter().zip(keeps))
+                                    .map(|(a, keeps)| late(&mut seq, a, keeps))
+                                    .collect();
+                                let named = named.map(|n| late(&mut seq, n, false));
                                 let mut getter = Js::prim(format!("{receiver}{access}"));
                                 if let Some(node) = node
                                     && let ExprKind::Property { target: r, .. } =
```

### js217
```diff
diff --git a/crates/emit_js/src/lib.rs b/crates/emit_js/src/lib.rs
index a4152c890..3420abca0 100644
--- a/crates/emit_js/src/lib.rs
+++ b/crates/emit_js/src/lib.rs
@@ -1524,7 +1524,19 @@ pub fn patch_dart_sdk(text: &str) -> std::borrow::Cow<'_, str> {
         ),
         (
             "dart.applyExtension = function applyExtension(name, nativeObject) {\n",
-            "dart.applyExtension = function applyExtension(name, nativeObject) {\n  if (nativeObject[dart._extensionType] != null || dart._nativeClassByTag(nativeObject) != null) return;\n",
+            "dart.applyExtension = function applyExtension(name, nativeObject) {\n  if (dart._nativeClassByTag(nativeObject) != null || nativeObject[dart._extensionType] != null) return;\n",
+        ),
+        (
+            "  dart._applyExtension(jsType, dartExtType);\n};\ndart.applyExtensionForTesting",
+            "  dart._applyExtension(jsType, dartExtType);\n  dart._nativeClassByTag.registered(jsType, dartExtType);\n};\ndart.applyExtensionForTesting",
+        ),
+        (
+            "$filesystem]() {\n    return this.filesystem;",
+            "$filesystem]() {\n    let value = this.filesystem;\n    if (value != null) dart._nativeClassByTag(value);\n    return value;",
+        ),
+        (
+            "    return this.root;\n  }\n};\ndart.addRtiResources(html$.FileSystem,",
+            "    let value = this.root;\n    if (value != null) dart._nativeClassByTag(value);\n    return value;\n  }\n};\ndart.addRtiResources(html$.FileSystem,",
         ),
         (
             "          if (classRef == null) classRef = _interceptors.LegacyJavaScriptObject;",
diff --git a/crates/emit_js/src/sdk_patches.rs b/crates/emit_js/src/sdk_patches.rs
index b9cc4f75c..0539f032b 100644
--- a/crates/emit_js/src/sdk_patches.rs
+++ b/crates/emit_js/src/sdk_patches.rs
@@ -39,14 +39,18 @@ use std::path::{Path, PathBuf};
 /// The class goes onto the prototype that has the tag, so the usual lookup
 /// answers from then on; a prototype without a class is remembered. An object
 /// of a subinterface may arrive after one of its superinterface: the marker is
-/// a getter, which looks for the more specific class first. The peers of the
-/// language's own types do not count, as in dart2js, whose table has only the
-/// `@Native` classes. `more` are other keys that the runtime reads the class of
-/// an object with.
+/// a getter, which looks for the more specific class first. The same marker
+/// goes onto a global interface when the runtime misses the constructor of a
+/// subclass (`registered`): a `FileWriter` inherits from `EventTarget`, the base
+/// of whatever a host adds as well. The other interfaces keep a plain marker.
+/// The peers of the language's own types do not count, as in dart2js, whose
+/// table has only the `@Native` classes: a `new Number(1)` has the members of a
+/// Dart number in its prototype and no class in `more`. `more` are other keys
+/// that the runtime reads the class of an object with.
 macro_rules! native_class_by_tag {
     () => {
         r##"((classes, key, install, ...more) => {
-  const unknown = new WeakSet(), tagKey = Symbol.toStringTag;
+  const unknown = new WeakSet(), tagKey = Symbol.toStringTag, peers = new Map(), shared = new Set();
   const own = (object, name) => Object.prototype.hasOwnProperty.call(object, name);
   const define = (object, name, value) => Object.defineProperty(object, name, {value, writable: true, configurable: true});
   const find = (object, limit, known) => {
@@ -55,6 +59,7 @@ macro_rules! native_class_by_tag {
     try {
       first = Object.getPrototypeOf(object);
       if (first === null || first === Object.prototype || unknown.has(first) || own(object, key)) return known;
+      if (own(first, key) && more.every((name) => own(first, name))) return first[key];
       let tag = own(object, tagKey) ? null : object[tagKey];
       for (let proto = first; proto !== null && proto !== limit;) {
         const found = typeof tag == "string" && Object.isExtensible(proto) && !/^(Array|BigInt|Boolean|Error|Function|Number|RangeError|String|Symbol|TypeError)$/.test(tag) && classes.get(tag);
@@ -77,6 +82,9 @@ macro_rules! native_class_by_tag {
       define(proto, "constructor", peer);
     }
     install(peer, found);
+    look(proto, found);
+  };
+  const look = (proto, found) => {
     for (const marker of [key, ...more]) Object.defineProperty(proto, marker, {
       get() {
         return this === proto || Object.getPrototypeOf(this) === proto ? found : find(this, proto, found);
@@ -87,7 +95,30 @@ macro_rules! native_class_by_tag {
       configurable: true
     });
   };
-  return (object) => find(object);
+  const share = (type) => {
+    // A class without a registered peer is kept too: its peer may still come.
+    for (; typeof type == "function" && !shared.has(type); type = Object.getPrototypeOf(type)) {
+      const protos = peers.get(type);
+      shared.add(type);
+      if (protos) {
+        for (const proto of protos) look(proto, type);
+        return;
+      }
+    }
+  };
+  const lookup = (object) => find(object);
+  lookup.registered = (peer, type) => {
+    const proto = peer == null ? null : peer.prototype;
+    if (proto == null) {
+      share(Object.getPrototypeOf(type));
+      share(classes.get("EventTarget"));
+    } else if (own(proto, key)) {
+      if (shared.has(type)) look(proto, type);
+      else if (peers.has(type)) peers.get(type).push(proto);
+      else peers.set(type, [proto]);
+    }
+  };
+  return lookup;
 })"##
     };
 }
@@ -145,7 +176,52 @@ const PATCHES: &[(Option<&str>, &str, &str, &str)] = &[
         "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
         r##"applyExtension(name, nativeObject) {
 "##,
-        "applyExtension(name, nativeObject) {\n  if (JS_GET_FLAG('WEB_PEERS') &&\n      (JS<bool>('!', '#[#] != null', nativeObject, _extensionType) ||\n          JS<bool>('!', '#(#) != null', _nativeClassByTag, nativeObject))) {\n    return;\n  }\n",
+        "applyExtension(name, nativeObject) {\n  if (JS_GET_FLAG('WEB_PEERS') &&\n      (JS<bool>('!', '#(#) != null', _nativeClassByTag, nativeObject) ||\n          JS<bool>('!', '#[#] != null', nativeObject, _extensionType))) {\n    return;\n  }\n",
+    ),
+    (
+        None,
+        "_internal/js_dev_runtime/private/ddc_runtime/classes.dart",
+        r##"  JS('', '#.set(#, #)', _extensionMap, name, dartExtType);
+  var jsType = JS('', '#[#]', global_, name);
+  _applyExtension(jsType, dartExtType);
+"##,
+        r##"  JS('', '#.set(#, #)', _extensionMap, name, dartExtType);
+  var jsType = JS('', '#[#]', global_, name);
+  _applyExtension(jsType, dartExtType);
+  if (JS_GET_FLAG('WEB_PEERS')) {
+    JS('', '#.registered(#, #)', _nativeClassByTag, jsType, dartExtType);
+  }
+"##,
+    ),
+    // The file system of an entry and its root, whose interfaces have no global
+    // constructor: nothing else looks for their classes before the first member.
+    (
+        None,
+        "html/dart2js/html_dart2js.dart",
+        "  FileSystem? get filesystem native;\n",
+        r##"  FileSystem? get filesystem {
+    final value = _filesystem;
+    if (value != null) applyExtension('DOMFileSystem', value);
+    return value;
+  }
+
+  @JSName('filesystem')
+  FileSystem? get _filesystem native;
+"##,
+    ),
+    (
+        None,
+        "html/dart2js/html_dart2js.dart",
+        "  DirectoryEntry? get root native;\n",
+        r##"  DirectoryEntry? get root {
+    final value = _root;
+    if (value != null) applyExtension('DirectoryEntry', value);
+    return value;
+  }
+
+  @JSName('root')
+  DirectoryEntry? get _root native;
+"##,
     ),
     (
         None,
@@ -3052,6 +3128,7 @@ pub fn apply(sdk: &mut SdkLayout, dir: &Path, legacy_browsers: bool) {
             None => by_file.push((file, vec![(old, new)])),
         }
     }
+    let mut patched = Vec::new();
     for (file, edits) in by_file {
         let original = normalize(&sdk.root.join(file));
         if sdk.replacements.contains_key(&original) {
@@ -3064,6 +3141,7 @@ pub fn apply(sdk: &mut SdkLayout, dir: &Path, legacy_browsers: bool) {
             continue;
         };
         if let Some(path) = write_by_content(dir, file, &text) {
+            patched.push(original.clone());
             sdk.replacements.insert(original, path);
         }
     }
@@ -3081,10 +3159,13 @@ pub fn apply(sdk: &mut SdkLayout, dir: &Path, legacy_browsers: bool) {
     }
     for file in WEB_LIBRARIES {
         let original = normalize(&sdk.root.join(file));
-        if sdk.replacements.contains_key(&original) {
-            continue;
-        }
-        let Ok(text) = std::fs::read_to_string(&original) else {
+        // A library with patches of its own gets the superclass as well.
+        let source = match sdk.replacements.get(&original) {
+            Some(path) if patched.contains(&original) => path,
+            Some(_) => continue,
+            None => &original,
+        };
+        let Ok(text) = std::fs::read_to_string(source) else {
             continue;
         };
         let text = text.replace(WEB_SUPERCLASS.0, WEB_SUPERCLASS.1);
@@ -3100,24 +3181,37 @@ pub(crate) fn original_if_current_patch(file: &str, selected: &str) -> Option<St
     if std::env::var("DARTFORGE_JSPROD_SDK_PATCHES").is_ok_and(|v| v == "0") {
         return None;
     }
-    if WEB_LIBRARIES.contains(&file) && !switched_off(NATIVE_TEXT) {
+    let web = WEB_LIBRARIES.contains(&file) && !switched_off(NATIVE_TEXT);
+    let mut without_superclass = selected.to_owned();
+    if web {
         let (from, to) = WEB_SUPERCLASS;
-        let canonical = selected.replace(to, from);
-        return (canonical.replace(from, to) == selected).then_some(canonical);
+        without_superclass = selected.replace(to, from);
+        if without_superclass.replace(from, to) != selected {
+            return None;
+        }
     }
     let edits: Vec<_> = PATCHES
         .iter()
         .filter(|(switch, path, _, _)| *path == file && !switched_off(*switch))
         .map(|(_, _, old, new)| (*old, *new))
         .collect();
-    reverse_and_roundtrip(selected, &edits)
+    if web && edits.is_empty() {
+        return Some(without_superclass);
+    }
+    reverse_and_roundtrip(&without_superclass, &edits)
 }
 
 fn reverse_and_roundtrip(selected: &str, edits: &[(&str, &str)]) -> Option<String> {
     let mut canonical = selected.to_owned();
+    let crlf = selected.contains("\r\n");
     for &(old, new) in edits.iter().rev() {
-        if canonical.matches(new).count() == 1 {
-            canonical = canonical.replacen(new, old, 1);
+        let (old, new) = if crlf {
+            (old.replace('\n', "\r\n"), new.replace('\n', "\r\n"))
+        } else {
+            (old.to_owned(), new.to_owned())
+        };
+        if canonical.matches(&new).count() == 1 {
+            canonical = canonical.replacen(&new, &old, 1);
         }
     }
     (apply_edits(&canonical, edits)?.as_str() == selected).then_some(canonical)
@@ -3225,6 +3319,39 @@ mod tests {
         );
     }
 
+    /// The superclass of the browser's classes and the patches of one of these
+    /// libraries add up, whichever file has both.
+    #[test]
+    fn the_web_libraries_get_their_superclass_and_their_patches() {
+        let Some(lib) = dartforge_elements::sdk::SdkLayout::discover() else {
+            return;
+        };
+        let mut sdk = dartforge_elements::sdk::SdkLayout::load(&lib, "dartdevc").unwrap();
+        let dir = tempfile::tempdir().unwrap();
+        super::apply(&mut sdk, dir.path(), false);
+        for file in super::WEB_LIBRARIES {
+            let original = super::normalize(&sdk.root.join(file));
+            let text = std::fs::read_to_string(&sdk.replacements[&original]).unwrap();
+            assert!(!text.contains(super::WEB_SUPERCLASS.0), "{file}");
+            assert!(text.contains(super::WEB_SUPERCLASS.1), "{file}");
+            let canonical = std::fs::read_to_string(&original).unwrap();
+            for (_, _, old, new) in PATCHES.iter().filter(|p| p.1 == *file) {
+                let crlf = canonical.contains("\r\n");
+                let in_file = |t: &str| {
+                    if crlf {
+                        t.replace('\n', "\r\n")
+                    } else {
+                        t.to_owned()
+                    }
+                };
+                assert_eq!(canonical.matches(&in_file(old)).count(), 1, "{file}: {old}");
+                assert!(text.contains(&in_file(new)), "{file}: {new}");
+            }
+            let recovered = super::original_if_current_patch(file, &text);
+            assert!(recovered.as_deref() == Some(canonical.as_str()), "{file}");
+        }
+    }
+
     #[test]
     fn every_patch_changes_its_text() {
         for (_, file, old, new) in PATCHES {
```

### js231
```diff
diff --git a/crates/emit_js/src/deferred.rs b/crates/emit_js/src/deferred.rs
index 53210a6f0..e58e7c11d 100644
--- a/crates/emit_js/src/deferred.rs
+++ b/crates/emit_js/src/deferred.rs
@@ -36,8 +36,9 @@ impl FnEmitter<'_, '_> {
     }
 
     /// The deferred prefix the expression `e` goes through (`p.x`, `p.f()`,
-    /// `p.x = v`, `p.x++`, `p.C.x`, `new p.C()`), with the inner expression the
-    /// outer check covers; `p.loadLibrary()` is not an access.
+    /// `p.x = v`, `p.x++`, `p.C.x`, `p.C<int>.named()`, `new p.C()`), with the
+    /// inner expression the outer check covers; `p.loadLibrary()` is not an
+    /// access.
     pub(crate) fn deferred_access(&self, e: ExprId) -> Option<(SymbolId, Option<ExprId>)> {
         match &self.expr(e).kind {
             ExprKind::Property { target, name, .. } => {
@@ -47,7 +48,9 @@ impl FnEmitter<'_, '_> {
                 self.deferred_access(*target)
                     .map(|(p, _)| (p, Some(*target)))
             }
-            ExprKind::Call { target, .. } | ExprKind::Index { target, .. } => self
+            ExprKind::Call { target, .. }
+            | ExprKind::Index { target, .. }
+            | ExprKind::TypeArguments { target, .. } => self
                 .deferred_access(*target)
                 .map(|(p, _)| (p, Some(*target))),
             ExprKind::Assign { target, .. } => self
diff --git a/crates/emit_native/src/lower/deferred.rs b/crates/emit_native/src/lower/deferred.rs
index 7ba245db1..530dfae19 100644
--- a/crates/emit_native/src/lower/deferred.rs
+++ b/crates/emit_native/src/lower/deferred.rs
@@ -44,9 +44,9 @@ impl FnBuilder<'_, '_> {
     }
 
     /// The deferred prefix the expression `e` goes through (`p.x`, `p.f()`,
-    /// `p.x = v`, `p.x++`, `p.C.x`, `new p.C()`), with the inner expression that
-    /// is lowered on its own and so must not check again; `p.loadLibrary()` is
-    /// not an access.
+    /// `p.x = v`, `p.x++`, `p.C.x`, `p.C<int>.named()`, `new p.C()`), with the
+    /// inner expression that is lowered on its own and so must not check again;
+    /// `p.loadLibrary()` is not an access.
     pub(super) fn deferred_access(
         &self,
         ast: &ast::Ast,
@@ -60,7 +60,7 @@ impl FnBuilder<'_, '_> {
                 self.deferred_access(ast, *target)
                     .map(|(p, _)| (p, Some(*target)))
             }
-            ExprKind::Call { target, .. } => self
+            ExprKind::Call { target, .. } | ExprKind::TypeArguments { target, .. } => self
                 .deferred_access(ast, *target)
                 .map(|(p, _)| (p, Some(*target))),
             ExprKind::Assign { target, .. } => self
diff --git a/crates/js_ir/src/lower.rs b/crates/js_ir/src/lower.rs
index a2f6bdc3c..3a6a37d66 100644
--- a/crates/js_ir/src/lower.rs
+++ b/crates/js_ir/src/lower.rs
@@ -14,7 +14,7 @@ use crate::kernel::{
 };
 use dartforge_elements::model::{
     ClassId, ClassKind, Element, FunctionElementId, FunctionKind as ElementKind, FunctionRef,
-    Program, UnitId, VariableId,
+    LibraryId, Program, UnitId, VariableId,
 };
 use dartforge_frontend::ast::{
     self, AssignOp, BinaryOp, CollectionElement, CreationKeyword, ExprKind, ForInTarget, ForInit,
@@ -74,6 +74,10 @@ pub fn lower_function(input: Input<'_>, f: FunctionElementId) -> Lowered<Body> {
     let (unit, function) = match element.node {
         FunctionRef::Function { unit, function } => (unit, function),
         FunctionRef::Constructor { unit, member } => {
+            let span = input.program.unit(unit).ast.member(member).span;
+            if through_a_deferred_prefix(input, element.library, unit, span.start..span.end) {
+                return refuse("deferred prefix");
+            }
             return members::constructor(input, f, unit, member);
         }
         FunctionRef::None if element.kind == ElementKind::SyntheticConstructor => {
@@ -93,6 +97,14 @@ pub fn lower_function(input: Input<'_>, f: FunctionElementId) -> Lowered<Body> {
     if source.modifier != ast::AsyncModifier::None {
         return refuse("async or generator");
     }
+    if through_a_deferred_prefix(
+        input,
+        element.library,
+        unit,
+        source.span.start..source.span.end,
+    ) {
+        return refuse("deferred prefix");
+    }
     let data = &input.outline.functions[f.0 as usize];
     let this_class = element.class.filter(|_| !element.static_);
     let mut l = Lower::new(
@@ -112,6 +124,36 @@ pub fn lower_function(input: Input<'_>, f: FunctionElementId) -> Lowered<Body> {
     Ok(l.finish(body))
 }
 
+/// The code in `span` names a deferred prefix: each access through it first
+/// checks that the library is loaded, which this form does not say. A local
+/// with the name of the prefix counts as well, which only refuses more.
+fn through_a_deferred_prefix(
+    input: Input<'_>,
+    library: LibraryId,
+    unit: UnitId,
+    span: std::ops::Range<usize>,
+) -> bool {
+    let prefixes: Vec<SymbolId> = (input.program.library(library).imports.iter())
+        .filter(|i| i.deferred)
+        .filter_map(|i| i.prefix)
+        .collect();
+    let ast = &input.program.unit(unit).ast;
+    !prefixes.is_empty()
+        && ast.exprs.iter().any(|e| {
+            let name = match &e.kind {
+                ExprKind::Identifier(name) => Some(name.sym),
+                ExprKind::InstanceCreation { ty, .. } => match &ast.ty(*ty).kind {
+                    ast::TypeKind::Named { name, .. } => name.first().map(|n| n.sym),
+                    _ => None,
+                },
+                _ => None,
+            };
+            name.is_some_and(|n| prefixes.contains(&n))
+                && span.start <= e.span.start
+                && e.span.end <= span.end
+        })
+}
+
 /// What a `break` or `continue` leaves.
 struct Target {
     names: Vec<SymbolId>,
diff --git a/crates/js_ir/src/lower/members.rs b/crates/js_ir/src/lower/members.rs
index feacd7daa..8fd0c4354 100644
--- a/crates/js_ir/src/lower/members.rs
+++ b/crates/js_ir/src/lower/members.rs
@@ -88,6 +88,10 @@ pub fn lower_field(input: Input<'_>, v: VariableId) -> Lowered<Body> {
         return refuse("external variable");
     }
     if let Some(e) = list.variables[index].initializer {
+        let span = input.program.unit(unit).ast.expr(e).span;
+        if through_a_deferred_prefix(input, element.library, unit, span.start..span.end) {
+            return refuse("deferred prefix");
+        }
         l.body.value = Some(if element.const_ {
             l.constant(ConstValue::Opaque, Some(e), ty)
         } else {
```

### js265
```diff
diff --git a/crates/emit_js/src/accessor_inline.rs b/crates/emit_js/src/accessor_inline.rs
index bc9701c82..4f30b61bd 100644
--- a/crates/emit_js/src/accessor_inline.rs
+++ b/crates/emit_js/src/accessor_inline.rs
@@ -408,7 +408,11 @@ fn shape(ctx: &Ctx, unit: UnitId, e: ExprId, count: &mut Count) -> Option<bool>
                 ..
             } => {
                 if is_static(ctx, *member) {
-                    const_static(ctx, *member).then_some(false)
+                    // Until its library is loaded, a read through a deferred
+                    // prefix throws.
+                    (const_static(ctx, *member)
+                        && !(ctx.bodies).through_deferred_prefix(ctx.program, unit, *target))
+                    .then_some(false)
                 } else {
                     // The receiver of a read is itself a chain.
                     let chain = shape(ctx, unit, *target, count)?;
diff --git a/crates/types/src/resolved.rs b/crates/types/src/resolved.rs
index ddba92233..db3f3c61f 100644
--- a/crates/types/src/resolved.rs
+++ b/crates/types/src/resolved.rs
@@ -512,6 +512,40 @@ pub struct BodyTypes {
     )>,
 }
 
+impl BodyTypes {
+    /// `e`, to the left of a `.` in `unit`, starts at the prefix of a deferred
+    /// import: whatever is read through it throws until the library is loaded,
+    /// so it is no constant, not even a `const` of that library.
+    pub fn through_deferred_prefix(
+        &self,
+        program: &dartforge_elements::model::Program,
+        unit: dartforge_elements::model::UnitId,
+        e: ast::ExprId,
+    ) -> bool {
+        let source = program.unit(unit);
+        let imports = &program.library(source.library).imports;
+        if !imports.iter().any(|i| i.deferred) {
+            return false;
+        }
+        let mut e = e;
+        loop {
+            match &source.ast.expr(e).kind {
+                ast::ExprKind::Property { target, .. }
+                | ast::ExprKind::TypeArguments { target, .. } => e = *target,
+                ast::ExprKind::Identifier(name) => {
+                    let local = matches!(
+                        (self.units.get(unit.0 as usize)).and_then(|u| u.get_resolved(e)),
+                        Some(Resolved::Local(_) | Resolved::Parameter { .. })
+                    );
+                    let prefix = Some(name.sym);
+                    return !local && imports.iter().any(|i| i.deferred && i.prefix == prefix);
+                }
+                _ => return false,
+            }
+        }
+    }
+}
+
 /// A local (variable, parameter or local function) visible at a point of
 /// the body.
 #[derive(Debug, Clone, PartialEq, Eq)]
diff --git a/crates/world/src/constants.rs b/crates/world/src/constants.rs
index 8a2b7f7f1..bb99ddbea 100644
--- a/crates/world/src/constants.rs
+++ b/crates/world/src/constants.rs
@@ -842,6 +842,11 @@ impl<'a> Constants<'a> {
                 Resolved::Member { member, .. } => self.member(member, depth),
                 _ => None,
             },
+            ExprKind::Property { target, .. }
+                if (self.e.bodies).through_deferred_prefix(self.e.program, u, *target) =>
+            {
+                None
+            }
             ExprKind::Property { .. } => match self.resolved(u, x)? {
                 Resolved::Element(el) => self.element(*el, depth),
                 Resolved::Member { member, .. } => self.member(member, depth),
```

### js233
```diff
diff --git a/crates/emit_js/src/lib.rs b/crates/emit_js/src/lib.rs
index 3420abca0..a264e5834 100644
--- a/crates/emit_js/src/lib.rs
+++ b/crates/emit_js/src/lib.rs
@@ -1530,6 +1530,10 @@ pub fn patch_dart_sdk(text: &str) -> std::borrow::Cow<'_, str> {
             "  dart._applyExtension(jsType, dartExtType);\n};\ndart.applyExtensionForTesting",
             "  dart._applyExtension(jsType, dartExtType);\n  dart._nativeClassByTag.registered(jsType, dartExtType);\n};\ndart.applyExtensionForTesting",
         ),
+        (
+            "        window.FontFaceSet = Object.getPrototypeOf(window.document.fonts).constructor;\n",
+            "        let fonts = Object.getPrototypeOf(window.document.fonts), type = fonts.constructor;\n        if (type.prototype !== fonts) {\n          (type = function() {}).prototype = fonts;\n          Object.defineProperty(fonts, \"constructor\", {value: type, writable: true, configurable: true});\n        }\n        window.FontFaceSet = type;\n",
+        ),
         (
             "$filesystem]() {\n    return this.filesystem;",
             "$filesystem]() {\n    let value = this.filesystem;\n    if (value != null) dart._nativeClassByTag(value);\n    return value;",
diff --git a/crates/emit_js/src/sdk_patches.rs b/crates/emit_js/src/sdk_patches.rs
index 0539f032b..3b66d5dbc 100644
--- a/crates/emit_js/src/sdk_patches.rs
+++ b/crates/emit_js/src/sdk_patches.rs
@@ -221,6 +221,22 @@ const PATCHES: &[(Option<&str>, &str, &str, &str)] = &[
 
   @JSName('root')
   DirectoryEntry? get _root native;
+"##,
+    ),
+    // A browser whose `FontFaceSet` is not global gives its prototype no
+    // constructor of its own either: the inherited one is `EventTarget`, and
+    // every object below it became a `FontFaceSet`.
+    (
+        None,
+        "_internal/js_dev_runtime/private/ddc_runtime/runtime.dart",
+        r##"        $window.FontFaceSet = Object.getPrototypeOf($window.document.fonts).constructor;
+"##,
+        r##"        let fonts = Object.getPrototypeOf($window.document.fonts), type = fonts.constructor;
+        if (type.prototype !== fonts) {
+          (type = function() {}).prototype = fonts;
+          Object.defineProperty(fonts, "constructor", {value: type, writable: true, configurable: true});
+        }
+        $window.FontFaceSet = type;
 "##,
     ),
     (
```

## 11. Linhas para `docs/PENDENCIAS.md`
O diff dos documentos, com as entradas UP116, UP121, UP122, UP134, UP158 e UP172 e a seção 2.1 de `docs/JS-PRODUCAO.md`, está em `lot6/docs.diff` (aplica sobre o lote 5 v21 com os dez diffs).

| N264 getter de extensão chamado só pelo nome | feito | Resultado errado no executável e no JIT: dentro de uma extensão, `g(x)`, com `g` um getter dela, devolvia a função sem chamar, e lia `g` depois de `x`; o mesmo com getter `static` da extensão, e numa classe que chama pelo nome o getter de uma extensão sobre ela. `this.g(x)` e `E.g(x)` estavam certos. Casos: `corpus/js` 992 e 993 (`extension type`: só o getter de uma extensão sobre ele errava). |
| JS211 função de JavaScript guardada em campo de Dart recebe o objeto em `this` | feito | Resultado errado sem aviso, em produção: `h.f(x)`, com `f` um campo, um elemento de lista, um campo de registro ou o resultado de uma função embutida que guarda uma função do JavaScript, a chamava com `h` em `this`; o dart2js não passa objeto. A chamada é agora `(0, h.f)(x)`, só em programa com interop ou com as bibliotecas do navegador. Medido sozinho: 1, 4 e 64 destinos, +0,2%, +3,2% e +2,4%, sempre mais rápido que a forma do dart2js. O desenvolvimento segue o DDC (UP121). Caso: `corpus/js` 1011. |
| JS236 getter chamado pelo nome numa extensão | feito | Ordem errada, em desenvolvimento e em produção: dentro de uma extensão, `g(x)`, com `g` um getter do tipo estendido, lia `g` antes de avaliar `x`; `this.g(x)` estava certo (JS198). Com `await` no argumento, o getter de um objeto do JavaScript também perdia o objeto em `this`. Caso: `corpus/js` 967; teste `legacy_interop_receivers`. |
| JS266 getter cujo tipo é um parâmetro de tipo | feito | Ordem errada, em desenvolvimento e em produção: `g(f())`, com `T get g` e `T extends void Function(int)`, lia `g` antes de avaliar `f()`; se `f()` lança, o getter não podia ter rodado. O tipo usado na chamada é agora o limite do parâmetro, e a chamada deixa de ser dinâmica. Caso: `corpus/js` 1073. |
| JS216 chamada dinâmica que chegava ao JavaScript | feito | Resultado errado, em desenvolvimento e em produção: `o.valueOf()`, `o.hasOwnProperty('a')` e os outros nomes que todo objeto JavaScript tem, e `f.bind(null)` ou `f.apply(null, [])` numa função, davam o resultado do JavaScript. Agora dão `NoSuchMethodError` ou chegam ao `noSuchMethod` da classe, como na VM e no dart2js; a leitura dinâmica num registro também. O dartdevc erra igual (UP116). Um membro da classe que guarda essa mesma função continua a ser um membro. Caso `corpus/js/767`. |
| JS215 *tear-off* de método JavaScript chamado com `this` errado | feito | Resultado errado em produção: em `final f = o.m; f(1);`, com `m` externo, a função JavaScript recebia o objeto global como `this`, porque o invólucro do *tear-off* não era código estrito. Agora o *tear-off* é a própria função, como no dart2js. Uma função de outra página também é uma função. A função externa de topo ou `static`, destacada em duas bibliotecas, é agora um objeto só, como pede a linguagem: `identical` dava `false` com `@JS("Math.max")`. Um objeto do JavaScript lido por `dynamic` continua a ir como `this`, e é a única diferença para o dart2js (`docs/JS-PRODUCAO.md`, 2). Testes: `legacy_interop_getters`, `legacy_interop_receivers` e `legacy_interop_realm`, com a saída conferida no dart2js 3.6.2 e no 3.14.5, menos a função de outra página já lida do objeto, que ele não chama (UP158). |
| JS255 e JS258 variável mudada por uma parte posterior da chamada | feito | Resultado errado sem aviso, em desenvolvimento e em produção: em `o.g(x, x = 2)`, com `g` um getter, `g` recebia `2, 2`; em `f(c: x, b: x = 3, x)` o `c` era lido por último; e em `h.f(troca())` o `h` era lido depois da troca. Cada parte fica agora num temporário quando algo no mesmo membro escreve a variável. Caso: `corpus/js` 1028. |
| JS217 objeto do navegador abaixo de uma interface global | feito | Queda em programa válido, em desenvolvimento e em produção: um `FileWriter` do Chrome não tem construtor global e herda de `EventTarget`, que tem, e por isso ficava só com a classe `EventTarget`. Quando falta o construtor de uma classe nativa, a interface global acima dela passa a olhar primeiro a etiqueta do próprio objeto; as outras não mudam. `Entry.filesystem` e `FileSystem.root` também ganham a classe ao serem lidos. Teste: `native_classes`. |
| JS231 acesso por prefixo `deferred` no SSA da produção | feito | Resultado errado sem aviso, só com `DARTFORGE_JSPROD_SSA=1`, desligado por padrão: `p.twice(1)` dava o resultado antes de `p.loadLibrary()`, em vez de lançar o erro, porque a forma do SSA não diz que o acesso passa por um prefixo adiado. A função que passa por um deles fica com o emissor direto, que escreve a checagem. Achado com o corpus no navegador, com e sem o SSA. Caso: `corpus/js` 768. |
| JS265 constante lida por um prefixo `deferred` | feito | Resultado errado sem aviso, só em produção: `p.enabled`, com `const` ou `final bool enabled = true` numa biblioteca adiada, dava `true` antes de `p.loadLibrary()`, em vez do erro, porque o valor era dobrado. O mesmo com qualquer constante, `int` e `String` também, lida num getter que a produção escreve no lugar da chamada. Nada que passa por um prefixo adiado é mais constante para quem lê. O dart2js acerta antes e erra depois do carregamento: `if (p.enabled)` toma o outro ramo (UP172). Caso: `corpus/js` 1072. |
| JS233 `FontFaceSet` em todo `EventTarget` | feito | Resultado errado, em desenvolvimento e em produção, num navegador em que `FontFaceSet` não é global, como o Chrome 103: o runtime do dartdevc toma o construtor do protótipo de `document.fonts`, que ali é o herdado, `EventTarget`. Todo objeto abaixo dele virava `FontFaceSet`, e `window.speechSynthesis.getVoices()` por `dynamic` dava `NoSuchMethodError`. A classe agora fica no protótipo de `document.fonts`. O defeito é do dartdevc (UP134). Teste: `native_classes`. |
