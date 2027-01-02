# Série 3.14.5 (d0 a d13, n79b, N262, accept-3-14, ci-3-14): compilar com a biblioteca do Dart 3.14.5

Base: `main` eb8cf7fec. O código já estava escrito antes da regra das especificações. **O código da série não está na árvore pública que você lê; os trechos que decidem estão citados aqui.** Os arquivos e funções que eles mudam existem na árvore e podem ser conferidos nela.

**A pergunta desta revisão:** quem usa a biblioteca do Dart 3.6.2, que continua sendo a padrão, pode sair pior com alguma destas mudanças? Programa que hoje compila e passa a ser recusado, saída diferente, programa mais lento, compilação mais lenta. Mostre o programa.

## 1. Causa
O dartforge compila os fontes da biblioteca `dart:*` de um SDK instalado (`--sdk`, `DARTFORGE_SDK_LIB`) com os seus remendos por cima (`native_sdk/`, `crates/emit_js/src/sdk_patches.rs`). Tudo isso foi escrito para o texto da 3.6.2. Com a biblioteca da 3.14.5, por ordem de onde parava:
1. as bibliotecas `dart:*` eram lidas sempre com a linguagem 3.6 (`load.rs`, `LibraryFeatures::floor()`), e a 3.14.5 usa sintaxe mais nova;
2. os remendos procuram texto que mudou, e o overlay nativo troca arquivos inteiros que mudaram;
3. a biblioteca nova declara `external` que o nosso runtime não tinha;
4. regras do CFE, do DDC e da VM mudaram **sem** mudar a versão da linguagem;
5. o emissor nativo supunha que nenhum record com campo nomeado vem do SDK.

Causa do último conserto (d12, teste do inventário de nativos, `natives.rs`, `every_source_native_has_entry`): o teste lia uma biblioteca só. Com a 3.6.2, um nativo que só o overlay da 3.14 declara (`DartForge_regexp_compile_es2025`) parecia sobra. Lendo as duas bibliotecas, faltavam cinco entradas que a 3.14.5 declara e nenhum programa alcança:

| nativo | onde a 3.14.5 declara | por que ninguém chega nele |
|---|---|---|
| `Ffi_createNativeCallableIsolateGroupBound`, `Ffi_nativeIsolateGroupBoundCallbackFunction`, `Ffi_nativeIsolateGroupBoundClosureFunction` | `_internal/vm/lib/ffi_patch.dart` 197, 224, 231 | `NativeCallable.isolateGroupBound` é desviado em `lower/ffi.rs` para uma função que lança `UnsupportedError` (N87, falta conhecida) |
| `Internal_instantiateClosure` | `internal_patch.dart` | só a própria VM chama (`kernel_binary_flowgraph.cc`) |
| `Internal_ensureDeeplyImmutable` | `internal_patch.dart` | nada na biblioteca chama |

As cinco entram como `pending(...)`: é a marca que já existe para "declarado e sem implementação". Não mudam nenhum programa.

## 2. Como o oficial faz
Cada SDK traz o seu compilador, então a pergunta "qual biblioteca?" não existe lá. O CFE lê as bibliotecas `dart:*` na versão do próprio SDK. As regras novas foram portadas de: `outline_builder.dart` e `error_verifier.dart` (vírgula na representação), `cacheFieldInitializer` (uma passada só na inferência de variável sem tipo), `createExpressionErrorConstant` (`a!` em constante), `IsolateMessageHandler::HandleMessage` (microtarefas depois de erro), `FileSystemWatcher::DestroyWatch`, e o `regexp` com a sintaxe ES2025.

## 3. Regra que passa a valer
**A versão da biblioteca decide, e é lida dela mesma** (`<sdk>/version`; numa árvore de fontes, `tools/VERSION`):
```rust
pub fn platform_features(&self) -> LibraryFeatures {           // dart:*, patches e parts
    self.version.map_or(LibraryFeatures::floor(), |v| LibraryFeatures::new(v.language, &[]))
}
pub fn platform_since(&self, version: LanguageVersion) -> bool {  // Program
    self.core.is_some_and(|core| self.library(core).features.version() >= version)
}
```
No runtime: `library_since(3, 14)`, que lê `SDK_VERSION` gravado no executável e é `false` se não houver. Toda diferença de comportamento da 3.14 está atrás de uma dessas três perguntas, ou num arquivo que só ela usa (`native_sdk/3.14/`, `sdk_patches/v3_14.rs`, a seção `versions."3.14"` de `native_sdk/libraries.json`).

**Por que está certo:** com 3.6.x, `v.language` é 3.6, que é `LanguageVersion::FLOOR`. `platform_features()` dá o mesmo valor de antes, e `platform_since(3.14)` é falso. Sem arquivo de versão, também.

**Onde não vale:** WebAssembly só aceita a 3.6. Um SDK de outra versão é recusado com mensagem, a não ser com `DARTFORGE_ANY_SDK=1`.

