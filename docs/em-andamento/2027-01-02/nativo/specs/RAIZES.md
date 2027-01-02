# RAIZES: o quadro de raízes cresce com o quadrado da função (N238 #231, N241 #233, N243 #235; parte da N250 #242, da N247 #238 e da N164 #107)

Fecha por inteiro: #231, #233 e a parte sem `--optimize` da #235. O que sobra da #235 com `--optimize` é tempo do LLVM e está em `LLVM-FUNCOES-LONGAS`.
**Código:** `fichas/RAIZES.diff`, sobre o `main` eb8cf7fec, escrito à mão e sem compilar. Regras 1 a 3: `saved/n238`, `n241` e `n250` sem mudança. Regra 4: nova, no lugar da N243.

## 1. Causa provada
Uma função com N variáveis ou N blocos passa por quatro trabalhos que custam N²:

| Onde | O que cresce |
|---|---|
| `llvm/frame_placement.rs`, `frame_block` / `common_dominator` | para cada bloco que usa uma raiz, sobe a cadeia inteira de dominadores |
| `llvm/roots.rs`, `walk_block` | copia o conjunto de vivos (um bit por valor da função) a cada instrução; `interfere` tem um conjunto de N bits para cada um dos N valores |
| `llvm/roots.rs`, os dois laços `loop { for b in … }` | percorrem os blocos na ordem do texto. Quando o bloco de junção está no fim do texto, cada volta avança um só comando |
| `llvm/roots.rs`, `dead_slots` + `llvm/mod.rs`, `clear_dead_slots` | zera as mesmas posições de novo em cada ramo |

O quarto, passo a passo, em `final a0 = [f(0)]; …; return a0.length + a1.length + …;`:
1. Cada lista tem posição própria no quadro, porque todas vivem juntas.
2. Cada `.length` tem um lado rápido, sem ponto de coleta, e um lado que chama o runtime, que é ponto de coleta.
3. No lado que chama, número k, `dead_slots` manda zerar as k posições já mortas. Na junção o estado é a **união** dos dois lados, e o lado rápido não zerou nada: as k posições voltam a "podem ter valor". O ramo seguinte zera todas outra vez.
4. `clear_dead_slots` escreve um `store` por posição. Medido no d70f2ec6f com 500, 1.000, 2.000 e 4.000 variáveis: sempre 1 + 2 + … + N, menos 1. Com 2.000 são 2.000.999 linhas, clang com 3.285 MB; com 4.000 o programa não compila.

O mesmo ocorre num ramo que **lança**: ali as variáveis que ainda vivem no lado normal também estão mortas, então ele zera até N posições.

## 2. Como o oficial faz
Não há quadro de raízes para portar. Na VM, cada ponto de coleta tem um mapa das posições da pilha com referência viva: `compiler/backend/linearscan.cc` 2305–2320 marca o bit só nos pontos dentro da vida do valor, e `flow_graph_compiler.cc` `RecordSafepoint` grava o mapa. O custo fica na tabela, não no código.

**Garantia da VM sobre valor morto: nenhuma.** `sdk/lib/core/weak.dart` 75: "There are no guarantees that a weak reference will ever be cleared". Na prática o código otimizado solta o valor no último uso. Só `Finalizable` tem regra, e é a contrária: fica vivo até o fim do escopo.

## 3. Regras novas
1. **Dominador comum:** uma passada pela ordem reversa, com os blocos "à espera"; o último na ordem é trocado pelo seu dominador até sobrar um. É o mesmo bloco da definição.
2. **Conjuntos:** alterados no lugar, em lista ordenada enquanto têm poucos elementos e em bits depois. Mesmos conjuntos, mesma ordem crescente, mesmas posições.
3. **Ordem da visita:** cada bloco depois dos que ele precisa, e só volta quem teve a entrada mudada. Os conjuntos só crescem a partir do vazio, então o ponto final é o mesmo em qualquer ordem.
4. **Zerar cada valor morto poucas vezes:**
   a. Num ponto de coleta, mortas com até 8 posições vazias entre elas e **nenhuma viva** formam um trecho. Trecho com mais de 16 mortas sai como um `llvm.memset`; os outros, um `store` por posição. O trecho pode passar por cima de posição vazia: zerar o que já é zero não muda nada (`writes`).
   b. Se as escritas da função passam de `4 × (valores com raiz) + 1.024`, ela é refeita com mais um lugar de limpeza: **na entrada do bloco em que caminhos se juntam**, depois dos `phi` e das raízes deles, zera o que pode ter valor e não vive ali (`Site::Entry`). É na junção que a união traz o morto de volta, então ali ele é zerado uma vez e o ramo seguinte não o vê. Só vale no bloco com mais de uma chegada, de onde ainda se alcança um ponto de coleta, e onde `clears[b]` permite. Se a conta nova não for menor, fica a antiga.

