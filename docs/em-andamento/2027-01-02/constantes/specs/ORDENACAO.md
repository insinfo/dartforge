# Ordenação: N205 (#172), N213 (#180), N214 (#181), N282 (#293)

Base: lote 5 v21 (árvore e55e3fe6). Cinco diffs em `target/tmp-apps/saved/`, um commit cada, nesta ordem, cada um por cima do anterior:

| Diff | sha256 (início) | O que faz | Fecha |
|---|---|---|---|
| `ORD-1.diff` | 4291cc75 | `compareTo` de dois `double` e de dois `num` no lugar | parte da #172 |
| `ORD-2.diff` | 4cef7768 | `String.compareTo` de oito em oito bytes | #181 |
| `ORD-3.diff` | eaf41193 | resultado `int`, `double` ou `bool` de uma função sem caixa | parte da #172 e da #180 |
| `ORD-4.diff` | 1a0e47f2 | leitura e escrita dos elementos dentro do `sort` | #172, #180 |
| `ORD-5.diff` | 9eaa785b | `sort` das listas numéricas de `dart:typed_data` | #293 |

Nada foi compilado. A versão anterior e as duas revisões dela estão em `old/ORDENACAO.v1*.md`.

## 1. Causa

Não há uma causa só: são cinco custos independentes, e cada diff tira um. Medidas de `fichas/m/sort.dart` e `sort2` a `sort4`, `--optimize`, Mac mini, provisórias (não sozinhas na máquina). Cada tempo é de uma ordenação de 20.000 elementos com a cópia da lista incluída, nos dois lados.