### Mudanças que NÃO estão atrás da versão (o que interessa a quem usa a 3.6.2)
1. **SDK 3.7 a 3.13 passa a ser recusado** (`require_supported`), no JS e no nativo. Antes era aceito sem aviso e compilado com remendos da 3.6.2.
2. **`extension type E(int i,)`** passa a ser aceito em biblioteca na linguagem 3.13 (`Feature::PrimaryConstructors`), também com a 3.6.2, porque a linguagem corrente da ferramenta é 3.13. Em linguagem mais velha continua erro:
```rust
if n > 1 { erro MULTIPLE_REPRESENTATION_FIELDS }
else if !self.features.has(Feature::PrimaryConstructors) { erro REPRESENTATION_FIELD_TRAILING_COMMA }
```
3. **Regexp nativo:** os modos (`m`, `i`, `s`) passam do programa para cada operação (`Start{lines}`, `Back{sensitive}`, `Boundary{folded}`). A 3.6.2 usa `RE_ENGINE`, com `es2025: false` e as tabelas de antes. Muda o texto do erro de `[\8]` e `[\9]` com `unicode: true`: de `Invalid class escape` para `Invalid identity escape in Unicode pattern`, que é o da VM 3.6.2. `\8` e `\9` fora de classe já davam esse texto.
4. **`dart:ffi`, getter e setter `external` escritos num `Struct`/`Union`** passam a ser campos (n79b). Antes o acesso lançava `NoSuchMethodError`, e o tamanho do struct saía errado. A tabela de campos passa a ter o getter como chave, no lugar da variável; cada variável `external` de instância tem um getter implícito.
5. **JS de desenvolvimento, membro de um *extension type* do SDK** (d10): passa a chamar a função de topo que o DDC compilou, `js_interop["JSSymbol|get#key"]`, no lugar de uma propriedade de um objeto que o `dart_sdk.js` do DDC não tem. Só com `ctx.sdk.is_none()`: o JS de desenvolvimento e o modo de medição `--sdk-ddc` (`DARTFORGE_JSPROD_SDK=ddc`) do JS de produção, os dois que usam o `dart_sdk.js` do DDC. O JS de produção normal não passa por ali.
6. **Ordem das classes em JS** (d9): uma enum depende de `_Enum`. Só muda a ordem se as duas estão no mesmo módulo, e a `dart:core` da 3.6.2 não tem enum.
7. **Overlay nativo da 3.6.2:** quatro arquivos perdem `var`/`final` em parâmetros (`integers.dart`, `string_patch.dart`, `isolate_patch.dart`, `wasm/errors_patch.dart`), porque a linguagem 3.14 os recusa ali. `var x` e `x` sem tipo são o mesmo parâmetro. Os hashes do manifesto revisado mudam junto.
8. **Runtime:** uma leitura de `library_since` por laço de eventos; outra por operação em `min`/`max` de SIMD na função do runtime (o código já escrito consulta por faixa, quatro vezes; muda como está na parte 8.1); o caminho com vetores e o `clamp` não passam por ela; a leitura dos eventos de `watch` monta a lista de cada um por uma função comum, com o mesmo desenho de antes para a 3.6.2.
9. **Records com campo nomeado:** a lista de formas do programa passa a ter as do SDK na frente. Com a 3.6.2 não há nenhuma: `record_shapes_of` pula biblioteca do SDK no piso, `sdk_shapes` é 0, os ids e o nome `df.$record.equals` ficam iguais, e a tabela de ids em disco tem o mesmo texto.
10. **Arquivos gravados por conteúdo** (`write_by_content`): o nome temporário tem um contador por gravação. Antes duas compilações no mesmo processo podiam disputar o mesmo temporário.

## 4. Diff × biblioteca × alvo × plataforma
"=" não muda nada; "M" muda como descrito acima (número da lista); "novo" passa a funcionar.

| diff | com 3.6.2 | com 3.14.5 | alvos | plataformas |
|---|---|---|---|---|
| d0 etapas da prova | = | passos novos | só CI | Linux e macOS |
| d1 versão do SDK, SIMD | M1, M10 | novo | todos | todas |
| d2 remendos do JS de produção | = | novo | JS -O1 a -O4, com e sem SSA, legacy | todas |
| d3 runtime do JS de desenvolvimento | = | novo | JS dev | todas |
| d4 overlay, runtime, records, regexp | M3, M7, M8, M9 | novo | AOT, JIT, `--optimize`, os 4 modos de memória | todas |
| d5 vírgula da representação | M2 | M2 | todos (parser) | todas |
| d6 regras do CFE 3.14 | = | novo | todos (tipos) | todas |
| d7 `isA` e receitas | = | novo | JS dev e produção | todas |
| d8 casos e comparador | = | casos novos | testes | todas |
| d9 ordem de `_Enum` | M6 (sem efeito) | novo | JS | todas |
| d10 membros de *extension type* do SDK, `@JS('a.b')` | M5 | novo | JS; M5 só com o `dart_sdk.js` do DDC | todas |
| d11 fontes revisadas da 3.14.5 | = | as otimizações de `clamp`, multiplicação e reuso de `double` valem | nativo otimizado | todas |
| d12 inventário de nativos | = | 5 entradas `pending` | testes; tabela `NATIVES` | todas |
| d13 casos 531 e 1007 | 531 conta no laço em vez de laço vazio | igual | nativo | todas |
| n79b acessores FFI | M4 | M4 | AOT e JIT | todas |
| N262 `watch` de caminho que não existe | = | o programa termina | nativo | o defeito é só no Linux |
| accept-3-14 | = | dispensa `DARTFORGE_ANY_SDK` | todos menos wasm | todas |
| ci-3-14 | = | etapas novas | CI | Linux |

Tabelas que mudam junto: `effects.tsv` (7 linhas novas, nenhuma antiga muda), `ownership.tsv` (1 linha nova), `selected_sdk_manifest.json` (hashes do item 7) e `selected_sdk_manifest_3_14.json` (novo), `production_levels.tsv` (caso 721 em -O3: o dart2js tira a mesma checagem), contratos (não mudam). WebAssembly: `library_since` é `false` na compilação.

## 5. Previsto, antes de rodar
**Texto gerado com a 3.6.2, base × série, no corpus:**
- JS de produção, -O1 a -O4: 0 programas diferentes.
- JS de desenvolvimento: 0 diferentes, a não ser programa que use membro não externo de um *extension type* do SDK, que hoje falha. `dart_sdk.js` idêntico.
- IR nativo do programa: 0 diferentes, a não ser os que têm acessor `external` escrito em struct (caso novo 521).
- A primeira compilação nativa de cada combinação (alvo, perfil, modo de memória, opções) refaz a biblioteca uma vez, porque a chave inclui o texto do overlay e o do emissor. Isso acontece em todo commit que toca um dos dois.

**Tamanho com a 3.6.2:** JS igual. Executável: as tabelas ES2025 (60.514 bytes de dados mais os nomes) só são citadas por `RE_ENGINE_ES2025`, que só `..._regexp_compile_es2025` cita; o ligador as tira. A biblioteca compartilhada do runtime, que o JIT e o executável de desenvolvimento usam, cresce com elas.

**Tempo:** JS e código nativo gerado iguais, portanto sem mudança; no runtime, `min`/`max` de SIMD por chamada dinâmica ganham uma leitura e uma comparação por operação. No regexp, o teste `p.multiline` vira `lines`, da própria operação: o mesmo número de testes.