Por que 4 é correta:
- Só se zera posição sem valor vivo. Na entrada do bloco, "vivo" é `live_at_entry_set`, que já conta os `phi` do bloco.
- As posições são vizinhas na memória: `%gcs<k>` é o elemento k do `[n x i64]` do quadro (`mod.rs` 2074). As dos `alloca` ficam abaixo de `first`, e um trecho começa e acaba em posição morta, então nunca as alcança.
- O quadro escapa (o topo do contexto aponta para ele), então o LLVM não apaga a limpeza antes de uma chamada.
- `invoke` não precisa de caso especial. O estado na saída do bloco é o do fim do texto, com a escrita do resultado; ele contém o que o lado do erro tem de fato. A limpeza de entrada do bloco de pouso vem depois do `landingpad`.

**Conta nova:** cada valor é zerado no ramo que coleta e na junção em que morre: cerca de duas escritas, mais uma quando o resultado de uma chamada ocupa a posição livre.

**Limite que fica:** milhares de ramos de erro dentro de um `try`, cada um com milhares de valores que só vivem no lado normal, alternados com outros que só vivem no `catch`. Cada ramo zera os seus, e a soma ainda é o produto. Sem alternância, 4a resolve. O mesmo para um `switch` de milhares de casos. O que sobra de N² é de bits: a interferência tem N²/2 pares se os N valores vivem juntos (4.000 variáveis, 8 milhões de bits), e as listas de vivos por ponto.

**Não vale:** ARC e a função com raízes por mapas, que não chamam `clear_dead_slots`. A função que passa do limite dos mapas volta ao quadro (`mod.rs` 1661–1678): ali vale. Um `switch` de milhares de casos em que milhares de valores vivem só em alguns deles ainda pode crescer; (a) reduz.

### Alternativa comparada: não zerar fora de laço
`clear_in_loops_only` já existe e é o padrão no programa grande com `--optimize` (`LeanRoots::for_large_program`, `lib.rs` 1059).

| | Não zerar fora de laço | Regra 4 |
|---|---|---|
| Caso intercalado (`a0, a2, a4, …` antes das ímpares) | resolve | resolve, por (b) |
| Milhares de variáveis dentro de um laço | não resolve | resolve |
| Quanto tempo um valor morto fica retido | **até a função voltar**. `main() { final t = carrega(); print(soma(t)); servidor(); }` retém `t` enquanto o servidor roda | igual a hoje: todo ponto de coleta continua sem valor morto |
| Só nos ramos frios que o compilador cria | até o fim da chamada do ramo. No `.length` é o getter da lista do usuário, quase sempre curto, mas sem limite | — |
| Texto dos programas de hoje | muda em muitos | muda em cerca de 60 dos 2.883 |

Conclusão: a alternativa troca tempo de compilação por memória retida sem limite, e o oficial, mesmo sem prometer, solta o valor. Por isso fica a regra 4. O uso que já existe no programa grande fica como está; se ele retém memória demais num servidor é pergunta à parte.

