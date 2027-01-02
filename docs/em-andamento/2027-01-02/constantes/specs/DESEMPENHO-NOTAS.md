# Desempenho: notas do que ainda não tem especificação

Os tempos são provisórios: a maior parte não foi tomada sozinha na máquina. "Nós/oficial" é `--optimize` contra `dart compile exe` 3.6.2.

## N246 (#236): `==` e métodos com muitas implementações
**Causa.** A chamada genérica entra pela forma com caixa: descritor, tipo do receptor, tupla de tipos, `bool` em caixa, estado da tarefa, e a busca do seletor. **Desenho:** R1 e R2, uma segunda entrada direta por seletor (`d:==`, `d:hashCode`, `{base}$d`) quando todas as implementações têm a mesma representação, com adaptadores; `dartforge_selector` tem de falhar alto quando não acha; fora do ARC.
**Tempos, ns.** eq3: `==` 7,2/5,2 e 10,3/6,2; `identical` 10,6/7,3. eq4: 6,7/4,8. eq: laço 32,3/7,3, `contains` 34,4/8,0, chave de mapa 31,6/11,9. eq2: 41,4/6,2, método 53,6/8,8. Mapa da N203: 12,34 e 16,04 contra 3,63 e 3,45.
**A responder na especificação:** conjunto fechado de nomes ou todo seletor, com o custo em bytes; parâmetro alargado, `covariant`, `int` contra `num`, genérico, `noSuchMethod`, mixin, tear-off, `dynamic`; onde o tipo é conferido; poda, recarga, ARC e pilha; como a VM decide (`UnboxingInfo` do TFA).

## N159 (#102): laços da biblioteca
R1 `lower_source_for_in`; R2 conferência do intervalo de `substring`; R3 `replaceAll`; R4 tabelas de maiúsculas. Nós/oficial: runes 5,60 e 4,69/1,54; `replaceAll` 70,8/36,6; `toUpperCase` 2,31/1,78, por palavra 17,1/7,80; `substring` 17,7/5,89; `compareTo` 10,5/2,42.

## N172 (#113): servidor HTTP sem `--optimize`
Compilar a biblioteca em O2 custa de 20 a 25 s uma vez por SDK e tira a maior parte da diferença.

## N180 (#126): perfis
`--optimize=speed` e `--optimize=size`. Existe um diff guardado (fora desta pasta) que tira a troca automática por número de funções; o outliner fica só no perfil de tamanho. Falta a tabela com tempo sozinho na máquina, tempo e memória de compilação dos dois lados, e o motivo de o outliner estar desligado com ARC.

## N72 (#73): expressões regulares
Só a decisão: portar o irregexp da VM. Nenhuma linha escrita.

## ORDENACAO
ORD-1 a ORD-3 refeitos sobre um `main` publicado; ORD-4 e ORD-5 batem na N349 (`store_reference` em `typed_items.rs`, `stores_directly` em `assignment.rs`) e a causa 4 tem de ser redesenhada. A conferir: cópia da função de comparação pela ABI da closure; `element_by_sdk`; chamada a mais com comparador nomeado (3048 contra 2016 µs); vistas não modificáveis lançam na primeira escrita; custo com `num` de `int`; `natives.rs`; ARC em `ir_lists.rs`; WebAssembly; `double_identity/selected_sdk.rs`.

## Memória do compilador
Sete camadas em `incompleto/MEM-1` a `MEM-7`, uma por mudança: abaixar sob demanda, raízes esparsas, soltar cedo, proveniência, comentários uma vez por unidade, registro em partes, igualdade de record por forma. A saída tem de ser byte a byte igual e passar com `--gc-stress`.

## Custos pedidos e não medidos
FE116 e JS317 (laço quente com e sem a conferência) e as buscas da N170: as três medidas `--solo` estavam na fila e foram canceladas.