**Curta (Linux):**
| passo | previsto |
|---|---|
| inventário só com a 3.6.2; com as duas | verde; verde |
| `fields_read_by_position` | verde |
| 531 e 1007, JIT e AOT, com cada biblioteca | iguais ao esperado |
| 531 novo, 50 vezes com a máquina cheia: VM, JIT, AOT, com cada SDK | 50 de 50 nos seis |
| 531 antigo na VM 3.14.5 | menos de 50 (UP141: ela aborta ao otimizar o laço vazio) |
| 531 antigo na VM 3.6.2 | 50 de 50 |

**Mac, antes da curta:** `changed_sdk`, listas e testes da 3.6.2 verdes na base nova; `stack_traces` e `uncaught_exceptions` com as duas bibliotecas verdes (este nunca rodou com a 3.14.5: os remendos da JS221 e da JS222 acham o texto nela, então prevejo verde); casos novos do `main` (934, 964, 980) iguais.

**Longa completa, com a d12, a d13 e a N262** (a anterior foi cancelada antes de acabar o macOS, -O2, -O3 e -O4): com a 3.6.2, tudo verde nas partes de JS, nativo e testes, nos dois sistemas. Com a 3.14.5: -O1 a -O4, com e sem SSA, verdes, como já foram -O1, -O1 SSA, -O3 SSA e -O4 SSA; `native tests` verde; `native corpus` e `native jit` sem falha nova.

## 6. O que pode ficar vermelho, e por quê
| onde | o quê | por quê |
|---|---|---|
| Linux, 3.14.5, sem a N262 | 34, tempo esgotado nos dois lados | UP137, aceito; com a N262 o caso não faz mais isso |
| qualquer parte | falha de rede ao baixar o SDK | infraestrutura; repete-se o passo |
| `vm-new` abaixo de 50 com a 3.14.5 | a VM abortou também no laço com contador | a previsão sobre a UP141 estaria errada: parar e estudar |
| `uncaught_exceptions` com a 3.14.5 | rastro com forma diferente | o DDC e o dart2js mudaram a pilha entre versões: comparar com o dart2js 3.14.5 antes de mexer |
| JIT do 1007 com a máquina cheia | tempo esgotado | o caso espera 1 s por isolado; o limite é 120 s |

Qualquer outro vermelho é previsão errada: parar, achar por quê e corrigir esta ficha antes do código.

## 7. Teste de mesa (com a 3.6.2)
- **`print(({x: 1}) == ({x: 1}))`:** `record_shapes_of` dá `{(0,[x])}`; `sdk.shapes` é vazio e `shapes_of_the_sdk_first` volta na primeira linha; `defined_shapes()` é `0..1`; id `SHAPE_BASE_ID + 0`; igualdade `df.$record.equals`. Igual a hoje.
- **Record com campo nomeado num pacote do usuário:** `is_sdk` é falso, entra na lista. Igual.
- **Recarga a quente com forma nova:** `split_off(0)` devolve a lista inteira, como o `mem::replace` de antes.
- **`RegExp(r'^a|(b)\1$', multiLine: true, caseSensitive: false)`:** `Start{lines:true}`, `Back{sensitive:false}`, `End{lines:true}`. `re_anchored` com `multiline` verdadeiro dá falso, e a busca anda por todas as posições, como antes (antes: `!multiline && anchored`).
- **`RegExp(r'a{', unicode: true)`:** antes, `a` e depois `{` dava `Lone quantifier brackets`; agora o quantificador dá o mesmo texto. Igual.
- **Regexp mandado a outro isolado:** `recompile` do próprio motor, com os modos do padrão inteiro. Igual.
- **`final t = {0: {60: [1]}, 1: {}}`:** `single_pass` é falso com a 3.6.2, e a segunda passada com contexto continua.
- **`const sure = some!` e `==(dynamic)` sobrescrito:** `platform_since(3.14)` falso; continuam aceitos. Casos 723 e 434.
- **Struct só com variáveis `external`, herança e `Packed`:** `compound_members` percorre os membros na ordem do fonte; antes, `class.fields`, que tem a mesma ordem. Mesmos deslocamentos.
- **Struct com campo ou getter `external` de tipo que não é nativo (`String`, `int?`, `@Double() int`):** hoje compila e o struct fica sem layout (variável) ou o getter é ignorado; passa a ser recusado, com o texto das duas VMs. Programa que funciona e quebra: só o que declara um getter desses e nunca o lê, e as VMs também o recusam.
- **Struct com getter `external` de instância:** a VM trata todo getter `external` de um composto como campo. Inteiro, `double` e `bool` exigem uma anotação de tipo nativo e `Array` exige a de tamanho, como numa variável; `Pointer<…>` e outro composto não exigem nada. `external Pointer<Uint8> get data;` compila e ocupa 8 bytes.
- **`--language-version 3.14` com a 3.6.2:** recusado, com a mesma mensagem (2.12 a 3.13), agora ao aplicar as opções.
- **SDK sem arquivo `version`** (biblioteca reduzida de teste, pasta copiada à mão): `version` é `None`; vale o piso. Igual a hoje.
- **SDK 3.6.x que não é 3.6.2:** aceito, como hoje.

## 8. Discussão
Modelo 1 (astra63), resposta inteira em `serie-3-14.astra63.md`. Ele não achou programa da 3.6.2 recusado ou com resultado errado fora das mudanças escritas acima. Cada objeção foi conferida no código da série.

