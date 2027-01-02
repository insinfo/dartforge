# Mensagens entre isolados: N269, N265, N276, N271, N270, N268, N267, N327, N318

Fecha #271, #266, #285, #273, #272, #274, #269, #363, #379, #378 e #473 (N358). **Versão 7**: igual à 6 em dez diffs; muda só o `05-n270` (seção 8). Números de linha da árvore com a série aplicada. Nada foi compilado.

Base: lote 5 v21, `saved/final/01` a `05`, N191, N25, série 3.14.5, N279, N280 e testes, N312 (c52cfcd9cc8b) e N281 (3fce820485cf): árvore `e3943b1c55a5`. Diffs em `target/tmp-perf/saved/messages/`, nesta ordem; a árvore final é `6145aedd3244`. A conferência de nomes não apontou nada.

| Diff | o quê | sha256 |
|---|---|---|
| `00-order` | a cópia visita os objetos em fila, como a VM: é a parte de `ports.rs` da N316 da accc, sem mudança; a recusa (o resto da N316) entra por cima desta série | `c15103f7876f` |
| `01-n269` | a mensagem leva os métodos da classe de todo objeto | `67072f6c4cc8` |
| `02-n265` | hash de identidade | `5c505e1a1419` |
| `03-n276` | auxiliar do runtime só do SDK | `64dc73dd8cbd` |
| `04-n271` | objeto com campo nativo é recusado | `659b8656ac48` |
| `05-n270` | o que os isolados compartilham mantém a identidade | `cf548cecfdc8` |
| `06-n268` | `Expando` e `WeakReference` | `27efd5e17a6d` |
| `07-n267` | `Isolate.exit` move (fecha também a N317) | `9f6dc6fe4b22` |
| `08-n327` | método do SDK destacado e recebido | `b9d46d593c26` |
| `09-kinds` | caso com todos os tipos de objeto, e o catálogo do que o heap guarda fora do objeto | `b876cf5d9dd9` |
| `10-n318` | mensagem que sai do grupo de isolados | `0a44d7382cab` |

N229 e N231 (refazer tabelas de `HashMap` e de identidade) são da tmp-hunt e entram depois. N272 (o caminho até o objeto no texto da recusa) tem ficha própria.

## 1. Causas

O heap de cada isolado é próprio. Uma mensagem vira um grafo de nós e é refeita no destino. O que o heap guarda **fora** do objeto se perde se o grafo não levar. Tudo abaixo foi rodado no JIT e no AOT das duas versões e no nosso `g261`.

| item | programa | por que dá errado | VM | `main` |
|---|---|---|---|---|
| N269 | `Isolate.run(() => vista.toString())` | o grafo leva as tabelas de métodos só dos nós `Instance`, e uma vista é outro nó | o texto | `NoSuchMethodError` |
| N265 | 100 mil `Object().hashCode` | o valor sai do **endereço**, que volta depois da coleta | 99.994 valores | 69.885 |
| N265 | `identityHashCode(E.a)` em dois isolados | a constante é um objeto em cada isolado | igual | diferente |
| N276 | função do programa chamada `_dartforgeTypeError` | o runtime acha os auxiliares pelo nome, e o último registro ganha | `TypeError` | o valor da função |
| N271 | `port.send(RandomAccessFile)` | só a classe com `isolate-unsendable` é recusada | `ArgumentError` | copia |
| N270 | `f<int>`, `Type`, `Capability` ou `() => 1` mandados ao próprio isolado | só constante e texto vão por identidade | o mesmo objeto | outro |
| N270 | `const K(1.0 + 2.0)` | o compilador não sabe o valor, e a constante fica sem getter e sem marca | o mesmo objeto | outro |
| N268 | `Expando` e a chave na mesma mensagem | as entradas estão em `Heap::ephemerons`, e o alvo fraco em `weak_refs` | o valor | `null` |
| N267 | `Isolate.run(() => o)` com o hash já lido | a VM **move**; aqui é cópia, com outro hash, e as tabelas são refeitas chamando o `hashCode` do programa | o mesmo hash, `hashCode` uma vez | outro, duas vezes |
| N327 | `(x as dynamic).gcd` criado num isolado e recebido em outro | o isolado só registra o nome e a chave da função quando a **cria** | `[true, 7, true, true, 7]` | `[false, 7, true, false, null]` |
| N318 | `ping(porta, response: K())` | `ping` e `addOnExitListener` usam a cópia comum | `ArgumentError` | aceita, e o `hashCode` do programa roda num ponto de parada (a N281 já tira isso para `ping`) |
| N318 | constante numa porta nativa | o nativo não tem heap para chamar o getter | o conteúdo, ou recusa | `null` |

