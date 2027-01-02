# RECARGA: cada texto do programa com as suas classes, constantes e funções

Dona: a33f. Só `dartforge reload`. Um executável não muda em nada: nem nome, nem IR.
"Texto" aqui é uma versão do programa. "Texto antigo" é o de qualquer versão anterior que ainda pode rodar.

## 1. A regra

1. **O que foi decidido no código fica com o texto que decidiu.** Valor de constante, corpo de closure (com os valores padrão dela) e `case` de um `switch`: cada texto lê o que ele mesmo escreveu. A posição de um campo **não** entra aqui: o objeto muda de forma (regra 4), e o texto antigo tem de achar o campo pelo nome.
2. **O que é perguntado ao programa na hora segue o texto novo.** Função, método, construtor, variável, valor padrão omitido, resposta de `is`: o texto antigo vê a versão nova enquanto a chamada dele ainda serve.
3. **O que saiu do texto continua como estava na última versão que o tinha**, para quem ainda o usa: classe, valor de `enum`, função, variável.
4. **Um objeto é da classe que tem hoje o nome da classe dele.** Os campos comuns guardam o valor. O objeto muda de forma uma vez só, na publicação.

A especificação da linguagem não fala de recarga. O resultado esperado de cada linha foi medido antes de escrever o código.

O nosso código novo lê o valor pelo tipo escrito. Por isso um valor que não cabe no tipo novo nunca pode ficar no lugar novo.

## 2. Quem aponta para quê

| quem pode sobreviver à edição | aponta para | pertence a | estado |
|---|---|---|---|
| corpo parado em `async`, `async*`, `sync*` | quadro próprio, funções pelo nome, posições de campo, constantes | texto antigo | posições e valores omitidos errados (N333, N334) |
| closure guardada | corpo, capturas | texto em que nasceu | roda o corpo novo (N402) |
| função de topo ou método guardado como valor | entrada pelo nome | texto novo; se saiu, o último corpo | certo |
| objeto vivo | classe pelo número, campos por posição | classe de hoje | certo com N406, N274 |
| objeto de classe que saiu | tabela de métodos, supertipos, regras de tipo | última versão da classe, com as superclasses de hoje | N381 feito; faltam N375, N376, N383, N390 |
| mensagem na fila | classe pelo número, campos por posição | passa para o heap de destino na entrega | N275 |
| constante lida | lugar e getter | texto que a leu | N387 |
| valor de `enum` | lugar e getter | o mesmo objeto em todos os textos | N298 |
| chave da tabela de constantes | conteúdo do objeto | conteúdo de hoje | N407 |
| variável | lugar pelo nome | programa, um lugar só | errado se o tipo muda (N351) |
| isolate criado depois | registros do texto novo | texto novo e as classes que saíram | N376 |
| isolate que nasce durante a publicação | registros do texto em que nasceu | texto novo | passo 1, seção 6 |

## 3. Onde o dartforge aplica a regra

- **Nomes que separam os textos:** `emit_native/src/lower/{mod,constants,value_keys}.rs`, `lower/closures.rs` (nome da closure), `lower/async_sm.rs` (`$q`, o hash do corpo parado).
- **O que passa de um texto ao outro pelo IR:** linhas `; df.class`, `.cone-parent`, `.shape`, `.former`, `.made`, `.live`, `.fields`, `.enum`, `.enum.deleted`, `.enum.left`, `.constant`, `.async-frame`. Leem: `emit_native/src/{context,lib}.rs`, `llvm/refresh.rs`, `jit/src/{migration,frame_layouts,reload}.rs`.
- **Decisões de programa fechado:** os 128 usos de `Context::reloadable`.
- **Publicação:** `jit/src/reload.rs`; no runtime `dartforge_set_migration`, `dartforge_publish_generation`, `settle_left_classes`, `settle_kept_classes`, `dartforge_refresh_constants`.
- **Objetos e mensagens:** `Heap::migrate_instances`, `Heap::rekey`, `Graph::with_layouts_of`.
- **Recusa e reinício:** `jit/src/migration.rs` (`plan_fn`), `cli/src/jit.rs` (`live_reload`, código 75).

## 4. Tabela das edições

Um programa por célula em `target/tmp-perf/reload/p/`. "Antigo" é o corpo parado ou a closure já rodada. Nosso: binário 0fb37c55f, antes de N381, N387, N298 e N274.