| objeção | resposta |
|---|---|
| A. `sdk_key` lê e soma todos os `.dart` e `.json` do overlay, inclusive `native_sdk/3.14/`, em toda compilação | **Recusada, depois de aceita na primeira leitura.** São 10 arquivos e 16 KB sobre 470 arquivos e 8,7 MB (0,2%). A chave já inclui a soma do emissor (`DARTFORGE_EMITTER_HASH`), então toda versão nova do dartforge refaz o cache de qualquer jeito; quem instala uma distribuição nunca edita `native_sdk/`. Só quem desenvolve o dartforge e mexe em `3.14/` refaz o da 3.6.2. Não vale código novo numa chave de cache, onde um erro dá resultado errado. |
| B. `[\8]` e `[\9]` mudam de texto; `\8` e `\9` não | **Aceita**, texto corrigido. É o texto da VM 3.6.2. |
| C. `sizeOf` muda num struct com acessor `external` | É o conserto (M4): antes o tamanho estava errado. |
| D. getter `Pointer` sem anotação seria recusado | O texto da ficha estava errado; o código (`field_layout`) só exige anotação de número, `bool` e `Array`. Texto corrigido. |
| E. `min`/`max` de SIMD por chamada dinâmica fica mais lento | **Aceita, com a forma pedida pelo modelo 2.** A pergunta fica fora da conta, e cada ramo continua com a sua função escrita no lugar (código na parte 8.1). Passar `if … { ieee_min } else { simd_min }` como argumento viraria ponteiro de função: quatro chamadas indiretas. `clamp` continua nos ternários, sem consulta. |
| 3.1 o JS de produção com `--sdk-ddc` também passa por M5 | **Aceita**, texto corrigido. Ali o membro também falhava antes. |
| 3.2 o número da versão é lido em vários lugares, e `tools/VERSION` só em um | **Aceita.** Com uma árvore de fontes da 3.14, o compilador usaria as regras da 3.14 e o runtime responderia `false` a `library_since`. Conserto: `emit_native::sdk_version` e `sdk_discovery::sdk_version` usam o texto de `SdkVersion::of_lib` quando não há arquivo `version`. A chave do cache de unidades já tem a versão (`sdk_cache.rs`, `platform-language`). |
| 3.2 recarga a quente com outro SDK na mesma sessão | Não acontece: a pasta do SDK é escolhida uma vez por processo (`sdk_dir`, `OnceLock`). |
| 3.3 outra ordem de campos em `is_last_field` | De propósito: `is_last_field` é a regra do `dart analyze` (acessores depois das variáveis), e `compound_members` é a do compilador (ordem do fonte). São duas ferramentas com respostas diferentes. Layout, acesso e passagem por valor usam a mesma tabela `Composite.fields`. |
| 3.5 inventário com uma biblioteca só | O teste da d12 já faz isso: com a 3.6.2 sozinha, os nomes que só a 3.14 declara saem do overlay e da lista `since_3_14`; com a 3.14 presente, a lista é conferida inteira. `pending` alcançado por um programa dá erro de compilação, não resultado errado. |
| 3.5 o teste de campos lidos por posição só lê a 3.6.2 | A d12 inclui os dois arquivos da 3.14 que têm essas classes. |
| 3.6 `sdk_cache.rs` também usa um temporário só com o número do processo | **Aceita.** O nome passa a ter a linha de execução, como em `write_by_content`. |
| 3.7 a exclusão do 721 em -O3 vale para as duas bibliotecas | O 721 é caso novo da série. Conferido em 01/01/2027 com os dois `dart compile js` (`target/tmp-sdk314/out/vmwin.txt`): em -O2 a 3.6.2 e a 3.14.5 lançam `TypeError` nas três linhas `wrong type`; em -O3 e -O4 as duas imprimem `x`. A linha `3  721_…  dynamic-call argument check` de `production_levels.tsv`, já no d6, está certa para as duas. |
| `stack_traces` chama o `dart` do PATH | Certo: a rodada com a 3.14.5 põe o `bin` dela na frente do PATH, como a da 3.6.2. |
| ordem das enums em JS não está provada | `dart:core` é a primeira biblioteca carregada e `_Enum` é dela, então `_Enum` já saiu antes de qualquer enum das outras bibliotecas da 3.6.2. Num módulo do usuário `_Enum` não está no conjunto. A comparação de textos confirma. |

Modelo 2 (sonnet), resposta inteira em `serie-3-14.sonnet.md`. Confirmou as causas 1 e 5 no código e não achou nada em records e regexp.

| objeção | resposta |
|---|---|
| 2A. `if c { ieee_min } else { simd_min }` vira ponteiro de função | **Aceita**: ver E e 8.1. |
| 2B. `external String get label;` num struct: hoje ignorado (`sizeOf` dá 4), com a n79b o struct inteiro perde o layout, sem erro de compilação | **Aceita.** As duas VMs recusam o programa (`definitions.dart`, `_checkFieldAnnotations`, `ffiFieldAnnotation`; 3.13.5 linha 459, 3.14.5 linha 462). Passamos a recusar com o mesmo texto, também em variável, que já perdia o layout em silêncio. Código em 8.1. |
| 2C. `analyze` deixa de avisar a vírgula de `extension type E(int i,)` | De propósito. O registro de `corpus/specification/e3` é de uma versão mais velha. No 3.13.5 e no 3.14.5, `error_verifier.dart` só dá esse aviso quando os construtores primários estão desligados (`else`, linhas 4980-5016 e 5468-5507), e `outline_builder.dart` idem (3382, 3.14.5). O arquivo que confere isso (`corpus/diagnostics/linguagem-3.13/extension_type/regress_53625_error_test.dart`) tem `// @dart = 3.11` e continua com o erro. |
| 3. `--language-version 3.14` com a 3.6.2 passaria no nativo e no JIT, que não chamam `apply` | Não passa: a série troca a atribuição direta de `emit_native/src/lib.rs` por `sdk.set_language(v)?`, que é onde o teto é conferido. `native.rs` e `jit.rs` não precisam mudar. `apply` e `set_language` devolvem `Result`, e os chamadores (`cli/macros.rs`, `dev/lib.rs`, `emit_js/lib.rs`, `examples/compile_errors.rs`) já estão no d1. |
| 3. `analyze` e LSP com SDK 3.7 a 3.13 passam a ler `dart:*` na versão do SDK | Certo, e é o que o `dart analyze` daquele SDK faz. Antes liam tudo como 3.6, e sintaxe mais nova da biblioteca dava erro. A recusa (`require_supported`) é só de quem compila. |
| 3. descoberta: com `FLUTTER_ROOT` numa 3.10 e a 3.6.2 no `PATH`, recusa em vez de tentar a próxima | De propósito, e já é a regra escrita em `sdk_discovery.rs` (linhas 25-28): uma escolha explícita ganha, qualquer que seja a versão. Pular em silêncio faria o programa compilar com outra biblioteca sem a pessoa saber. A mensagem diz a versão e a pasta. |
| 3. mexer em `versions."3.14"` de `libraries.json` muda a chave da 3.6.2 | Ver A: aceito como está. |
| 3. setter `external` sem getter | Não é campo na VM (`_findFields`: só vale junto do getter de mesmo nome logo antes) nem aqui (`compound_members`). `sizeOf` o ignora e a escrita lança `NoSuchMethodError`, como hoje. |
| 3. as anotações de um getter precisam ser registradas | Já são: `compound_layout` chama `layout_values(&member.metadata, …)` para cada membro de `compound_members`, variável ou getter. |
| 4. o runtime também muda, não só o texto gerado | Certo; com E corrigido sobra uma leitura por operação. Medir antes e depois (parte 9, item 4). |
| 4. árvore de fontes da 3.6.2 (`sdk/lib`, sem arquivo `version`): `Platform.version` passa a responder | Certo, e é conserto: antes a resposta era `unknown`. Acrescentado ao previsto. SDK instalado: igual. |