## 2. Como a VM faz (fontes da 3.14.5)

- **O que é compartilhado** (`CanShareObject`, `runtime/vm/object_graph_copy.cc`:165-201): constante, tipo, texto, função sem variáveis, `SendPort`, `Capability`, `RegExp`, `StackTrace`, vetor SIMD e as classes `vm:deeply-immutable`. Esses não entram no mapa de cópia.
- **Fracos** (2146-2223): a entrada só vai se outra parte da mensagem copiar a chave. Uma chave compartilhada não é copiada, então a entrada **se perde**, mesmo com a chave na mensagem.
- **Hash:** sorteado, no cabeçalho. Método destacado junta a função e o hash do receptor (`Closure::ComputeHash`, `object.cc`).
- **`Isolate.exit`** (`runtime/lib/isolate.cc`:353-500): só confere e entrega os próprios objetos. Nenhuma tabela é refeita.
- **Fora do grupo** (`MessageSerializer::Trace`, `message_snapshot.cc`:2710-2790, e `IsTypeClassAllowedBySpawnUri`, `object.cc`): números, textos, listas, mapas, conjuntos, listas tipadas, portas e os tipos desses. O resto é recusado com `is a … reachable via`.

## 3. Regras novas

1. **Métodos.** A classe de todo objeto copiado leva a sua tabela.
2. **Hash de objeto comum.** Um número novo na primeira leitura. O contador passa por uma bijeção de 30 bits: os números de um isolado não se repetem em 2^30 - 1 leituras, e os bits baixos não seguem o contador. Cada isolado começa em outro ponto. O número fica em `map`, no cabeçalho; em instância e em objeto grande, numa tabela ao lado da página, que em instância só vale com o bit `HASHED`, apagado pela alocação.
3. **Hash do que os isolados compartilham.** Não depende do isolado: tipo e função, pelo número que têm no processo; constante, pelo **conteúdo** (classe, tipo, valores com a espécie de cada um). É calculado na primeira leitura, sem recursão. O índice que um mapa constante cria na primeira busca fica fora da conta. Vale para `enum`, que é uma constante como as outras.
4. **Auxiliares.** Só os de uma biblioteca do SDK. `_rehashObjects`, só o de `dart:core`.
5. **Campo nativo.** Recusa também quem estende `NativeFieldWrapperClass1`. `Isolate.exit` tem o texto próprio e leva o objeto.
6. **Identidade** (`shared_in_the_vm`). No mesmo isolado, tudo da lista da seção 2 vai por identidade. Uma constante sem valor conhecido ganha getter. A chave dele descreve a operação e, por valor, o que ela lê (`1.0 + 2.0`, `a + 2.0` com o valor de `a`, `x is T`, `f<int>`): a mesma expressão em dois lugares tem um getter só, e mudar `a` muda a chave. Se a expressão lê um tipo, a chave leva também o que os nomes de tipos querem dizer no programa (seção 8). Um corpo antigo continua a ler a constante dele. O objeto de mesmo conteúdo continua a ser um só (`dartforge_canonical_constant`). `f<int>` que o destino não tem passa a ser o dele.
7. **Fracos.** A regra da VM, com a mesma `shared_in_the_vm`: quando a fila acaba, cada entrada cuja chave foi achada leva o valor, que pode achar outras chaves, e assim até nada mudar (`object_graph_copy.cc`:2138-2205, na mesma ordem). Uma chave compartilhada perde a entrada. O que só uma entrada perdida alcança não entra na mensagem.
8. **`Isolate.exit`.** Chave, valor e alvo fraco são arestas comuns, e todos os hashes lidos vão junto. As tabelas só são refeitas se algum objeto do destino **já tinha outro** hash, o que só acontece quando uma recarga do JIT mudou uma constante entre as duas leituras.
9. **Método do SDK destacado.** O processo guarda o nome e a chave que algum isolado registrou. Quem recebe a função os copia antes de perguntar o hash dela. O programa não registra nada a mais.
10. **Fora do grupo.** A recusa da VM, na mesma ordem de visita. Uma constante vai a uma porta nativa pelo conteúdo. Assim nenhum código do programa roda quando uma mensagem de controle é montada.