## 4. Lugares afetados
| Lugar | Muda? |
|---|---|
| `llvm/frame_placement.rs` `frame_block`, `common_dominator` | sim (1) |
| `llvm/roots.rs` `Set`, `Neighbors`, `Flow`, `to_fixpoint`, `analyze_with_options`, `dead_slots`, `writes`, `Site`; `Roots::clear_at` e `clear_at_end` passam a trechos, `clear_at_entry` é novo | sim (2, 3, 4) |
| `llvm/mod.rs` `clear_dead_slots` e as chamadas em 2188 e 3746; chamada nova depois das raízes dos `phi` (2174 e 3731); campos `zeroes_runs`, `declares_memset` | sim (4) |
| `pruning/allocation_inventory/closure.rs` (fim do laço de chamadas) e `imports.rs` `intrinsic` | sim: reconhecem o `memset` sobre `%gcs`. Sem isso a função ficaria "desconhecida" no inventário, e com os `store` não fica |
| WebAssembly | igual: mesmo emissor; exceção por tabela coberta pela conta da saída |
| `arc_context.rs` 81, `derived.rs` 1897 (chamam `analyze` só para saber se há raiz) | não muda o resultado; a conta nova só roda acima do limite |
| `llvm/verify_shadow.rs` (`DARTFORGE_CHECK_SHADOW=1`) | sim: lê o `memset` como "posições sem nada"; sem isso aceitaria uma raiz apagada |
| `derived.rs` 1030, `mod.rs` 1662, 1705, 2182, 3718–3761, 3949, 8930 (leem `live_at` e `live_at_end`) | não: as listas são as mesmas |
| `mod.rs` 3976 (onde o quadro abre) | não: procura `ptr %gcs`, que o `memset` contém |
| `verify_shadow::collection`, `collecting_call`, `stack_trace`, `verify_maps`, poda e inventário | não: `llvm.` já fica fora em todos |
| JIT | o texto muda; `memset` e `bzero` do gerador são achados no processo (`jit/src/ffi.rs` 2470) |
| Ligação | `_memset`, `_bzero` (`linker_macos.rs`) e `memset` (`linker_windows.rs`) já estão nas listas |
| Declaração de `llvm.memset` (`mod.rs` 1368, `selectors.rs` `emit_external_declarations`) | sim: hoje só sai com structs de FFI; passa a sair no fim do módulo quando alguma função a usa e ninguém declarou |
| `mod.rs` 3976, abertura do quadro | o `memset` é escrito com `ptr %gcs<k>` sem atributo entre os dois, senão a busca não o acha; teste próprio |
| Chave do SDK e dos objetos | muda com o texto e com o compilador |
| `effects.tsv`, `ownership.tsv`, contratos, manifesto, `sdk_patches.rs`, `production_levels.tsv`, emissor JS | não |
| Desenvolvimento, `--optimize`, AOT, JIT, gc-stress; Linux, macOS, Windows; 3.6.2 e 3.14.5 | igual em todos: nada depende do alvo nem da biblioteca |
| ARC e raízes por mapas | mesmo texto; só a análise fica mais rápida |

## 5. Previsto
- **Saída:** nenhuma muda.
- **Textos:** regras 1 a 3, nenhum. Regra 4a, os 59 da N243 e poucos mais (trechos com vazias no meio). Regra 4b, só funções acima do limite: no corpus, a do caso 953.
- **Compilar 2.000 variáveis, dev:** de 15,9 s para cerca de 4 s, e de 3,3 GB para cerca de 0,5 GB (medido com regras 1, 2 e a N243: 4,0 s e 565 MB). 4.000: de não compilar para menos de 42 s (medido só com a N243). O oficial leva 5,5 s: **a comparação com ele só fecha com as outras especificações de tempo.**
- **Caso intercalado, 4.000:** hoje N(N+1)/2 − 1 = 8.001.999 escritas, como em ordem; depois, de 8 a 12 mil. Ainda sem medida; será reproduzido com o main.
- **Velocidade do executável:** igual. Com `--optimize` o LLVM já junta escritas vizinhas de zero. 4b põe uma ou duas escritas por valor morto no caminho rápido, e pode abrir o quadro mais cedo, mas só em função acima do limite, que tem mais de mil escritas de limpeza hoje. A medida (`t/dead/dead.sh`, laços com 8, 17, 24 e 64 mortas por volta) fica para a fase 4.
- **Memória do programa:** igual.