### 8.1 Código que a discussão acrescenta
**Este código já está dentro dos diffs.** A série completa, na ordem, está em `target/tmp-sdk314/out/serie/` (`ORDER`, `SHA256`, `BASE`, mensagens em `msg/`); cada diff passou em `git apply --check` sobre o anterior, a partir de eb8cf7fec, e o resultado é a árvore `f998f89822deb721db58b2b03c7bc472b491198e`. Roteiro: `out/chain.sh`. As linhas abaixo são as da árvore de antes.

**`crates/runtime/src/simd.rs`** (d4): saem `lane_min` e `lane_max` (linhas 88-95); ficam `simd_of_3_14`, `ieee_min`, `ieee_max`.
```rust
// dartforge_native_Float32x4_min / _max; os de Float64x2 são iguais, com f64x2_binary
    if simd_of_3_14() {
        f32x4_binary(a, b, ieee_min)
    } else {
        f32x4_binary(a, b, simd_min)
    }
```
Usa: `simd_of_3_14() -> bool` (simd.rs:84), `library_since(u32, u32) -> bool` (natives_system.rs:8 e :18), `f32x4_binary(i64, i64, impl Fn(f32, f32) -> f32) -> i64` (simd.rs:178), `f64x2_binary` (:479), `simd_min<T: PartialOrd>` (:76), `simd_max` (:79), `ieee_min<T: PartialOrd + Copy + Into<f64>>` (:96), `ieee_max` (:100). `Into<f64>` existe para `f32` (`impl From<f32> for f64`) e para `f64` (reflexivo).

**`crates/elements/src/sdk_cache.rs`** linha 286 (d1):
```rust
        let tmp = path.with_extension(format!(
            "bin.{}.{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
```
A mesma forma já é usada em `crates/emit_native/src/sdk_module.rs:380`. `ThreadId` tem `Debug` (`std::thread`).

**`crates/emit_native/src/lib.rs`**, `sdk_version`, linhas 301-304 (d1):
```rust
    let number = match std::fs::read_to_string(root.join("version")) {
        Ok(text) => text.trim().to_string(),
        Err(_) => dartforge_elements::sdk::SdkVersion::of_lib(&root.join("lib"))?.to_string(),
    };
```
Usa: `SdkVersion::of_lib(&Path) -> Option<SdkVersion>` (elements/src/sdk.rs:125) e o `Display` dele (`major.minor.patch`).

**`crates/elements/src/sdk_discovery.rs`**, `sdk_version` (linha 88; d1):
```rust
pub fn sdk_version(lib: &Path) -> Option<String> {
    let Ok(text) = std::fs::read_to_string(lib.parent()?.join("version")) else {
        // A checkout of the sources.
        return crate::sdk::SdkVersion::of_lib(lib).map(|v| v.to_string());
    };
    let v = text.trim();
    (!v.is_empty()).then(|| v.to_string())
}
```
Quem chama (`emit_js_production/src/lib.rs:309`, `lsp/src/server.rs:591`, `accept` no próprio arquivo) só lê o texto `x.y.z`.

**`crates/types/src/phase_ffi.rs`** (n79b). Em `compound_layout`, antes de `let last = …`:
```rust
            let t = self.table_ref().get(declared);
            if t.is_declared_nullable() || matches!(t, Type::Dynamic | Type::Void | Type::Null) {
                let message = format!(
                    "Field '{}' cannot be nullable or have type 'Null', it must be `int`, \
                     `double`, `Pointer`, or a subtype of `Struct` or `Union`.",
                    self.name(name.sym)
                );
                found.errors.push((self.u, name.span, message));
                continue;
            }
```
Em `field_layout`, o último ramo (`else if self.is_int(…) || …`) passa a ser:
```rust
        } else if !self.is_ffi_t(declared, "Pointer")
            && !self.compound_subtype(declared)
            && !matches!(
                self.table_ref().get(declared),
                Type::ExtensionType { .. } | Type::Function { .. }
            )
        {
            let native: Vec<ClassId> = values
                .iter()
                .map(|v| v.class)
                .filter(|c| self.native_value(*c))
                .collect();
            let [native] = native[..] else {
                return refuse(/* o texto de hoje */);
            };
            let (dart, same) = if ["Float", "Double"].iter().any(|n| self.ffi_class(native, n)) {
                ("double", self.is_double(declared))
            } else if self.ffi_class(native, "Bool") {
                ("bool", self.is_bool(declared))
            } else {
                ("int", self.is_int(declared))
            };
            if !same {
                refuse(format!(
                    "Expected type '{}' to be '{dart}', which is the Dart type corresponding to \
                     '{}'.",
                    self.table_ref()
                        .format_without_alias(declared, self.interner, self.program),
                    self.name(self.program.class(native).name)
                ));
            }
        }
```
Oficial: `_checkFieldAnnotations` (`ffiFieldNull`, `ffiFieldAnnotation`, `ffiTypeMismatch`), textos em `messages.yaml` 4887-4922 (3.13.5) e 4891-4926 (3.14.5). Usa, todas em `phase_ffi.rs`: `table_ref().get` (como em :939), `name(SymbolId) -> &str`, `native_value(ClassId) -> bool` (:726), `ffi_class(ClassId, &str) -> bool` (:914), `is_ffi_t(TypeId, &str)` (:966), `compound_subtype(TypeId)` (:979), `is_int`/`is_double`/`is_bool` (:997-1007); em `table.rs`: `is_declared_nullable` (:115), `format_without_alias(TypeId, &Interner, &Program)` (:1085). Fora da regra, sem mudança: *extension type* e tipo de função como campo (as VMs aceitam o primeiro quando ele implementa `Pointer`, `Struct` ou `Union`).
Casos novos em `crates/types/tests/ffi_layout.rs`, `a_field_without_a_layout_is_refused`: `external String a;` e `external String get a;` (texto da anotação); `external int? a;` e `external get a;` (texto do nulo); `@Double() external int a;` (`Expected type 'int' to be 'double', which is the Dart type corresponding to 'Double'.`).