**Ordem em `materialize`:** métodos, constantes, tipos e `f<int>`, nós, arestas, `late`, fracos, hashes, N327, `f<int>` novo, tabelas.

**Limites que ficam:**

- Um objeto `deeply-immutable` mandado a **outro** isolado é copiado: cada isolado tem o seu heap. Não é o mesmo objeto depois de ir e voltar; tem o mesmo hash se ele já tinha sido lido.
- Um hash desses lido só depois do envio pode diferir entre os dois isolados.
- Se o `hashCode` do programa lança quando um mapa é refeito, as tabelas dos `Expando` da mesma mensagem não são refeitas. A VM refaz; a mensagem não chega em nenhum dos dois.
- `f<T>` feito por uma variável de tipo não é constante, na VM também não.

## 4. Lugares

| Arquivo | funções |
|---|---|
| `runtime/src/heap.rs` | `identity_hash` 3882, `shared_origin` 3911, `constant_hash` 3927, `constant_values` 3984, `read_identity_hash` 4011, `give_identity_hash` 4024, `visit_body_references` 4641, `set_ephemeron` 8690 |
| `runtime/src/space.rs` | `scattered` 496, `first_identity_hash` 503, `hash_by_the_page` 2169, `next_identity_hash` 2239; `Page::hashes`; a linha do relatório de memória |
| `runtime/src/core.rs` | `dartforge_note_tearoff` 447, `adopt_tearoff` 478, `dartforge_canonical_tearoff` 545, `canonical_tearoff` 573, `Closure_computeHash`, `object_hash` 1475 |
| `runtime/src/ports.rs` | `WeakEdge` 134, `Carry` 152, `shared_in_the_vm` 168, `Reached` 180, `register_unsendable_class` 292, `block_node` 356, `refused_outside_the_group` 434, `copy_to_graph` 501, `materialize` 1023, `redo_copied_expandos` 1229, `port_send` 2283 |
| `runtime/src/isolates.rs` | `sendable`, `Isolate_sendOOB`, `Isolate_exit_` |
| `runtime/src/types.rs`, `dart_values.rs`, `layout.rs` | `type_kept_in_the_group` 372; `throw_argument_error_value` 12; `HASHED` |
| `emit_native/src/lower/` | `constants.rs`: `constant_key` 82, `evaluated_key` 768, `getter_of_key` 830; `value_keys.rs`: `types_hash` 61, `key_with_operations` 124, `is_operation` 152, `operation_key` 176, `element_by_form` 252, `text_in_file` 292, `type_in_text` 302; `Context::types_hash`; `unsendable.rs`: `line` 72, `extends` 126; `sdk_source.rs`: `is_runtime_helper` 3155; `dynamic_invocation.rs`: `guarded_helper` 87 |
| `emit_native/src/pruning/rti_table.rs` | as linhas `U` ficam também quando vive uma nativa de `Isolate` |
| `effects.tsv`, `ownership.tsv` | `port_send` agora pode lançar por código Dart: `1 1 1` e `pending-dart` |
| `runtime/tests/message_state.rs` | catálogo: uma tabela nova sobre objetos precisa dizer o que a mensagem faz com ela |

Nenhuma função nova exportada e nenhuma chamada nova por endereço guardado: `_rehashObjects` usa `dart_v1` (`exceptions_tables.rs`:279), já listada.

| Modo | efeito |
|---|---|
| JIT | o mesmo; depois de uma recarga que muda uma constante, a regra 8 compara os hashes |
| `--memory arc` | `set_ephemeron` e `set_weak_target` avisam o ARC (`arc_observe`); em `exit`, `arc_settle` roda antes, para um fraco não trazer de volta o que já morreu |
| wasm | só o hash e as constantes: não há mensagens entre isolados |
| JavaScript | nada |

**APIs usadas:** `canonical_instance` `heap.rs`:2564, `constant_getter` 2655, `tearoff_code` 2660, `late_indices` 3442, `set_weak_target` 8683, `arc_settle` 9470; `static_instantiation` `core.rs`:584, `tearoff_receiver` 1352, `tearoff_key` 503; `redo_copied_indices` `ports.rs`:1269, `to_portable` 851; `export` `types.rs`:343, `import` 356, `dartforge_rti_object_type` 2528; `helper` `natives_lists.rs`:40; `dartforge_argument_error_value` `exceptions.rs`:412, `dartforge_exception_throw` 262; `with_roots` `gc_roots.rs`:8; `canonical_constant` `constants.rs`:693, `type_recipe` `rti.rs`:229, `forwarded_creation` `calls.rs`:847.