| edição (programa) | texto novo, esperado | texto antigo, esperado | nós | entra em |
|---|---|---|---|---|
| **classe** apagada (`class_gone`) | objeto mantém campos e métodos | idem | feito | N381 |
| classe deixa de estender (`class_stops_extending`) | `TypeError` ao usar como a antiga | `NoSuchMethodError` | lê outro campo | passo 5 (N379) |
| método novo na subclasse (`class_new_override`) | vale | vale | antigo usa o velho | passo 4 |
| `super` de classe apagada (`super_of_gone`) | vale o novo | vale o novo | velho | passo 5 (N375) |
| argumentos da superclasse (`super_args`) | `NoSuchMethodError` | objeto como era | **o processo cai** | passo 5 (N390) |
| duas formas da interface (`two_forms`) | as duas | as duas | uma | passo 5 (N383) |
| classe renomeada (`class_renamed`) | `TypeError` | última versão | **número sem sentido** | passo 5 (N379) |
| parâmetro de tipo a mais (`type_parameter_added`) | recusa | recusa | **aceitava, e a mensagem chegava sem sentido** | N413: recusa |
| quem criava a classe saiu (`last_creation_gone`) | mantém | mantém | feito | N384 |
| `case` da classe apagada (`switch_case_gone`) | segue | último corpo | `StateError`, de propósito | N391 |
| classe nova (`class_added`) | vale | vale | antigo não a vê | passo 4 |
| **campo** troca de ordem (`field_order`) | segue o nome | segue o nome | antigo e mensagem errados | passos 1 e 4 |
| `late` troca de ordem (`late_order`, `late_inserted`) | segue o nome | segue o nome | lança | passo 1 (N274, N275) |
| campo muda para tipo que não serve (`field_type`) | `TypeError` ao ler | idem | reinicia | passo 2 |
| campo muda para tipo que serve (`field_wider_type`, `field_becomes_late`) | mantém o valor | mantém | reinicia | passo 2 |
| campo apagado (`field_gone`) | sai | `NoSuchMethodError` | **lê memória de outro campo** | passo 4 |
| campo novo com inicializador (`field_new_initializer`) | roda o inicializador | | reinicia | passo 2 |
| campo novo anulável com inicializador (`field_new_nullable`) | roda (42) | | **`null`, e a mensagem derruba o processo** | passos 1 e 2 |
| campo novo sem valor (`field_new_no_value`) | `TypeError` ao ler | | reinicia, de propósito | passo 2 |
| **constante** muda (`const_scalar`, `const_object`, `const_type`) | a nova | a antiga | feito | N387 |
| campo de classe de constantes apagado (`const_class_field_gone`) | recusa | recusa | aceita; antigo lê errado | passo 4 |
| valor de `enum` apagado, ordem do `enum` | objeto "apagado" | `==` continua verdadeiro | feito | N298 |
| `enum` vira classe (`enum_to_class`) | recusa | recusa | já recusava, e reiniciava sozinho | N413: recusa sem reiniciar |
| **variável** muda de tipo (`variable_type`) | mantém o valor antigo | mantém | **número sem sentido** | passo 3 (N351) |
| variável para tipo que serve (`variable_wider_type`) | mantém | mantém | **o processo cai** | passo 3 (N351) |
| inicializador muda (`variable_initializer`) | mantém o valor | mantém | certo; um isolate novo usa o novo | diferença: o isolate novo roda o texto novo |
| variável apagada | | `NoSuchMethodError` | último valor, de propósito | |
| variável que muda de tipo, escrita pelo texto antigo (`var_shared`) | vê o valor escrito | um lugar só: `2, 2, 2, 1.5, 2.5, 2.5` | dois lugares | passo 3 |
| variável que muda de tipo e volta (`var_three`) | 9, 9, 9, 10, 10, 10 | idem | a medir | passo 3 |
| variável que sai do texto e volta (`var_back`) | começa de novo: 1 | lê a nova: 1 | fica com o valor velho | passo 3 |
| variável que vira getter (`var_get`) | o getter | o getter novo | último valor | passo 4 |
| **função**: corpo novo (`function_body`) | vale | vale | certo | |
| valor padrão (`function_default`) | vale | vale | antigo usa o velho | passo 4 (N334) |
| quantidade ou tipo de argumento (`function_arity`, `_parameter_type`, `_result_type`) | vale | arity: última versão; tipo: `NoSuchMethodError` | última versão | passo 4 |
| função apagada ou vira getter | | última versão | certo | |
| **closure guardada**: corpo novo (`text_of_the_body`) | | continua a antiga | roda a nova | passo 4 (N402) |
| closure inserida antes de outra (`closure_inserted`) | | continua a antiga | a medir | passo 4 |
| extensão vira método, tipo literal, argumento de tipo (`EDITS2`) | vale | ver `reload/out` | a medir | passo 4 |
| **função parada num `await`** | coluna "texto antigo" de cada linha | | | passo 4 (N333) |
| **mensagem na fila** | objeto com os campos novos | | trocados | N275 |
| mensagem a outro isolate com uma constante que ele nunca leu, e a classe dela muda de campos | `GValue::Constant` roda o getter antigo | | valores trocados, lido no código, sem programa ainda | passo 4 |
| **isolate criado depois** | conhece a classe apagada | | `TypeError` | passo 5 (N376) |