**APIs dos diffs já escritos:** lista completa, com `caminho:linha`, em `serie-3-14.apis.md`. Elas compilaram e rodaram na longa 53149827248, sobre a base anterior. Sobre eb8cf7fec só o contexto de d2 e a tabela de d12 mudaram; a releitura da fase 4 confere outra vez, com `caminho:linha`, o que a base nova mudou.

## 9. Na implementação conjunta
1. **Primeiro passo, logo depois de compilar:** `samebytes.sh`, a comparação de todos os textos gerados com a 3.6.2 (JS de desenvolvimento, -O1, -O2, -O4, -O4 SSA e IR nativo), base × série. Previsto: zero diferenças, fora as da parte 5. Uma diferença não prevista para tudo.
2. `d12-check.sh` com as duas bibliotecas, `stack_traces` e `uncaught_exceptions` com a 3.14.5.
3. Curta: o 531 novo e o antigo 50 vezes com a máquina cheia, com as duas bibliotecas.
4. Tempo, com a máquina sozinha: o ganho de `clamp`, multiplicação e reuso de `double` com a 3.14.5 contra o `dart compile exe` da 3.14.5; `min`/`max` de SIMD por chamada dinâmica com a 3.6.2, antes e depois.
5. **Partes da longa que nunca terminaram com a 3.14.5 e que o CI único tem de cobrir:**

| parte | sistema |
|---|---|
| native tests, corpus, jit, optimized | macOS |
| js -O2, js -O2 SSA, js -O3, js -O4 | Linux |
| native optimized-gc-stress | Linux |
| native tests, corpus, jit (repetir, com a d12, a d13 e a N262) | Linux |
| tests de `rejection` com a 3.14.5 | Windows: rodou em 01/01 numa árvore de antes de a270bd963 e `the_rules_of_interop_of_3_14_are_those_of_dart2js` falhou pelo caminho de `package:js` com `/`, erro do teste que o `main` já consertou. Repetir com a base nova. |
| `check-effects.py --seeded` (com e sem `--target wasm32-unknown-unknown`) sobre as linhas novas do d4. Ele compila o runtime, por isso não rodou ainda. | Linux e macOS |
| `corpus/sdk-3.14/js` 01 a 05 inteiros (ver a parte 12) | Windows |

Já verdes antes do cancelamento, e que o CI único repete: js build, os dois `tests`, -O1, -O1 SSA, -O3 SSA, -O4 SSA; nativo no Linux: arc, gc-stress, optimized, optimized-arc, runtime.

## 10. Arquivos que muda
A lista por função está em `serie-3-14.funcoes.md`, gerada dos diffs. Por causa da discussão entram também: `crates/emit_native/src/lib.rs` (`sdk_version`), `crates/elements/src/sdk_discovery.rs` (`sdk_version`), `crates/elements/src/sdk_cache.rs` (nome do temporário), `crates/runtime/src/simd.rs` (`lane_min`, `lane_max` e quem chama), `crates/types/src/phase_ffi.rs` (`compound_layout`, `field_layout`), `crates/types/tests/ffi_layout.rs`.