## 5. Resultado previsto

- Casos 995, 998 a 1005, 1118, 1119 e 1120 iguais às duas VMs em todos os modos do nativo. 998, 1119 e 1120 já foram rodados no JIT e no AOT das duas versões: as quatro saídas são iguais. No `main`, 1119 tem 28 das 38 linhas diferentes, e 1120, 41 de 66.
- `check-effects.py` verde com a linha nova de `port_send`.
- **Tamanho:** programa sem isolado, menos de 1 KB; sem `Expando`, menos de 3 KB. As linhas `U` ficam em programa que usa `Isolate` sem mandar mensagem: menos de 1 KB.
- **Memória:** numa página com hash lido de instância, 4 bytes por bloco. Nada para objeto sem hash lido.
- **Tempo:** primeira leitura numa página, até 1 µs; em página que já tem a tabela, 3 a 8 ns a mais que hoje; leituras seguintes, poucos ns. Mensagem comum, até 3%. **Não medido.** A condição do coordenador vale: se a leitura de hash ficar mais lenta que no oficial, otimizar antes de entrar (`bench` `t265.sh`, na fase 6).

## 6. Teste de mesa

**Hash.**
- Objeto em `p` lê 5 e morre; outro nasce em `p`: o cabeçalho novo tem `HASHED` apagado e o objeto lê 6.
- `n40 = N(n39, n39)` até `n0`: a pilha de `constant_hash` calcula cada um uma vez; são 82 passos, e não 2^40. Teste com 20 mil níveis.
- `Two(null, 0)`, `Two(0, null)`, `Two(false, 0.0)`, `Two(0.0, false)`: a espécie entra na conta, quatro hashes.
- `const {1: 'a'}`: o isolado A lê o hash e depois busca, o B busca e depois lê. O índice é uma lista tipada, que nenhuma constante do programa pode ter num campo: conta como nulo nos dois. Teste `identity_hash_of_a_constant_map_does_not_see_its_index`.
- `const <Object>[1.5]` e `const <Object>[2.5]`: numa lista de qualquer tipo o número está numa caixa. O valor dela entra na conta, e os hashes diferem. Teste `identity_hash_of_a_constant_list_sees_the_numbers_in_boxes` e 19 constantes no caso 998.
- `const (a: 1)` e `const (b: 1)`: cada forma de registro com nomes tem a sua classe, e a classe entra na conta. Estão no caso 998.
- `const K(E.a)`: o campo é uma constante sem hash; vai para a pilha, recebe o seu, e `K` termina.

**Fracos.**
- `[Capability(), WeakReference(cap), Expando()..[cap] = dados]`, com `dados` um `TransferableTypedData`: `cap` é compartilhada, a entrada não entra, `dados` não é visitado e continua do remetente. É o contraexemplo da revisão da versão 3, e está no caso 1119.
- `Expando` com 200 entradas em que cada valor é a chave seguinte: a lista de espera é lida uma vez, e cada valor põe a próxima chave na fila. Na ordem contrária são 200 leituras da lista, como na VM.
- Ordem: `[expando, {first}, a, [{second}]]`, com os valores de `a` e `b` sendo tabelas. As tabelas são refeitas em `first`, `second`, valor de `a`, valor de `b`. Rodado nas quatro VMs, no caso 1119.
- Chave já morta: vale 0, não é objeto, e a entrada não entra na espera.
- A mesma mensagem por `Isolate.run`, com a chave sendo um objeto comum: `Move` segue a chave e o valor, e a tabela não é refeita.

**Identidade e funções.**
- `[f<int>, holder]` para um isolado que nunca criou `f<int>`, com `holder` constante que o contém: o getter de `holder` o cria primeiro, a procura o acha e o nó não é alocado.
- `tear(37)` recebido: `adopt_tearoff` roda depois dos nós e antes de qualquer hash. O hash levado (regra 8) e o calculado são iguais, porque a chave é do processo e o receptor 37 é lido por valor.
- `const K(1.0 + 2.0)` em dois lugares: duas posições e dois getters; `canonical_instance` devolve o mesmo objeto.