| Ordenação | Nossa, µs | Oficial 3.6.2, µs |
|---|---|---|
| objetos por quantidade e preço (`double.compareTo` no empate) (#172) | 7747 | 3274 |
| a mesma, com `<` e `>` nas duas comparações | 3633 | 1943 |
| objetos por nome (`String.compareTo`) (#181) | 6733 | 5676 |
| `List<int>` com função (#180) | 3048 | 1631 |
| `List<double>.sort()` (#293) | 14520 | 3331 |
| `List<double>` com função | 15666 | 1808 |
| `List<String>.sort()`, com função | 8567, 6543 | 7101, 5323 |
| `List<num>.sort()` | 11587 | 4678 |
| `Int64List.sort()`, com função | 6128, 4957 | 3559, 2418 |
| `Float64List.sort()`, com função | 10490, 17440 | 4075, 4524 |
| `String.compareTo` sozinho | 10,5 ns | 2,42 ns |

A desmontagem (`m/sort.ours.s`, `m/sort.aot.s`) e o código mostram:

1. **`compareTo` de `double` e `num`** (ORD-1). `lower/intrinsics.rs` (v21, `compare_to_int`) só trata `int` com `int`. Dois `double` ganham caixa e vão pelo seletor a `_Double.compareTo`, que olha as classes de novo. O `int` natural já era feito no lugar.
2. **`compareTo` de `String`** (ORD-2). `native_sdk/core/string_patch.dart:344` compara uma unidade por vez; `codeUnitAt` já é no lugar, mas testa o limite nas duas strings a cada unidade.
3. **Resultado da função** (ORD-3). `call_typed_closure` (`lower/closures.rs`) recebe o `int` em registrador, põe em caixa para juntar com o caminho lento, e o chamador tira. O `phi` impede o otimizador de apagar o par.
4. **Elementos** (ORD-4). Na cópia genérica, `a[i] = v` num `List<E>` não tem escrita direta (`write_op: None`, `lower/typed_items.rs:177-195`): cada escrita vai pelo seletor ao `[]=`, que confere `E`. A leitura de um `double` como `E` cria uma caixa. `List<double>` não tem cópia própria, e `List<num>` e `List<String>` passam cada comparação por `Comparable.compare`.
5. **Listas tipadas** (ORD-5). A classe não é de lista do núcleo: o teste falha e o acesso vai sempre pelo seletor, nas leituras e nas escritas.

Tamanho hoje: `_dualPivotQuicksort` tem 45.044 bytes, a cópia `Int` 45.692 e a `IntWith` 57.984, porque cada acesso repete os caminhos raros (180 a 190 instruções escritas, das quais poucas executadas).

## 2. Como o oficial faz

- `sdk/lib/internal/sort.dart`: o mesmo algoritmo nas duas versões, um corpo só. No AOT, o laço da inserção lê o comprimento, o armazenamento e o elemento sem chamada (`m/sort.aot.s:82105-82130`).
- O resultado da função de comparação volta em caixa (`Smi`) também no AOT: a chamada é seguida do teste do bit e do deslocamento (`m/sort.aot.s:82134-82144`). Aqui ficamos melhores que ele.
- `_Double.compareTo`: `sdk/lib/_internal/vm/lib/double.dart:341`. `int.compareTo`: `integers.dart:219`. `_StringBase.compareTo`: `string_patch.dart`, uma unidade por vez.

O oficial decide o acesso pelo tipo que a análise do programa inteiro achou para o receptor. Nós compilamos a biblioteca uma vez, separada do programa, e por isso a decisão é tomada na entrada do `sort`.

## 3. Regra que passa a valer

**ORD-1.** `a.compareTo(b)`:
- dois `double`: comparação de chaves inteiras (`@df.compare_double`). A chave é o padrão de bits, com os bits abaixo do sinal invertidos nos negativos (`-0.0` vira -1 e `0.0` vira 0), e o maior inteiro para todo NaN. A ordem das chaves é a de `_Double.compareTo`.
- `num` com `num` ou com `int`: `@df.compare_num` resolve dois `Smi`, dois `double`, e um inteiro até 2^53 com um `double` (exato nessa faixa). Para o resto responde 2, e o membro da biblioteca compara.
- `double` com `int` ou `num`: o membro, como hoje.

**ORD-2.** `_StringBase.compareTo` chama `_compareUnits`, `external`. Duas strings da mesma largura são lidas por palavras de oito bytes; o bit mais baixo que difere diz a unidade (os alvos são little-endian). Larguras diferentes vão por unidade. O método em Dart continua a existir, e a chamada `dynamic` e a função extraída conferem o argumento nele.

**ORD-3.** A chamada de uma variável local ou parâmetro com tipo de função entrega o valor na representação do tipo estático do retorno. O caminho uniforme tira a caixa antes da junção. Os outros 30 usos de `call_function_value` não mudam: continuam a receber uma referência.

**ORD-4.** Um `pragma` só aceito em `dart:_internal`, `dartforge:own-elements`, diz que todo `a[i] = v` da função, com `a` o primeiro parâmetro, guarda um valor lido de `a`. Então a referência é escrita, com a barreira do coletor, sem conferir `E`. As funções do `sort` são assim: todo valor escrito vem de uma leitura da mesma lista. `ListBase.sort` escolhe, pelo tipo reificado da lista, a cópia de `int`, a de `double` (com e sem função), ou a genérica com uma comparação de tipo estático (`String`, `num`).

**ORD-5.** `Sort.sort` e `Sort.sortRange` olham a classe uma vez (`_sortTyped`). Uma lista numérica de `dart:typed_data`, ou uma vista, vai à cópia marcada `dartforge:typed-elements`, cujas leituras e escritas escolhem a largura pela classe.

**O que sai do caminho rápido** (índice fora, outra forma de armazenamento, vista não modificável, lista escrita no programa) chama `elementOfSorted` ou `setElementOfSorted`, uma função só para todas as cópias, que faz o acesso normal. É ela que diminui o tamanho.

**Por que é correto:**
- O comprimento, a classe do armazenamento e o endereço são lidos em cada acesso. Nenhum atravessa a chamada da função de comparação, que pode mudar a lista.
- A referência escrita já estava na lista, logo é do tipo dela. Uma lista compacta (`List<int>` vista como `List<Object>`) não tem a forma geral: `df.core_len_writable(lista, GERAL)` dá 0, e o `[]=` normal escreve.
- A representação da escrita vem do tipo do **receptor** (`writable_of`), e não do tipo de leitura do alvo. Foi o erro da versão anterior: escrevia referências numa lista tipada.
- O parâmetro é reconhecido pelo endereço do local (`alloca`), e não pelo nome: uma variável interna de mesmo nome não herda a regra.
- `df.typed_write_int` guarda os bits baixos sem saturar. Só recebe valores lidos da mesma lista, que já cabem nela, inclusive em `Uint8ClampedList`.
- As cópias são o algoritmo geral com outros nomes: o teste `tests/sort_copies.rs` compara os textos de cada uma com o geral.

**Quando não vale:** uma classe de lista do programa continua como hoje (o seletor com tipo) mais uma chamada direta por acesso. `List<double>` com uma função que aceita `num` vai à genérica, porque os parâmetros dela são caixas. As listas de SIMD não são `List<int>` nem `List<double>` e vão à geral.

## 4. Lugares afetados

| Lugar | Muda? | Por quê |
|---|---|---|
| `native_sdk/internal/sort.dart`, `collection/list.dart` | sim | ORD-4, ORD-5 |
| `native_sdk/core/string_patch.dart` | sim | ORD-2 |
| `lower/typed_items.rs`, `fn_builder.rs`, `mod.rs`, `expressions.rs`, `assignment.rs` | sim | ORD-4, ORD-5 |
| `lower/intrinsics.rs`, `lower/strings.rs`, `lower/closures.rs`, `lower/calls.rs` | sim | ORD-1, ORD-2, ORD-3 |
| `llvm/ir_boxes.rs`, `ir_strings.rs`, `ir_typed.rs` e os `HELPER_EFFECTS` | sim | nenhuma função nova coleta nem lança |
| `optimize/arc/contracts.rs` | sim | contratos das funções novas |
| `optimize/simplify.rs:504` | não | uma função `df.*` sem "write" no nome é considerada pura; as de escrita se chamam `typed_write_*` e `list_write_ref` |
| `natives.rs`, `effects.tsv`, `ownership.tsv`, `tests/ownership.rs`, `natives_strings.rs` | sim | `DartForge_string_compare`, `0 0 0` e `normal` |
| `selected_sdk_manifest.json` | sim | três arquivos e `core_fingerprint`; `sdklist.py` aceita os cinco passos |
| `runtime-indirect-calls.tsv`, `production_levels.tsv`, `sdk_patches.rs` | não | nenhuma chamada por endereço; o JavaScript não usa estes arquivos |
| Quem chama `Sort` | não | `ListBase.sort`, as listas tipadas (`typed_data_patch.dart`, que chama `Sort.sort` com `Comparable.compare`), `sortRange`, `CastList.sort` (repassa à lista de origem), as listas não modificáveis (lançam antes) |
| AOT com e sem `--optimize`, JIT | sim | a descida é a mesma; sem `--optimize` a biblioteca é compilada em O0 (N172) e o ganho é menor |
| ARC | sim | `list_write_ref` e `list_storage` já têm a forma do ARC (`lower/lists.rs:88-130`, contratos em `contracts.rs`) |
| Coletor com estresse | igual | a escrita usa a barreira; nenhum endereço atravessa uma chamada |
| WebAssembly | sim | a base é a biblioteca `vm`, que tem `ClassID`; uma lista de JavaScript não tem classe de `dart:typed_data` e vai à geral |
| Recarga, Linux, Windows, 32 bits, 3.6.2 e 3.14.5 | igual | nada depende do sistema; `sort.dart` é igual nas duas bibliotecas |
| JavaScript, todos os níveis | não | outro emissor e outra biblioteca |
| Pilha mostrada | sim | um erro dentro da comparação de um `List<double>` mostra `Sort._insertionSortDoubleWith` no lugar de `Sort._insertionSort`, como já é com `List<int>`. As funções comuns não aparecem (`dartforge:hidden-frame`) |

## 5. Previsto

- Saída igual em todo o corpus. O caso 1129 já dá a mesma saída nas duas VMs e no compilador de hoje (AOT, `--optimize`, coletor com estresse): é a linha de base, e continua igual.
- Tempo, no máximo o oficial em cada linha da seção 1. Estimativa: objetos ≤ 3000 µs; por nome ≤ 5300; `int` com função ≤ 1600; `double` ≤ 2600 e ≤ 1800; `String` ≤ 7000 e ≤ 5300; `num` ≤ 4600; listas tipadas ≤ 3500, 2400, 4000 e 4500; `String.compareTo` ≤ 2,4 ns.
- Tamanho: o caminho raro de cada acesso passa de cerca de 150 instruções a uma chamada. As três cópias de hoje somam 148 KB. Como a escolha é feita em execução, um programa que ordena uma lista leva as seis (geral, `Int`, `IntWith`, `DoubleWith`, `TypedInt`, `TypedDouble`); elas somam menos que as três de hoje. Se somarem mais, a previsão falhou.
- Memória: some uma caixa por `double` lido e por `int` fora do `Smi` devolvido.
- Classe de lista do programa com a ordem natural de `int`: igual a hoje, mais uma chamada direta por acesso. É a linha que pode piorar; é medida na fase 6 (`m/sort4.dart`, `Mine`), e se piorar mais de 2% a cópia `Int` não recebe o `pragma` nesse caminho.
- **Se uma linha ficar acima do oficial, a previsão falhou: parar e desmontar.**

## 6. Teste de mesa

| Entrada | Caminho | Resultado |
|---|---|---|
| 0, 1, 2, 33 e 34 elementos | `right - left <= 32`: até 33 elementos é inserção, 34 é quicksort | igual |
| a função esvazia a lista | comprimento relido, índice fora, função comum | `RangeError` de hoje |
| a função acrescenta elementos | armazenamento relido | igual |
| a função lança | a lista fica como estava naquele passo; a escrita é feita antes da comparação seguinte, na mesma ordem | igual |
| `List<Object>` que é `List<int>` | sem função: a comparação natural de `int`; com função: geral, leitura com caixa, escrita pela função comum | igual |
| `List<bool>` com função | geral; forma compacta, função comum | igual |
| `List<int>` com armazenamento geral (elementos grandes) | forma diferente, função comum | igual |
| `<Object>[1, 'a'].sort()` | geral com `_compareAny` | `TypeError` de hoje |
| `<num>[2, 1.5, nan, 0, -0.0, 2^53 + 1, 2^53 (double)]` | `0` com `-0.0`: chaves 0 e -1, 1; `2^53 + 1` é `Smi` fora da faixa: 2, membro | igual |
| `[nan, -0.0, 0.0, inf, -inf]` | chaves | `-inf, -0.0, 0.0, inf, nan` |
| dois NaN de bits diferentes | as duas chaves são o maior inteiro | 0 |
| `'é'` e `'z'`, `'a'` e `'ab'`, `''`, uma e duas larguras, `U+FFFF` com um par substituto | por unidade, como o oficial | igual |
| string cujo comprimento não é múltiplo de 8 | a última palavra é lida inteira (as unidades são completadas até 8 bytes) e o que passa é apagado pela máscara | igual |
| `(s as dynamic).compareTo(1)` | o método em Dart confere o argumento | `TypeError` de hoje |
| `Uint8List.asUnmodifiableView().sort()` | `df.typed_len_any_writable` dá 0 (classe fora de 22 a 49), função comum | `UnsupportedError` |
| vista no meio de um buffer, `Float32List` de dois elementos | largura pela classe; não passa do fim da vista | bytes vizinhos iguais |
| `Uint64List` com o bit 63 | `int` com sinal, como no oficial | igual |
| `Float32x4List.sort(f)` | `is List<int>` e `is List<double>` falsos | geral |
| função que não é closure (objeto com `call`) | caminho uniforme, caixa desfeita antes da junção | igual |
| lista do programa que conta acessos | `Sort.sort` lê `length` uma vez, como hoje | contagens iguais (1129) |

Programa que poderia quebrar: o que observa a ordem das chamadas da função, ou a lista no meio da ordenação. O caso 1129 compara as duas coisas em 18 tipos de lista e dez tamanhos.

## 7. Discussão da versão anterior

| Objeção (v1) | Resposta |
|---|---|
| A escrita de `Typed` usava o tipo de leitura do alvo, que não existe numa atribuição simples: gravaria referências numa lista tipada, e além do fim de uma vista (astra63) | Aceita: era um erro real. A representação vem do receptor, e os casos `views` e `Float32List` entraram no 1129 |
| Não é uma causa só; os tempos incluem a cópia; são 20.000 elementos (astra63) | Aceita: seção 1 reescrita |
| O oficial devolve o `int` em caixa no AOT (astra63) | Aceita: seção 2 |
| O parâmetro era reconhecido pelo nome (astra63) | Aceita: agora pelo endereço do local |
| `sortRange` não tomava a mesma decisão (astra63) | Aceita: `_sortTyped` nos dois |
| A classe de lista do programa ficava mais lenta, porque ia à cópia geral (astra63) | Aceita: fica na cópia que já usava; resta uma chamada direta |
| `compare_nums` perdia o seletor com tipo (astra63) | Aceita: `mark_checked(&b)` antes da chamada |
| A pilha simbólica muda de nome (astra63) | Aceita e dita na seção 4: já é assim com `List<int>` desde antes |
| Cópias demais (os dois) | Eram nove; são três novas (`DoubleWith`, `TypedInt`, `TypedDouble`), e o caminho raro comum as faz menores |
| `List<double>` com uma função que aceita `num` ficaria mais lenta na cópia de `double` (sonnet) | Aceita: `by is! int Function(num, num)` a deixa na geral |
| `List<bool>` ficaria mais lenta, porque a cópia só trataria a forma geral (sonnet) | Não acontece nesta versão: a leitura trata as quatro formas no lugar (`read_indexed`); a escrita vai à função comum, como hoje vai ao seletor |
| `<num>` misto paga `df.compare_num` antes da mesma chamada (sonnet) | Em parte: inteiro pequeno com `double` agora é resolvido ali; sobra o inteiro além de 2^53, com um teste a mais |
| Um tipo que não é `int` nem `double` na cópia tipada leria mal a memória; as listas de SIMD são a entrada (sonnet) | Aceita: `typed_elements_of` só aceita `I64` e `F64`, e a entrada exige `is List<int>` ou `is List<double>` |
| Todas as cópias ficam no programa, porque a escolha é em execução (sonnet) | Aceita: seção 5 corrigida |
| O ganho dos objetos é incerto (sonnet) | Aceita como risco: é a linha que decide a fase 6. Se ficar acima do oficial, paramos |
| Uma análise no lugar do `pragma` | Recusada: a prova é do algoritmo, e teria de atravessar a recursão. O `pragma` só vale em `dart:_internal`, e o teste das cópias garante que elas não divergem |

## 8. Código

Os cinco diffs da tabela do começo. Testes: `crates/emit_native/tests/sort_copies.rs`; casos `corpus/native/1077`, `1080`, `1082` e `1129`.

## 9. APIs conferidas (linhas depois dos cinco diffs; `crates/emit_native/src`, salvo indicação)

| API | Definição |
|---|---|
| `primitive`, `c`, `runtime_class_id` | `lower/intrinsics.rs:30`, `:25`, `:58` |
| `core.num_class` comparado a `Some(*class)` | uso em `lower/intrinsics.rs:165-182` |
| `mark_checked(&Operand)` | `lower/typed_entry.rs:635` |
| `call_by_name_with_typed_receiver(Operand, bool, AccessKind, &str, &[Evaluated])` | `lower/sdk_source.rs:356` |
| `call_uniform_closure`, `type_abi`, `call_typed_closure` | `lower/closures.rs:1357`, `:151`, `:1246` |
| `list_helper(&str, Vec<(Operand, Type)>, Type)`, `list_storage_inline` | `lower/lists.rs:88`, `:124` |
| `typed_helper`, `fast_length`, `read_indexed`, `store_indexed`, `store_list_element`, `shape_code` | `lower/typed_items.rs:513`, `:528`, `:731`, `:957`, `:1452`, `:1595` |
| `lookup_local`, `Mode::Memory(Operand)`, `Operand: PartialEq` | uso igual em `lower/typed_items.rs:50-58` |
| `call_direct(usize, Option<Operand>, Vec<Operand>)` | `lower/members.rs:1826` |
| `top_level_function(&str, &str) -> Option<usize>` | `lower/literals.rs:879` |
| `has_pragma(&Program, &Interner, usize, &str) -> bool` | `source.rs:222` |
| `coerce`, `operand_type`, `new_block`, `set_block`, `is_terminated`, `emit`, `terminate` | `lower/fn_builder.rs:881`, `:1081`, `:1107`, `:1118`, `:1144`, `:1148`, `:1183` |
| `@df.list_storage`, `@df.list_write_ref` | `llvm/ir_lists.rs:47`, `:85` |
| `@df.typed_data`, `@df.typed_cid`, `@df.core_len_writable`, `@df.typed_len` | `llvm/ir_typed.rs:33`, `:39`, `:255`, `:315` |
| `@df.string_code_unit` | `llvm/ir_strings.rs:77` |
| `layout::cid::{typed, view, FIRST_TYPED, FIRST_VIEW}` | `crates/runtime/src/layout.rs:287`, `:292`, `:196`, `:198` |
| `string_units`, `TextRef::units` | `crates/runtime/src/natives_strings.rs:145`, `text.rs:433` |
| LLVM: `llvm.cttz.i64(i64, i1)`, `fcmp uno`, `ashr`, `lshr`, `fptrunc` | referência da linguagem, LLVM 22 |
| Dart: `ClassID.getID`, `cidInt8Array`, `numPredefinedCids` | `sdk/lib/_internal/vm/lib/class_id_fasta.dart:12`, `:31`, `:43`; valores em `lower/intrinsics.rs:58-95` |
| Dart: `identical`, `Comparable.compare` (constante, uma só função extraída) | `dart:core` |

## 10. Arquivos, funções e tabelas que mudam

- **ORD-1:** `llvm/ir_boxes.rs` (`df.double_key`, `df.compare_int`, `df.compare_double`, `df.compare_num`, `df.compare_boxed_num`, `HELPER_EFFECTS`); `lower/intrinsics.rs` (`compare_to_int` vira `compare_numbers`; novas `number_repr`, `compare_nums`); `optimize/arc/contracts.rs`; caso 1077.
- **ORD-2:** `llvm/ir_strings.rs` (`df.string_compare`), `llvm/mod.rs` (declaração de `llvm.cttz.i64`), `lower/strings.rs`, `natives.rs`, `contracts.rs`, `runtime/{effects.tsv,ownership.tsv,src/natives_strings.rs,tests/ownership.rs}`, `core/string_patch.dart`, `selected_sdk_manifest.json`; caso 1080.
- **ORD-3:** `lower/closures.rs` (`call_function_value`, novas `call_function_value_scalar` e `call_value`, `call_typed_closure`), `lower/calls.rs`; caso 1082.
- **ORD-4:** `lower/typed_items.rs` (`OwnElements`, `declare_own_elements`, `own_elements_of`, `readable_of`, `writable_of`, `shared_access`, `read_indexed`, `store_indexed`, `store_list_element`), `fn_builder.rs`, `mod.rs`, `expressions.rs`, `assignment.rs`, `internal/sort.dart`, `collection/list.dart`, `selected_sdk_manifest.json`, `tests/sort_copies.rs`.
- **ORD-5:** `llvm/ir_typed.rs` (`df.typed_len_any_writable`, `df.typed_write_int`, `df.typed_write_double`), `contracts.rs`, `lower/typed_items.rs` (`typed_elements_of`, `fast_length`, `store_indexed`), `internal/sort.dart`, `selected_sdk_manifest.json`, `tests/sort_copies.rs`; caso 1129.

`collection/list.dart` e `lower/typed_items.rs` também mudam na N170 (#111), em outras funções.
