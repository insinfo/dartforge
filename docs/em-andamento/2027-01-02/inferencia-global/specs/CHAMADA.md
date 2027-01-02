# Chamada do valor de uma função: o que se resolve, o que se infere e em que ordem se avalia

Uma especificação para cinco correções da mesma regra: FE123 (#463), N361 (#493), FE121 (#438), FE135 (#508) e JS363 (#545). Entram juntas, nesta ordem, um commit cada. Ficam para os diffs seguintes, já com a célula na tabela: FE137 (#532), FE130 (#492) e JS275 (#360).

A ordem da chamada de um **método** `call` de extensão (`o.f(a)`) é a JS315 (#435), de outro autor, já pronta: entra antes, e a FE135 usa as funções dela. Linhas citadas: árvore do `main` 5529650f8 com a JS315 e os cinco diffs. Nada foi compilado: é texto (regra da casa).

## 1. A regra

"`v(args)` é `v.call(args)`, e quem decide é o tipo estático que `v` tem naquele ponto: primeiro a extensão que serve ao tipo **com** o `?`, se ele pode ser nulo; depois a própria função, `Function` ou `dynamic`; depois o `call` do tipo, pelo limite se for variável de tipo; depois o de uma extensão. Se esse `call` é um *getter*, lê-se e chama-se o que ele dá, pela mesma regra. Os argumentos de tipo são os escritos ou os que a inferência achou nessa chamada, e o que um *getter* de classe dá lê-se depois dos argumentos."

Onde está no CFE 3.14.5 (`pkg/front_end/lib/src/type_inference/inference_visitor_base.dart`): `findInterfaceMember:1440-1461` (extensão sobre o tipo anulável), `inferInvocation:3635`, `_inferExtensionInvocation:2670`, `_finishFieldGetterInvocation:3285`, com a recusa `implicitCallOfNonMethod:3405`. Na especificação da linguagem: *Function Expression Invocation* e *Implicit extension member invocation*. A 3.6.2 faz o mesmo em todos os programas da tabela.

As cinco causas, todas pontos em que o dartforge decide por outra coisa que não essa regra:

| Defeito | Onde | O que se olhava |
|---|---|---|
| FE123 | `types/src/inference/calls.rs`, `invoke_value`, ramo dos outros tipos | Um alvo que não é nome nem propriedade (`(f)(1)`, `xs[0](1)`, `f!(1)`) e tem tipo de variável ficava `dynamic`. É o que o resolvedor do **analisador** faz, e valia também na compilação |
| N361 | `emit_native/src/lower/closures.rs`, `value_call_tuple`; `lower/calls.rs`, `is_function_value` | O tipo do alvo, e não os argumentos de tipo gravados na chamada |
| FE121 | `invoke_value`, no começo | O tipo sem o `?`: a função era recusada, e o objeto chamado pela classe (resultado errado) |
| FE135 | `invoke_value`, `emit_call` e `lower_call` | Um *getter* `call` só valia se fosse de extensão e desse direto uma função |
| JS363 | `emit_js/src/expr.rs`, `emit_compound_inner` | O tipo do escopo do emissor (o declarado ou o do primeiro valor), e não o da leitura: `o *= 2` com `o` promovido a `String` dá `NaN` |

A JS363 não é uma chamada, mas é a mesma pergunta (o tipo que o valor tem ali) no outro lugar em que o emissor de JavaScript a respondia pelo escopo; a da chamada foi a JS358, já no `main`.

## 2. Todos os lugares que aplicam a regra

| Lugar | Papel | Muda? |
|---|---|---|
| `invoke_value` (`types/src/inference/calls.rs:1169`), único na inferência; chamado de cinco pontos (`:2401`, `:2546`, `:2562`, `:2694`, `:2967`) | resolve e infere | sim |
| `nullable_call`, `call_of_value`, `called_as_it_is`, `reads_an_object`, `invoke_getter`, `not_callable` | partes dele | novas |
| `UnitBodyTypes::called_values` (`types/src/resolved.rs:302`) | o resultado, lido pelos dois emissores | nova |
| `use_called_values` (`world/src/impact.rs:1203`) | alcance: os `call` lidos entram no programa, também num bloco adiado | novo |
| `emit_call` → `emit_call_through_getters` (`emit_js/src/extension_type.rs:339`) | JavaScript | sim |
| `emit_called_value`, `hold_arguments`, `after_arguments` (`emit_js/src/call.rs`), `value_after_arguments` (nativo) | a ordem, da JS315 | ganham uma irmã, `hold_object`, para o valor do meio da cadeia |
| `emit_fn_value_call` (`emit_js/src/call.rs:447`) | a chamada do último valor | só `Never` sai do ramo de extensão |
| `called_object_check` (`emit_js/src/expr.rs:5455`) | conferência de covariância | não repete a que o novo caminho já fez |
| `call` (`js_ir/src/lower.rs:1209`) | SSA: recusa a função, que volta ao emissor comum | sim |
| `lower_call` → `call_through_getters` (`emit_native/src/lower/calls.rs:1061`) | nativo, AOT, JIT e WebAssembly | sim |
| `value_call_tuple` (`emit_native/src/lower/closures.rs:1205`) | argumentos de tipo no nativo | sim |
| `read_for_write` (`types/src/inference/expr.rs:6208`), `compound_read_type` (`emit_js/src/expr.rs:8633`) | o tipo lido por `o op= v` | sim |
| `f.call(args)` escrito, `f?.call(args)` | procura de membro comum | não: já acertava |
| `super(args)` | `lookup_super_operator` | não |
| Conversão `F g = objeto` (destaca o `call`) | `implicit_calls` | não: um *getter* `call` não se destaca, e o oficial também recusa |
| `E(x)(args)`, extensão escrita | `calls.rs:2694` | sim, com o mesmo `invoke_getter` |

Analisador, servidor de linguagem e lints: nada muda. Tudo que é novo está atrás de `for_compile`, porque o `dart analyze` das duas versões discorda do CFE nesses pontos.

## 3. A tabela

Colunas: o que é `v`. Linhas: o que o tipo dele tem. Cada célula cita o programa (`corpus/js`) e a função ou linha que a cobre. Resposta de todas: VMs 3.6.2 e 3.14.5 e dart2js das duas, `-O1` e `-O4`, iguais entre si; rodadas agora.

**3.1 O que se chama**

| Tipo de `v` | nome local, campo, `this.f` | `(f)`, `xs[i]`, `f!`, `a ?? b`, `f..m()`, resultado de chamada | Célula no `main` |
|---|---|---|---|
| função | corpus existente | idem | certa |
| `F extends` função | 1307 `variable`, `Holder` | 1215 `plain` | FE123: tipo `dynamic`, argumento não instanciado |
| `F extends` função genérica | 1307 `variable`, `second`; 1215 `generic`, `Box` | 1215 `generic`; 1307 `(f)([1])` | FE123, e N361 no nativo |
| `G extends F`, `F extends` função | 1215 `nested`; 1307 `second` | 1215 `nested` (`all[0]`) | FE123 |
| `S extends Show` (classe com `call` genérico) | 1307 `object` | 1270 `variables` | certa |
| promovida a função genérica | 1307 `promoted` | 1215 `n!`, `(s as Take)` | FE123 |
| função anulável, extensão sobre ela | 1270 `both`, `A`, `B` | 1270 `a.method()(13)`, `a[0](14)`, `record.$1(16)` | FE121: recusa |
| `Function?`, `S extends F?`, `V extends K?` | 1270 `bare`, `generic` | 1270 `(f)(6)` | FE121 |
| classe com `call`, anulável, extensão sobre ela | 1270 `k(1)`, `k(2)` | 1270 `waited` | FE121: **resultado errado** |
| tipo de extensão anulável | 1270 `own(24)` | 1270 `Own(f)(23)` | FE121 |
| promovida a não nula | 1270 `f(2)`, `v(12)` | idem | certa |

**3.2 O que o *getter* `call` dá** (de extensão / de tipo de extensão / de classe)

| Dá | Extensão | Tipo de extensão | Classe |
|---|---|---|---|
| função | 1270 `OnText` | 1318 `I` | 1318 `GF` |
| `dynamic`, `Function` | 1270 `OnReal`, `OnBool` | pelo mesmo ramo | 1318 `GD`, `GU` |
| objeto com método `call` | 1270 `OnTwo`, `OnString` | 1318 `JG` | 1318 `GK` |
| tipo de extensão com `call` | 1318 `OnNum` | 1318 `Rep`, `Box` | 1318 `GM` |
| valor com outro *getter* | 1318 `OnDouble` → `GG` → `GF` | 1318 `J` → `I`; `RepRep` | 1318 `GG`, `GJ` |
| valor que só uma extensão chama | 1318 `OnString` → `OnInt`; `OnList`, `OnMap` | 1318 `Maybe` → `OnNullableInt` | 1318 `gt` |
| variável de tipo | 1270 `variables` | 1318 `bounded` | 1318 `GT<C>` |
| `Never` | 1318 `OnSymbol` | 1318 `Fails` | 1318 `GN` |
| anulável, sem extensão sobre `T?`; o que não se chama | rejeições | rejeições | rejeições |

**3.3 De onde o valor veio** (um *getter* de classe só vale, no primeiro passo, quando o valor se lê de um objeto)

| Aceito | Programa | Recusado | Programa |
|---|---|---|---|
| `o.f(a)`, `f(a)` e `this.f(a)` na classe | 1318 `hold().gf`, `run` | `(o.f)(a)`, `local(a)`, `topo(a)`, `C.s(a)` | `cfe_3_6_2.txt` |
| membro de extensão por `o.x(a)` e, nu, de outra extensão | 1318 `added`, `r` | membro nu da própria extensão, `E(o).g(a)` | idem |
| campo de registro, enum, `o?.f(a)`, `o..f(a)` | 1318 | `o.m()(a)`, `xs[0](a)`, `super.f(a)` | idem |
| do segundo passo em diante, sempre | 1318 `GG` | tipo de extensão que herda o *getter*: `X(g)(a)` | idem |

**3.4 A ordem**

| Forma | Lê `o.f` | Programa |
|---|---|---|
| `o.f(a)`, membro da classe; o último *getter* de classe da cadeia, e o que vem depois dele | depois dos argumentos | 1320 `h().m`, `.i`, `.s`; 1318 `hold().gg` |
| `o.f(a)`, `o.f` de classe, e o *getter* `call` é de extensão ou de tipo de extensão e dá **a própria função** | depois dos argumentos | 1333 |
| membro de extensão, de tipo de extensão, estático, de topo, `super.f`, `(o.f)`, `fun()()` | antes | 1320 `h().x`, `T(h()).t`, `top`, `run`, `fun()()` |
| `o.f.call(a)` escrito | antes | 1320 `h().m.call` |
| `o` muda nos argumentos | o objeto de antes | 1320 `v.m((v = H())…)`; 1318 `h.kept` |
| `await` num argumento; o *getter* lança | idem | 1320 última linha; 1318 `waited`, `thrown` |

A primeira linha com `call` **método** é a JS315, com o seu programa (1288); aqui fica conferida também para as cadeias.

**3.5 Argumentos de tipo**: escritos e inferidos, para cada tipo de 3.1 e 3.2 em 1307 (`true(3)`, `[1](3.5, 2)`, `Wrap`, `Same`), e nenhum para uma função comum (`plain`, `Plain(g)(4)`).

**3.6 Covariância**: o que um *getter* `call` de classe dá, e o que o último `call` devolve, conferem-se como qualquer membro visto por um supertipo (`emit_js/tests/programs/called_getter_checks.dart`; fica fora do corpus porque `-O3` e `-O4` tiram a conferência).

**3.7 `o op= v`, `x++`, `--x` numa local** (1326): promovida por `as`, por `is`, no laço, depois de `??=`; primeiro valor de outro tipo; `null` outra vez, com extensão sobre `num?`; `T & Any`; capturada; `late`; de padrão; `dynamic`; parâmetro. O `main` erra três linhas em `-O1`, `-O3` e `-O4`: `String after int` (`Na`), `if null` (`NaN`) e `variable` (lança).

**3.8 O que fica para os próximos diffs**

| Célula | Issue |
|---|---|
| `x?.m` com `x` de tipo `T?` | FE137 (#532), especificação própria já escrita |
| `E(id)(a)`: o argumento de uma extensão escrita é uma função genérica | FE130 (#492) |
| função que aceita `null` onde o tipo escrito não deixa (`function_nullable`) | JS275 (#360) |
| custo da chamada `dynamic` no JavaScript | JS247 (#279), desempenho |

## 4. Quem lê o resultado depois

| Leitor | O que muda |
|---|---|
| Emissor de JavaScript | Com a entrada em `called_values`, percorre os valores. Sem ela, o caminho de hoje. A tabela tem entrada quando há um *getter* de classe, mais de um passo depois do valor, ou quando o valor é lido de um objeto (`o.f(a)`), porque aí a ordem importa |
| SSA (`js_ir`) | Recusa a função com essa chamada: ela sai pelo emissor comum, certa. Só atinge função que hoje não compila |
| Nativo, JIT, WebAssembly | `call_through_getters`, antes dos outros caminhos de `lower_call` |
| Três memórias | nada novo: leituras e chamadas passam pelas funções de sempre (`read_extension`, `read_member_te`, `call_extension`, `property_by_selector`, `call_function_value`) |
| Alcance e blocos adiados | `use_called_values`. Sem ela, o *getter* do meio da cadeia seria cortado do programa |
| Recarga e caches | as tabelas são por unidade e refeitas com ela; `is_fresh` e `new` as incluem. Nenhuma vai para disco |
| `effects.tsv`, `ownership.tsv`, manifesto, `sdk_patches.rs` | não |
| Tempo de compilação | uma procura de extensão a mais na chamada de um valor anulável; uma entrada de tabela por `op=`/`++` numa local. Nada nas outras chamadas |
| Velocidade do que se gera | nenhuma conta a mais numa chamada que estava certa, salvo no nativo a de um objeto com `call` genérico cujos tipos são os limites, que agora passa a tupla. `o op= v` com tipo promovido deixa a chamada dinâmica e fica direto |

## 5. Por que é certa

- **FE123.** O ramo que dava `dynamic` é do analisador (`function_expression_invocation_resolver.dart`), e agora só vale nele. Sem ele, a procura do `call` vai pelo limite, a mesma que já serve `f(1)`.
- **N361.** `invoke` (`calls.rs:602`) grava os argumentos de tipo em toda chamada de um tipo de função genérico e em nenhuma outra de um valor; não genérica, `dynamic` e `Function` não gravam nada e passam zero, como hoje. O lugar é o da lista de argumentos da própria chamada (`current_call`), que `lower_call` guarda e devolve em volta dos argumentos.
- **FE121.** A ordem é a do CFE. Um tipo que não pode ser nulo não passa por `nullable_call`.
- **FE135.** `reads_an_object` é a tradução da condição do CFE para o primeiro passo (chamada de método sobre um objeto, ou `this` implícito). `after_arguments` é o índice do primeiro valor lido depois dos argumentos; os emissores só o obedecem. O mecanismo é o da JS315: o que tem de correr antes vai para temporários, e literal, `this`, função escrita no lugar e variável que ninguém muda ficam onde estão. Uma cadeia sem fim (`extension on List<T> { List<List<T>> get call }`, ou `extension on T { (T, T) get call }`, em que o tipo dobra a cada passo) para em 1000 passos ou num tipo de mais de 1000 partes (`is_larger_than`, que não olha mais do que isso), com a recusa que o analisador dá. O CFE das duas versões entra em laço; os dois programas estão em `rejection/specification.txt`.
- **JS363.** `compound_reads` guarda o tipo que `read_local` já devolve, e só o emissor de JavaScript o lê. O nativo escolhe o operador pela representação do valor, que não depende do primeiro valor dado.

**Os quatro motivos de recusa.** Nenhuma assertiva mudou. Nenhum retorno antecipado esconde falha: cada saída nova chama um membro achado ou acusa. Nenhuma condição que liga uma otimização foi apertada; a recusa do SSA só atinge chamadas que hoje são recusadas. As correções seguem a regra do CFE, e não os programas das issues.

## 6. Teste de mesa

`(f)(1)`, `F extends G`: `t_nn` é `F`; com `for_compile` segue para `interface_member(F, call)`, que pelo limite dá a função; `invoke` grava `[int]`; JavaScript e nativo leem a gravação.

`f(1)`, `F? f`, extensão sobre `F?`: `nullable_call` acha `E.call`; método; nada em `called_values`; segue o caminho de hoje, com a ordem da JS315.

`hold().gf(arg(1))`, `GF get gf`, `F get call`: alvo `Property` de classe, `reads_an_object` é `Some(true)`; `invoke_getter`: `[GF com getter de classe, F sem call]`; `after_arguments = 1`. Sai `t = hold().gf, a = arg(1), t.call(a)` na ordem `hold`, `gf`, `arg`, `GF`, que é a das VMs.

`o.j(arg(1))`, `J get j`, `J` → `I` → função, só tipos de extensão: três valores; nenhum *getter* de classe e `reads_an_object` é `Some(true)`: `after_arguments = 0`; `emit_called_value` põe `o` e `arg(1)` antes, e lê `j`, `J`, `I`.

`H().f(arg())`, `C get f`, extensão com `int Function(int) get call`: `[C, função]`, `after_arguments = 0`, com entrada; `arg`, `f`, `call`, como nas VMs.

`J(1)(arg(1))`: o mesmo sem objeto: `after_arguments` é `None`; `J`, `I`, `arg`.

`n?.m(arg(13))`, `n` nulo: a guarda da cadeia salta tudo, com os argumentos.

`Fails(3)(arg(3))`, `Never get call`: o *getter* lança; o tipo do resultado é `Never`.

`true(3)`, nativo: lê o *getter*, avalia, chama; a tupla é a gravada, `[int]`.

`o *= 2`, `o` declarado `Object?`, primeiro valor `1`, promovido a `String`: `compound_reads` dá `String`; sai a multiplicação de `String`. Antes, `int`: `o * 2`.

`t += 1`, `T t` promovido a `T & Any`: a interseção dá `Any`; `Any.+`; o `dynamic` que volta é convertido a `T`.

## 7. Conferido

- 1215, 1307, 1318, 1320, 1333 (VMs 3.6.2 e 3.14.5, dart2js das duas, `-O1` e `-O4`) e 1326 (também `-O3`): iguais. 1270: conferido na primeira versão da FE121, sem mudança desde então.
- As 17 rejeições da FE135 e as 6 da FE121: mesmo veredito nas duas VMs (`notes/refusals.py`).
- `names.py` nos cinco diffs juntos: 0. `rustfmt`: limpo, pelo próprio roteiro que os gera.
- Não conferido: nada do código novo foi compilado, e a saída do nativo atual só foi vista no programa da N361.

## 8. Debate

Uma revisão (revisor B). As cinco causas confirmadas no código; nada contra FE123, N361, FE121 e JS363. Dois contraexemplos contra a FE135, rodados nas duas VMs e no dart2js, e aceitos:

- **A. A entrada era descartada quando o *getter* `call` de uma extensão dá a própria função.** `H().f(arg())` nas VMs e no dart2js das duas versões: `arg f call`. `after_arguments = 0` era calculado e jogado fora, e a ordem ficava com o caminho antigo de cada emissor. Agora a entrada é gravada sempre que há o que esperar. Corpus 1333, com a mesma tabela para tipo de extensão, `this` implícito, `?.`, `!`, parênteses e valor de topo.
- **B. Cadeia em que o tipo dobra** (`extension E<T> on T { (T, T) get call }`, `1()`): as VMs não terminam em 40 s; o analisador recusa. O limite de 1000 passos não bastava. Somado o limite do tamanho do tipo, e dois programas de recusa.
- **Operador de extensão genérica no `op=` nativo de uma local promovida** (`o *= 2`, `List<T>`): rodado no executável do `main`: igual à VM. Os argumentos de tipo vêm do que a inferência gravou (`extension_access`), não do receptor.
- **`extension_ambiguity` depois de `nullable_call`**: fica como está. Quando a extensão é ambígua a chamada é recusada de qualquer modo, e a marca serve à mensagem.

## 9. Definições

| API | Definição |
|---|---|
| `invoke_value(inf: &mut BodyInferrer<'_>, cx: &mut Body, (e, span): (ExprId, Span), t: TypeId, args: &ast::Arguments, ctx: TypeId, explicit: Option<Vec<TypeId>>) -> (TypeId, TypeId)` | `types/src/inference/calls.rs:1169` |
| `invoke(inf: &mut BodyInferrer<'_>, cx: &mut Body, f: TypeId, args: &ast::Arguments, ctx: TypeId, explicit: Option<Vec<TypeId>>) -> (TypeId, TypeId)` | `types/src/inference/calls.rs:602` |
| `nullable_call(inf: &mut BodyInferrer<'_>, cx: &Body, t: TypeId) -> Option<InterfaceMember>` | `types/src/inference/calls.rs:959` |
| `receiver_may_be_null(&mut self, recv: TypeId) -> bool` | `types/src/inference/members.rs:687` |
| `invoke_getter(inf: &mut BodyInferrer<'_>, cx: &mut Body, e: ExprId, (t, m): (TypeId, InterfaceMember), args: &ast::Arguments, ctx: TypeId, explicit: Option<Vec<TypeId>>) -> Option<(TypeId, TypeId)>` | `types/src/inference/calls.rs:1091` |
| `not_callable(inf: &mut BodyInferrer<'_>, cx: &mut Body, e: ExprId, t: TypeId, args: &ast::Arguments) -> (TypeId, TypeId)` | `types/src/inference/calls.rs:1147` |
| `called_as_it_is(inf: &BodyInferrer<'_>, t: TypeId) -> Option<TypeId>` | `types/src/inference/calls.rs:971` |
| `call_of_value(inf: &mut BodyInferrer<'_>, cx: &Body, t: TypeId) -> Option<InterfaceMember>` | `types/src/inference/calls.rs:989` |
| `reads_an_object(inf: &BodyInferrer<'_>, cx: &Body, e: ExprId) -> Option<bool>` | `types/src/inference/calls.rs:1009` |
| `record_called_values(inf: &mut BodyInferrer<'_>, cx: &Body, e: ExprId, values: Vec<CalledValue>)` | `types/src/inference/calls.rs:1053` |
| `emit_call(&mut self, node: ExprId, target: ExprId, arguments: &ast::Arguments, expected: Option<&Ty>) -> (Js, Ty, Vec<Guard>)` | `emit_js/src/call.rs:16` |
| `emit_called_value(&mut self, target: ExprId, arguments: &ast::Arguments) -> (Js, Ty, Vec<Guard>)` | `emit_js/src/call.rs:590` |
| `hold_object(&mut self, object: Js, written: Option<ExprId>, arguments: &ast::Arguments) -> Js` | `emit_js/src/call.rs:646` |
| `evaluated_first(&self, arguments: &ast::Arguments) -> Option<ExprId>` | `emit_js/src/call.rs:636` |
| `after_arguments(&mut self, js: Js, outer: Option<(ExprId, Vec<String>)>) -> Js` | `emit_js/src/call.rs:740` |
| `emit_fn_value_call(&mut self, f: &Js, fty: &Ty, arguments: &ast::Arguments, expected: Option<&Ty>) -> (Js, Ty)` | `emit_js/src/call.rs:447` |
| `emit_call_through_getters(&mut self, node: ExprId, target: ExprId, arguments: &ast::Arguments, expected: Option<&Ty>) -> Option<(Js, Ty, Vec<Guard>)>` | `emit_js/src/extension_type.rs:339` |
| `goes_through_getters(&self, node: ExprId) -> bool` | `emit_js/src/extension_type.rs:330` |
| `ext_type_call_on(&mut self, recv: &Js, receiver: Option<Ty>, owner: ClassId, member: MemberRef, arguments: &ast::Arguments, expected: Option<&Ty>) -> (Js, Ty)` | `emit_js/src/extension_type.rs:668` |
| `ext_type_read_on(&mut self, recv: &Js, receiver: Option<Ty>, owner: ClassId, member: MemberRef) -> (Js, Ty)` | `emit_js/src/extension_type.rs:516` |
| `owner_type_args(&self, receiver: Option<Ty>, owner: ClassId) -> (Vec<String>, HashMap<u32, Ty>)` | `emit_js/src/extension_type.rs:467` |
| `extension_receiver_type(&self, recv: Option<ExprId>) -> Option<Ty>` | `emit_js/src/extension_type.rs:453` |
| `value_after_arguments(&mut self, ast: &ast::Ast, target: ExprId, arguments: &ast::Arguments) -> Option<(Operand, Vec<super::members::Evaluated>)>` | `emit_native/src/lower/calls.rs:1016` |
| `call_through_getters(&mut self, ast: &ast::Ast, expr_id: ExprId, target: ExprId, arguments: &ast::Arguments, span: dartforge_diagnostics::Span) -> Option<Operand>` | `emit_native/src/lower/calls.rs:1061` |
| `is_function_value(&self, e: ExprId) -> bool` | `emit_native/src/lower/calls.rs:977` |
| `call_function_value(&mut self, callee: Operand, evaluated: &[Evaluated]) -> Operand` | `emit_native/src/lower/closures.rs:1179` |
| `value_call_tuple(&mut self, call: Option<ExprId>) -> Operand` | `emit_native/src/lower/closures.rs:1205` |
| `call_without_member(&mut self, inner_target: &ExprId, m_name: &str, recv_op: Operand, arguments: &ast::Arguments, evaluated: &[super::members::Evaluated]) -> Operand` | `emit_native/src/lower/calls.rs:1221` |
| `check_seen_value(&mut self, receiver: Option<TypeId>, member: MemberRef, called: bool, arguments: Option<&ast::Arguments>, v: &Operand)` | `emit_native/src/lower/typed_entry.rs:1242` |
| `use_called_values(m: &mut Engine<'_>, ctx: &Context, e: ExprId)` | `world/src/impact.rs:1203` |
| `bound_of(&self, mut t: TypeId) -> TypeId` | `emit_native/src/lower/extension_types.rs:665` |
| `compound_read_type(&self, target: ExprId) -> Option<Ty>` | `emit_js/src/expr.rs:8633` |
| `read_for_write(inf: &mut BodyInferrer<'_>, cx: &mut Body, tgt: ExprId, short_circuit_out: &mut bool) -> (TypeId, TypeId, Option<LocalId>)` | `types/src/inference/expr.rs:6208` |
| `called_object_check(&self, js: Js, e: ExprId, target: ExprId, result: &Ty) -> Js` | `emit_js/src/expr.rs:5455` |
| `instantiation(inf: &mut BodyInferrer<'_>, cx: &mut Body, e: ExprId, ctx: TypeId) -> TypeId` | `types/src/inference/calls.rs:3708` |
| `instantiation(&self, offset: usize) -> Option<&[TypeId]>` | `types/src/resolved.rs:528` |
| `extension_arguments_at(&self, site: ExtensionSite) -> Option<&[TypeId]>` | `types/src/resolved.rs:372` |
| `extension_member(&mut self, lib: LibraryId, recv: TypeId, name: SymbolId, setter: bool) -> Option<InterfaceMember>` | `types/src/inference/members.rs:818` |
| `interface_member(&mut self, recv: TypeId, name: SymbolId, setter: bool) -> Option<InterfaceMember>` | `types/src/inference/members.rs:285` |
| `explicit_extension_member(&mut self, e: ExtensionId, args: &[TypeId], name: SymbolId, setter: bool) -> Option<InterfaceMember>` | `types/src/inference/members.rs:1026` |
| `read_member_te(&mut self, recv: Operand, m: MemberRef, receiver: Option<TypeId>, span: Span) -> Operand` | `emit_native/src/lower/extension_types.rs:167` |
| `property_by_selector(&mut self, target_op: Operand, prop_name: &str, expr_id: ExprId, span: dartforge_diagnostics::Span) -> Operand` | `emit_native/src/lower/expressions.rs:2166` |
| `resolved_member_te(&self, r: Option<&Resolved>) -> Option<MemberRef>` | `emit_native/src/lower/extension_types.rs:109` |
| `read_extension(&mut self, recv: Operand, fid: usize, receiver: Option<TypeId>, span: Span) -> Operand` | `emit_native/src/lower/extensions.rs:142` |
| `call_extension(&mut self, recv: Operand, fid: usize, evaluated: &[Evaluated], receiver: Option<TypeId>, call: Option<(ast::ExprId, &ast::Arguments)>, span: Span) -> Operand` | `emit_native/src/lower/extensions.rs:27` |
| `nominal_extension_type(&self, mut t: TypeId) -> Option<Ty>` | `emit_js/src/extension_type.rs:207` |
| `resolved_ext_type_member(&self, resolved: &Resolved) -> Option<(ClassId, MemberRef)>` | `emit_js/src/extension_type.rs:144` |
| `try_extension_get(&mut self, recv: &Js, recv_ty: &Ty, name: &str) -> Option<(Js, Ty)>` | `emit_js/src/expr.rs:4351` |
| `emit_member_get(&mut self, recv: &Js, recv_ty: &Ty, name: &str, member: Option<Member>) -> (Js, Ty)` | `emit_js/src/expr.rs:4184` |
| `common_ty_in_scope(&self, id: dartforge_types::table::TypeId) -> Option<Ty>` | `emit_js/src/expr.rs:835` |
| `seen_value_check(&self, js: Js, e: Option<ExprId>, nominal: Option<Ty>, recv_ty: &Ty, name: &str, result: &Ty, read: bool) -> Js` | `emit_js/src/expr.rs:5411` |
| `is_method(&self, program: &dartforge_elements::model::Program) -> bool` | `types/src/resolved.rs:121` |
| `is_class_getter(&self, program: &dartforge_elements::model::Program) -> bool` | `types/src/resolved.rs:135` |
| `is_larger_than(&self, t: TypeId, limit: usize) -> bool` | `types/src/table.rs:306` |

`ExtensionSite::Called(ExprId, usize)`, `CalledValues`, `CalledValue`: `types/src/resolved.rs:20-140`.

Linhas de `docs/PENDENCIAS.md`, todas "com código":

| Linha |
|---|
| FE123 (#463): a chamada de uma expressão cujo tipo é uma variável de tipo ficava `dynamic` |
| N361 (#493): a chamada de um valor perde os argumentos de tipo no nativo |
| FE121 (#438): recusa do `call` de uma extensão sobre um tipo que pode ser nulo, e `call` da classe em lugar do dela |
| FE135 (#508): recusa do `call` que é um *getter*, e leitura de `o.f` antes dos argumentos |
| JS363 (#545): a escrita composta de uma local usava o tipo do escopo do emissor |

## 10. Diffs

Sem os programas do corpus e as rejeições, que estão em `target/tmp-js-infer/saved/`.

```diff
### fe123
diff --git a/crates/types/src/inference/calls.rs b/crates/types/src/inference/calls.rs
--- a/crates/types/src/inference/calls.rs
+++ b/crates/types/src/inference/calls.rs
@@ -1078,11 +1078,13 @@ fn invoke_value(
             // (`function_expression_invocation_resolver.dart:80-95`). A call by name
             // or property (`tValue('')`) is rewritten by `MethodInvocationResolver`,
             // which takes it to the bound (`_rewriteAsFunctionExpressionInvocation`,
-            // `resolveToBound`).
-            if matches!(
-                inf.table.get(t_nn),
-                Type::TypeParameter { .. } | Type::Intersection { .. }
-            ) && let ExprKind::Call { target, .. } = &inf.program.unit(cx.unit).ast.expr(e).kind
+            // `resolveToBound`). The CFE takes all of them to the bound.
+            if !inf.table.for_compile
+                && matches!(
+                    inf.table.get(t_nn),
+                    Type::TypeParameter { .. } | Type::Intersection { .. }
+                )
+                && let ExprKind::Call { target, .. } = &inf.program.unit(cx.unit).ast.expr(e).kind
                 && !matches!(
                     inf.program.unit(cx.unit).ast.expr(*target).kind,
                     ExprKind::Identifier(_) | ExprKind::Property { .. }
### n361
diff --git a/crates/emit_native/src/lower/calls.rs b/crates/emit_native/src/lower/calls.rs
--- a/crates/emit_native/src/lower/calls.rs
+++ b/crates/emit_native/src/lower/calls.rs
@@ -974,6 +974,7 @@ impl<'a, 'c> FnBuilder<'a, 'c> {
         let Some(t) = self.ctx.get_type(self.unit_id, e) else {
             return false;
         };
+        let t = self.bound_of(t);
         match self.ctx.table.get(t) {
             dartforge_types::table::Type::Function { .. } => true,
             dartforge_types::table::Type::Interface { class, .. } => {
@@ -1149,7 +1150,7 @@ impl<'a, 'c> FnBuilder<'a, 'c> {
         // `f.call(…)` on a function value.
         if m_name == "call" && self.is_function_value(*inner_target) {
             let ty = self.ctx.get_type(self.unit_id, *inner_target);
-            if ty == Some(self.ctx.core.dynamic_) {
+            if ty.map(|t| self.bound_of(t)) == Some(self.ctx.core.dynamic_) {
                 return self.call_member_named_call(recv_op, arguments, evaluated);
             }
             return self.call_function_value(recv_op, evaluated);
diff --git a/crates/emit_native/src/lower/closures.rs b/crates/emit_native/src/lower/closures.rs
--- a/crates/emit_native/src/lower/closures.rs
+++ b/crates/emit_native/src/lower/closures.rs
@@ -1192,18 +1192,17 @@ impl<'a, 'c> FnBuilder<'a, 'c> {
         {
             return self.call_typed_closure(callee, evaluated, &reprs, ret, abi);
         }
-        let tuple = self.value_call_tuple(typ, call);
+        let tuple = self.value_call_tuple(call);
         self.call_uniform_closure(callee, evaluated, tuple)
     }
 
-    /// The type argument tuple that the call `call` of a function value
-    /// passes in the hidden slot: the written ones (`f<int>(…)`); without them, those
-    /// deduced by matching the generic static type of the value (`ty`,
-    /// `R Function<X…>(…)`) with that of the call and those of the arguments, as
-    /// inference did (what cannot be deduced stays `dynamic`). `0` (none) when
-    /// the value is not generic: the generic closure called this way uses the bounds.
-    fn value_call_tuple(&mut self, typ: Option<TypeId>, call: Option<ExprId>) -> Operand {
-        use dartforge_types::table::Type as T;
+    /// The type argument tuple that the call `call` of a function value passes in the
+    /// hidden slot: the written ones (`f<int>(…)`), or those that inference gave it. It
+    /// records them for every call of a generic function (`calls::invoke`), also where
+    /// the type of the value is a type variable or that of an object whose `call` is a
+    /// getter. `0` (none) for the others: a generic closure called as `dynamic` or as a
+    /// `Function` uses the bounds.
+    fn value_call_tuple(&mut self, call: Option<ExprId>) -> Operand {
         let zero = Operand::Constant(Constant::Int(0));
         let Some(expr) = call else { return zero };
         let unit_ast = &self.ctx.program.unit(self.unit_id).ast;
@@ -1216,68 +1215,21 @@ impl<'a, 'c> FnBuilder<'a, 'c> {
             r.text = format!("L<{}>", r.text);
             return self.recipe_rti(&r);
         }
-        let Some(t) = typ else { return zero };
-        let T::Function {
-            type_params,
-            ret,
-            positional,
-            optional,
-            named,
-            ..
-        } = self.ctx.table.get(t).clone()
+        let Some(inferred) = self.ctx.bodies.units[self.unit_id.0 as usize]
+            .instantiation(arguments.span.start)
+            .filter(|t| !t.is_empty())
         else {
             return zero;
         };
-        if type_params.is_empty() {
-            return zero;
-        }
-        // The type arguments inference instantiated the call with (the
-        // bounds of a local generic function called without any, the context).
-        if let Some(inferred) = self.ctx.bodies.units[self.unit_id.0 as usize]
-            .instantiation(arguments.span.start)
-            .filter(|t| t.len() == type_params.len())
-        {
-            let mut r = super::rti::Recipe {
-                text: "L<".to_string(),
-                variables: false,
-            };
-            for (i, &t) in inferred.to_vec().iter().enumerate() {
-                if i > 0 {
-                    r.text.push(',');
-                }
-                let x = self.type_recipe(t);
-                r.text.push_str(&x.text);
-                r.variables |= x.variables;
-            }
-            r.text.push('>');
-            return self.recipe_rti(&r);
-        }
-        let mut found_items: Vec<Option<TypeId>> = vec![None; type_params.len()];
-        if let Some(real) = self.ctx.get_type_raw(self.unit_id, expr) {
-            self.unify(ret, real, &type_params, &mut found_items);
-        }
-        let mut positionals = positional.iter().chain(optional.iter());
-        for a in arguments.args.iter() {
-            let decl = match a.name {
-                Some(n) => named
-                    .iter()
-                    .find(|(s, _, _)| *s == n.sym)
-                    .map(|(_, t, _)| *t),
-                None => positionals.next().copied(),
-            };
-            if let (Some(d), Some(real)) = (decl, self.ctx.get_type_raw(self.unit_id, a.value)) {
-                self.unify(d, real, &type_params, &mut found_items);
-            }
-        }
         let mut r = super::rti::Recipe {
             text: "L<".to_string(),
             variables: false,
         };
-        for (i, found) in found_items.iter().enumerate() {
+        for (i, &t) in inferred.to_vec().iter().enumerate() {
             if i > 0 {
                 r.text.push(',');
             }
-            let x = self.type_recipe(found.unwrap_or(self.ctx.core.dynamic_));
+            let x = self.type_recipe(t);
             r.text.push_str(&x.text);
             r.variables |= x.variables;
         }
### fe121
diff --git a/crates/types/src/inference/calls.rs b/crates/types/src/inference/calls.rs
--- a/crates/types/src/inference/calls.rs
+++ b/crates/types/src/inference/calls.rs
@@ -9,7 +9,7 @@ use super::expr::{
     self, NameRef, TypeRef, infer, infer_free, record_type, resolve_name, resolver, the_receiver,
     type_reference,
 };
-use super::members::Search;
+use super::members::{InterfaceMember, Search};
 use crate::codes::*;
 use crate::constraints::{GenericInferrer, instantiate_function};
 use crate::resolved::Resolved;
@@ -952,6 +952,60 @@ fn closure_with_set(inf: &mut BodyInferrer<'_>, cx: &Body, argument: ExprId, par
     }
 }
 
+/// The `call` of an extension that applies to `t`, which may be null. The front end
+/// of the compilers looks for it before the `call` that `t` has without the null
+/// (`findInterfaceMember`, 3.14.5 `inference_visitor_base.dart:1440-1461`), and the
+/// analyzer only where `t` is `Null`.
+fn nullable_call(inf: &mut BodyInferrer<'_>, cx: &Body, t: TypeId) -> Option<InterfaceMember> {
+    let null = matches!(inf.table.get(t), Type::Null);
+    if !null && !(inf.table.for_compile && inf.receiver_may_be_null(t)) {
+        return None;
+    }
+    let call = inf.sym.call?;
+    inf.extension_ambiguity = None;
+    inf.extension_member(cx.lib, t, call, false)
+}
+
+/// `value(…)` in `e`, where `m` is the getter `call` of an extension: what it returns
+/// is called as any other value (`_inferExtensionInvocation`, 3.14.5
+/// `inference_visitor_base.dart:2677`). `None` when that cannot be called.
+fn invoke_extension_getter(
+    inf: &mut BodyInferrer<'_>,
+    cx: &mut Body,
+    e: ExprId,
+    m: &InterfaceMember,
+    args: &ast::Arguments,
+    ctx: TypeId,
+    explicit: Option<Vec<TypeId>>,
+) -> Option<(TypeId, TypeId)> {
+    let value = inf.resolve_to_bound(m.ty);
+    let called = match inf.table.get(value).clone() {
+        Type::Dynamic
+        | Type::Function {
+            nullable: false, ..
+        } => value,
+        Type::Interface {
+            class,
+            nullable: false,
+            ..
+        } if Some(class) == inf.core.function_class => inf.core.dynamic_,
+        Type::Interface {
+            nullable: false, ..
+        } => {
+            let call = inf.sym.call?;
+            let member = inf.interface_member(value, call, false)?;
+            if !member.method {
+                return None;
+            }
+            inf.implicit_call = true;
+            member.ty
+        }
+        _ => return None,
+    };
+    expr::resolve_member(inf, cx, e, m);
+    Some(invoke(inf, cx, called, args, ctx, explicit))
+}
+
 /// Invokes a value of type `t` (function, object with `call`, `dynamic`).
 fn invoke_value(
     inf: &mut BodyInferrer<'_>,
@@ -984,16 +1038,28 @@ fn invoke_value(
     // result is `dynamic` (not `Never`: there is no dead code after it).
     // `null(…)` with an extension's `call` that applies to `Null`
     // (`extension on Object? { call() … }`): that member.
-    if matches!(inf.table.get(t), Type::Null)
-        && let Some(call) = inf.sym.call
-        && let Search::Finding(m) = inf.lookup_member(cx.lib, t, call, false)
-        && m.of_extension
-        && m.method
-    {
-        super::expr::resolve_member(inf, cx, e, &m);
-        inf.arity_target = tgt;
-        inf.implicit_call = true;
-        return invoke(inf, cx, m.ty, args, ctx, explicit);
+    if let Some(m) = nullable_call(inf, cx, t) {
+        if m.method {
+            super::expr::resolve_member(inf, cx, e, &m);
+            inf.arity_target = tgt;
+            inf.implicit_call = true;
+            return invoke(inf, cx, m.ty, args, ctx, explicit);
+        }
+        if inf.table.for_compile {
+            inf.arity_target = tgt;
+            if let Some(r) = invoke_extension_getter(inf, cx, e, &m, args, ctx, explicit) {
+                return r;
+            }
+            inf.arity_target = None;
+            if let ExprKind::Call { target, .. } = &inf.program.unit(cx.unit).ast.expr(e).kind {
+                let sp = inf.span_expr(cx.unit, *target);
+                inf.warning_with_code(dartforge_diagnostics::codes::compile_time_error::INVOCATION_OF_NON_FUNCTION_EXPRESSION, sp, &[]);
+            }
+            for a in args.args.iter() {
+                infer_free(inf, cx, a.value);
+            }
+            return (inf.table.invalid(inf.core.dynamic_), t);
+        }
     }
     if matches!(inf.table.get(t), Type::Null)
         && let ExprKind::Call { target, .. } = &inf.program.unit(cx.unit).ast.expr(e).kind
@@ -1190,13 +1256,14 @@ fn invoke_value(
                     }
                     if !m.method {
                         // The CFE calls what the extension's getter returns.
-                        if inf.table.for_compile
-                            && m.of_extension
-                            && matches!(inf.table.get(m.ty), Type::Function { .. })
-                        {
-                            super::expr::resolve_member(inf, cx, e, &m);
+                        if inf.table.for_compile && m.of_extension {
                             inf.arity_target = tgt;
-                            return invoke(inf, cx, m.ty, args, ctx, explicit);
+                            if let Some(r) =
+                                invoke_extension_getter(inf, cx, e, &m, args, ctx, explicit)
+                            {
+                                return r;
+                            }
+                            inf.arity_target = None;
                         }
                         return call_not_method(inf, cx);
                     }
diff --git a/crates/types/src/inference/members.rs b/crates/types/src/inference/members.rs
--- a/crates/types/src/inference/members.rs
+++ b/crates/types/src/inference/members.rs
@@ -671,6 +671,20 @@ impl<'a> BodyInferrer<'a> {
         name: SymbolId,
         setter: bool,
     ) -> bool {
+        if !self.receiver_may_be_null(recv) {
+            return false;
+        }
+        let o = self.core.object;
+        if self.interface_member(o, name, setter).is_some() {
+            return false;
+        }
+        self.extension_member(lib, recv, name, setter).is_none()
+    }
+
+    /// A receiver of type `recv` gives only the members of `Object` and those of the
+    /// extensions on its own type, because it may be null (the CFE's
+    /// `!hasNonObjectMemberAccess`).
+    pub(crate) fn receiver_may_be_null(&mut self, recv: TypeId) -> bool {
         match self.table.get(recv) {
             Type::Dynamic | Type::Never | Type::Void => return false,
             // `type_property_resolver.dart:91-96`: an extension type is nullable
@@ -709,14 +723,7 @@ impl<'a> BodyInferrer<'a> {
         if self.table.for_compile && self.bounded_by_extension_type(recv) {
             return false;
         }
-        if self.the_is_unknown(recv) || self.is_non_nullable(recv) {
-            return false;
-        }
-        let o = self.core.object;
-        if self.interface_member(o, name, setter).is_some() {
-            return false;
-        }
-        self.extension_member(lib, recv, name, setter).is_none()
+        !self.the_is_unknown(recv) && !self.is_non_nullable(recv)
     }
 
     /// `t` is a type parameter without a written `?` whose (resolved) bound is an
### fe135
diff --git a/crates/emit_js/src/call.rs b/crates/emit_js/src/call.rs
--- a/crates/emit_js/src/call.rs
+++ b/crates/emit_js/src/call.rs
@@ -20,6 +20,9 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         arguments: &ast::Arguments,
         expected: Option<&Ty>,
     ) -> (Js, Ty, Vec<Guard>) {
+        if let Some(r) = self.emit_call_through_getters(node, target, arguments, expected) {
+            return r;
+        }
         if let Some(extension) = self.implicit_call_extension(node, target) {
             let outer = self.before_read.take();
             let (value, ty, guards) = self.emit_called_value(target, arguments);
@@ -534,6 +537,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             // A `call` method of an applicable extension, or a getter whose value
             // is called.
             _ if !fty.is_dynamic()
+                && !matches!(fty, Ty::Never)
                 && !matches!(fty, Ty::Iface { class, .. } if Some(*class) == self.ctx.function_)
                 && self
                     .find_extension_member(fty, "call", false)
@@ -583,7 +587,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
     /// function; any other value is there first. In the first case
     /// [`Self::before_read`] starts here, the arguments join it where they are
     /// written ([`Self::hold_arguments`]) and [`Self::after_arguments`] ends it.
-    fn emit_called_value(
+    pub(crate) fn emit_called_value(
         &mut self,
         target: ExprId,
         arguments: &ast::Arguments,
@@ -609,7 +613,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
     /// The first argument, when `target` is an instance member of a class and one
     /// of `arguments` has to be evaluated before it is read.
     fn read_after_arguments(&self, target: ExprId, arguments: &ast::Arguments) -> Option<ExprId> {
-        let first = arguments.args.first()?.value;
+        let first = self.evaluated_first(arguments)?;
         self.called_receiver(target)?;
         let Some(Resolved::Member {
             class,
@@ -624,9 +628,38 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
             MemberRef::Function(f) => program.function(f).static_,
             MemberRef::Variable(v) => program.variable(v).static_,
         };
+        (!static_ && program.class(*class).kind != ClassKind::ExtensionType).then_some(first)
+    }
+
+    /// The first argument, when one of `arguments` has to be evaluated before what the
+    /// call reads after them.
+    fn evaluated_first(&self, arguments: &ast::Arguments) -> Option<ExprId> {
         let all_wait = (arguments.args.iter()).all(|a| self.value_can_wait(a.value, arguments));
-        (!static_ && program.class(*class).kind != ClassKind::ExtensionType && !all_wait)
-            .then_some(first)
+        (arguments.args.first())
+            .filter(|_| !all_wait)
+            .map(|first| first.value)
+    }
+
+    /// `object`, which the call of `arguments` takes before them and reads after them: a
+    /// temporary, unless it is the value of `written` and that one can wait. Starts
+    /// [`Self::before_read`], as [`Self::emit_called_value`].
+    pub(crate) fn hold_object(
+        &mut self,
+        object: Js,
+        written: Option<ExprId>,
+        arguments: &ast::Arguments,
+    ) -> Js {
+        let Some(call) = self.evaluated_first(arguments) else {
+            return object;
+        };
+        if written.is_some_and(|e| self.value_can_wait(e, arguments)) {
+            self.before_read = Some((call, Vec::new()));
+            return object;
+        }
+        let t = self.temp();
+        let held = format!("{t} = {}", object.at(P_ASSIGN));
+        self.before_read = Some((call, vec![held]));
+        Js::prim(t)
     }
 
     /// The value of `e`, a part of the call of `arguments`, may be taken after the
@@ -704,7 +737,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
 
     /// `js`, a call whose value is [`Self::emit_called_value`], after what runs
     /// before that value is read. `outer` is that of the call around it.
-    fn after_arguments(&mut self, js: Js, outer: Option<(ExprId, Vec<String>)>) -> Js {
+    pub(crate) fn after_arguments(&mut self, js: Js, outer: Option<(ExprId, Vec<String>)>) -> Js {
         let before = std::mem::replace(&mut self.before_read, outer);
         match before {
             Some((_, mut seq)) if !seq.is_empty() => {
diff --git a/crates/emit_js/src/expr.rs b/crates/emit_js/src/expr.rs
--- a/crates/emit_js/src/expr.rs
+++ b/crates/emit_js/src/expr.rs
@@ -5505,6 +5505,7 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         if !matches!(object, Ty::Iface { .. } | Ty::Param { .. })
             || self.ext_type_implicit_call(target).is_some()
             || self.implicit_call_extension(e, target).is_some()
+            || self.goes_through_getters(e)
         {
             return js;
         }
diff --git a/crates/emit_js/src/extension_type.rs b/crates/emit_js/src/extension_type.rs
--- a/crates/emit_js/src/extension_type.rs
+++ b/crates/emit_js/src/extension_type.rs
@@ -32,6 +32,7 @@
 
 use crate::body::{AsyncKind, FnEmitter, OwnParameters, static_member_name};
 use crate::ctx::Ctx;
+use crate::expr::{ExtensionAccess, ExtensionSite, Guard};
 use crate::js::{self, Js, P_ASSIGN, P_PRIMARY, Writer};
 use crate::module::{ModState, finish_body, flush_stmts, function_text, indent};
 use crate::ty::Ty;
@@ -325,6 +326,99 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         }
     }
 
+    /// The call `node` has [`UnitBodyTypes::called_values`].
+    pub(crate) fn goes_through_getters(&self, node: ExprId) -> bool {
+        let unit = self.ctx.bodies.units.get(self.unit.0 as usize);
+        unit.is_some_and(|u| u.called_values.contains_key(&node))
+    }
+
+    /// The call `value(…)` through [`UnitBodyTypes::called_values`]: reads the `call` of
+    /// each value and calls the last one. What the last getter of a class gives, and what
+    /// comes after it, is read after the arguments, as in dart2js and in the DDC
+    /// (`_finishFieldGetterInvocation`, 3.14.5 `inference_visitor_base.dart:3285`).
+    pub(crate) fn emit_call_through_getters(
+        &mut self,
+        node: ExprId,
+        target: ExprId,
+        arguments: &ast::Arguments,
+        expected: Option<&Ty>,
+    ) -> Option<(Js, Ty, Vec<Guard>)> {
+        let ctx = self.ctx;
+        let unit = ctx.bodies.units.get(self.unit.0 as usize)?;
+        let called = unit.called_values.get(&node)?;
+        let program = ctx.program;
+        let outer = self.before_read.take();
+        let (mut value, _, guards) = if called.after_arguments == Some(0) {
+            self.emit_called_value(target, arguments)
+        } else {
+            self.emit_target(target)
+        };
+        let mut result = None;
+        for (i, v) in called.values.iter().enumerate() {
+            let ty = ctx.ty_of(v.ty).subst_prop(&self.shared_params);
+            if called.after_arguments == Some(i + 1) {
+                value = self.hold_object(value, (i == 0).then_some(target), arguments);
+            }
+            let (js, ty) = match &v.call {
+                Some(Resolved::ExtensionMember { extension, .. }) => {
+                    let site = ExtensionSite::Called(node, i);
+                    self.forced_ext = Some(ExtensionAccess(*extension, site));
+                    if v.is_method(program) {
+                        self.emit_method_call(&value, &ty, "call", arguments, expected, false, None)
+                    } else {
+                        let read = self.try_extension_get(&value, &ty, "call");
+                        value = read.expect("getter of the extension").0;
+                        continue;
+                    }
+                }
+                Some(call @ Resolved::Member { class, member, .. })
+                    if call.is_extension_member(program) =>
+                {
+                    let receiver = self.nominal_extension_type(v.ty);
+                    if !v.is_method(program) {
+                        value = self.ext_type_read_on(&value, receiver, *class, *member).0;
+                        continue;
+                    }
+                    match self.resolved_ext_type_member(call) {
+                        Some((owner, member)) => self
+                            .ext_type_call_on(&value, receiver, owner, member, arguments, expected),
+                        // An `external` method is the one of the JavaScript object.
+                        None => self.emit_fn_value_call(&value, &ty, arguments, expected),
+                    }
+                }
+                Some(_) => {
+                    let object = if matches!(ty, Ty::Param { .. }) {
+                        ctx.resolve_param_bound(&ty)
+                    } else {
+                        ty
+                    };
+                    let nominal = self.nominal_extension_type(v.ty);
+                    if !v.is_method(program) {
+                        let (read, seen) = self.emit_member_get(&value, &object, "call", None);
+                        value = self
+                            .seen_value_check(read, None, nominal, &object, "call", &seen, true);
+                        continue;
+                    }
+                    let (js, seen) = self.emit_fn_value_call(&value, &object, arguments, expected);
+                    let js = self.seen_value_check(
+                        js,
+                        Some(node),
+                        nominal,
+                        &object,
+                        "call",
+                        &seen,
+                        false,
+                    );
+                    (js, seen)
+                }
+                None => self.emit_fn_value_call(&value, &ty, arguments, expected),
+            };
+            result = Some((js, ty));
+        }
+        let (js, ty) = result.expect("the last value is called");
+        Some((self.after_arguments(js, outer), ty, guards))
+    }
+
     /// Type arguments of `owner` as seen on the receiver: from the static type
     /// (shared inference) of `recv`, or the parameters themselves when the
     /// receiver is the implicit `this` of a member. Returns the recipes and the
@@ -564,6 +658,21 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         member: MemberRef,
         arguments: &ast::Arguments,
         expected: Option<&Ty>,
+    ) -> (Js, Ty) {
+        let receiver = self.extension_receiver_type(recv_e);
+        self.ext_type_call_on(recv, receiver, owner, member, arguments, expected)
+    }
+
+    /// [`Self::ext_type_call`] of `recv`, whose static type is the extension type
+    /// `receiver`.
+    fn ext_type_call_on(
+        &mut self,
+        recv: &Js,
+        receiver: Option<Ty>,
+        owner: ClassId,
+        member: MemberRef,
+        arguments: &ast::Arguments,
+        expected: Option<&Ty>,
     ) -> (Js, Ty) {
         let fid = match member {
             MemberRef::Function(f)
@@ -572,11 +681,11 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                 f
             }
             _ => {
-                let (g, gty) = self.ext_type_read(recv, recv_e, owner, member);
+                let (g, gty) = self.ext_type_read_on(recv, receiver, owner, member);
                 return self.emit_fn_value_call(&g, &gty, arguments, expected);
             }
         };
-        let (targs, subst) = self.receiver_type_args(recv_e, owner);
+        let (targs, subst) = self.owner_type_args(receiver, owner);
         let f = self.ctx.program.function(fid);
         let key = instance_key(f.kind, self.name(f.name));
         let fty = self.ctx.fn_ty(fid).subst_prop(&subst);
diff --git a/crates/emit_native/src/lower/calls.rs b/crates/emit_native/src/lower/calls.rs
--- a/crates/emit_native/src/lower/calls.rs
+++ b/crates/emit_native/src/lower/calls.rs
@@ -74,6 +74,10 @@ impl<'a, 'c> FnBuilder<'a, 'c> {
             }
         }
 
+        if let Some(r) = self.call_through_getters(ast, expr_id, *target, arguments, expr.span) {
+            return r;
+        }
+
         // `value(args)` resolved to the `call` of an extension
         // (`calloc<Int32>(4)`, the `AllocatorAlloc.call`): the value is the receiver.
         if let Some(Resolved::ExtensionMember { member, .. }) =
@@ -1051,6 +1055,81 @@ impl<'a, 'c> FnBuilder<'a, 'c> {
         Some((value, evaluated))
     }
 
+    /// The call `value(…)` through `UnitBodyTypes::called_values`: reads the `call` of
+    /// each value and calls the last one. What the last getter of a class gives, and what
+    /// comes after it, is read after the arguments.
+    fn call_through_getters(
+        &mut self,
+        ast: &ast::Ast,
+        expr_id: ExprId,
+        target: ExprId,
+        arguments: &ast::Arguments,
+        span: dartforge_diagnostics::Span,
+    ) -> Option<Operand> {
+        let ctx = self.ctx;
+        let called = (ctx.bodies.units[self.unit_id.0 as usize].called_values).get(&expr_id)?;
+        let after = called.after_arguments;
+        let ready = match after {
+            Some(0) => self.value_after_arguments(ast, target, arguments),
+            _ => None,
+        };
+        let (mut value, mut evaluated) = match ready {
+            Some((value, evaluated)) => (value, Some(evaluated)),
+            None => (self.lower_target(ast, target), None),
+        };
+        // The type and the proof are those of `value`, which is not what is called.
+        self.callee_type = None;
+        self.callee_shape_proved = false;
+        for (i, v) in called.values.iter().enumerate() {
+            let method = v.is_method(ctx.program);
+            if evaluated.is_none() && (method || v.call.is_none() || after == Some(i + 1)) {
+                evaluated = Some(self.evaluate_args(ast, &arguments.args));
+            }
+            let args = evaluated.as_deref().unwrap_or_default();
+            let call = Some((expr_id, arguments));
+            match &v.call {
+                Some(Resolved::ExtensionMember { member, .. }) => {
+                    let f = member.0 as usize;
+                    self.extension_access = Some(ExtensionSite::Called(expr_id, i));
+                    let r = if method {
+                        self.call_extension(value, f, args, Some(v.ty), call, span)
+                    } else {
+                        self.read_extension(value, f, Some(v.ty), span)
+                    };
+                    self.extension_access = None;
+                    value = r;
+                }
+                Some(resolved @ Resolved::Member { member, .. }) => {
+                    let receiver = Some(self.bound_of(v.ty));
+                    match self.resolved_member_te(Some(resolved)) {
+                        Some(MemberRef::Function(f)) if method => {
+                            value = self.call_extension(
+                                value,
+                                f.0 as usize,
+                                args,
+                                receiver,
+                                call,
+                                span,
+                            );
+                        }
+                        Some(m) => value = self.read_member_te(value, m, receiver, span),
+                        None => {
+                            value = if method {
+                                self.call_function_value(value, args)
+                            } else {
+                                self.property_by_selector(value, "call", expr_id, span)
+                            };
+                            let arguments = method.then_some(arguments);
+                            self.check_seen_value(receiver, *member, method, arguments, &value);
+                        }
+                    }
+                }
+                _ => value = self.call_function_value(value, args),
+            }
+        }
+        Some(value)
+    }
+
     /// The call `expr_id` of `member`, a member of an extension, with the
     /// arguments still to evaluate: `r.m(…)`, or `r(…)` for a `call`. `access` is
     /// the expression that inference resolved to the member, and `r` the receiver.
diff --git a/crates/emit_native/src/lower/patterns.rs b/crates/emit_native/src/lower/patterns.rs
--- a/crates/emit_native/src/lower/patterns.rs
+++ b/crates/emit_native/src/lower/patterns.rs
@@ -751,7 +751,7 @@ impl<'a, 'c> FnBuilder<'a, 'c> {
                     if member.is_none()
                         && let Some(Resolved::Member { member, .. }) = resolved
                     {
-                        self.check_seen_value(receiver, *member, false, &x);
+                        self.check_seen_value(receiver, *member, false, None, &x);
                     }
                     let x = Matched {
                         value: x,
diff --git a/crates/emit_native/src/lower/typed_entry.rs b/crates/emit_native/src/lower/typed_entry.rs
--- a/crates/emit_native/src/lower/typed_entry.rs
+++ b/crates/emit_native/src/lower/typed_entry.rs
@@ -1258,7 +1258,7 @@ impl<'a, 'c> FnBuilder<'a, 'c> {
             Some(r) => self.ctx.get_type_raw(self.unit_id, r),
             None => self.implicit_receiver(),
         };
-        self.check_seen_value(receiver, read.member, read.called, v);
+        self.check_seen_value(receiver, read.member, read.called, None, v);
     }
 
     /// The same of `v`, what the operator of the compound assignment in progress
@@ -1272,23 +1272,33 @@ impl<'a, 'c> FnBuilder<'a, 'c> {
             return;
         };
         let receiver = unit.compound_receivers.get(&e).copied();
-        self.check_seen_value(receiver, *member, true, v);
+        self.check_seen_value(receiver, *member, true, None, v);
     }
 
     /// The covariance check of `v`, that `member` of an object of static type
-    /// `receiver` gave, or what the call of it returned (`called`).
+    /// `receiver` gave, or what the call of it returned (`called`). `arguments` are those
+    /// of the call, for the type arguments of a generic method.
     pub(super) fn check_seen_value(
         &mut self,
         receiver: Option<TypeId>,
         member: MemberRef,
         called: bool,
+        arguments: Option<&ast::Arguments>,
         v: &Operand,
     ) {
         if self.is_terminated() || !self.is_contravariant(member, called) {
             return;
         }
-        let Some(seen) = receiver.and_then(|r| self.seen_type(r, member, called, HashMap::new()))
-        else {
+        let mut of_call = HashMap::new();
+        if let (Some(arguments), MemberRef::Function(f)) = (arguments, member)
+            && let Some(o) = self.ctx.outline.functions.get(f.0 as usize)
+            && let Some(types) = self.ctx.bodies.units[self.unit_id.0 as usize]
+                .instantiation(arguments.span.start)
+                .filter(|types| !types.is_empty())
+        {
+            of_call = self.replacements(&o.type_params, types);
+        }
+        let Some(seen) = receiver.and_then(|r| self.seen_type(r, member, called, of_call)) else {
             return;
         };
         let rti = self.recipe_rti(&seen);
diff --git a/crates/js_ir/src/lower.rs b/crates/js_ir/src/lower.rs
--- a/crates/js_ir/src/lower.rs
+++ b/crates/js_ir/src/lower.rs
@@ -1215,6 +1215,9 @@ impl<'a> Lower<'a> {
         if let Some(Resolved::Constructor(f)) = self.resolved(e) {
             return self.construct(e, *f, args);
         }
+        if self.types.called_values.contains_key(&e) {
+            return refuse("call through a getter");
+        }
         // The receiver, `None` for the implicit `this`.
         let selector = match &self.ast.expr(target).kind {
             ExprKind::Identifier(_) => None,
diff --git a/crates/types/src/inference/calls.rs b/crates/types/src/inference/calls.rs
--- a/crates/types/src/inference/calls.rs
+++ b/crates/types/src/inference/calls.rs
@@ -12,7 +12,7 @@ use super::expr::{
 use super::members::{InterfaceMember, Search};
 use crate::codes::*;
 use crate::constraints::{GenericInferrer, instantiate_function};
-use crate::resolved::Resolved;
+use crate::resolved::{CalledValue, CalledValues, MemberRef, Resolved};
 use crate::table::{Type, TypeId, TypeParamId};
 use dartforge_diagnostics::Span;
 use dartforge_elements::model::{ClassId, ClassKind, Element, FunctionElementId, FunctionKind};
@@ -966,46 +966,204 @@ fn nullable_call(inf: &mut BodyInferrer<'_>, cx: &Body, t: TypeId) -> Option<Int
     inf.extension_member(cx.lib, t, call, false)
 }
 
-/// `value(…)` in `e`, where `m` is the getter `call` of an extension: what it returns
-/// is called as any other value (`_inferExtensionInvocation`, 3.14.5
-/// `inference_visitor_base.dart:2677`). `None` when that cannot be called.
-fn invoke_extension_getter(
-    inf: &mut BodyInferrer<'_>,
-    cx: &mut Body,
-    e: ExprId,
-    m: &InterfaceMember,
-    args: &ast::Arguments,
-    ctx: TypeId,
-    explicit: Option<Vec<TypeId>>,
-) -> Option<(TypeId, TypeId)> {
-    let value = inf.resolve_to_bound(m.ty);
-    let called = match inf.table.get(value).clone() {
+/// What a value of type `t` is called as, when that is not through a `call`: its
+/// function type, `dynamic` or `Never`.
+fn called_as_it_is(inf: &BodyInferrer<'_>, t: TypeId) -> Option<TypeId> {
+    let value = inf.resolve_to_bound(t);
+    match inf.table.get(value) {
         Type::Dynamic
+        | Type::Never
         | Type::Function {
             nullable: false, ..
-        } => value,
+        } => Some(value),
         Type::Interface {
             class,
             nullable: false,
             ..
-        } if Some(class) == inf.core.function_class => inf.core.dynamic_,
-        Type::Interface {
-            nullable: false, ..
-        } => {
-            let call = inf.sym.call?;
-            let member = inf.interface_member(value, call, false)?;
-            if !member.method {
+        } if Some(*class) == inf.core.function_class => Some(inf.core.dynamic_),
+        _ => None,
+    }
+}
+
+/// The `call` of a value of type `t` that a getter gave.
+fn call_of_value(inf: &mut BodyInferrer<'_>, cx: &Body, t: TypeId) -> Option<InterfaceMember> {
+    let call = inf.sym.call?;
+    let member = if inf.receiver_may_be_null(t) {
+        None
+    } else {
+        let base = inf.resolve_to_bound(t);
+        inf.interface_member(base, call, false)
+    };
+    let member = member.or_else(|| inf.extension_member(cx.lib, t, call, false));
+    inf.extension_ambiguity = None;
+    member
+}
+
+/// The call `e` is `o.f(…)`, or `f(…)` for `this.f(…)`, and reads the `f` of an object:
+/// `Some`, with whether `f` is a member of the class of the object, which the front end
+/// reads after the arguments, and not one of an extension or of an extension type.
+///
+/// The front end calls what it gives also through a getter `call` of a class. Any other
+/// value of a class with a `call` that is not a method is not called
+/// (`implicitCallOfNonMethod`, 3.14.5 `inference_visitor_base.dart:3390`).
+fn reads_an_object(inf: &BodyInferrer<'_>, cx: &Body, e: ExprId) -> Option<bool> {
+    let a = &inf.program.unit(cx.unit).ast;
+    let ExprKind::Call { target, .. } = &a.expr(e).kind else {
+        return None;
+    };
+    let resolved = inf.body_types.units[cx.unit.0 as usize].get_resolved(*target)?;
+    match &a.expr(*target).kind {
+        ExprKind::Property { target: o, .. } => {
+            if matches!(a.expr(*o).kind, ExprKind::Super) || cx.overlays.contains_key(o) {
+                return None;
+            }
+        }
+        ExprKind::Identifier(_) => {
+            // The member of the extension that has this body is a function called with
+            // the `this`.
+            if matches!(resolved, Resolved::ExtensionMember { extension, .. }
+                if Some(*extension) == cx.extension)
+            {
                 return None;
             }
-            inf.implicit_call = true;
-            member.ty
         }
         _ => return None,
+    }
+    let static_ = match resolved {
+        // The field of a record, which nothing changes.
+        Resolved::Dynamic => false,
+        Resolved::ExtensionMember { member: f, .. }
+        | Resolved::Member {
+            member: MemberRef::Function(f),
+            ..
+        } => inf.program.function(*f).static_,
+        Resolved::Member {
+            member: MemberRef::Variable(v),
+            ..
+        } => inf.program.variable(*v).static_,
+        _ => return None,
+    };
+    let of_class =
+        matches!(resolved, Resolved::Member { .. }) && !resolved.is_extension_member(inf.program);
+    (!static_).then_some(of_class)
+}
+
+/// Records the values that the call `e` goes through, for a backend
+/// ([`crate::resolved::UnitBodyTypes::called_values`]).
+fn record_called_values(
+    inf: &mut BodyInferrer<'_>,
+    cx: &Body,
+    e: ExprId,
+    values: Vec<CalledValue>,
+) {
+    if !inf.table.for_compile {
+        return;
+    }
+    let last = (values.iter()).rposition(|v| v.is_class_getter(inf.program));
+    let after_arguments = match last {
+        Some(last) => Some(last + 1),
+        None => (reads_an_object(inf, cx, e) == Some(true)).then_some(0),
     };
-    expr::resolve_member(inf, cx, e, m);
+    // One getter of a value that is there before the arguments needs no entry.
+    let needed = after_arguments.is_some() || values.len() != 2 || values[1].call.is_some();
+    let recorded = &mut inf.body_types.units[cx.unit.0 as usize].called_values;
+    if needed {
+        let values = values.into_boxed_slice();
+        recorded.insert(
+            e,
+            CalledValues {
+                values,
+                after_arguments,
+            },
+        );
+    } else if !recorded.is_empty() {
+        recorded.remove(&e);
+    }
+}
+
+/// `value(…)` in `e`, where `value` has type `t` and its `call` is the getter or field
+/// `m`: what it gives is called as any other value, also through a `call` that is
+/// another getter (`_inferExtensionInvocation` and `_finishFieldGetterInvocation`,
+/// 3.14.5 `inference_visitor_base.dart:2670` and `:3285`). `None` when that cannot be
+/// called.
+fn invoke_getter(
+    inf: &mut BodyInferrer<'_>,
+    cx: &mut Body,
+    e: ExprId,
+    (t, m): (TypeId, InterfaceMember),
+    args: &ast::Arguments,
+    ctx: TypeId,
+    explicit: Option<Vec<TypeId>>,
+) -> Option<(TypeId, TypeId)> {
+    let first = m.clone();
+    let (mut ty, mut member) = (t, m);
+    let mut values = Vec::new();
+    let called = loop {
+        // The field `call` of a record (`recordCallNotCallable`).
+        if matches!(member.resolved, Resolved::Dynamic) {
+            return None;
+        }
+        values.push(CalledValue {
+            ty,
+            call: Some(member.resolved),
+            extension_arguments: member.extension_arguments,
+        });
+        ty = member.ty;
+        if member.method {
+            inf.implicit_call = true;
+            break ty;
+        }
+        if let Some(function) = called_as_it_is(inf, ty) {
+            values.push(CalledValue {
+                ty,
+                call: None,
+                extension_arguments: Box::default(),
+            });
+            break function;
+        }
+        // `List<List<T>> get call` of an extension on `List<T>` has no end, and
+        // `(T, T) get call` of one on `T` doubles the type at each step.
+        if values.len() == 1000 || inf.table.is_larger_than(ty, 1000) {
+            return None;
+        }
+        member = call_of_value(inf, cx, ty)?;
+    };
+    if first.of_extension {
+        expr::resolve_member(inf, cx, e, &first);
+    }
+    record_called_values(inf, cx, e, values);
+    if matches!(inf.table.get(called), Type::Never) {
+        for a in args.args.iter() {
+            infer_free(inf, cx, a.value);
+        }
+        return Some((inf.core.never, called));
+    }
     Some(invoke(inf, cx, called, args, ctx, explicit))
 }
 
+/// The call `e` of a value of type `t` that cannot be called: reported at the value,
+/// with the invalid result.
+fn not_callable(
+    inf: &mut BodyInferrer<'_>,
+    cx: &mut Body,
+    e: ExprId,
+    t: TypeId,
+    args: &ast::Arguments,
+) -> (TypeId, TypeId) {
+    if let ExprKind::Call { target, .. } = &inf.program.unit(cx.unit).ast.expr(e).kind {
+        let sp = inf.span_expr(cx.unit, *target);
+        inf.warning_with_code(
+            dartforge_diagnostics::codes::compile_time_error::INVOCATION_OF_NON_FUNCTION_EXPRESSION,
+            sp,
+            &[],
+        );
+    }
+    for a in args.args.iter() {
+        infer_free(inf, cx, a.value);
+    }
+    (inf.table.invalid(inf.core.dynamic_), t)
+}
+
 /// Invokes a value of type `t` (function, object with `call`, `dynamic`).
 fn invoke_value(
     inf: &mut BodyInferrer<'_>,
@@ -1018,6 +1176,11 @@ fn invoke_value(
 ) -> (TypeId, TypeId) {
     // The arity target only applies if the invocation actually happens.
     let tgt = inf.arity_target.take();
+    // A closure body may be inferred more than once.
+    let recorded = &mut inf.body_types.units[cx.unit.0 as usize].called_values;
+    if !recorded.is_empty() {
+        recorded.remove(&e);
+    }
     if let ExprKind::Call { target, .. } = &inf.program.unit(cx.unit).ast.expr(e).kind {
         let tgt = *target;
         if !matches!(
@@ -1047,18 +1210,11 @@ fn invoke_value(
         }
         if inf.table.for_compile {
             inf.arity_target = tgt;
-            if let Some(r) = invoke_extension_getter(inf, cx, e, &m, args, ctx, explicit) {
+            if let Some(r) = invoke_getter(inf, cx, e, (t, m), args, ctx, explicit) {
                 return r;
             }
             inf.arity_target = None;
-            if let ExprKind::Call { target, .. } = &inf.program.unit(cx.unit).ast.expr(e).kind {
-                let sp = inf.span_expr(cx.unit, *target);
-                inf.warning_with_code(dartforge_diagnostics::codes::compile_time_error::INVOCATION_OF_NON_FUNCTION_EXPRESSION, sp, &[]);
-            }
-            for a in args.args.iter() {
-                infer_free(inf, cx, a.value);
-            }
-            return (inf.table.invalid(inf.core.dynamic_), t);
+            return not_callable(inf, cx, e, t, args);
         }
     }
     if matches!(inf.table.get(t), Type::Null)
@@ -1169,16 +1325,8 @@ fn invoke_value(
             // class or of an extension): `callElement.kind != METHOD`
             // (`function_expression_invocation_resolver.dart:96-103`), reported at
             // the function, with the invalid result.
-            let call_not_method = |inf: &mut BodyInferrer<'_>, cx: &mut Body| -> (TypeId, TypeId) {
-                if let ExprKind::Call { target, .. } = &inf.program.unit(cx.unit).ast.expr(e).kind {
-                    let sp = inf.span_expr(cx.unit, *target);
-                    inf.warning_with_code(dartforge_diagnostics::codes::compile_time_error::INVOCATION_OF_NON_FUNCTION_EXPRESSION, sp, &[]);
-                }
-                for a in args.args.iter() {
-                    infer_free(inf, cx, a.value);
-                }
-                (inf.table.invalid(inf.core.dynamic_), t)
-            };
+            let call_not_method =
+                |inf: &mut BodyInferrer<'_>, cx: &mut Body| not_callable(inf, cx, e, t, args);
             // `super(…)`: the `call` through the `super` chain (the
             // `TypePropertyResolver` with a `SuperExpression` receiver); without it,
             // `INVOCATION_OF_NON_FUNCTION_EXPRESSION` at the `super` and the type is
@@ -1209,13 +1357,20 @@ fn invoke_value(
             if let Some(call) = inf.sym.call {
                 if let Some(m) = inf.interface_member(t_nn, call, false) {
                     if !m.method {
-                        // So does it with an extension type's getter.
+                        // The CFE calls what an extension type's getter returns, and
+                        // what the one of a class does where the value is read from
+                        // an object.
                         if inf.table.for_compile
-                            && matches!(inf.table.get(t_nn), Type::ExtensionType { .. })
-                            && matches!(inf.table.get(m.ty), Type::Function { .. })
+                            && (m.resolved.is_extension_member(inf.program)
+                                || reads_an_object(inf, cx, e).is_some())
                         {
                             inf.arity_target = tgt;
-                            return invoke(inf, cx, m.ty, args, ctx, explicit);
+                            if let Some(r) =
+                                invoke_getter(inf, cx, e, (t_nn, m), args, ctx, explicit)
+                            {
+                                return r;
+                            }
+                            inf.arity_target = None;
                         }
                         return call_not_method(inf, cx);
                     }
@@ -1259,7 +1414,7 @@ fn invoke_value(
                         if inf.table.for_compile && m.of_extension {
                             inf.arity_target = tgt;
                             if let Some(r) =
-                                invoke_extension_getter(inf, cx, e, &m, args, ctx, explicit)
+                                invoke_getter(inf, cx, e, (t_nn, m), args, ctx, explicit)
                             {
                                 return r;
                             }
@@ -2730,6 +2885,13 @@ pub(crate) fn the_call(
             if let Some((x, ext_args)) = cx.overlays.get(&target).cloned() {
                 if let Some(call) = inf.sym.call {
                     if let Some(m) = inf.explicit_extension_member(x, &ext_args, call, false) {
+                        if inf.table.for_compile && !m.method {
+                            define_target(inf, None, span);
+                            let r = invoke_getter(inf, cx, e, (t, m), args, ctx, explicit);
+                            inf.arity_target = None;
+                            let (r, _) = r.unwrap_or_else(|| not_callable(inf, cx, e, t, args));
+                            return (r, false);
+                        }
                         expr::resolve_member(inf, cx, e, &m);
                         define_target(inf, None, span);
                         let (r, _) = invoke(inf, cx, m.ty, args, ctx, explicit);
diff --git a/crates/types/src/resolved.rs b/crates/types/src/resolved.rs
--- a/crates/types/src/resolved.rs
+++ b/crates/types/src/resolved.rs
@@ -20,6 +20,9 @@ pub enum ExtensionSite {
     Expression(ast::ExprId),
     Compound(ast::ExprId),
     Pattern(ast::PatternId),
+    /// The `call` of the value of this index among the
+    /// [`UnitBodyTypes::called_values`] of a call.
+    Called(ast::ExprId, usize),
     Lexical,
 }
 
@@ -88,6 +91,53 @@ impl Resolved {
     }
 }
 
+/// What a call `value(…)` goes through ([`UnitBodyTypes::called_values`]).
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct CalledValues {
+    /// First `value`, then what the `call` of each one gives, until one that is called
+    /// as it is or whose `call` is a method.
+    pub values: Box<[CalledValue]>,
+    /// The first value that is read after the arguments: what the last getter or field
+    /// of a class gives. `0` when that is `value` itself (`o.f(…)`).
+    pub after_arguments: Option<usize>,
+}
+
+/// One of the values that a call `value(…)` goes through ([`CalledValues`]).
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct CalledValue {
+    /// The static type of the value, with the extension types.
+    pub ty: TypeId,
+    /// The `call` of the value: a member of a class, of an extension type or of an
+    /// extension. `None` when the value is called as it is: a function, or one of type
+    /// `Function`, `dynamic` or `Never`.
+    pub call: Option<Resolved>,
+    /// The type arguments of the extension that has the `call`.
+    pub extension_arguments: Box<[TypeId]>,
+}
+
+impl CalledValue {
+    /// The `call` is a method, which the call runs. Any other is read, and what it
+    /// gives is called.
+    pub fn is_method(&self, program: &dartforge_elements::model::Program) -> bool {
+        match &self.call {
+            Some(
+                Resolved::Member {
+                    member: MemberRef::Function(f),
+                    ..
+                }
+                | Resolved::ExtensionMember { member: f, .. },
+            ) => program.function(*f).kind == dartforge_elements::model::FunctionKind::Function,
+            _ => false,
+        }
+    }
+
+    /// The `call` is a getter or a field of a class.
+    pub fn is_class_getter(&self, program: &dartforge_elements::model::Program) -> bool {
+        matches!(&self.call, Some(call @ Resolved::Member { .. }) if !call.is_extension_member(program))
+            && !self.is_method(program)
+    }
+}
+
 /// The conversion of a value to the function that the place written expects
 /// ([`UnitBodyTypes::written_functions`]): the tear-off of its `call`, the
 /// instantiation of a generic function, or both, in this order.
@@ -245,6 +295,11 @@ pub struct UnitBodyTypes {
     /// of the operator of `x op= e`, `++x` and `x++`, by that expression. Only
     /// for a backend: the analyzer does not convert them.
     pub written_functions: std::collections::HashMap<ast::ExprId, WrittenFunction>,
+    /// The values that the call `value(…)` goes through, when the `call` of `value` is
+    /// a getter. Only in a compilation, and not where the resolution of the call and the
+    /// type of `value` are enough for a backend: the getter is of an extension or of an
+    /// extension type, and gives a value called as it is.
+    pub called_values: std::collections::HashMap<ast::ExprId, CalledValues>,
     /// The type of the parameter that receives each argument (the
     /// `staticParameterElement.type`), by the argument expression (the value of
     /// a named argument): that of the already instantiated invoked type. Of an
@@ -324,6 +379,9 @@ impl UnitBodyTypes {
                 .compound_extension_members
                 .get(&e)
                 .map(|(_, args)| args),
+            ExtensionSite::Called(e, i) => (self.called_values.get(&e))
+                .and_then(|called| called.values.get(i))
+                .map(|value| &value.extension_arguments),
             ExtensionSite::Lexical => None,
         }
         .map(Box::as_ref)
@@ -358,6 +416,7 @@ impl UnitBodyTypes {
             implicit_calls: std::collections::HashSet::new(),
             implicit_call_instantiations: std::collections::HashMap::new(),
             written_functions: std::collections::HashMap::new(),
+            called_values: std::collections::HashMap::new(),
             parameter_types: std::collections::HashMap::new(),
             write_types: std::collections::HashMap::new(),
             index_write_types: std::collections::HashMap::new(),
@@ -402,6 +461,7 @@ impl UnitBodyTypes {
             && self.implicit_calls.is_empty()
             && self.implicit_call_instantiations.is_empty()
             && self.written_functions.is_empty()
+            && self.called_values.is_empty()
             && self.parameter_types.is_empty()
             && self.write_types.is_empty()
             && self.index_write_types.is_empty()
diff --git a/crates/types/src/table.rs b/crates/types/src/table.rs
--- a/crates/types/src/table.rs
+++ b/crates/types/src/table.rs
@@ -300,6 +300,21 @@ fn type_children(t: &Type, out: &mut Vec<TypeId>) {
     }
 }
 
+impl TypeTable {
+    /// Whether `t`, written in full, has more than `limit` types in it. Looks at no
+    /// more than those.
+    pub fn is_larger_than(&self, t: TypeId, limit: usize) -> bool {
+        let mut pending = vec![t];
+        for _ in 0..limit {
+            let Some(t) = pending.pop() else {
+                return false;
+            };
+            type_children(self.get(t), &mut pending);
+        }
+        !pending.is_empty()
+    }
+}
+
 /// Whether `f` holds for some of the types `t` is made of.
 fn type_children_any(t: &Type, f: &mut dyn FnMut(TypeId) -> bool) -> bool {
     match t {
diff --git a/crates/world/src/impact.rs b/crates/world/src/impact.rs
--- a/crates/world/src/impact.rs
+++ b/crates/world/src/impact.rs
@@ -1198,6 +1198,28 @@ fn use_called_extension_type(m: &mut Engine<'_>, ctx: &Context, value: ExprId) {
     use_extension_type_member(m, of, "call", from);
 }
 
+/// The members of extensions and of extension types that the call `e` runs through the
+/// getters of its values. (`call` of a class is always live.)
+fn use_called_values(m: &mut Engine<'_>, ctx: &Context, e: ExprId) {
+    let program = m.e.program;
+    let unit = m.e.bodies.units.get(ctx.unit.0 as usize);
+    let Some(called) = unit.and_then(|u| u.called_values.get(&e)) else {
+        return;
+    };
+    for value in &called.values {
+        match &value.call {
+            Some(Resolved::ExtensionMember { member, .. }) => m.use_function(*member),
+            Some(
+                call @ Resolved::Member {
+                    member: MemberRef::Function(f),
+                    ..
+                },
+            ) if call.is_extension_member(program) => m.use_function(*f),
+            _ => {}
+        }
+    }
+}
+
 /// Uses the `call` of each extension type whose value becomes a function at
 /// `id` without the source naming it: the conversion of the expression itself
 /// (`void Function() f = value;`) and the one of a value that no expression has
@@ -2426,6 +2448,7 @@ fn deferred_entry(m: &mut Engine<'_>, ctx: &Context, id: ExprId) -> bool {
         ExprKind::Call { target, arguments } => match access(m, unwrapped_callee(ast, *target)) {
             Some((prefix, name)) => {
                 use_called_extension_type(m, ctx, *target);
+                use_called_values(m, ctx, id);
                 (prefix, name, Some(arguments))
             }
             None => return false,
@@ -2802,6 +2825,7 @@ fn uses(m: &mut Engine<'_>, ctx: &Context, id: ExprId) {
                 m.create(c, "", false);
             }
             use_called_extension_type(m, ctx, *target);
+            use_called_values(m, ctx, id);
             // SDK: `JS_CLASS_REF(C)` hands the class to a JS *template*, which
             // extends or constructs it (`class _Record extends #`, `new #(…)`):
             // the class counts as instantiated.
### js363
diff --git a/crates/emit_js/src/expr.rs b/crates/emit_js/src/expr.rs
--- a/crates/emit_js/src/expr.rs
+++ b/crates/emit_js/src/expr.rs
@@ -8672,6 +8672,19 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
         Js::new(code, P_COMMA).paren()
     }
 
+    /// The type of the value that a compound assignment reads from `target`, a local:
+    /// the scope of the emitter has the type declared, or that of the first value. That
+    /// of a type variable promoted to an intersection is the promoted one, as in
+    /// [`Self::receiver_ty`].
+    fn compound_read_type(&self, target: ExprId) -> Option<Ty> {
+        let unit = self.ctx.bodies.units.get(self.unit.0 as usize)?;
+        let mut read = *unit.compound_reads.get(&target)?;
+        if let dartforge_types::table::Type::Intersection { bound, .. } = self.ctx.table.get(read) {
+            read = *bound;
+        }
+        self.common_ty_in_scope(read)
+    }
+
     fn emit_compound_inner(
         &mut self,
         target: ExprId,
@@ -8703,7 +8716,10 @@ impl<'m, 'a> FnEmitter<'m, 'a> {
                     Some(read) => read,
                     None => self.emit_expr(target, None),
                 };
-                let rt = self.receiver_ty(target, rt);
+                let rt = match self.compound_read_type(target) {
+                    Some(read) => read,
+                    None => self.receiver_ty(target, rt),
+                };
                 let tgt = target;
                 (
                     r,
diff --git a/crates/types/src/inference/expr.rs b/crates/types/src/inference/expr.rs
--- a/crates/types/src/inference/expr.rs
+++ b/crates/types/src/inference/expr.rs
@@ -6417,6 +6417,10 @@ fn read_for_write(
                     write_in_guard(inf, cx, id, n.span);
                     write_in_primary(inf, cx, id, n.span);
                     let t = read_local(inf, cx, id, n.span);
+                    if inf.table.for_compile {
+                        let unit = &mut inf.body_types.units[cx.unit.0 as usize];
+                        unit.compound_reads.insert(tgt, t);
+                    }
                     let decl = cx.local(id).ty;
                     (t, decl, Some(id))
                 }
diff --git a/crates/types/src/resolved.rs b/crates/types/src/resolved.rs
--- a/crates/types/src/resolved.rs
+++ b/crates/types/src/resolved.rs
@@ -350,6 +350,9 @@ pub struct UnitBodyTypes {
     /// from the target, which is the receiver of the operator. The target itself
     /// has no recorded type when it is a local.
     pub compound_receivers: std::collections::HashMap<ast::ExprId, TypeId>,
+    /// For a backend, by the target of a compound assignment, `++` or `--` that is a
+    /// local: the type read from it, with the promotions. That node has no recorded type.
+    pub compound_reads: std::collections::HashMap<ast::ExprId, TypeId>,
     /// The type that the target of a redirecting factory creates (`B<int>` for
     /// `factory A(int x) = B;`), by the written type: the class with the
     /// written type arguments or the inferred ones. For a backend, those that
@@ -427,6 +430,7 @@ impl UnitBodyTypes {
             relational_operators: std::collections::HashMap::new(),
             double_increments: std::collections::HashSet::new(),
             compound_receivers: std::collections::HashMap::new(),
+            compound_reads: std::collections::HashMap::new(),
             redirect_types: std::collections::HashMap::new(),
             awaits: std::collections::HashMap::new(),
         }
@@ -472,6 +476,7 @@ impl UnitBodyTypes {
             && self.relational_operators.is_empty()
             && self.double_increments.is_empty()
             && self.compound_receivers.is_empty()
+            && self.compound_reads.is_empty()
             && self.redirect_types.is_empty()
             && self.awaits.is_empty()
     }
```