Uma closure que nunca rodou e usa algo apagado fica com a última versão, como a que já rodou.

## 5. Os passos, um commit por passo

**Feito e entregue:** N381, N384, N389, N391, N372, N406, N407, N298, N387 (com N360).

**Passo 1, entregue:** N274 e N275 (objeto e mensagem passam para os campos novos). Falta recusar duas edições que têm de ser recusadas: classe que ganha ou perde parâmetro de tipo, e `enum` que vira classe ou o contrário.

**Passo 2, campos que mudam de tipo ou que nascem. Só depois do passo 4:** o corpo antigo lê o campo por uma posição e com um tipo fixos. A mudança de forma deixa de ser só "posição de origem". O texto novo emite, por classe mudada, uma função que recebe o objeto e preenche o que a cópia não resolve: testa e converte o valor antigo para o tipo novo, marca o campo que virou `late` como escrito, e põe o valor do campo novo. O esperado é rodar o inicializador na primeira leitura de cada objeto (`field_init`: `0 1 1 2 2 1`). Nós só o rodamos na publicação quando ele é constante ou cria um objeto sem efeito visível; nos outros a edição continua a pedir reinício. A mesma função roda nos nós de uma mensagem. Um valor que não cabe, ou um campo sem valor possível, cai na proteção da seção 7.

**Passo 3, variáveis (N351), entregue em `saved/n351`.** O lugar de uma variável do programa leva o tipo no nome. Só um dos lugares tem o valor: o que está com a marca 1. Qualquer outro número quer dizer "pergunte à função de leitura ou de escrita do seu tipo".
- *Leitura do texto antigo:* o caminho rápido só vale com a marca 1; sem ela, chama a função de leitura, que o texto novo define de novo: lê a variável de hoje, confere contra o tipo antigo e converte. Não coube: `TypeError`.
- *Escrita do texto antigo:* olha a marca; sem ela, chama a função de escrita, também definida de novo. É uma leitura e um desvio por escrita, só na recarga; a medir.
- *Na publicação:* `df.move_variables` leva o valor do lugar da versão anterior para o do tipo novo, conferido e convertido. O lugar novo é sempre reescrito.
- *Não cabe* (`int` em `String`): o texto novo começa pelo inicializador e o antigo continua com o valor dele, sem aviso.
- *Saiu do texto e voltou:* começa de novo. Enquanto está fora, o texto antigo lê o último valor.
- *Ganhou inicializador:* fica com o valor que tinha.
- *Isolate criado depois:* nasce sem marca, então o texto antigo pergunta às funções de hoje.

**Passo 4, texto antigo que pergunta (N333, N334, N402).** Muda um ponto da v6 da N333, porque a tabela a contradiz: função apagada, com outra quantidade de argumentos ou que virou getter **não** lança: roda a última versão.
- O corpo parado e a closure já nascem, no modo de recarga, na forma aberta: membro de classe do programa por nome, função e construtor do programa por um adaptador por declaração e forma da chamada, nenhuma posição de campo fixa.
- Cada texto novo redefine o adaptador enquanto a chamada serve. Se não serve, o adaptador fica como estava e leva à última versão.
- O nome da closure leva um hash do texto dela. Corpo igual: o mesmo nome, e nada muda. Corpo mudado: outro nome, e a closure guardada continua a antiga.
- Função, método e closure cujo nome saiu do programa são descidos de novo, na forma aberta, a partir do programa anterior.

O preço é tempo de execução no modo de desenvolvimento dos corpos parados e das closures. Precisa de medida antes de entrar.

**Passo 5, objeto de classe que saiu (N375, N376, N379, N383, N390).** Um registro do processo guarda, por classe que saiu, o nome, a superclasse, os métodos próprios, as arestas e as regras de tipo. A tabela dela é refeita a cada publicação: métodos próprios sobre os que a superclasse tem hoje (N375). Um isolate novo lê o mesmo registro (N376). As regras guardam uma lista de formas por interface, e o teste olha todas (N383). Uma aresta que muda de argumentos de tipo conta como perdida: o objeto fica com a forma em que nasceu, e o código novo que pede a outra recebe `TypeError` (N390). Ler um objeto como uma classe que ele não estende mais é conferido onde o valor entra no código novo (N379).

## 6. Isolate que nasce durante a publicação, e isolate ocupado

Um isolate só entrava na lista dos que param ao chegar ao laço de eventos. Antes disso a publicação não esperava por ele, e o código que ele rodava podia ser descarregado. Desde a N274 ele entra antes de ter heap e espera o fim de uma publicação em curso. (A versão anterior desta seção dizia que a função de entrada já roda dentro do laço. Está errado: a medida abaixo mostra que não.)