**`exit`.**
- Mapa com chave de `hashCode` próprio: não é chamado. É o programa da #363, no caso 999; as quatro VMs escrevem `hash`, `received`, `hash`, `1 true`.
- Constante cujo hash os dois isolados leram antes da mensagem: o número sai do conteúdo, e é o mesmo.
- Recarga que muda um campo de `E.a` entre as duas leituras: `give_identity_hash` não troca o que já existe, `same_hashes` fica falso e as tabelas são refeitas. Recarga que não mudou essa constante: nada é refeito.
- `TransferableTypedData` já consumido: passa, como na VM.

**Fora do grupo.**
- `{K()}` em `ping`: a pilha visita o conjunto (`X`), os argumentos do tipo `Set<K>` e os dados. O último empilhado sai primeiro: a lista de dados, e nela `K` → `is a regular instance`. É o texto da VM.
- `<K>[]`: só os argumentos do tipo → `is a Type: K`. `<Map<String, int?>>[]`: todos da lista → vai.
- `const <int>[1]` numa porta nativa: vai pelo conteúdo. Teste `native_port_receives_the_contents_of_a_constant`.
- `ping` com `K` que tem `hashCode`: recusado antes da cópia e antes da fila `before_next_event` da N280; nada roda.

**Um programa que funciona hoje e deixa de funcionar:** o que manda objeto com campo nativo, ou responde `ping` com objeto próprio. As duas VMs recusam os dois.

## 7. Discussão

Primeira e segunda revisões: nas versões anteriores (`SERIE-MENSAGENS.v3.txt`). Terceira (sonnet e astra63, sobre a versão 3):

| objeção | resposta |
|---|---|
| valor de `enum`, e constante que o contém, com hash diferente em cada isolado | **aceita**: todo hash de constante vem do conteúdo (regra 3). Rodado: `w5` |
| `Capability` como chave fraca leva dados que o remetente deveria manter | **aceita**: `shared_in_the_vm` é a regra única de identidade e de fracos. Conferida com 29 espécies de chave |
| método do SDK recebido muda de hash | **aceita**: N327, reproduzido |
| a marca de recarga fica ligada para sempre e chama o `hashCode` do programa | **aceita**: a marca saiu; compara o hash das constantes da própria mensagem |
| constantes diferentes com o mesmo hash (`null`, 0, `false`, `0.0`) | **aceita**: a espécie entra na conta |
| hash calculado em toda constante, lida ou não | **aceita**: na primeira leitura |
| tabela separada de hash de constante tem um leitor que não a consulta | **aceita**: a tabela saiu, e com ela o bit `CONSTANT_HASH` |
| constante nova com getter chega nula numa porta nativa | **aceita**, e já era assim com as outras: N318 |
| mensagem de controle pode rodar código do programa | **aceita**: N318 recusa como a VM |
| erro guardado entre os dois passos perde o traço e as raízes | **aceita**: nada é guardado; o segundo passo não roda depois de um erro (limite na seção 3) |
| a tabela ao lado da página não aparece no relatório de memória | **aceita** |
| `_StackTrace` e `Error` achados só pelo nome | fora da série: é outra busca, em `selectors.rs`; anotada para uma issue depois de reproduzida |
| refazer a tabela de um `HashMap` chama o `hashCode` do programa uma vez a mais que a VM | é da N231 (tmp-hunt), levado a ela |
| `mark_constant` também marca `enum` antes do fim da inicialização | sem efeito: o hash é lido depois, e nada o lê no construtor constante |

Quarta (sonnet, sobre a versão 4; o filtro da OpenAI barrou a astra63, e o segundo revisor é o neon):

| objeção | resposta |
|---|---|
| número em caixa, dentro de uma lista constante, não entra no hash | **aceita**: `constant_values` abre a caixa; teste e caso novos |
| os dois testes de hash de constante usam a classe 7, que é a de texto | **aceita**: usam a 300 |
| `(a: 1)` e `(b: 1)` com o mesmo hash | não procede: são classes diferentes, e um registro não tem palavras depois dos campos (`boxes.rs`:245) |
| `_hashMask` do mapa constante pode mudar na primeira busca | não procede: o construtor já o grava (`compact_hash.dart`:650), e `_createIndex` só confere |
| `_rehashObjects` pode faltar na imagem separada do SDK | não procede: a imagem exporta as funções de topo, e esta aparece no `nm -gU` da `libdfsdk` de hoje |