- **pendencias-docs** (2): docs/{BUGS-DART-UPSTREAM.md,PENDENCIAS.md}
- **n79b-ffi-accessor-fields** (5): corpus/native/521_ffi_accessor_fields.dart; crates/emit_native/src/lower/{ffi.rs,sdk_source.rs}; crates/types/src/phase_ffi.rs; crates/types/tests/ffi_layout.rs
- **d0-ci-sdk-3-14** (1): .github/workflows/proof.yml
- **d1-sdk-version** (21): corpus/native/368_a_field_or_a_getter_named_call.dart; crates/cli/src/macros.rs; crates/dev/src/lib.rs; crates/elements/examples/overlay_symbols.rs; crates/elements/src/{environment.rs,lib.rs,load.rs,sdk.rs,sdk_cache.rs,sdk_symbols.rs}; crates/elements/tests/versions.rs; crates/emit_js/examples/compile_errors.rs; crates/emit_js/src/lib.rs; crates/emit_native/src/{driver.rs,hir.rs,lib.rs,sdk_module.rs}; crates/emit_native/src/llvm/{mod.rs,simd.rs}; crates/emit_native/src/lower/simd.rs; crates/emit_native/src/pruning/allocation_inventory/imports/tests.rs
- **d2-js-patches-3-14** (2): crates/emit_js/src/sdk_patches.rs; crates/emit_js/src/sdk_patches/v3_14.rs
- **d3-js-dev-runtime-3-14** (1): crates/emit_js/src/lib.rs
- **d4-native-sdk-3-14** (44): corpus/native/537_record_shapes_beside_the_library.dart; crates/elements/tests/overlay_versions.rs; crates/emit_native/examples/arc_audit_pipeline.rs; crates/emit_native/src/{context.rs,lib.rs,natives.rs,sdk_module.rs}; crates/emit_native/src/llvm/tests/static_image_registration.rs; crates/emit_native/src/lower/double_identity/selected_sdk_manifest.json; crates/emit_native/src/lower/{ffi.rs,literals.rs,mod.rs,records.rs,sdk_source.rs}; crates/runtime/{build.rs,effects.tsv,ownership.tsv}; crates/runtime/src/{events.rs,ffi_native_api.rs,io_watcher.rs,isolates.rs,natives_developer.rs,natives_system.rs,regexp.rs,regexp_tables_es2025.rs,simd.rs,typed_data.rs}; crates/runtime/tests/ownership.rs; crates/runtime/tools/regexp_tables.dart; native_sdk/3.14/async/{async_patch.dart,schedule_microtask_patch.dart}; native_sdk/3.14/collection/compact_hash.dart; native_sdk/3.14/core/regexp_patch.dart; native_sdk/3.14/ffi/{ffi_dynamic_library_patch.dart,ffi_native_finalizer_patch.dart,ffi_patch.dart}; native_sdk/3.14/io/{file_patch.dart,io_service_patch.dart}; native_sdk/3.14/vm/_vm.dart; native_sdk/core/{integers.dart,string_patch.dart}; native_sdk/isolate/isolate_patch.dart; native_sdk/libraries.json; native_sdk/wasm/errors_patch.dart
- **d5-representation-comma** (2): crates/frontend/src/parser/declarations.rs; crates/frontend/tests/versions.rs
- **d6-cfe-3-14-verdicts** (28): corpus/js/244_deferred_antes_de_carregar/main.dart; corpus/js/{282_accepted_by_the_cfe.dart,289_constants_of_the_cfe.dart,434_dynamic_operand_of_equality.dart,621_instantiated_alias_of_a_plain_class.dart,654_an_object_whose_call_is_a_field_or_a_getter.dart,720_initializer_of_a_variable_without_a_type.dart,721_abstract_covariant_setter_of_a_mixin.dart,721_abstract_covariant_setter_of_a_mixin.expected.txt,723_constant_null_check.dart,724_static_final_of_an_extension_without_a_value.dart}; corpus/js/375_escrita_dinamica_em_campo_final/main.dart; corpus/js/706_private_implementation_of_another_type/main.dart; crates/analysis/src/rejection/analyzer_only.rs; crates/differential/production_levels.tsv; crates/differential/src/corpus.rs; crates/elements/src/model.rs; crates/emit_js/tests/rejection.rs; crates/emit_js/tests/rejection/{cfe_3_14_5.txt,cfe_3_6_2.txt,integer_literals.rs,interop_3_14_5.txt}; crates/frontend/src/features.rs; crates/types/src/const_eval/{evaluation.rs,verifier.rs}; crates/types/src/inference/{expr.rs,functions.rs}; crates/types/src/override_checks.rs
- **d7-js-is-a-and-recipes-3-14** (6): crates/elements/src/{js_interop.rs,lib.rs}; crates/emit_js/src/{call.rs,own_sdk.rs}; crates/types/src/resolved.rs; crates/world/src/impact.rs
- **d8-corpus-sdk-3-14** (27): corpus/modern/641_continue_to_a_labelled_pattern_loop.dart; corpus/native/{794_the_service_version_and_isolate_ids.dart,965_cancel_pause_and_errors_of_async_generators.dart}; corpus/sdk-3.14/js/{01_one_bit_count.dart,02_int32x4_lanes.dart,03_representation_field_comma.dart,04_typed_list_range_equals.dart,05_core_and_async_api.dart,06_js_interop_api.dart,07_dotted_names_of_interop_members.dart}; corpus/sdk-3.14/js/08_aliases_of_the_type_of_is_a/{main.dart,mine.dart,shapes.dart}; corpus/sdk-3.14/native/{01_one_bit_count.dart,02_int32x4_lanes.dart,03_ffi_array_variable_dimension.dart,04_representation_field_comma.dart,05_typed_list_range_equals.dart,06_core_and_async_api.dart,07_ffi_and_io_api.dart,08_native_finalizer_callback.dart,09_regular_expressions.dart,10_simd_values_and_protocol_versions.dart,11_zone_of_async_generators.dart}; crates/differential/src/{lib.rs,main.rs,oracles.rs}
- **d9-js-enum-order** (1): crates/emit_js/src/module.rs
- **d10-js-interop-library-3-14** (8): crates/emit_js/src/{body.rs,call.rs,ctx.rs,expr.rs,extension_type.rs}; crates/emit_js_production/tests/external_result_types.rs; crates/emit_js_production/tests/programs/external_result_types/{expected.txt,main.dart}
- **d11-native-reviewed-sources-3-14** (6): crates/emit_native/src/lower/{double_identity.rs,primitive_clamp.rs,primitive_multiply.rs}; crates/emit_native/src/lower/double_identity/{selected_sdk.rs,selected_sdk_manifest_3_14.json,tests.rs}
- **d12-native-inventory-3-14** (2): crates/emit_native/src/natives.rs; crates/runtime/src/output.rs
- **d13-endless-loops-3-14** (3): corpus/native/{1007_an_endless_loop_inside_try.dart,1007_an_endless_loop_inside_try.expected.txt,531_kill_of_the_running_isolate.dart}
- **docs-up141** (1): docs/BUGS-DART-UPSTREAM.md
- **n262** (7): corpus/native/{34_observar_arquivos.dart,985_watch_of_a_path_that_does_not_exist.dart,985_watch_of_a_path_that_does_not_exist.expected.txt}; crates/differential/src/corpus.rs; crates/emit_native/src/lower/double_identity/selected_sdk_manifest_3_14.json; native_sdk/3.14/io/file_patch.dart; native_sdk/libraries.json
- **docs-n262** (2): docs/{BUGS-DART-UPSTREAM.md,PENDENCIAS.md}
- **accept-3-14** (21): .github/workflows/proof.yml; README.md; crates/cli/src/{main.rs,pack.rs}; crates/dev/src/lib.rs; crates/differential/src/oracles.rs; crates/elements/src/{distribution.rs,sdk.rs}; crates/emit_js/examples/{emit_corpus.rs,memory_emit_js.rs}; crates/emit_js/src/lib.rs; crates/emit_js/tests/basic.rs; crates/emit_js_production/src/{lib.rs,main.rs}; crates/emit_js_production/tests/{environment_presence.rs,js_runtime.rs,web_number_keys.rs}; crates/emit_native/src/sdk_module.rs; crates/world/tests/world.rs; docs/{JS-PRODUCAO-SDK-PROPRIO.md,VERSOES-LINGUAGEM.md}
- **ci-3-14** (3): .github/workflows/{ci.yml,proof.yml}; scripts/check-sdk-3-14.sh