**Efeito novo:** um isolate cuja função de entrada é um cálculo longo segura a publicação até terminar. Antes só segurava depois do primeiro evento.

Medido com `reload/r/busy_v1.dart` e `busy_v2.dart`, em que a entrada calcula por 12 s e chama `step()`, mudada pela edição:

| | o isolate principal já roda o texto novo antes de a entrada acabar | a entrada vê o `step()` novo no meio do cálculo |
|---|---|---|
| esperado | sim | sim |
| nós, c609be332 (antes da N274) | sim, sem segurança | não (o corpo de `step` foi copiado para dentro do laço) |
| nós, d2d965441 | não: a publicação espera (lido no código, ainda não rodado) | não |

**Como resolver, em duas partes:**
1. *Edição só de corpos* (nenhuma linha `; df.` de classe, campo, constante, `enum` ou variável muda): não há nada a converter no heap do isolate ocupado. A publicação troca os endereços e não espera por ele. Cada isolate confirma ao chegar ao seu laço, e as versões antigas só saem da memória depois da última confirmação. Falta provar no código que as áreas de variáveis e as tabelas do isolate ocupado continuam válidas até lá.
2. *As outras edições* continuam a esperar: o quadro que está rodando tem posições de campo fixas. O aviso "waiting for the program to reach a safepoint" passa a dizer qual isolate está ocupado.

