# JS232 (#237) e JS234 (#247): quais classes do navegador o programa tem

Base: `main` @BASE@. Diff no fim, nunca compilado. Produção JavaScript apenas. Independente da JS400 (quando cada classe se instala); entra depois dela, para o início não piorar nos programas que ganham classes.

Regra: **o programa tem a classe nativa que um objeto do navegador pode mostrar, e só essa.**

## 1. Causas provadas
1. **Resposta errada (#237).** O mundo só marca a classe nativa que alguém cita. `getProperty(...)` ou um membro `@Creates` entrega um objeto de classe que ninguém cita, e ele recebe a classe da superclasse. Chrome 103, binário publicado 87d165707: `(x as dynamic).disabled` num botão que veio de fora dá erro não tratado (dart2js: `true`), `runtimeType` dá `Node` (dart2js: `HtmlElement`), `'$x'` dá `Instance of 'Node'` (dart2js: `button`). `crates/world/src/lib.rs`, `native_type_list` e `native_member_creates`, só aceitam o texto de `@Creates` e deixam de fora o tipo declarado, as subclasses, os callbacks e o interop.
2. **Classes a mais (#247).** `natives_by_interface`, no mesmo arquivo: testar uma interface (`ParentNode`) torna viva toda classe nativa que a tem. Um programa que só faz `window.fetch` leva 218 classes; o dart2js, 30.

## 2. Como o dart2js faz (3.6.2)
- Quais: `NativeEnqueuer` (`pkg/compiler/lib/src/native/enqueue.dart`): o que um membro nativo vivo devolve, pelo `@Creates`, pelo `@Returns` ou pelo tipo, instancia a classe e todas as subclasses nativas.
- Quando (JS400): `_internal/js_runtime/lib/native_helper.dart`. `initNativeDispatchContinue` (277) percorre na carga todas as tags da tabela e lê cada construtor, para marcar os protótipos. `lookupAndCacheInterceptor` (147) acha a classe pela tag do primeiro objeto e a guarda no protótipo com `patchProto` (228) ou `patchInteriorProto` (233). Cada uso de membro pergunta por `getInterceptor`.
- As tags são escritas pelo emissor (`js_emitter/native_emitter.dart` 178–213 e `fragment_emitter.dart`, `interceptorsByTag`).
- Depois disso o dart2js ainda tira do arquivo a classe nativa sem membro vivo nem teste, e aponta a tag dela para a superclasse (`js_emitter/native_emitter.dart`, `prepareNativeClasses`, `neededClasses` e `sufficingInterceptor`). Por isso o nome que `runtimeType` mostra lá depende do resto do programa.

## 3. Regra
Uma classe nativa C entra quando as duas respostas são sim:
1. Um objeto de C pode chegar? Caminhos: retorno e callback de membro nativo vivo (tipo declarado e subclasses); `@Creates`; texto de `JS()`; promessa sem tipo; interop (qualquer objeto); exceção do navegador com `catch` vivo.
2. Algo distingue C da superclasse, que já responde por ela? O programa a cita; um teste de interface que a superclasse não tem; superclasse que não está na cadeia da página (`Response`, `KeyframeEffect`…: `NOT_BELOW_IN_THE_PAGE`); membro escrito em Dart ou com `@JSName`; uso `dynamic` de um membro dela; `runtimeType` fora do SDK, para as classes com um membro vivo ou uma interface viva que a superclasse não tem.

O nome que `runtimeType` mostra (pedido do coordenador: seguir o dart2js):
| Forma | Custo | Decisão |
|---|---|---|
| Marcar toda classe que pode chegar e tem interface viva (versão anterior) | 105 registros a mais e 14,8 KB em cada programa que lê `runtimeType` de um objeto qualquer (`custom_type` 74731 contra `custom_is` 59891, -O2) | trocada |
| A regra do dart2js: só a classe com membro vivo ou interface própria viva | menor que a de cima, sem custo na execução: é decisão do compilador | **escrita aqui**. Um botão passa a ser `HtmlElement`, como lá |
| Igualar também a classe que o programa já tem por outro motivo (`Window`, `Performance`, `Blob`, `StyleSheet`, `SvgSvgElement`, …) | exige tirar do arquivo a classe cujos membros o dart2js escreveu direto no uso, e só saber isso depois de emitir o programa; ou um segundo nome por classe na tabela | **diferença aceita** pelo coordenador, escrita em `docs/PENDENCIAS.md`: nesses casos o `main` publicado já mostra o nome verdadeiro, e continua |

`@Creates('Null')` (`CustomEvent.detail`, `ErrorEvent.error`): como no dart2js, não traz classe nenhuma. Supor "qualquer objeto" dava a resposta certa para um `Blob` posto pela página, mas trazia 18 classes a mais num programa que só lê `detail.size`. Com interop vivo qualquer objeto pode chegar, e `detail.size` dá 3, como o `main` já dá.

## 4. Lugares
`world/src/lib.rs`, `world/src/impact.rs` e os testes. Nada do emissor nem do runtime. `effects.tsv`, `ownership.tsv`, `selected_sdk_manifest.json`, `production_levels.tsv`, `sdk_patches.rs`, modos de memória, AOT, JIT e `--optimize` não mudam; -O1 a -O4, com e sem SSA, `--legacy-browsers`, Linux e Windows usam o mesmo mundo. Programa sem biblioteca web nem interop: igual byte a byte.
APIs usadas: `Engine::{mark_type, new_selector, instantiate}`, `opens_interop`, `is_builtin_native`, `native_tags`, `const_string_value`, `const_initializer` (world/src/lib.rs), `FunctionTypes::signature` por `e.outline.functions`. Todas existem no mesmo arquivo de quem as chama; `native_gives` e `native_signature_gives` são novas.

## 5. Previsto e rodado
@RUN@
- Tamanho e início (-O2, bytes; ms medidos antes da JS400, previsto com as duas):

| Programa | bytes `main` / novo / dart2js | `main` ms | previsto ms | dart2js ms |
|---|---|---:|---:|---:|
| hello | 69214 / 41097 / 51094 | 40,6 | 12,9 | 17,7 |
| f0 | 89315 / 60104 / 63297 | 52,7 | 20,5 | 22,7 |
| f1 | 156629 / 143995 / 103341 | 86,2 | 54,6 | 49,0 |
| f2 | 156206 / 172483 / 144122 | 75,4 | 55,8 | 69,9 |
| f3 | 204572 / 232725 / 164712 | 108,6 | 85,4 | 88,1 |
| f4 | 218340 / 251697 / 196894 | 93,3 | 85,2 | 88,8 |
| f5 | 91762 / 62292 / 76220 | 44,8 | menor que 21,0 | 15,1 |
| f6 | 190778 / 220738 / 176397 | 117,9 | 99,1 | 100,7 |
| f7 | 101473 / 75123 / 61856 | 52,0 | menor que 27,6 | 17,6 |

Previsto = carga com a tabela só preenchida + `main()` com as classes instaladas; falta somar a instalação das que o programa usa. Em f5 e f7 só há a medida do total com a parte A sozinha, por outro método (o do `main` e o do dart2js ali é o mesmo). **Nenhum programa deve ficar atrás do `main`. Atrás do dart2js ficam f1, e talvez f5 e f7; em f3, f4 e f6 a folga é pequena.** No f1 as classes do navegador não explicam a diferença: a carga sem elas ainda é 35,7 ms contra 24,2. É outra causa (arquivo 40% maior) e cabe às regras de tamanho.
- f4, os 22 ms: com a tabela só preenchida o `main` cai de 93,3 para 68,8. A instalação das classes explica os 22 ms sozinha.
- A primeira visita a cada classe ainda não foi medida: fica para a rodada de tempos do fim, com a sua coluna.

## 6. Teste de mesa
| Caso | Resultado |
|---|---|
| programa sem interop que testa `x is ParentNode` | as classes esperam um objeto poder chegar |
| `window.fetch` e `is Body` | `Response` e `Request` entram: a superclasse não está na cadeia da página |
| botão do JavaScript, `(x as dynamic).disabled` | `ButtonElement` entra pelo membro usado |

Os quatro motivos de recusa: nenhum teste antigo muda; nada esconde falha; a condição nova só tira a classe a que a superclasse já responde; vale para toda classe `@Native` de biblioteca web.

## 7. Discussão
@DISC@

## Argumento: por que nenhuma classe necessária fica de fora
@ARG@

## Diff
