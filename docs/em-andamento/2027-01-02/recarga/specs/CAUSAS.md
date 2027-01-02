# Quadro das causas de velocidade (#167, #170, #173, #176 a #179, #182 a #184)

Uma especificação por causa. Cada issue aponta para uma ou mais.

**De onde vem:** montagem do nosso executável (`g261`, `--optimize`) e do `dart compile aot-snapshot` 3.6.2 e 3.14.5, lado a lado (`out/sbs`, `out/n200`), e os tempos por operação de `logs/pieces.log` (nove rodadas, máquina só para a medida). Os tempos de `out/n200` são de duas rodadas, sem a máquina só para eles: servem de ordem de grandeza.

## Causas

| | causa | o que a VM faz no mesmo lugar | custo visto |
|---|---|---|---|
| **A** | **Fatos da lista relidos a cada volta.** Nulo, `Smi`, faixa e classe testados até três vezes por elemento; comprimento, armazenamento e forma relidos | lê comprimento e dados uma vez, antes do laço (`lengths`, 0x936c8): 11 instruções por volta | `lengths` 2,0 ns contra 0,41; `sumIn` 0,9 |
| **B** | **Mapa de referências refeito a cada escrita de campo**, mesmo de `int`, `double` e `bool` (`ldr`, `and`, `str` na palavra do cabeçalho). Num laço sobre um objeto só, cada escrita espera a anterior | só a escrita (`stur`) | um objeto: 2,23 ns contra 0,35. `a_store_young` 2,80 contra 0,27 |
| **C** | **Endereço de reserva para objeto nulo** em todo acesso a campo (`and`, `cmp`, `ldr`, `csel`), também quando o tipo não admite nulo | nenhum teste | 4 instruções por acesso |
| **D** | **Chamada por seletor com vetor de argumentos**: o receptor passa por quatro testes de classe, o cache do lugar é lido, os argumentos vão para a memória, e a entrada confere a forma, refaz o quadro e consulta a área de globais | tabela de despacho: classe do cabeçalho, uma leitura e `blr`, com argumentos em registrador | cerca de 45 instruções contra 5 por chamada (`WhereIterator.moveNext`: três dessas por elemento) |
| **E** | **O SDK é compilado sem ver o programa.** Não sabe que só uma classe chega a um lugar, nem copia o corpo de `fold`, `where`, `[]`, `==` ou de um mixin para quem chama | análise do programa inteiro: chamada direta ou corpo copiado | `p_fold` 6,56 contra 0,51; `m_key_get` 15,0 contra 3,4 |
| **F** | **Valor em caixa na fronteira genérica**: `int` grande, `double`, `bool` e o resultado das closures chamadas por código genérico | também usa caixa, menos onde E copiou o corpo | `c_call_double` 17,6 contra 8,4; `p_double_fold` 18,1 contra 3,4 |
| **G** | **Escrita de referência em lista** sai por chamada, com conferência de `E` e barreira | tipo exato conhecido pela alocação: escrita e barreira no lugar | `a_list_old` 18,1 contra 3,0; `a_list_young` 6,1 contra 2,0 |
| **H** | **Funções de texto do runtime**: `split`, `startsWith`, `trim`, `int.parse` | código em Dart com leitura direta dos bytes | `s_split_short` 19,7 contra 5,7; `s_starts` 12,4 contra 3,8 |
| **I** | **Criar e recolher objetos que vivem**. Etapa ainda não separada: cabeçalho de 16 bytes, mapa de referências, barreira na escrita de um objeto novo, cópia do coletor que não move | cabeçalho de 8 bytes, coletor que copia os vivos | com B e C já retiradas à mão: criar lista ligada 2,53 contra 2,06; criar árvore 2,85 contra 2,0 |

**Alocação e barreira não explicam as escritas:** a alocação sai no lugar, com 15 instruções, e a barreira só testa um byte do dono. O que pesa em `a_store_*` é a causa B. Nos programas que criam muitos objetos que continuam vivos sobra de 1,2 a 1,4 vez depois de B e C: é a causa I, e a etapa precisa ser medida antes de uma ficha.

**Onde a VM só ganha por conhecer o programa inteiro:** com duas classes de lista no programa (`List.filled` e `List.generate`), ela passa a chamar por tabela, e já ganhamos dela: `sumIndex` 0,13 contra 2,2; `sumIn` 0,9 contra 3,6; `writeDouble` 1,0 contra 3,4; `readField` 0,9 contra 3,7. `lengths` empata (2,0). As causas A, B e C bastam para ganhar também no caso de uma classe só, sem análise do programa.

## Issues

| issue | causas | dono da parte |
|---|---|---|
| #167 N200 campos e listas em laços | **A, B, C** | a33f |
| #170 N203 mapa com chave de objeto | D e E (`==`, `hashCode`: N246 da a49a); E (mixin copiado por aplicação) | a49a, e a33f no que sobrar |
| #173 N206 `split` | H (corpo de `split`); G | a33f |
| #176 N209 cadeias | D, E, F | N246 (a49a) cobre `moveNext`, `current`, `iterator`; E e F da a33f |
| #177 N210 objetos ligados | **B**; C; **I** | a33f |
| #178 N211 mapas de `int` e `String` | D e E (N246); alocação de `MapEntry` no percurso (E) | a49a, e a33f no que sobrar |
| #179 N212 serviço com `async`, cores | `y_wait` 1,36 e `y_await_done` 1,27 ainda sem montagem lida; cores: F provável | a33f |
| #182 N215 closure criada e chamada no laço | F; **B** na escrita de `c.value` | a33f |
| #183 N216 árvores | **I** (criar: 1,40); B e C não mudam a criação; percurso já 0,55 | a33f |
| #184 N217 `jsonDecode` com objetos | D e E nos mapas (N246); `j_numbers` 1,35 sem montagem lida | a33f |

## Especificações, na ordem

1. `N200.md`: causa A (fatos da lista) e, em diffs separados, B (mapa de referências) e C (objeto nulo). Fecha #167 junto com a N246; C é a maior parte de #177 (inverter e somar).
2. G: escrita de referência em lista.
3. E e F: corpo do SDK copiado para quem chama (três etapas da N209), depois da N246.
4. H: textos.
5. N212: ler a montagem de `Future.wait`, `await` de um valor pronto e das cores antes de dizer a causa.