## 6. Teste de mesa
- **Programa do defeito:** em ordem, as mortas são vizinhas; 4a dá um `memset` por ramo, N no total, abaixo do limite. 4b não entra.
- **Intercalado:** o ramo k tem k mortas alternadas com vivas: N²/2, acima do limite. Com 4b, `a_k` chega à junção vindo do lado rápido e é zerada ali; o ramo k+1 entra limpo.
- **Ramo que lança com 3.000 vivas no lado normal:** ponto de coleta do erro; só o erro vive. Um ou dois `memset`.
- **Bloco de erro de cada chamada, que só volta:** uma chegada e nenhuma coleta à frente: nenhuma escrita. Compartilhado por muitas chamadas: várias chegadas, mas nenhuma coleta à frente.
- **`phi`:** valor que entra num `phi` morre na junção e é zerado depois da raiz do `phi`. `phi` nunca lido depois: a posição dele pode ser zerada depois de escrita; ninguém a lê.
- **`phi` seguido de nada (bloco só com `phi`):** a limpeza sai no fim do laço de instruções, antes do terminador.
- **`catch` com tabelas e duas listas de 1 milhão mortas na chamada que lança:** o estado que chega ao pouso as contém; o primeiro ponto de coleta do `catch` as zera, como hoje.
- **Caminho rápido que volta logo (`if (n == 0) return 0;`):** uma chegada só: nada muda, e o quadro continua abrindo só no outro lado.
- **Entrada da função:** fora (`b > 0`): o quadro abre ali.
- **Laço:** a cabeça tem duas chegadas; acima do limite, o morto da volta anterior é zerado nela, não no ponto de coleta.
- **Limites:** 16 mortas, escritas; 17, `memset`. Vizinhas a 9 posições de distância juntam; a 10, não. Viva no meio corta.
- **Laço vazio, função sem raiz:** `dead_slots` volta antes. Com uma posição só, segue o caminho comum.
- **`async`:** o corpo é uma função que despacha os pedaços; o estado salvo fica no objeto, não no quadro.
- **Função fora do limite dos mapas:** usa o quadro; `memset` não é ponto de coleta, e `%gcs` é memória da pilha.
- **Módulo com FFI e limpeza:** uma declaração só.
- **Programa que hoje funciona e poderia quebrar:** `gc_d02_muitos_vivos` e o 377, que mudam de texto; verdes com gc-stress na prova 53138892151, com a 4a sem o salto sobre vazias.
- **Testes no diff:** quadro simulado em 3.000 funções aleatórias (em cada ponto de coleta o quadro tem exatamente os vivos, com 4b forçada); escritas até 2N com 1.000 e 4.000 valores, em ordem e intercalados; trechos de `writes`; `memset` declarado uma vez; inventário conhece o `memset` do quadro e não outro; `verify_shadow` com trecho; dominador comum contra a definição e uma cadeia de 400 mil blocos; conjuntos contra os da biblioteca. O quadro simulado não cobre `invoke`: para ele, caso de corpus com `--exceptions=tables` e gc-stress.

## 7. Arquivos e APIs
Em `crates/emit_native/src/`: `llvm/frame_placement.rs` (`frame_block`, `common_dominator`), `llvm/roots.rs`, `llvm/mod.rs` (campos, declaração, início e fim de bloco, `clear_dead_slots`), `llvm/selectors.rs` (`emit_external_declarations`), `llvm/verify_shadow.rs` (`check_function`), `llvm/tests.rs`, `pruning/allocation_inventory/{closure,imports,closure/tests}.rs`. Nenhuma tabela. Caso de corpus: 953 (4.000 variáveis, em ordem e intercaladas, só dev enquanto o LLVM não couber no tempo).

| API | Definição conferida |
|---|---|
| `slice::chunk_by` | Rust 1.98.1 `core/src/slice/mod.rs:1867` |
| `Range<usize>::len` | `core/src/iter/range.rs:775` |
| `&[String] == [&str; N]` | `core/src/array/equality.rs:81` |
| `Option::map_or`, `take`; `bool::then` | `core/src/option.rs:1222`, `1899`; `core/src/bool.rs:65` |
| `HashMap::insert`, `remove` | `std/src/collections/hash/map.rs:1333`, `1391` |
| `successors`, `uses_of`, `terminator_uses` | `lower/async_sm.rs` (os mesmos de hoje) |
| `Cfg::new`, `idom`, `rpo`, `reachable` | `optimize/cfg.rs:10–72` |
| `cfg::step`, `STEPS` | `optimize/cfg.rs:209`, `204` |
| `llvm.memset.p0.i64(ptr, i8, i64, i1)` | declarada em `llvm/mod.rs:1371`, usada em `5888` |
| `signature`, `Call`, `Abi` do inventário | `closure.rs:159`, `20`, `15` |