Quinta (neon, sobre a versão 4):

| objeção | resposta |
|---|---|
| `heap.rs` usa `crate::abi::TYPE_CLASS`, e o texto do runtime que o executável compila não tem o módulo `abi` | **aceita**: não compilaria no AOT. O número passa para `layout.rs`, que os dois têm (`02-n265`). Procurado no runtime inteiro: era o único |
| `Pointer` é copiado, e a VM o compartilha | **aceita**: rodado nas duas VMs, `identical` e o mesmo hash, no mesmo isolado e em outro. Linha `I Pointer` (`10-n318`; a `05-n270` estava certa e a 10 a desfazia). Linha nova no caso 1005 |
| registro com nome é recusado em `ping` como `regular instance`, e a VM diz `Record` | **aceita**: rodado nas duas VMs. A classe de um registro com nome é `SHAPE_BASE_ID + k`, agora em `layout.rs`. Duas linhas novas no caso 1120 |
| `const K(a + 2.0)`, com `a` mudado numa recarga, troca o valor que um corpo antigo lê | **aceita** na leitura do código: as duas gerações dariam o mesmo nome à constante. A versão 5 pôs na chave o resumo do texto do programa; a versão 6 troca por uma chave do que a constante lê (ver abaixo). Rodado: a seção 8 |
| subclasse de `Expando` perde as entradas | **recusada**: `Expando` é `final`. Numa biblioteca `@dart=2.19`, que ainda pode estender, as duas VMs também perdem as entradas (`null` em todas, menos numa posição de uma rodada) |
| `waiting.swap_remove` muda a ordem dos valores de um `Expando` | **recusada**: a VM faz a mesma troca (`object_graph_copy.cc`:2196-2199) |
| `ByteData` e os vetores faltam em `TYPES_THAT_LEAVE` | **recusada**: as duas VMs recusam `ByteData`, `<ByteData>[]`, `Float32x4` e `<Float32x4>[]` com `is a Type` |
| mensagem de controle chama `materialize` fora do escopo do ARC | **recusada**: as mensagens de controle não passam por `materialize`; os chamadores são a entrada do isolado e `dispatch_next`, os dois dentro do escopo |
| objeto sem raiz num teste (`identity_hash_of_a_constant_list_sees_the_numbers_in_boxes`) | sem efeito: esse heap de teste não coleta |
| o que uma porta nativa aceita | esta série não muda a lista, só a forma da constante (regra 10) |

## 8. A chave de uma constante avaliada pelo programa (`05-n270`)

**Regra.** A mesma chave quer dizer o mesmo valor e o mesmo tipo, no programa e entre duas recargas. Um corpo parado lê o lugar pelo nome com que foi compilado, e a recarga põe nos lugares o valor novo. Então, se o valor muda, o nome tem de mudar.

| o que a expressão lê | o que entra na chave |
|---|---|
| número, texto, outra constante, local ou global | o valor |
| operação | a operação e as chaves dos operandos |
| nome de tipo (`is T`, `T`, `f<T>`, `T.new`) | o texto, a biblioteca e a parte; e `types_hash` |
| função destacada | o símbolo, o tipo dela (`type_in_text`) e `types_hash` |
| função genérica que o contexto instancia, por qualquer nome | os argumentos de tipo |

`types_hash` é um número só por compilação: imports, exports, typedefs e o cabeçalho de cada declaração fora do SDK (`extends`, `with`, `implements`, `on`, limites, representação de tipo de extensão). Só é calculado se alguma constante avaliada lê um tipo.

O que não tem chave segue como hoje: construído a cada avaliação e trocado pelo canônico.

**Por que não o tipo resolvido, no caso de `is`.** (b) e (d) não se resolvem com `stable_type`: o nome do tipo é o mesmo e a resposta muda. As alternativas eram avaliar `is` no compilador (precisa do valor de todo operando, que é o que falta) ou ficar sem chave na recarga (o JIT voltaria a errar a identidade entre isolados). O número custa menos: editar um import, um typedef ou um cabeçalho de classe dá nome novo às constantes avaliadas que leem um tipo, e só a elas.

**Crescimento.** As posições crescem só quando um valor lido muda, ou com uma das edições acima. O getter antigo prende a geração em que nasceu, como já acontece com `const K(a)`. Na versão 5, com o texto do programa inteiro na chave, toda recarga prenderia uma.

### Rodado, nas duas VMs e no main de hoje