A parte 1 é a N415 (#603), escrita por cima da N425. Ela depende da N424: sem ela o `step()` continua copiado dentro do cálculo.

## 7. A proteção: recusar e oferecer reinício

Hoje já há o caminho: a recarga recusada diz o motivo, e a CLI reinicia o programa com o texto novo (código 75). A avaliação é sobre **quando** usá-lo no lugar de um resultado errado.

**Condição proposta:** a edição cai num caso da lista **e** existe algo vivo que ela atinge (objeto da classe, variável já lida, corpo parado). Os isolates estão parados nessa hora, então a pergunta tem resposta exata. Sem nada vivo, a edição passa.

| caso | cobre? | o que o programador perde |
|---|---|---|
| N351 variável que muda de tipo | sim | o estado, ao mudar o tipo de uma variável já lida. Comum; o passo 3 é melhor |
| N274, N275 `late` e mensagem | sim | o estado em toda edição de classe com `late`. Já resolvidos sem ela |
| N375, N376, N383 objeto de classe apagada | sim | o estado ao apagar ou renomear uma classe com objeto vivo |
| N379 classe que deixa de estender | sim | idem |
| N390 argumentos da superclasse | sim | pouco: edição rara, e hoje o processo cai |
| parâmetro de tipo a mais, `enum` que vira classe | sim | nada: a recusa é o certo |
| campo sem valor possível, ou valor que não cabe | sim, já existe | hoje reinicia mesmo sem objeto vivo; com a condição, perde menos |
| N298, N387, N360 `enum` e constantes | não serve | o estado em quase toda edição: constante é o que mais se edita. Já resolvidos sem ela |
| N333, N334, N402 corpo parado e closure | não serve | o estado em quase toda edição: um programa com interface tem sempre um `await` parado e closures guardadas |
| N372, N381, N384, N389, N391 | já feitos | |

**Cobre 8 das 19:** N274, N275, N351, N375, N376, N379, N383 e N390. **Não serve para 6:** N298, N333, N334, N360, N387 e N402. As outras 5 já estão feitas.

**Decisão do coordenador:** ligada só nas quatro edições, com a mensagem dizendo a declaração, o arquivo e a linha. A edição não entra e o programa continua como estava. É a N413.
- A N351 (#461) tirou o caso dela da lista. A N390 (#533) continua aberta até a correção de verdade, e tira o dela.
- Parâmetro de tipo e `enum`: a recusa já é o comportamento final.
- N390: só recusa quando os argumentos mudam o tipo de um campo herdado, que é o caso da queda. Sem campo desse tipo a edição já dá o resultado certo, e quatro testes do `main` provam isso (`created`, `subclasses`, `arguments`, `isolate_created`).
- A condição "existe algo vivo" ficou de fora: a comparação é entre os dois textos.
- Campo que muda de tipo, ou novo e sem valor, já reiniciava antes e continua assim até o passo 2.

## 8. Testes

Cada passo leva os seus programas da tabela para `crates/cli/tests/fixtures/reload_*`, nas duas memórias, com as linhas esperadas. Onde o nosso resultado é outro de propósito, a linha diz por quê. O IR de `run`, AOT, `--optimize` e WebAssembly tem de ser igual byte a byte antes e depois.

## 9. Resposta à revisão (sonnet)

Os contraexemplos foram rodados (`reload/s/*`).

| ponto | resposta |
|---|---|
| 1, passo 2 antes do 4 | aceito: o passo 2 vai para depois do 4 |
| 2, texto antigo escreve em lugar de outro tipo | aceito no passo 3 (função de escrita conferida) e no 4 (acesso pelo nome, conferido dos dois lados) |
| 3, uma variável vira duas | aceito: `var_shared` prova que o lugar é um só; o passo 3 foi redesenhado |
| 4, `int Function()` guardada e a função passa a dar `String` | aceito: `fn_result` dá um número sem sentido no nosso lado. `int` e referência têm a mesma assinatura no LLVM, então a entrada por assinatura não separa os dois. Número próprio, antes da N375 |
| 5, adaptador com nome só da declaração | aceito em parte: a entrada por assinatura já existe; o nome leva também os tipos do chamador |
| 6, hash só do texto da closure | aceito: o hash é do corpo já resolvido, com as capturas e a assinatura |
| 7, campos herdados de classe que saiu | a conferir no nosso binário; entra no passo 5 |
| 8, classe apagada que volta com outros campos | recusado: a sessão guarda os campos da classe que saiu (`kept_fields`), e o teste `class_back` cobre |
| 9, classe que deixa de estender | já feito na N379: o valor é conferido contra o tipo declarado |
| 10, regra 1 contra regra 4 | aceito: texto corrigido |
| 11, inicializador na publicação | aceito: o certo é rodar na primeira leitura; passo 2 mudado |
| 12, "não cabe" descoberto tarde | não se aplica ao passo 3, em que não caber não recusa; aceito no passo 2: primeiro conferir todos os isolates, depois mudar |
| 13, lugar por tipo com valor velho | aceito, e já estava no desenho: o destino é sempre reescrito |
| 14, mais de uma versão | aceito: o passo 4 guarda os corpos abertos de todas as versões, e não só da anterior |
| 15, conta da seção 7 | aceito: 8 cobertas, 6 não servem (N298, N333, N334, N360, N387, N402), 5 feitas |
| 16, outros casos na proteção | decidido: só as quatro |

## 10. Ordem de entrega

N413 (proteção), N351, N424, N430, N425, N415 (edição só de corpos), N434 (função que muda de tipo), N333, N334 (com os valores por omissão que o chamador escreve, `super.m()` e `super.campo`), N375, N376, N383, N390, N402, e por fim os campos (passo 2). Ordem do coordenador em 02/01.

## 11. O que o código de uma sessão com edições pode copiar e concluir

Vale para `dartforge reload` (`Context::open_text`). `dartforge run`, o modo `--restart` e o executável não ligam essa opção, e o código deles é o mesmo de antes, byte a byte: todo desvio novo está atrás dela.

### 11.1 Cópias de corpo (N424, #631)

Regra: o código de uma versão só tem cópia de um corpo que nenhuma edição muda, ou que é parte dele mesmo.

O otimizador do HIR (`optimize/inline.rs`, única passagem que copia corpo numa sessão) pode copiar:

| O que | Por que a cópia não envelhece |
|---|---|
| função do SDK (`df.dart$3a…`) | o SDK não muda dentro da sessão; o que ela chama do programa vai pelo seletor ou pela closure |
| getter de tipo (`df.rti.…`) | o nome leva o tipo inteiro: outro tipo é outro nome |
| constante (`dfc.…`) | o nome leva o conteúdo (N387); o código antigo tem de continuar a ler a dele |
| closure sem nome e função local (`…$clo…`, `…$d…`) | são parte do corpo em volta: um corpo antigo fica com as suas |

Nada mais: getter, setter, operador, construtor, fábrica, método, função estática, membro de extensão, acesso a variável e criador de objeto são todos `df.…` do programa, e `lower::mark_replaceable` passa por todas as funções do módulo depois da redução e antes da primeira passagem. Uma espécie nova de função do programa entra na regra sem ninguém a listar: a lista é das exceções. As mesmas funções contam como as que lançam (`effects::do_not_throw`), porque a versão seguinte pode lançar; as closures também, porque a entrada delas é estável.

As outras passagens que juntam ou especializam corpos não rodam numa sessão: `constant_args`, `constant_specialize` e `primitive_clamp` estão dentro da poda, que só o executável faz; `physical_devirtualize`, `checked_double_roundtrip` e `fold_fixed_subtype_tests` pedem `arc_fixed_ancestry`, que só o executável tem. `escape`, `scalar_coalesce` e `string_lengths` olham uma função de cada vez.

No LLVM, cada função do programa é chamada pela entrada estável: `version_definitions` (`crates/jit/src/ffi.rs`) dá à definição um nome da geração e deixa no lugar do nome antigo só a declaração da entrada. O LLVM não vê o corpo atrás dela e não tem o que copiar. Ele copia só as funções `internal` e `private` da própria geração, que são ajudantes sem texto do programa. A marca `noinline` vai junto, como segunda barreira.

Fica fora: a closure achada pelo número de ordem, que troca de corpo no lugar quando a edição muda a quantidade de closures da função (N402).

### 11.2 A entrada de uma função (N430, #632)

Regra: a entrada é a mesma enquanto a assinatura Dart é a mesma. O tipo de retorno nativo de uma função `void` dependia do corpo (`=> e`, `return e;`, `async`) e dos membros que a sobrescrevem; na sessão é sempre `Ref`. O lado oposto é a N434.

**Assinatura que muda (N434, #640).** Regra: cada assinatura Dart de uma função é uma entrada. A primeira tem o caminho da função como nome, e as outras somam um número. A assinatura é a espécie, o tipo estendido, os parâmetros na ordem, com nome e tipo, e o tipo do resultado. O IR leva todas na linha `; df.function`. Cada versão define de novo as entradas antigas que a função de hoje atende (`lower/reload_functions.rs`): confere os argumentos, preenche os que faltam com os valores de hoje, chama a função e confere o resultado. Um valor que não serve lança `TypeError`.

| edição (`reload_signatures`) | esperado | nós |
|---|---|---|
| resultado `int` para `String`; parâmetro `int` para `String` | `TypeError`, ou o valor novo | `TypeError` na chamada: o código antigo leria outra representação |
| parâmetro ou resultado que continua a servir, parâmetro opcional ou nomeado a mais, ordem dos nomeados, construtor com essas mudanças | a função nova | igual |
| parâmetro obrigatório a mais | `NoSuchMethodError` ou a última versão | última versão, pela decisão sobre a N333 |
| parâmetro opcional a menos | a função nova, se a chamada não o passava | última versão: a chamada passa sempre todos, e não dá para saber. Fica para a N334 |
| função com parâmetro de tipo, ou cujos tipos usam um | a função nova | última versão. Fica para a N334 |

### 11.3 Escolhas pelas classes do programa (N425, #633)

Regra: o código de uma versão não escolhe nada pela lista de classes, de membros ou de campos do texto dele. Pergunta ao objeto, ao runtime ou a uma função que cada versão define de novo.

| Escolha | Lugar | Na sessão |
|---|---|---|
| chamada direta ou `switch` por classe (método, getter, setter, operador, `call`) | `members.rs` `implementations`, `call_member_on`; `sdk_source.rs` `implementations`, `closed_member`, `class_dispatch` | `Context::has_strangers` diz que sim para toda classe do programa: o membro vem da tabela do objeto, e quem responde preenche os argumentos omitidos |
| leitura e escrita de campo pela posição | `read_source_field`, `store_source_field` | pelo seletor; serve também quando a ordem dos campos muda |
| função tirada de um objeto (`a.m`) | `tearoff_by_selector` | pelo seletor |
| entrada que não confere os argumentos | `typed_entry_serves` (`any_strangers`) | não se usa: o parâmetro de hoje pode ser de outro tipo |
| tipo do resultado de um membro | `check_stranger_result`, `check_stranger_value` | conferido |
| membros de `Record` | `open_record` | aberto mesmo sem registro com nomes no programa |
| criação de objeto: quantidade de campos, tabela de métodos, campos dos mixins | `instantiate_evaluated_with_rti` | função da classe (`…$new`, `lower/reload_objects.rs`), que cada versão define de novo para toda classe do programa. Recebe qual construtor vai rodar depois; se ele saiu do programa ou mudou de parâmetros, a criação lança `NoSuchMethodError`: o último corpo dele escreve os campos que a classe tinha |
| teste de tipo (`is`, `as`, `switch`) | `dartforge_is_subclass`, RTI | já perguntava ao runtime; as comparações diretas de número de classe são só das classes do SDK que nenhum programa estende |
| `switch` exaustivo sem ramo de sobra | — | já fora em código recarregável (N389) |
| poda do que `main` não alcança | `native_world.rs` | mantém o que as versões anteriores compilaram (N389) |
| posição de campo de mixin e `super` dentro de mixin | `mixin_field_indices` | escolhe pela classe de `this`, que num corpo antigo é um objeto que já existia; objeto de classe nova chega pelo seletor e roda o corpo novo |

Fica para N333/N334, porque precisa de um adaptador por chamada: argumento omitido numa chamada direta (função de topo, estática, construtor), que o chamador preenche com o valor do texto dele; `super.m()` quando uma classe do meio passa a sobrescrever; `super.campo` pela posição. A criação por um construtor que ganhou um parâmetro opcional ou trocou o tipo de um lança `NoSuchMethodError` até a N434, que passa a rodar o novo. Fica para N375 a classe apagada cuja superclasse ganha campos.

Programas: `reload_functions`, `reload_void`, `reload_dispatch`, `reload_shape`, `reload_constructors` (`crates/cli/tests/fixtures`). Nada disto foi compilado antes de ir ao `main`. Revisão: `N425.sonnet.md`. O achado 1 (construtor antigo com objeto de tamanho novo) foi aceito e está no diff; os achados 2 e 3 são os de N333/N334.

**Revisão da N434 (um modelo).** Aceito: função que vira getter, e o contrário, não é a mesma chamada; a entrada leva a espécie e a antiga fica com a última versão (`called` e `read` no teste). Recusados: registrador de `void` (a N430 já o fixou) e duas funções "privadas" que neste ramo são visíveis.

### 11.4 `super` no código antigo (N333, #398)

`super.m` é um seletor próprio da classe do corpo (`c:m^<classe>`), e cada versão refaz a entrada dele na tabela de cada classe (`lower/reload_super.rs`). Método que saiu: última versão. Campo que saiu: `NoSuchMethodError`, porque a posição antiga guarda outra coisa.

- **Decisão do coordenador (02/01):** um membro do `super` que mudou de quantidade de argumentos, ou que virou getter, lança `NoSuchMethodError` em todo código antigo, também no corpo suspenso.
- **Resto da #398 (`n333c`):** `super` dentro de um `enum`; de um mixin aplicado duas vezes na mesma classe (o seletor leva o número da aplicação a partir da segunda); e de um mixin em que a superclasse aceita menos do que o tipo `on` (`covariant`). `lower/reload_super.rs` `made_for_super` escreve as entradas que nenhuma tabela tem. Programas `reload_super_applied`.
- Num mixin, a espécie do membro vem da primeira classe cujo `super` acha uma função; antes só se olhava a primeira classe, e um membro do SDK nela deixava todas no caminho direto. Sem nenhuma, vale a declaração do tipo `on`.
- Custo do `super` e das chamadas pela tabela na sessão: lista de medidas do fim.
- Revisão `N333.v7.sonnet.md`: aceitos o tipo do resultado num mixin, o campo que saiu e o membro que só o `noSuchMethod` atende; recusado o do tear-off (a entrada `$g` liga o membro exato, `member_tearoff`).
- Revisão `N333c.sonnet.md`: aceito o da primeira classe (reproduzido com `super.length` sobre uma classe do SDK e outra do programa). Recusado o do mixin que uma edição aplica também mais abaixo: o código antigo continua com o membro de antes, que é o que fazemos.
- Diferença nossa: quando a edição troca a superclasse de uma classe com mixin, o `super` do código antigo no mixin passa para a superclasse nova.

### 11.5 Argumento omitido no código antigo (N334, #399)

Regra: a chamada que omite argumentos não leva valor padrão. Ela vai para uma entrada da função que só recebe os parâmetros passados (`<caminho>.0c<número>`, o número vem da espécie, dos parâmetros passados e do resultado), e cada versão define todas as entradas da sessão de novo com os valores do texto dela (`lower/reload_functions.rs`: `LeftOut`, `adapter`). Vale para função de topo, estática, construtor, fábrica, membro de extensão e de tipo de extensão, também com parâmetro de tipo.

| edição (`reload_defaults`) | esperado | nós |
|---|---|---|
| valor padrão novo; parâmetro opcional novo; opcional que saiu e não era passado; parâmetro de tipo mais largo | a função de hoje com os valores de hoje | igual |
| construtor cujo parâmetro opcional virou obrigatório | `NoSuchMethodError` | igual |
| função cujo parâmetro opcional virou obrigatório | `NoSuchMethodError` | igual (diff `n334b`) |
| argumento passado que a função não recebe mais | `NoSuchMethodError` | última versão que recebia, pela decisão sobre a N333 |
| resultado `int` para `String` | `TypeError`, ou o texto | `TypeError`, como na N434 |

Revisão `N334.sonnet.md`: o achado 1 (construtor com parâmetro que virou obrigatório) não é defeito: o certo é lançar; só o texto dizia outra coisa, e o caso `must` entrou no teste. O achado 2 (tipo de extensão que muda de representação) é verdadeiro, é anterior e alcança também variáveis, campos e a N434: virou a N443.

### 11.6 Tipo de extensão que muda de representação (N443)

Regra: a identidade de um tipo entre versões é a do tipo apagado, que é o dos valores. Ela é uma só (`context/layout_type_identity.rs`) e decide em quatro lugares: entradas de funções (N434, N334), lugar de cada variável (N413), troca de campos (J03) e argumentos de tipo das superclasses. Antes, `Id` com `int` e `Id` com `String` contavam como o mesmo tipo. Entra também o receptor dos membros do tipo de extensão.

| edição de `extension type Id(int v)` para `Id(String v)` (`reload_erased`) | esperado | nós |
|---|---|---|
| argumento, lista ou `this` de extensão passados pelo código antigo | `TypeError`, ou o valor certo | `TypeError`, como na N434 |
| resultado lido pelo código antigo | `TypeError`, ou o valor certo | `TypeError` |
| membro do tipo de extensão | corpo que roda com o valor antigo | última versão do corpo, mesmo resultado |
| variável | cada lado com um valor do seu tipo | cada lado com o seu valor, como na N413 |
| campo de objeto vivo | `TypeError`, ou o valor certo | edição recusada, como em toda troca de tipo de campo |
| `Number(int v)` para `int` | a função de hoje | igual |

### 11.7 Nome da função no rastro de pilha (N446)

A N435 já tirava do nome o número da assinatura (`.0s12ab`). O diff `n446` tira também o da chamada com argumento omitido (`.0c`), o do tipo de uma variável (`.0t`) e o de uma constante (`.0x`), e esconde o quadro da entrada que atende uma assinatura antiga. O comando `reload` não oferece a pilha simbólica: a pilha de uma sessão é sempre a linha fixa. Com a variável interna `DARTFORGE_STACK_TRACE=symbolic` a sessão cai no macOS, dentro do LLVM, ao ligar a seção da pilha (`processSubtractRelocation`). Ainda sem número próprio.

## 12. Desenho da N375 (código começado: `incompleto/n375.diff`)

Medido em 02/01 com `reload/s/left_v1.dart` e `left_v2.dart`: o objeto da classe apagada usa os membros que `P` e `B` têm hoje, também `super.g()`, `toString`, `==` e um método novo de uma superclasse abstrata.

- Cada versão escreve no IR, por classe do programa (`; df.class-text`): a superclasse, a função da tabela, a marca de mensagem própria e os membros **próprios**, que são os da tabela dela com outro símbolo que o da superclasse. Assim entram os adaptadores de covariância e os de `noSuchMethod`.
- A versão seguinte monta a tabela de cada classe que não está mais no texto: próprios sobre os da superclasse de hoje; se a superclasse também saiu, a montada dela. A tabela vai no registro do programa, e um isolate novo também a recebe.
- Campos: as posições do objeto não mudam, e os campos que a superclasse ganhou vão para o fim. Quando a posição de um campo herdado difere da que ele tem na superclasse de hoje, a tabela da classe apagada leva acessos próprios, compilados da declaração de hoje. A migração usa a linha `; df.fields` da classe apagada, com as recusas de sempre.
- Criar um objeto dela por código antigo: se os campos da superclasse de hoje não são o começo do objeto, `NoSuchMethodError` (o construtor da superclasse escreveria por cima); se são, como antes.
- Marca de mensagem: a própria, ou a da superclasse de hoje quando esta recusa.

## 13. Os três testes de `reload_state` que falharam no Linux (2aa68f4ab, 02/01)

**`cli_an_isolate_created_later_sees_the_type_arguments_of_an_old_object`.** O processo cai durante a primeira edição, com `invalid type` em `crates/runtime/src/types.rs` (`Universe::ty`): um número de tipo que não está na tabela do isolate nem na do processo. Repetido no Mac, com o binário 2aa68f4ab, na primeira tentativa: o mesmo programa criando um isolate por milissegundo cai na primeira edição, depois de 66 respostas certas (`incompleto/isolate-tipo-invalido`, `stress.py SHA EDIÇÕES`). É defeito do produto, e não do teste. A causa ainda não foi achada. O que já se sabe: os números de tipo são do processo e só crescem, então um número bom nunca deixa de existir; o que chega ali é um número que nunca foi de um tipo. Onde procurar: o isolate que nasce enquanto a edição é publicada (registro dos tipos, `KEPT_RULES`, e o metadado dos objetos da mensagem de criação). Não se sabe em que versão começou.

**`cli_old_code_calls_functions_with_another_signature` e `cli_old_code_makes_objects_of_the_new_classes`.** A edição acrescenta um campo não anulável com valor inicial (`final String y = 'y'` em `D`, `More` e `Arity`), e a sessão pede reinício. O texto da recusa diz que os objetos vivos não têm valor para o campo. Ela é decidida só pela forma da classe (`crates/jit/src/migration.rs`, `plan_fn`): não olha se há objeto vivo nem se o campo tem valor inicial. Nos dois programas nenhum objeto dessas classes fica guardado, e o campo tem valor inicial. Leitura do código: a linha esperada está certa e a recusa é estreita demais. Os testes nunca tinham rodado. O certo é o passo 2 da seção 5: o campo novo nasce sem valor nos objetos vivos, e a primeira leitura roda o inicializador; sem inicializador, e com objeto vivo, a recusa fica. Falta decidir com o coordenador antes do diff. Até lá os dois testes ficam vermelhos, e não se troca a linha esperada.
