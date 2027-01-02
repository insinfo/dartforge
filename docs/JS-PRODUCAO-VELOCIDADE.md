# JS de produção: velocidade contra o `dart2js`

Rodada de 2026-10-28, noite (macOS). O `-O4` do `dartforge-jsprod` já saía
cerca de 8% menor que o `dart2js -O4` no corpus
(`docs/JS-PRODUCAO-TAMANHO.md` §21), mas ninguém tinha medido o **tempo de
execução**. Esta rodada mede, acha onde somos mais lentos e corrige o que dá
para corrigir sem crescer o arquivo de forma perceptível.

## 1. Método

* Máquina: Mac mini arm64 (10 núcleos), compartilhada com outros agentes —
  a carga variou de 3 a 60 durante a rodada.
* Node 24.21 (`/Volumes/ssd_dock/tools/rea/node-v24.21.0-darwin-arm64`) e
  Chrome headless (protocolo de depuração, `console` capturado) como
  segundo motor.
* `dart2js` do SDK 3.6.2 (`dart compile js -O4`, e o nível padrão, `-O1`,
  para comparar com o nosso `-O2`).
* Programas: `bench/performance/*.dart`, `bench/comparison/{bench,
  json_encode,nullable_equality,color_numeric,async_await}.dart` (o
  `trees` das rodadas de ARC é o de `bench/comparison/bench.dart`; outro
  `trees` está em `escaping_objects.dart`). Variantes para a web (no
  *scratchpad*, não versionadas): `collections.dart` e `color_numeric.dart`
  usam inteiros de 64 bits que o `dart2js` recusa (constantes trocadas por
  2^53 − 1 e `1 << 30`); o `main(List<String>)` do `json_encode.dart` vira
  `main()` (ver §6). `string_buffer.dart` usa `Isolate` e não roda na web
  (nem no `dart2js`).
* Tempo: o `Stopwatch` de cada programa, com `performance.now()` trocado,
  no Node, pelo tempo de CPU da *thread* principal
  (`process.threadCpuUsage()`; `window` definido para que os dois runtimes
  usem `performance.now`). Com a máquina carregada o relógio de parede
  variava 10×; o tempo de CPU da *thread*, bem menos. Programas sem
  cronômetro (`nullable_equality`, `color_numeric`): tempo de CPU do
  processo. No Chrome, relógio de parede (`performance.now`).
* Cada número é a mediana de 5 execuções (Node `-O4`), 3 (Node `-O2`,
  Chrome); em cada execução, a mediana das rodadas do kernel sem a
  primeira. As execuções dos três arquivos se alternam.
* A saída de cada programa (sem os tempos) é comparada entre os arquivos
  antes de medir. Diferem só os de semântica da web: `fresh_list_append`
  e `color_numeric` (`0.0 is int` é verdadeiro na web; o nosso e o
  `dart2js` divergem da VM em linhas diferentes, e o nosso não mudou
  nesta rodada).
* Perfis: `node --cpu-prof` no arquivo `--no-minify` (nomes legíveis) e no
  minificado (posição → trecho do código).

## 2. Onde era mais lento, e por quê

A medida inicial (`-O4`, Node) tinha 20 kernels acima de 1,2× o `dart2js`.
Os perfis apontaram sete causas:

1. **Protótipos de `Number` e `String` em modo dicionário.** O
   `_installProperties` do runtime copiava os membros de `Object` para o
   protótipo JavaScript e depois redefinia os sobrescritos (`toString`, o
   *getter* `runtimeType`) com outros atributos. O V8 transforma em
   dicionário um protótipo cuja propriedade é reconfigurada, e só um
   *inline cache* com receptor objeto o devolve ao modo rápido — os
   receptores de `Number.prototype` e `String.prototype` são primitivos.
   Toda chamada de método de extensão em número ou *string*
   (`i[$toDouble]()`, `s[$isEmpty]`, `n[$modulo](m)`) virava busca lenta:
   `point_sum` 10× mais lento, `strings/hashes` 3×, `json/utf8_bytes` 4×.
2. **`t$R("receita")` reavaliado a cada uso.** O `_Universe.eval` passa por
   quatro chamadas até o `Map` que guarda a rti canônica; as receitas do
   runtime estão em caminhos quentes (cada `Future`, cada `await`, os
   `is`/`as` do SDK, o `sort` genérico). No `async_await`, 17% do tempo.
3. **`async` sem `await` passando por gerador.** Dois terços das chamadas
   do `async_await` são `leaf`, que não espera nada, e mesmo assim criava o
   gerador e o passo `next()`/`done`.
4. **`for-in` por `for…of`.** O protocolo de iterador do JavaScript sobre um
   *array* é várias vezes mais lento que o laço por índice que o `dart2js`
   escreve.
5. **`length`, `[]` e `[]=` por métodos.** `l[$length]`, `l[$_get](i)` e
   `l[$_set](i, v)` mesmo quando o mundo prova que o receptor é um *array*
   (§21.4 da especificação de tamanho já fazia a leitura em `-O4`).
6. **`null` antes dos campos de construtores `const`.** O construtor
   `const` gravava `null` em todos os campos (a ordem das propriedades é a
   da canonicalização); o V8 dá ao campo que nasce `null` a representação
   geral, e cada `double` gravado depois vira um objeto: o `Point`
   temporário de `temporary_objects` alocava um número por campo.
7. **Chamadas de identidade e máscaras.** `i.toDouble()` era uma chamada de
   método num número, e `x & 0xFF` levava o `>>> 0` do `JSNumber.&` mesmo
   com resultado já não negativo.

## 3. O que mudou

Todas as formas valem só na produção; o desenvolvimento (contrato do DDC)
não muda. Cada uma tem a sua chave de diagnóstico (`=0` desliga).

| mudança | onde | chave | níveis |
| --- | --- | --- | --- |
| membros de extensão reunidos num objeto novo e definidos **uma vez** no protótipo nativo (remendo do `_applyExtension`) | `emit_js/src/sdk_patches.rs` | `DARTFORGE_JSPROD_FAST_PROTOTYPES` | todos |
| `t$R` guarda o que avaliou num `Map` próprio (mesmos objetos canônicos, uma busca) | `emit_js_production/src/own_sdk.rs` | `DARTFORGE_JSPROD_RECIPE_CACHE` | todos |
| corpo `async` sem `yield` no texto vira função comum, chamada uma vez no mesmo passo registrado na zona (`_wrapJsFunctionForAsync`), com o mesmo *completer* e os mesmos `_asyncStartSync`/`_asyncReturn`/`_asyncRethrow` | `emit_js/src/body.rs` | `DARTFORGE_JSPROD_SYNC_ASYNC_BODIES` | todos |
| `length`/`isEmpty`/`isNotEmpty` de receptor provado primitiva indexável → `.length` | `emit_js/src/expr.rs` | `DARTFORGE_JSPROD_NATIVE_LENGTH` | todos |
| `for (x in l)` com `l` provado *array* (ou *typed array*) → laço por índice, com o tamanho comparado a cada passo (§16.32) | `emit_js/src/body.rs` | `DARTFORGE_JSPROD_INDEXED_LOOPS` | todos |
| `r[i]` checado com receptor e índice sem efeitos → `(r[i] ?? r[$_get](i))`: o método só para `undefined`/`null` (fora da faixa, onde lança o `RangeError`; ou elemento `null`, que devolve de novo). Um texto que lê uma propriedade vai antes para um temporário: pode ser um getter, e o código dele pode trocar a lista | `emit_js/src/expr.rs` | `DARTFORGE_JSPROD_CHECKED_READS` | `-O1`–`-O3` |
| `r[i] = v` com faixa confiada e sem checagem de parâmetro no SDK → escrita JavaScript; num `JSArray`, antes, a checagem de lista imutável (`immutable$list`, pelo próprio `checkMutable`); índice ou valor com efeitos vão a temporários na ordem do Dart | `emit_js/src/expr.rs` | `DARTFORGE_JSPROD_INDEX_SET` | `-O4` |
| `n.toDouble()` (número não anulável) e `i.toInt()` (`int`) → `n` | `emit_js/src/call.rs` | `DARTFORGE_JSPROD_NUMBER_IDENTITY` | todos |
| `x & k` com `k` literal de 0 a 2^31 − 1 sem `>>> 0` | `emit_js/src/expr.rs` | `DARTFORGE_JSPROD_MASK` | todos |
| construtor `const` cujas gravações já vêm na ordem da declaração (campos com inicializador, `this.x`, lista de inicializadores) sem os `null` iniciais; os outros os mantêm | `emit_js/src/module.rs` | `DARTFORGE_JSPROD_CONST_ORDER` | todos |

O filtro do mundo (`emit_js_production/src/filter.rs`) ganhou
`typed_array_class` (todas as instâncias abaixo da classe são *typed
arrays*: a escrita não precisa da checagem de imutabilidade).

Defeito corrigido no caminho: `parity_get` escrevia `(i & 1) === 0` com a
precedência da igualdade, mas uma condição sai do `emit_cond` como texto e
o `!` a toma como primária — `!i.isEven` virava `!(i & 1) === 0`, sempre
falso, em todos os níveis da produção. As formas de paridade (e as novas
de `isEmpty`) saem entre parênteses.

Testes: `emit_js_production/tests/native_members.rs` roda
`emit_js/tests/programs/native_members.dart` (cada forma acima, inclusive
escrita em lista `const`, ordem de avaliação de índice e valor, `async`
sem `await` com erro, zona e `this`) em `-O1`, `-O2` e `-O4`, com todas as
chaves ligadas e desligadas, contra a VM.

Nota de histórico: o *index* do repositório é compartilhado com outros
agentes, e o commit `d69f5cbd` (“Give the lean area test the descriptor
the runtime reads”), feito em paralelo, levou as mudanças de `length`,
`for-in` por índice e leitura/escrita indexada que estavam preparadas para
o commit desta série; o commit seguinte (`5f8b674a`) registra isso.

## 4. Resultado

### 4.1 Node, `-O4` contra `dart2js -O4` (ms; mediana de 5)

| kernel | antes | depois | `dart2js -O4` | depois/`dart2js` |
| --- | ---: | ---: | ---: | ---: |
| `calls/shapes` | 2,5 | 1,4 | 3,9 | 0,36 |
| `calls/closures` | 6,7 | 6,0 | 4,8 | 1,25 |
| `calls/fib` | 5,1 | 4,8 | 4,5 | 1,07 |
| `escaping_objects/trees` | 16,4 | 16,5 | 16,4 | 1,01 |
| `escaping_objects/linked_list` | 8,9 | 8,9 | 8,7 | 1,02 |
| `fresh_list_append` | 25,6 | 25,2 | 24,7 | 1,02 |
| `json/decode_small` | 12,7 | 11,3 | 9,3 | 1,22 |
| `json/encode_small` | 22,1 | 20,6 | 14,3 | 1,44 |
| `json/decode_medium` | 16,9 | 14,3 | 12,8 | 1,12 |
| `json/encode_medium` | 33,5 | 31,5 | 23,6 | 1,33 |
| `json/decode_large` | 35,4 | 30,0 | 30,2 | 0,99 |
| `json/encode_large` | 68,6 | 65,7 | 50,3 | 1,31 |
| `json/indented` | 32,8 | 32,0 | 27,0 | 1,19 |
| `json/utf8_bytes` | 81,1 | 29,4 | 21,5 | 1,37 |
| `json/reviver` | 13,1 | 11,0 | 9,1 | 1,21 |
| `numeric/mandelbrot` | 5,1 | 5,5 | 5,4 | 1,02 |
| `numeric/collatz` | 187,3 | 192,9 | 127,7 | 1,51 |
| `objects_in_collections/object_list` | 7,1 | 5,0 | 3,5 | 1,43 |
| `objects_in_collections/object_sort` | 21,3 | 14,9 | 15,3 | 0,97 |
| `objects_in_collections/map_int_object` | 12,2 | 11,0 | 4,5 | 2,44 |
| `objects_in_collections/map_str_object` | 4,6 | 3,3 | 3,5 | 0,94 |
| `strings/build` | 16,0 | 14,2 | 12,4 | 1,15 |
| `strings/hashes` | 33,1 | 11,0 | 10,6 | 1,04 |
| `temporary_objects/points` | 21,2 | 11,4 | 9,0 | 1,27 |
| `temporary_objects/point_sum` | 33,6 | 3,4 | 3,5 | 0,97 |
| `typed_data/product_f64` | 3,5 | 3,5 | 3,4 | 1,03 |
| `typed_data/fnv_bytes` | 54,7 | 54,7 | 55,2 | 0,99 |
| `typed_data_widths/mixed_f32_i16` | 6,8 | 6,8 | 6,9 | 0,99 |
| `typed_data_widths/sum_i32` | 6,7 | 6,7 | 6,8 | 0,99 |
| `collections/sieve` | 21,9 | 7,9 | 8,5 | 0,93 |
| `collections/list_add` | 4,3 | 4,3 | 5,0 | 0,86 |
| `collections/list_read` | 6,8 | 6,8 | 6,8 | 1,00 |
| `collections/list_sort` | 578,0 | 324,1 | 138,6 | 2,34 |
| `collections/map` | 31,1 | 27,4 | 28,6 | 0,96 |
| `collections/set_str` | 9,0 | 9,1 | 16,4 | 0,55 |
| `bench/numeric` | 1408 | 1379 | 1184 | 1,16 |
| `bench/strings` | 41 | 40 | 64 | 0,63 |
| `bench/json` | 76 | 82 | 70 | 1,17 |
| `bench/fib`, `bench/trees` | 12, 17 | 12, 17 | 11, 17 | ≈1 |
| `async_await` | 2132 | 1154 | 250 | 4,63 |
| `json_encode/ascii_json` (µs/op) | 30,3 | 28,8 | 18,4 | 1,57 |
| `json_encode/latin1_json` (µs/op) | 29,9 | 27,9 | 18,2 | 1,53 |
| `json_encode/mixed_utf16_json` (µs/op) | 45,6 | 43,2 | 33,6 | 1,29 |
| `json_encode/*_string_buffer` | ≈ | ≈ | ≈ | ≈1 |
| `nullable_equality`, `color_numeric` (CPU do processo) | 26,5, 46,1 | 27,6, 50,1 | 25,6, 46,1 | ≈1 |

(`bench.dart` mede com `elapsedMilliseconds`: resolução de 1 ms.)

### 4.2 Chrome headless, `-O4` contra `dart2js -O4` (ms; mediana de 3)

| kernel | antes | depois | `dart2js -O4` |
| --- | ---: | ---: | ---: |
| `calls/shapes` / `closures` / `fib` | 2,2 / 6,6 / 5,1 | 1,4 / 5,4 / 5,1 | 1,4 / 3,4 / 5,1 |
| `temporary_objects/points` / `point_sum` | 16,5 / 29,2 | 10,2 / 3,4 | 9,0 / 3,4 |
| `objects_in_collections/object_list` / `object_sort` | 6,7 / 19,4 | 5,4 / 14,7 | 5,9 / 15,4 |
| `objects_in_collections/map_int_object` / `map_str_object` | 10,4 / 4,8 | 9,6 / 2,7 | 2,7 / 3,2 |
| `collections/sieve` / `list_sort` | 21,6 / 460,5 | 7,0 / 284,4 | 7,5 / 120,8 |
| `json/encode_small` / `decode_large` / `utf8_bytes` | 12,5 / 25,6 / 82,7 | 11,2 / 21,6 / 21,9 | 6,8 / 24,2 / 16,8 |
| `strings/build` / `hashes` | 14,6 / 28,1 | 12,9 / 10,2 | 12,6 / 9,8 |
| `async_await` | 1736 | 1034 | 224 |
| `bench/numeric` / `strings` / `json` | 335 / 53 / 76 | 335 / 51 / 76 | 305 / 44 / 70 |

O Chrome confirma o Node: os mesmos kernels melhoraram e os mesmos
continuam atrás.

### 4.3 Node, nosso `-O2` contra o `dart2js` padrão (`-O1`)

Mediana de 3; a carga da máquina subiu durante esta medida (o
`collections/map` variou 2× entre execuções do mesmo arquivo), então só as
diferenças grandes contam.

| kernel | antes | depois | `dart2js` (`-O1`) | depois/`dart2js` |
| --- | ---: | ---: | ---: | ---: |
| `calls/shapes` | 2,6 | 1,6 | 9,1 | 0,18 |
| `json/decode_medium` | 29,0 | 21,5 | 23,6 | 0,91 |
| `json/encode_medium` | 62,8 | 51,8 | 43,5 | 1,19 |
| `json/utf8_bytes` | 146,1 | 57,4 | 39,0 | 1,47 |
| `objects_in_collections/object_list` | 11,8 | 8,8 | 5,6 | 1,57 |
| `objects_in_collections/object_sort` | 81,8 | 74,7 | 31,1 | 2,40 |
| `strings/hashes` | 34,6 | 11,3 | 10,8 | 1,05 |
| `temporary_objects/points` | 21,2 | 11,4 | 9,0 | 1,27 |
| `temporary_objects/point_sum` | 34,8 | 3,4 | 3,4 | 1,00 |
| `collections/sieve` | 67,5 | 69,2 | 49,7 | 1,39 |
| `collections/list_add` | 18,5 | 19,3 | 12,5 | 1,54 |
| `collections/list_read` | 29,7 | 6,9 | 7,0 | 0,99 |
| `collections/list_sort` | 843,7 | 723,1 | 374,9 | 1,93 |
| `async_await` | 3460 | 2302 | 1076 | 2,14 |
| `json_encode/mixed_utf16_json` (µs/op) | 210,2 | 82,3 | 50,9 | 1,62 |

Em `-O2` ficam o `[]=` e o `add` checados no método (§7).

## 5. Tamanho

Corpus `corpus/js` (273 programas), como na §21.7 da especificação de
tamanho (sem `--enable-asserts`, `gzip -9`):

| nível | antes | depois | diferença | `dart2js` do nível | depois/`dart2js` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `-O2` | 10.305.846 (gz 3.492.719) | 10.362.665 (gz 3.509.656) | +56.819 (+0,55%; gz +0,48%) | 12.416.485 (gz 4.047.873) | 0,835× (gz 0,867×) |
| `-O4` | 10.175.736 (gz 3.457.004) | 10.241.372 (gz 3.475.268) | +65.636 (+0,65%; gz +0,53%) | 11.024.980 (gz 3.582.721) | 0,929× (gz 0,970×) |

Por mudança (`-O4`, com `--enable-asserts`, chave desligada contra todas
ligadas): `length` nativo +20 KB (gz −1,5 KB: `.length` repete mais que os
símbolos minificados), `for-in` por índice +21 KB (gz +7,7 KB), escrita
indexada +21 KB (gz +6,2 KB); o `async` sem gerador, as identidades, as
máscaras e a ordem dos `const` encolhem. Os projetos (`limitless_ui`,
`new_sali`) não foram medidos nesta rodada.

## 6. Medidos e descartados

* **`add` de `JSArray` como `push` no lugar** (`fixed$length` e o
  `checkGrowable` do próprio `JSArray`, `-O3` em diante): depois dos
  protótipos rápidos, `list_add` e `object_list` não mudaram além do
  ruído, e o corpus crescia 50 KB (o SDK tem muitos `add`). Fora.
* **Tabela preguiçosa de receitas** (`t$E(k)` com a receita numa tabela e
  o resultado num *array*): tão rápida quanto o cache em `Map`, mas o gzip
  do corpus crescia 0,6% (os índices comprimem pior que as receitas
  repetidas). Trocada pelo cache dentro do `t$R`.
* **Ordenação pelo `Array.prototype.sort`** (o que o `dart2js` 3.6 faz no
  `JSArray.sort`): é estável e o `Sort.sort` do Dart não é; com elementos
  iguais distinguíveis a saída deixaria de ser a da VM em `-O1`/`-O2`.
  Não tentado.

## 7. O que continua mais lento, e por quê

* **`async_await` (4,6×).** O contrato do DDC compila `async` com geradores
  JavaScript (`function*` e um passo `next`/`throw` por `await`); o
  `dart2js` escreve uma máquina de estados com `switch`. Sobra o custo do
  gerador em cada `await`, o GC das molduras dos geradores (19% do tempo) e
  as avaliações de rti por ambiente (`T[_eval]("…")`, um `Map` por rti) do
  `_Future`. A máquina de estados veio na rodada seguinte (§9.2): 2,2×;
  os caminhos do runtime, na terceira (§10.2): ~1,4×.
* **`list_sort` (2,3×).** O `JSArray.sort` do DDC é o `Sort.sort` do Dart
  (*quicksort* de dois pivôs em Dart), com `Comparable.compare(a as
  Comparable, b as Comparable)` checado a cada comparação; o do `dart2js`
  chama o `Array.prototype.sort` nativo com o comparador. Ver §6.
* **`map_int_object` (2,4×).** O `IdentityMap`/`LinkedMap` do runtime
  guardam em `Map` do JavaScript; o `JsLinkedHashMap` do `dart2js` guarda
  chaves inteiras num objeto (`_nums`) com células encadeadas. Medido na
  §9.5 e feito na §10.1.
* **`collatz` (1,5×).** `x >> 1` com `x` de sinal desconhecido é
  `x > 0 ? x >>> 1 : x >> 1 >>> 0` (`dart.shrCount`); a inferência do
  `dart2js` prova `x` não negativo e escreve `x >>> 1`. Precisaria de uma
  análise de faixa por variável local.
* **JSON (codificar 1,3–1,6×, decodificar 1,0–1,2×).** O `_JsonStringifier`
  do runtime aloca um `List.filled` por mapa (com a rti do ambiente
  avaliada a cada vez) e escreve no `StringBuffer` por chamadas de método;
  o do `dart2js` é o mesmo código, mas com *inlining* e a inferência de
  tipos que o nosso mundo fechado não tem.
* **`closures` (1,25×).** Uma *closure* Dart aqui é uma função JavaScript
  com a rti numa propriedade; no `dart2js`, um objeto de classe com
  `call$1`, que o V8 trata como chamada monomórfica.
* **`-O2`**: as leituras indexadas checadas ficaram no `??`, mas o `add` e o
  `[]=` de `JSArray` continuam com a checagem de covariância do elemento
  no próprio método (`instanceType(this)[_eval]("…")[_as](v)`): o contrato
  do DDC checa no chamado, e o `dart2js` só no chamador quando o tipo
  estático não é exato.

Defeito encontrado e **não** corrigido nesta rodada: o `main(List<String>
args)` recebia `undefined` nos dois perfis (`m.main()` sem argumentos,
`bundle.rs` e `module.rs`); a VM e o `dart2js` passam uma lista vazia. O
`bench/comparison/json_encode.dart` caía em `for (… in arguments)`.
Corrigido na rodada seguinte (§9.1).

## 8. Validação

* `dartforge-differential --production` em `corpus/js`: a cada commit,
  274/274 em `-O2` e 254/254 em `-O4` (20 excluídos, nenhum passando);
  nos três últimos estados e no final também 274/274 em `-O1` e 258/258
  em `-O3` (16 excluídos); desenvolvimento 274/274; `corpus/modern` 26/26 em
  produção (`-O2` e `-O4`; desenvolvimento 24/26, os mesmos dois de antes,
  340 e 341, rejeitados pelo *frontend*).
* Testes de `emit_js` e `emit_js_production`, inclusive os ignorados, com
  Node, Dart e `DARTFORGE_SDK_LIB`: só o `tests/identity.rs` de
  `p3_classes` falha, como antes; o novo `native_members` passa.
* `clippy -D warnings` e `rustfmt` nos arquivos tocados. O `crates/emit_js`
  mudou só em caminhos guardados por `ctx.production()` e no remendo do SDK
  de produção: o texto do perfil de desenvolvimento é o mesmo.
* Cada commit foi validado numa exportação limpa (`git archive` do HEAD
  mais o *patch*) com `CARGO_TARGET_DIR` próprio.

## 9. Segunda rodada: `main(args)` e `async` como máquina de estados

Rodada de 2026-10-28, fim da tarde. Mesma máquina, mesmos motores e o mesmo
método da §1 (mediana de 5 execuções no Node `-O4`, 3 no Chrome e no
`-O2`); a carga da máquina ficou entre 3 e 6. “Antes” é o `fb01240b`, o fim
da §3.

### 9.1 `main(List<String> args)`

O `dart2js` 3.6 chama `callMain([])`, e o `callMain` passa
`convertMainArgumentList(args)`: um `JSArray<String>` vazio e crescível —
**não** lê `process.argv` nem sob o Node (só um `dartMainRunner` global
mudaria isso). Um segundo parâmetro posicional recebe `undefined`, lido
como `null`. A VM sem argumentos passa uma lista vazia (não modificável).

Agora a entrada passa `_interceptors.JSArray.of(<rti de JSArray<String>>,
[])` e, se `main` tem dois parâmetros posicionais, `null` no segundo
(`emit_js/src/module.rs`, `main_arguments`; a produção lê a chamada do
`main.mjs`, `bundle::entry_from_mjs`). Vale nos dois perfis: no de
desenvolvimento muda só o `main.mjs` de um `main` com parâmetros, que
passa a importar `_interceptors` e `dart_rti`. O
`bench/comparison/json_encode.dart` roda sem modificação nos dois.

Testes: `emit_js/tests/programs/main_arguments.dart` e
`main_arguments_message.dart`, contra a VM no desenvolvimento
(`tests/basic.rs`) e em `-O1`, `-O2` e `-O4`
(`emit_js_production/tests/main_arguments.rs`).

### 9.2 `async` como máquina de estados

`emit_js/src/async_machine.rs`, só na produção, chave
`DARTFORGE_JSPROD_ASYNC_MACHINE` (`=0` volta ao gerador;
`DARTFORGE_JSPROD_ASYNC_MACHINE_DEBUG=1` diz quais funções ficaram com o
gerador e por quê).

O emissor continua escrevendo o corpo do gerador (cada `await` é um
`yield`); o texto é analisado pelo `oxc` (com o `oxc_semantic` para os
escopos) e reescrito por emenda, como o `dart2js` escreve o seu:

```js
mid(i) {
  let t$completer = async._makeAsyncAwaitCompleter(T), t$goto = 0, a, b;
  let t$body = async._wrapJsFunctionForAsync((t$code, t$res) => {
    if (t$code === 1) { async._undelivered = false; try { return async._asyncRethrow(t$res, t$completer); } catch (t$x) { async._undelivered = true; throw t$x; } }
    switch (t$goto) {
      case 0: t$goto = 1; return async._asyncAwait(leaf(i), t$body);
      case 1: a = t$res; t$goto = 2; return async._asyncAwait(leaf(i + 1), t$body);
      case 2: b = t$res; return async._asyncReturn(a + b, t$completer);
    }
  });
  return async._asyncStartSync(t$body, t$completer);
}
```

* **Os mesmos auxiliares do runtime**, na mesma ordem: o mesmo *completer*,
  o mesmo passo registrado na zona (`_wrapJsFunctionForAsync`), o mesmo
  `_asyncStartSync` (o primeiro passo síncrono, o `isSync` depois dele), o
  mesmo `_asyncAwait` (um `then` por `await`, o `await` de um não-*future*
  por um `_Future` já completo), o mesmo `_asyncReturn` (completa síncrono
  depois do primeiro `await`, como o `dart2js`). A ordem do laço de eventos
  é a do gerador, que já era a da VM: some só o objeto gerador, os
  resultados `{value, done}` e as molduras.
* **Um erro da própria entrega** (a pilha que acaba dentro do
  `_asyncRethrow`, uma zona que lança ao agendar) sai do passo com a marca
  `async._undelivered`, e o laço do `_wrapJsFunctionForAsync` o leva a quem
  chamou (JS345). O laço põe a marca também antes de chamar o
  passo com um erro, e o passo a tira: um passo em que já não há pilha para
  entrar seria chamado sem fim. O caminho normal não lê a marca. Um `return`
  dentro de um `try … catch` copiado guarda o valor em `t$ret` e entrega fora
  dele: o `catch` é do valor, não da entrega.
* **Código sem `yield` é copiado como está**, renomeando só as variáveis
  içadas; `return`, `break` e `continue` que saem da parte copiada viram
  saltos (`t$goto = N; break;`, ou `continue t$sm` de dentro de um laço ou
  `switch` copiado).
* **As declarações dos blocos que têm `yield` sobem para a função** (têm
  de sobreviver aos passos), renomeadas se o nome já existe (parâmetro,
  outra variável, nome livre); uma sem inicializador dentro de um laço
  volta a `undefined` a cada volta.
* **Ordem de avaliação**: numa expressão com `await`, o que é avaliado antes
  dele vai a um temporário, a menos que nada possa mudá-lo — literal,
  `this`, variável nunca reatribuída, nome de módulo, a rti de uma receita;
  um local de uma função envolvente (que uma *closure* compartilha) é
  sempre guardado. `x + await f()` lê `x` antes, como a VM.
* **Controle**: laços, `if`, `switch` (os testes em sequência, com `===`),
  rótulos, `&&`/`||`/`??` e `?:` com `await` viram estados. `try`/`catch`/
  `finally` seguem o esquema do `dart2js`: `t$handler` é o estado do
  tratador corrente (um erro lançado num passo volta pelo laço protegido do
  `_wrapJsFunctionForAsync` com o código 1 e vai a ele), e um `finally`
  continua nos estados empilhados em `t$next` (o fim normal, um `return`,
  um `break` que o atravessa, ou o relançamento do erro pendente).
* **A IIFE do emissor dentro de um gerador**
  (`yield* (function*() {…}).call(this)`, usada por coleções com `for`/`if`
  que esperam dentro delas) é embutida: o seu `return` vira atribuição e
  salto. Uma coleção que não espera nada é uma seta chamada ali,
  `(() => {…})()`: não vira estados, e a variável de laço que só ela lê não
  conta como capturada.
* **A pilha `t$next`** volta ao tamanho de antes quando um erro sai de um
  `finally` de dentro: o tratador de fora corta o que ficou nela. Só os `try`
  que contêm outro com `finally` guardam o tamanho.
* **`sync*`** é a mesma máquina, avançada pelo `_SyncStarIterator` do SDK,
  como no `dart2js`: `yield e` é `return it._current = e, 1`, `yield* e` é
  `return it._yieldStar(e)`, o fim devolve 0, e um erro que sai do corpo vai
  para `it._datum` e devolve 3. Cada iterador tem as suas variáveis, com uma
  cópia dos parâmetros que o corpo escreve. O estado muda antes de o valor de
  um `yield` ser avaliado, e depois de o iterável de um `yield*` ser avaliado,
  como no `dart2js`: é o que decide o resultado de um corpo que avança o
  próprio iterador. O runtime confia no iterável de um `yield*`: o emissor o
  converte sempre, também numa função de retorno `dynamic` ou `Object`. O iterável e o iterador recebem o tipo dos elementos, numa
  chave privada do SDK, e montam o próprio (`$ti`) num *getter*, na primeira
  vez que alguém o lê; o `dart2js` os cria sem tipo quando nenhum código do
  programa o lê.
* **Laços de um `sync*`.** As variáveis da máquina moram na função de fora, e
  o motor as lê e grava na memória a cada volta; num gerador, ficam em
  registradores. Por isso as que um laço sem `yield` usa ganham uma cópia no
  bloco desse laço, lida na entrada e devolvida em cada saída; os passos que
  não passam por ele não pagam nada. Um laço que tem `yield`
  mas pode dar voltas sem ele (`if (c) yield x;`) continua um laço do
  JavaScript, e os estados guardam só o resto da volta depois do `yield`. Se
  esse laço é um `for…of`, ou tem o `yield` dentro de um `try`, o corpo fica
  com o gerador: pelos estados, cada volta custaria mais do que nele. Se algo
  dentro de um laço com cópias avança o próprio iterador, lança, como o
  gerador.
* **Recusas** (fica o gerador): uma variável de laço capturada por uma
  *closure* (perderia a ligação por iteração), declaração por padrão,
  laço de um `sync*` que pode dar voltas sem `yield` e não se copia,
  `yield*` que não é do emissor, `yield` em *template*, em chave computada, em `delete`,
  em atribuição lógica ou em chamada opcional, `for-in` com `yield`,
  `arguments`, `new.target`, `return`/`break` que saem de um corpo de
  `finally` com estados.

Cobertura: no corpus, todos os corpos `async` com `await` viram máquina
(no programa de teste, só o da variável de laço capturada fica com o
gerador); no `new_sali`, 1.067 viram máquina e sobram os geradores de
`async*`, que tem outro protocolo (`_asyncStarHelper`) e de que nenhum dos
*kernels* depende.

Testes: `emit_js/tests/programs/async_state_machine.dart` (laços,
`switch`, rótulos, `try`/`catch`/`finally` com `await` em cada parte,
`return` e `break` através de `finally`, erro antes do primeiro `await`,
`rethrow`, erro de `finally` substituindo o pendente, ordem de avaliação,
*closures*, parâmetro capturado mudado durante o `await`, microtarefas,
*timers*, `then`, `Completer`, `Future.wait`, `async*`, zona) contra a VM
no desenvolvimento e em `-O1`, `-O2`, `-O4`, com a chave ligada e
desligada (`emit_js_production/tests/async_state_machine.rs`);
`corpus/js/642`, `1014`, `1015`, `1016` e `1056`; testes de unidade da reescrita no
próprio módulo.

### 9.3 As receitas repetidas do runtime avaliadas uma vez

Com a máquina de estados, o perfil do `async_await` passou a ter o `t$R`
no topo (15%): cada `await` avalia ~4 receitas do runtime (`~(@)`,
`|b(@,|B)`, `|X<@>`… no `_awaitOnObject`, no `_wrapJsFunctionForAsync`, nos
ouvintes do `_Future`), cada uma uma busca no `Map` do §3. As receitas
repetidas **do programa** já eram variáveis declaradas logo depois do
runtime (`shapes.rs`); agora as chamadas **dentro de funções do runtime**
também contam: uma função roda depois de o arquivo carregar. O corpo de
uma IIFE roda enquanto o runtime carrega e mantém o `t$R`. Chave
`DARTFORGE_JSPROD_SDK_FIXED_RECIPES`; vale onde o arquivo é minificado
(`-O2` em diante).

O efeito vai além do `async`: o `Sort.sort` (`Comparable.compare(a as
Comparable, b as Comparable)`) e a codificação de JSON avaliavam receitas
a cada passo.

### 9.4 Resultado

Node, `-O4` contra `dart2js -O4` (ms; mediana de 5). “Máquina” é o commit
da §9.2; “receitas”, o da §9.3:

| kernel | antes | máquina | receitas | `dart2js -O4` | receitas/`dart2js` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `async_await` | 1165,5 | 672,0 | 538,5 | 245,0 | 2,20 |
| `collections/list_sort` | 321,6 | 316,3 | 225,5 | 120,0 | 1,88 |
| `json/encode_small` | 20,8 | 20,7 | 19,2 | 14,2 | 1,35 |
| `json/encode_large` | 64,4 | 65,3 | 61,3 | 49,9 | 1,23 |
| `json/decode_large` | 29,8 | 29,9 | 27,7 | 29,6 | 0,94 |
| `json/utf8_bytes` | 29,2 | 29,1 | 26,7 | 21,3 | 1,25 |
| `json_encode/ascii_json` (µs/op) | 27,9 | 27,9 | 25,3 | 17,8 | 1,42 |
| `json_encode/mixed_utf16_json` (µs/op) | 43,0 | 42,9 | 40,4 | 33,2 | 1,22 |
| `objects_in_collections/map_int_object` | 10,8 | 11,1 | 10,7 | 3,7 | 2,89 |

Os demais *kernels* da §4.1 ficaram no ruído (±5%). O `json_encode` desta
tabela ainda é a variante com `main()` (a mesma do §4, para comparar); o
original agora roda igual.

Chrome headless, `-O4` (ms; mediana de 3):

| kernel | antes | máquina | receitas | `dart2js -O4` |
| --- | ---: | ---: | ---: | ---: |
| `async_await` | 1020,5 | 597,0 | 522,0 | 226,0 |
| `collections/list_sort` | 283,9 | 283,3 | 213,5 | 128,3 |
| `json/encode_small` / `encode_large` | 11,2 / 62,1 | 11,1 / 60,8 | 10,2 / 59,6 | 6,8 / 48,3 |
| `json/utf8_bytes` | 22,2 | 21,8 | 20,8 | 16,8 |
| `objects_in_collections/map_int_object` | 9,6 | 9,4 | 9,5 | 2,7 |

Node, nosso `-O2` contra o `dart2js` padrão (`-O1`) (ms; mediana de 3):

| kernel | antes | depois | `dart2js` (`-O1`) | depois/`dart2js` |
| --- | ---: | ---: | ---: | ---: |
| `async_await` | 1500,5 | 845,0 | 754,5 | 1,12 |
| `collections/list_sort` | 535,6 | 404,7 | 224,2 | 1,81 |
| `collections/sieve` | 73,8 | 46,5 | 33,0 | 1,41 |
| `collections/list_add` | 19,7 | 12,0 | 9,1 | 1,32 |
| `json/encode_medium` | 35,2 | 32,4 | 26,1 | 1,24 |
| `json/utf8_bytes` | 35,1 | 32,0 | 24,6 | 1,30 |

(No `-O2` o `[]=` e o `add` de `JSArray` checam a covariância com uma
receita do runtime: o `sieve` e o `list_add` ganham com a §9.3.)

### 9.5 `map_int_object`: medido, não feito

O *kernel* faz 200 mil `m[k] = v` e 200 mil `m[i]` num `Map<int, Item>`.
O nosso `IdentityMap` guarda num `Map` do JavaScript; o `JsLinkedHashMap`
do `dart2js` guarda as chaves inteiras num objeto (`_nums`) apontando para
células encadeadas (a ordem de inserção fica na lista das células). No
mesmo padrão de acesso, em JavaScript puro (Node, ms):

| representação | ms |
| --- | ---: |
| `Map` (a nossa) | 10,3 |
| `Map` para a ordem + objeto `_nums` para a busca | 8,9 |
| objeto `_nums` + lista de células (a do `dart2js`) | 3,7 |

Só a representação do `dart2js` paga, e ela troca o `IdentityMap` inteiro:
iteração pelas células (as chaves de um objeto iteram em ordem numérica,
não na de inserção), `remove`, `clear`, `putIfAbsent`, os iteráveis de
`keys`/`values` e a checagem de modificação concorrente — todo mapa de
chave primitiva do programa passa por ela. Não coube nesta rodada; é o
próximo passo para este *kernel*.

### 9.6 Tamanho

Corpus `corpus/js`, como na §5 (`gzip -9`):

| nível | antes | máquina | receitas | `dart2js` do nível | depois/`dart2js` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `-O2` | 10.362.665 (gz 3.509.656) | 10.365.671 (gz 3.512.315) | 10.341.152 (gz 3.519.114) | 12.416.485 (gz 4.047.873) | 0,833× (gz 0,869×) |
| `-O4` | 10.241.372 (gz 3.475.268) | 10.244.385 (gz 3.478.020) | 10.224.278 (gz 3.485.084) | 11.024.980 (gz 3.582.721) | 0,927× (gz 0,973×) |

A máquina custa 3 KB no corpus (gz +2,7 KB): poucos programas têm `async`
com `await`, e o texto da máquina substitui o do gerador. As receitas
encolhem o arquivo (−20 a −25 KB) e crescem o gzip (+7 KB, +0,2%): o nome
curto da variável comprime pior que a receita repetida.

Projetos (`-O2`, o padrão): `limitless_ui` 3.354.408 → 3.349.301 (gz
942.210 → 944.878); `new_sali` 7.155.083 → 7.178.083 (gz 1.912.077 →
1.937.907, +1,4%): é o projeto com mais `async` (1.067 funções), e cada
`await` custa ~18 bytes a mais minificado (`n=7;return Rr(x,a);case 7:`
contra `(yield x)`). Continua em 0,895× do `dart2js -O2` (gz 0,918×).

### 9.7 Validação

* A cada commit, numa exportação limpa (`git archive` mais o *patch*) com
  `CARGO_TARGET_DIR` próprio: *build*, `clippy -D warnings`, testes de
  unidade de `emit_js` e `emit_js_production`, os ignorados
  `optimization_levels`, `int_parity`, `printed_names`, `native_members`,
  `main_arguments` e `async_state_machine`.
* `dartforge-differential --production`: `corpus/js` 274/274 em `-O1` e
  `-O2`, 258/258 em `-O3` e 254/254 em `-O4` (os excluídos de
  `production_levels.tsv`); desenvolvimento 274/274; `corpus/modern` 26/26
  em `-O2` (desenvolvimento 24/26, os mesmos dois de antes).
* `limitless_ui`: e2e 15/15 e as 48 rotas sem erro no Chrome; `new_sali`
  carrega sem erro — os dois com a máquina e as receitas.
* O `crates/emit_js` mudou fora de `ctx.production()` só no `main.mjs` do
  desenvolvimento (§9.1); a máquina de estados e as suas dependências do
  `oxc` só mudam o texto da produção.

## 10. Terceira rodada: mapas de chave primitiva e o runtime do `await`

Rodada de 2026-10-28, noite, até 29 de madrugada. Mesmo método da §1, mas
com a máquina **muito** mais carregada (carga de 10 a 74, outros dois
agentes compilando): os tempos absolutos saíram inflados (o `async_await`
do `dart2js` variou de 245 a 440 ms entre execuções) e só as razões medidas
na mesma execução, com os três arquivos alternados, contam. “Antes” é o
`6eee45b3` (fim da §9).

Commits: `eb85abd4` (§10.1), `ab6ed67a` (§10.2) e `aae6630f` (correção
da §10.2, ver o fim dela).

### 10.1 `IdentityMap` em células

O `IdentityMap` do runtime (todo mapa de chave `String`, `int` ou outra
primitiva, os literais desses mapas e os mapas `identity`) guardava as
entradas num `Map` do JavaScript. Agora, remendo do SDK de produção
(`emit_js/src/sdk_patches.rs`, chave `DARTFORGE_JSPROD_IDENTITY_MAP_CELLS`),
como o `JsLinkedHashMap` do `dart2js`:

* cada entrada é uma célula `{k, v, n, p}` numa lista duplamente encadeada
  na ordem de inserção;
* a célula é achada por três tabelas criadas sob demanda: `_strings`
  (objeto sem protótipo) para as chaves `String`, `_nums` (outro objeto sem
  protótipo) para os inteiros `k` com `(k & 0x3fffffff) === k` — a busca
  vira leitura de elemento — e `_rest` (um `Map`) para o resto (inteiros
  negativos ou grandes, `double`, `bool`, `null`, objetos dos mapas
  `identity`);
* `[]=` decide a tabela uma vez (`_put`/`_putIn`/`_link`); `remove`
  desliga a célula; `clear` solta as tabelas;
* `keys`/`values` continuam no `_JSMapIterable` (o `_map` do `IdentityMap`
  devolve um adaptador com `keys()`/`values()` sobre as células), com a
  checagem de modificação concorrente antes de cada passo, como antes;
  `forEach` anda nas células e checa depois de cada chamada.

Regras da VM, agora exatas (antes três divergiam):

* `-0.0` e `0` são a mesma chave e a célula guarda a **primeira** inserida
  (`<num, int>{}..[-0.0] = 1..[0] = 2` tem a chave `-0.0`; o `Map` do
  JavaScript normalizava para `0`);
* uma chave `NaN` nunca é achada de novo (a célula não entra em tabela):
  dois `m[double.nan] = …` dão duas entradas e `m[double.nan]` é `null`;
* um `null` que em JavaScript é `undefined` (o buraco de uma lista que cresceu,
  um grupo de `RegExp` que não casou, o resultado de uma função sem `return`) é a
  chave `null` (JS22). A célula de `null` entra em `_rest` sob as duas chaves:
  a busca continua com o mesmo texto e sem teste, e só a inserção de uma chave
  nova e a remoção em `_rest` conferem se ela é `null`. O `IdentitySet` faz o
  mesmo. Preencher com `null` a lista que cresce não bastaria, porque metade das
  origens medidas em `corpus/js/657` não é lista;
* `addAll` só conta como modificação as chaves novas (antes uma chamada
  durante a iteração lançava `ConcurrentModificationError` mesmo sem chave
  nova);
* `putIfAbsent` cujo `ifAbsent` insere a própria chave termina como
  `this[key] = value`.

Medidos e descartados (JavaScript puro, padrão do *kernel*): chaves
`String` no `_rest` (1,9 contra 1,6 ms em 200 mil operações; mapas pequenos
de JSON 15% mais lentos que com `_strings`); tabela de índices com
*arrays* paralelos de chaves e valores (menos variação de GC, mas mapas
pequenos 50% mais lentos); células por construtor em vez de literal (igual
no mínimo, pior na mediana); o truque do `dart2js` de forçar modo dicionário
na criação da tabela (o `Object.create(null)` do V8 já nasce assim).

Teste: `emit_js/tests/programs/identity_maps.dart` (ordem, os três tipos de
chave, `__proto__`/`constructor`/`"0"`, `-0.0`, `NaN`, `null`, `bool`,
`remove`, `clear`, `putIfAbsent`, `addAll`, `update`, iteradores e
modificação concorrente, mapas `identity`, JSON) contra a VM em `-O1`,
`-O2` e `-O4` (`emit_js_production/tests/identity_maps.rs`).

### 10.2 O runtime do `await`

Com a máquina de estados (§9.2), o perfil do `async_await` era quase todo
runtime: avaliação de rti por ambiente (`instanceType(this)[_eval]("…")`,
um `Map` por rti) no `_Future`, *getters* preguiçosos e `t$R`. Mudou, só na
produção:

| mudança | onde | chave |
| --- | --- | --- |
| `_FutureListener.handleValue` de um futuro da zona raiz, rodando na zona raiz, chama o *callback* como o `_RootZone.runUnary` faz, sem avaliar os dois argumentos de tipo que ele ignora | remendo de `async/future_impl.dart` | `DARTFORGE_JSPROD_FUTURE_PATHS` |
| `_Future._asyncComplete` e `_AsyncAwaitCompleter.complete` testam `value is Future` antes de `value is Future<T>` (um valor que não é `Future` não é `Future<T>`): o caso comum não avalia `Future<T>` | `future_impl.dart`, `async_patch.dart` | a mesma |
| um `static` preguiçoso de **biblioteca** vira propriedade de dados depois de inicializado ou escrito (`_rootZone`), como o comentário do `defineLazyField` do DDC pretendia | remendo de `ddc_runtime/operations.dart` | `DARTFORGE_JSPROD_LAZY_DATA_PROPERTIES` |
| `const int` calculado de literais e de outras constantes com `<<`, `>>`, `|`, `&`, `^`, `+`, `-`, `*`, operandos e resultado em `0..2^30` (`_FutureListener.maskValue = 1 << 0`, `stateThenAwait = stateThenOnerror \| maskAwait`) vira o número no uso, em vez de *getter* preguiçoso (o mundo não guarda a variável) | `emit_js/src/own_sdk.rs`, `world/src/lib.rs` | `DARTFORGE_JSPROD_FOLD_CONST_INTS` |
| a receita de uma *closure* que uma função do runtime cria (`dart.fn(f, t$R("~(@)"))` no `_awaitOnObject`) é declarada uma vez mesmo escrita uma vez só (a §9.3 só declarava as repetidas) | `emit_js_production/src/shapes.rs` | `DARTFORGE_JSPROD_SDK_CLOSURE_RECIPES` |

A ordem do laço de eventos não muda: os mesmos `scheduleMicrotask`, os
mesmos ouvintes, a mesma ordem; os atalhos só pulam avaliações de tipo cujo
resultado não era usado.

Defeito encontrado e corrigido no caminho (`aae6630f`): a primeira versão
convertia também os `static` preguiçosos de **classe**; o V8 transforma em
dicionário uma função cujo acessor é redefinido, e todo `static` da classe
ficava mais lento — o `Stopwatch` do `json_encode` levou o
`mixed_utf16_json` de 68 a 100 µs/op. Os de classe (`Zone._current`)
continuam com o *getter*; converter todos valia ~8% no `async_await`, e
só os de biblioteca vale parte disso (dentro do ruído desta rodada).

`async*` continua com o gerador: nenhum *kernel* o usa e o protocolo é outro
(`_asyncStarHelper`, `_IterationMarker`); não medimos ganho que justificasse a
máquina dele nesta rodada.

Teste: `emit_js/tests/programs/runtime_paths.dart` (estáticos preguiçosos
lidos, escritos, falhando e repetidos; `const` dobrados; futuros completados
com valor, com outro futuro, com `Future<Object>`, `Completer.sync`, erro,
microtarefas e *timers* na ordem da VM; zona com `runUnary` interceptado)
contra a VM em `-O1`, `-O2` e `-O4`, com as chaves ligadas e desligadas
(`emit_js_production/tests/runtime_paths.rs`).

Perfil do `async_await` depois: `Map.get` das avaliações de rti caiu de 15%
para 6% do tempo e o `t$R` saiu do topo; sobra o próprio `_Future`
(`_propagateToListeners`, as duas *closures* e o `_thenAwait` de cada
`await`, a criação do *completer*), que o `dart2js` também executa.

### 10.3 Resultado

Node, `-O4` contra `dart2js -O4` (ms, tempo de CPU da *thread*; mediana de
5 a 7 execuções alternadas). Duas execuções com carga diferente, para mostrar
que a razão se mantém:

| kernel | antes | depois | `dart2js -O4` | depois/`dart2js` |
| --- | ---: | ---: | ---: | ---: |
| `objects_in_collections/map_int_object` (carga ~10) | 12,6 | 5,2 | 4,3 | 1,21 |
| `objects_in_collections/map_int_object` (carga ~25) | 20,0 | 7,9 | 7,2 | 1,10 |
| `objects_in_collections/map_str_object` | 3,4 | 3,4 | 3,7 | 0,92 |
| `collections/map` (`Map<int,int>`, 500 mil) | 57,7 | 48,2 | 44,7 | 1,08 |
| `async_await` (carga ~12) | 571,5 | 333,5 | 247,5 | 1,35 |
| `async_await` (carga ~25) | 620,5 | 392,0 | 258,5 | 1,52 |
| `json/*`, `json_encode/*` | — | ≈ antes | — | ruído (±10%) |

No `map_int_object` as rodadas sem GC empatam com o `dart2js`; a mediana
depende de quantas rodadas pegam uma coleta maior (as células são 200 mil
objetos vivos por rodada, nos dois).

Chrome headless, `-O4` (ms, relógio de parede; mediana de 3 a 5):

| kernel | antes | depois | `dart2js -O4` |
| --- | ---: | ---: | ---: |
| `objects_in_collections/map_int_object` | 10,6 | 7,5 | 2,7 |
| `objects_in_collections/map_str_object` | 2,8 | 2,8 | 3,3 |
| `collections/map` | 29,3 | 16,1 | 30,7 |
| `async_await` | 490,5 | 316,5 | 221,5 |
| `json/encode_large` / `decode_large` | 61,8 / 21,0 | 58,2 / 21,0 | 52,7 / 25,8 |

No Chrome o `map_int_object` tem rodadas de 2,7 ms nos dois arquivos e
rodadas de 8–11 ms (GC); com 5 rodadas, a mediana do nosso caiu nas lentas
e a do `dart2js` nas rápidas (`9,5 2,7 9,7 2,7 7,9` contra
`8,6 2,6 11,6 2,7 2,6`).

Node, nosso `-O2` contra o `dart2js` padrão (`-O1`) (ms; mediana de 5,
carga alta):

| kernel | antes | depois | `dart2js` (`-O1`) |
| --- | ---: | ---: | ---: |
| `objects_in_collections/map_int_object` | 40,4 | 19,4 | 19,8 |
| `collections/map` | 132,4 | 65,7 | 72,9 |
| `async_await` | 1508,5 | 1137,0 | 1341,0 |

### 10.4 Tamanho

Corpus `corpus/js`, como na §5 (`gzip -9`):

| nível | antes | depois | diferença | `dart2js` do nível | depois/`dart2js` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `-O2` | 10.341.152 (gz 3.519.114) | 10.424.048 (gz 3.549.897) | +82.896 (+0,80%; gz +0,87%) | 12.416.485 (gz 4.047.873) | 0,840× (gz 0,877×) |
| `-O4` | 10.224.278 (gz 3.485.084) | 10.306.823 (gz 3.515.294) | +82.545 (+0,81%; gz +0,87%) | 11.024.980 (gz 3.582.721) | 0,935× (gz 0,981×) |

Quase tudo é o `IdentityMap` (`-O4`: +65 KB, gz +26 KB; +700 a +980 bytes
em cada um dos 72 programas que usam mapa de chave primitiva): a classe
nova é maior que a que delegava ao `Map`. O restante (§10.2) soma +17 KB
(gz +4 KB): +60 a +100 bytes do `defineLazyField` em todo programa, e os
programas com `async` *encolhem* ~500 bytes (as máscaras do
`_FutureListener` dobradas). Tentativas de encolher o `IdentityMap`: os
iteradores próprios viraram o adaptador do `_JSMapIterable` (−16 KB).

Projetos (`-O2`): `limitless_ui` 3.349.301 → 3.349.816 (gz 944.878 →
945.125); `new_sali` 7.178.083 → 7.176.651 (gz 1.937.907 → 1.937.748).

### 10.5 Validação

A cada commit, numa exportação limpa (`git archive` do HEAD mais os
arquivos do commit, com `CARGO_TARGET_DIR` próprio e os arquivos tocados
para recompilar): *build*, `clippy -D warnings` (`emit_js`,
`emit_js_production`, `world`), testes de unidade, os ignorados
`optimization_levels`, `int_parity`, `printed_names`, `native_members`,
`main_arguments`, `async_state_machine`, `identity_maps` e
`runtime_paths`; `dartforge-differential --production` em `corpus/js`
274/274 em `-O1` e `-O2`, 258/258 em `-O3`, 254/254 em `-O4`
(`production_levels.tsv`), desenvolvimento 274/274, `corpus/modern` 26/26
em `-O2`; `limitless_ui` e2e 15/15 e as 48 rotas sem erro no Chrome;
`new_sali` carrega sem erro. O `crates/emit_js` mudou só em remendos do SDK
de produção e no dobramento de constantes do modo SDK
(`own_sdk::inline_constant`, só com `ctx.sdk`): o texto do desenvolvimento
é o mesmo.

### 10.6 O que continua

* **`async_await` (~1,4×).** O que sobra é o `_Future` do DDC, o mesmo
  código do `dart2js` sem a inferência dele: a criação do *completer* (duas
  avaliações de rti por chamada `async`), o `_thenAwait` (uma avaliação e um
  `bind` por `await`), o `Zone._current` de classe pelo *getter*
  preguiçoso. Próximos passos medidos como possíveis: o emissor passar a rti
  do *completer* pronta, e mover o `Zone._current` para uma variável de
  biblioteca.
* **`map_int_object`**: igual ao `dart2js` fora do GC; a variação é das
  coletas.
* **Tamanho**: a margem no gzip do `-O4` caiu de 0,973× para 0,981×.
* Os demais itens da §7 (`list_sort`, `collatz`, JSON, `closures`) não
  foram tocados.

## 11. Quarta rodada: constantes, `for`-in, testes de tipo e `sort`

Rodada de 2026-10-31, madrugada (macOS). Mesmo método da §1 (Node 24.21,
tempo de CPU da *thread* principal, mediana das rodadas sem a primeira,
mediana de 5 execuções alternadas), agora versionado:
`scripts/compare-js-production.py` (`compile`, `dart2js`, `run`, `size`;
a cópia de trabalho troca os inteiros de 64 bits do `collections.dart`).
Dois programas novos em `bench/comparison`: `utf8_convert.dart` (codificar
e decodificar ASCII, Latin-1, CJK e fora do BMP, curto e longo,
`allowMalformed` e o decodificador em pedaços) e `collection_operations.dart`
(`Set<int>`, `Map<String, int>`, `entries`/`forEach`/`values`, métodos de
`List`, `remove` de mapa e mapa com chave de objeto). A máquina estava
carregada (carga 15–45) e os tempos são **bimodais**: o mesmo arquivo roda
ora a ~0,8 ms, ora a ~1,3 ms no `utf8_convert/decode_latin1` (núcleos de
eficiência e de desempenho do M4), em todas as variantes, inclusive a de
antes; diferenças de até ~1,5× numa linha isolada são esse ruído.

### 11.1 Onde era mais lento

Perfis (`node --cpu-prof`, `--no-minify` e minificado) dos *kernels*
acima de 1,5× o `dart2js -O4`:

| *kernel* | antes/`dart2js` | causa |
| --- | ---: | --- |
| `utf8_convert/short_round_trip` | 2,4× | 32% do tempo em `dart.const`: `utf8.encode` lê `const Utf8Encoder()`, e o contrato do DDC canoniza a constante **a cada avaliação** (`getOwnNamesAndSymbols` e um `Map` por propriedade); o mesmo em `jsonEncode`/`jsonDecode` e em todo `const` dentro de função |
| `collection_operations/map_iterate` | 2,2× | `for (e in m.entries)` era `for…of`, que passa pelo `JsIterator` do runtime (um `{value, done}` por passo); o `current` dos iteradores do SDK (`_current as E`, de `E?`) avaliava a rti do ambiente a cada passo |
| `collection_operations/list_methods` | 2,2× | as mesmas duas causas (`where`/`map`/`toList`, `addAll`) |
| `collections/list_sort` | 1,9× | `Sort.sort` em Dart com `Comparable.compare(a as Comparable, b as Comparable)` por comparação; o `dart2js` usa `Array.prototype.sort` |
| `collection_operations/map_object_key` | 1,5× | `other is Key` no `operator ==` avaliava a rti (`t$R("…")[_is]`), o `dart2js` escreve `instanceof` |
| `numeric/collatz` | 1,5× | §7 (análise de faixa), não tocado |

### 11.2 O que mudou

Todas as formas valem só na produção, nos quatro níveis; cada uma tem a
sua chave (`=0` desliga). Programa de teste:
`emit_js/tests/programs/production_forms.dart`, contra a VM em `-O1` a
`-O4`, com as chaves ligadas e desligadas
(`emit_js_production/tests/production_forms.rs`).

| mudança | onde | chave |
| --- | --- | --- |
| uma constante (`dart.const`, `constList`, `constMap`, `constSet`, símbolo, registro constante) cujo texto é fechado — só nomes de biblioteca, *aliases* do prelúdio e outras constantes — vira `(K ??= <constante>)`, com `K` uma variável do prelúdio do módulo: a primeira avaliação é a do contrato (o mesmo objeto canônico) e as outras devolvem esse objeto. Uma constante dentro de outra perde o próprio `K` (é avaliada uma vez, com a de fora), e o inicializador de um estático preguiçoso, fora das suas *closures*, não ganha nenhum (roda uma vez) | `emit_js/src/const_slots.rs` | `DARTFORGE_JSPROD_CONST_SLOTS` |
| `for (x in it)` com `it` que não é *array* provado → `for (t = it[$iterator]; t.moveNext();) { x = t.current; … }`, o protocolo do Dart e o que o `dart2js` escreve. Uma `List` que pode não ser *array* pergunta antes se é um (§16.32). Só as bibliotecas privadas do runtime (`dart:_…`), que rodam enquanto o runtime carrega, ficam com o `for…of` | `emit_js/src/body.rs` (`open_array_walk`) | — |
| `v as T` com `v: S?` e `S <: T` (o `_current as E` dos iteradores) → `(t = v) != null ? t : T._as(t)`: um valor não nulo já tem o tipo; `null` continua checado | `emit_js/src/expr.rs` | `DARTFORGE_JSPROD_NON_NULL_CASTS` |
| `x is C`, `C` classe do programa sem parâmetros de tipo cujos subtipos são todos subclasses por `extends` (ninguém a implementa, mistura ou usa em `on`) → `x instanceof C` | `emit_js/src/ctx.rs` (`nominal_class`), `body.rs` | `DARTFORGE_JSPROD_INSTANCEOF` |
| `is num`/`is double` → `typeof x == "number"`; `is int` (de um nome) → `typeof x == "number" && Math.floor(x) === x`, os testes do próprio rti | `emit_js/src/body.rs` | `DARTFORGE_JSPROD_NUMBER_TESTS` |
| `identical(x, literal)` (`bool`, número, *string* simples, `null`) → `x === literal` (`x == null`), o que o `identical` do runtime calcula | `emit_js/src/call.rs` | `DARTFORGE_JSPROD_IDENTICAL_LITERALS` |
| `List.sort()` sem comparador com todos os elementos números (ou todos *strings*) → `Array.prototype.sort` com o comparador de `num.compareTo` (`-0.0` antes de `0.0`, `NaN` por último) ou de `String.compareTo`. Dois elementos só comparam 0 quando são o mesmo valor: a lista ordenada é uma só, estável ou não. O resto (`null`, `bool`, objetos) vai ao `Sort.sort` como antes | remendo de `js_array.dart` (`emit_js/src/sdk_patches.rs`) | `DARTFORGE_JSPROD_PRIMITIVE_SORT` |

Defeito encontrado e **não** corrigido (anotado no programa de teste):
`num.compareTo` de uma `String` não lança no JS do DartForge
(`[1, 'a'].sort()` ordena; a VM lança `TypeError`), com ou sem o `sort`
nativo.

### 11.3 Resultado

Node, `-O4` (ms; tempo de CPU da *thread*; mediana de 5 execuções
alternadas; “antes” é o `e510672a`):

| *kernel* | antes | depois | `dart2js -O4` | depois/`dart2js` |
| --- | ---: | ---: | ---: | ---: |
| `collections/list_sort` | 393,0 | 176,4 | 208,9 | 0,84 |
| `collections/map` | 46,9 | 36,1 | 45,9 | 0,79 |
| `collection_operations/map_iterate` | 61,4 | 28,2 | 27,5 | 1,03 |
| `collection_operations/list_methods` | 83,5 | 47,6 | 38,5 | 1,24 |
| `collection_operations/map_object_key` | 68,3 | 45,7 | 44,2 | 1,03 |
| `collection_operations/set_int` | 21,2 | 18,9 | 14,0 | 1,35 |
| `collection_operations/map_str_int` | 15,6 | 14,3 | 11,9 | 1,20 |
| `utf8_convert/short_round_trip` | 29,0 | 12,5 | 12,0 | 1,04 |
| `utf8_convert/encode_*`, `decode_*` (longos) | ≈ | ≈ | ≈ | 0,7–1,1 (ruído bimodal) |
| `json/encode_small` | 26,9 | 25,0 | 20,3 | 1,23 |
| `json/encode_medium` | 45,5 | 39,9 | 33,3 | 1,20 |
| `json/decode_*` | ≈ | ≈ | ≈ | 0,92–1,11 |
| `json_encode/*_json` (µs/op) | 32,5–58,6 | 32,8–61,2 | 23,2–45,1 | 1,36–1,41 |
| `temporary_objects/points` | 16,1 | 11,6 | 10,0 | 1,16 |
| `escaping_objects/linked_list` | 12,4 | 9,3 | 8,5 | 1,09 |
| `calls/closures` | 7,6 | 6,1 | 6,3 | 0,98 |
| `numeric/collatz` | 215,4 | 217,0 | 144,0 | 1,51 |

Os demais ficaram no ruído. O `async_await` não entrou: o arquivo do
`dart2js` não imprime nada com o `window` do prelúdio (o agendador dele
procura o DOM); o nosso foi de 604 para 596 ms.

Tamanho, `-O4` (`gzip -9`):

| alvo | antes | depois | diferença | `dart2js -O4` | depois/`dart2js` |
| --- | ---: | ---: | ---: | ---: | ---: |
| 15 programas de `bench/` | 650.829 (gz 223.332) | 653.643 (gz 224.000) | +0,43% (gz +0,30%) | 679.062 (gz 222.025) | 0,963× (gz 1,009×) |
| `corpus/js`, 235 programas de arquivo único | 9.121.653 (gz 3.103.095) | 9.163.103 (gz 3.112.968) | +0,45% (gz +0,32%) | | |
| `limitless_ui/example` | 3.331.196 (gz 941.770) | 3.343.296 (gz 945.971) | +0,36% (gz +0,45%) | 3.704.125 (gz 982.814) | 0,903× (gz 0,963×) |
| `new_sali/frontend` | 7.086.879 (gz 1.923.743) | 7.131.099 (gz 1.935.525) | +0,62% (gz +0,61%) | 7.614.136 (gz 2.018.523) | 0,937× (gz 0,959×) |

(`dart2js -O4` dos projetos: os números da §21.7 da especificação de
tamanho, mesmo SDK.) Em `-O2`: `limitless_ui` 3.349.816 → 3.361.913 (gz
945.133 → 949.711), `new_sali` 7.176.651 → 7.221.234 (gz 1.937.756 →
1.950.328). Quase todo o aumento é das variáveis das constantes e dos
laços pelo iterador. A primeira versão, que cacheava toda constante e
todo `for`-in, punha 20.217 variáveis no `new_sali` (+2,5%): as tabelas
de *locale* do `intl` e os mapas aninhados das *views* do ngdart; as três
regras da §11.2 (aninhadas, estáticos preguiçosos, `List`) baixaram para
4.486.

### 11.4 Validação

`dartforge-differential --corpus corpus/js --production`: desenvolvimento
275/275, `-O2` 275/275 e `-O4` 255/255 (os 20 de `production_levels.tsv`)
em cada commit; testes de `emit_js` e `emit_js_production` com os ignorados
(Node, Dart 3.6.2), `clippy -D warnings`, `rustfmt`; suíte `tests/language`
(`scripts/run-language-suite.py forge`, no estado do `e99e4dd1`) 2756/2863,
sem regressões contra a rodada anterior. O texto do desenvolvimento não
muda: toda forma nova está atrás de `ctx.production()` (o `6fb7115d` também
só mexe em caminhos da produção). Commits: `506398e7` (constantes, laços,
*casts* e testes de tipo), `e99e4dd1` (`sort`), `6fb7115d` (as regras de
tamanho da §11.3).

### 11.5 O que continua

* **JSON a codificar (1,2–1,4×)**: o `_JsonStringifier` gasta o tempo em
  `writeStringContent` (as duas implementações) e no `List.filled` de cada
  mapa, que avalia `JSArray<E>` do ambiente por chamada.
* **`Set<int>` (1,35×) e `Map<String, int>` (1,2×)**: o `IdentitySet`
  guarda num `Set` do JavaScript; o `dart2js` usa células e um objeto por
  tipo de chave, como o nosso `IdentityMap` desde a §10.1.
* **`collatz` (1,5×)**: a análise de faixa da §7.
* **Tamanho**: o gzip dos programas pequenos de `bench/` passou do
  `dart2js` (1,009×): o piso do runtime e o `convert` (o `json` sozinho é
  1,12×); os projetos e o corpus continuam abaixo.

## 12. Quinta rodada: `Set<int>` em células, faixa local, `==` de primitivo e o `async_await`

Rodada de 2026-10-31, tarde (macOS, Node 24.21). Mesmo método da §11
(`scripts/compare-js-production.py`: tempo de CPU da *thread* principal,
mediana das rodadas sem a primeira, mediana das execuções alternadas). A
máquina continuou compartilhada e os tempos bimodais (núcleos de eficiência
e de desempenho do M4): uma linha isolada varia até ~1,5×; as conclusões
abaixo vêm de execuções repetidas e alternadas.

### 12.1 O `async_await` entra na comparação

O `dart2js` agenda as microtarefas por `self` (`self.scheduleImmediate`,
depois o `MutationObserver` do DOM, depois `self.setImmediate`, depois um
*timer*). O Node não tem `self`: o primeiro `await` lança dentro do
agendador (um `ReferenceError` que some no `Future` do `main`) e o programa
não imprime nada — por isso a §11 o deixou de fora. O prelúdio do script
agora define `self` como um objeto sobre o global, com `scheduleImmediate`
igual a uma reação de *promise* — a mesma microtarefa que o runtime do DDC
usa (`_scheduleImmediateWithPromise`) —, e `async_await` entrou na lista
de programas. O nosso lê o objeto global (`window`), que não tem
`scheduleImmediate`, e segue pelo próprio caminho: os dois esperam pelo
mesmo primitivo. Os outros programas não usam `self`: a saída deles não
muda (a do `fresh_list_append` já diferia do `dart2js` antes, como na
§11).

### 12.2 O que mudou

Todas as formas valem só na produção, nos quatro níveis; cada uma tem a
sua chave (`=0` desliga). Programa de teste:
`emit_js/tests/programs/production_forms.dart` (seções novas
`identitySets`, `untypedEquality`, `shifts` e `asyncs`), contra a VM em
`-O1` a `-O4`, com as chaves ligadas e desligadas
(`emit_js_production/tests/production_forms.rs`).

| mudança | onde | chave |
| --- | --- | --- |
| o `IdentitySet` (todo `Set<int>`/`Set<String>` e os conjuntos `identity`) guarda os elementos em células `{k, n, p}` encadeadas na ordem de inserção; um inteiro `k` com `(k & 0x3fffffff) === k` é achado num objeto sem protótipo (leitura de elemento, como o `LinkedHashSet` do `dart2js`), o resto num `Map`; iterador próprio sobre as células, com a checagem de modificação antes de cada passo. A igualdade continua a do `Set` do JavaScript (`NaN` achado de novo, `-0` guardado como `0`) | remendo de `identity_hash_set.dart` (`emit_js/src/sdk_patches.rs`) | `DARTFORGE_JSPROD_IDENTITY_SET_CELLS` |
| locais nunca negativos (`emit_js/src/nonnegative.rs`): num corpo de função sem *closures*, padrões, `switch` nem `try`, um local declarado uma vez cujas atribuições são todas literais não negativos, outros desses locais, `+`, `*`, `~/`, e, com dividendo assim, `%`, deslocamento por literal e `& k`. Para eles `x >> k` vira `x >>> k` (os dois ramos de `JSNumber.>>`) e `x % k` vira o resto do JavaScript, sem `(x % k + k) % k` | `emit_js/src/nonnegative.rs`, `expr.rs` | `DARTFORGE_JSPROD_NONNEGATIVE_SHIFTS` |
| `dart.equals(x, y)` (o `==` de um receptor de tipo estático sem informação: `E` em `List.contains`/`indexOf`, `Map.containsValue`, `dynamic`) com `x` número, *string* ou `bool` responde `x === y` — o `==` de `Object` que `JSNumber`, `JSString` e `JSBool` mantêm — sem ler `_equals` no protótipo e chamá-lo | remendo de `operations.dart` | `DARTFORGE_JSPROD_EQUALS_PRIMITIVES` |
| as duas *closures* de um `await` (`_awaitOnObject`) dependem só do corpo da invocação `async`: nascem no primeiro `await` e ficam no próprio corpo, em vez de duas *closures* (com rti) por `await` | remendo de `async_patch.dart` | `DARTFORGE_JSPROD_AWAIT_CALLBACKS` |

Medidos e descartados:

* `String` no objeto sem protótipo do `IdentitySet` (como o `IdentityMap`
  faz): `collections/set_str` ficou 1,7× mais lento (22,9 contra 13,7 ms;
  uma *string* montada em tempo de execução precisa ser internalizada para
  virar chave de propriedade, e o `Map` só a resume uma vez). As *strings*
  ficam no `Map`.
* Forçar o achatamento da *string* do `StringBuffer` (`%FlattenString`) no
  `jsonEncode`: nenhuma diferença.
* Variáveis por receita (`(t$k ??= t$R("…"))`): o arquivo sem minificar
  ganha 35% no `async_await`, mas a partir do `-O2` as receitas fechadas já
  são avaliadas uma vez no prelúdio (`v(\`|n\`)`): nada a ganhar no que se
  mede.
* Tirar a checagem `immutable$list` das escritas do `List.filled` do
  `writeMap`: nenhuma diferença medida.

Duas formas a mais, sem medição completa nesta rodada (o trabalho de
produção passou a outro agente no meio dela; ver §12.4):

| mudança | onde | chave |
| --- | --- | --- |
| `List.filled` de até 63 elementos preenche por laço JavaScript em vez do `fill` (o `writeMap` de todo objeto JSON aloca um): à mão no arquivo `-O4`, `json_encode/ascii_json` 35,8 → 29,8 µs/op (`dart2js` 27,5) | remendo de `core_patch.dart` | `DARTFORGE_JSPROD_SHORT_FILL` |
| toda receita fechada de dentro de função vira variável do prelúdio, não só as repetidas (o `is Map` do `writeJsonValue` fazia uma busca no `Map` de receitas por valor): à mão, `json_encode` −4 a −6% | `emit_js_production/src/shapes.rs` | `DARTFORGE_JSPROD_SINGLE_RECIPES` |

### 12.3 Resultado (parcial)

Node, `-O4`, ms, mediana de 3 execuções alternadas, com o `IdentitySet`
em células, o `==` de primitivo e o deslocamento de local nunca negativo
(ainda sem o resto, sem as *closures* do `await`, sem o `List.filled`
curto e sem as receitas únicas); “antes” é o primeiro binário da rodada,
só com o `IdentitySet` em células, desligado (o texto do `91aa751d`):

| *kernel* | antes | depois | `dart2js -O4` | depois/`dart2js` |
| --- | ---: | ---: | ---: | ---: |
| `collection_operations/set_int` | 23,40 | **9,71** | 15,33 | 0,63 |
| `numeric/collatz` | 208,00 | **139,23** | 136,45 | 1,02 |
| `collection_operations/list_methods` | 46,98 | **37,09** | 38,41 | 0,97 |
| `collection_operations/map_iterate` | 28,88 | 23,16 | 24,48 | 0,95 |
| `collection_operations/map_object_key` | 43,44 | 36,35 | 41,38 | 0,88 |
| `collections/set_str` | 8,94 | 10,24 | 19,44 | 0,53 |
| `json/encode_medium` | 35,00 | 30,06 | 27,22 | 1,10 |
| `json_encode/ascii_json` (µs/op) | 30,86 | 33,22 | 22,76 | 1,46 |
| `async_await/async` | 392 | 389 | 259 | 1,50 |

(A máquina estava menos carregada que na §11: os absolutos caíram em
todas as colunas; só as razões contam.) Medidos em separado, no programa
de um *kernel* só e 5 execuções alternadas: `collatz` 150,1 × 148,1 ms
(1,01×); `bench/numeric` (`(s + i * i) % 1000003`) depende da forma do
resto, feita depois desta tabela.

### 12.4 Validação e o que continua

`production_forms.dart` contra a VM em `-O1` a `-O4`, com as chaves
ligadas e desligadas; `positive_counter_modulo.rs` passou a aceitar o
resto cru onde o passe dos locais nunca negativos o prova (`mutated`,
`nested`, `nonunit`, `conditionWrite`, `oversizedDivisor`) e continua
exigindo a forma checada nos outros; o *intrinsic* estrangeiro que escreve
o contador (`positive_counter_modulo_foreign.dart`) desliga o passe.
Corpus JS 277/277 em desenvolvimento e `-O2`, 260/260 em `-O3`, 256/256 em
`-O4`.

Continua (com o agente de produção): `async_await` 1,5× (as *closures* e
a rti por chamada `async`; a §12.2 tira as do `await`), o `_JsonStringifier`
(o `dart2js` desvirtualiza `writeString` para `t1._contents += s`), e o
gzip dos programas pequenos: o `IdentitySet` em células acrescenta ~1 KB
bruto (~0,2 KB gzip) a `collections` e `collection_operations`; os 16
programas (com o `async_await`) ficam em 0,956× bruto e 1,003× gzip do
`dart2js -O4`, os 15 de antes em 1,011× gzip.

## 13. Sexta rodada: o `List.filled` do JSON, o `join`, o resto por divisor não literal e o `[]=` dos tipos de extensão

Rodada de 2026-10-31, noite (macOS, Node 24.21), sobre o `ecbaceb7` (§12).
Mesmo método (`scripts/compare-js-production.py`). A máquina esteve
**muito** carregada (carga 70–236, outros agentes compilando): os absolutos
saem inflados e uma linha isolada varia até ~1,5×; só as razões das mesmas
execuções alternadas contam.

### 13.1 Onde era mais lento

Perfis (`node --cpu-prof` no arquivo `-O4` minificado; a posição dá o
trecho) e edições à mão no arquivo gerado, uma causa por vez:

| *kernel* | causa | prova |
| --- | --- | --- |
| `json_encode/*_json` | o `List.filled` do `writeMap` (um por objeto JSON) era 12,5% do tempo. Não é a avaliação da rti nem o laço: é a **ordem**. O `JSArray.of` grava a rti (uma propriedade de símbolo) no *array* novo e só depois vem o `Array.prototype.fill`; com o mapa do *array* já trocado, o `fill` do V8 sai do caminho rápido | à mão: sem gravar a rti, 40,9 → 31,3 µs/op; gravando-a **depois** do `fill`, 32,4; trocando o `fill` por laço (o que a §12 fez para `length < 64`), 33,7; sem avaliar a rti mas gravando-a antes, 38,3 (nada) |
| `collection_operations/list_methods` | 53% em `JSArray.join` (um `List<String>.filled` com a checagem de imutabilidade em cada escrita, e o `dart.str` de cada número) e 25% em `JSArray.addAll` (`for…of` pelo iterador do *array*), no binário anterior ao `==` de primitivo da §12 | perfil |
| `collection_operations/map_str_int` | `keys[(i * 7) % keys.length]`: o divisor não é literal, e o `%` ia pelo símbolo do `JSNumber` (`e[re](…)`) | perfil |
| tamanho dos programas com `Set<int>` | o `IdentitySet` em células tem tabelas, células e iterador próprios: +0,75–1,0 KB em cada programa que usa `Set<int>`/`Set<String>` (`limitless_ui` +957 bytes) | build com e sem a chave |

### 13.2 O que mudou

Todas as formas valem só na produção, nos quatro níveis; cada uma tem a
sua chave (`=0` desliga). Programa de teste: `production_forms.dart`
(seções novas `nonnegativeMore`, `identitySetsMore`, `stringsAndLists`; esta também confere `join`, `addAll` e `dart.str` de números),
contra a VM em `-O1` a `-O4`, com as chaves ligadas e desligadas.

| mudança | onde | chave |
| --- | --- | --- |
| `List.filled` longo (64 elementos ou mais) preenche com `fill` **antes** de gravar a rti; o curto continua no laço da §12. A chave é a mesma da §12 | remendo de `core_patch.dart` | `DARTFORGE_JSPROD_SHORT_FILL` |
| `JSArray.join` converte para um *array* JavaScript próprio, que não escapa, em vez de um `List<String>.filled` com checagem de imutabilidade por escrita | remendo de `js_array.dart` | `DARTFORGE_JSPROD_ARRAY_JOIN` |
| `x % y` com `x` nunca negativo (o passe da §12) e `y` um `int` que não é literal é o `%` do JavaScript: o resultado tem o sinal de `x`, as correções do `JSNumber.%` nunca valem (`y == 0` e os infinitos dão o mesmo `NaN` ou `x`). Um divisor literal mantém as formas que já tinha (o `%` do SDK para `0` e os negativos, que `positive_counter_modulo` exige; a §12 para os positivos) | `emit_js/src/expr.rs` | `DARTFORGE_JSPROD_NONNEGATIVE_REMAINDER` |

Defeito achado e corrigido no caminho (sem chave: é correção do mundo): o mundo fechado não mantinha o
`operator []=` de um **tipo de extensão** usado só por escrita composta
(`k[2] += 10`): o nó resolve para a leitura (`[]`), e a escrita vivia só se
algum outro `[]=` do programa mantivesse o seletor. O `ARRAY_JOIN` tirou o
último `[]=` do SDK no `231_tipos_de_extensao_escrita_composta` e o
programa quebrou (`Contador.#[]= is not a function`). Agora
`write_to_target` (`world/src/impact.rs`) usa o `[]=` do tipo de extensão
(ou de um tipo de extensão que ele implementa; o de uma classe
implementada continua pelo seletor).

Medidos e descartados:

* `Array.isArray` antes do teste `is List` e a receita do `is Map` como
  variável no `writeJsonValue` (à mão): dentro do ruído.
* `List.of` (o `toList` do `where`/`map`) gravando a rti depois dos `push`:
  nada (o `push` não sofre como o `fill`).
* O `IdentitySet` sobre um `IdentityMap` (as chaves do mapa em células, que
  quase todo programa já tem; `add`/`remove` comparam o `_length` do mapa
  antes e depois): o conjunto custa ~120 bytes acima do `Set` do
  JavaScript, contra ~750 das células próprias da §12 (`limitless_ui`
  −1.084 bytes, gz −327, contra o `main`), mas `set_int` ficou 1,2× **mais
  lento** que as células (17,8 contra 15,3 ms; `dart2js` 14,5) e `set_str`
  2,3× (29,6 contra 12,9: as *strings* montadas em tempo de execução vão
  para o objeto sem protótipo do mapa, a mesma causa da §12.2). Ficaram as
  células. Também as células compactas (uma tabela por elemento,
  `instanceof Map` em cada acesso): +587 bytes, ainda grande.
* `dart.str` de um número pelo corpo do `JSNumber.toString` (sem ler o
  `toString` de extensão) e `JSArray.addAll` de outro *array* por índice
  (como o `_addAllFromArray` do `dart2js`, com `l.addAll(l)` lançando
  `ConcurrentModificationError`): no `list_methods` de um *kernel* só, 5
  execuções alternadas, 39,0 (as duas) × 37,0 (sem o `str`) × 36,7 (sem o
  `addAll`) ms — ruído —, e juntas custavam +149 bytes no `limitless_ui`.
  Fora.
* Gravar a rti depois do `fill` em todo tamanho, no lugar do laço curto da
  §12: dentro do ruído contra o laço no `json_encode` (33,1 contra 31,2
  µs/op na mesma sessão carregada); ficou o laço para os curtos e a ordem
  nova para os longos.
* A análise de locais nunca negativos mais geral (resolução conferida contra
  a `Resolved::Local`, *closures*, `switch` de constantes e `try`) chegou a
  ser escrita nesta rodada, em paralelo à da §12; ficou a da §12, mais o
  consumidor de `%` acima.

### 13.3 Resultado

Node, `-O4`, ms (µs/op no `json_encode`), mediana de 5 execuções
alternadas `main` × nosso × `dart2js -O4`, numa sessão só (`uptime`: carga
37,6 no início e 69,6 no fim). `main` é o `3a00b3fa` (o `ecbaceb7` da §12
mais commits de documentação e do desenvolvimento), compilado à parte;
“nosso” é esta rodada, ainda com o `dart.str` e o `addAll` que saíram
depois (no `list_methods` de um *kernel* só eles ficaram no ruído):

| *kernel* | `main` | nosso | `dart2js -O4` | nosso/`dart2js` |
| --- | ---: | ---: | ---: | ---: |
| `collection_operations/map_str_int` | 15,44 | **13,36** | 15,62 | 0,86 |
| `collection_operations/list_methods` | 47,36 | **37,58** | 47,31 | 0,79 |
| `numeric/collatz` | 148,84 | 149,88 | 149,87 | 1,00 |
| `collection_operations/set_int` | 14,95 | 16,22 | 15,43 | 1,05 |
| `collections/set_str` | 15,10 | 15,00 | 27,55 | 0,54 |
| `collections/map` | 41,86 | 38,07 | 47,99 | 0,79 |
| `collections/list_sort` | 198,0 | 199,0 | 233,7 | 0,85 |
| `json_encode/ascii_json` | 31,91 | 33,28 | 29,08 | 1,14 |
| `json_encode/latin1_json` | 32,49 | 30,35 | 28,86 | 1,05 |
| `json_encode/mixed_utf16_json` | 57,26 | 56,72 | 54,94 | 1,03 |
| `json/encode_small` | 29,85 | 26,98 | 24,59 | 1,10 |
| `json/encode_medium` | 43,70 | 47,87 | 38,90 | 1,23 |
| `json/encode_large` | 113,8 | 109,0 | 121,9 | 0,89 |

O `list_methods` do `dart2js` desta sessão (47,3) saiu alto; no programa
de um *kernel* só (`lm.dart`, 5 execuções alternadas, carga 58–70): nosso
36,7–39,0 contra 36,2 do `dart2js` (1,01–1,08×). As demais linhas do
`main` e do nosso diferem dentro do ruído (o `set_int` com as mesmas
células nos dois). O `map_str_int` é o resto por `keys.length`.

### 13.4 Tamanho

`-O4`, `gzip -9`:

| alvo | `main` | nosso | `dart2js -O4` | nosso/`dart2js` |
| --- | ---: | ---: | ---: | ---: |
| 16 programas de `bench/` (com o `async_await`) | 701.603 (gz 240.699) | **697.384 (gz 239.191)** | 730.866 (gz 238.979) | 0,954× (gz **1,0009×**) |
| os 15 de antes | 658.534 (gz 225.452) | 654.804 (gz 224.129) | 679.062 (gz 222.025) | 0,964× (gz 1,0095×) |
| `limitless_ui/example` | 3.350.093 (gz 947.503) | **3.350.051 (gz 947.491)** | 3.704.125 (gz 982.814) | 0,904× (gz 0,964×) |
| `new_sali/frontend` | 7.147.071 (gz 1.939.642) | **7.147.069 (gz 1.939.532)** | 7.614.136 (gz 2.018.523) | 0,939× (gz 0,961×) |

(`dart2js -O4` dos projetos: os números da §21.7 da especificação de
tamanho.) Nos programas pequenos a rodada tira 0,6% do bruto e do gzip
(o `join` sem `List<String>.filled` e os `>>>`/`%` mais curtos), mas o
gzip dos 16 continua 0,09% acima do `dart2js` (212 bytes) e o dos 15, 1%.
Nos projetos a rodada fica neutra: −42 e −2 bytes (gz −12 e −110); em
`-O2`, `limitless_ui` 3.369.413 → 3.369.371 (gz 951.082 → 951.071). O
crescimento dos projetos desde a §11 (`limitless_ui` 3.343.296 →
3.350.093) é da §12 (as células do `IdentitySet`, as receitas únicas no
prelúdio).

### 13.5 Validação e o que continua

Corpus JS (`dartforge-differential --production`, `--jobs 2`): 277/277 em
desenvolvimento e em `-O2`, 260/260 em `-O3` (no binário de antes de o
resto deixar os divisores literais de fora, o que só restringe a forma),
256/256 em `-O4`; `production_forms` contra a VM em `-O1` a `-O4` com as
chaves ligadas e desligadas; testes de `emit_js`, `emit_js_production` e
`world` com os ignorados (190, 0 falhas; o `positive_counter_modulo` pegou
a primeira versão do resto, que valia também para os divisores literais
`0` e negativos, onde ele exige o `%` do SDK); `clippy -D warnings`; `rustfmt`. O texto do desenvolvimento não
muda (as formas estão atrás de `ctx.production()` ou nos remendos do SDK de
produção; a correção do mundo vale só para a produção, que é quem poda).

Continua:

* **`async_await` (1,2–1,4×)**: a rti do *completer* e do `_Future` por
  chamada `async` (o perfil tem ~18% em buscas de `_eval`).
* **JSON a codificar (1,03–1,2×)**: o `writeString` pelo `StringSink`
  (o `dart2js` escreve `t1._contents += s`) e a *closure* do `forEach` de
  cada `writeMap`.
* **gzip dos programas pequenos (1,0009×)**: dois cortes de mundo, nenhum
  feito: o `toJson` dinâmico do `_defaultToEncodable` mantém o caminho do
  `noSuchMethod` (`InvocationImpl`, `NoSuchMethodError`, `_checkAndCall`,
  `callMethod`, os símbolos; ~10 KB sem minificar) em todo programa com
  `jsonEncode`, e o `_JsonPrettyPrintMixin`/`_JsonStringStringifierPretty`
  ficam vivos sem nenhum `JsonEncoder.withIndent` (o campo `indent` é
  sempre `null`, mas o mundo só prova parâmetros nulos fora do SDK).

## 14. Sétima rodada: o `await` sem rti, o corpo `async` na zona raiz e o `toJson` sem `noSuchMethod`

Rodada de 2026-10-31, noite (macOS, Node 24.21), sobre o `31f63ea8`
(§13). Mesmo método; a máquina continuou carregada (carga 47–170), os
números são medianas de 5 execuções alternadas na mesma sessão, com o
`uptime` de cada uma.

### 14.1 `async_await`: de 1,25–1,31× para 0,99–1,00×

Perfil do `-O4` (`node --cpu-prof`, as posições do minificado mapeadas
para o trecho, e os chamadores do `Map.get` das caches de rti):

* ~11% em avaliações de rti dentro do `_thenAwait<dynamic>` de cada
  `await`: `_Future<E>` avaliado de `E` e `_FutureListener<T, E>` de
  `instanceType(this).bind(E)` — um `bind` e dois `_eval`, uma busca em
  `Map` cada;
* o corpo de cada invocação `async` era um `dart.fn` (com rti) em volta do
  passo protegido, feito por `Zone.current.registerBinaryCallback`, que na
  zona raiz devolve o próprio *callback*;
* o *completer* (`_AsyncAwaitCompleter<T>` e `_Future<T>` avaliados do `T`
  por chamada, ~5%) ficou como está: o `dart2js` faz as mesmas duas
  avaliações, e tirá-las pede uma chamada maior em cada função `async` (o
  `new_sali` tem centenas).

| mudança | onde | chave |
| --- | --- | --- |
| o `await` sobre um `_Future` chama `_thenAwaitDynamic`: na zona raiz o resultado é um `_Future<dynamic>` e o ouvinte um `_FutureListener<dynamic, dynamic>`, tipos fechados (avaliados uma vez, no prelúdio). Lá os tipos do ouvinte não são observados: o *callback* é um `Function`, o `S` só tipa o valor que o `T` do futuro já garante, e só o `runUnary` de outra zona (que recebe os tipos) os veria — fora da raiz fica o `_thenAwait` | remendos de `future_impl.dart` e `async_patch.dart` | `DARTFORGE_JSPROD_AWAIT_LISTENERS` |
| na zona raiz, `_wrapJsFunctionForAsync` devolve o próprio passo protegido (o que `registerBinaryCallback` da raiz faria com o *wrapper*); outra zona continua registrando | remendo de `async_patch.dart` | `DARTFORGE_JSPROD_ROOT_ZONE_BODIES` |

Node, `-O4`, ms, 5 execuções alternadas. Primeira sessão (carga 99–117),
uma chave por vez, com a primeira versão do ouvinte (sem a guarda da zona):

| *kernel* | antes (`31f63ea8`) | `AWAIT_LISTENERS` | as duas | `dart2js -O4` |
| --- | ---: | ---: | ---: | ---: |
| `async_await/async` | 571,0 | 475,5 | 438,0 | 436,5 |

Com a versão final (o ouvinte de tipos fechados só na zona raiz), sessão de
00:13 (carga 35–55):

| *kernel* | antes (`31f63ea8`) | agora | `dart2js -O4` | agora/`dart2js` |
| --- | ---: | ---: | ---: | ---: |
| `async_await/async` | 580,5 | **463,5** | 466,0 | **0,99** |

Teste: `production_forms.dart` ganhou `zonedAsyncs` (`await` de
`Future<int>`, de valor, de uma conclusão posterior e de `Future<List>`,
numa zona com `zoneValues` e na raiz, e um erro lançado dentro da zona).

### 14.2 O `toJson` dinâmico fora do caminho do `noSuchMethod`

O gzip dos programas pequenos perdia no JSON (§13.4). Dois pedaços que o
`dart2js` não tem estavam vivos em todo programa com `jsonEncode`:

* o `toEncodable` padrão, `_defaultToEncodable(o) => o.toJson()`, é uma
  chamada dinâmica: `dart.dsend` e com ele o caminho inteiro do
  `noSuchMethod` (`callMethod`, `_checkAndCall`, `InvocationImpl`,
  `NoSuchMethodError`, os símbolos, `_argumentErrors`). O `dart2js` escreve
  `object.toJson$0()` e deixa o `TypeError` do JavaScript virar o erro;
* o `_JsonStringStringifierPretty` com o `_JsonPrettyPrintMixin`:
  `printOn` o cria quando `indent` não é `null`, e nada prova o campo
  sempre `null`.

| mudança | onde | chave |
| --- | --- | --- |
| `object.toJson()` dinâmico (sem argumentos) num programa em que **nenhuma** classe, SDK incluído, declara um membro de instância `toJson` e só `Object` (e o `JSNull` dos *tear-offs* de `null`, que lança igual) declara `noSuchMethod` é a chamada JavaScript `o.toJson()`: num objeto Dart o método falta e o `TypeError` é, para o código Dart, um `JSNoSuchMethodError` (um `NoSuchMethodError`); um objeto JavaScript com o método o executa, como o `dsend` faria. Só esse nome: a primeira versão valia para qualquer nome sem membro e o corpus pegou `f.call(3)` (91, `-O1`) — `call`, `push`, `toString`… existem nos protótipos do JavaScript e rodariam numa função, num *array* ou num nó do DOM, onde a chamada dinâmica do Dart falha; `toJson` não existe em nenhum (o protocolo é `toJSON`). O nome não é de membro Dart, então o renomeador de propriedades não o toca | `emit_js/src/call.rs` (`emit_dsend`), `ctx.rs` (`unanswered_selector`) | `DARTFORGE_JSPROD_UNANSWERED_CALLS` |

Medido e descartado: a fábrica do *stringifier* com recuo como *tear-off*
constante que só `JsonEncoder.withIndent` guardaria (num campo novo,
repassado ao *sink* em pedaços), para que um programa sem `withIndent` não
alcançasse a classe: −2.035 bytes (gz −464) no `json_encode`, mas +230 no
`limitless_ui`, que usa `withIndent` (`person_registration_page.dart`) e
pagaria o campo e os parâmetros a mais. Fora; voltaria com uma prova do
mundo de que o construtor não é alcançado.

Testes: `json_closed_world.dart` (programa sem `toJson`: `jsonEncode` de
valores, de objeto sem `toJson` — o erro, a causa `NoSuchMethodError` e o
resultado parcial —, `toEncodable` próprio, o `JsonEncoder` constante),
contra a VM em `-O1` a `-O4` com a chave ligada e desligada, conferindo no
`-O1` que `.toJson()` aparece e `InvocationImpl` some só com a chave
(`emit_js_production/tests/json_closed_world.rs`); `production_forms.dart`
ganhou `jsonForms` (classe com `toJson`, `withIndent` constante e não
constante, `startChunkedConversion`, `fuse(utf8.encoder)`).

Tamanho, `-O4`, `gzip -9`:

| alvo | antes (§13) | agora | `dart2js -O4` | agora/`dart2js` |
| --- | ---: | ---: | ---: | ---: |
| `json_encode` | 58.182 (gz 20.299) | 48.377 (gz 17.087) | 52.069 (gz 17.365) | 0,929× (gz 0,984×) |
| `bench` | 60.182 (gz 20.364) | 49.360 (gz 16.921) | 52.318 (gz 17.213) | 0,943× (gz 0,983×) |
| `json` | 91.763 (gz 30.109) | 83.780 (gz 27.664) | 83.398 (gz 26.761) | 1,005× (gz 1,034×) |
| 16 programas de `bench/` | 697.384 (gz 239.191) | **668.824 (gz 230.107)** | 730.866 (gz 238.979) | **0,915× (gz 0,963×)** |
| os 15 de antes | 654.804 (gz 224.129) | 626.194 (gz 215.029) | 679.062 (gz 222.025) | 0,922× (gz 0,968×) |

### 14.3 JSON a codificar: medido e descartado

O `writeString` do `_JsonStringStringifier` vai ao `StringBuffer` por
`StringSink.write` (chamada de interface, `dart.str` do argumento,
`_writeString`); sem *inlining* (`node --no-turbo-inlining`) isso é ~33%
do `json_encode`. A forma do `dart2js` (`t1._contents += s`) não é
alcançável do `dart:convert` (o campo é privado do `dart:core`); a
alternativa — o *stringifier* sem recuo acumular numa *string* própria
quando não há *sink* (`jsonEncode`) — ficou no ruído (`ascii_json` 30,5 ×
32,8 µs/op com e sem; `encode_large` 98,6 × 107,2 ms, `dart2js` 95,0) e
custava +245 bytes por programa com JSON. Fora. Com o V8 juntando as
chamadas, o que sobra do `jsonEncode` (1,0–1,2× do `dart2js`, mesma sessão)
não se concentra num ponto do perfil.

### 14.4 Projetos, validação e o que continua

Projetos, `-O4` (`gzip -9`): `limitless_ui` 3.350.051 → 3.350.108 (gz
947.491 → 947.526); `new_sali` 7.147.069 → 7.147.126 (gz 1.939.532 →
1.939.506). **+57 bytes em cada** (0,002%): o `_thenAwaitDynamic` (o
`_thenAwait` genérico continua vivo nos dois, pelo `async*`) e a guarda da
zona no `_wrapJsFunctionForAsync`. Sem a guarda da zona no ouvinte (tipos
fechados em qualquer zona) os projetos encolhiam, mas o `runUnary` de uma
zona própria passaria a ver `dynamic` no lugar do tipo do futuro; ficou a
guarda. O `toJson` não muda nada nos dois (ambos têm classes com
`toJson`).

Validação: corpus JS (`dartforge-differential --production --level N
--jobs 2`) 277/277 em desenvolvimento e em `-O1` e `-O2`, 260/260 em
`-O3`, 256/256 em `-O4`; `production_forms` e `json_closed_world` contra a
VM em `-O1` a `-O4`, com as chaves ligadas e desligadas; testes de
`emit_js`, `emit_js_production` e `world` com os ignorados (191, 0 falhas);
`clippy -D warnings`; `rustfmt`.

Continua:

* **JSON a codificar (1,0–1,2×)** — §14.3.
* **O `json` de `bench/performance` (gz 1,034×)**: usa `withIndent` e o
  `JsonUtf8Encoder`; o *pretty printer* só sai com uma prova do mundo de
  que `JsonEncoder.withIndent` não é alcançado (a fábrica da §14.2, medida,
  custava nos projetos que o usam).
* **O *completer* de cada `async`** (`_AsyncAwaitCompleter<T>` e
  `_Future<T>` avaliados do `T`, ~5%): o `dart2js` paga o mesmo.

## 15. Oitava rodada: o tempo e a memória da própria compilação

Até aqui este documento media o programa gerado. Esta rodada mede o
**compilador**: o `-O4` de um aplicativo ngx_next com 1.000 componentes
levava cerca de 115 s, contra 48 a 52 s do `dart2js`.

### 15.1 Método

* Três aplicativos ngx_next (`showcase`, e os sintéticos de 100 e de 1.000
  componentes), `-O4`, `-Dngx.prod=true`, máquina ociosa (Mac mini de 10
  núcleos e 16 GB), uma medida por vez sob a trava comum. As ferramentas
  oficiais são as do SDK 3.6.2. Três execuções por caso, intercaladas, depois de
  uma descartada: mediana (menor–maior).
* Tempo de parede e memória da **árvore de processos**, lida a cada 20 ms: o
  conjunto residente (*RSS*) e o *physical footprint* do macOS, sempre o maior
  das execuções.
* `scripts/compare-web-app.py <app> --runs 3 --levels O4 --memory fast,low
  --prod-define ngx.prod=true --edit <arquivo> <antes> <depois> --edit-runs 25`
  faz as tabelas de 15.4.
* `dartforge-jsprod --timings` imprime cada fase com o seu tempo, a memória
  em uso no fim dela e o pico até ali. `--jobs=N` (ou `DARTFORGE_JOBS`)
  limita as *threads*; o JavaScript é o mesmo com qualquer `N`
  (`emit_js_production/tests/jobs.rs`).

### 15.2 Onde estava o tempo (1.000 componentes)

| fase | antes | agora | memória em uso no fim |
| --- | ---: | ---: | ---: |
| carga, *outline* e inferência | – | 1,39 s | – |
| erros de compilação | – | 0,26 s | 1.141 MB |
| devolução de memória | 0 | 0,31 s | 348 MB |
| ponto fixo: mundo | 13,2 s | 1,67 s | 1.138 MB |
| ponto fixo: emissão | 33,5 s | 1,14 s | 1.154 MB |
| ponto fixo: verificador | 56,3 s | 0,41 s | 1.154 MB |
| ponto fixo: resto, nomes | – | 0,58 s | 1.148 MB |
| montagem | – | 0,33 s | 380 MB |
| compactação: *inline* | – | 1,26 s | 480 MB |
| compactação: as outras passagens | – | 2,31 s | 791 MB |
| **total** (mediana de 3) | **118,92 s** | **9,73 s** | pico de 1.179 MB |

As partes do ponto fixo "antes" vêm de uma versão instrumentada; a anterior não
tinha `--timings`, e o traço marca o que não foi separado nela. As rodadas do ponto
fixo caíram de 20 para 10, das quais 4 inteiras. A devolução roda três vezes; a
memória é a da última.

1. **O verificador relia o programa inteiro a cada rodada**, com uma busca
   por nome declarado. Agora cada biblioteca é lida uma vez, numa passada, e
   só volta a ser lida quando o seu texto muda.
2. **As suposições caíam uma a uma.** Cada assinatura, símbolo ou parâmetro
   "sempre nulo" desmentido custava uma rodada inteira. As assinaturas têm
   agora uma fase só, as suposições desmentidas caem em lote, e as primeiras
   rodadas emitem uma amostra de 24 bibliotecas.
3. **A emissão de cada biblioteca é independente**: os fragmentos saem em
   paralelo, com os fatos do programa compartilhados, e são juntados na ordem
   das bibliotecas.
4. **`getenv` dentro dos laços** (as chaves `DARTFORGE_*` de diagnóstico) era
   20% do mundo: cada chave é lida uma vez por processo.
5. Os textos intermediários são liberados assim que o seguinte existe.
6. **A tabela de tipos e a de nomes guardavam cada chave duas vezes**, com o
   *hash* resistente a ataque da biblioteca padrão. As duas são agora tabelas
   de números que consultam o próprio vetor, com FxHash, e cada tipo leva um
   bit que diz se contém parâmetro de tipo: substituir num tipo fechado volta
   na hora.
7. **A inferência refazia a interface de cada classe a cada consulta.** As
   interfaces sem tipo provisório ficam guardadas entre as consultas, e os
   verificadores de declaração de uma mesma *thread* as compartilham.
8. **O alocador do sistema** disputava a mesma trava entre as *threads*. O
   `dartforge-jsprod` e o `dartforge` usam o `crates/allocator`: blocos por
   classe de tamanho e reserva por *thread*.
9. **Cada contexto de emissão copiava os limites e os nomes de todos os
   parâmetros de tipo do programa**, um por *thread* e por rodada na produção e
   um por edição no desenvolvimento (9,7 ms dos 23 ms de uma edição). Agora o
   contexto só guarda os que ele mesmo encontra, por cima dos do programa.

**A memória livre que não voltava.** Solta a análise, sobravam 2.378 pedaços de
256 KiB, 623 MB, dos quais 555 MB livres: uns poucos blocos vivos espalhados
prendiam quase todos. O `malloc` do macOS, que atendia os blocos de 16 KiB a
1 MiB, segurava outros 392 MB para 3 MB em uso, e o pedido de alívio
(`malloc_zone_pressure_relief`) não devolvia nada. O `trim` do alocador devolve
agora grupos de 16 KiB, e não só pedaços inteiros, e os blocos até 1 MiB também
são dele. A memória em uso entre as fases caiu de cerca de 860 MB para 353 MB,
com o mesmo tempo. No Windows os pedaços só voltam inteiros.

### 15.3 As opções `--memory` e `--jobs`

| opção | variável | o que faz |
| --- | --- | --- |
| `--memory=fast` (padrão) | `DARTFORGE_MEMORY_PROFILE=fast` | usa todos os processadores e devolve a memória só nas passagens em que sobra muita |
| `--memory=low` | `DARTFORGE_MEMORY_PROFILE=low` | no máximo duas *threads*, e devolve a memória de cada fase quando ela termina |
| `--jobs=N` | `DARTFORGE_JOBS=N` | limita as *threads*, em qualquer perfil |

A opção vence a variável, e `--jobs` vence o número de *threads* do perfil. Um
perfil desconhecido é recusado. O arquivo gerado é o mesmo, byte a byte, com
qualquer perfil e qualquer `N` (`emit_js_production/tests/jobs.rs`).

### 15.4 Resultado

Produção (`-O4`), tempo e pico de memória (*RSS* / *footprint*, MB):

| aplicativo | `--memory=fast` | `--memory=low` | `dart2js -O4` |
| --- | ---: | ---: | ---: |
| 1.000 componentes | **9,80 s** (9,68–9,88); 1.179 / 1.172 | 11,98 s (11,78–12,03); **1.128 / 1.124** | 41,93 s (41,92–43,97); 2.724 / 2.602 |
| 100 componentes | **1,66 s** (1,65–1,67); 371 / 363 | 1,98 s (1,98–2,00); **284 / 276** | 6,59 s (6,59–6,77); 820 / 733 |
| showcase | **1,16 s** (1,16–1,17); 282 / 274 | 1,35 s (1,35–1,37); **223 / 215** | 3,55 s (3,54–3,63); 652 / 564 |

Contra a versão anterior do DartForge, com o perfil padrão (*RSS* / *footprint*, MB):

| aplicativo | antes | agora |
| --- | ---: | ---: |
| 1.000 componentes | 118,92 s; 3.109 / 2.249 | 9,73 s; 1.179 / 1.172 |
| 100 componentes | 12,01 s; 485 / 318 | 1,66 s; 363 / 356 |
| showcase | 6,51 s; 281 / 256 | 1,22 s; 288 / 280 |

Nos aplicativos pequenos o `fast` troca um pouco de memória por várias *threads*
(o *footprint* sobe 24 a 38 MB); o `low` fica abaixo da versão anterior nos três.

Desenvolvimento a frio (`compile-js` contra o `frontend_server`/DDC):

| aplicativo | DartForge | DDC |
| --- | ---: | ---: |
| 1.000 componentes | **3,34 s** (3,11–3,35); **1.137 / 1.132** | 16,81 s (16,29–17,95); 1.299 / 1.262 |
| 100 componentes | **0,65 s** (0,65–0,65); **268 / 262** | 2,85 s (2,82–2,86); 432 / 418 |
| showcase | **0,42 s** (0,42–0,42); **187 / 182** | 1,59 s (1,59–1,60); 390 / 375 |

Compilador residente, 50 edições do texto de um template (o arquivo gerado de uma
folha), com a memória em repouso antes e depois delas e o pico da sessão:

| aplicativo | compilador | edição | em repouso | depois das edições | pico |
| --- | --- | ---: | ---: | ---: | ---: |
| 1.000 componentes | DartForge | **5 ms** (5–8) | **684 / 676** | **688 / 681** | **1.139 / 1.133** |
| 1.000 componentes | DDC | 21 ms (19–22) | 1.384 / 1.297 | 1.134 / 1.047 | 1.385 / 1.352 |
| 100 componentes | DartForge | **4 ms** (4–6) | **180 / 172** | **183 / 174** | **267 / 261** |
| 100 componentes | DDC | 14 ms (14–16) | 424 / 391 | 433 / 400 | 433 / 406 |

Os outros tipos de edição, no de 1.000 componentes (10 edições de cada):

| edição | DartForge | DDC |
| --- | ---: | ---: |
| campo privado novo numa folha | **22 ms** (22–25) | 97 ms (96–99) |
| corpo de uma função da biblioteca compartilhada | **1 ms** (1–2) | 14,88 s (14,36–15,19) |
| função pública nova na biblioteca compartilhada (2.004 dependentes) | **2,47 s** (2,45–2,51) | 15,00 s (14,67–15,51) |
| memória em repouso depois delas | **689 / 682** | 2.826 / 2.755 |

O que não mudou: o arquivo da produção é maior que o do `dart2js` nos
aplicativos pequenos (218 kB contra 110 kB em gzip no showcase, 880 kB contra
967 kB com 1.000 componentes). Em relação à versão anterior ele perdeu 43 bytes em
cada aplicativo e o resto é idêntico: a tabela de nomes que a impressão dos tipos
de função consulta trazia `committed` e `transferCacheKey`, citados só pelo texto
de rodadas intermediárias do ponto fixo. Nenhuma receita do texto final os cita, e
as chamadas dinâmicas, o `Function.apply` e o `noSuchMethod` não leem essa tabela
(`emit_js_production/tests/printed_names.rs`).

### 15.5 O compilador residente

`dartforge dev` guarda o programa entre as edições. No aplicativo de 1.000
componentes ele ocupava 2.028 MB em repouso, contra 1.299 MB do
`frontend_server`. Pesada peça por peça, a sessão guardava 800 MB sem uso:

* **340 MB de fragmentos de emissão**, que só servem para remontar um módulo com
  várias bibliotecas quando uma delas muda. O módulo de uma biblioteca só é
  emitido inteiro ou não é emitido: os dele não são mais guardados.
* **319 MB de interfaces de classes**, reunidas pela inferência do programa
  inteiro. São soltas no fim dela, e cada edição refaz as poucas que consulta.
* **143 MB do texto dos módulos**, para saber quais mudaram (e outra cópia
  durante a escrita). Basta o *hash* de cada um.

A memória livre volta ao sistema antes da emissão de uma compilação grande e
depois da resposta (`Session::settle`); uma edição comum não passa por isso. As
edições são medidas pelo protocolo `dfdev/1`, como o `ngx serve` as pede: os dois
compiladores são avisados de qual arquivo mudou.

## 16. Nona rodada: a execução das views do ngx_next no navegador

A suíte de execução do ngx_next (`benchmark/runtime`) mostrou o arquivo da
produção de 1,3 a 3,5 vezes mais lento que o do `dart2js -O4`. Os piores casos
foram a árvore (atualizar e detectar mudanças) e a tabela grande (atualizar).

### 16.1 A causa

Os perfis do Chrome dos dois arquivos apontaram o mesmo lugar: os métodos da
classe base `View`, que rodam para todas as classes de view do programa. Dentro
deles, o V8 vê cada `this.x` com dezenas de mapas, um por classe de view. O acesso
é megamórfico: passa pelo *stub cache* e nunca é inlinado.

* Os acessores de uma linha do ngx_next (`int get _flags => _d.flags`, marcados
  `@pragma('dart2js:prefer-inline')`) viravam uma chamada megamórfica cada um.
* Cada `this._d` era uma busca nova, várias vezes por método.
* O getter `destroyed` era uma chamada virtual.
* Os ganchos vazios (`refreshContentQueries`, `refreshViewQueries`) eram
  chamados.

O `dart2js` inlina os acessores, lê `this._d` uma vez por método (o seu `t1`) e
não chama os métodos vazios.

Remendos à mão no arquivo gerado deram o limite de cada mudança na árvore. Os
acessores inlinados valeram 26%. Ler `this._d` uma vez valeu cerca de 30%.
Devirtualizar `destroyed` valeu 8%, e tirar as chamadas vazias, 4%.

### 16.2 O que mudou (`emit_js/src/accessor_inline.rs`)

Tudo vale só no perfil de produção.

* **Getters.** Um getter entra no lugar da chamada se o corpo for:
  * uma cadeia de leituras a partir de `this` (`=> _d.flags`);
  * ou uma operação de comparação ou de bits entre leituras, literais e campos
    `const` (`=> _flags & ViewFlags.destroyed != 0`).

  A chamada precisa ter um único alvo no mundo fechado:
  * nenhuma subclasse da classe estática do receptor declara o membro;
  * nenhum mixin o declara;
  * nenhuma classe com `noSuchMethod` próprio é subtipo dela.

  O receptor é avaliado uma vez só. Um getter com
  `@pragma('dart2js:never-inline')` fica como está, e também um cujo valor
  precisaria de conversão implícita.
* **Setters.** Um setter `=> cadeia.f = valor` entra no lugar da atribuição,
  com a mesma regra. A cadeia pode ter só campos finais, porque eles valem o mesmo
  antes e depois do valor.
* **Campos finais de `this`.** Num método de instância síncrono, um campo final
  lido duas vezes ou mais é lido uma vez, no início
  (`const t$hf0_ = this._d;`). O campo precisa estar guardado como propriedade
  simples (não `late`, não sobrescrito, não de mixin). As listas de
  inicialização de todas as classes do objeto rodam antes de qualquer corpo,
  então o método sempre vê o valor final. As leituras dentro de *closures*
  continuam `this.x`.
* **Chamadas vazias.** Uma chamada a um método de alvo único com corpo `{}` e
  receptor sem efeito some.

As consultas ao grafo de classes são feitas uma vez por emissão e valem para
todos os módulos: quem declara cada nome, as classes com `noSuchMethod` próprio,
as superclasses de cada classe e as respostas de alvo único. Na primeira versão,
cada um dos 2.237 módulos do aplicativo de 1.000 componentes refazia essas
consultas com `as_super`. A compilação foi de 10,0 s para 14,8 s, e o pico de
memória de 1,2 GB para 6,9 GB.

As chaves `DARTFORGE_JSPROD_INLINE_ACCESSORS=0` e `DARTFORGE_JSPROD_THIS_FIELDS=0`
desligam as mudanças. O programa `emit_js/tests/programs/accessor_inline.dart` cobre
os casos em que a regra precisa recusar, a ordem de avaliação, as *closures* e
os construtores. Ele dá a resposta da VM em `-O1`, `-O2`, `-O4` e com as chaves
desligadas (`emit_js_production/tests/accessor_inline.rs`).

Também medi o inlining de métodos que só repassam a chamada, com uma condição
(`detectChangesInViewIfAttached`: `if (_flags & attached != 0)
detectChangesInView(mode)`). Todas as chamadas foram inlinadas, mas o tempo não
mudou além do ruído (árvore detectar 340 µs nos dois casos) e o arquivo cresceu
41 bytes em gzip. A mudança foi desfeita.

### 16.3 Números

Chrome sem interface, a mesma versão; máquina ociosa. A suíte foi rodada 3 vezes
(mediana, em ms). O diagnóstico (`benchmark/runtime/web/diag.dart` da cópia)
mostra o regime, em µs por operação (mediana das 20 últimas de 25 rodadas).

| caso (suíte, ms) | dart2js | antes | depois |
| --- | ---: | ---: | ---: |
| árvore: criar (2.047 nós) | 2,60 | 4,70 | 4,10 |
| árvore: atualizar valores | 0,40 | 0,90 | 0,50 |
| árvore: destruir | 0,40 | 1,00 | 0,40 |
| árvore: detectar mudanças (sem mudança) | 0,20 | 0,70 | 0,40 |
| tabela grande: criar (200 x 40) | 5,00 | 8,90 | 7,20 |
| tabela grande: atualizar | 0,90 | 2,50 | 1,80 |
| tabela grande: destruir | 0,50 | 1,70 | 0,50 |
| criar 10 mil linhas | 25,20 | 35,00 | 34,80 |

| caso (diagnóstico, µs) | dart2js | antes | depois |
| --- | ---: | ---: | ---: |
| árvore: detectar | 200 | 670 | 340 |
| árvore: atualizar | 270 | 850 | 515 |
| árvore: criar e destruir | 2.580 | 5.400 | 4.100 |
| tabela: atualizar | 775 | 2.340 | 1.700 |
| tabela: detectar | 280 | 1.225 | 605 |
| tabela: criar e destruir | 5.500 | 11.000 | 8.050 |

Carga a frio (15 cargas, mediana do primeiro desenho):
* showcase: 207,7 ms no `dart2js`, 215,7 antes, 220,5 depois. O caso é pequeno,
  e a diferença fica no ruído.
* 100 componentes: 254,1 no `dart2js`, 259,0 antes, 251,2 depois.
* 1.000 componentes: 491,0 no `dart2js`, 515,2 antes, 500,1 depois.

Tamanho (gzip -9, arquivo inicial; total entre parênteses):

| aplicativo | antes | depois | dart2js |
| --- | ---: | ---: | ---: |
| showcase | 131,0 kB | 131,2 kB | 108,2 kB |
| forms | 150,8 kB | 151,1 kB | 127,2 kB |
| router | 172,7 kB | 173,0 kB | 139,2 kB |
| extras | 142,3 kB | 142,4 kB | 118,0 kB |
| 100 componentes | 150,9 kB | 151,3 kB | 127,6 kB |
| 1.000 componentes | 484,6 (842,2) kB | 485,7 (844,9) kB | 455,7 (967,3) kB |

Tempo de compilação (mediana de 3, `-O4`): showcase 0,903 → 0,878 s, 100
componentes 1,393 → 1,333 s, 1.000 componentes 9,79 → 9,36 s; pico de memória
1.224 → 1.211 MB no maior.

O arquivo cresce de 0,1% a 0,3%. O corpo inlinado de um getter é maior que a
chamada, e a leitura única de `this._d` pede uma declaração.

### 16.4 Segunda etapa: instanciações genéricas, enums, `late` e `JSArray`

Os perfis seguintes (suíte e diagnóstico, contra o `dart2js` legível) mostraram
quatro custos que não existem no `dart2js`:

* **Instanciação de função genérica.** As views geradas pelo ngx_next convertem
  cada item de um laço com `ngx.caster` (`_castTo<T>`, uma instanciação). O
  `gbind` do runtime chama a função genérica por
  `(...args) => f.apply(null, typeArgs.concat(args))`, que monta dois vetores a
  cada chamada. O remendo do SDK (`sdk_patches.rs`,
  `DARTFORGE_JSPROD_GBIND_PATCH`) chama `f(T, a)` diretamente quando há um
  argumento de tipo. Os outros números de argumentos caem no caminho original.
  A igualdade (`_originalFn`, `_typeArgs`) e o tipo continuam os mesmos.
* **Valores de enum.** Cada valor era um getter preguiçoso da classe
  (`dart.defineLazy`), e a leitura continuava uma chamada depois da primeira,
  porque o V8 transforma em dicionário a classe cujo acessor é redefinido. Um
  `switch` sobre um enum chamava um getter por `case`. Na produção, o valor de
  um enum simples (sem argumentos, sem parâmetros de tipo, fora do SDK) é
  criado junto com a classe e fica como propriedade de dados, como o
  `dart2js` cria as suas constantes (`DARTFORGE_JSPROD_EAGER_ENUMS=0`
  desliga). O construtor só guarda o índice e o nome. O carregamento do módulo
  não lê valor de enum antes de a classe existir, porque os inicializadores
  estáticos são preguiçosos. O valor é criado sem `dart.const`. A
  canonicalização lê o tipo reificado, cujas regras o módulo só registra no
  fim. Com `--enable-asserts`, `Color.red` e `Signal.red` (mesmo índice, mesmo
  nome) viravam um objeto só (`corpus/js/157`). Como cada valor é criado uma
  única vez, ali mesmo, ele já é canônico. Um `static const` de classe que não é de enum vai
  para a variável de constante do módulo (`(K ??= C.x)`, `const_slots.rs`).
  A primeira versão também punha os valores de enum nessas variáveis. Ganhava
  o mesmo, mas custava 0,6% de tamanho no showcase, porque o texto se repete
  a cada leitura.
* **Leitura de campo `late`.** O getter que `dart.lateFields` define testava
  `hasOwnProperty` a cada leitura. Agora ele lê o valor guardado primeiro.
  Qualquer valor diferente de `undefined` já está presente, e só o
  `undefined` passa pelo teste `símbolo in this`. Como o símbolo é do campo,
  o `in` só enxerga a própria instância. As mensagens e os casos continuam os
  mesmos, inclusive o `null` guardado.

  O `dart2js` mantém a checagem de `late` em todos os níveis, inclusive
  `-O4`: ele guarda uma sentinela e testa `t1 === $` em cada leitura. Por
  isso a checagem não foi tirada.
* **Métodos quentes de `JSArray`.** `add` e `removeLast` chamavam
  `checkGrowable` por um símbolo `dartx`, e `isEmpty`/`isNotEmpty` chamavam o
  getter `length`. O remendo (`DARTFORGE_JSPROD_ARRAY_PATCHES`) escreve o teste
  ou a leitura no próprio método, com os mesmos erros. Um método sem chamadas
  dentro é inlinado pelo V8 onde é chamado. Ele fica desligado sob o append
  experimental de listas frescas, cujo auxiliar reproduz o `add` original.

O programa `corpus/js/295_instanciacao_generica_enum_e_late.dart` cobre:
* as instanciações com 0 a 4 argumentos, por `Function.apply`, por chamada
  dinâmica e por igualdade;
* os enums em `switch` e em `const`;
* os campos `late` com `null`, não iniciados e já iniciados.

O diagnóstico em regime (µs; antes desta etapa, depois, `dart2js`):

| caso | antes | depois | dart2js |
| --- | ---: | ---: | ---: |
| árvore: detectar | 334 | 288 | 200 |
| árvore: atualizar | 505 | 472 | 270 |
| tabela: detectar | 610 | 502 | 280 |
| tabela: atualizar | 1.690 | 1.165 | 775 |
| tabela: criar e destruir | 8.000 | 7.225 | 5.500 |

Na suíte (ms), comparando com o fim da etapa anterior:
* remover linha: 0,40 → 0,10 (o `dart2js` faz 0,10);
* substituir mil linhas: 4,0 → 3,5;
* tabela grande, atualizar: 1,7 → 1,3;
* tabela grande, criar: 7,2 → 6,6;
* limpar 10 mil linhas: 4,9 → 4,2.

No three_way do ngx_next, a média geométrica das 17 operações foi de 1,43 para
1,32 vez o tempo do `dart2js`. A carga a frio e o tempo de compilação não
mudaram: 1.000 componentes em 9,36 s, pico de 1.210 MB. O tamanho muda no
máximo 0,2 kB em gzip (showcase 131,2 → 131,4 kB; 1.000 componentes igual,
844,9 kB no total).

O que falta para igualar o `dart2js` na árvore e na tabela:
* a sentinela de `late` escrita na leitura, quando o campo tem um único alvo,
  como no `dart2js`;
* `length` e índice nativos nas listas que só podem ser `JSArray`, como um
  campo final iniciado com um literal (`_freeConsumers`);
* as leituras megamórficas de `this._d` nos métodos de `View`.

### 16.5 Terceira etapa: listas que só podem ser `JSArray` (`emit_js/src/proven_array.rs`)

O perfil da árvore (detectar mudanças) mostrou cerca de 10% do tempo em
métodos de `JSArray` chamados por símbolo `dartx`: `add` (5,4%), o índice
(3,5%), `removeLast` e `isEmpty` (1,6%). A maior parte vinha da reserva de
consumidores das views (`final List<_ViewConsumer> _freeConsumers = [];`,
`_borrowConsumer` e `_maybeReturnConsumer`). O mundo fechado não prova que todo
`List` é `JSArray`, porque o programa também instancia `CastList`, `CodeUnits` e
os invólucros de `package:web`. O `dart2js` segue os valores: uma lista criada
por literal e guardada numa variável final é um `JSArray` crescível, e ele
escreve `length`, `[i]` e `push`.

Na produção, a leitura de uma destas variáveis passa a ser tratada como
`JSArray<E>` pelos caminhos nativos que já existiam para receptores provados:
* variável de topo ou campo estático final (não `late`, não `const`, não
  `external`) cujo inicializador é um literal de lista não `const`;
* campo de instância final com esse inicializador, guardado como propriedade
  simples (sem sobrescrita nem mixin, a mesma regra da leitura única de §16.2)
  e lido de `this`, explícito ou implícito;
* local final com esse inicializador.

Com isso, `length`, `isEmpty` e `isNotEmpty` viram `x.length`, o índice usa a
leitura nativa com as mesmas regras de limite do nível, o `for`-in anda por
índice e `add(v)` vira `push(v)`. Um literal é sempre crescível, nada torna fixo
ou imutável um vetor que já existe, e o argumento passa pela mesma checagem da
chamada. Por isso, o tipo reificado do vetor precisa ser o estático: um literal
com argumento de tipo sob um tipo declarado mais largo
(`final List<num> xs = <int>[]`) fica de fora e continua checando o elemento. O
tipo refinado só decide esses caminhos. O tipo da leitura continua o
declarado, porque a inferência de outros literais e os tipos reificados não
podem ver `JSArray`. O SDK fica de fora, assim como o append experimental de
listas frescas, que reproduz o `add` original.
`DARTFORGE_JSPROD_PROVEN_ARRAYS=0` desliga.

O programa `corpus/js/296_listas_literais_finais.dart` cobre os quatro casos,
uma classe genérica, uma subclasse, um local capturado por fecho, os erros de
índice fora do limite e as checagens do argumento de `add` (por `dynamic` e
pela covariância).

O diagnóstico em regime (µs; mediana de três rodadas de cada variante,
intercaladas, antes e depois desta etapa, `dart2js`):

| caso | antes | depois | dart2js |
| --- | ---: | ---: | ---: |
| árvore: detectar | 290 | 275 | 200 |
| árvore: atualizar | 460 | 435 | 270 |
| árvore: criar e destruir | 4.010 | 3.910 | — |
| tabela: detectar | 508 | 437 | 280 |
| tabela: atualizar | 1.170 | 1.110 | 775 |
| tabela: criar e destruir | 7.200 | 7.000 | 5.500 |

No three_way, só o tempo de script, a média geométrica foi de 1,321 para 1,312
vez o `dart2js`. As maiores mudanças foram na atualização parcial (1,41 →
1,31), na troca de linhas (1,74 → 1,63) e na atualização da tabela grande
(1,25 → 1,18). As outras operações ficaram dentro do ruído. Na suíte (resolução
de 0,1 ms), nenhuma operação mudou além do ruído. A carga a frio também não
mudou: no synth1000, 512,0 ms antes e 508,8 ms depois até o primeiro quadro,
contra 498,2 ms do `dart2js`.

A troca de tamanho é de 0,1 a 0,2 kB em gzip. No showcase, 131,4 kB passou para
131,6 kB (+172 bytes). Cada `push` escreve dois caracteres a mais que a chamada
por símbolo minificado (`x[W](v)`), e o `for`-in por índice é mais longo que o
`for…of`. O synth1000 ficou com 845,0 kB no total (era 844,9). A compilação não
mudou: 1.000 componentes em 9,39 s, pico de 1.208 MB.

### 16.6 Tentativa revertida: campos `late` privados lidos no lugar

O perfil da árvore mostrou o getter e o setter que `dart.lateFields` define
para os campos `late` privados sem inicializador: 3% da atualização e 6% da
criação (`Object.defineProperty.set`). As duas closures são a mesma função para
todos esses campos de todas as classes. O V8 vê o `this[s]` delas com os mapas
de todas as classes e chama os acessores sem inlinar. As views geradas guardam
os nós em campos `late final`.

Num micro-teste com 40 classes, gravar a sentinela no construtor não ganhou
nada (a forma estável do objeto não era o custo). O ganho estava em ler e
escrever o armazenamento no lugar. Por isso, `dart.lateFields` passou a
devolver os símbolos da classe, e a leitura de `this` virou
`(this[L.k] ?? this.k)`, com o getter só para `null` e para o campo nunca
escrito. Resultados de cada forma:

* **Leitura e escrita no lugar** (`L.k in this ? this.k = v : this[L.k] = v`):
  o diagnóstico ficou 6% a 9% mais rápido na árvore e 5% na criação da tabela.
  Em compensação, o texto cresceu 21% no synth100 e 44% no synth1000, porque as
  views escrevem milhares desses campos uma vez cada. Uma função compartilhada
  para a escrita foi mais lenta que o setter.
* **Só a leitura no lugar**, fora dos corpos que escrevem um `late final` de
  `this` (eles rodam uma vez por objeto): na árvore, detectar ficou 8% mais
  rápido e atualizar, 6%. Em compensação:
  * detectar na tabela ficou 4% mais lento;
  * atualizar a tabela grande no three_way foi de 1,18 para 1,24;
  * a carga a frio do synth1000 piorou 14 ms (511,6 → 525,9 ms até o primeiro
    quadro);
  * o tamanho cresceu de 845,0 para 927,9 kB no synth1000 e de 151,5 para
    161,0 kB no synth100 (gzip).

Pela regra de não piorar a execução nem trocar tamanho por pouco, a mudança foi
revertida. O caso `corpus/js/297_campos_late_privados.dart` ficou, como teste
da semântica desses campos. O caminho que resta é o do `dart2js`: provar, por
classe, que um campo `late final` é escrito uma única vez antes de toda leitura
(por exemplo, no corpo de criação da view) e então guardá-lo como campo simples.
Isso dispensa tanto o teste quanto o acessor.

### 16.7 Quarta etapa: `identical` não anulável, listas de outro receptor e o prólogo dos nomeados

Para remover, selecionar e trocar linhas, o diagnóstico ganhou casos sobre o
`JsBenchmarkApp` com 1k linhas. Antes da mudança, em µs por operação:

| caso | dartforge | dart2js |
|---|---:|---:|
| selecionar | 45 | 20 |
| trocar | 54 | 24 |
| remover | 167 | 98 |
| detectar | 52 | 29 |

No perfil de detectar, `bindingUpdated`, `looseIdentical` e `identical` somam
35 ms, contra 3 ms no `dart2js`, cuja inferência global reduz tudo a
`a === b`. Três mudanças:

* **`identical(a, b)` com um lado não anulável** (`emit_js/src/call.rs`): se o
  tipo estático de um dos lados não é anulável, nem `null` nem `undefined`
  chegam por ele, e o teste do runtime (`a == null ? b == null : a === b`) é
  `a === b`. `DARTFORGE_JSPROD_IDENTICAL_NON_NULL=0` mantém a chamada.
* **Lista final lida de outro receptor** (`emit_js/src/proven_array.rs`): a
  prova da §16.5 aceita também um receptor que não é `this` quando a classe
  estática dele e todas as de baixo só alcançam a declaração do campo
  (`accessor_inline::single_target`: nenhuma outra classe declara o nome,
  nenhum mixin, nenhum `noSuchMethod`). Assim, `container.views` do ngx_next
  virou vetor nativo. Uma classe que implementa a interface com outra lista,
  ou uma subclasse que sobrescreve o campo, desfaz a prova.
* **O prólogo dos parâmetros nomeados volta a ficar inline**
  (`emit_js_production/src/shapes.rs`). A bissecção dos passos do minificador,
  desligando um de cada vez no diagnóstico, mostrou que os passos de texto
  custavam execução: criar a árvore levava 3.690–3.850 µs minificado e
  3.200–3.260 µs sem a renomeação de propriedades. Desligar as formas
  compactas recuperava quase tudo (3.270–3.390 µs). Dentro delas, o culpado é
  o `t$O(o, "k", d)` (§9.10 da doc de tamanho): uma função só para todos os
  nomeados do programa, cujo `k in o` e `o[k]` veem todas as chaves e formas
  e ficam megamórficos. Escrito em cada função, o prólogo lê uma chave sobre
  objetos de uma forma por lugar. O `t$O` agora só sai com
  `DARTFORGE_JSPROD_SHAPES_NAMED=1`.

Diagnóstico com as duas primeiras mudanças, mediana de 3 rodadas no Chrome,
µs por operação:

| caso | com `t$O` | sem `t$O` | `PROPS=0` |
|---|---:|---:|---:|
| criar e destruir a árvore | 3.790–3.830 | 3.310–3.380 | 3.260–3.310 |
| detectar nas linhas | 50,5–51 | 49,5–51 | 43–45,5 |
| remover linha | 140–142 | 140–144 | 136–140 |
| atualizar a árvore | 435–442 | 440–442 | 442–450 |

Na suíte e no three_way (razão do script contra o `dart2js`, mediana de 3 × 15
execuções):

| operação | antes (577722bb) | agora |
|---|---:|---:|
| remover linha | 2,28 | 1,93 |
| selecionar linha | 1,68 | 1,52 |
| trocar linhas | 1,63 | 1,67 |
| criar a árvore | 1,51 | 1,45 |
| acrescentar 1k a 10k | 1,52 | 1,45 |
| atualização parcial | 1,31 | 1,36 |
| **média geométrica** | **1,312** | **1,282** |

Trocar linhas e a atualização parcial variaram um passo de resolução do
relógio (0,005 ms), dentro do ruído. A média do tempo total (script, estilo e
layout) foi de 1,091 para 1,089. Carga a frio até o primeiro quadro: showcase
218,3 → 223,5 ms, synth100 260,5 → 254,2 ms e synth1000 509,5 → 503,8 ms
(15 cargas; o `dart2js` fica em 204,4, 253,7 e 489,3 ms).

Tamanho com gzip: de +0,4 a +1,2 kB (showcase 133,0 → 133,4 kB, router
174,1 → 175,2 kB, synth100 181,4 → 182,1 kB, synth1000 845,0 → 846,2 kB), a
maior parte vinda do prólogo inline (no diagnóstico, 105,9 → 106,4 kB). O
tempo de compilação ficou dentro do ruído: synth1000 9,37 s, contra 9,06 a
9,82 s das referências da mesma rodada.

Restam dois achados. Primeiro, a renomeação de propriedades e a compactação
ainda custam cerca de 6 µs em detectar nas linhas: com `PROPS=0` dá 43–45 µs.
Desligar só a compressão dá 43–44,5 µs, e desligar o `this` em alias, 45–47 µs.
Segundo, `DARTFORGE_JSPROD_FLATTEN=0` trava o diagnóstico em execução; o
defeito é latente, porque o padrão é ligado.

### 16.8 Os 6 µs da compactação em detectar nas linhas, e o `FLATTEN=0`

**De onde vêm os 6 µs.** O diagnóstico de detectar nas linhas dá 50 µs
minificado e 43–44 µs com `PROPS=0`. A bissecção foi por camadas:

1. Entre os passos do minificador, a diferença está toda na compressão do
   `oxc`. Entre as opções dela, está na `sequences`: com ela desligada, o
   diagnóstico cai para 42–44 µs.
2. Entre os trechos do arquivo, a diferença está nas funções do programa: os
   híbridos que trocam as funções de uma saída pelas da outra mostram isso.
3. Entre as funções, uma basta: `bindingUpdated` do ngx_next. A compressão
   junta o `if (looseIdentical(a, b)) return false; return true;` dela em
   `return !looseIdentical(a, b)`. Com qualquer outra forma (o `if`,
   `return c ? !1 : !0` ou `return c !== !0`), o diagnóstico cai de 50 para
   42 µs.

A explicação provável é o TurboFan. Quando ele inlina a função num chamador
que testa o resultado, só consegue clonar o desvio para dentro dos retornos
inlinados se o resultado for o phi dos valores devolvidos. O `!` no meio
impede isso.

**Por que não foi corrigido.** A mesma troca piora outros casos (mediana de
3 rodadas, µs):

| forma | detectar nas linhas | detectar na tabela | atualizar a árvore |
|---|---:|---:|---:|
| como está (`return !c`) | 50,5 | 296 | 443 |
| `return c ? !1 : !0` | 42,5 | 311 | 457 |
| `looseIdentical` em `if`s | 46 | 298 | 444 |
| `sequences` desligada | 43,5 | 330 | 445 |

A tabela tem 40 vínculos por linha numa única função de atualização, e lá o
desvio clonado pesa mais do que ajuda. Reescrever as cadeias de ternários em
`if`s em todo o programa (+94 bytes de gzip) deu detectar nas linhas −9%, mas
tabela +1% e árvore +2%. Pela regra de não piorar nenhuma operação, nada disso
entrou. Os experimentos estão guardados fora da árvore.

**A alavanca de verdade.** Com a chamada trocada à mão por `antigo !== novo`
nos três vínculos da view de linha (booleano e duas *strings*), detectar nas
linhas cai de 50,5 para 35,5 µs, contra 20 µs do `dart2js`. O `dart2js` chega
lá porque inlina `bindingUpdated` (ela tem
`@pragma('dart2js:prefer-inline')`) e `looseIdentical`, e porque a inferência
global sabe que os campos dos vínculos só guardam a sentinela e valores
daquele tipo. O caminho no dartforge é respeitar o `prefer-inline` e
especializar a chamada pelo tipo estático dos argumentos.

**O `FLATTEN=0` que travava.** Sem o achatamento, os auxiliares do runtime
continuam como propriedades `dart.x`, e a renomeação de propriedades troca o
nome de alguns, como `dart.tbind` → `x.zt`. O `rewrite_binds`, que renomeia as
*strings* de nome dos tear-offs, rodava depois da renomeação e já não
reconhecia o `x.zt`. Resultado: `x.zt(e, "_scheduledTick$14", T)` procurava
uma propriedade que não existia mais, o `bind` lançava `TypeError` dentro de
uma promessa e a página nunca terminava. Agora `rewrite_binds` e
`rewrite_late_fields` rodam antes da renomeação. A saída padrão ficou idêntica
byte a byte. O teste `emit_js_production/tests/flatten_off.rs` compara com a
VM nos dois modos: falha sem a correção e passa com ela.

### 16.9 Quinta etapa: `prefer-inline` e a guarda de identidade (`emit_js/src/call_inline.rs`)

**O que mudou.** Duas transformações, só no perfil de produção, cada uma
com um interruptor próprio:

1. **`prefer-inline`** (`DARTFORGE_JSPROD_PREFER_INLINE=0` desliga). Uma
   função de topo com `@pragma('dart2js:prefer-inline')`,
   `@pragma('dart2js:tryInline')` ou `@pragma('vm:prefer-inline')` é escrita
   no lugar da chamada. A função precisa ser síncrona, não genérica, só com
   posicionais (os opcionais sem valor padrão) e com o corpo nesta forma: até
   dois `if (c) return <literal booleano>;` e um `return e;` final (ou
   `=> e`). As condições e o resultado só podem ter parâmetros, literais,
   `!`, `&&`, `||` e chamadas de funções de topo com argumentos assim, até 8
   nós cada. Um `if` cuja condição o mundo prova falsa some do corpo, como o
   `ngDevModeEnabled && _checkNoChangesMode` do `bindingUpdated` em
   produção.
2. **Guarda de identidade** (`DARTFORGE_JSPROD_IDENTITY_GUARD=0` desliga).
   Uma função de topo cuja primeira instrução é
   `if (identical(p, q)) return <literal>;` é chamada como
   `a === b || f(a, b)` (`a !== b && f(a, b)` para `false`).

No ngx_next, cada vínculo de cada view passa de
`bindingUpdated(this._b2, v3, "nome")` para
`this._b2 === v3 || looseIdentical(this._b2, v3) || (…atualiza…)`.

**Os argumentos.** Cada argumento é avaliado uma vez e na ordem. Um literal,
um nome simples ou um campo simples de `this` (não `late`, não sobrescrito,
não de mixin: `accessor_inline::plain_field`) é lido no lugar, mesmo que o
corpo o leia duas vezes. Um argumento com efeito, e todos os anteriores a ele,
vão para um temporário. Também vai para um temporário o argumento que o corpo
lê depois de código que roda: uma chamada (exceto `identical`) ou a leitura que
dá a função chamada (um getter, uma variável com valor inicial, o `call` de uma
extensão, uma função do JavaScript), porque ele pode mudar o
campo ou, por um closure, a variável. Um argumento que precisaria de *cast*
mantém a chamada.

**A semântica da guarda.** O `identical` do runtime web é
`a == null ? b == null : a === b`. Então `a === b` verdadeiro implica
`identical` verdadeiro, e a função devolveria o literal antes de fazer
qualquer outra coisa. `0 === -0` é verdadeiro, como `identical(0, -0)` no
web. NaN contra NaN e `null` contra `undefined` dão `===` falso e passam pela
chamada, que responde como antes. O caso
`corpus/js/299_prefer_inline_e_guarda_de_identidade.dart` cobre NaN, 0.0
contra -0.0, `null`, *strings* construídas, listas, *records*, tear-offs,
argumentos com efeito, o `if` provado falso e a leitura de campo e de variável
depois de uma chamada que os muda. O `undefined` não aparece em Dart puro e
não está coberto.

**O primeiro custo em tamanho e a correção.** Na primeira versão, todo
argumento que não fosse nome simples ia para um temporário
(`t$0=this._b2,!(t$0===v3||looseIdentical(t$0,v3))&&…`). O synth1000 crescia
35,3 kB de gzip (+4,2%), e o synth100 3,8 kB. Separando, a guarda sozinha
custava 25 bytes, o inline sozinho +25 kB, e os dois juntos +35 kB, tudo em
temporários. Com os campos simples de `this` lidos no lugar, o inline sozinho
passou a encolher o synth1000 em 2,1 kB (some o terceiro argumento, o nome do
vínculo). O custo que sobra é o da guarda, que repete `this._b2 === v3 ||` em
cada vínculo.

**Especialização pelo tipo (parte 3): não entrou.** O valor antigo de um
vínculo é um campo `Object?`, e a sentinela inicial impede que a prova
estática estreite o tipo. Sem inferência global dos campos, não há prova
barata na chamada. Dentro do `looseIdentical`, a prova seria barata: depois de
`identical(a, b)` falso, `a == b` entre duas *strings* ou dois números é falso
no web, que é o que o `dart2js` faz (o `looseIdentical` dele vira
`if (a === b) return true; … return false`). Com essa troca feita à mão
(variante `i5s`), atualizar a árvore deu 442,5 µs, contra 438,8 sem ela e
441,3 no HEAD (mediana de 12). Não houve ganho, então não entrou.

**Números** (HEAD d3921f55 contra esta etapa; o diagnóstico é a mediana de 3
rodadas em µs, e atualizar a árvore e detectar na tabela são a mediana de 9 a
12 rodadas; `dart2js` entre parênteses):

| caso | HEAD | só guarda | guarda + inline | dart2js |
|---|---:|---:|---:|---:|
| detectar nas linhas | 50,5 | 36,5 | 40 | 20 |
| remover linha | 141 | 126 | 131 | 74 |
| selecionar linha | 47,5 | 38,5 | 41 | 20 |
| trocar linhas | 53,5 | 40,5 | 43,5 | 23,5 |
| detectar na tabela | 292 | 284 | 260 | 162 |
| atualizar a árvore | 441 | 452 | 439 | 280 |
| criar a árvore | 3390 | 3380 | 3390 | 2600 |

A guarda sozinha é mais rápida nas linhas, mas piora detectar na tabela e
atualizar a árvore. A guarda com o inline não piora nenhum caso, e por isso as
duas ficam ligadas.

- **Suíte** (ms, mediana de 3): igual ao HEAD em todas as operações, com
  criar 1k 3,4 → 3,3, anexar 1k a 10k 4,1 → 3,9 e tabela grande atualizar
  1,3 → 1,2.
- **three_way** (média geométrica das razões contra o `dart2js`, só
  *script*): 1,282 → 1,264. As diferenças por operação ficam no ruído, porque
  a resolução do app é de 5 µs.
- **Carga a frio** (primeiro quadro, 15 cargas, duas sessões):
  - showcase: 223,9 → 223,3 e 227,4 → 226,8 ms;
  - synth100: 261,5 → 261,7 e 260,9 → 256,3 ms;
  - synth1000: 512,4 → 519,8 e 515,7 → 505,2 ms (ruído de ±10 ms).
  
  O trecho "main.dart.js até o render" do synth1000 ficou 278 → 280 ms nas
  duas sessões (+0,6%), o que é coerente com 3,2 kB a mais no arquivo inicial.
- **Tamanho** (gzip total, HEAD → esta etapa):

  | app | HEAD | esta etapa |
  |---|---:|---:|
  | showcase | 133,4 | 133,5 |
  | forms | 152,5 | 152,7 |
  | router | 175,2 | 175,3 |
  | extras | 166,9 | 167,0 |
  | synth100 | 182,1 | 182,7 |
  | synth1000 | 846,2 | 853,8 (+7,6 kB, +0,9%) |

  O arquivo inicial do synth1000 vai de 486,3 para 489,5 kB. O diagnóstico vai
  de 106.400 para 106.422 bytes.
- **Tempo de compilação** (mediana de 3): synth1000 9,37 → 9,48 s, synth100
  1,338 → 1,350 s, memória igual (1,2 GB).

### 16.10 Auditoria de correção das etapas 16.2 a 16.9

**A regra.** Nenhuma otimização entra sem duas coisas: um argumento escrito de
por que é correta, com as condições que a prova exige e os casos excluídos; e
casos adversariais no corpus que quebrariam se a condição falhasse,
comparados com a VM em desenvolvimento e em produção. O ganho de tempo só
conta depois disso.

**O que foi auditado.** As cinco etapas commitadas (befa10a2, 219d5614,
577722bb, d3921f55 e 1a05d903). Foram escritos 55 programas adversariais, cada
um atacando uma condição de uma transformação. Com o binário de trabalho (o
HEAD 1a05d903 mais o `field_writes` ainda não commitado), a produção acertava
26 de 55 e o desenvolvimento 48 de 55. Os casos do `field_writes` (b15, b16,
c05 a c09 e c16) só falhavam por causa desse trabalho: passam no HEAD e ficam
como regressão para quando ele entrar. Desligando todos os
interruptores das etapas (`INLINE_ACCESSORS`, `THIS_FIELDS`, `EAGER_ENUMS`,
`PROVEN_ARRAYS`, `PREFER_INLINE`, `IDENTITY_GUARD`, `LATE_READ` e
`IDENTICAL_NON_NULL`), sobravam só os grupos B e C abaixo. Os programas
viraram os casos `corpus/js/301_auditoria_*` a `350_auditoria_*`.
Os programas de várias bibliotecas são diretórios com `main.dart`.

Os achados se dividem em três grupos:

- **Grupo A**: defeitos que essas etapas introduziram. Estão consertados nesta
  correção, item por item abaixo.
- **Grupo B**: defeitos anteriores a elas, que aparecem com todos os
  interruptores desligados. Ficam para a próxima correção.
- **Grupo C**: o resultado é o mesmo do DDC. É semântica web e fica
  registrado, não consertado.

#### Grupo A: o que foi consertado

**a01: membro herdado de uma classe fora da hierarquia**
(`accessor_inline::single_target`).

- *Defeito.* A prova de alvo único só recusava declarantes do nome que fossem
  subtipos da classe estática do receptor. Em `class D extends Base implements C`,
  `D` está abaixo de `C`, mas recebe `x`, `y=` e `hook` de `Base`, que não
  está. O corpo de `C` era escrito no lugar e `D` respondia como `C`.
- *Condição agora.* Toda classe `k` abaixo da classe estática do receptor
  (inclusive ela) precisa chegar ao `owner` pela cadeia de superclasses antes
  de qualquer outra declaração concreta do nome. Declarações abstratas não
  contam, porque não dão implementação. A cadeia só percorre superclasses
  porque um mixin que declare o nome já recusa a prova antes, como recusam um
  declarante abaixo do receptor e uma classe com `noSuchMethod` próprio abaixo
  dele.
- *Por que basta.* A implementação que uma instância de `k` usa é a primeira
  declaração concreta na sua cadeia de superclasses e mixins. Se essa
  declaração é a do `owner` para toda `k` abaixo do receptor, todo objeto que
  o tipo estático admite responde com o corpo do `owner`.
- *Primeira versão, descartada.* Ela recusava sempre que algum `k` tivesse o
  declarante entre todos os seus supertipos. Assim, a declaração abstrata de
  `destroyed` em `ViewRef` desligava o inline de `View.destroyed` em todas as
  views do ngx_next. A caminhada pela cadeia deixa o diagnóstico idêntico ao
  HEAD.
- *Caso.* `301_auditoria_a01_inherited_from_unrelated.dart`, com getter de
  cadeia, getter de operação, *setter* de cadeia, *setter* de campo próprio e
  método vazio. Cada um é herdado tanto de um getter quanto de um campo de uma
  classe sem relação com `C`.

**a04: *setter* com parâmetro covariante** (`accessor_inline::inline_setter`).

- *Defeito.* Um *setter* `set y(T a)` de `C<T>` tem o parâmetro covariante pela
  classe. Chamado por `C<num>` sobre um `C<int>` com um `double`, ele precisa
  lançar `TypeError`. A forma inlinada escrevia o campo direto e o teste
  sumia, tanto quando o campo escrito era mais largo (`Object?`) quanto quando
  era privado.
- *Condição agora.* Não se inlina *setter* cujo parâmetro é checado
  (`own_sdk::setter_param_checked`): covariante pela classe, declarado
  `covariant`, ou que sobrescreve um *setter* covariante.
- *Caso.* `304_auditoria_a04_generic_setter_covariance.dart`.

**a12: texto do marcador de campo de `this`**
(`accessor_inline::this_field_read` e `finish_this_fields`).

- *Defeito.* A leitura içada de um campo de `this` era escrita como o marcador
  `t$hf<i>_` e trocada depois, por busca no texto do método. Se um inline
  desistia no meio (depois de já ter escrito o marcador), qualquer outro texto
  igual ao marcador virava `this.campo`: uma *string*, uma propriedade chamada
  `t$hf0_`, ou um local cujo nome JS contém o marcador.
- *Condição agora.* O marcador é `\u{1}<i>\u{1}`. Um caractere de controle não
  aparece em nome nenhum, e o emissor o escreve escapado em todo literal de
  *string*, inclusive nas *strings* cruas. A busca só encontra marcadores. O
  nome `t$hf<i>_` só existe depois da troca, como nome do `const` içado.
- *Casos.* `311_auditoria_a12_placeholder_text.dart`: *strings*, propriedade,
  local, parâmetro e local não usado chamados `t$hf0_`, e *strings* com o
  próprio caractere de controle, tanto escapado quanto cru no fonte. Para que
  o marcador não crie temporários, `expr::is_simple` e `is_pure_operand` o
  tratam como nome.

**b01 a b05: valores de enum criados de antemão** (`module.rs`, a etapa
219d5614).

- *Defeito.* Os valores eram criados de antemão, antes do `defineLazy` dos
  estáticos da classe, quando o valor era escrito sem argumentos com o
  construtor sem nome. Mas o construtor podia executar código do programa:
  inicializadores de campo, lista de inicialização, valores padrão, `assert`.
  Esse código podia ler o que ainda não existia: um enum declarado depois, um
  `static const` da própria classe, uma classe declarada depois, ou uma
  biblioteca do ciclo de importação.
- *Condição agora.* Exige também `enum_construction_runs_no_code`:
  - nenhum campo de instância;
  - nenhum mixin;
  - só o construtor implícito ou `const E();` sem parâmetros, sem lista de
    inicialização, sem redirecionamento e com corpo vazio.

  O construtor de `_Enum` só guarda o índice e o nome. Então criar o valor
  antes não lê nada do programa, e o resultado é o mesmo que criar sob
  demanda. Os demais enums voltam aos getters preguiçosos.
- *Casos.* `314` a `318_auditoria_b0*` (o b04 com duas bibliotecas em ciclo).
  Também `302_auditoria_a02_enum_inherits_index.dart`, `319` (enum em
  biblioteca adiada) e `320` (inicialização de estáticos), que já passavam e
  ficam como regressão.

**b13: `add` virando `push` em lista provada** (`call.rs`).

- *Defeito.* `JSArray.add` devolve `void` (impresso como `null`). Já
  `Array.prototype.push` devolve o novo comprimento. Uma *arrow* `void` cujo
  corpo é `xs.add(v)`, chamada dinamicamente, mostrava o número.
- *Condição agora.* A chamada vira `(void xs.push(v))`. Em posição de
  instrução, o compressor tira o `void`, e o diagnóstico só muda em
  `return this.kt.push(node)`, que vira `this.kt.push(node)`.
- *Caso.* `326_auditoria_b13_proven_push_return.dart`.

**c01: o corpo inlinado lê um nome que executa código** (`call_inline.rs`,
`reads_after_call`).

- *Defeito.* Só uma chamada contava como efeito entre os argumentos e a leitura
  no corpo. Um nome de topo que é getter, ou um `final` de topo com
  inicializador preguiçoso, executa código que pode mudar o campo ou a
  variável passada como argumento. Mesmo assim, o argumento era lido no lugar
  depois desse código.
- *Condição agora.* Todo identificador do corpo que não é parâmetro conta como
  chamada, a menos que seja uma variável `const`
  (`call_inline::const_variable`). Assim, os argumentos lidos depois dele vão
  para temporários antes.
- *Caso.* `336_auditoria_c01_inline_body_getter_effect.dart`, que inclui um
  local de quem chama com o mesmo nome do nome de topo que o corpo lê.
- *Complemento (JS251).* O nome que o corpo chama também é lido, e antes dos
  argumentos: em `pick(v)`, com `pick` um getter, `v` vai para um temporário. O
  nome de uma função, classe ou tipo de extensão continua sem rodar nada. Caso
  `1010_callee_read_before_the_arguments_of_an_inlined_call.dart`.

**c02: *cast* implícito no corpo inlinado** (`call_inline.rs`,
`inline_top_level_call`).

- *Defeito.* Com parâmetros `dynamic`, o corpo tem *casts* implícitos
  (`return x;` para `bool`, `if (x)`, `!x`, `x && y`). A função os faz; a
  expressão escrita no lugar não fazia.
- *Condição agora.* Cada condição precisa ter tipo estático subtipo de `bool`, e
  o resultado subtipo do tipo de retorno, nenhum dos dois `dynamic`. Fora
  disso, a chamada fica.
- *Caso.* `337_auditoria_c02_inline_dynamic_param_return.dart`.

**O que a auditoria conferiu e não quebrou.** Os outros programas do grupo A
passaram já no HEAD e ficam como regressão:

- leitura de `late` com inicializador (a03);
- içamento durante a construção (a06);
- *overrides* em outra biblioteca e em biblioteca adiada (a07 e a13);
- ordem de avaliação (a08);
- formas de membro (a10);
- escritas por `dynamic` (a11);
- mixins de outra biblioteca (a14);
- tipos do `tbind` (b09);
- `identical` genérico anulável (b11);
- listas provadas:
  - estáticos preguiçosos (b18);
  - formas locais (b22);
  - receptor de outra biblioteca (b23);
  - remendos do `JSArray` (b26);
- escritas indiretas de campo (b24);
- argumentos sem uso com efeito no inline (c03);
- os demais `c*`.

#### Grupo C: semântica web, igual ao DDC

Nestes casos, a saída de produção é a mesma do DDC. Eles ficam no corpus com o
cabeçalho `// diverge-ddc:`, que compara com o DDC em vez da VM:

- **b08** (`321`): igualdade de tear-offs genéricos instanciados (`gbind`).
- **b10** (`323`): *extension type* sobre `int?`, e buracos `undefined` usados
  como chave.
- **b12** (`325`): `identical` de NaN, de `0.0` contra `-0.0`, de `1` contra
  `1.0` e de *strings* montadas segue o `===` do JavaScript.
- **b14** (`327`): o `for` sobre lista não lança
  `ConcurrentModificationError`. Desde §16.32 isso só vale no
  desenvolvimento, que segue o DDC. A produção segue o dart2js e lança (`//
  prod-follows-vm:`).
- **b20** (`331`): buracos de lista leem `undefined`.

O **b25** (um parâmetro nomeado com nome de membro de `Object.prototype`
numa chamada dinâmica) quebra o programa também no DDC. Mesmo assim, foi
tratado como defeito e consertado (abaixo).

#### Grupo B e b25: consertados na segunda correção

Esses defeitos são anteriores às etapas 16.2 a 16.9: aparecem com todos os
interruptores desligados. Os casos entram no corpus como `351` a `355`.

**a05: membro privado de outra biblioteca com o mesmo nome de um privado
próprio** (`ctx::find_unimplemented_abstract` e `has_concrete_member`).

- *Defeito.* `class Other implements C`, numa biblioteca diferente da de `C`,
  não pode implementar os privados de `C`. Uma chamada a `c._x` sobre `Other`
  precisa lançar `NoSuchMethodError`, e para isso a classe recebe um
  *thrower* sob a chave privada da biblioteca de `C`. Mas a busca da
  implementação concreta comparava só o texto do nome. Quando `Other`
  declarava o seu próprio `_x`, que é outro membro, o *thrower* não era
  escrito, e `c._x` lia `undefined`.
- *Condição agora.* Um nome privado só é implementado por uma declaração da
  mesma biblioteca do membro abstrato. Na lista de membros não implementados,
  dois privados de mesmo nome e bibliotecas diferentes são dois membros.
- *Caso.* `351_auditoria_a05_private_other_library/`, com uma classe sem os
  privados, uma com privados de mesmo nome na outra biblioteca e uma com
  `noSuchMethod` (a VM lança `NoSuchMethodError` também aí, porque o
  `noSuchMethod` não vê privados de outra biblioteca).

**a15 e c12: campo sobrescrito por um mixin aplicado abaixo**
(`own_sdk::field_virtuality` e `module::overridden_in_library`).

- *Defeito.* Um campo vira propriedade simples do objeto (lida no lugar,
  içada, provada `JSArray`, guardada pela identidade) quando nada o
  sobrescreve. O mapa de sobrescritas juntava, para cada ancestral, só os
  membros próprios de cada classe descendente. Em `class D extends C with M`,
  os membros de `M` sobrescrevem os de `C`, mas não eram contados: a
  propriedade de `C` na instância escondia o getter de `M` no protótipo. Com
  um campo privado, o teste perguntava só se o declarante era subtipo de `C`,
  e o mixin não é. A falha aparecia também em desenvolvimento, e também com o
  mixin vindo de outra biblioteca e declarando só getters.
- *Condição agora.* Para cada classe, os membros que ela responde no lugar de
  um ancestral incluem os de todo mixin aplicado na sua cadeia. Contar um
  mixin aplicado acima do ancestral não muda nada, porque aí é o membro do
  ancestral que sobrescreve o do mixin, e ele já fica virtual por isso. Um
  privado da biblioteca declarado por um mixin aplicado a um subtipo de `C`
  conta como sobrescrita.
- *Casos.* `352_auditoria_a15_mixin_overrides_field.dart` (campo público e
  privado sobrescritos por mixin, `late` sobrescrito por `mixin … on C` com
  `super`) e `354_auditoria_c12_mixin_getter_override_cross_lib/` (mixin de
  outra biblioteca só com getters, lido por inline, guarda de identidade,
  lista provada e `late`).

**b17: `null` num parâmetro covariante de uma coleção do SDK**
(`own_sdk::covariance_checks`).

- *Defeito.* A checagem de entrada de um parâmetro covariante de método do SDK
  (`List.add`, `insert`, `[]=`, `Set.add`, `Map.[]=`) deixava passar `null`:
  `if (v != null) T._as(v)`. A justificativa era que a chamada tipada já
  provava a nulabilidade. Não prova: `List<Object?> l = <String>[];
  l.add(null)` é bem tipado e precisa lançar `TypeError`, como na VM e no
  DDC.
- *Condição agora.* A checagem usa o tipo declarado do *outline*, que guarda o
  `?` que o tipo do local podia ter perdido (`E Function()? orElse`). Ela é
  feita também para `null`. A forma antiga só fica se o *outline* não tiver o
  parâmetro. Em `-O4` essas checagens continuam omitidas, como no `dart2js`.
- *Caso.* `353_auditoria_b17_proven_generic_other_receiver.dart`, com `add`,
  `insert`, `[]=`, `addAll`, `Set.add` e `Map.[]=` recebendo `null`, e
  `contains`, `remove` e a leitura do mapa, que aceitam `Object?`, mais uma
  lista de `String?`, que aceita.

**b25: parâmetro nomeado com nome de membro de `Object.prototype` numa
chamada dinâmica** (`sdk_patches.rs` em produção e `lib.rs::patch_dart_sdk`
em desenvolvimento).

- *Defeito.* Os nomeados de uma chamada dinâmica são checados contra dois
  objetos `{}` indexados pelo nome. Com um parâmetro chamado `toString`,
  `constructor` ou `hasOwnProperty`, `o[nome]` achava a função do protótipo
  no lugar do tipo, e uma propriedade própria `hasOwnProperty` escondia o
  método. O programa morria com `TypeError`. O DDC quebra do mesmo jeito.
- *Condição agora.* Os dois objetos são criados com `Object.create(null)`.
  Assim, `nome in o` e `o[nome]` só veem os parâmetros (e um nome
  `__proto__` vira propriedade própria). Os argumentos da chamada são
  consultados por `Object.prototype.hasOwnProperty.call`. A correção vale
  para os dois perfis.
- *Caso.* `355_auditoria_b25_named_prologue.dart`, com os sete nomes de
  `Object.prototype` em chamadas estáticas, dinâmicas e por
  `Function.apply`, além de ordem de avaliação, padrões constantes,
  `noSuchMethod`, `super` e fábricas redirecionadas.

**Execução.** A saída do diagnóstico sem *mangle* só muda nas duas linhas do
`Object.create(null)`, fora do caminho medido. O diagnóstico vai de 327.825
para 327.859 bytes.

O `field_writes` e a leitura rápida de `late` (o trabalho seguinte a 16.9)
não estão nesta correção. Eles só entram consertados contra os casos de
escrita por interface, *setter* dinâmico, cadeia de *setters*, parâmetro de
*setter* estreito e `for (campo in …)`.

#### Resultado

**Auditoria.** A produção passou de 26/55 (binário de trabalho) para 45/55, e
o desenvolvimento ficou em 48/55. As falhas que restavam eram exatamente os
grupos B e C mais o b25. Depois da segunda correção, só falham os cinco casos
do grupo C, que são comparados com o DDC no corpus.

**Diagnóstico** (mediana de 3 rodadas em µs, HEAD contra esta correção, cada
caso em três séries; `dart2js` entre parênteses). A saída sem *mangle* difere
do HEAD só na linha do `push`. A diferença fica no ruído, e detectar na tabela
foi repetido em ordem invertida.

| caso | HEAD | esta correção | dart2js |
|---|---:|---:|---:|
| detectar nas linhas | 39–40 | 38,5–40,5 | 19,5–21 |
| selecionar linha | 40,5–41,5 | 40–41 | 20 |
| trocar linhas | 43–44 | 43–44 | 23,5–25 |
| remover linha | 128–131 | 129–132 | 73–75 |
| detectar na tabela | 252–262 | 252–272 | 164–166 |
| atualizar a árvore | 435–445 | 427,5–447,5 | 272,5–277,5 |
| criar a árvore | 3370–3430 | 3360–3410 | 2550–2590 |

**Tamanho.** O diagnóstico vai de 327.832 para 327.825 bytes.

### 16.11 Sexta etapa: campos de lista provados pelas escritas e a leitura rápida de `late`

Esta etapa segue a regra de 16.10. Cada transformação traz um argumento
escrito e casos adversariais no corpus, e o ganho de tempo só conta depois
disso.

**1. Campo de lista não final provado `JSArray`** (`emit_js/src/field_writes.rs`
e `proven_array.rs`).

- *O que faz.* Um campo de instância não final, lido de `this`, passa a ser
  tratado como lista provada (`push`, `length` e índice direto, §16.5) quando
  duas condições valem. Primeiro, o campo é simples (`plain_field`): não é
  `late`, não é sobrescrito nem sobrescreve, não é de mixin e não é
  covariante. Segundo, todo valor que o programa guarda nele é um literal de
  lista novo sem argumentos de tipo, ou `null`.
- *A prova é pelo nome.* Uma passada sobre todas as unidades, as do SDK
  inclusive, junta todo nome escrito em algum lugar com um valor que não é
  literal novo nem `null`, não importa a que a escrita resolva. Um campo só é
  escrito pelo nome. As formas de escrita são:
  - atribuição (`x = e`, `o.x = e`, `o?.x = e`, cascata, `super.x = e`,
    `x ??= e` e as compostas);
  - incremento;
  - variável de `for (x in …)`, em instrução e em elemento de coleção;
  - parâmetro de campo (`this.x`) e lista de inicialização de construtor;
  - o inicializador da própria declaração.

  Um *setter* (explícito, de interface, de extensão, alcançado por `dynamic`
  ou por `noSuchMethod`) também é escrito pelo nome. O que o corpo dele
  guarda é escrito pelo nome do campo guardado. Por isso não é preciso seguir
  *setters*, e as cadeias, o parâmetro mais estreito e o encaminhamento ficam
  cobertos sem caso especial.
- *Casos excluídos e cuidados.*
  - Um nome privado só é o mesmo membro dentro da sua biblioteca, então a
    chave é (biblioteca, nome).
  - Uma atribuição por padrão (`(a, b) = e`) só atribui locais.
  - Um local ou parâmetro com o nome do campo não conta, porque a resolução
    diz que é local.
  - Uma lista vinda do SDK (`List.of`, `toList`, `sublist`, `List.filled`,
    `List.unmodifiable`, `const []`) não é literal novo e mantém o caminho
    geral, assim como um literal com argumentos de tipo (`<int>[]` num campo
    `List<num>` reifica outro tipo).
  - O JavaScript também escreve um campo, pelo *setter* que um envoltório de
    `createJSInteropWrapper`, `createDartExport` ou `createStaticInteropMock`
    exporta. Cada *setter* exportado conta como uma escrita do nome, com valor
    desconhecido (JS346). Uma escrita direta do JavaScript na propriedade
    renomeada do objeto Dart não faz parte da semântica Dart e não é
    considerada.
- *Por que basta.* Se nenhum nome igual ao do campo recebe outra coisa, o
  campo só contém o que o inicializador e essas escritas guardam: um
  `JSArray` crescível com o tipo do contexto, ou `null`. A leitura de `this`
  num método da classe é sempre de uma instância da classe ou de uma
  subclasse, porque o campo não é de mixin. Como o campo é simples, nenhuma
  subclasse troca o membro.
- *Casos.*
  - `300_campos_lista_e_late.dart`;
  - `356_escritas_de_campo_pelo_nome.dart`: cada campo tem uma escrita que
    não é literal novo, feita por uma forma diferente (`List.filled`,
    `toList`, `List.of`, `List.unmodifiable(sublist)`, literal tipado,
    `const`, cascata com `List.generate`, *setter* de extensão,
    `for (campo in …)` em coleção e `super.campo =`). Um campo com um local
    de mesmo nome continua provado;
  - os da auditoria: `328` (*setter* de interface), `329` (`for`-in), `334`
    (escritas indiretas), `340` a `344` (c05 a c09: por interface,
    encaminhamento dinâmico, cadeias de *setter*, parâmetro estreito,
    variável de laço), `347` (subclasses de outra biblioteca) e `350`
    (implementação por getter e por `noSuchMethod`).
- *Junto.* Um `final` local sem tipo declarado, inicializado por uma leitura
  já provada, também é array (`final views = containers[i].views;`), e a
  promoção de tipo de um local preserva a prova (`declare_promoted`).

**2. Leitura rápida de `late`** (`accessor_inline::late_field_read`).
Fica **desligada por padrão**, e `DARTFORGE_JSPROD_LATE_READ=1` liga (veja
"Tamanho" abaixo). A leitura direta com `late:trust` tem interruptor próprio
(`DARTFORGE_JSPROD_LATE_TRUST=0` desliga) e fica ligada.

- *O que faz.* A leitura `recv.x` de um campo `late` vira
  `(recv[store] ?? recv.x)`: o armazenamento é lido direto e o getter só roda
  enquanto ele está vazio.
- *Condições.*
  - O tipo declarado do campo não é potencialmente anulável (exclui `T?` e
    também `T`, que com `C<int?>` pode guardar `null`). Assim, `null` no
    armazenamento só quer dizer "ainda não iniciado".
  - O campo não é virtual: nada o sobrescreve, mixins aplicados abaixo
    inclusive (16.10, a15).
  - O receptor é um nome simples, porque é lido duas vezes.
  - O campo é de uma classe do programa.
  - O privado `late` sem inicializador, guardado pelo `dart.lateField`, fica
    de fora.
- *Por que basta.* Antes da primeira escrita ou leitura, o armazenamento é
  `null` (ou não existe), e o getter roda: inicializa uma vez ou lança
  `LateError`, como antes. Depois disso, o armazenamento tem o valor, que não
  é `null` pelo tipo, e o getter devolveria exatamente esse valor. Um objeto
  que só implementa a classe (`implements`) não tem o armazenamento: a
  leitura dá `undefined` e o getter dele responde. A chave do armazenamento é
  privada da biblioteca e não colide.
- *Com `@pragma('dart2js:late:trust')`* (e sem `late:check`), quando o campo
  não tem inicializador, a leitura é só `recv[store]`, como no `dart2js`. Isso
  vale com receptor `this`, ou com um receptor cuja classe só alcança essa
  declaração (`single_target`, que recusa implementações e
  `noSuchMethod`). Ler o campo sem iniciá-lo é comportamento indefinido pelo
  contrato do pragma. Um campo com inicializador mantém o getter, que o
  executa.
- *Casos.* `300_campos_lista_e_late.dart` cobre:
  - `Caixa<int?>` com `late T x = null` lido duas vezes;
  - inicializador com efeito contado (`late T y = efeito() as T`,
    `late int z = efeitos++ …`, `late final Object? w`), em que cada efeito
    acontece uma vez;
  - escrita antes da leitura;
  - o mixin `Troca`.

  Também `303` e `345` (a03 e c10: `late:trust` com inicializador e com
  `super`), `308` (a09: campos `late` em várias bibliotecas), `346` (c11:
  tipos parecidos com anuláveis) e `352` (a15: `late` sobrescrito por mixin
  com `super`).

**Tamanho da leitura rápida de `late` e por que ela fica desligada.** Cada
leitura de um campo `late` repete o armazenamento e o getter
(`(t.X ?? t.scheduler)`), e as views geradas leem campos `late` em muitos
lugares. No synth1000, ligada, o gzip total vai de 855.443 para 893.753
bytes (+38,3 kB, +4,5%), e o arquivo inicial de 489.494 para 512.135 bytes.
Desligada, o tamanho fica igual ao do HEAD. Ligada, ela ganha de 10% a 13%
nas operações de linha do diagnóstico (detectar nas linhas: 36 → 31,5 µs;
remover: 121 → 110 µs) e cerca de 6% em detectar na tabela (244 → 229 µs).
A regra para religá-la por padrão:

- o ganho se mantém;
- o synth1000 não cresce mais de cerca de 1% em gzip;
- a carga a frio não piora além do ruído.

A próxima tentativa é uma forma compacta (ler uma vez por corpo de método, ou
só nos caminhos quentes). O corpus inteiro também passa com
`DARTFORGE_JSPROD_LATE_READ=1` (356/356 em desenvolvimento e em produção).

**Números** (HEAD f9179631 contra esta etapa, no padrão: `field_writes` e
`late:trust` ligados, leitura rápida de `late` desligada; diagnóstico em µs,
mediana de 3 rodadas, três séries; `dart2js` entre parênteses):

| caso | HEAD | esta etapa | dart2js |
|---|---:|---:|---:|
| detectar nas linhas | 39,5–41,5 | 36 | 19,5–20,5 |
| selecionar linha | 41–42 | 35,5–36,5 | 20–20,5 |
| trocar linhas | 43–44 | 39,5–40,5 | 23,5–24,5 |
| remover linha | 129–130 | 119–121 | 72–76 |
| detectar na tabela | 256–262 | 236–240 | 164–168 |
| atualizar a árvore | 440–447,5 | 437,5–447,5 | 280–285 |
| criar a árvore | 3390–3420 | 3340–3440 | 2610–2630 |

- **Suíte** (ms, mediana de 3): igual ao HEAD em todas as operações (criar
  10k 33,6 → 33,2, tabela grande criar 6,4 → 6,3; o resto, idêntico).
- **Carga a frio** (primeiro quadro, 15 cargas):
  - showcase: 218,8 → 222,2 ms;
  - synth100: 263,3 → 263,0 ms;
  - synth1000: 517,2 → 505,1 ms.

  O trecho "main.dart.js até o render" fica igual (27,3; 60,6 → 60,1;
  280,3 → 280,0 ms), então as diferenças do primeiro quadro são ruído de
  carga.
- **Tamanho** (gzip total, kB): showcase 133,5 → 133,6, forms 152,7, router
  175,3 → 175,4, extras 167,0 → 167,1, synth100 182,7, synth1000
  853,8 → 853,5. O diagnóstico vai de 327.859 para 327.905 bytes.

### 16.12 Forma compacta de `late` sob `late:trust`: propriedade simples (desligada; religada em 16.19)

Esta etapa tentou a forma compacta pedida em 16.11 e segue a regra de 16.10.
O resultado é correto e menor, mas fica **desligado por padrão**: as
operações de linha do diagnóstico pioram de 2% a 3%, e a regra para religar
não admite piora de execução além do ruído. `DARTFORGE_JSPROD_LATE_PLAIN=1`
liga (`module.rs`, `trusted_plain_late`). Desligada, a saída é idêntica à do
HEAD 9d034cb2: o diagnóstico sai byte a byte igual, e o synth1000 tem o mesmo
tamanho (855.096 bytes de gzip total).

**Por que esta forma.** As views geradas do ngx põem
`@pragma('dart2js:late:trust')` na diretiva `library` e declaram muitos
`late final _x;` privados sem inicializador. Até aqui só o pragma do próprio
campo contava. Então esses campos passavam pelo acessor compartilhado
`dart.lateFields`: um par `get`/`set` no protótipo, com o armazenamento sob um
símbolo, e a verificação de "não iniciado" e de "já atribuído". O `dart2js`
lê o pragma também na classe e na biblioteca, e com ele não sobra
verificação nenhuma. O que resta do campo é o armazenamento, e uma
propriedade simples do objeto basta. As três ideias de 16.11 ficam cobertas
por esta forma: a leitura já é uma só carga de propriedade, em qualquer
lugar, sem getter por campo.

**O que faz.** Com a opção ligada, um campo que cumpre as condições abaixo
vira uma propriedade simples:

- sem par `get`/`set`;
- sem entrada no `dart.lateFields`;
- sem `= null` no construtor: a propriedade nasce na primeira escrita;
- `super._x` também lê e escreve a propriedade (`expr.rs`,
  `super_field_storage`).

**Condições** (todas exigidas):

1. Perfil de produção, com o SDK próprio.
2. O campo está sob `late:trust`, decidido pelo nível mais próximo: o campo,
   depois a classe, depois a biblioteca. Um `late:check` no mesmo nível ou
   num nível mais próximo vence (`checks.rs`, `late_trusted_in_scope`). Só
   esta forma lê a classe e a biblioteca. A leitura de 16.11
   (`late_trusted`) continua só com o pragma do campo, e por isso a saída
   padrão não muda.
3. O campo é `late`, de instância, privado e sem inicializador.
4. A classe é uma classe comum do programa: não é do SDK, não é mixin nem
   aplicada como mixin, e não é nativa. O nome também não é membro de um
   supertipo nativo.
5. O campo não é virtual (`private_field_is_virtual`):
   - não sobrescreve um membro herdado;
   - nenhuma classe da biblioteca o sobrescreve ou o implementa (por getter,
     por campo ou por encaminhador de `noSuchMethod`);
   - não há conflito com `noSuchMethod`.

**Por que é correta.** Pelo contrato do pragma, que o `dart2js` segue, ler um
campo confiado antes de escrevê-lo é comportamento indefinido, e a segunda
escrita de um `late final` não é detectada. Isso foi conferido no `dart2js`
com O1, O2 e O4, num programa com o pragma na biblioteca: a leitura não
iniciada devolve o sentinela e a segunda escrita é aceita. Num programa sem comportamento
indefinido, o único comportamento observável que sobra é este: a leitura
devolve o último valor escrito. Uma propriedade JS própria dá exatamente
isso, e as condições garantem que toda leitura e escrita alcança essa
propriedade:

- O nome é privado. Só a própria biblioteca o escreve ou lê, e a condição 5
  olha a biblioteca inteira. Toda instância que responde a `o._x` com esse
  membro é da classe ou de uma subclasse que não o troca, então `o._x` é a
  propriedade.
- Um implementador da biblioteca (getter ou `noSuchMethod`) faria o campo
  virtual, e o campo fica com os acessores. Com o acesso dinâmico do JS isso
  daria certo de qualquer jeito, mas a exclusão é conservadora.
- Num `late T? x`, o `null` escrito é lido como `null`. A marca
  `#isSet` só servia para distinguir "não iniciado", e isso agora é
  indefinido.
- Um campo com inicializador fica de fora, porque o inicializador tem de
  rodar uma vez, na primeira leitura. O mixin também fica de fora, porque o
  campo é copiado em cada aplicação.

**Casos excluídos e comportamento indefinido.** A leitura antes da escrita dá
`undefined` (o `dart2js` dá o sentinela), e a segunda escrita de `late final`
sobrescreve (o `dart2js` também). O corpus não testa esses dois casos, porque
a VM lança `LateError` neles e o pragma os declara indefinidos.

**Casos** (`corpus/js/357_late_trust_de_biblioteca_e_classe/`; a VM, o
desenvolvimento e a produção dão o mesmo, com a opção ligada e desligada, e
também com `DARTFORGE_JSPROD_LATE_READ=1`):

- Biblioteca com `late:trust` na diretiva. A classe com a forma de uma view
  tem `late final` escrito uma vez, `late int` reatribuído, `late String?`
  com `null` e um `late` com inicializador contado, que roda uma vez.
- Subclasse da mesma biblioteca que sobrescreve o campo privado com um
  getter: o campo fica com acessores, e o setter herdado escreve o
  armazenamento da base.
- Campo que sobrescreve campo, com `super._x`.
- `super._a` de um campo que ninguém sobrescreve (a propriedade simples).
- Implementação na mesma biblioteca por getter e por `noSuchMethod`.
- `late:check` no campo e `late:check` na classe vencendo o pragma da
  biblioteca: a leitura não iniciada e a segunda escrita de `late final`
  lançam, como na VM.
- Campo de mixin, e `late` público lido de outro objeto.
- Na biblioteca principal, sem pragma: uma classe com `late:trust` na classe
  (vira propriedade) e uma classe sem pragma (as verificações ficam e
  lançam).

Os outros 15 casos de `late` do corpus também passam com a opção ligada.

**Números** (diagnóstico em µs; mediana de rodadas intercaladas, de 6 a 12
amostras por variante; HEAD = 9d034cb2):

| caso | HEAD | ligada | diferença |
|---|---:|---:|---:|
| detectar nas linhas | 36–36,25 | 36,75–37,25 | +1,4% a +3% |
| selecionar linha | 37 | 37 | igual |
| trocar linhas | 39,25 | 39,75 | +1,3% |
| remover linha | 120 | 122,5–124 | +2% a +3% |
| detectar na tabela | 241 | 239 | igual |
| atualizar a árvore | 446 | 406 | −9% |
| criar a árvore | 3430 | 3160 | −8% |

- **Tamanho do synth1000** (gzip): total de 855.096 para 814.397 bytes
  (−4,8%); arquivo inicial de 489.501 para 461.806 bytes (−5,7%).
- **Variantes descartadas:**
  - com `= null` no construtor: total 826.783 bytes, e as linhas pioram mais
    (remover 124,5; detectar na tabela 249);
  - incluindo os campos públicos não virtuais: total 814.708 bytes, com
    detectar nas linhas em +5%.
- A suíte e a carga a frio não foram medidas, porque a opção ficou desligada
  e a saída padrão é idêntica à do HEAD.

**O que se sabe da piora nas linhas.** Uma edição à mão do JS da opção ligada
devolveu o `dart$$lateFields` só às duas classes da linha (a view da tabela e
a `For0`). Com isso, remover e detectar voltaram aos números do HEAD. Devolver
só à view da tabela não mudou nada, e devolver só à `For0` bastou para
detectar. A atualização da linha sem mudança, porém, não lê nenhum desses
três campos (`_e1`, `_t5` e `_t10`). Ela só lê os `_b*` do construtor e
`v$item`. Também foi conferido:

- os objetos da linha estão em modo rápido e com o mesmo mapa
  (`%HasFastProperties` e `%HaveSameMap`, com `--allow-natives-syntax`);
- trocar os nomes curtos das três propriedades por nomes únicos não muda o
  tempo, então não é colisão de nome com métodos de outras classes.

A diferença entre as duas formas é só a chave da propriedade criada depois
do construtor: um símbolo, escrito pelo setter compartilhado, contra um nome,
escrito direto. A causa não foi encontrada. A próxima tentativa precisa
explicar esse efeito antes de propor religar.

### 16.13 `late` definido por todo construtor antes de o objeto ser visto

Esta etapa é a prova de escrita única do `late final` e segue a regra de
16.10. Fica **ligada por padrão**; `DARTFORGE_JSPROD_LATE_ONCE=0` desliga
(`emit_js/src/late_once.rs`). O campo provado vira uma propriedade comum, como
um campo que não é `late`, com `= null` no construtor
(`module.rs`, `plain_late`). Diferente de 16.12, não depende de pragma: as
duas verificações são retiradas porque a prova mostra que elas não podem
falhar.

**O que se prova.** Um campo `late` sem inicializador tem duas verificações:
a leitura lança `LateError` enquanto ele não foi escrito, e, se for
`final`, a segunda escrita também lança. Nenhuma das duas pode falhar
quando valem as quatro condições abaixo.

**Condições** (para um campo `x` da classe `C`):

1. Todo construtor generativo de `C` que não redireciona escreve `x`
   exatamente uma vez, de um destes jeitos:
   - na lista de inicialização;
   - por um parâmetro de campo (`this.x`);
   - por uma instrução `x = e;` ou `this.x = e;` no nível de cima do corpo.

   Uma escrita dentro de `if`, laço, `try` ou bloco aninhado não conta. A
   escrita tem de ser `=` simples: `x ??= e` e `x += e` leem antes de
   escrever. Nenhuma instrução antes da escrita pode ter `return` do
   construtor (`returns_before`), que terminaria a construção sem a escrita
   e entregaria o objeto a quem o criou. Um `return` de fecho ou de função
   local não conta. Um `break` ou `continue` antes da escrita só alcança uma
   instrução que o contém, que também está antes da escrita, e então o
   controle ainda chega à escrita. Um `throw` perde o objeto. Um
   construtor que não escreve `x` (inclusive o implícito, quando a classe
   não declara nenhum) recusa a prova. Os construtores *factory* e os que
   redirecionam ficam de fora, porque terminam num generativo de `C`.
2. Nada do que roda antes dessa escrita alcança o objeto. Isso vale para as
   instruções do corpo antes dela, para o valor `e` e para os construtores
   de todas as superclasses, que rodam antes do corpo (`keeps_this`). Nesses
   trechos não pode aparecer `this`, nem `super`, nem acesso implícito a
   membro de instância (método, getter, setter, *tear-off*, membro de
   extensão), nem um identificador sem resolução com nome de membro. Fechos
   e funções locais estão dentro do trecho, então um fecho que capturaria
   `this` também recusa. A exceção é o acesso simples a um campo não
   virtual, que não roda código do programa: uma escrita `y = e` (o valor é
   verificado como o resto) ou a leitura de um campo que não é `late` (a de
   um `late` pode rodar o inicializador). A lista de inicialização não pode
   mencionar `this` pela linguagem. Uma superclasse do SDK que não seja
   `Object` recusa. Uma aplicação de mixin não roda código próprio.
3. Para um `late final`, essas escritas são as únicas escritas do nome no
   programa inteiro, o SDK incluído. A contagem é pelo nome (o privado, na
   sua biblioteca) e reaproveita a passada de `field_writes` (§16.11),
   agora também contando os locais de escrita de qualquer operador e os
   *setters* que um envoltório exporta ao JavaScript (JS346). Um
   `late` que não é `final` pode ter outras escritas: elas só trocam o
   valor.
4. O campo não é virtual: nada o sobrescreve, ele não sobrescreve nada e não
   é covariante (`non_virtual_field` para o público e
   `private_field_is_virtual` para o privado). A classe é uma classe comum
   do programa: não é mixin nem usada como mixin, não é nativa e não é do
   SDK.

**Por que é correta.**

- Até a escrita, o objeto só existe para os construtores que estão rodando.
  Pela condição 2 eles não o deixam sair: nenhuma referência a ele existe
  fora dessas pilhas, então ninguém pode ler `x`. Isso inclui as
  superclasses, porque seus corpos rodam antes do corpo de `C`.
- Uma subclasse `D` de `C` chama um construtor de `C`, que escreve `x` antes
  de o corpo de `D` rodar. A lista de inicialização de `D` não vê `this`.
- A escrita acontece em toda construção (condição 1) e uma vez só
  (condições 1 e 3). Então não existe segunda escrita, e a verificação dela
  nunca dispararia.
- Se o construtor lança antes da escrita, o objeto se perde sem ter sido
  visto. Se lança depois, `x` já está escrito.
- Pela condição 4, nenhum acesso a `x` vira chamada de código (getter ou
  setter de subclasse, verificação de covariância).

**Casos excluídos.** Não se segue nada entre procedimentos:

- um construtor que passa `this` adiante antes da escrita
  (`structure = FieldNodeStructure(this)` em `forms/signals/field/node.dart`)
  fica com as verificações, mesmo que o outro lado não leia o campo;
- o mesmo vale para um nome público escrito por qualquer outra classe ou
  pelo SDK, e para um campo genérico `T` (covariante).

**Casos** (`corpus/js/358_late_definido_no_construtor.dart`). Cada campo tem
nome próprio, para que só a condição atacada recuse a prova. A VM, o
desenvolvimento e a produção dão o mesmo.

- Provados: escrita no corpo (`late final`, `late` reescrito por método e
  `late final String?` com `null`), escrita depois de um laço com `break`, subclasse que só chama o construtor,
  campo simples escrito antes e superclasse sem `this`, lista de
  inicialização, parâmetro de campo, construtor redirecionado, campos
  simples lidos antes da escrita, e `this` saindo *depois* da escrita
  seguido de exceção (o objeto guardado tem o valor).
- Recusados, e o `LateError` acontece como na VM:
  - leitura por um método chamado do construtor antes da escrita;
  - escrita só num ramo de `if`;
  - segunda escrita num método e duas escritas no construtor;
  - fecho que escapa antes da escrita e é chamado;
  - superclasse cujo construtor chama um método que a subclasse sobrescreve
    e que lê o campo;
  - superclasse que põe `this` num global e o lê;
  - `this` guardado num global e exceção antes da escrita;
  - construtor nomeado sem escrita;
  - o campo lido no próprio valor;
  - `if (c) return;` antes da escrita. Este caso passava pela primeira
    versão da prova e dava `null` em vez de `LateError`; a regra do
    `return` veio dele;
  - escrita dentro de `try`/`finally` e de um bloco `{}` no nível de cima;
  - escritas compostas (`x ??= 1`, `x += 1`), antes de uma escrita simples
    ou sozinhas;
  - leitura de um campo que uma subclasse sobrescreve por getter (que lê o
    campo `late`);
  - leitura de um `late` cujo inicializador lê o campo;
  - um campo que guarda `this`;
  - um nome público escrito por outra classe;
  - o campo genérico `late final T`.

**Onde vale e números.** Nas apps do ngx a prova acerta poucos campos. A
maior parte dos `late final` do ngx é escrita em `createView` (as views
geradas, já cobertas por `late:trust`) ou passa `this` adiante no valor.
Gzip total em bytes, desligada → ligada:

| app | desligada | ligada |
|---|---:|---:|
| showcase | 133.597 | 133.580 |
| forms | 152.707 | 152.582 |
| router | 175.388 | 175.329 |
| extras | 167.201 | 167.109 |
| synth1000 | 855.096 | 855.077 |

Diagnóstico (µs, HEAD c63adc26 → ligada; mediana de 6 amostras intercaladas
por caso filtrado):

- detectar nas linhas: 36,25 → 35,25;
- remover: 120,5 → 120;
- trocar: 39,75 → 39,25.

Com todos os casos numa página só (9 amostras cada), todas as diferenças
ficam dentro de 1%, para os dois lados. Não há piora além do ruído.

- **Suíte** (ms, mediana de 3; HEAD → ligada; duas rodadas). As diferenças
  são de 0,1 ms, a resolução da suíte, e trocam de lado entre as rodadas:
  - criar 1k: 3,3 → 3,4 e 3,4 → 3,4;
  - criar 10k: 33,4 → 33,1 e 33,3 → 33,0;
  - acrescentar 1k: 3,8 → 4,0 e 3,9 → 3,9;
  - árvore criar: 3,4 → 3,4 e 3,5 → 3,4;
  - tabela grande criar: 6,2 → 6,3 e 6,3 → 6,4;
  - o resto é igual.
- **Carga a frio** (primeiro quadro, 15 cargas, duas rodadas):
  - showcase: 225,0 → 228,6 e 224,7 → 221,4 ms;
  - synth100: 267,7 → 264,7 e 265,1 → 264,5 ms;
  - synth1000: 512,4 → 517,6 e 513,5 → 507,4 ms.

  O trecho "main.dart.js até o render", que é o que o código muda, fica igual
  (27,5–27,6; 59,9–60,3; 279,1–280,7 ms). As diferenças do primeiro quadro
  são ruído de carga. Na primeira rodada a carga média da máquina subiu de
  2,2 para 4,8 durante a medição.

**Achado à parte.** Um campo Dart chamado `self` quebra a produção no Node
(`ReferenceError: self is not defined`). A renomeação de propriedades troca
o `self` de `globalThis.self = globalThis` no prólogo pelo nome curto do
campo. No navegador, `self` existe e não dá erro. É um defeito anterior a
esta etapa; o conserto, pela raiz e para todos os nomes do host, está em
`docs/JS-PRODUCAO-TAMANHO.md` §24 (caso `359`).

### 16.14 Segunda escrita de `late final` sob `late:trust` (setter simples)

Esta etapa começa a tarefa de criar a árvore (3.430 µs no dartforge contra
cerca de 2.600 µs no dart2js) e segue a regra de 16.10. Fica **ligada por
padrão** em produção; `DARTFORGE_JSPROD_LATE_TRUST=0` desliga
(`emit_js/src/module.rs`, `trusted_write`).

**Perfil antes.** No perfil da criação da árvore (diag legível,
`MANGLE=0 PROPS=0`), o setter dos campos `late final` privados,
definido por `dart.lateFields` com a verificação
`Object.prototype.hasOwnProperty.call(this, s)`, ficava com 44,0 ms de
tempo próprio (4,3% do JS). O dart2js não tem nada equivalente. Os campos
eram os das views geradas (`_e1`, `_t4`, `_c8`, `_cmp1`…), escritos uma vez
em `createView`, numa biblioteca marcada com
`@pragma('dart2js:late:trust')`.

**O que muda.** Um campo `late final` sem inicializador cuja decisão de
confiança é `late:trust` (no campo, senão na classe, senão na biblioteca,
pela mesma regra de 16.12: `late:check` vence `late:trust` no mesmo nível, e
o nível mais próximo vence) passa a ter, em produção, o setter de um `late`
que não é `final`: grava o valor, sem testar se já houve escrita. Vale nos
dois caminhos: os privados do `dart.lateFields` (vão do grupo dos finais para
o dos outros) e os públicos de `late_accessors`. A leitura continua a mesma
(lança `LateError` antes da escrita); só a segunda escrita deixa de ser
verificada.

**Por que é correta.** O contrato do pragma, como o dart2js o define
(a documentação de pragmas do dart2js, no SDK): sob `late:trust`, o compilador pode supor
que as verificações de `late` nunca falhariam, e um programa que as faria
falhar tem comportamento indefinido. O dart2js com `-O1`, `-O2` e `-O4`
aceita a segunda escrita de um `late final` confiado sem lançar (conferido
na etapa 16.12). Retirar a verificação da segunda escrita é, então, o mesmo
contrato e o mesmo resultado do dart2js. Condições:

1. produção (`ctx.production()`); o desenvolvimento segue o DDC e verifica
   sempre;
2. o campo é `late final` e não tem inicializador (com inicializador não há
   setter);
3. a decisão de confiança do campo é `late:trust`, pela ordem campo, classe,
   biblioteca, com `late:check` vencendo no mesmo nível;
4. nada muda na forma do campo: continua sendo um par get/set, então
   sobrescritas, `super`, mixins, campos genéricos e implementações por
   `noSuchMethod` funcionam como antes.

**Casos excluídos.** Sem pragma, ou com `late:check` no campo ou na classe,
a segunda escrita continua lançando. A escrita dupla de um campo confiado é
comportamento indefinido e por isso não entra no corpus (a VM lança, o
dart2js não).

**Casos** (`corpus/js/360_late_final_confiado_escrita`). A VM, o
desenvolvimento, a produção e o DDC dão o mesmo (conferido sem cache).

- Confiados, escritos uma vez e lidos várias vezes: privados e público numa
  biblioteca com o pragma, inclusive escrito de outra biblioteca; setter que
  sobrescreve o campo e chama `super.x = …`; campo de mixin; campo genérico
  `late final T` com `T = String?` recebendo `null`.
- Adversariais, que lançam `LateError` na segunda escrita (quebrariam se a
  confiança vazasse):
  - `late:check` no campo, privado e público, numa biblioteca confiada;
  - `late:check` na classe, campo público, numa biblioteca confiada;
  - `late:check` no campo de uma classe confiada numa biblioteca sem pragma;
  - biblioteca sem pragma, privado e público.

  Conferi na saída legível que os confiados ficaram sem `fieldAI` e os
  adversariais com ele.

**Números.** Diagnóstico, µs, mediana por rodada (três rodadas intercaladas,
HEAD 4ddeb8de → ligada; o dart2js para referência):

| operação | HEAD | ligada | dart2js |
|---|---:|---:|---:|
| árvore criar e destruir | 3.460–3.500 | 3.310–3.390 | 2.560–2.630 |
| árvore detectar | 262–270 | 262–270 | 198–204 |
| árvore atualizar | 425–435 | 418–428 | 270–288 |
| tabela criar e destruir | 7.025–7.175 | 6.600–6.725 | 5.425–5.500 |
| tabela detectar | 390–398 | 388–394 | 276–280 |
| tabela atualizar | 1.080–1.085 | 1.070–1.095 | 765–775 |
| linhas detectar | 49–50 | 49–59 | 39–43 |
| linhas remover | 191–211 | 190–192 | 146–154 |
| linhas selecionar | 55–61 | 55–60 | 42–46 |
| linhas trocar | 54 | 53–56 | 44–47 |

Criar a árvore cai cerca de 4% e criar a tabela cerca de 5%. O resto fica
dentro do ruído. Uma rodada só com a árvore (três pares intercalados) deu
3.480–3.560 → 3.330–3.390. Tamanho do diag: 327.882 → 327.857 bytes.

- **Suíte** (ms, mediana de 3; desligada → ligada; duas rodadas, a segunda
  em ordem invertida; o dart2js entre parênteses):
  - árvore criar: 3,4 → 3,2 e 3,4 → 3,2 (2,6);
  - tabela grande criar: 6,3 → 6,0 e 6,4 → 6,0 (5,0–5,2);
  - criar 10k: 32,8 → 31,7 e 33,3 → 32,7 (25,2–25,5);
  - acrescentar 1k: 4,0 → 3,8 e 3,9 → 3,8;
  - criar 1k: 3,4 → 3,3 e 3,4 → 3,4;
  - limpar 10k: 4,2 → 4,4 e 4,3 → 4,3; limpar 1k: 0,4 → 0,5 e 0,4 → 0,4
    (a resolução da suíte é 0,1 ms e as diferenças trocam de lado);
  - o resto é igual.
- **Carga a frio** ("main.dart.js até o render", que é o trecho que o
  código muda; 15 cargas, duas rodadas):
  - showcase: 30,7 → 31,0 e 31,1 → 31,2 ms;
  - synth100: 63,1 → 65,4 e 63,9 → 65,3 ms; repetido com 30 cargas de
    cada: 65,5 → 65,4 ms;
  - synth1000: 281,9 → 281,0 e 281,1 → 281,2 ms.

  O primeiro quadro variou de −12 a +21 ms entre as rodadas, para os dois
  lados, no trecho anterior ao script; a carga média da máquina ficou entre
  2 e 5 durante as medições.
- **Tamanho** (gzip, desligada → ligada): showcase 132.469 → 132.488,
  synth100 152.404 → 152.383, synth1000 inicial 489.655 → 489.556 e total
  855.390 → 855.404.

**Prova.** `proof.sh`: corpus 360/360 em desenvolvimento e em produção,
DDC×VM 337/360 mais 23 declarados, e2e 34/34 nos dois modos, testes 1.070
e ignorados 106 sem falha, oráculos 2/2, oráculo sem cache do `360` 1/1,
clippy sem mensagens novas.

### 16.15 Tentativas revertidas: receitas `D(...)` por local e teste de interface pela marca

Duas tentativas para criar a árvore, as duas revertidas. O código não ficou;
o patch do teste pela marca fica fora da árvore, só para referência.

**Lição de método.** O perfil legível (`MANGLE=0 PROPS=0`) mostrava 22 ms
em `D` (`t$R`, a avaliação da receita com `Map.get`). Na produção de verdade
as receitas fechadas já são constantes de módulo (`shapes.rs`,
`DARTFORGE_JSPROD_FIXED_RECIPES`), então esse custo não existe nela. O
perfil para decidir tem de ser o da saída de produção; o legível serve só
para dar nome às funções.

**1. Receitas em variável por local.** Experimento feito à mão sobre o diag
de produção: cada `T(\`R\`)` restante virou `(S$n || (S$n = T(\`R\`)))`.
O resultado foi +14 kB sem gzip e nenhuma diferença em nenhuma operação:
árvore 3.300–3.380 contra 3.310–3.400 µs, e o resto também dentro do ruído.
Não entrou no código.

**2. `x is I` lendo a marca no local.** O perfil de produção mostrou o custo
real dentro de `looseIdentical` (o `bindingUpdated` do ngx): a cada vínculo
de objeto, três testes `is Function || is Stream || is Record`. Todos passam
pela mesma função do rti, `_isTestViaProperty`, cujo acesso `x[tag]` fica
megamórfico. O dart2js, nesse ponto, reduziu tudo a `a === b` pela inferência
global.

- *Limite superior.* Retirando os três testes à mão, sem garantia de
  correção, só para medir: árvore criar 3.330–3.370 → 3.180–3.280 µs e
  árvore atualizar 420–432 → 362–385 µs.
- *A forma genérica.* Para uma interface cujo rti instala
  `_isTestViaProperty`, emitir
  `x instanceof Object ? !!x[dart.tagOf(I)] : I[_is](x)`.
  - É o mesmo teste: `_installSpecializedIsTest` escolhe essa função para
    todo rti de interface (tipo 9) que não seja `Object`, nem os simples
    (`int`, `double`, `num`, `String`, `bool`), nem `List`, e que tenha todos
    os argumentos definitivamente de topo.
  - A marca vem de `getSpecializedTestTag` do nome, guardada no mesmo campo.
  - Só para um nome simples, e não para tipos de interop, `@JS` nem nativos.
  - Não depende de inferência, então tear-off, closure, `Stream` e record
    seguem pelo `==` como antes.
  - O caso `corpus/js/361_is_interface_por_marca.dart` cobre os dois
    caminhos:
    - objetos Dart: classe, mixin, `implements`, enum, record, closure,
      tear-off de método e estático, `Stream` com `==` próprio, `Future`,
      coleções;
    - valores que não são objetos Dart: string, número, bool, lista, null;
    - a comparação de `looseIdentical` com tear-off igual e não idêntico,
      closure, streams e records.

    A VM, o desenvolvimento, a produção e o DDC dão o mesmo. O caso ficou no
    corpus como guarda para uma próxima tentativa.
- *Medição* (diag completo numa página, µs, 3 a 9 amostras por variante):

  | forma | árvore criar | árvore atualizar | tabela criar | tabela detectar | tabela atualizar | linhas detectar | linhas selecionar | linhas trocar |
  |---|---:|---:|---:|---:|---:|---:|---:|---:|
  | antes | 3.300–3.370 | 420–437 | 6.575–6.775 | 382–398 | 1.070–1.115 | 49–50 | 51–62 | 52–54 |
  | marca por `dart.tagOf` | 3.240–3.300 | 380–405 | 6.425–6.675 | 388–400 | 1.080–1.110 | 51–55 | 55–66 | 55–58 |
  | marca em variável içada | 3.210–3.320 | 390–410 | 6.425–6.775 | 406–418 | 1.140–1.190 | 48–50 | 51–64 | 52–53 |

  - Com só as operações de linha na página, a primeira forma empata com
    "antes". A piora aparece quando a árvore e a tabela rodam antes, na
    mesma página.
  - Uma variante com a forma nova em todo o programa, menos em
    `looseIdentical`, empatou com "antes" em tudo. Então o ganho e a piora
    vêm os dois desse único ponto e dependem de como o V8 otimiza e embute
    a função nos `updateView`.
- *Tamanho* (gzip, forma por `dart.tagOf`): showcase +647 bytes (0,49%),
  synth100 +602 (0,40%), synth1000 +475 (0,06%).

Nenhuma das duas formas ganha sem piorar outra operação além do ruído, e
por isso foi revertida. O caminho que sobra é o do dart2js: provar, por
inferência, os tipos que chegam a `looseIdentical`. É uma análise global,
fora do escopo desta etapa.

### 16.16 Listas provadas através de setter e getter de encaminhamento

Fica **ligada por padrão**, como parte de `DARTFORGE_JSPROD_PROVEN_ARRAYS`
(16.5 e 16.11). Código em `emit_js/src/field_writes.rs`
(`forwarding_write`) e `emit_js/src/proven_array.rs`
(`forwarding_getter_array`, e o `x!` em `proven_array_element`).

**Perfil antes.** No perfil de produção da criação da árvore, o índice e o
`length` de `JSArray` chamados por símbolo `dartx` (`t[b](n)` e `t[C]`)
somavam cerca de 18 ms nos laços de `_destroyChildViews`,
`detectChangesInEmbeddedViews` e `detectChangesInChildComponents`. As listas
são `_ViewData.containers` e `components`, lidas por
`final containers = _containers;` (um getter `=> _d.containers`) e escritas
por `(_containers ??= []).add(c)` (um setter `=> _d.containers = value`). O
dart2js lê e indexa direto, pela inferência. Aqui, o setter tornava o campo
"estragado": a escrita no corpo dele grava o parâmetro, não um literal. Pelo
mesmo motivo, o getter não era seguido. Limite superior, com a troca feita à
mão só nesses três laços: tabela detectar −5%, árvore atualizar −2,5%,
árvore criar −1%.

**O que se prova.** São três extensões, cada uma com as condições que a
prova exige.

1. *Setter de encaminhamento* (`field_writes.rs`). A escrita
   `o.x = v` que é o corpo inteiro de um setter de instância (`=> o.x = v`
   ou `{ o.x = v; }`, com `v` o parâmetro, pelo nome e pela resolução, como
   em `accessor_inline`) não estraga `x` por si. Ela conta como "fresca"
   para `fresh_list_field(x)` quando valem todas estas condições:
   - todas as escritas do nome do setter no programa (`s = e`, `o.s = e`,
     `s ??= e`, cascatas, `super.s = e`, por `dynamic`) são de literal
     novo sem argumentos de tipo, ou `null`;
   - o nome do setter não é encaminhado de novo, ou seja, nenhum outro setter
     de encaminhamento escreve nele (não há cadeia);
   - o setter é a única declaração que o nome pode escrever (nenhum outro
     setter, de classe, extensão ou topo, nem variável com esse nome; os
     privados contam por biblioteca);
   - o tipo declarado do parâmetro é o tipo do campo.

   *Por que é correta.* O setter só recebe os valores das escritas do seu
   nome, que são todas contadas na passada por nome. Ele grava exatamente o
   que recebe. Como só há uma declaração, o contexto de cada literal é o
   parâmetro dela. Então o tipo reificado do literal é o tipo do parâmetro,
   que é o do campo, e o campo segue guardando só um `JSArray` crescível com
   o tipo reificado igual ao estático, ou `null` (o argumento de 16.11).
2. *Getter de encaminhamento* (`proven_array.rs`). A leitura de um getter
   explícito `g` (por `this` implícito ou por um receptor) é provada quando
   valem todas estas condições:
   - toda instância da classe estática do receptor responde `g` com essa
     declaração (`single_target`). Para o `this` implícito, a classe é a do
     método;
   - o corpo é `=> v`, `=> this.v` ou `=> f.v`, com `f` um campo de `this`
     lido com o tipo declarado. Também vale o bloco `{ return …; }`;
   - a leitura de `v` tem um único alvo para a classe que o contém
     (`single_target`);
   - `v` é provado pelas regras de 16.5/16.11 (`this_field_array`);
   - o tipo declarado de `g` é o de `v`.

   *Por que é correta.* A chamada roda esse corpo. Ele devolve o valor do
   campo, sem efeito, e o campo só guarda arrays (ou `null`) com o tipo
   reificado igual ao do getter.
3. *`x!`*: é o valor de `x`, então é provado quando `x` é.

A forma do local final sem tipo declarado iniciado por uma leitura provada já
existia (16.11). Com isso, `final containers = _containers;` fica provado, e
`containers.length`, `containers[i]` e o `for`-in viram nativos.

**Casos excluídos.**
- um setter cujo corpo faz outra coisa além de gravar o parâmetro;
- um nome de setter com duas declarações (interface e implementação, ou
  sobrescrita);
- um parâmetro mais estreito que o campo;
- um getter sobrescrito, ou com tipo mais largo que o do campo;
- `(_xs ??= []).add(v)` continua pelo caminho comum (a expressão composta não
  é provada);
- as condições de 16.5 e 16.11 sobre o campo continuam valendo (não `late`,
  não sobrescrito, não de mixin, fora do SDK).

**Casos** (`corpus/js/362_lista_por_setter_e_getter.dart`). A VM, o
desenvolvimento, a produção e o DDC dão o mesmo (conferido sem cache).

- Provado: campo escrito só por um setter de encaminhamento com literais e
  `null`, lido por getter de encaminhamento num local, por índice, por
  `length` e por `x!`. Na saída legível, o laço usa `e.length` e `e[n]`.
- Adversariais, que mantêm o `add` pelo método e o erro do Dart:
  - uma escrita de lista fixa pelo setter: `UnsupportedError`;
  - um getter com tipo mais largo que o campo: `TypeError` ao pôr um
    `double`;
  - um getter sobrescrito por uma lista `const`: `UnsupportedError`;
  - um setter com parâmetro mais estreito que o campo: `TypeError`;
  - um nome de setter declarado na interface e na implementação.

**Números.** Diagnóstico com todas as operações numa página (µs, 9
amostras por variante em cada uma das duas rodadas intercaladas, HEAD
da64e623 → ligada):

| operação | HEAD | ligada |
|---|---:|---:|
| tabela detectar | 386–400 | 368–376 |
| tabela atualizar | 1.075–1.105 | 1.055–1.085 |
| tabela criar e destruir | 6.700–6.875 | 6.550–6.900 |
| árvore detectar | 264–274 | 254–267 |
| árvore atualizar | 423–438 | 413–423 |
| árvore criar e destruir | 3.290–3.410 | 3.290–3.390 |
| linhas detectar | 48–50 | 46–49,5 |
| linhas remover | 188–216 | 183–213 |
| linhas trocar | 52–54,5 | 50,5–53 |
| linhas selecionar | 51–65 | 51–63 |

- **Suíte** (ms):
  - três rodadas de 3 e de 5 execuções: árvore criar 3,3 → 3,2, 3,2 → 3,2
    e 3,2 → 3,2;
  - tabela grande criar e criar 10k oscilaram 0,1–0,3 ms para os dois
    lados entre as rodadas. Para separar o ruído, foram medidas duas cópias
    de cada variante, 8 execuções cada:
    - criar 10k: 32,55 e 32,80 (HEAD) contra 32,80 e 32,70 (ligada);
    - limpar 10k: 4,2 e 4,3 contra 4,3 e 4,4;
    - tabela grande sozinha (`RT_FILTER=largetable`): 5,6 e 5,6 contra 5,5
      e 5,6;
  - o resto é igual.
- **Carga a frio** ("main.dart.js até o render", 30 cargas):
  - synth1000: 283,5 → 283,2 ms;
  - showcase: 31,5 → 31,4 ms;
  - nas rodadas de 15 cargas, synth100: 64,8 → 65,9 e 65,1 → 65,1 ms.
- **Tamanho** (gzip):
  - showcase: 132.488 → 132.543 (+55);
  - synth100: 152.383 → 152.438 (+55);
  - synth1000: inicial 489.556 → 489.628 (+72), total 855.404 → 855.476.

**Prova.** `proof.sh`:
- corpus 362/362 em desenvolvimento e em produção;
- DDC×VM 339/362, mais 23 declarados;
- e2e 34/34 nos dois modos;
- testes: 1.070 passaram; ignorados: 106 passaram; nenhuma falha;
- oráculos 2/2, e os oráculos sem cache de `361` e `362` 1/1 cada;
- clippy sem mensagens novas.

### 16.17 Quatro defeitos antigos achados pela auditoria da inferência

A auditoria adversarial da inferência global (16.18) achou quatro defeitos que
já existiam com ela desligada, em desenvolvimento e em produção. Nenhum é de
velocidade. Foram corrigidos à parte, antes da inferência.

1. **Encurtamento de null entre parênteses** (`expr.rs`, `emit_expr` e
   `null_shorted`).
   - **Sintoma:** `(a?.b.c)!` não verificava e dava `null` quando `a` era
     `null`. O mesmo valia para `(a?.b.m())!`, `(lo?[0].x)!` e o valor de
     `(a?.x = 7)`, `(a?.x += 1)`, `(a?.x ??= v)`, `(a?.x++)` e `(++a?.x)`.
   - **Causa:** a emissão da cadeia embrulhava os guardas
     (`t = a, t == null ? null : t.b.c`), mas devolvia o tipo do último
     seletor, que não é anulável. O `!` de fora via um tipo não anulável e
     não emitia `dart.nullCheck`.
   - **Correção:** uma cadeia com guarda tem tipo anulável. Uma atribuição ou
     um incremento cujo alvo é uma cadeia com elo `?.` ou `?[` abaixo dele
     também.
   - **Sem os parênteses**, `a?.b!.c` continua dentro da cadeia e não lança.
2. **Tear-off de construtor de uma aplicação de mixin** (`expr.rs`,
   `ctor_tearoff`).
   - **Sintoma:** `class B = A with M;` não declara construtores: encaminha
     os da superclasse. `B.new` virava `dart.dload(B, "new")` e lançava
     `NoSuchMethodError`.
   - **Correção:** o acesso estático aceita o construtor encaminhado
     (`has_constructor`). O tear-off usa o tipo encaminhado
     (`forwarded_constructor_ty`):
     - sem parâmetros de tipo, é uma closure `new B.new(…)` guardada como
       constante do módulo, para que `B.new == B.new` e `identical` deem
       verdadeiro;
     - com parâmetros de tipo, segue o caminho genérico de sempre, que passou
       a receber a assinatura em vez do construtor.
3. **Campo abstrato com `noSuchMethod`** (`ctx.rs`, `has_concrete_member` e
   `abstract_variable`).
   - **Sintoma:** `abstract Object? x;` declara só um getter e um setter
     abstratos. Numa classe concreta com `noSuchMethod`, o setter era
     encaminhado, mas o getter não. A leitura dava o armazenamento (`null`),
     e não o resultado de `noSuchMethod`.
   - **Causa:** `has_concrete_member` tratava todo campo como concreto.
   - **Correção:** um campo é abstrato quando o seu acessor implícito é. Uma
     redeclaração abstrata de um campo concreto herdado continua implementada
     pelo armazenamento da superclasse, sem encaminhador.
4. **`(a?.x = 7)!` em produção**: o mesmo defeito do item 1, pelo valor da
   atribuição.

**Casos.**
- `corpus/js/363_encurtamento_de_null_entre_parenteses.dart`: cada forma do
  item 1, com o receptor `null` e não `null`, mais `a?.b!.c` sem parênteses e
  uma leitura por índice.
- `corpus/js/364_tear_off_de_aplicacao_de_mixin.dart`: `B.new`, `B.named` com
  nomeados, `map(B.new)`, `identical(B.new, B.new)`, `H<String>.new`, o
  genérico cru `H.named` instanciado depois e a instanciação implícita num
  contexto tipado.
- `corpus/js/365_campo_abstrato_e_nosuchmethod.dart`: campos abstratos
  lidos e escritos por `noSuchMethod`, com `is`, e uma redeclaração abstrata
  de um campo concreto herdado numa classe com `noSuchMethod`.

Os três falham no HEAD (c39fdde7) em desenvolvimento e em produção, e passam
com a correção. Eles batem com o DDC.

**Efeito no JS dos apps.** Nenhum: o `main.dart.js` da suíte, do diag, do
showcase, do synth100 e do synth1000 sai idêntico byte a byte ao do HEAD.
Tamanho e execução não mudam.

**Prova.** `proof.sh`:
- corpus 365/365 em desenvolvimento e em produção;
- DDC×VM 342/365, mais 23 declarados;
- e2e 34/34 nos dois modos;
- testes: 1.070 passaram; ignorados: 106 passaram; nenhuma falha;
- oráculos 2/2, e o oráculo sem cache de cada caso novo 1/1;
- clippy sem mensagens novas.

### 16.18 O resultado de membros externos de `dart:js_interop` é checado na fronteira

A inferência global, em preparação, precisa saber se o tipo declarado de um valor vindo do
JavaScript é garantido. O dartforge não checava nada. Para decidir, os mesmos
programas foram compilados com o `dart2js` 3.6.2 (`-O2` e `-O4`) e com o DDC.
Em cada um, o JavaScript devolve `5` ou `undefined` para um `external String
get name`, nas três formas de interop.

| forma | `dart2js -O2` | `dart2js -O4` | DDC | dartforge antes |
|---|---|---|---|---|
| extension type sobre `JSObject` | lança no acesso | não checa | lança no acesso | não checava |
| `@staticInterop` com extensão | lança no acesso | não checa | lança no acesso | não checava |
| `@JS` de topo de `dart:js_interop` | lança no acesso | não checa | lança no acesso | não checava |
| classe `@JS` do `package:js` | não checa | não checa | (sem oráculo) | não checa |

Detalhes do `-O2` e do DDC, que dão o mesmo resultado:
- **Tipos primitivos:** `String` recebendo `5` ou `undefined` lança, e `int`
  recebendo `5.5` também. `double` aceita `5`: todo número JS é `double`.
- **Anuláveis:** `String?` e `JSObject?` aceitam `undefined`.
- **Tipos JS:** `JSObject` recebendo `undefined` lança, e `JSString` recebendo
  `5` também.
- **Argumentos de callback:** os argumentos de uma função Dart chamada pelo
  JavaScript (`.toJS`) são checados. O dartforge já fazia isso.
- **Métodos genéricos do SDK:** `getProperty<T>`, `callMethod<T>` e `toDart`
  também são checados. O dartforge já fazia isso.

**Causa.** O CFE baixa cada membro externo de `dart:js_interop` para uma
leitura ou chamada dinâmica seguida de um downcast implícito ao tipo
declarado. O dartforge emitia só a leitura.

**Correção** (`Ctx::js_checked_result` e `FnEmitter::js_null_check`). O
resultado é convertido com `as` para o tipo declarado (`as_cast`, o mesmo de um
`e as T`). Isso vale para:
- membros de um extension type;
- membros de uma classe `@staticInterop` e de uma extensão sobre ela;
- funções, getters e variáveis de topo cujo `@JS`, ou o da biblioteca, é o de
  `dart:js_interop`. O `package:js` reexporta o `@JS` de
  `dart:_js_annotations`: o dartforge resolve a anotação para saber qual é.

Ficam de fora:
- as classes `@JS` do `package:js`, que continuam só com o
  `jsInteropNullCheck` de antes;
- setters, construtores e tipos topo.

Como os outros downcasts implícitos, a conversão não é emitida do `-O3` em
diante (`omit_implicit_checks`), como no `dart2js`.

**Efeito.** Os apps são compilados com `-O4`, e o `main.dart.js` da suíte, do
diag, do showcase, do synth100 e do synth1000 sai idêntico byte a byte ao do
HEAD. Em `-O4`, o programa do caso devolve o mesmo que o `dart2js -O4`, sem
lançar.

**Caso.** `corpus/js/366_interop_checa_o_resultado_externo.dart`
(`diverge-ddc`):
- cada tipo da lista acima, recebendo um valor fora do tipo ou `undefined`;
- funções e getters de topo;
- um membro estático `@staticInterop`;
- três callbacks chamados pelo JavaScript com argumentos errados.

O caso bate com o DDC em desenvolvimento e em produção. No HEAD, falhava em
13 das 21 linhas.

**Tipos com parâmetros de tipo** (segundo patch). Um resultado declarado com
parâmetro de tipo também é checado pelo `dart2js -O2` e pelo DDC, contra o tipo
instanciado: `external T get x` de um `Box<JSString>` recebendo `5`, `external
T m()` recebendo `undefined` e `external T f<T extends JSAny?>()` chamado como
`f<JSNumber>` recebendo `"x"` lançam nos dois. O CFE faz o downcast para o tipo
substituído. O dartforge deixava esses resultados sem checagem.

*Correção* (`Ctx::js_checked_result_at`). `js_null_check` recebe o tipo do
resultado naquele uso, já com os argumentos de tipo do receptor e da chamada
substituídos, e o cast usa esse tipo quando o declarado tem parâmetros de tipo.
Em `-O3`/`-O4`, nada muda.

*Caso.* `corpus/js/367_interop_checa_o_resultado_generico.dart`
(`diverge-ddc`): getters e métodos de extension types genéricos e uma função
genérica de topo, com o tipo certo, com outro tipo e com `undefined`, e um
argumento de tipo inferido pelo contexto. O caso bate com o DDC em
desenvolvimento e em produção. No HEAD, falhava em 7 das 13 linhas. O JS em
`-O4` dos apps (showcase, forms, router, extras, synth100, synth1000, a
suíte) e o das partes deferred em `-O2` e `-O4` ficam idênticos byte a
byte.

**Dentro de código genérico** (terceiro patch). O segundo patch deixava sem
checagem o uso cujo tipo, já substituído, ainda nomeia parâmetros de tipo:
`T ler<T extends JSAny?>(Box<T> b) => b.x`, o mesmo num método de classe
genérica, num membro do próprio tipo de extensão (`T get viaThis => x`),
numa extensão genérica, numa closure e num método estático genérico. O
dart2js `-O2` e o DDC checam esses usos contra o `T` reificado:
`ler<JSString>` com `x = 5` lança, `ler<JSNumber>` passa, e `undefined`
lança quando `T` não é anulável. O dart2js `-O4` não checa.

*Correção.* `Ctx::js_checked_result_at` devolve o tipo do uso também quando
ele nomeia parâmetros de tipo. O cast (`as_cast`) lê o `T` do ambiente em
tempo de execução, pelo mesmo caminho de um `as T` escrito no código (os
argumentos de tipo das funções genéricas e o rti do receptor já são
passados). Só fica sem checagem o uso sem tipo (`inst` ausente), que nenhum
ponto de leitura ou chamada produz.

*Caso.* `corpus/js/368_interop_checa_o_resultado_em_codigo_generico.dart`
(`diverge-ddc`, 25 linhas): função genérica, método de classe genérica e de
subclasse que fixa `T`, membro do tipo de extensão, extensão, closure,
método estático, método genérico dentro de classe genérica, `T?` com
`undefined` e `JSAny?`. Bate com o DDC em desenvolvimento e em produção. No
HEAD (b34be331), falhava em 15 das 25 linhas. O JS em `-O4` dos apps e o
das partes deferred ficam idênticos byte a byte.

### 16.19 Forma compacta de `late` sob `late:trust`, religada: `undefined` no construtor

A forma de 16.12 passa a ser o padrão, com uma mudança: cada construtor
generativo da classe que declara o campo grava `undefined` nele, na ordem de
declaração, junto das outras inicializações de campo
(`this.b = this.a = void 0;`, uma cadeia como a dos `null`).
`DARTFORGE_JSPROD_LATE_PLAIN=0` volta aos acessores. Com essa opção, o
`main.dart.js` do diagnóstico sai idêntico byte a byte ao do HEAD 4b955a2f
(`module.rs`: `trusted_plain_late`, `FieldInfo::undefined_init`, `NullInits`).

**Por que a gravação.** Em 16.12, a propriedade nascia na primeira escrita,
depois do construtor. As linhas do diagnóstico pioravam de 2% a 3%, e a causa
não foi achada. Na experiência à mão da rodada de desenho da IR, a mesma forma
com `this.f = void 0` no começo do construtor ficou sem a piora nas linhas e
ganhou mais na árvore. Com a gravação, todo objeto da classe tem a propriedade
desde o construtor, na mesma posição. Assim, o objeto não troca de mapa ao
receber o campo, e as classes não ganham uma propriedade nomeada fora do
construtor. A troca de `void 0` por `null` nas 15 gravações do diagnóstico
não muda nada (medido em "detectar na tabela", tabela abaixo).

**Argumento de correção.** O comportamento observável de um campo confiado,
num programa sem comportamento indefinido, é o de 16.12: a leitura devolve o
último valor escrito. A gravação de `undefined` não pode apagar uma escrita,
pelas condições abaixo.

1. As condições de 16.12 valem todas. Em particular:
   - o campo é privado, não virtual e de uma classe comum;
   - a classe não é mixin, não é aplicada como mixin, não é nativa e não é do
     SDK.

   Então só os construtores da classe que declara o campo o inicializam, e
   cada objeto roda exatamente um construtor generativo não redirecionador de
   cada classe da sua cadeia. Por isso a gravação acontece uma vez por objeto.
2. A gravação fica no ponto dos inicializadores de campo do construtor. Esse
   ponto vem antes da lista de inicializadores, da chamada ao construtor da
   superclasse e do corpo. Antes dele, rodaram só:
   - os inicializadores de campo e as listas de inicializadores das
     subclasses;
   - os inicializadores dos mixins aplicados entre a subclasse e a classe que
     declara o campo (`dart.mixinNew`);
   - o prólogo de parâmetros e o `$ti` do próprio construtor.

   O Dart proíbe `this` em todos esses lugares, e eles só escrevem campos da
   própria classe ou do mixin. Então nenhum código pode ter escrito o campo
   antes da gravação. Toda escrita vinda
   do construtor da superclasse, inclusive por um método sobrescrito que ele
   chame, vem depois.
3. Um campo escrito por parâmetro `this.f` ou pela lista de inicializadores do
   construtor não recebe a gravação (o mesmo `skip` dos `null`): a primeira
   gravação é a do valor.
4. Um construtor redirecionador não grava nada, porque o construtor alvo
   grava. Uma fábrica não é generativa.
5. Os campos de `crate::late_once` (16.13) continuam começando com `null`. Os
   campos fora de `late:trust` continuam com acessores e verificações.

**Casos excluídos e comportamento indefinido.** São os de 16.12: a leitura
antes da escrita devolve `undefined`, e o `dart2js` devolve o sentinela. A
segunda escrita de `late final` sobrescreve, como no `dart2js`. O corpus não
testa esses dois casos sob `late:trust`, porque a VM lança neles e o pragma os
declara indefinidos. Fora de `late:trust` (sem pragma, ou com `late:check` no
campo ou na classe), a leitura antes da escrita e a segunda escrita continuam
lançando `LateError`. O caso abaixo testa as duas coisas.

**Caso** (`corpus/js/369_late_confiado_comeca_undefined/`). A VM, o
desenvolvimento e a produção dão o mesmo, com a opção ligada e desligada. Cada
item quebraria se a gravação viesse depois de uma escrita, chegasse ao campo
de outra classe ou rodasse numa classe que não declara o campo:

- o construtor da superclasse chama um método sobrescrito que escreve um
  `late final` e um `late String?` (com `null`) da subclasse, e o corpo da
  subclasse os lê;
- o construtor da superclasse lê, por um método sobrescrito, um campo que a
  lista de inicializadores da subclasse escreveu antes de `super()`;
- uma closure criada no construtor lê o campo depois da escrita;
- parâmetro `this._f`, parâmetro `super._f`, construtor redirecionador,
  fábrica e classe genérica (o `$ti` vem antes);
- um campo redeclarado por uma subclasse da mesma biblioteca, com
  `super._r`;
- uma `mixin class` aplicada como mixin;
- um campo privado de mesmo nome (`_p`) numa subclasse de outra biblioteca:
  são dois membros e duas propriedades;
- `late:check` na classe, dentro da biblioteca confiada, e uma biblioteca sem
  pragma: a leitura antes da escrita (também dentro do construtor) e a
  segunda escrita de `late final` lançam.

Os casos `303`, `345`, `357` e `360` também passam.

**Números.** Diagnóstico em µs, produção P (com renomeação), Chrome
159.0.8154.113, mediana de rodadas intercaladas com mínimo e máximo. HEAD =
4b955a2f. A medida que decide é a da cópia do ngx_next com o commit 9964c49
(a varredura da detecção de mudanças sobre `_ViewData`), que é o que o usuário
recebe. Diagnóstico completo, 10 rodadas:

| operação | HEAD | 16.19 | d2j 3.6.2 | d2j 3.14.5 |
|---|---:|---:|---:|---:|
| detectar na árvore | 221,2 [212,5–226] | 174,5 [166–182] (−21%) | 175,8 | 176,8 |
| atualizar a árvore | 380 [375–385] | 337,5 [327,5–342,5] (−11%) | 262,5 | 266,3 |
| criar a árvore | 3315 [3290–3370] | 3220 [3180–3260] (−2,9%) | 2605 | 2570 |
| atualizar a tabela | 960 [945–985] | 970 [940–975] | 710 | 707,5 |
| detectar na tabela | 280 [278–286] | 284 [278–288] | 204 | 208 |
| criar a tabela | 6725 [6650–6875] | 6763 [6550–6850] | 5400 | 5362 |
| selecionar linha | 45,7 [41,5–48,5] | 45,8 [43–47,5] | 30,2 | 31,5 |
| trocar linhas | 45 [43–47,5] | 45,2 [43,5–50,5] | 31,3 | 31,8 |
| remover linha | 163 [160–192] | 165,5 [161–168] | 121,5 | 119,5 |
| detectar nas linhas | 40,2 [38,5–42,5] | 40,8 [39–43] | 29,2 | 29,8 |

(As colunas do `dart2js` são de uma rodada de 8 com as mesmas variantes,
minificadas, como o P.)

**"Detectar na tabela" e as diferenças de +1% a +2%.** Na tabela acima,
nenhuma operação piora fora da faixa do HEAD. Numa primeira rodada de 8, com
o `dart2js` junto, "detectar na tabela" saiu 279 → 285, "criar a tabela"
6625 → 6775 e "remover linha" 162,5 → 166, também dentro das faixas. Para
separar o efeito do patch do efeito dos nomes curtos (a renomeação de
propriedades conta frequências, e o patch muda os nomes de várias
propriedades), foram medidas três comparações:

- **A operação sozinha**, 12 rodadas: 234 [230–240] no HEAD contra 230
  [228–232] com o patch (−1,7%). Numa rodada de 12 com cinco variantes, o HEAD
  deu 233.
- **Os mesmos nomes nos dois builds, por edição do JS minificado do HEAD:**
  as chamadas a `dart.lateFields` das 10 classes são retiradas, e `void 0` é
  gravado no começo do construtor.
  - Sozinha, a operação dá 228 contra 233 do HEAD.
  - No diagnóstico completo, dá 285 contra 279, igual ao patch (284).

  A diferença do diagnóstico completo, portanto, não vem dos nomes. Ela
  aparece só depois das operações anteriores, e sozinha a operação fica mais
  rápida.
- **Sem renomeação nos dois builds (`PROPS=0`)**, diagnóstico completo, 8
  rodadas:
  - "detectar na tabela": 298 → 302;
  - "criar a tabela": 6788 → 6700;
  - "remover linha": 158 → 155;
  - "atualizar a tabela": 1067,5 → 1017,5.

Um perfil de 300 iterações, com os mesmos nomes nos dois builds, não aponta
uma função que explique a diferença na sequência. O tempo próprio de
`detectChangesInternal` e do getter `late` com inicializador da view da
célula muda de lugar entre execuções. A diferença fica registrada como efeito
de sequência dentro do ruído. A medição será refeita depois de C8 e do
inliner, que mudam a forma desses objetos.

Medida anterior, na cópia do ngx_next de antes do 9964c49 (8 rodadas; "16.12"
é a forma antiga, sem a gravação, ligada no HEAD com
`DARTFORGE_JSPROD_LATE_PLAIN=1`):

| operação | HEAD | 16.19 | 16.12 |
|---|---:|---:|---:|
| detectar na árvore | 254,3 | 205,5 (−19%) | 233,8 |
| atualizar a árvore | 417,5 | 362,5 (−13%) | 388,7 |
| criar a árvore | 3340 | 3220 (−3,6%) | 3260 |
| atualizar a tabela | 1070 | 1065 | 1067,5 |
| detectar na tabela | 372 | 379 | 377 |
| criar a tabela | 6725 | 6750 | 6600 |
| selecionar linha | 60 | 56 | 58,2 |
| trocar linhas | 52 | 51,8 | 51,5 |
| remover linha | 187 | 186 | 187,5 |
| detectar nas linhas | 48 | 48 | 48,5 |

Na mesma cópia, a operação "detectar na tabela" sozinha deu cerca de +2% (247
→ 252 em 20 rodadas). Com `null` no lugar de `void 0`, deu o mesmo que o
patch. Com a opção desligada, deu o mesmo que o HEAD.

**Suíte e carga a frio** (`rtbench`, a suíte 3 vezes, 15 cargas de cada app,
mediana em ms; cópia do ngx_next de antes do 9964c49):

| benchmark | d2j 3.6.2 | HEAD | 16.19 |
|---|---:|---:|---:|
| criar 1k linhas | 2,80 | 3,30 | 3,20 |
| substituir 1k linhas | 2,80 | 3,40 | 3,30 |
| criar 10k linhas | 25,30 | 32,70 | 32,40 |
| anexar 1k a 10k | 2,90 | 3,90 | 3,70 |
| limpar 10k linhas | 4,00 | 4,20 | 4,10 |
| árvore: criar | 2,60 | 3,20 | 3,20 |
| árvore: atualizar | 0,30 | 0,50 | 0,50 |
| tabela grande: criar | 5,20 | 6,00 | 5,90 |
| tabela grande: atualizar | 0,90 | 1,20 | 1,20 |

As outras oito linhas da suíte são iguais nas três colunas.

| primeiro quadro | d2j 3.6.2 | HEAD | 16.19 |
|---|---:|---:|---:|
| showcase | 317,4 | 344,6 | 335,4 |
| synth100 | 363,7 | 358,0 | 349,5 |
| synth1000 | 614,7 | 620,5 | 621,1 |

Com a cópia do ngx_next com o 9964c49 (suíte 9 vezes, mediana em ms), HEAD →
16.19:
- criar 1k linhas 3,30 → 3,20;
- criar 10k linhas 32,6 → 32,3;
- anexar 1k a 10k 3,90 → 3,70;
- detectar na árvore 0,30 → 0,20;
- limpar 10k linhas 4,40 → 4,50; as outras linhas são iguais.

A suíte arredonda cada amostra a 0,1 ms. Pela média de 12 execuções, "limpar
10k linhas" fica 5,20 → 5,07 e "limpar 1k linhas" 0,59 → 0,60. Primeiro quadro,
HEAD → 16.19 (15 cargas, na segunda de duas rodadas; na primeira, o fim da
rodada pegou a máquina com carga 6):
- showcase 335,4 → 322,3;
- synth100 364,2 → 350,6;
- synth1000 621,3 → 614,6.

**Tamanho.**
- Diagnóstico P: 327.960 → 327.779 bytes; gzip 106.497 → 106.391 (com o
  9964c49: 328.309 → 328.128; gzip 106.615 → 106.528).
- synth1000 (gzip): total 855.476 → 827.790 bytes (−3,2%); arquivo inicial
  489.628 → 465.796 bytes (−4,9%).

### 16.20 *Setter* herdado de um campo `final` que sobrescreve um campo privado

Defeito de correção, não de velocidade. Existia desde o emissor inicial
(e7ea7b0f e 4b23d16c). O 5b2daf28e só pôs a emissão sob a condição de haver
*setter* acima (17.4 do documento de tamanho). Aparece em desenvolvimento e
em produção, em todos os níveis, inclusive em -O4.

**Sintoma.** Um campo `final` não declara *setter*. Quando ele sobrescreve um
campo de uma superclasse ou de um *mixin*, a escrita pelo supertipo
(`A a = B(); a._a = 5`) chama o *setter* herdado. Esse *setter* guarda o valor
no campo da superclasse. A leitura `a._a` continua dando o campo `final`, e
`super._a` dá o valor novo. Para um nome privado, o *setter* de
encaminhamento era `set [_a](v) { super[<armazenamento de B>] = v; }`. Ele
escrevia o armazenamento do próprio campo `final`: o `final` mudava e o campo
da superclasse não. Com um `late final` acima, a segunda escrita não lançava;
com um campo provado lista acima, o valor ia para o lugar errado. Nomes
públicos já usavam a chave do membro (`super.pub = v`) e estavam certos.

**Correção** (`module.rs`, ramo não `late` dos acessores virtuais). O
encaminhador usa a chave do membro, como o ramo `late` já fazia:
`set [_a](v) { super[_a] = v; }`.

**Por que é correta.** O argumento exige três condições.
1. **Há um acessor acima com a mesma chave.** `super[k] = v` só chama um
   *setter* se algum protótipo acima de `B` tiver o acessor `k`; se não
   tiver, o JS cria uma propriedade própria em `this`, que esconde o *getter*
   de `B`. O encaminhador só é emitido quando a superclasse ou um *mixin*
   declara o *setter* (`lookup_member(.., setter)`). Nesse caso o campo de
   cima é sobrescrito, e todo campo sobrescrito é um par de acessores com
   chave `[nome privado]`:
   - campo privado comum: `private_field_is_virtual`. Ele vê a sobrescrita
     por qualquer subtipo da biblioteca, passando por uma classe
     intermediária sem o campo, por um *mixin* entre as duas, e por uma
     superclasse genérica (`as_super` sobre o tipo da classe);
   - `late` sem inicializador: acessores do *helper* `dart.lateFields`, sob a
     mesma chave;
   - `late` sob `late:trust` (16.19) e `late` definido uma vez (16.13): as
     duas formas de propriedade simples exigem campo não virtual
     (`trusted_plain_late` e `late_once` chamam `private_field_is_virtual`).
     Sobrescrito, o campo volta a ter acessores;
   - campo abstrato acima: não tem armazenamento nem acessor. Um `final`
     sobre um campo abstrato só pode estar numa classe abstrata, e toda
     subclasse concreta tem o seu próprio *setter* (explícito ou encaminhador
     de `noSuchMethod`), que vem antes do encaminhador no protótipo. O
     encaminhador não é alcançado.
2. **A chave é a mesma em toda a cadeia.** O nome privado é o símbolo da
   biblioteca (`private_sym(biblioteca, nome)`). Um nome privado só é o mesmo
   membro dentro da biblioteca, e todas as classes da cadeia que o declaram
   estão nela.
3. **As análises que contam escritas não mudam.** `field_writes` (16.11 e
   16.16) e `late_once` (16.13) contam as escritas pelo **nome**, em qualquer
   receptor e também por `dynamic`. Elas não seguem o alvo da escrita. Toda
   chamada do encaminhador vem de uma escrita no código com esse nome (ou do
   próprio construtor da superclasse, `_l = …`, que também é um sítio do
   nome). Essa escrita já estava contada para o campo de cima. O encaminhador
   de 16.16 é outro: é um *setter* do código-fonte, cujo corpo só guarda o
   parâmetro, e não o encaminhador gerado. A prova de 16.14 (`late final`
   sob `late:trust` sem teste na segunda escrita) vale para qualquer escrita
   no campo. O encaminhador só passa a escrever no campo certo.

**Casos excluídos.** Nenhum. A mudança só troca a chave de um encaminhador
que já existia.

**Caso.** `corpus/js/370_setter_herdado_de_campo_final.dart` cobre:
- privado e público;
- dois níveis;
- superclasse genérica;
- campo de *mixin* sobrescrito na classe que o aplica;
- `late final` com inicializador sobrescrevendo;
- escrita `dynamic`;
- um campo provado lista pelas escritas (16.11): a escrita encaminhada guarda
  uma `List.unmodifiable` no campo de cima, inclusive com o tipo estático da
  subclasse, e o `add` lança `UnsupportedError`;
- `late final` definido pelo construtor: a escrita encaminhada é a segunda e
  lança `LateError`;
- `late` sob `late:trust` sobrescrito;
- classe intermediária sem o campo e *mixin* entre as duas;
- campo abstrato acima do campo;
- `final` sobre campo abstrato, com *setter* explícito e com `noSuchMethod`
  na subclasse concreta.

O HEAD (b1c726ce) erra o caso em -O1, -O2 e -O4. A correção passa em
desenvolvimento, -O1, -O2 e -O4. O dart2js -O2 e -O4 batem com a VM. O DDC
3.6.2 lança `NoSuchMethodError` na escrita `dynamic` (não acha `_a=`), e o
caso declara `// ddc-wrong:`.

**Efeito no JS dos apps.** Nenhum: em -O2 e em -O4, o diag, a suíte, o
showcase, o synth100 e o synth1000 saem idênticos byte a byte ao HEAD,
inclusive as partes diferidas (1 do showcase, 7 do synth100, 67 do
synth1000). Tamanho e execução não mudam.

### 16.21 Enum com `noSuchMethod`: `toString` e `name` voltam a funcionar

Defeito de correção, não de velocidade, achado ao montar o caso do defeito de
armazenamento de campos de enum. Aparece em desenvolvimento e em produção, em
todos os níveis (`-O1`, `-O2` e `-O4`). O `dart2js` `-O2` e `-O4` bate com a
VM. Não é regressão recente: o binário de c39fdde7 (antes de 92e3d48d, que
mexeu em `has_concrete_member`) e binários mais antigos erram igual.

**Sintoma.** Num enum que declara `noSuchMethod`, mesmo sem interface
(`enum F { b; noSuchMethod(i) => null; }`), `'${F.b}'`, `F.b.name`,
`values.byName` e `values.asNameMap()` lançavam `NoSuchMethodError`
(`'_enumToString'`, `'_name'`).

**Causa.** Os encaminhadores de `noSuchMethod` vão para todo membro abstrato
da interface que não tem implementação concreta herdada
(`find_unimplemented_abstract`, que pergunta a `has_concrete_member`). O
enum herda dois membros privados de `dart:core`: `Enum._name` (getter
abstrato) e `_Enum._enumToString()` (abstrato). As implementações vêm do
campo `_Enum._name` e do `_enumToString` que o emissor escreve em cada enum.
`has_concrete_member` não via nenhuma das duas, por dois motivos:
- ela sobe por `supertype_class`, e o modelo não dá superclasse ao enum
  (`_Enum` só aparece em `class_supers`);
- o `_enumToString` do enum é escrito pelo emissor e não está no modelo.

Os encaminhadores gerados ficavam no protótipo do enum, antes dos verdadeiros.

**Correção** (`ctx.rs`, `has_concrete_member`). Para um enum:
- a busca sobe para `_Enum` quando não há `supertype_class`;
- `_enumToString` de `dart:core` conta como concreto.

**Mesma causa, outro ponto** (achado pela auditoria). Um enum com
`noSuchMethod` que implementa uma interface com `set index(int v)` ganha o
encaminhador do *setter*. Ao lado dele, `emit_class` escreve a metade que
falta (`get index() { return super.index; }`) quando a superclasse tem o
*getter*. Mas procurava a superclasse só em `supertype_class`, que é vazia no
enum. O *setter* sozinho no protótipo escondia o `get index` de `_Enum`:
`index` dava `undefined` em produção e `NoSuchMethodError` em
desenvolvimento. A correção (`module.rs`, bloco da metade que falta) usa
`_Enum` como superclasse do enum.

**Por que é correta.** A regra da linguagem gera encaminhador só para membro
sem implementação concreta na cadeia de superclasses e *mixins*. No JS, a
cadeia de protótipos do enum é `E → _Enum`, e `E` tem o `_enumToString`
emitido. A correção só faz a pergunta enxergar essa mesma cadeia. Os
membros que continuam sem implementação concreta seguem com encaminhador:
os da interface do usuário, e os de um enum com `implements`. O membro
privado de outra biblioteca sem implementação ganha um encaminhador que lança
`NoSuchMethodError` em vez de chamar o `noSuchMethod` do usuário; esse caso
não muda e bate com a VM (`ImplPriv` no caso).

**Casos excluídos.** Nenhum. Só enums são afetados: os dois nomes de
`dart:core` e a metade que falta de um acessor herdado de `_Enum`.

**Caso.** `corpus/js/372_enum_com_nosuchmethod/` (`main.dart` e
`l372_lib.dart`):
- enum com `noSuchMethod` sem interface: `toString`, `name`, `index`,
  `values`, `values.byName`, `switch`, `Enum.compareByIndex` e um membro
  inexistente por `dynamic`;
- enum com interface cujos membros ficam para o `noSuchMethod`;
- enum com *mixin*;
- enum com valores com argumentos, construtor, campos, método e getter, mais
  `switch` sobre `values.byName` e `asNameMap`;
- enum que implementa uma interface com `set index`: leitura de `index`,
  escrita pelo `noSuchMethod` e `values.byName(..).index`;
- classes comuns com `noSuchMethod` que estendem `Error`, `ListBase` e
  `Iterable`, ou implementam `Exception`;
- membros privados de outra biblioteca: o encaminhador lança.

O HEAD (30cf96fa) erra 11 das 22 linhas em todos os níveis. A correção passa
em desenvolvimento, `-O1`, `-O2` e `-O4`. O caso bate com o DDC.

**Efeito no JS dos apps.** Nenhum: em `-O2` e em `-O4`, o diag, a suíte, o
showcase, o synth100 e o synth1000 saem idênticos byte a byte ao HEAD,
inclusive as partes diferidas. Tamanho e execução não mudam.

### 16.22 Campo privado covariante: escrita checada por um *setter* à parte em `-O1`/`-O2`

Defeito de correção, achado pela auditoria de 16.19 e conferido contra o
`dart2js` 3.6.2.

**Sintoma.** Em `G<Object> g = G<int>(1); g._w = 's'`, a VM, o DDC e o
`dart2js -O2` lançam `TypeError`. O dartforge aceitava a escrita em
desenvolvimento, `-O1` e `-O2`. Isso valia para um campo privado comum, para
um `late` privado sem inicializador e para um campo privado escrito
`covariant`. Um campo público covariante já checava no *setter*. O privado
virava propriedade simples (`private_field_is_virtual`) ou usava o *helper*
`dart.lateFields`, e nenhum dos dois checa o valor. Em `-O3`/`-O4`, o
`dart2js` também aceita, porque omite as checagens de parâmetro.

**Desenho.** A primeira versão tornava o campo virtual (par de acessores com
a checagem no *setter*). A auditoria achou duas coisas nela: um enum genérico
com campo privado lendo `undefined`, e o micro de pilha em `-O2` indo de 95 ms
(HEAD) para 275 ms (o `dart2js` dá 150 ms). Ela foi descartada. A versão
atual segue o `dart2js`: o campo continua propriedade simples, e só as
escritas que precisam de checagem chamam um método à parte.
- `module.rs`, `checked_setter_key`: um campo privado, não `final`, de classe
  ou *mixin* do programa, covariante (`own_sdk::covariant_field`), com as
  checagens de parâmetro ligadas (`Checks::of_variable(..).parameters`:
  desenvolvimento, `-O1` e `-O2`, sem `dart2js:parameter:trust`), de tipo
  diferente de `dynamic`, guardado sem *setter* próprio (propriedade simples,
  *helper* `dart.lateFields` ou `late` em forma simples). Ele ganha o método
  `[chave](v) { T[_as](v); return this[armazenamento] = v; }`, emitido só se
  o *setter* do campo está vivo. A chave não pode coincidir com nenhum membro
  do programa:
  - com o SDK próprio, o nome privado é um nome de propriedade, e a chave é
    `"_x=$1c"`: `=` não existe em identificador Dart;
  - sem ele, o nome privado é uma variável que guarda um símbolo, e a chave é
    `$P_lib_0_x`: nenhuma variável de nome privado (`$P_lib__x`) tem dígito
    depois do prefixo da biblioteca.

  Duas tentativas colidiam. `_x#checkedSet` virava `_x$checkedSet`, um nome
  Dart válido. `0_x` virava `$0_x$1c` em produção, que também é um nome Dart
  público válido. A chave com `=` não passa pelo renomeador de propriedades,
  que só renomeia identificadores. Isso custa alguns bytes em `-O2` (abaixo).
- `expr.rs`, `checked_field_write`: uma escrita `recv._x = v` cujo membro é
  esse campo (ou o seu *setter* implícito) vira `recv[chave](v)`, tanto na
  atribuição simples quanto nas compostas. O receptor implícito de uma
  extensão ou de um tipo de extensão (`$this`) também passa por ela.
- Classe implementada fora da cadeia de protótipos
  (`Ctx::implemented_outside_prototype`): uma classe que pode ter instâncias
  (não abstrata, não declaração de *mixin*, não tipo de extensão) tem a
  classe como supertipo sem tê-la na cadeia de superclasses e *mixins*
  aplicados. As instâncias dela não têm o método. Nesse caso o campo fica
  virtual (`checked_field_of_implemented_class`, dentro de
  `private_field_is_virtual`, e fora do *helper* `dart.lateFields`), e o
  *setter* do par de acessores checa. Isso torna `private_field_is_virtual`
  mais conservador, nunca menos; B2, `late_once` e `accessor_inline` só
  perdem casos.
- Um campo que já tem par de acessores próprio continua checando no próprio
  *setter* (`covariant_checked_field`).

**Por que é correta.** O argumento exige cinco condições.
1. **Toda escrita que pode levar um valor de tipo errado passa pela
   checagem.** Um valor só tem tipo errado quando o argumento de tipo do
   receptor em tempo de execução é mais estreito que o do tipo estático. As
   escritas que não passam pelo método são de três tipos:
   - **Por `this` (ou `super`) dentro da classe:** o tipo estático de `this` é a própria
     classe com os seus parâmetros de tipo, e o valor já foi checado contra
     `T` pelo tipo estático da escrita (um `o as T` ou um parâmetro `T`).
     Por isso a VM também não falha. O `dart2js` faz o mesmo.
   - **Por `dynamic`:** vai pelo `dput`, que checa pela assinatura.
   - **Por um local exato:** um `final` sem tipo declarado, inicializado por
     construtor generativo (`final x = G<int>(1)`), tem tipo em tempo de
     execução igual ao estático, então o valor estático já cabe.
     - **Não são exatos:** um construtor fábrica, uma fábrica
       redirecionada, `const`, uma condicional (`cond ? B() : A()`) e o
       construtor de um tipo de extensão, cujo objeto é a representação
       (`generative_construction` exige construtor generativo, não fábrica,
       de classe que não é tipo de extensão).
     - A conversão implícita de um valor `dynamic` continua sendo emitida
       no valor, antes da escrita.
2. **A ordem e o valor da expressão não mudam.** O receptor e o valor são
   avaliados antes da chamada, nessa ordem, e o método checa antes de
   escrever. Ele devolve o valor atribuído, que é o valor da expressão de
   atribuição. As compostas (`+=`, `++`, `??=`) usam o mesmo caminho do
   *setter* que já usavam, com o receptor guardado num temporário.
3. **Nenhuma análise muda.** A leitura e a escrita por `this` continuam na
   propriedade, e o campo continua não virtual. `accessor_inline`,
   `super_field_storage`, `late_once` (16.13) e `trusted_plain_late` (16.19)
   respondem o mesmo. `field_writes` conta pelo nome, e a escrita checada
   continua sendo uma escrita do nome no código.
4. **Toda instância que recebe a chamada tem o método.** O método está no
   protótipo da classe, e o de um *mixin* é copiado para cada aplicação.
   Toda instância cujo tipo tem a classe como supertipo herda o método,
   exceto as de classe que a implementa fora da cadeia. Para essas, a
   classe não usa o método: o campo fica virtual (acima).
5. **Do `-O3` em diante nada muda.** Sem checagem de parâmetro,
   `checked_setter_key` não dá chave, e o JS em `-O4` dos apps fica idêntico
   byte a byte, inclusive as partes diferidas.

**Casos excluídos.**
- `super._x = v`: o tipo estático é a superclasse com os argumentos de tipo
  de `this`, como no caso de `this`.
- Campo de classe do SDK: as escritas internas do SDK não passam pelo
  emissor desta forma.
- A atribuição por padrão `(g._x, y) = …` não existe: um padrão de
  atribuição só aceita variáveis locais, e o CFE rejeita o programa.

**Caso.** `corpus/js/371_campo_privado_covariante.dart` (`ddc-wrong`: o DDC
3.6.2 não checa o `_n` escrito `covariant` em `A` e estreitado para `int` em
`B`, em quatro linhas). Ele cobre:
- campo genérico, `late` e `late` com inicializador escritos por um supertipo,
  com valor errado e certo;
- escrita por `this` com cast; subclasse que fixa o argumento de tipo;
  campo privado `covariant` estreitado; campo contravariante (tipo de
  função), que não checa e não deve checar; escrita dinâmica;
- atribuição composta, `++` prefixo e sufixo, `??=` com campo nulo e não
  nulo, `?.` com receptor nulo e não nulo, cascata;
- *mixin* com campo covariante (comum e `late`) aplicado com `int`;
- classe desta biblioteca que implementa a classe e tem `noSuchMethod` (a
  escrita chega ao encaminhador), a classe implementada escrita com valor
  errado e certo, e uma classe de outra biblioteca que a implementa
  (`NoSuchMethodError`, como no HEAD);
- método do programa chamado `_c$checkedSet` (o nome da primeira chave);
- escrita pelo receptor implícito de uma extensão, de uma extensão genérica e
  de um tipo de extensão, e local de construtor de tipo de extensão;
- local exato com valor `dynamic` (a conversão implícita lança);
- ordem receptor, valor, checagem, escrita, e o valor da expressão; numa
  composta, o receptor é avaliado uma vez;
- local de fábrica, de fábrica redirecionada e de condicional (não exatos) e
  de construtor generativo (exato);
- o encaminhador de `noSuchMethod` (abaixo).

O caso bate com a VM em desenvolvimento, `-O1` e `-O2`. Em `-O3`/`-O4`, fica
na lista de `crates/differential/production_levels.tsv`, e a saída em `-O4`
é a do `dart2js -O4`. No HEAD (dc52d2f2) em `-O2`, 19 das 47 linhas falham.
O caso virou diretório (`main.dart` e `l371_lib.dart`) por causa da classe de
outra biblioteca.

**Retorno de `noSuchMethod` num membro implementado (não é defeito).** Em
`class N implements C` com `noSuchMethod` devolvendo `'nsm'` para o `int _x`,
o `int get y` e o `int m()` de `C`, a VM, o `dart2js -O2` e o dartforge `-O2`
lançam `TypeError` nos três. Em `-O4`, o `dart2js` e o dartforge devolvem
`'nsm'`: o cast do encaminhador é uma checagem implícita, que o `-O3` omite.

**Auditoria.** A auditoria independente achou três regressões e duas
lacunas na primeira versão deste desenho. Todas foram corrigidas acima e
entraram no caso:
- uma classe que implementa a classe com `noSuchMethod` não tinha o método
  (`is not a function` em desenvolvimento e com `--sdk-ddc`);
- num implementador de outra biblioteca, o erro mudava de tipo;
- a chave `_x$checkedSet` colidia com um método do programa (e, na segunda
  rodada, a chave `$0_x$1c` com um método público);
- a escrita pelo receptor implícito de extensão e de tipo de extensão não
  checava;
- o construtor de tipo de extensão contava como local exato.

Fora do escopo:
- Um *setter* explícito que sobrescreve um *setter* covariante não herda a
  checagem (privado e público, `extends` e `implements`, classe e enum). O
  `dart2js -O2` checa, e o HEAD erra igual. Vai para a lista de defeitos
  antigos.
- O `dart2js -O2` checa a escrita de fora num `late final` genérico, e a VM
  3.6.2 e o DDC não. Primeiro o `-O1`/`-O2` seguiam a VM; a 16.26 passou a
  checar, como o `dart2js -O2`, porque a VM viola a linguagem nesse ponto.
- Valor errado num implementador de outra biblioteca: a VM lança
  `TypeError`, e nós lançamos `NoSuchMethodError`, como o HEAD.

**Custo e dívida aberta.** Em `-O4` (o build de produção do ngx_next), o JS
dos apps não muda. Em `-O2`, o JS muda:
- diag: gzip 108.354 → 108.524;
- suíte: 109.533 → 109.705;
- showcase: 135.476 → 135.941;
- synth100: 165.070 → 165.341;
- synth1000: 645.958 → 646.244.

No diag, as escritas checadas são duas (`_factory` e `_hostBindings` de
`ComponentRef._create`), feitas uma vez por componente raiz. Nenhuma está num
caminho quente.

Dois micros, em `-O2`, mediana de 7 execuções, no formato patch / HEAD /
`dart2js -O2`:
- pilha genérica com escrita por receptor que não é `this`: 125 / 93 / 143 ms;
- caixas `Box<int>` escritas por um local e por uma função genérica:
  243 / 45 / 29 ms.

O segundo fica 5 vezes mais lento que o HEAD e 8 vezes mais lento que o
`dart2js`. O `dart2js` elimina a checagem porque a sua inferência vê que
`Box` só é instanciada com `int`. Isso fica registrado como dívida aberta:
ela só fecha quando o segundo micro chegar ao `dart2js -O2`. A eliminação por
instanciação única é o primeiro item da inferência portada
(`docs/JS-IR-E-INFERENCIA.md`). O atalho de identidade (pular a checagem
quando o valor vem do mesmo campo) não entra.

### 16.23 Campo sob um acessor herdado: *mixin* aplicado sobre o membro e campo de enum

Defeito de correção, achado pela auditoria de 16.20. Existia antes deste
trabalho e aparece em desenvolvimento, `-O1`, `-O2` e `-O4`. O `dart2js` `-O2`
e `-O4` bate com a VM.

**Sintoma.**
- `mixin class MC { final int _a = 7; }` aplicada em `class Z extends A with
  MC`, sobre o campo `A._a`: depois de `z._a = 5`, a leitura dava `5 5`, e a
  VM dá `7 7`.
- O mesmo vale para um `mixin` comum com campo sobre um campo ou getter da
  classe onde é aplicado.
- Campo de enum sob um acessor:
  - de um *mixin* do enum (`enum G with MG { c; final int _w = 5; }`, com
    `int get _w` em `MG`): lia 1;
  - de um *mixin* com nome público (`p`): lia 1;
  - de um encaminhador de `noSuchMethod` (`enum E implements HasV`, com
    `set _v` na interface): lia `undefined` (`TypeError` em
    desenvolvimento).

**Causa comum.** O campo era guardado como propriedade própria simples sob a
chave do membro, enquanto havia na cadeia de protótipos da instância um
acessor com a mesma chave. A escrita do construtor e as escritas de fora
passavam pelo acessor. Isso acontecia em dois pontos:
- `private_field_is_virtual` não olhava o ponto de aplicação do *mixin*. Via
  a sobrescrita por um subtipo da biblioteca e o membro de um supertipo do
  próprio *mixin* (`on`), mas não o membro da classe sobre a qual ele é
  aplicado (nem de um *mixin* aplicado antes dele);
- o ramo de enum de `emit_class` forçava propriedade simples e ignorava a
  sobrescrita.

**Correção** (`module.rs`). Uma função só decide a forma do armazenamento de
um campo: `field_form` devolve `Plain`, `PlainLate`, `Accessors`,
`LateAccessors` ou `LateHelper`. Ela é consultada por todos os leitores:
- o emissor (`emit_class`, que deriva o armazenamento e a virtualidade dela);
- `super.x` (`expr.rs`, `super_field_storage`);
- a leitura e a escrita no lugar (`accessor_inline::plain_field`);
- o *setter* checado (`checked_setter_key`).

Antes, cada um repetia a decisão com variações. Por exemplo, `super_field_storage`
e `accessor_inline` não consideravam os nomes de supertipo nativo, e o
*setter* checado repetia a condição do *helper*. Dentro de `field_form`, um
campo só é propriedade simples se nenhum acessor com a sua chave pode estar
na cadeia de protótipos:
- nome privado: `private_field_is_virtual`, que ganhou
  `overrides_at_mixin_application` e já tinha
  `checked_field_of_implemented_class` (16.22). A condição nova vale quando
  o *mixin* declara o nome e uma classe onde ele é aplicado tem, acima da
  aplicação, um membro ou um encaminhador de `noSuchMethod` com esse nome:
  na cadeia da superclasse ou num *mixin* aplicado antes;
- campo público de enum: `enum_field_shadowed`. Ela procura um membro de
  mesmo nome num *mixin* do enum ou acima dele, em `_Enum`, em `Object` (o
  *getter* `runtimeType`), ou entre os encaminhadores de `noSuchMethod` do
  enum;
- outro campo público: `own_sdk::non_virtual_field` e os nomes de supertipo
  nativo, como antes.

Um `late` privado sem inicializador também não usa mais o *helper*
`dart.lateFields` quando é covariante checado e sobrescreve um membro. Uma
escrita pelo supertipo chega ao *setter* dele, e o do *helper* não checa
(16.22). Linha `late implementado` do caso 371.

**Por que é correta.**
1. **A forma nova só troca propriedade simples por par de acessores**, e só
   onde há acessor de mesma chave acima. O par de acessores é a forma geral
   do campo virtual: o *getter* e o *setter* de cada classe ficam no seu
   protótipo, sobre um armazenamento com chave própria (`C.x`). A escrita do
   construtor vai ao armazenamento, e uma escrita de fora vai ao acessor mais
   baixo da cadeia, como manda a regra do Dart para o membro mais específico.
2. **As otimizações não mudam.** B2 (`trusted_plain_late`), `late_once` e
   `accessor_inline` exigem classe comum e não *mixin*
   (`ClassKind::Class` e `!is_mixed_in`). Elas nunca se aplicavam aos
   campos afetados, que são de *mixin* ou de enum. `field_writes` conta pelo
   nome. A condição nova de `private_field_is_virtual` só a torna verdadeira
   em mais casos.
3. **Os leitores concordam por construção.** Todos leem `field_form`.
   `late_once` e `trusted_plain_late` são entradas de `field_form` (via
   `plain_late`), então usam a virtualidade de base, `private_field_is_virtual`
   e `non_virtual_field`. É a mesma que `field_form` usa.

**Casos excluídos.**
- Campo de enum público que só implementa um membro de interface, sem
  `noSuchMethod`: não há acessor na cadeia, e o campo continua propriedade
  simples.
- Campo de *mixin* nunca aplicado: não é instanciado.

**Caso.** `corpus/js/373_campo_sob_acessor_herdado.dart`. Ele cobre:
- `mixin class` com `final` sobre o campo, inclusive `super._a`;
- `mixin` com campo gravável sobre campo, e com campo sobre getter;
- dois *mixins* (o segundo com `final` sobre o campo do primeiro);
- `mixin ... on A`;
- enum com *mixin* de getter privado, com *mixin* de get/set público e com
  *mixin* de getter público;
- enum com encaminhador de `noSuchMethod` privado e público, mais `values`,
  `name` e `index`;
- *mixin* com campo sobre um encaminhador de `noSuchMethod` da classe onde é
  aplicado (o membro vem de `implements`);
- enum com campo `runtimeType`.

O HEAD (e32bda83) erra 8 das 13 linhas em `-O2`, e da mesma forma nos
outros níveis. A correção passa em desenvolvimento, `-O1`, `-O2` e `-O4`. O
caso declara `// ddc-wrong:`. O DDC 3.6.2 erra três linhas: deixa
`z._a = 5` mudar o `final` da `mixin class`, e deixa o *setter* de
`noSuchMethod` mudar o `final` do enum.

**Auditoria.** A auditoria independente compilou os 316 programas do corpus
com o HEAD e com a correção, em `-O1`, `-O2` e `-O4`: só o 373 muda. O
synth1000 e um programa pesado de SDK também saem idênticos. Ela achou três
casos vizinhos que o HEAD também errava, corrigidos acima e postos nos casos:
- o encaminhador de `noSuchMethod` acima da aplicação do *mixin*;
- o campo de enum sob o `runtimeType` de `Object`;
- o `late` covariante implementado com o *helper*.

Fora do escopo: um enum que declara um campo `name` e é lido estaticamente
dá o `name` da extensão `EnumName` (resolução de membro, não armazenamento),
no HEAD também. Fica na lista, ao lado da leniência de `name`.

**Segunda auditoria.** Ela confirmou as três correções e comparou de novo o
corpus inteiro, HEAD contra correção: em `-O1` e `-O2` mudam só 371 e 373, e
em `-O4` só 373. Ela achou mais um caso vizinho, antigo, só em
desenvolvimento: um campo `final` privado sob o encaminhador de
`noSuchMethod` de um *setter* da subclasse, ou da classe que aplica o
*mixin* (o *setter* vem de uma interface). A gravação do construtor caía no
encaminhador e dava `JSNoSuchMethodError`. A causa era que
`private_nsm_field_conflict` só via esses encaminhadores com o SDK próprio,
porque o conjunto ficava no cache do modo SDK. O conjunto agora é um fato do
programa (`Ctx::nsm_accessor_forwarders`), calculado uma vez e usado pelos
dois modos. A produção lê o mesmo conjunto de antes. O 373 ganhou as duas
linhas (`final sob encaminhador` e `final de mixin sob encaminhador`).

Fica de fora uma mudança de comportamento. A escrita de um valor de tipo
errado num `late final T` genérico (`LF<Object> lf = LFY<int>(); lf._f =
's'`) agora lança `TypeError` em desenvolvimento e em `-O1`/`-O2` quando a
classe tem um implementador. Antes, no campo privado, não lançava. O
`dart2js -O2` lança; a VM e o DDC aceitam, o que é um furo de soundness: a
leitura por `LF<int>` devolve uma `String`. A checagem completa de
`late final` covariante (campo próprio e herdado, privado e público, com e
sem implementador) vem num patch próprio, com o marcador `vm-wrong` no
corpus.

**Efeito no JS dos apps.** Nenhum: em `-O2` e em `-O4`, o diag, a suíte, o
showcase, o synth100 e o synth1000 saem idênticos byte a byte ao HEAD,
inclusive as partes diferidas. Tamanho e execução não mudam. O tempo de
compilação do synth1000 em `-O4` também não muda (11,06 s nos dois, 3
rodadas).

### 16.24 Escrita dinâmica num campo `final` que sobrescreve um membro gravável

Defeito de correção, não de velocidade. Existia desde o emissor inicial e
aparece em desenvolvimento e em produção, em todos os níveis. O DDC 3.6.2
tem o mesmo defeito: o *runtime* é o dele.

**Sintoma.** Um campo `final` que sobrescreve um campo (ou um *setter*) de
uma superclasse ou de um *mixin* não tem *setter* próprio: a escrita chama o
*setter* herdado, também por `dynamic`. Com `dynamic b = B(); b.x = 5`, a VM
e o dart2js guardam 5 no campo de `A`, e `b.x` continua dando o `final`. O
dartforge lançava `NoSuchMethodError`. Pelo tipo estático (`A a = B();
a.x = 5`) já estava certo: a escrita vai direto ao *setter* de
encaminhamento (`set x(v) { super.x = v; }`).

**Causa.** A escrita dinâmica do *runtime* (`dput`) procura o tipo do
*setter* (`getSetterType`): primeiro nas entradas de *setter* da assinatura
da classe e das de cima, depois nas entradas de campo, e só aceita um campo
que não seja `isFinal`. A classe com o `final` tem só a entrada de campo,
com `isFinal`, e ela esconde a entrada de campo gravável da superclasse. Um
*setter* explícito acima (`set z(int v)`) já funcionava, porque a entrada
de *setter* herdada vem antes das entradas de campo.

**Correção** (`module.rs`, assinaturas da classe). Um campo `final` com
acessores, que não declara *setter* próprio, ganha uma entrada de *setter*
quando herda um *setter* concreto. O tipo é o desse *setter*, instanciado
para a classe (`inherited_setter_ty`). A busca segue a cadeia de protótipos
acima da classe:
- os *mixins* da classe, do último aplicado para o primeiro;
- depois cada superclasse, primeiro os membros dela e depois os *mixins*
  dela, do último para o primeiro.
De cada *mixin* contam só os membros que ele declara. Interfaces, cláusulas
`on` e membros abstratos não estão na cadeia e não contam. Um campo conta
quando tem *setter*: não `final`, ou `late final` sem inicializador. O tipo
do *setter* implícito de um campo é o do campo. Os parâmetros de tipo do
declarante são substituídos pelos argumentos que a classe lhe dá
(`as_super`).

O mesmo vale para um campo `final` declarado por um *mixin* aplicado
(`mixin MF on A { final int x = 2; }`, `class C extends A with MF {}`). A
entrada vai para a assinatura da classe que aplica, porque o *setter* é o
que está abaixo daquele *mixin* na cadeia dela. Não há entrada quando um
membro com o mesmo nome na classe ou num *mixin* aplicado depois esconde o
campo, nem quando o próprio *mixin* declara o *setter* (a entrada dele já
existe).

Um nome privado só é o mesmo membro dentro da biblioteca. Por isso a busca
pula as classes de outras bibliotecas quando o nome é privado. Pelo mesmo
motivo, o campo privado de um *mixin* de outra biblioteca fica sem entrada,
porque a chave é da biblioteca do *mixin*.

**Por que é correta.** O argumento exige quatro condições.
1. **A entrada só existe quando há o *setter* de encaminhamento, e ele
   chega a um *setter* concreto.** O encaminhador `set x(v) { super.x = v; }`
   é emitido quando a superclasse ou um *mixin* tem o *setter*
   (`forward_setter`), e em desenvolvimento sempre. Um *setter* concreto na
   cadeia faz `forward_setter` verdadeiro. O `dput` faz `obj[x] = v`, que
   chama o encaminhador. O `super.x = v` dele sobe pelo protótipo e chega
   ao primeiro acessor `x` acima, que é o *setter* concreto achado pela
   busca. Os membros abstratos e de interface não têm acessor no protótipo,
   e por isso a busca também os ignora. Sem *setter* concreto acima não há
   entrada, e a escrita continua `NoSuchMethodError`, como na VM (classe
   `R` e `late final` com inicializador sem nada acima).
2. **O tipo é o que o *setter* chamado aceita.** O `dput` checa o valor
   contra a entrada antes de escrever. A entrada tem o tipo do parâmetro do
   *setter* concreto que o encaminhador alcança: não o do `final`
   (`final int n` sobre `num n` aceita `1.5`), não o de um *setter*
   abstrato ou de interface mais estreito no caminho
   (`set sx(covariant int v);`), e não o de uma superclasse abaixo de um
   *mixin* dela. Um parâmetro de tipo do declarante vira o argumento da
   classe (`H extends G<int>`: `int?`). Um parâmetro da própria classe fica
   para a instância (`P<U> extends G<List<U>>`: a entrada é a função
   `_ti => …`, como as demais).
3. **Não esconde um *setter* próprio.** Se a classe declara o *setter*
   (`final int x; set x(int v)`), a entrada dela já existe e a nova não é
   posta. Campos `late` sem inicializador e os do *helper* `dart.lateFields`
   têm *setter* próprio e também ficam de fora.
4. **Só a assinatura muda.** O código das classes, os acessores e as
   análises que contam escritas (`field_writes`, `late_once`) não mudam. A
   entrada passa pelo mesmo filtro de liveness das outras
   (`signature_live`): sem escrita ou leitura dinâmica do nome, ela some em
   produção.

**Casos excluídos.**
- Campo privado de um *mixin* de outra biblioteca (JS10): não precisa de
  entrada, e a escrita chega ao *setter* herdado. O que esconderia a entrada
  de *setter* de uma classe acima seria outra entrada de *setter* com a mesma
  chave, e o `dput` só lê as de campo depois de todas as de *setter*. O campo
  privado de um *mixin* com um membro de mesmo nome acima da aplicação é
  sempre um par de acessores (`overrides_at_mixin_application`), e a entrada
  de campo dele tem a chave do armazenamento, uma por classe
  (`private_sym(…, "M._p")`), que nunca é a do membro. Do lado de cima vale o
  mesmo (`overridden_in_library`, `applied_below`): o membro sobrescrito tem
  acessores e entrada de *setter*. Sem *setter* acima, a escrita dá
  `NoSuchMethodError`, como na VM. Caso 651.
- Encaminhador de `noSuchMethod` acima no lugar do *setter* (JS11): a classe
  concreta que deixa o *setter* abstrato declara o encaminhador e a entrada
  dele na própria assinatura. O `dput` a encontra pela cadeia, o encaminhador
  do campo `final` faz `super.x = v`, e o acessor alcançado é o do
  `noSuchMethod`. Uma classe abstrata com `noSuchMethod` não tem encaminhador,
  e a subclasse concreta dela tem. Caso 652.

**Casos.** `corpus/js/375_escrita_dinamica_em_campo_final/` cobre,
em todos os níveis:
- campo sobre campo, *mixin*, e superclasse genérica com `null`;
- tipo do *setter* mais largo que o do `final`, e dois *mixins* (vale o
  último);
- `late final` acima (a segunda escrita lança `LateError`);
- *setter* declarado na própria classe, e subclasse genérica;
- nenhum *setter* acima (`NoSuchMethodError`), e `noSuchMethod` que não é
  chamado;
- a escrita pelo supertipo;
- da auditoria: o *mixin* de uma superclasse antes da própria superclasse,
  um *setter* de interface ou abstrato mais estreito acima do concreto,
  `late final` com inicializador no caminho (com e sem *setter* acima), o
  `final` declarado pelo próprio *mixin*, o *mixin* com `final` e *setter*
  próprios, e o `final` privado sobre o membro de mesmo nome de outra
  biblioteca (`l375_lib.dart`), inclusive a escrita feita por ela.

`corpus/js/376_escrita_dinamica_tipo_do_setter_herdado.dart`: o valor de
tipo errado lança `TypeError` (`int`, genérico, *mixin* genérico,
subclasse genérica e `final` do *mixin*). O dart2js `-O4` tira essas
checagens, então o 376 fica fora dos níveis 3 e 4 (`production_levels.tsv`).
Os dois declaram `// ddc-wrong:`.

**Auditoria.** A primeira versão buscava o *setter* com `lookup_member`. Essa
busca em largura sobre os supertipos põe a superclasse antes dos *mixins*
dela e vê interfaces e membros abstratos. Por isso ela errava o tipo em três
programas que o HEAD acertava. Também tomava `late final` com inicializador
por *setter*, por causa do caso especial de `declared_member`. A auditoria
achou ainda o `final` declarado num *mixin*, que o HEAD também errava. Os
cinco casos estão no 375 e no 376. A segunda rodada achou mais três
regressões, já corrigidas e postas no 375:
- o *mixin* que declara o `final` e o próprio *setter*;
- o nome privado comparado como texto, sem a biblioteca, nos campos da
  classe e nos de *mixin*. Um `final _z` sobre um `_z` de outra biblioteca
  ganhava entrada, e a escrita dinâmica criava uma propriedade própria que
  escondia o `final`.

A terceira rodada não achou regressão: partes (`part`), o mesmo `_x` em três
bibliotecas, *mixin* privado com campo público sobre classe de outra
biblioteca e `late final` com inicializador num *mixin* dão a saída da VM.
Ela notou um resto da comparação por texto: um *mixin* posterior de outra
biblioteca com um getter de mesmo nome privado escondia a entrada do `final`
de um *mixin* anterior. A saída já era a da VM, mas a regra agora é a mesma
dos outros pontos (um nome privado de outra biblioteca não esconde), e o
caso `QThenLib` está no 375.

O `forward_setter` de produção (JS12) também decide pelo que está de fato na
cadeia (`reaches_setter_above`): um *setter* concreto acima, um que o emissor
escreve (a conferência de um covariante, `setter_stubs`) ou o encaminhador de
`noSuchMethod` de uma superclasse. Só um membro abstrato ou um `late final`
com inicializador acima não bastam mais, e o encaminhador que ninguém alcançava
deixou de ser emitido. Num *mixin*, ou numa classe aplicada como *mixin*, o que
está acima muda com a aplicação: ali vale qualquer membro dos supertipos, como
antes. Caso 653.

**Efeito no JS dos apps.** Nenhum: em `-O2` e em `-O4`, o diag, a suíte, o
showcase, o synth100 e o synth1000 saem idênticos byte a byte ao HEAD,
inclusive as partes diferidas. No corpus, o JS só muda no 370 (duas
entradas de assinatura do `_a` privado), no 375 e no 376.

### 16.25 Campo `late` privado gravado pelo construtor, no *helper* `dart.lateFields`

**Sintoma.** Em `-O1`, `-O2` e `-O4`, um campo `late` privado sem
inicializador iniciado pelo construtor perdia o valor:

```dart
class D {
  late final int _d;
  D(int v) : _d = v;
  int get d => _d;
}
```

`D(1).d` lançava `LateInitializationError`, e uma segunda escrita era
aceita sem `LateError`. O mesmo valia para o parâmetro `this._d`, para um
construtor redirecionado, para `super._d` (o construtor da superclasse grava),
para o `late` não final e para os tipos anuláveis e genéricos. O
desenvolvimento estava certo. Nenhum programa do corpus nem app pegava o
caso. Quando todo construtor grava o campo e nada mais grava, o campo vira
propriedade comum (16.13), e nas views do ngx ele cai em 16.12. O defeito
só aparecia quando o campo ficava no *helper*: uma escrita fora do
construtor, um construtor que não grava, ou um campo não final regravado.

**Causa.** Na forma `LateHelper`, o par `get`/`set` vem de
`dart.lateFields`, no protótipo, sob a chave do nome privado (`"_d$1"`). O
valor fica sob um símbolo do próprio *helper*. O `FieldInfo` desses campos
não tinha `storage`, e o construtor (`field_target`) caía no ramo do nome
público: gravava `this._d`, uma propriedade que ninguém lê.

**Correção.** O `storage` do `FieldInfo` de um campo `LateHelper` passa a
ser a chave do par do *helper*, calculada uma vez, no mesmo ponto que lê
`field_form`. A chamada `dart.lateFields` e a entrada da assinatura de
campos tiram a chave desse `storage`, sem recalcular. O construtor grava
`this["_d$1"] = v`, que chama o *setter* do *helper*. Também foi achado
um segundo defeito: um campo `LateHelper` sobrescrito na própria
biblioteca. Para ele, a mesma escrita chamaria o *setter* da subclasse, não
o armazenamento do campo. Antes ela também se perdia em `this._d`. Agora
`field_form` só escolhe o *helper* para um campo que não é virtual
(`private_field_is_virtual`). O campo virtual fica com os próprios
acessores (`LateAccessors`), com o armazenamento num símbolo da classe,
gravado direto pelo construtor, como no desenvolvimento.

**Por que é correta.** O argumento exige três condições.
1. **Toda escrita do construtor passa pelo *setter* do *helper*.** O par é
   um acessor no protótipo da classe. Em JS, uma atribuição a uma chave
   cujo acessor está na cadeia de protótipos chama o *setter*, sem criar
   propriedade própria. O *setter* grava no símbolo que o *getter* lê e,
   no `final`, lança `LateError` se o símbolo já existe.
2. **Nada acima da classe tem acessor com a chave.** A chave é o nome
   privado da biblioteca. Um campo virtual, sobrescrito ou que sobrescreve,
   não usa o *helper* (correção acima). Assim, a primeira definição
   encontrada a partir da instância é o par do próprio campo, também para
   uma instância de subclasse, inclusive de outra biblioteca, que não vê o
   nome.
3. **Os outros pontos que gravam o campo já usavam essa chave.** As
   escritas de expressão (`this._d = v`, `o._d = v`, compostas) e o
   `super._d` usam a chave do membro privado (`expr.rs`). Os inicializadores
   de campo e os `null` do construtor (`emit_field_inits`,
   `emit_field_inits_in_constructor`) pulam os campos do *helper*, que não
   têm inicializador. Os tipos de extensão não têm campos `late`.

**Casos excluídos.** Não há outra forma de gravar o campo no construtor.
Uma classe `const` não pode ter campo `late final`. Os enums não podem ter
campo `late`. Um `mixin` não usa o *helper*. Uma `mixin class` não tem
construtor que grave campo. Por isso fica de fora o único caso em que um
campo do *helper* é sobrescrito sem que `private_field_is_virtual` o veja:
a `mixin class` estendida e também aplicada abaixo (`class E extends MC`,
`class F extends E with MC`), ou aplicada duas vezes. A VM tem ali dois
armazenamentos, e o dart2js e o DDC têm um só. Desde a JS14 o dartforge
também tem dois (16.35), e os campos de um *mixin* repetido são sempre pares
de acessores. O construtor primário (3.13) grava pelo mesmo `field_target` e
pula o *helper* nos inicializadores, mas não há oráculo 3.13 no corpus para
ele.

**Casos.** `corpus/js/377_late_gravado_pelo_construtor/` (com
`l377_lib.dart`) cobre, em todos os níveis:
- a lista de inicialização, o parâmetro `this._d`, o construtor
  redirecionado e o `super._b` (formal e por `super.list`);
- o `final` e o não final, o campo com inicializador regravado pela lista,
  os tipos anuláveis com `null`, e a classe genérica;
- a segunda escrita depois do construtor (`LateError` no `final`) e a
  escrita depois de um construtor que não grava;
- a `mixin class`, o campo `trusted` (16.12) e o campo de 16.13;
- o campo de outra biblioteca, também por uma subclasse do programa;
- um campo que ninguém lê;
- o campo sobrescrito na biblioteca, com *getter*/*setter* e com campo, e o
  `super._n`.

No HEAD, `-O1`, `-O2` e `-O4` divergiam da VM em 27 linhas. Com a correção,
todos os modos dão a saída da VM.

**Efeito em `-O4` num programa não sólido.** Os acessores próprios usam
`null` como "não iniciado", e o *helper* usa a presença do símbolo. Em
`-O4`, sem a checagem implícita, um `null` gravado num `late Object`
privado virtual agora lê `LateError`. No HEAD e no dart2js `-O4`, a leitura
dava `null`. Em `-O1`/`-O2` e na VM, a escrita já lança `TypeError`. O
programa é indefinido pelo contrato de `-O4`, e o mesmo contraste já
existia entre o *helper* e os outros `LateAccessors` (campo com
inicializador, campo de *mixin*).

**Auditoria.** Foram 143 programas adversariais, mais o 377, com as formas
de construção, campos anuláveis, genéricos e sobrescritos, mixins, `implements`,
`late:trust`/`late:check`, leituras por `super`/`dynamic` e a minificação.
Todos dão a saída da VM em `-O1`, `-O2`, `-O4` e dev (onde o dart2js
`-O4` diverge da VM, o `-O4` segue o dart2js). No HEAD, 55 deles divergiam.
Os achados viraram as notas acima (`-O4` não sólido, `mixin class`
aplicada sobre si, construtor primário). A auditoria também achou uma
colisão antiga: a chave mutilada de um armazenamento (`_#P#_a` vira
`_$P$_a$1`) pode ser igual à de um campo do usuário chamado `_$P$_a`. O
patch leva os campos virtuais sem inicializador para essa forma. A colisão
pede um nome de usuário com `$` nesse formato e vem da mutilação de nomes,
não da forma do campo. Fica na lista (`docs/PENDENCIAS.md`, JS13).

**Efeito no JS dos apps.** Nenhum: em `-O2` e em `-O4`, o diag, a suíte, o
showcase, o synth100 e o synth1000 saem idênticos byte a byte ao HEAD,
inclusive as partes diferidas. Não há tempo de execução a medir. No corpus,
o JS muda só onde um campo `late` privado sem inicializador é virtual: ele
sai do *helper* para os próprios acessores (297, 357, 369, 370 e, em `-O4`,
371). A saída desses programas não muda.

### 16.26 `late final` covariante: a escrita checada como em qualquer campo covariante

Defeito de correção, não de velocidade. A VM 3.6.2 (e a 3.14.5) e o DDC
também erram aqui; o `dart2js -O2` acerta.

**Sintoma.** Num `late final T _f` sem inicializador, cujo tipo usa um
parâmetro de tipo da classe, a escrita por um supertipo com um valor de tipo
errado (`A<Object> a = A<int>(); a._f = 's'`) não lançava `TypeError` em
produção quando o campo ficava no *helper* `dart.lateFields` (privado, sem
implementador). Também não lançava quando o campo já tinha valor: o par de
acessores testava "já inicializado" antes do tipo e dava `LateError`. O
`dart2js -O2` dá `TypeError` nos dois casos.

**A VM viola a linguagem.** O *setter* implícito de um campo cujo tipo usa
um parâmetro de tipo da classe tem parâmetro covariante por classe, e tem
de checar o argumento, seja o campo `final` ou não. A VM checa um `late T`
não final e um `T?` comum, mas não um `late final T`. Depois da escrita, a
leitura por `A<int>` devolve uma `String` de um *getter* de tipo `int`: é
um furo de soundness, visível no próprio caso. A inferência que vamos
portar confia no tipo dos campos, então depende dessa checagem. Pela
escrita dinâmica, a VM checa.

**Correção** (`module.rs`):
1. `checked_setter_key` aceita `late final` sem inicializador, que é
   gravável uma vez. A escrita por um receptor que não é `this` passa pelo
   *setter* checado à parte (16.22), que checa o tipo e então grava pela
   chave do campo. Com o *helper*, essa gravação vai ao *setter* do
   *helper*, que lança `LateError` na segunda vez.
2. `late_accessors`: a checagem covariante vem antes do teste de "já
   inicializado", como no `dart2js -O2`. Variáveis `late` locais e
   estáticas não têm checagem, e nelas nada muda.
3. `checked_field_of_implemented_class` usa o mesmo predicado de
   `checked_setter_key` (`assignable_field`: não `final`, ou `late final`
   sem inicializador). Antes ele exigia `!final`. Com isso, um `late final`
   privado de uma classe implementada fora da cadeia de protótipos ficava
   no *helper*, sem checagem: o caso típico é um *fake* com
   `noSuchMethod` em outra biblioteca. Agora o campo fica com o par de
   acessores, cujo *setter* checa. Achado da auditoria.

**Por que é correta.** O argumento exige três condições.
1. **Toda escrita externa é checada.** As formas de um `late final` são as
   de `field_form`. Par de acessores (`LateAccessors`): o *setter* checa,
   agora antes do teste. *Helper* e propriedade simples (`LateHelper`,
   `PlainLate`): a escrita por outro receptor vai ao *setter* checado, pela
   mesma regra de 16.22. Escrita por `this` não precisa de checagem, porque o
   tipo estático do valor já é o do campo. Escrita dinâmica: o `dput` checa
   pela assinatura, como antes.
2. **A ordem dos erros é a do `dart2js -O2`.** Valor de tipo errado dá
   `TypeError`, com ou sem valor anterior. Valor certo numa segunda escrita
   dá `LateError`.
3. **Em `-O3`/`-O4` nada muda.** As checagens de parâmetro saem nesses
   níveis (`covariant_checked_field`), como no `dart2js`. O caso fica fora
   desses níveis pela linha de `production_levels.tsv`.

**Casos excluídos.**
- `late final` com inicializador não tem *setter*: a escrita estática é
  rejeitada, e a dinâmica dá `NoSuchMethodError` (linha do caso).
- A escrita de um valor errado no campo privado pelo próprio implementador
  de outra biblioteca (o encaminhador de `noSuchMethod` de um membro
  privado inacessível) é o defeito antigo da nota da 16.22. A VM checa o
  valor antes e dá `TypeError` em `late T` e em `T?`. No `late final` ela
  dá `NoSuchMethodError` só porque não checa esse *setter*, que é o defeito
  deste caso. O `dart2js -O2` dá `TypeError` nos três. O dartforge dá
  `NoSuchMethodError` nos três, antes e depois deste patch. Fica na lista
  (`docs/PENDENCIAS.md`, JS15).
- O backend nativo, fora deste patch: ele já dava o `TypeError`. A referência
  dele era a VM; hoje é a saída esperada, como nos outros modos.

**Harness: o marcador `vm-wrong`.** É simétrico ao `ddc-wrong`. O
`// vm-wrong: motivo` declara que a VM viola a linguagem no programa. A
referência de todos os modos passa a ser a saída esperada versionada, ao
lado da entrada (`<nome>.expected.txt`; num diretório,
`main.expected.txt`). Isso vale para o desenvolvimento, a produção e o
nativo (AOT e JIT). Há quatro falhas:
1. o arquivo da saída esperada falta ou está vazio;
2. a VM passou a dar a saída esperada (marcador obsoleto);
3. existe um `.expected.txt` sem o marcador no cabeçalho, ou com outro nome
   (`dir/<dir>.expected.txt`, ou `<dir>.expected.txt` ao lado do
   diretório);
4. o `dart2js -O2` não dá exatamente essa saída, e é ele que sustenta o
   marcador.

As três primeiras só precisam da VM. Por isso o relatório comum também as
aplica (`marker_failure`): a linha `VMWRONG!` diz o motivo, o
programa sai como `FAIL` e não conta no placar, e a execução falha mesmo
para um programa de `PENDENTES`. A CI as pega no relatório de
desenvolvimento e de produção. Um `.expected.txt` solto, sem programa de
mesmo nome, não é visto. A quarta roda o
`dart2js` e fica no `verify` e no teste `ddc_matches_dart_run` da prova
(`check_marker`). O passo `verify` da CI pesada só registra o resultado,
como para os outros oráculos. Testes de unidade cobrem as quatro falhas,
o relatório sem `dart2js`, a referência do nativo e o programa sem
marcador. O cabeçalho é lido como os outros marcadores (nas 20 primeiras
linhas), e um BOM antes do comentário não esconde o marcador.

**Harness: o marcador `sdk-wrong`.** O `vm-wrong` exige que o `dart2js`
imprima a saída certa. Quando a VM, o `dart2js` e o `dartdevc` erram os três,
o cabeçalho é `// sdk-wrong: UPnn, motivo`. A referência é a mesma: a saída
esperada ao lado da entrada, em todos os modos. O marcador é só para quando
o texto da especificação decide sozinho; na dúvida, o projeto segue as
ferramentas oficiais. O harness confere:
1. o texto começa com o número do defeito e cita a especificação
   (`specification`) com o título de uma seção entre aspas;
2. o número existe em `docs/BUGS-DART-UPSTREAM.md` (`### UPnn`);
3. não há `vm-wrong`, `ddc-wrong` nem `diverge-ddc` no mesmo cabeçalho;
4. as três ferramentas rodaram e nenhuma deu a saída esperada. Uma delas pode
   recusar o programa ou parar no meio, mas ferramenta que falta ou que passou
   do tempo não vale. Quando uma passa a dar a saída certa, a mensagem manda
   trocar o marcador por `vm-wrong` ou retirá-lo.

O relatório comum não roda o `dart2js` nem lê o registro: aplica o resto
(linha `SDKWRONG!`), sem comparar o DDC com a VM nesses programas. O `verify`
e o teste `ddc_matches_dart_run` aplicam tudo. O teste
`sdk_wrong_markers_name_registered_defects` confere o texto e o número em todo
o corpus sem precisar do Dart.

Limites do formato. A saída esperada é só a saída padrão, com código 0 e
sem stderr. O mesmo arquivo serve ao desenvolvimento, a `-O1` e a `-O2`.
Então o programa não pode terminar com exceção não capturada. Também não
pode imprimir mensagens de `LateError` com o nome do campo (`-O1` e o
desenvolvimento mantêm o nome, `-O2` e o `dart2js -O2` o omitem), nem nomes
de tipo, que o `dart2js` minifica. O 374 classifica os erros por isso. Use
o marcador só com um argumento escrito de que a VM viola a linguagem.

**Caso.** `corpus/js/374_late_final_covariante/`, com `main.dart`,
`l374_lib.dart` e `main.expected.txt` (a saída do `dart2js -O2`). Cobre o
campo próprio, o herdado, o de classe com implementador, o do implementador
e o de *mixin*, privados e públicos. Cobre também o campo privado de uma
classe da biblioteca que um *fake* de outra biblioteca implementa. Cobre também a segunda
escrita com tipo errado e com tipo certo, a escrita dinâmica e o
`late final` com inicializador. Em `-O3`/`-O4` fica fora
(`production_levels.tsv`, `parameter check`).

**Efeito no JS dos apps.** Em `-O4` (o build de produção do ngx_next) o
diag, a suíte, o showcase, o synth100 e o synth1000 saem idênticos byte a
byte, inclusive as partes diferidas. Em `-O2`, o diag, a suíte e o showcase
também saem idênticos. O synth100 e o synth1000 ganham um método, o
*setter* checado de `_QuerySignal._signal` (`late final Signal<R>`):
gzip somado, com as partes, 181.211 → 181.227 bytes (+16) e 829.778 →
829.800 (+22). O método nunca é chamado: a única escrita do campo é a do
construtor, por `this`, que continua propriedade direta. A execução não
muda.

### 16.27 Membro de instância ganha de extensão: o `name` do enum

Defeito de correção. O `name` de um enum é a extensão `EnumName` de
`dart:core` (o `Enum` só tem `_name`). O modelo põe em todo enum um *getter*
sintético `name`, sem nó e sem campo, para os *back ends*. Um membro que o
enum declara com esse nome é membro de instância e ganha da extensão. Quatro
pontos não faziam essa distinção:

1. **Campo `name`** (`enum N { x('y'); const N(this.name); final String
   name; }`): `N.x.name` dava `x` em todos os modos, e a VM dá `y`. O caso
   especial de `Ctx::declared_member` (`ctx.rs`) pulava o sintético pelo
   teste "sem nó". Só que o *getter* implícito de um campo também não tem
   nó. Agora o teste exige também `kind == Getter` e nenhum campo. O mesmo
   teste da análise (`override_checks.rs`, `in_interface`) tomava o campo
   pelo sintético e aceitava um `static set name` no mesmo enum, que a VM
   recusa (`conflicting_static_and_instance`).
2. **Método `name`** (`String name() => …`): a análise recusava `M.m.name()`
   e o *tear-off* (`invocation_of_non_function_expression`). O membro
   declarado substitui o sintético em `instance_members`, e o sintético ia
   para `shadowed_instance_members` como declaração duplicada. A regra de
   duplicata ("métodos; acessores de campo; acessores escritos") punha o
   *getter* sintético de volta. Agora o `outline` não registra o sintético
   como sombreado (`synthetic_member`).
3. **Extensão de plataforma contra extensão do usuário.** Quando duas
   extensões se aplicam e só uma é de biblioteca de plataforma, a outra é
   mais específica (`_isMoreSpecific`). A inferência já seguia essa regra. A
   escolha própria do emissor (`find_extension_member`) e a resolução de
   `scope.rs` olhavam só o tipo `on`. Com uma `extension on Object { String
   get name }` do usuário em escopo, `e.name` num `Enum` saía `EnumName`.
4. **O sintético na interface da análise.** A interface de um enum
   (`inheritance.rs`, `declared`) já tirava o `index` sintético, mas não o
   `name`. Então, num enum sem `name` próprio, `P.plain.name` era membro
   `String` para a análise e nem consultava as extensões. Agora o `name`
   sintético também sai da interface. A leitura passa pela resolução de
   extensões (a `EnumName`, ou a do usuário que se aplica), como na VM.
   Efeitos: a ambiguidade entre duas extensões do usuário é acusada, um
   `name` de extensão do usuário com outro tipo (`int`, função, método)
   tipa e roda, o *setter* e a escrita composta por extensão são aceitos,
   e um enum que só declara `set name`, ou que implementa uma interface
   com `name` sem declará-lo, é recusado como na VM. Sem essa mudança, a
   regra de plataforma do item 3 fazia o emissor chamar a extensão do
   usuário enquanto a análise tipava o sintético: valor de um membro com o
   tipo de outro.

**Por que é correta.**
1. **O sintético é reconhecido sem ambiguidade.** Só o modelo cria função
   sem nó e sem campo (`index` e `name` do enum). Um *getter*, método ou
   campo declarado tem nó ou campo.
2. **A busca de membro de instância vem antes da de extensão.** O emissor
   e a análise já faziam isso para qualquer outro nome: classe, *mixin*,
   tipo de extensão e variável de tipo limitada saíam certos na sonda.
   Com o sintético fora do caminho, o `name` declarado segue a mesma
   regra.
3. **A regra de plataforma é a da especificação** e a do analisador (a
   mesma de `most_specific_extension` na inferência). Ela só decide quando
   exatamente uma das extensões é de plataforma, e só entre extensões que
   já se aplicam.

**Casos excluídos.** O `index` sintético não muda: um enum não pode
declarar `index`. Dois defeitos antigos vistos na auditoria ficam na lista:
o campo `final` com *setter* explícito de mesmo nome (`docs/PENDENCIAS.md`,
JS17) e o desempate "instanciado aos limites" que falta ao emissor (JS18).

**Casos.** `corpus/js/378_membro_de_instancia_ganha_de_extensao/` (com
`l378_lib.dart`) cobre, em todos os níveis:
- campo, *getter* e método `name` no enum, pelo tipo do enum, por `Enum`,
  por `dynamic`, por variável de tipo limitada, por `?.` e por tipo de
  extensão que implementa o enum;
- *tear-off* do método;
- *mixin* `on Enum` que declara `name`;
- campo que implementa um *getter* de interface;
- tipo de extensão sobre `Enum` com o próprio `name`;
- enum sem `name` (a extensão, e `NoSuchMethodError` por `dynamic`);
- extensão do usuário sobre o tipo do enum;
- membros de extensão `on Object` contra membros de classe, *mixin*, tipo
  de extensão e variável de tipo limitada (*getter*, método, operador e
  *tear-off*);
- a extensão `on Object` do usuário, que ganha da `EnumName` na biblioteca
  onde está em escopo (`l378_lib.dart`).

`corpus/js/379_enum_campo_name_e_estatico_erro.dart`: o `static set name`
ao lado do campo é erro de compilação.

No HEAD, o 378 divergia da VM em todos os modos e não compilava por causa
do método.

**Auditoria.** A auditoria rodou 69 programas (acessos ao `name` por todos
os tipos de receptor, padrões, `byName`/`asNameMap`, extensões do SDK
contra as do usuário com `show`/`hide`/prefixo, e erros de compilação
esperados). Ela achou o defeito do item 4, que a regra de plataforma
tornava visível: `[P.plain.name] is List<int>` com uma extensão `int get
name` do usuário. Achou também a ambiguidade aceita em silêncio, o *setter*
por extensão recusado e quatro programas inválidos aceitos. Todos esses
agora dão o resultado da VM. Dos 69, só diferem o JS17, o JS18 e uma
diferença de plataforma (`identical` entre *strings* concatenadas).

**Efeito no JS dos apps.** Nenhum além do da 16.26 (o *setter* checado de
`_QuerySignal._signal` no synth100 e no synth1000 em `-O2`): em `-O4` os
cinco apps saem idênticos byte a byte ao HEAD, e em `-O2` o diag, a suíte e
o showcase também.

### 16.28 Campo `late` público confiado de classe privada ou `final`: propriedade simples

A forma de 16.12 e 16.19 passa a valer também para um campo de nome
público, como o `_ViewData.view` das views do ngx. Até aqui esse campo
ficava com o par `get`/`set` no protótipo e o armazenamento sob um nome à
parte (`_$_ViewData$view$1`). As leituras de dentro da classe já iam ao
armazenamento, mas a escrita (`d.view = this`) passava pelo *setter*, e a
leitura de fora pelo *getter*, que ainda testava `null`. Agora o campo é a
propriedade `view` do objeto, gravada com `undefined` no construtor como em
16.19. `DARTFORGE_JSPROD_LATE_PUBLIC=0` volta aos acessores. Com essa opção,
os cinco apps (diagnóstico, suíte, showcase, synth100 e synth1000) saem
idênticos byte a byte aos do HEAD ed97c38d em `-O2` e `-O4` (`module.rs`,
`trusted_plain_late`).

**Condições** (todas exigidas, além das de 16.12 e 16.19, menos a do nome
privado):

1. A classe é privada ou `final`. Isso é só um recorte, não uma parte da
   prova: uma classe privada ainda pode ser estendida de fora por um
   `typedef` público ou por uma subclasse pública, e uma subclasse `base`
   de uma classe `final` também. Quem garante a correção é a condição 2,
   que olha o programa inteiro (a auditoria conferiu: a sobrescrita vinda
   de outra biblioteca por um `typedef` deixa o campo com os acessores).
2. O campo não é virtual no programa inteiro
   (`own_sdk::non_virtual_field`, o mesmo teste dos campos públicos que não
   são `late`):
   - nenhuma subclasse o sobrescreve (por campo, *getter* ou *setter*);
   - ele não sobrescreve membro de superclasse nem de *mixin* aplicado;
   - nenhum encaminhador de `noSuchMethod` com esse nome, na classe, nas
     superclasses ou nas subclasses;
   - ele não é covariante: `covariant` escrito, tipo em que uma variável de
     tipo da classe ocorre em posição covariante (`late T x`; um `late void
     Function(T) x` não é covariante e vira propriedade), ou sobrescrita de
     *setter* covariante de um supertipo. Esse fica com o *setter* que
     checa.
3. O nome não é membro de um supertipo nativo (`field_form`, o filtro
   `native` de antes).

**Por que é correta.** Pelo contrato do `late:trust` (16.12), num programa
sem comportamento indefinido a leitura devolve o último valor escrito, e é
só isso que precisa valer. Toda leitura e escrita do nome alcança a
propriedade própria do objeto:

- Uma instância da classe, ou de uma subclasse, não tem acessor com esse
  nome em nenhum ponto da cadeia de protótipos (condição 2). Então
  `o.view`, `o.view = v`, o acesso por `dynamic` e o de outra biblioteca
  leem e escrevem a propriedade própria. Numa subclasse que não
  sobrescreve, a leitura e a escrita composta de `super.view` saem como
  `this.view` (`expr.rs`, `super_field_storage`, o mesmo de 16.12). A
  escrita simples sai como `super.view = v`, ou `Reflect.set` no
  construtor e em `async`. Sem *setter* na cadeia, o JS define a
  propriedade no receptor.
- O nome público é o mesmo que um campo comum não `late` desse nome
  teria (forma `Plain`). O *mangling* de propriedades e o escape de nomes
  tratam essa propriedade como tratam aquele campo, com os mesmos limites:
  um campo chamado `$ti` quebra o tipo do objeto nas duas formas e já
  quebrava antes desta seção (`docs/PENDENCIAS.md`, JS19).
- Um implementador (`implements`) é outro objeto, com o seu próprio membro.
  O acesso a ele não passa pela propriedade desta classe.
- A gravação de `undefined` no construtor segue o argumento de 16.19: ela
  vem antes de qualquer código que possa escrever o campo, e acontece uma
  vez por objeto.
- O campo covariante fica de fora porque a escrita por um tipo mais largo
  (`_Box<Object> b = _Box<int>()`, `b.item = 's'`) precisa do `TypeError`.
  A covariância que só uma subclasse traz (`_FSub extends _F implements
  G<num>`, com `set g(T)` em `G`) não é vista por nenhuma forma, nem pelos
  campos comuns: é um defeito antigo (JS20), igual com e sem esta seção.

**Casos excluídos.** São os de 16.12: a leitura antes da escrita dá
`undefined`, e a segunda escrita de `late final` sobrescreve. Ficam também
com os acessores: classe pública não `final` (inclusive `base` e
`sealed`), campo com inicializador, campo virtual e campo covariante. A
condição 1 é mais estreita que o necessário: a 2 já olha o programa
inteiro. Abrir para outras classes fica para depois, com corpus próprio.

**Casos.** `corpus/js/380_late_publico_em_classe_fechada/` (com
`l380_lib.dart`), comparado à VM em `-O1`, `-O2` e dev:
- o `view` de uma classe `final` privada, escrito pelo construtor de outra
  classe e lido por nome e por `dynamic`;
- uma classe confiada inteira, com escrita por `this.x`, pela lista de
  inicializadores, composta (`+=`, `++`) e por `dynamic`;
- `super.value` lido e escrito numa subclasse que não sobrescreve;
- `late int?` com `null` escrito e `??=`;
- os que ficam com os acessores e têm de dar o mesmo resultado: campo
  sobrescrito na biblioteca, campo implementado, campo covariante
  (`TypeError`) e campo sem `late:trust` (`LateError`);
- uma classe `final` de outra biblioteca, com escrita e leitura por nome e
  por `dynamic`.

Em `-O3` e `-O4`, o caso covariante dá `s` em vez de `TypeError`, como em
qualquer checagem implícita nesses níveis (o mesmo no HEAD). Um campo privado
covariante confiado também foi conferido: dá `TypeError` em `-O1`, `-O2` e
dev, como a VM.

**Auditoria.** A auditoria rodou 14 programas, com cerca de 200 casos,
contra a VM em `-O1`, `-O2` (também minificado), `-O4` e dev. Os casos
incluíram subclasses de fora por `typedef`, *mixins*, encaminhadores de
`noSuchMethod`, extensões e tipos de extensão de mesmo nome, nomes do JS e
do runtime (`constructor`, `length`, `then`, `toJSON`, `$identityHash`,
palavras reservadas), `super.x` em todo tipo de corpo, padrões, bibliotecas
`deferred` e `late:check` mais perto vencendo o `late:trust`. Nada divergiu
por causa da mudança. Três divergências apareceram iguais no HEAD e foram
para `docs/PENDENCIAS.md`: o campo chamado `$ti` (JS19), a covariância
trazida por uma subclasse (JS20) e a chamada dinâmica `d(5)` de um objeto
cujo `call` é campo ou *getter* (JS21).

**Efeito no JS dos apps.** Os cinco apps mudam em `-O2` e `-O4`. O texto sem
minificação do showcase mostra uma só troca: o `_ViewData.view` perde o par
`get`/`set`, e as leituras e escritas passam a usar `view`. Bytes, contra o
HEAD ed97c38d (o mesmo JS do 2c7bc944):

| app | `-O4` bruto | `-O4` gzip | `-O2` bruto | `-O2` gzip |
|---|---|---|---|---|
| diag | −48 | −14 | −48 | −13 |
| suíte | −48 | 0 | −48 | −4 |
| showcase | −48 | −29 | −48 | −24 |
| synth100 | −48 | −26 | −48 | −29 |
| synth1000 | −52 | +35 | −52 | −82 |

O gzip do synth1000 em `-O4` sobe 35 bytes (0,005%). É efeito da troca dos
nomes minificados, não de código a mais.

**Execução** (diagnóstico em `-O4`, Chrome sem interface, 14 rodadas
intercaladas com a ordem das variantes girando, máquina ociosa e sob a
trava; mediana das medianas e a faixa da variação pareada):

| cenário | HEAD | 16.28 | variação | `dart2js -O4` |
|---|---|---|---|---|
| árvore: detectar | 176,0 | 175,5 | +0,1% (−3,9..+4,8) | 200,0 |
| árvore: atualizar | 333,8 | 332,5 | +0,0% (−6,5..+4,7) | 277,5 |
| árvore: criar e destruir | 3224,9 | 3190,0 | −0,3% (−5,7..+4,7) | 2590,0 |
| tabela: atualizar | 957,5 | 962,5 | +0,5% (−2,1..+4,8) | 770,0 |
| tabela: detectar | 282,0 | 284,0 | +0,7% (−1,4..+4,4) | 279,0 |
| tabela: criar e destruir | 6750,0 | 6737,5 | +0,0% (−2,6..+2,2) | 5525,0 |
| linhas: selecionar | 45,8 | 46,3 | +1,1% (−3,2..+13,4) | 43,5 |
| linhas: trocar | 45,0 | 45,0 | −0,0% (−4,3..+3,5) | 45,0 |
| linhas: remover | 164,5 | 165,5 | +0,9% (−9,8..+3,8) | 149,0 |
| linhas: detectar | 40,5 | 40,5 | +0,0% (−3,7..+17,1) | 40,8 |

Todas as faixas incluem zero: a mudança não altera a execução além do
ruído. O ganho é o tamanho e uma leitura sem teste fora da classe. O
diagnóstico só tem um campo nessas condições. A dívida com o `dart2js`
continua a mesma de 16.19: atualizar e criar a árvore e a tabela, e remover
linhas, são de 10% a 19% mais lentos que o `dart2js -O4`.

### 16.29 `==` sem conversão e `case null` com `undefined`

**O defeito.** Com os dois lados podendo ser nulos, o emissor escrevia o
`==` do JavaScript sempre que os dois tipos eram primitivos ou um deles era
`dynamic`. Esse `==` converte: `int? == dynamic` com `1` e `'1'` dava
`true`, e também `0 == ''` e `1 == true`. Valia em desenvolvimento e em
produção. Dois casos vizinhos erravam pelo motivo oposto: `T extends num?`
virava `===`, que separa `null` de `undefined`, e um `switch` com
`case null` compara com `===` e não casava com o `undefined` de um valor
vindo do JavaScript.

**A regra** (`emit_equals`, `expr.rs`):
1. Um lado que não pode ser nulo e é primitivo ou enum: `===`. "Pode ser
   nulo" olha o limite da variável de tipo (`is_potentially_nullable`).
2. Os dois podem ser nulos e são do mesmo tipo de valor (número, `String`,
   `bool` ou enum): `==`. Entre dois números, dois textos, dois booleanos
   ou dois objetos o JavaScript não converte nada, e `null == undefined`.
3. Os dois podem ser nulos e os tipos são outros: `a === b || a == null &&
   b == null`, só quando os dois textos são simples (cada um aparece duas
   vezes); senão, `dart.equals`.

`emit_switch` (`body.rs`) acrescenta `?? null` ao valor quando ele pode ser
nulo e algum caso pode casar com nulo.

**Por que é correta.** O `==` de `int`, `double`, `num`, `String`, `bool` e
enum é identidade de valor, e nenhum dos seis pode ser sobrescrito pelo
programa. `===` é essa identidade para dois valores presentes (`NaN` difere
de si e `0 === -0.0`, como no Dart), e a segunda metade de 3 trata `null` e
`undefined` como o mesmo valor. Em 2, dois operandos do mesmo tipo de valor
nunca passam pela conversão.

**Casos.** `corpus/js/381_igualdade_sem_conversao.dart` compara cada par de
17 tipos estáticos com 23 valores que o JavaScript confunde, em `==`, `!=`,
`identical`, variáveis de tipo limitadas, `switch`, padrões, `contains` e
`indexOf`; antes, 23 linhas divergiam da VM. `382_nulo_e_undefined.dart`
lê valores ausentes por `dart:js_interop` (a referência é o DDC).

**Efeito no JS dos apps.** Nenhum: diag, showcase, synth100 e synth1000
saem idênticos em `-O2` e `-O4`.

**Níveis.** `production_levels.tsv` ganhou 23 programas que só dependem de
uma checagem retirada em `-O3` ou `-O4`, cada um comparado com o dart2js
3.6.2 nos três níveis. Em 18 a saída em `-O4` é igual à do dart2js; nos
outros 5 a coluna de explicação diz o que difere. O 331 entrou depois, só
em `-O4`, pelas checagens de limite que esse nível retira; o defeito JS22
(`docs/PENDENCIAS.md`), que ele também mostra, está em `diverge-ddc`.

### 16.30 O `this` dos construtores fica como `this`; o link dos construtores fica de fora

**A mudança.** O passe que troca um `this` repetido por um local
(`alias_this.rs`, `JS-PRODUCAO-TAMANHO.md` §8.4) deixa de fora os
construtores Dart. Eles são reconhecidos pela forma do comando
(`dart_constructor`):
`(… = function(…) {…}).prototype = …;` ou
`f(…, function(…) {…}).prototype = …;`. A primeira forma cobre `C.n = …` e
`M[dart.mixinNew] = …`; a segunda, `dart.defineValue(C, "n", …)`.
`DARTFORGE_JSPROD_CONSTRUCTOR_THIS=0` volta a trocá-los. Com essa opção, os
cinco apps saem byte a byte iguais aos do HEAD em `-O2` e `-O4`. Os métodos
e as outras funções continuam com o local.

**Por que é correta.** O passe é uma reescrita de texto que preserva o
sentido. Ela troca `this` por um local que vale `this`, numa função que não
é flecha. Não entrar numa função é sempre seguro: o texto dela fica como o
emissor o escreveu. O reconhecimento olha só a forma do comando. Uma função
que não seja construtor e tenha essa forma também perde o local, e isso só
custa bytes. Um construtor com outra forma continua com o local, e isso só
custa a forma do objeto (abaixo). Os dois erros possíveis afetam tamanho e
velocidade, não o resultado. Não há caso novo no corpus, porque não há
condição de correção nova a quebrar. O corpus nos três níveis está na prova.

**Por que é mais rápida (provado).** O V8 dimensiona os objetos que uma
função construtora cria pelo número de gravações `this.x = …` que ele conta
no texto da função e no das funções da cadeia de `[[Prototype]]` dela, mais
uma folga de 8 (`JSFunction::CalculateExpectedNofProperties`). Num
construtor Dart, essa cadeia é só `Function.prototype`, então contam só as
gravações dele mesmo: as do construtor da superclasse, chamado por
`.call(this)`, ficam fora da conta (é o que o link de 16.30.1 mudaria). Uma gravação
por um local (`let t = this; t.x = …`) não entra na conta. Os campos além
da estimativa vão para um armazenamento à parte, e cada leitura deles passa
por mais uma indireção. Medido com `%DebugPrint` no Node 24, numa cadeia de
duas funções no formato do DDC: 14 campos na de cima, 6 na de baixo, e a de
baixo chama a de cima por `A.call(this)`.

| forma | campos no objeto | campos à parte |
|---|---:|---:|
| `this.x =` | 14 | 6 |
| `this.x =`, com o link (16.30.1) | 20 | 0 |
| local para o `this` (o HEAD) | 10 | 10 |
| local para o `this`, com o link | 12 | 8 |

Nos apps, o *heap* do showcase minificado depois do primeiro desenho
(*snapshot* do V8 no Chrome) mostra o mesmo efeito:
- os objetos com armazenamento à parte caem de 1.793 para 924;
- os bytes desse armazenamento caem de 158.156 para 137.236;
- os bytes dos próprios objetos sobem de 186.352 para 200.772, porque os
  campos agora estão dentro deles;
- a soma cai 1,9%;
- o `ComponentRef` (12 instâncias) passa de 1.104 bytes à parte para nenhum.

O ganho em criar a árvore e a tabela vem daí. Só ganha a função que o `new`
chama. As outras com a mesma forma, como o construtor de uma superclasse
abstrata (só chamado por `.call(this)`) e o `dart.mixinNew`, apenas deixam
de encurtar o `this`, um custo de bytes que já está na tabela de tamanho.
Separá-las pede o que o emissor sabe (classe abstrata, alvo de `new`), não
só a forma do texto. Fica como refinamento.

**Execução.** Diagnóstico em `-O4`, Chrome sem interface, pelo método das
cargas de página: 12 rodadas × 3 cargas por variante × 12 amostras por carga,
as 5 primeiras descartadas (`benchmark/runtime/web/loads.dart`), com a ordem
girando. O HEAD entra duas vezes, com o mesmo arquivo (A/A). A variação é
contra o HEAD, com o intervalo de 95% por *bootstrap* pareado nas rodadas.
Uma variação dentro do limite do A/A não conta. Na tabela, A é o passe
desligado inteiro (abaixo), e a última coluna é o `dart2js` 3.14.5 `-O4`.

| cenário | HEAD (µs) | limite A/A | 16.30 | A | `dart2js` 3.14.5 |
|---|---:|---:|---|---|---|
| árvore: detectar | 174,0 | 1,6% | +0,6% (dentro) | −4,0% | +0,7% |
| árvore: atualizar | 333,8 | 1,5% | −1,1% (dentro) | −1,5% (dentro) | −19,9% |
| árvore: criar e destruir | 3234,9 | 1,4% | −8,0% | −7,9% | −22,4% |
| tabela: atualizar | 965,0 | 1,5% | +1,3% (dentro) | +1,8% (perda) | −26,4% |
| tabela: detectar | 283,0 | 1,4% | −2,5% | −2,5% | −27,2% |
| tabela: criar e destruir | 6737,6 | 0,7% | −5,0% | −4,3% | −22,5% |
| linhas: selecionar | 46,2 | 3,3% | −7,0% | −11,9% | −35,1% |
| linhas: trocar | 45,5 | 1,1% | −4,4% | −11,0% | −28,6% |
| linhas: remover | 167,0 | 2,1% | −3,3% | −6,6% | −27,2% |
| linhas: detectar | 40,5 | 1,2% | −4,9% | −11,1% | −24,7% |

Só a árvore em criar e destruir tem dois grupos de tempo entre as cargas
(corte em 3.100 µs). O HEAD põe todas as cargas no lento; esta seção põe 92%
no rápido, e A, 97%.

A seção ganha em sete cenários e não perde em nenhum além do A/A. A dívida
com o `dart2js` 3.14.5 continua grande. Contra esta seção, ele é de 16%
(árvore: criar e destruir) a 30% (linhas: selecionar) mais rápido em todos
os cenários, menos a árvore em detectar, que empata.

**Carga a frio** (15 cargas, perfil novo a cada uma, mediana do primeiro
desenho): showcase 318,6 ms no HEAD, 305,6 com esta seção e 315,9 com A;
synth1000 591,1, 586,6 e 586,6.

**Tamanho** (bytes do HEAD; variação de bruto / gzip):

| app | nível | HEAD (bruto / gzip) | 16.30 | A |
|---|---|---|---|---|
| diag | `-O4` | 328.084 / 106.498 | +1.193 / −417 (−0,4%) | +4.581 / −1.282 (−1,2%) |
| diag | `-O2` | 335.307 / 108.508 | +1.193 / −420 (−0,4%) | +4.667 / −1.441 (−1,3%) |
| suíte | `-O4` | 331.159 / 107.590 | +1.204 / −447 (−0,4%) | +4.620 / −1.417 (−1,3%) |
| suíte | `-O2` | 338.539 / 109.699 | +1.204 / −442 (−0,4%) | +4.707 / −1.511 (−1,4%) |
| showcase | `-O4` | 409.516 / 133.332 | +1.840 / −591 (−0,4%) | +7.141 / −1.703 (−1,3%) |
| showcase | `-O2` | 419.339 / 135.915 | +1.847 / −581 (−0,4%) | +7.249 / −1.794 (−1,3%) |
| synth100 | `-O4` | 1.074.355 / 163.343 | +15.272 / −208 (−0,1%) | +77.055 / +237 (+0,1%) |
| synth100 | `-O2` | 1.082.334 / 165.326 | +15.272 / −281 (−0,2%) | +77.114 / +238 (+0,1%) |
| synth1000 | `-O4` | 8.157.123 / 644.222 | +140.192 / +4.616 (+0,7%) | +731.146 / +61.050 (+9,5%) |
| synth1000 | `-O2` | 8.165.354 / 646.186 | +140.192 / +4.682 (+0,7%) | +731.229 / +61.113 (+9,5%) |

O gzip cai nos quatro apps menores porque `this.x =` se repete igual em
todo construtor. No synth1000 ele sobe 0,7%.

**O passe desligado inteiro (A), medido e não adotado.** Sem o local também
nos métodos, as linhas ficam de 3% a 7% mais rápidas que nesta seção, e a
árvore em detectar, 4,6%. Tudo além do A/A, e a carga a frio do synth1000 não
muda. Mas o gzip do synth1000 sobe 9,5% (+61 KB), e a tabela em atualizar
piora 1,8%, além do A/A. Duas hipóteses para a causa nos métodos foram
testadas e deram negativo:
- o local declarado com `var` em vez de `let`, sem a checagem de zona
  morta nas flechas que o leem;
- o local omitido nas funções em que uma flecha cita o `this`.

Com o *profiler*, as funções mais caras das linhas saem iguais nas duas
formas. O ganho de A nos métodos está medido, mas sem causa conhecida. Um
meio-termo vem num passo próprio, por cima desta seção: o local só onde ele
rende bytes e não é quente, com uma regra geral da função e sem lista de
nomes.

**Conferência das medições.** O freeze da prova (`git archive`) gravava a
hora do commit em todo arquivo. Um arquivo desfeito na árvore ficava com
hora mais antiga que o último build, e o cargo reaproveitava o artefato
velho: um build saiu com o link já desfeito. Agora a cópia vai por conteúdo
e sem as horas, e as medições desta seção saíram de builds limpos. O build
limpo de d9c09095 (16.28), num diretório-alvo novo, dá o JS do diagnóstico
idêntico ao medido naquela seção.

#### 16.30.1 Registro: o link dos construtores, medido e deixado de fora

**O que era.** Em produção, `Object.setPrototypeOf(C.n, alvo)` depois dos
construtores de cada classe. O alvo é o construtor que `C.n` chama primeiro:
o da superclasse, o de redirecionamento na mesma classe, o da base da
aplicação de *mixin* ou o `core._Enum.new`. Ficavam de fora as classes de
interop JS, as nativas e as que não chamam nada. Os links vão depois de
todos os construtores da classe, porque o alvo de um redirecionamento pode
ser definido depois (`Duration`). Com o link, o V8 passa a contar as
gravações da cadeia inteira (tabela acima).

**Medição** (uma carga de página por rodada, o método anterior ao desta
seção). No diagnóstico em `-O4`, contra o mesmo compilador sem o link
(14 rodadas intercaladas), nenhum cenário mudou além do ruído: criar a
árvore −0,3%, criar a tabela −0,7%, e todas as faixas incluem zero. Por cima
do passe do `this` fora dos construtores, ou desligado, o link também não
somou nada em criar (−5,0% e −4,4% contra o HEAD, contra −6,2% e −6,5% sem
ele). O custo de tamanho, em gzip `-O4`, e o número de links:

| app | gzip | links |
|---|---:|---:|
| diag | +941 | — |
| suíte | +921 | 145 |
| showcase | +1.082 | 177 |
| synth100 | +2.414 | 650 |
| synth1000 | +16.903 | 5.270 |

A carga a frio (21 cargas, mediana do primeiro desenho) foi de 332 para 310
ms no showcase, de 340 para 345 ms no synth100 e de 578 para 595 ms no
synth1000. O *heap* do synth100 caiu 0,4% (objetos com armazenamento à
parte: de 13.234 para 12.426).

**Decisão.** Sem ganho de execução por cima desta seção, o link fica fora
da árvore. O patch foi guardado fora do repositório, com o caso
`390_construtores_ligados_a_superclasse` do corpus: cadeias, construtores
nomeados e de redirecionamento, `call`/`apply`/`bind`/`length`/`name`,
*mixins*, enum, genérico, `ListBase`, construtor que lança no meio,
redirecionamento antes do alvo e `Duration`. Todos os modos davam o
resultado da VM. O mesmo trabalho achou um defeito antigo, que não depende
do link: o encaminhador de um construtor nomeado `length` numa aplicação de
*mixin* é gravado com `=` e não pega. Ele foi para `docs/PENDENCIAS.md`
(JS23).

### 16.31 Conversões de `dynamic` e checagens de covariância que faltavam

Seis lugares aceitavam um valor do tipo errado em `-O1`, `-O2` e em
desenvolvimento, onde a VM e o dart2js `-O2` dão `TypeError`. Um valor errado
num campo, num parâmetro ou numa variável é o que a inferência global
(`crates/js_infer`) não pode ver, porque confia no tipo declarado.

**1. Padrão sobre um valor `dynamic`** (`(a, _) = d`,
`final (String a, _) = d`). O CFE faz duas coisas, e o emissor agora também:
- converte o valor inteiro ao tipo que o padrão pede (`needsCoercion` em
  `analyzePatternAssignment` e `analyzePatternVariableDeclaration`), por
  exemplo `d as (String, Object?)`. Uma variável promovida pede o tipo
  promovido. A inferência comum grava esse tipo em `pattern_coercions`
  (`crates/types/src/resolved.rs`). A conversão é implícita: `-O3` e `-O4` a
  retiram;
- numa atribuição, converte cada parte `dynamic` ao tipo declarado da
  variável (`AssignedVariablePattern.needsCast`). Este `as` não é marcado como
  implícito, e fica em todos os níveis. Numa declaração, a parte é testada
  (`StateError`).

O `for`-in com padrão não converte o elemento, só testa. As partes de um valor
`dynamic` são `dynamic`, e não `Object?`.

**2. `null as dynamic`.** `coerce_with` (`expr.rs`) pulava a checagem quando o
código do valor era `null`. Agora só pula se o tipo de destino aceita `null`.

**3. O índice de `a[i]`** em leitura, escrita e atribuição composta é um
argumento do operador, e é convertido como qualquer outro. Antes, um operador
do usuário recebia o valor errado, e uma `List` dava `RangeError`.
Em `a[i] op= v`, `a[i]++` e `a[i] ??= v`, um índice `dynamic` é convertido
duas vezes, como no CFE (`visitCompoundIndexSet`): ao tipo que `[]` pede e ao
que `[]=` pede. A segunda é a de um argumento de `[]=`: se ninguém lê o valor da
atribuição, vem antes de tudo, até da que `[]` pede; se o valor é usado, vem
depois do lado direito. Em `a[i]++` e `a[i]--` com o valor usado, que é o lido,
ela vem entre a leitura e o operador (JS268). O *lowering* para o Kernel
(`js_ir/src/lower/place.rs`), que o SSA e a inferência leem, faz o mesmo. Casos:
`corpus/js/428`, `1083` e `1135`.

**4. A escrita de um campo estático** (`C.x = d`): `setter_parameter_ty` não
conhecia o *setter* implícito de um campo.

**5. Covariância trazida por uma subclasse** (JS20). `class S extends F
implements G<num>`, com `num g` em `F`: `S` ganha `set g(v)`, que checa o valor
contra o tipo da implementação e chama `super.g = v`
(`compute_setter_stubs`, `own_sdk.rs`). O campo de `F` deixa de ser propriedade
simples quando há um *stub* abaixo, e a escrita não é mais embutida ali.

**6. *Setter* próprio sob uma interface covariante.** `overrides_covariant`
procurava o *setter* do supertipo pelo nome do *getter*, e nunca o achava:
`class D implements G<num> { set g(num v) {…} }` aceitava qualquer valor.

Quatro grupos da mesma família vieram depois.

**7. Operadores** (`_computeBinaryExpression` do CFE). Um operando `dynamic` é
convertido ao tipo do parâmetro do operador, e um resultado `dynamic` ao tipo
escrito. Faltava em:
- `x op= d`, em todo alvo (`s += d` com `String s` dava `v1`), menos quando o
  valor lido era um número, que já convertia;
- `super + d` e operador de extensão (`lista * d`);
- `x op= v`, `x++` e `x--` quando o operador devolve `dynamic` e o alvo não é;
- `x ??= d`, que convertia ao tipo **lido**, sem `null`: `String? s; s ??= d` com
  `d` nulo lançava. Agora converte ao tipo escrito.

Quem decide é a inferência comum, para o JS e o nativo:
`parameter_types[operando]` e `write_types[atribuição]` (`resolved.rs`).

**8. `Ext(a) * b`**, com o operador também no tipo de `a` (`OnInt(5) * 'b'`), e o
unário (`-Ext(a)`) usavam o operador do tipo e ignoravam a extensão. Vale para
qualquer argumento, não só `dynamic`, e em todos os níveis. O mesmo em
`int? + s` com uma extensão em `int?`.

**9. `super(d)` e `this(d)` em classe genérica.** O emissor inferia os argumentos
de tipo do construtor a partir de `d`, e o parâmetro virava `dynamic`. Eles são os
do supertipo da própria classe (`initializer_signature`, `expr.rs`). O mesmo em
`E<String>(d)` com `E` um *extension type* genérico, que ignorava `<String>`.

**10. Outras escritas e o receptor de uma extensão.** `Ext(d)` converte `d` ao
tipo do `on`; o campo e o *setter* estáticos de uma extensão convertem o valor; e
`for (x in e)` sobre uma variável que já existe converte o elemento ao tipo
**declarado** dela, que a inferência grava em `write_types[alvo]`: o emissor só
conhece o promovido.

O caso 429 mostrou ainda dois defeitos sem relação com `dynamic`:
- na poda, em `E(v).w += x`, com `w` de um *extension type*, só o *setter* ficava
  vivo, e a leitura falhava em execução (`write_to_target`,
  `crates/world/src/impact.rs`);
- `Ext.campo += x` com um membro estático de uma extensão, e todo membro lido por
  `prefixo.Ext` ou `prefixo.Alias`, liam o nome como se fosse uma variável
  (`ReferenceError` ou `NoSuchMethodError`). `type_name` (`expr.rs`) agora resolve
  o nome num só lugar, para a leitura, a chamada e as duas formas de escrita.

**Níveis.** Tudo, menos o `as` por variável de 1, sai em `-O3` e `-O4`, como as
outras checagens. Os programas estão em `production_levels.tsv`.

**Aplicações.** Em `-O2`, a única checagem nova no JS do diagnóstico e do
router do ngx_next é o índice `tables[state]` de `_createTables` (`dart:core`,
`uri.dart:4248`, com `state` sem tipo), que roda na primeira análise de uma
`Uri`. No showcase, no forms, no extras e no synth1000 não há nenhuma. Em
`-O4` o JS dos seis sai igual.

**Casos.** `corpus/js/420` a `424`, e `429` para 7 a 10.

#### 16.31.1 A auditoria dos 420 programas, classificada

Os programas das auditorias do emissor, contra a VM 3.6.2, em `-O1` e `-O2`, com o
SSA desligado e ligado (`ab83ec9f` com os itens 7 a 10). São 263 iguais à VM, 56
que diferem dela e são iguais ao `dart2js` 3.6.2, 50 recusados pelos dois e 51 que
diferem dos dois. Destes 51, linha a linha:

| Grupo | Programas |
|---|---|
| Só texto sem garantia | 12 |
| A VM viola a linguagem (*setter* de `late final`, `vm-wrong` da §16.26); a linha é igual à do `dart2js` | 12 |
| Defeito já registrado | 27 |

Quatro dos doze de `late final` têm também uma linha errada só com o SSA ligado: é
o defeito novo JS37.

**Texto.** Três programas imprimem o tempo que levaram. Os outros nove imprimem o
`toString` de uma função, o nome de uma classe interna do SDK (`_TypeError`,
`_Future`) ou a mensagem de um `NoSuchMethodError`. `Type.toString` diz que não há
formato garantido (`sdk/lib/core/type.dart`), e `Object.toString` diz que o texto
padrão serve para depurar (`object.dart`); a mensagem do erro não tem formato
documentado. O `dart2js` sem minificar também difere da VM em cada uma dessas
linhas: `Closure 'main__closure0'`, `NullError`, `method not found: '_w='`.

**Registrados.** JS13 (2), JS15 (3), JS16 (6), JS17 (3), JS18 (1), JS19 (3),
JS21 (3), JS31 (1), JS32 (1), JS33 (3) e JS34 (1).

**Novos**, do mais grave ao menos: JS37 (valor errado aceito, só com o SSA ligado) e
JS36 (exceção errada, em todos os modos). O JS36 veio de outra sonda, não dos 51. O
JS16 é mais amplo do que estava escrito, e é o mais grave dos que valem no modo
padrão.

**Recusados.** Os 50 têm a mesma causa nos dois. Em 45 o primeiro erro sai na mesma
posição. Em quatro a regra é a mesma, com o erro noutro ponto da declaração; no
último a duplicata sai na mesma posição, depois de um erro de avaliação da
constante que a VM não dá.

### 16.32 Lista alterada durante o laço: a produção lança, como o dart2js

**Defeito.** O iterador de uma lista compara o tamanho a cada passo e lança
`ConcurrentModificationError` com a lista no erro. O `for…of` do JavaScript e o
laço por índice que o substituía não comparam: um `add` no meio do `for` era
percorrido, e um `removeLast` encurtava o laço, sem erro. Se o corpo acrescenta a
cada volta, o laço não termina. O caso `327` (b14) aceitava isso por ser igual ao
DDC. Para a produção, a referência é o dart2js, que lança.

Além do `for (final x in lista)`, estavam errados em produção:

- `for` com padrão, com variável já declarada e com campo como variável;
- `for` dentro de literal de lista, conjunto ou mapa;
- os mesmos laços em função `async`, `sync*` e *closure*;
- `lista.addAll(lista)`, que não terminava: o `addAll` do SDK do DDC percorre com
  `for`-`in` a lista em que empilha.

Já lançavam `forEach`, `map`, `where`, `reduce` e os outros métodos do `JSArray`, e
o `for` sobre um `Iterable`. Em `[...lista]` nada roda entre um elemento e outro.
`insertAll`, `setAll`, `setRange` e `replaceRange` com a própria lista dão o mesmo
que o dart2js 3.6.2 e o 3.14.5. Onde isso difere da VM, a diferença é da biblioteca
da web.

**Conserto.** `open_array_walk` (`emit_js/src/body.rs`) abre todo `for`-`in` síncrono
da produção, no comando e no literal. São as formas de `_buildForInIndexable` e
`_buildForInIterator` do dart2js:

| Iterável | Forma |
|---|---|
| *array* provado | `for (l = e, n = l.length, i = 0; i < n; l.length === n \|\| throwConcurrentModificationError(l), i++)` |
| *array* cujo tamanho não muda | o mesmo, sem a comparação |
| `List` que pode não ser *array* | pergunta uma vez, `a = Array.isArray(l)`, e segue por uma das outras duas formas: `a ? i < n : l.moveNext()`, `a ? l[i] : l.current` |
| qualquer outro | `for (t = e[$iterator]; t.moveNext();)`, em que o iterador compara |

- A comparação fica no passo do laço. Um `continue` passa por ela e um `break` não,
  como no Dart: quem sai do laço não pede o próximo elemento.
- A condição usa o tamanho do começo. Na primeira volta ele acabou de ser lido, e
  nas outras a comparação que veio antes garante que é o atual.
- O tamanho não muda num *array* tipado, numa lista constante e num literal que só
  o laço enxerga. O literal também precisa do índice por outro motivo: o mundo
  não conta o iterador dele, e a poda o tiraria.
- Um corpo sem chamadas nem escritas também dispensaria a comparação. Não foi
  feito: o V8 já junta as leituras do tamanho nesse caso, e a regra só pouparia
  bytes.
- `JSArray.addAll` ganhou o caminho de `_addAllFromArray` do SDK 3.14.5, por um
  remendo (`sdk_patches.rs`): o tamanho é lido uma vez, e a própria lista lança.

As bibliotecas `dart:_…` continuam com o `for…of` no que não é *array* provado: parte
delas roda enquanto o runtime carrega, antes dos membros de extensão dos
*arrays*. O modo de desenvolvimento não muda e é igual ao DDC 3.6.2, conferido
rodando o DDC. A chave `DARTFORGE_JSPROD_ITERATOR_LOOPS` deixou de existir, porque o
que ela religava está errado.

**Corpus.** O cabeçalho `// prod-follows-vm:` diz que a diferença declarada por `//
diverge-ddc:` não vale para a produção. Usam os dois o `327` e o
`408_lista_alterada_durante_o_laco`, com cada forma de laço e as saídas por
`break`, `continue`, `return` e exceção. O `addAll` da própria lista
trava o DDC e por isso fica em `emit_js_production/tests/list_loops.rs`.

Os temporários são declarados no cabeçalho do laço. Um literal com `for` é escrito
numa função interna: declarados na função de fora, eles eram lidos do contexto a
cada passo.

**Medidas**, sobre `5ee2b96c`. Laços da página da suíte: de 111 `for…of` sobram 45,
54 passaram à pergunta e 26 ao índice com comparação; os 22 com iterador não
mudaram. No `synth1000`, de 682 `for…of` sobram 44, e 626 passaram à pergunta (570 são o mesmo `get filtered`,
um literal com `for` e `if` dentro de um `computed`). Nas funções que têm um laço com a pergunta estão
0,65% das amostras da suíte (`destroyInternal`, 0,58%).

Tempo no Chrome, `-O4` minificado, SSA desligado, 12 rodadas de 2 cargas, mediana
contra `5ee2b96c`:

| cenário | limite A/A | com a comparação | `dart2js` 3.14.5 |
|---|---:|---:|---:|
| tree detect | 2,0% | +0,6% | +0,6% |
| tree update | 2,3% | +0,0% | −18,6% |
| tree create+destroy | 0,8% | −0,5% | −22,2% |
| table update | 1,5% | −0,3% | −25,8% |
| table detect | 1,1% | −0,7% | −26,2% |
| table create+destroy | 1,3% | +0,0% | −21,7% |
| rows select | 2,6% | −0,5% | −36,5% |
| rows swap | 3,7% | −0,5% | −30,1% |
| rows remove | 0,9% | +0,0% | −28,5% |
| rows detect | 0,6% | +0,0% | −25,9% |

Nenhum cenário sai do ruído. Num laço isolado (Node, ns por laço; o relógio anda de
335 em 335 ns nas linhas de 1000, e as diferenças pequenas não valem):

| laço sobre `List` não provada | `for…of` (errado) | iterador | pergunta | `dart2js` 3.14.5 |
|---|---:|---:|---:|---:|
| soma, 3 elementos | 5,3 | 18,7 | 5,3 | 8,0 |
| soma, 30 | 23,3 | 58,3 | 11,7 | 35,0 |
| soma, 1000 | 670 | 1340 | 670 | 1005 |
| literal com `for` e `if`, 3 | 29,3 | 45,3 | 29,3 | 21,3 |
| literal com `for` e `if`, 30 | 58,3 | 105,0 | 70,0 | 58,3 |
| literal com `for` e `if`, 1000 | 1675 | 3015 | 2345 | 2010 |

O literal longo é o custo que fica: cerca de 40% acima do `for…of` em 1000
elementos e 17% acima do dart2js.

Tamanho em `-O4`, bruto e gzip:

| app | bruto | gzip |
|---|---:|---:|
| showcase | +9.031 | +1.663 |
| forms | +13.568 | +2.297 |
| router | +14.976 | +2.845 |
| extras | +13.387 | +2.219 |
| diag | +6.998 | +1.256 |
| synth100 | +15.856 | +1.446 |
| synth1000 | +74.006 | +3.743 |

Compilar o `synth1000` custa 0,5% a mais de instruções (298 → 299,4 G), no mesmo
tempo e memória.

### 16.33 Padrões: cada valor lido uma vez, a forma das condições, a atribuição depois do casamento e o `break` e o `continue` em `switch`

**Os defeitos** (JS80 a JS84 e JS99, `docs/PENDENCIAS.md`), em desenvolvimento e
em produção, em todos os níveis:

- **Leituras repetidas.** O texto do valor que um padrão testa era repetido em
  cada uso:
  - `Counter(value: > 0 && < 2)` chamava o *getter* duas vezes e comparava
    valores diferentes;
  - `[int x]` lia `values[0]` duas vezes;
  - `||`, `?`, `!`, `as`, constantes e relacionais repetiam a leitura;
  - `value: _` não chamava o *getter*;
  - o mapa chamava `containsKey` e `[]` sempre;
  - os casos de um `switch` liam cada um por si.
- **Precedência.** As condições eram texto sem precedência: `(1 || 2) && > 1`
  saía como `v === 1 || v === 2 && v > 1`.
- **Forma do registro.** O teste de forma era pulado sempre que o tipo
  estático era um registro: `(1, 2)` casava com `(int _,)`.
- **Atribuição antes do casamento.** Na atribuição por padrão,
  `(a, [_]) = (1, []);` gravava `a` antes de o resto do padrão falhar.
- **`break` em laço.** Um `break` sem rótulo dentro de um laço de um caso saía
  do `switch` inteiro.
- **`continue` depois de `switch`.** Um `continue` sem rótulo dentro de um
  `switch` com rótulos de caso, que estava num caso de outro `switch` com
  rótulos de caso dentro de um laço, voltava ao `while (true)` do `switch` de
  fora e repetia o caso, em vez de ir para a próxima volta do laço.

**A regra** (`emit_js/src/pattern.rs`):

1. **Precedência.** A condição de cada padrão é um `Js` com a precedência do
   seu operador de fora. `&&` e `||` põem parênteses no que tem precedência
   menor.
2. **Leitura com marcador.** Cada leitura com efeito passa por
   `FnEmitter::read_value`: *getter*, `length`, `[]`, `sublist`, a consulta do
   mapa e o valor de um `as`. O subpadrão é escrito primeiro sobre um marcador
   no lugar do valor (`\u{1}pN\u{1}`, um nome simples para `is_simple`), e o
   número de marcadores no texto decide:
   - **0:** não lê. Exceções: o *getter* de um padrão de objeto e o `[]` de um
     padrão de mapa leem mesmo para `_`, como o `EffectExpression` do CFE.
   - **1:** a leitura vai para o lugar do marcador.
   - **2 ou mais:** `(t = leitura, true) && …` com o temporário `t`.
3. **Lista e mapa.** Na lista, `length` é lido uma vez (comparação, índices
   do fim e `sublist`), e o elemento cujo padrão não usa o valor não é lido.
   No mapa, a condição é `m[k] != null || null is V && m.containsKey(k)`
   (`visitMapPattern` do CFE). `null is V` é `true` para `V` anulável, sai do
   texto para `V` não anulável e é um teste para uma variável de tipo. A
   chave de `length` é a do *getter* `List.length` (`list_length_key`), como o
   `lengthTarget` do CFE: `List(length: 2) && [_, _]` lê `length` uma vez.
4. **Leituras compartilhadas.** Os padrões que casam com um mesmo valor
   compartilham as leituras: os casos de um `switch` (instrução e expressão)
   e os ramos de `||`. A chave de uma leitura segue a do `MatchingCache` do
   CFE (`createPropertyGetExpression`, `ConstantKey`). Ela junta:
   - o caminho desde o valor;
   - o *getter*: só o nome, para membro de instância ou acesso dinâmico
     (`DynamicAccessKey`: a mesma chamada no mesmo valor roda o mesmo
     membro, qualquer que seja o tipo que o nomeou: uma sobrescrita, duas
     interfaces, `List.length` e `Iterable.length`); o membro e os seus
     argumentos de tipo, para membro de extensão ou de *extension type*
     (`StaticAccessKey`);
   - o índice (`[i]` do começo, `[-k]` do fim) e o intervalo do `sublist`;
   - a constante da chave do mapa, do relacional ou do padrão de constante,
     pelo valor (`FnEmitter::constant_text`): números, *strings*, `true`,
     `false` e `null` são o próprio valor; o nome de uma constante é o
     texto do seu inicializador; `const C(…)` e os literais `const` são o
     construtor, o tipo estático (com os argumentos de tipo inferidos) e os
     textos das partes; o resto é o seu texto-fonte, com a unidade e o tipo;
   - `as T` e `!`, como valores próprios.

   Todo texto do usuário entra na chave entre aspas, e então duas chaves
   não se emendam (`{'a][0': 5}` e `{'a': [_]}`). `FnEmitter::pattern_scope` conta, antes de
   escrever, os lugares de cada chave. Uma chave com dois ou mais lugares
   ganha uma flag e um valor, `(f || (v = leitura, f = true))`. As flags são
   zeradas antes do primeiro caso. Um relacional e o `==` de uma constante
   guardam o resultado da comparação. Medido na VM e no dart2js: com uma
   guarda que falha, o segundo caso não chama de novo nem o operador nem o
   `==`.
5. **Leitura sem efeito.** Uma leitura sem efeito dispensa a flag quando nada
   com efeito pode rodar entre dois dos seus lugares. Isso exige duas
   condições:
   - nenhuma guarda tem efeito (`FnEmitter::effect_free_guard`);
   - nenhuma leitura de nenhum padrão do grupo tem efeito.

   Uma guarda não tem efeito quando só usa:
   - literais;
   - locais, menos os `late` com inicializador, que o rodam na primeira
     leitura;
   - as variáveis do próprio padrão;
   - parênteses, `is`, `!` e `&&` e `||`;
   - o `-` de um primitivo não nulo;
   - `==` e `!=` com o lado esquerdo primitivo, anulável ou não;
   - os outros operadores com o lado esquerdo primitivo não nulo, quando o
     próprio tipo os declara.

   `??`, as chamadas, os *getters* e os operadores do programa ficam de fora,
   inclusive um operador que uma extensão acrescenta a um primitivo
   (`String < String`, `bool > bool`). O mesmo vale para o relacional sem
   efeito da lista acima.

   São leituras sem efeito:
   - um campo que toda instância do tipo do padrão lê como propriedade de
     dados da mesma declaração (`accessor_inline::plain_field` e
     `single_target`);
   - um relacional com operando literal sobre um valor primitivo não nulo;
   - o `==` de uma constante literal.

   Dessas, algumas nunca precisam de flag, haja o efeito que houver no grupo
   (`Read::Stable`): o campo `final`, que nenhum código muda depois que o
   objeto existe, o relacional e o `==` de literal. Um campo que não é
   `final` (`Read::Plain`) precisa das duas condições acima. O caso comum
   (campos `final` comparados com literais, num `switch` que também tem
   *getters* ou guardas) fica então como antes, sem flag.
6. **Registro.** O teste de forma só é pulado quando o tipo estático é um
   registro não anulável com os mesmos posicionais e os mesmos nomes.
7. **`break`** (`emit_js/src/body.rs`). Cada `switch` guarda o tamanho de
   `continue_scopes` quando os seus casos começam, e todo laço empilha ali. O
   `break` sem rótulo usa o rótulo do `switch` só se a pilha não cresceu
   desde então; senão é o `break;` do laço. Vale para o `switch` geral, para
   o `while (true)` dos rótulos de caso (clássico e geral) e dentro de
   *closures*. O SSA (`js_ir`) já resolvia o alvo por uma pilha e recusa
   padrões.

   **`continue`** (JS99). Um `continue` sem rótulo dentro do `while (true)` de
   um `switch` com rótulos de caso sai dele com `state = -2`, e depois do
   `switch` vem o `continue` de novo (`continue_after_switch`). Quando esse
   `switch` está dentro de outro com rótulos de caso, esse segundo `continue`
   segue a mesma regra do `continue` sem rótulo (`emit_unlabeled_continue`):
   sai também do `switch` de fora, até chegar ao laço.
8. **Atribuição.** Dentro de um `try` (corpo, `catch` e `finally`) ou de uma
   função local, onde uma falha no meio deixa as variáveis visíveis, a
   atribuição por padrão grava o valor de cada variável num temporário e
   guarda `a = t` em `PatternScope::writes`. `pattern_cond` põe
   `(a = t1, b = t2, true)` no fim da condição. Fora disso, cada variável é
   gravada quando casa. É a regra do CFE (`hasObservableEffect`,
   `DelayedAssignment`), e a VM, o dart2js e o DDC fazem igual: um *getter*
   que lê a variável por uma *closure* vê o valor novo fora do `try`, e o
   velho dentro dele.
9. **Outros.** O padrão `[]` testa `length <= 0`, como o CFE. O membro de um
   *extension type* apagado num padrão de objeto é a chamada estática sobre
   a representação (`ext_type_read_with_args`). Um `switch` rotulado vai
   num bloco rotulado: o rótulo marcava a atribuição do valor, e `break L`
   era um erro de sintaxe.

**Por que é correta.**

- **2.** O marcador conta exatamente as vezes que o texto final avalia o
  valor. Com 0 o texto não o usa, e só as leituras que o CFE faz mesmo sem
  uso são escritas. Com 1 a leitura acontece uma vez, no ponto em que o
  texto a usaria, depois do que vem antes dela na condição. Com 2 ou mais
  ela acontece uma vez, antes do primeiro uso, e os usos leem o temporário.
- **4.** A flag faz a leitura acontecer na primeira vez que algum lugar
  precisa dela, e os outros lugares recebem o mesmo valor, qualquer que seja
  o caminho de avaliação (curto-circuito, caso que falhou antes). É o que o
  CFE faz com as variáveis do cache.
- **5.** Ler de novo uma propriedade de dados dá o mesmo valor se nada a
  escreveu no meio. Entre dois lugares da mesma chave só rodam:
  - testes de tipo, que não têm efeito;
  - atribuições a variáveis do padrão;
  - leituras do grupo, todas sem efeito por hipótese;
  - guardas sem efeito: os operadores de um primitivo são os do SDK e não
    rodam código do programa, ler um local sem inicializador `late` não roda
    nada, e uma guarda que lança (`~/` por zero) encerra o `switch`.

  Um campo `final` simples recebe o valor nos inicializadores, antes que
  qualquer código veja o objeto, e nada o escreve depois: relê-lo dá sempre
  o mesmo valor, com efeito no meio ou não. O mesmo vale para comparar um
  literal com um valor que já foi lido.
  Uma `as` ou um `!` que falham lançam e encerram o casamento. Excluídos,
  porque podem escrever o campo, e com eles as chaves sem efeito voltam a ter
  flag:
  - as guardas;
  - os *getters*;
  - `[]`, `length` e `containsKey` de coleções não provadas;
  - os operadores do programa;
  - o `==` de constantes que não são literais.
- **7.** O `continue` depois do `switch` só roda quando o `switch` foi
  deixado por um `continue` sem rótulo. A regra do `continue` sem rótulo leva
  ao laço mais próximo; repeti-la de onde o `switch` está chega ao mesmo
  laço.
- **8.** Os temporários recebem os valores na ordem em que o padrão os
  casa, e a lista de gravações só roda depois do último teste e da última
  conversão. Uma falha lança antes de qualquer gravação. As variáveis do
  padrão são distintas (é erro de compilação repetir uma), e então a ordem
  das gravações não muda o resultado.
- **Chaves.** Duas chaves iguais são a mesma leitura: o mesmo nome de
  instância chama o mesmo membro no mesmo objeto, e textos iguais de
  constante são o mesmo valor (o tipo estático entra nas criações e nos
  literais, e o texto-fonte só vale na mesma unidade e com o mesmo tipo).
- **Limite.** Uma constante que a chave não reduz a valor (`const (1 + 1)`)
  e o mesmo valor escrito de outra forma são duas chaves. Cada uma lê uma
  vez, e as duas nunca se misturam.

**Casos.**

- `corpus/js/478_patterns_read_each_value_once.dart` conta as leituras de
  cada forma com *getters*, um `ListBase` e um `MapBase` que contam. Inclui:
  - `switch` com guarda que escreve um campo simples;
  - guarda que lê um local `late` cujo inicializador escreve o campo;
  - *getter* com efeito no mesmo caso;
  - valor `dynamic`, aninhamento e o mesmo `||` num laço, para ver as flags
    zeradas a cada volta.
- `479_pattern_conditions_keep_their_shape.dart`: precedência em todas as
  combinações e formas de registro (posicionais, nomes, anulável, `dynamic`,
  `Object?`).
- `540_break_in_a_loop_inside_a_switch.dart`: `break` e `continue` em `for`,
  `while`, `do`, `for-in` e `await for`, `switch` dentro de `switch` e de
  laço, `try/finally`, rótulos de caso nos dois tipos de `switch`, `async`,
  `sync*` e *closure*. `continueThroughSwitches` é o JS99, com `switch`
  clássico e de padrões.
- `547_pattern_reads_keyed_like_the_front_end.dart`:
  - *getter* sobrescrito, `G<int>`/`G<num>`, duas interfaces, duas
    extensões, `Iterable(length:)` com padrão de lista;
  - constantes pelo valor, com espaço e com `][` no texto;
  - operador de extensão num primitivo, no relacional e na guarda;
  - *extension types*;
  - atribuição vista por um *getter* fora e dentro de `try` e numa função
    local;
  - `break` com rótulo de `switch`.
- `543_pattern_assignment_writes_after_the_match.dart`: atribuição por padrão
  que falha numa lista, numa conversão de registro `dynamic`, num `!`, no
  comprimento, num objeto e num mapa, a troca `(a, b) = (b, a)` e o sucesso.
- `544_collection_patterns_read_once.dart` e
  `545_patterns_read_each_member_once.dart`: contagens de leituras em listas,
  mapas e membros, vindas dos testes do nativo.

Os sete saem iguais na VM 3.6.2 e 3.14.5, no dart2js 3.6.2 e 3.14.5 e no
DDC.

### 16.34 A expressão `switch` sem função anônima

**O defeito** (JS103, `docs/PENDENCIAS.md`). Toda expressão `switch` virava
uma função chamada no lugar, `(() => { … })()`, ou, num corpo `async`,
`sync*` ou `async*`, um gerador delegado com `yield*`. Cada avaliação criava
uma *closure* e um quadro de chamada. O gerador ainda impedia que o corpo
`async` fosse escrito como máquina de estados (§9), porque a máquina recusa
`yield*`.

**A regra** (`FnEmitter::emit_switch_expr`, `emit_js/src/expr.rs`):

1. **Cadeia.** A expressão é `(t = valor, zera, c1 ? b1 : c2 ? b2 : erro)`:
   - `t` é o temporário do valor;
   - `zera` são as flags das leituras compartilhadas (§16.33);
   - `ci` é a condição do padrão do caso `i`, com `&& guarda` quando há
     guarda;
   - `bi` é o corpo;
   - `erro` é o mesmo `StateError("Pattern matching error")` de antes.

   Um caso cuja condição é `true` fecha a cadeia: os casos depois dele não
   podem casar.
2. **Variáveis do padrão.** Com `FnEmitter::hoist_pattern_vars`, cada
   variável que um padrão declara é um temporário da função (`t$N`),
   declarado com os outros no começo dela. O nome é único na função: não
   colide com uma variável de mesmo nome do Dart declarada antes, depois ou
   num bloco de fora.
3. **Captura.** Uma *closure* de uma guarda ou de um corpo que cita uma
   variável do seu caso recebe uma cópia dela no momento em que é criada:
   `((t$5) => closure)(t$5)`. O parâmetro tem o nome do temporário, então o
   texto da *closure* não muda; dentro dela o nome é o parâmetro.
   - Quem decide é `FnEmitter::case_captures`: as variáveis do padrão citadas
     dentro de uma `FunctionExpression` do caso. O nome que uma atribuição por
     padrão escreve (`(x, _) = …`) também conta, embora não seja uma
     expressão (JS271).
   - `FnEmitter::closure_copies` guarda essas variáveis e os seus
     temporários enquanto a guarda e o corpo são escritos. O ramo de
     `FunctionExpression` em `emit_expr` copia as que a *closure* cita
     (`closure_copies_of`), mas só se o nome ainda for aquele temporário, e
     não uma variável de mesmo nome declarada depois.
   - As *closures* dentro dessa *closure* não copiam de novo.
4. **Variável capturada e escrita.** Se uma variável capturada pode ser
   escrita no caso, a expressão continua como a função chamada no lugar, com
   as variáveis do padrão como `let` do bloco do caso, como antes.
   - Contam como escrita: atribuição, `++`, `--`, `for (x in …)`, e qualquer
     atribuição por padrão (que vale para todas as variáveis).
   - A *closure* e o resto do caso têm de dividir a mesma variável, e só um
     bloco por avaliação dá isso.
   - Toda forma de escrita conta igual, inclusive `n = …`, `n += …` e `n++`
     no corpo. O front end oficial recusa essas formas no corpo de uma
     expressão `switch` (UP64, `docs/BUGS-DART-UPSTREAM.md`), mas elas são
     válidas: a especificação só proíbe a atribuição dentro da guarda. O
     dartforge as aceita, e a atribuição dentro da guarda continua recusada.
5. **Comandos.** Se a emissão de uma condição, de uma guarda ou de um corpo
   escreveu comandos, a expressão também continua como a função chamada no
   lugar, com esses comandos no bloco do caso, como antes. Hoje nenhuma
   expressão escreve comandos fora do bloco da sua própria função anônima
   (coleções com `if`, `for` e `?e`), então a regra fica de guarda.
6. **Posições.** A cadeia é uma expressão entre parênteses, válida em
   qualquer posição:
   - retorno, inicializador, argumento, operando;
   - condição e passo de `for`;
   - inicializador de campo, de campo `static`, de campo `late` e de
     variável de topo;
   - argumento de `super(...)` na lista de inicialização.

   Os temporários vão para quem declara os da expressão nessas posições: o
   construtor, a função do inicializador preguiçoso ou o bloco do campo,
   como todo temporário de expressão. Um valor padrão de parâmetro não pode
   ter a expressão, porque ele tem de ser constante e a expressão `switch`
   nunca é.

7. **Inicializador de local `late`.** O texto do inicializador é escrito de
   novo em cada leitura do local, e uma leitura pode rodar enquanto outra
   ainda o avalia (uma *closure* chamada de dentro dele). Se a emissão do
   inicializador criou temporários, ele vira
   `(() => { let t$…; return valor; })()`, com temporários próprios a cada
   avaliação (`emit_var_list`, `emit_js/src/body.rs`). Isso também corrige o
   temporário do valor do `switch`, que já era dividido antes desta seção.
   O inicializador de um local `late` não pode ter `await` nem `yield`, então
   a função comum basta.

**Por que é correta.**

- **Ordem.** O valor é avaliado uma vez, antes de tudo. As condições são
  avaliadas na ordem dos casos, cada guarda logo depois da sua condição, e só
  o corpo do primeiro caso que casa roda. É a ordem do `if (c) return b;` de
  cada bloco da função anônima.
- **Erro.** Sem caso que case, o resultado é o mesmo `dart.throw` de antes, no
  mesmo ponto.
- **Variáveis.** Toda variável de um caso é gravada pela condição desse caso
  antes de qualquer leitura: pela guarda, pelo corpo ou pelo outro lado de um
  `||`, cujos dois lados declaram as mesmas variáveis. Por isso o valor de
  uma volta anterior de um laço, ou de outro caso, nunca é lido. Só uma
  *closure* poderia ler a variável depois, numa volta seguinte, e é a
  regra 3 que a impede.
- **Cópia.** A cópia tem o valor que a variável tem quando a *closure* é
  criada. Sem escrita no caso (regra 4), a variável não muda depois de
  casada: a cópia vale o mesmo que ela por toda a vida da *closure*, como a
  variável própria de cada avaliação no Dart. Um objeto é copiado como
  referência, então as mudanças nele continuam visíveis.
- **Captura indireta.** Uma função local, um `late` com inicializador ou
  uma *closure* de fora da expressão não podem citar uma variável do padrão,
  que só existe na guarda e no corpo do caso. Dentro da expressão, uma
  *closure* é sempre uma `FunctionExpression`, e `case_captures` a vê. As
  funções anônimas que o próprio emissor cria (coleções, a forma da regra 4)
  são chamadas no lugar, antes que a variável mude.
- **Reentrância.** Os temporários são da função em que a expressão está.
  Uma chamada recursiva tem os seus, e uma *closure* que contém a expressão
  tem os seus. A única forma de a mesma função avaliar a mesma expressão de
  novo antes de terminar a avaliação anterior é o inicializador de um local
  `late`, lido de dentro dele mesmo por uma *closure*; a regra 7 dá a ele
  temporários próprios.
- **`await` e `yield`.** Num corpo `async` ou `async*`, o `await` de uma
  guarda ou de um corpo é um `yield` dentro da cadeia. Os temporários são
  variáveis da função: o gerador os guarda entre os passos, e a máquina de
  estados (§9) os leva para o estado, como a qualquer variável da função.

**Casos.** `corpus/js/546_switch_expression_in_place.dart` cobre:
- variáveis de mesmo nome em todos os casos, num laço;
- recursão pelos corpos;
- `sync*`, `async` com `await` na guarda e no corpo, e `async*`;
- a ordem de avaliação;
- uma variável do Dart de mesmo nome declarada depois da expressão no mesmo
  bloco, e outra num bloco de fora;
- expressões `switch` aninhadas com os mesmos nomes;
- as posições que podem não rodar (`&&`, `??`, condicional);
- argumento, inicializador de campo e variável de topo;
- *closure* no corpo, uma por volta;
- *closure* na guarda;
- valor e guarda que lançam;
- cascata, coleção com `if` e `for`, condição e passo de `for`;
- `try/finally`, `Future.wait` e `runZoned`.

`corpus/js/549_switch_expression_case_writes.dart` (`// sdk-wrong: UP64`,
com a saída esperada versionada) cobre a escrita no corpo sem *closure*,
dentro da *closure* (cada volta com a sua variável) e depois de criar a
*closure* (que vê o valor novo), e a *closure* que escreve a variável que o
corpo lê depois.

`corpus/js/548_switch_expression_closures_and_fields.dart` cobre:
- *closures* que capturam, uma por volta, no corpo e na guarda;
- *closures* que citam as variáveis de duas expressões aninhadas;
- atribuição por padrão dentro da *closure*: cada volta guarda e muda a sua
  variável, e a *closure* divide a variável com o resto do corpo;
- variável de mesmo nome declarada dentro da *closure*;
- um objeto capturado e mudado depois;
- *closures* em `sync*`, em `async` com `await` na guarda, e em `async*`;
- a ordem de avaliação com *closures* no corpo;
- campo, campo `static`, campo `late`, argumento de `super(...)` e
  variável de topo;
- local `late` cujo inicializador é avaliado de novo enquanto roda, com a
  variável do padrão e com a guarda, numa função síncrona. O local `late` de
  laço num corpo `async` fica no caso 712, porque ali o dartdevc 3.6.2 guarda
  uma só variável para todas as voltas (UP74).

**Medidas.** Bench de padrões (`shapes` é o laço com a expressão `switch`;
`fields` e `lists` usam o comando `switch`), no Mac mini, em sessão única,
com as rodadas intercaladas; mediana de 9 rodadas, em ms:

| | antes | JS103 | dart2js 3.6.2 | dart2js 3.14.5 |
|---|---|---|---|---|
| `shapes` -O2 | 40 | 23 | 17 | 18 |
| `shapes` -O4 | 41 | 24 | 17 | 17 |
| `fields` -O2 / -O4 | 7 / 7 | 7 / 7 | 10 / 9 | 10 / 9 |
| `lists` -O2 / -O4 | 7 / 7 | 7 / 7 | 10 / 9 | 10 / 10 |

O arquivo do bench fica 98 bytes menor. Os aplicativos ficam menores em
todos os casos, de 288 bytes (`diag`, `suite`, `forms`) a 3.608
(`synth1000`), porque as expressões `switch` do ngx_next e do SDK deixam de
ser funções anônimas (no `showcase`, 8 a menos; no `synth1000`, 49).

O que ainda falta no `shapes` deixa a JS103 parcial em `docs/PENDENCIAS.md`:
o dart2js testa cada classe e lê cada campo uma vez para todos os casos; nós
repetimos o `instanceof` e a leitura em cada caso.
### 16.35 *Mixin* repetido na cadeia de superclasses: um armazenamento por aplicação

Correção (JS14), nos dois perfis. Uma aplicação de *mixin* é uma classe com as
declarações do *mixin*. Quando o mesmo *mixin* está duas vezes na cadeia
(`class E extends MC`, `class F extends E with MC`, ou `with M, M`), há dois
conjuntos de campos: cada um roda os seus inicializadores, `super.x` chega ao de
baixo e os métodos das duas cópias usam o de cima. O dart2js e o DDC guardam os
dois na mesma chave e perdem o de baixo; a VM está certa.

**O que muda no JS.** Só a segunda aplicação de um *mixin* com campos de
instância. Ela vira duas classes:

- `F$mixin0$copy`, com os membros copiados por `dart.applyMixin`;
- `F$mixin0`, acima dela, com os pares de acessores dos campos sobre chaves de
  armazenamento próprias. Os construtores dela rodam os inicializadores do
  *mixin* sobre essas chaves, em vez do `mixinNew`.

Os métodos copiados leem um campo pela chave do membro, e por isso acham o par
de cima. O campo privado do *mixin* repetido passa a ter acessores
(`Ctx::is_repeated_mixin`, em `private_field_is_virtual`), porque uma
propriedade simples seria a mesma nas duas cópias. Os públicos de um *mixin* já
eram acessores.

**Custo.** Nenhum para quem não repete um *mixin*: o texto é o de antes.

**Casos.** `corpus/js/650`: `extends` e `with`, `with M, M`, `class T = Object
with M, M`, *mixin* dentro de *mixin*, *mixin* com `on` e `super`, genérico,
`late` com e sem inicializador, `late final`, a ordem dos inicializadores,
escrita por `super` e `dynamic`, campo sobrescrito entre as duas cópias e campo
`final` constante.

**Sessão de desenvolvimento (JS143).** O JS de uma biblioteca depende de quem
aplica e implementa as classes dela, também em bibliotecas que ela não importa:
a forma dos campos privados, o `mixinNew` e o par de acessores de um campo
covariante. A sessão só reemitia a biblioteca editada e as que a importam, e a
do *mixin* ficava com o texto velho. Agora ela guarda, por biblioteca, um resumo
dessas aplicações e implementações (`crates/dev/src/placements.rs`), feito só
quando o programa é recarregado, porque a hierarquia não muda nas outras
edições. Teste: `a_library_follows_who_uses_its_classes`.