| programa | VMs | main de hoje | com a série |
|---|---|---|---|
| três constantes guardadas, recarga que edita outra função, `identical` | `[true, true, true]` | igual | igual |
| `a` passa de 1.0 a 9.0: função nova, closure guardada, objeto guardado, `identical`, corpo parado | `K(11.0) K(3.0) K(3.0) true K(3.0)` | `K(11.0) K(11.0) K(3.0) false K(3.0)` | igual ao main: a closure guardada é da N334 |
| (a) `typedef F` muda: `K(1 is F)`, `K(F)`, `[if (1 is F) …]` | corpo novo com a resposta nova, corpo parado com a antiga | igual | igual |
| (b) `A` deixa de implementar `B`: `K(const A() is B)` | `false` no corpo novo | **`true`** no corpo novo | `false`, com a N292 (#318) |
| (c) `import` de outro arquivo com a mesma classe: `K(T)`, `K(v is T)`, `K(T.new)` | como (a) | igual | igual |
| (d) tipo de extensão muda a representação: `K(1 is Id)`, `K(Id)` | como (a) | igual | igual |
| (e) a assinatura muda: `K(f is int Function(int))`, `K(C.new is C Function(int))` | como (a) | igual para `f`; `C.new` não rodado no main | igual |
| 16 formas (caso 1212), `identical` no isolado, vinda de outro e pela própria porta | tudo `true` | 15 das 16 `false` vindas de outro isolado, 14 das 16 pela própria porta | tudo `true` |
| duas constantes que usam a mesma função genérica com tipos diferentes (N358, #473) | `true true` | `true false` | `true true` |

O main de hoje acerta (a), (c), (d) e (e) porque não dá chave a estas formas. Com o texto sozinho na chave (versão 6), o corpo **parado** passaria a ler a resposta nova. A objeção estava certa. O corpo novo não corria esse risco, porque a recarga roda de novo o getter de toda constante já lida (`gc_roots.rs`:651).

**Testes.** Caso 1212; `the_name_of_an_evaluated_constant_follows_only_what_it_reads` (`tests/contract.rs`); e `cli_evaluated_constants_follow_the_edit` (`cli/tests/reload_state.rs`), com (a), (b), (d) e (e) no mesmo programa e um corpo `sync*` parado. As duas linhas esperadas saíram iguais nas duas VMs. O (c) pede dois arquivos e esse teste tem um só: fica rodado à mão (`scratchpad/types`). O teste só passa com a N292 junto, por causa do (b).

### Revisão do sonnet

| objeção | resposta |
|---|---|
| duas classes com `static const g` de funções genéricas diferentes têm a mesma chave | **aceita** (versão 7): a função entra por valor |
| constante local perde a instanciação | **aceita**; o mesmo erro existe no main com valores simples: N358 |
| a assinatura de uma função destacada não entra na chave (sobre a 7) | **aceita**: `type_in_text`, caso (e) |
| uma constante global com nome (`const b = 1 is F; const K(b)`) entra pelo nome, e o corpo parado lê o valor novo | **aceita, e já é assim no main**, também com objeto, lista e conta. Não é desta série: N360 (#479), com a N333 |
| chave repetida no mesmo programa, pânico, recursão, tempo exponencial, compilação | não achou nada |

A mudança de `type_in_text` entrou depois dessa revisão e não voltou a um modelo.

### As duas perguntas menores

- **N327, endereço reaproveitado:** o JIT descarrega gerações (`jit/src/reload.rs`, fase 3), mas `noted_tearoffs` só guarda endereços do SDK: `note_sdk_tearoff` volta sem fazer nada fora da biblioteca do SDK (`llvm/selectors.rs`:310-313), e ela nunca é descarregada (`jit/src/ffi.rs`:1502). O endereço de uma função do programa é o do trampolim, que também não sai (`reload.rs`:6).
- **Catálogo do 09:** `target/tmp-tools/places.py ÁRVORE [REPOSITÓRIO]` repete `places()` sobre uma árvore do git e lista as linhas que faltam ou sobram. Nesta série: 69 lugares, 69 nas listas.

Os quatro motivos de recusa: nenhuma assertiva mudou; não há retorno antecipado novo (sem chave, o caminho é o de hoje); nenhuma otimização é desligada; a regra cobre todas as formas de expressão constante menos `for` e padrão em coleção e o atalho `.nome` instanciado, que seguem como hoje.
