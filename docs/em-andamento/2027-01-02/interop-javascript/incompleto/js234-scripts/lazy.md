# JS400 (#645): a classe do navegador se instala com o primeiro objeto

Base: `main` @BASE@. Diff no fim, nunca compilado. Produção JavaScript apenas. Independente da JS232/JS234 (quais classes o programa tem).

Regra: **uma classe de biblioteca web só vai para o protótipo da página quando chega o primeiro objeto dela; até lá o programa só lê uma tabela.**

## 1. Causas provadas
1. **Início lento.** `class_epilogue` (`emit_js/src/own_sdk.rs` 2941) escreve um `registerExtension` por classe, que lê o construtor global e copia os membros na carga. Ler o construtor faz o navegador montar a interface. Chrome 103, mediana de 21: com a tabela preenchida e nada instalado, a carga cai de 40,2 para 24,2 ms no programa vazio e de 86,6 para 62,1 ms no f4.
2. **Acesso `dynamic` a nome trocado.** `dynamic_property` (`emit_js/src/body.rs` 753) e `emit_dsend` (`call.rs` 1872) escrevem `dart.isJsInterop(r) ? r.nome : dart.dload(r, …)` para nome privado, `constructor` e `prototype` que uma classe `@JS` declara. A pergunta vem antes de a classe ser procurada, e um objeto de outra janela já responde errado hoje. Com a instalação no primeiro objeto isso valeria para todo objeto: por isso entra aqui.

## 2. Como o dart2js faz (3.6.2)
- Quais: `NativeEnqueuer` (`pkg/compiler/lib/src/native/enqueue.dart`): o que um membro nativo vivo devolve, pelo `@Creates`, pelo `@Returns` ou pelo tipo, instancia a classe e todas as subclasses nativas.
- Quando: `_internal/js_runtime/lib/native_helper.dart`. `initNativeDispatchContinue` (277) percorre na carga todas as tags da tabela e lê cada construtor, para marcar os protótipos. `lookupAndCacheInterceptor` (147) acha a classe pela tag do primeiro objeto e a guarda no protótipo com `patchProto` (228) ou `patchInteriorProto` (233). Cada uso de membro pergunta por `getInterceptor`.
- As tags são escritas pelo emissor (`js_emitter/native_emitter.dart` 178–213 e `fragment_emitter.dart`, `interceptorsByTag`).

O que o nosso `main` já faz igual: `_nativeClassByTag` (`emit_js/src/sdk_patches.rs`, macro `native_class_by_tag`) acha a classe pela tag e a grava no protótipo; hoje só para objetos de outra janela e interfaces sem construtor global. O emissor já pergunta a classe antes de um membro por símbolo (`Ctx::adopts_receiver`, `native_read`, `native_callee`, `adoptNative`). Esta correção faz desse caminho o único, e não percorre as tags na carga como o dart2js.

## 3. Regra
Na produção uma classe de biblioteca web só entra na tabela (`registerNative`). O primeiro objeto instala a classe dele e antes as de cima, cada uma com os seus membros (`settle`). Um objeto cuja classe o programa não tem recebe no próprio protótipo os membros que os guardas de cima procurariam, para não pagar a busca em cada uso (`shield`).
Num programa só com DOM, `==`, `hashCode`, `toString`, `runtimeType`, a interpolação e o tear-off de `toString` perguntam o membro antes da classe; quando a resposta é `undefined`, a classe é procurada e o membro lido de novo. Com valores escolhidos pela página (`HOST_VALUES`) o `main` já pergunta a classe primeiro.

Não vale para:
- os tipos da linguagem (`Array`, `String`, listas tipadas…): continuam em `registerExtension`;
- o desenvolvimento: `registerExtension` e o mesmo texto de antes, com `lists` falso;
- um navegador sem `Symbol.toStringTag` nos protótipos (Firefox antes do 78): `registerNative` instala na hora, como hoje. O compilador não pode saber disso, então as marcas copiadas na carga continuam protegidas (`rti_rules.rs`, `unwrap.rs`);
- programa sem DOM e sem interop: nenhuma linha muda.

