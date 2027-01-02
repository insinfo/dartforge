# FE111, entradas 15 e 40: os limites do avaliador de constantes (#373)

Base `22e12c9ca` (FE117, N326, N325 e FE79 dentro). Diff `target/tmp-apps/saved/fe111-const.diff`. `T/` = `crates/types/src/const_eval/`. Nada compilado.

## 1. A regra
Constante válida não tem limite de tamanho; a avaliação só para num ciclo (linguagem §17.3; CFE: `_evaluateExpressionInContext` e a pilha do próprio processo, sem número fixo).

## 2. Causa
| Lugar | Hoje | Efeito, rodado no `c609be332` |
|---|---|---|
| `T/evaluation.rs` `evaluate_node`, `depth > 400` | vira erro "não é constante" | recusa `+`, `&&`, `\|\|`, `??`, `?:` com 401 partes ou mais, e 201 constantes escritas antes da que leem (variáveis e estáticas) |
| `T/evaluation.rs` `evaluate_call`, `constructors_in_progress.len() > 64` | objeto desconhecido | 99 redirecionamentos e um `assert` que falha: oficial recusa; nós aceitamos, e o JavaScript de produção roda sem erro |
| `T/evaluation.rs` `concrete_member`, `seen > 100` | `==` do programa declarado 101 classes acima não é achado | `const {A101()}`: oficial recusa; nós aceitamos em dev, produção e executável (rodado) |
| `T/cycles.rs` `declared_superclass`, `steps < 64` | para no meio de um `with` com mais de 64 mixins | nenhum programa errado achado (70 mixins: igual ao oficial); sai por ser limite sem razão, porque as classes sintéticas acabam na declarada |
| `T/verifier.rs` `goes_on` (FE117) | avalia o começo da cadeia de novo a cada operando | tempo n² |

## 3. Tabela (oficial = VM e dart2js, 3.6.2 e 3.14.5)
Gerador `target/tmp-apps/cases/fe117/chain/gen_test.py`: 9 formas (soma, `&&`, `||`, `??`, texto, `?:`, variáveis ao contrário, estáticas ao contrário, redirecionamento), cada uma válida e com erro só no último elo: 72 de 72 respostas oficiais iguais ao previsto. As mesmas 18 são o teste `a_long_constant_is_evaluated_to_its_end`. Caso `corpus/js/1394`: igual na VM das duas, dart2js 3.6.2 `-O1`, `-O2`, `-O4`, 3.14.5 `-O2` e dartdevc 3.6.2.
O oficial também cai por pilha, sem mensagem de limite: 3 mil operandos na VM 3.6.2, 2 mil na 3.14.5, 600 variáveis ao contrário na 3.14.5. Nós seguimos adiante.

## 4. Por que termina sem os limites
Cada volta passa por algo com nome, e cada um tem marca de "em andamento": variável (`VarState::InProgress`), valor padrão (`defaults_in_progress`), construtor (`constructors_in_progress.contains`), constante local (`locals` com `None`, em `local_value`). `concrete_member` para no número de classes do programa, que nenhuma cadeia válida passa e que encerra um ciclo de superclasses de programa errado. Na repetição (`replay`), `running` e `calls` já fazem isso (FE109, §"Profundidade").
Pilha: todo comando, a análise, o servidor e a compilação rodam com 1 GiB (`elements/src/parallel.rs`, `cli/src/{main,native,jit}.rs`).

## 5. A cadeia lida uma vez
`x op y op z` é `(x op y) op z`. O operando k é alcançado quando os k-1 primeiros deixam seguir: todos `true` no `&&`, todos `false` no `||`, todos `null` no `??`. É o mesmo que o valor do começo da cadeia, com cada um avaliado uma vez. `unevaluated.rs` já era linear.

## 6. Quem lê depois
Valores antes desconhecidos passam a ser conhecidos: JavaScript (dobra, `switch`) e nativo (texto, nomes do ambiente). Nenhum cache guarda a profundidade.

## 7. Quatro razões de recusa
Nenhum teste existente muda; nenhum retorno antecipado novo esconde erro; nenhuma otimização restringida; serve a toda constante longa, e não a um programa.

## 8. A conferir quando houver binário
`target/tmp-apps/cases/fe117/chain/{and,or,ifnull,unreached,sum}.dart` (5 mil operandos): compilar sem estouro em dev, produção, executável e `--optimize`, e medir o tempo.

## 9. Parser (FE79)
Até 501 expressões abertas e 5.000 níveis. Operadores em cadeia são lidos em laço e não abrem nível. Os casos ficam abaixo: 1.000 `?:` (o teste da FE79 aceita 1.500) e 300 parênteses.

## 10. Revisão (sonnet, uma)
Leu uma árvore sem a FE117, então não conferiu a parte do verificador. Respostas:
- Constante local repetida já parava em `local_value`; o trecho novo era inalcançável: **retirado**.
- `((n && n) && n)`: a leitura única parava no parêntese: **corrigido**, com teste de 300.
- `concrete_member` com 100 superclasses: **defeito verdadeiro**, rodado e corrigido, com teste de 150.
- Equivalência da cadeia com valor desconhecido (`desconhecido && false`): o começo vale `false` ou é desconhecido; nos dois casos o operando seguinte não é alcançado, e na cadeia também não. Vale igual para `||` e `??`.
- 10 mil variáveis ao contrário estouram a pilha do Node ao rodar: com `final` no lugar de `const`, 1.500 rodam em dev e produção e 5.000 estouram; no executável 5.000 rodam. O oficial não compila nem 1.500. Some quando o JavaScript emitir o valor da constante (JS320).
- Guardar um limite alto com mensagem própria: recusado, pela ordem de não haver limite; hospedeiro de 32 bits continua com a pilha menor.