## 8. Discussão
**sonnet** (`RAIZES.sonnet.md`), conferido no código:
| Objeção | Resposta |
|---|---|
| 4b zera no bloco de erro de cada chamada, que só volta: o texto continua N² | **aceita**; condição "ainda se alcança coleta" |
| 4b zera o parâmetro no caminho rápido e o quadro passa a abrir em toda chamada | **aceita**; a mesma condição resolve |
| Com tabelas, a limpeza sai só no caminho normal e o `catch` retém o valor | **aceita**; o bloco com `invoke` não é podado |
| `memset` só é declarado com structs de FFI | **aceita**; seção 4 |
| A função fora do limite dos mapas usa o quadro | **aceita**; seção 3 |
| 4b tem de obedecer a `clears[b]` | **aceita** |
| "Em (b), menos memória" e "a união nunca traz mortas" são falsos | **aceita**; textos corrigidos |
| Regras 1 a 3 não tiram todo o N² | **aceita** como texto; o que sobra é de bits, e a medida com 4.000 o inclui |
| `verify_shadow` copia um conjunto por linha e continua N² | **aceita** como limite: é verificação pedida por variável; o caso 953 não roda com ela |

A regra 4b discutida com o sonnet limpava no **fim** de cada bloco. Depois do astra63 ela passou para a **entrada da junção**, o que dispensa o caso do `invoke` e o do retorno.

**astra63** (`RAIZES.astra63.md`), conferido no código:
| Objeção | Resposta |
|---|---|
| Com `invoke`, a limpeza do fim do bloco não roda no lado do erro | **aceita**; a limpeza foi para a entrada da junção |
| Retorno cedo e bloco de erro ganham escritas e abrem o quadro | **aceita**; idem, mais "ainda se alcança coleta" |
| `memset` sem declaração | **aceita**; escrita no fim do módulo, com teste |
| O inventário de alocações não conhece o `memset` | **aceita**; `zeroes_frame`, só para `%gcs` |
| WebAssembly, `arc_context` e `derived` faltavam | **aceita**; seção 4 |
| Asserções de nulo dentro de `try`, com valores alternados, continuam em produto | **aceita como limite**, escrito na seção 3. Precisa de milhares de ramos e de milhares de valores lidos só no `catch`; nenhum programa conhecido tem essa forma |
| A base de 6 milhões está errada | **aceita**: 8.001.999 |
| "Velocidade igual" não está provado | **aceita**: a medida é da fase 4; o texto diz onde pode custar |
| O plano antigo é montado antes de ver que passa do limite | **aceita**: a primeira conta só soma, sem guardar os trechos |
| Usar o plano novo só se for menor | **aceita**: `fewer < count` |
| `Cfg::new` e a lista de conversões de `phi` têm buscas lineares | fora desta: `switch` largo está em N202/#243; `conv_phi` só cresce com conversões, e vai para a LLVM-FUNCOES-LONGAS com medida |
| Não atravessar posições vazias na primeira versão | **recusada**: no ramo que lança as vazias aparecem entre as mortas, e sem isso o trecho quebra. A prova é o teste do quadro simulado |
| Uma posição só volta antes; cada pedaço de `async` é função; `throw` vira `Throw` | **aceita**; textos corrigidos |
| `verify_shadow` não acusa morto que ficou | **aceita**: quem confere isso é o teste do quadro simulado |

## Conferência do diff aprovado
| | Arquivo (sha256) | Só as linhas `+` e `-` (sha256) | Linhas |
|---|---|---|---|
| lido e aprovado (`t/spec/fichas-v20/RAIZES.diff`) | 4387b20adec1e50e | d4d7580186dfbec2 | 1224 |
| na cadeia atual (`fichas/RAIZES.diff`) | b4651185e0397a10 | d4d7580186dfbec2 | 1224 |

Só o contexto e a posição mudaram. Conta: `grep '^[+-]'`, sem as linhas `+++ ` e `--- `, e `shasum -a 256`.