Não muda quais classes o programa tem, nem o texto do emissor fora das duas linhas da causa 2, que passam a pedir a classe (`adoptNative`) antes da pergunta.

Quem lê a marca da classe (`_extensionType`, `isJsInterop`), e por que fica certo:
| Leitor | Por que |
|---|---|
| `dload`, `dput`, `callMethod` | procuram a classe antes de tratar o objeto como JavaScript (JS158), e repetem o acesso |
| `getReifiedType`, `is`, `as`, `_hostClass`, rti | procuram pela tag quando falta a marca |
| `isJsInterop` escrito pelo emissor | corrigido aqui |
| membros de `Object` | `_withClass`, nas sete correções |
| acesso por símbolo com tipo estático | `adopts_receiver` (`ctx.rs` 2536), que já servia ao objeto de outra janela e à interface sem construtor global |
Todos já tinham de funcionar com objeto sem marca, porque o de outra janela chega assim: a mudança faz desse caminho o comum.

## 4. Lugares
| Lugar | Mudança |
|---|---|
| `emit_js/src/sdk_patches.rs` | `native_class_by_tag` (`settle`, `shield`, `classOf`), `registerNative`, `_withClass`, e os seis membros de `Object` |
| `emit_js/src/own_sdk.rs`, `class_epilogue` | escolhe `registerNative` |
| `emit_js/src/body.rs`, `emit_js/src/call.rs` | `with_native_class` na causa 2 |
| `emit_js_production/src/minify.rs` | `registerNative` recebe uma tag, que não é nome de propriedade |
| `emit_js_production/src/{rti_rules,unwrap}.rs` | `registerNative` nas listas de `registerExtension` |
| `emit_js/src/lib.rs` (desenvolvimento), `emit_js_production/src/sdk.rs` (`--sdk-ddc`) | não mudam: não escrevem `registerNative` |
| partes adiadas | as classes do SDK estão sempre no arquivo inicial |
| os dois SDKs | as correções novas acham o seu texto nos dois, uma vez cada |
| `crates/world`, `effects.tsv`, `ownership.tsv`, `selected_sdk_manifest.json`, `production_levels.tsv`, modos de memória, AOT, JIT, `--optimize` | não mudam |
| `-O1..-O4`, com e sem SSA, `--legacy-browsers`, Linux, Windows | o mesmo texto de runtime |

APIs usadas: `Ctx::finds_native_classes`, `Ctx::is_web_library`, `Ctx::lib_of_class`, `PATCHES`, `adoptNative`. Runtime de a1737 (`native_class_by_tag!`): leu a mudança e não achou conflito; a parte de desenvolvimento não muda.

## 5. Previsto e rodado
@RUN@
- Tempo: com a tabela só preenchida, a carga cai de 40,2 para 24,2 ms no programa vazio e de 86,6 para 62,1 ms no f4. A primeira visita a cada classe ainda não foi medida: fica para a rodada de tempos do fim, com a sua coluna.

## 6. Teste de mesa
| Caso | Resultado |
|---|---|
| botão antes de outro elemento; `Element` instalada primeiro | o guarda em `Element` procura a tag e instala `ButtonElement` |
| `div` num programa sem `DivElement` | classe `HtmlElement` pela cadeia; `shield` põe os membros guardados em `HTMLDivElement.prototype` uma vez |
| objeto de outra janela | a mesma busca pela tag, no protótipo dele |
| protótipo congelado | `isExtensible` falso: fica sem classe, como hoje |
| elemento criado, `==`, `'$x'`, `hashCode`, `runtimeType`, `x.toString` como primeiro uso | `_withClass`; teste `late` |
| página sem `EventTarget` (Node, sem DOM) | `registerNative` só grava na tabela |
| página sem tags | instala na hora; teste `late` com `untagged.cjs` |
| `Object.prototype`, `null`, número | `_nativeClassByTag` devolve nulo; nada é lido |
| objeto comum sem classe, usado muitas vezes | `unknown` guarda o protótipo; a busca é feita uma vez |

Os quatro motivos de recusa: nenhum teste antigo muda; nada esconde falha (o navegador sem tags instala na hora); nenhuma condição é apertada; vale para toda classe de biblioteca web.

## 7. Discussão
@DISC@

## Diff