## 11. Sobre o lote 5 v19 (árvore c9204ce6a5a9)
**Série refeita em `out/serie19/`** (ORDER, SHA256, BASE, TREE 3a05a01bff63). 18 dos 21 diffs aplicam sem mudar uma letra. Mudaram três:
- `d6`: a mesma condição (`!platform_since(3.14)`), agora em `redirect_arguments`, que o lote 5 escreveu no lugar de `cfe_redirect_arguments`. Só o contexto do trecho é outro.
- `docs-up141` e `docs-n262`: só muda o contexto.

O lote 5 não mexe em `native_sdk/`: os hashes do manifesto da 3.14 ficam como estavam (calculados, não conferidos).

**JS116 em desenvolvimento com a 3.14.5:** `out/js116-3-14.diff` (91c08a91f03e), por cima da série, no fim dela. Causa: o DDC da 3.14 escreve `T$.dynamic()` onde o da 3.6.2 escreve `dart_rti._Universe.eval(…)`; a troca não achava o texto e era pulada calada. Conferido no texto da 3.14.5:
- `dart_rti._Universe.eval` (linha 17127) e `dart_rti._theUniverse` (18390) existem com a mesma forma: a troca de `_asyncRethrow` vale.
- `dart_rti.evalInInstance` (18428) é igual, e a regra de tipos traz `"Future.T"` para `async|Future` e `async|_Future` como na 3.6.2: `"@(Future.T)"` vale.
- `completer.isCompleted` (48811) e `completer.isSync` existem.

**Trocas que não acham o texto** (lista inteira, aplicada em ordem; `edits_table.py` e `patches_table.py`, em `out/`):

| desenvolvimento, `patch_dart_sdk` | 3.6.2 | 3.14.5 | par |
|---|---|---|---|
| `dart.tearoff`, `_boundObject[_boundName]`, igualdade e hash da função ligada (4) | não | sim | só existem na 3.14 (d3) |
| `IdentityMap.V … _as(value)` / `_as(value$)` | sim / não | não / sim | uma é a outra (d3) |
| `instanceType(obj)` antes de `_Universe` / de `T$.LegacyJavaScriptObject()` | sim / não | não / sim | uma é a outra (d3) |
| `object.then(…eval…)` / `object.then(T$.dynamic()…)` | sim / não | não / sim | uma é a outra (`js116-3-14`) |

As outras 31 acham o texto uma vez nos dois arquivos.

Produção (`sdk_patches.rs` e `v3_14.rs`): as 7 trocas novas do lote 5 acham o texto nas duas bibliotecas. 30 das antigas não acham o da 3.14.5, e cada uma tem a sua forma da 3.14, em `v3_14.rs` (d2) ou ao lado dela em `PATCHES`. Nenhuma ficou sem par.

**Teste:** `the_corrections_find_their_text_in_3_6` e `…_in_3_14` (`emit_js/src/lib.rs`): só as trocas da outra versão podem não achar o texto. `check-sdk-3-14.sh tests` gera o `dart_sdk.js` da 3.14.5 e recusa teste pulado. Nada disso foi compilado.

## 12. Sobre a árvore com a N25 (01/01)
**Série em `out/serie25/`** (ORDER, SHA256, BASE, TREE). Base: lote 5 v21 (e55e3fe6236f) + 01-n266, 02-n259, 03-n259-check, 04-n290, 05-n301 + N191 + os seis diffs finais da N25 = árvore e6de786043be. Com a série inteira: e25030645174. A `serie19` saiu. O que mudou em relação a ela:
- **d4:** `stopStreamingTimeline` e `streamTimelineTo` passam de `1 1 0` para `1 1 1` em `effects.tsv`. As duas só chamam `throw_unsupported`, que chama `dartforge_unsupported_error_new`, `1 1 1` na tabela da N259: o construtor do erro roda Dart. Sai a linha de `SCALAR_NATIVES` em `tests/ownership.rs`, lista que a N25 apagou.
- **d4b-ownership-3-14 (novo, logo depois do d4):** seis linhas em `ownership.tsv`. Cada uma foi lida contra a assinatura e o corpo da função no runtime, a declaração em Dart e a linha da função irmã; a regra de saída de `build.rs` contra `effects.tsv` também foi conferida por leitura.
- **ci-3-14, docs-up141 e docs-n262:** só o contexto de um trecho.

**d8, fim de linha no Windows** (`crates/differential/src/oracles.rs`). O `dart run` da 3.13 em diante escreve `print` com `\r\n` no Windows; o da 3.6.2 e o Node escrevem `\n`. O harness só trocava no SDK que não é o principal.
- Regra: `!direct && (!primary || (windows && versão >= 3.13))`. Com a 3.6.2 principal nada muda.
- O rótulo do cache muda só no caso novo (`dart-ea-lf-3.14.5`): uma resposta guardada com `\r\n` não é reaproveitada. Os outros rótulos ficam iguais, e o cache do CI continua valendo.
- A resposta direta, a do nativo, continua crua.
- Teste `the_web_answer_of_a_main_sdk_3_14_has_unix_line_ends_on_windows`, no molde de `direct_vm_cache_does_not_reuse_or_normalize_dartdev_output`. Ele recebe o sistema como argumento, então vale também no Linux e no macOS.

**Windows com a 3.14.5, o que se sabe:** passou a compilação, a escolha do runtime, as fontes revisadas, `changed_sdk`, `corpus/sdk-3.14/native` 11 de 11 e as recusas de versão. **Não provado:** (1) o teste de interop de `rejection`, da árvore antiga; (2) `corpus/sdk-3.14/js`: 3 de 8 passaram (06, 07, 08) e **cinco** falharam (01 a 05), todos na linha 1 e com o DDC oficial "falhando" igual. Limite: só as primeiras linhas foram comparadas. Os cinco só contam como bons depois de rodar inteiros no Windows, na fase 6.

**Respostas oficiais aos casos novos do lote 5** (`out/v19/result.txt`, `result36.txt`): os 53 programas dão a mesma saída e o mesmo código na VM 3.6.2 e na 3.14.5; as 130 recusas dão na 3.14.5 o veredito e as linhas gravados. Nenhuma entrada nova em `cfe_3_14_5.txt` nem cabeçalho `// sdk-3.14:`.
