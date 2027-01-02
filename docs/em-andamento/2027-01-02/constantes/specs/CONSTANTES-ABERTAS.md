# Família das constantes: o que sobra

| Item | Issue | Estado |
|---|---|---|
| FE180, condição do `if` constante | #673 | pronto |
| FE177 e FE172, enum com campo `final` inválido, ciclo `final x = a`, `final x = [1]` | #669, #655 | de outro dono (aad1), num diff só; é o bloco 6 da prova com o 3.14.5 |
| FE77 | #162 | começado |
| JS272, JS320 | #349, #443 | medidos |
| FE112 | #377 | por último |

Achados sem número. Antes de abrir, procurar issue da mesma causa:

1. **`analyze` não recusa o objeto com `call` convertido em função numa constante.** O `dart analyze` das duas versões diz `NON_CONSTANT_LIST_ELEMENT`, `CONST_WITH_NON_CONSTANT_ARGUMENT`, `INVALID_CONSTANT`, `CONSTANT_PATTERN_WITH_NON_CONSTANT_EXPRESSION`, `NON_CONSTANT_MAP_PATTERN_KEY` e `NON_CONSTANT_RELATIONAL_PATTERN_EXPRESSION` nas linhas 14, 20, 24, 25, 41, 42 e 43 de `casos/fe127/acc.dart` e na 54 do caso 1412.
2. **Identidade dentro de um texto.** `print('${identical((1, 2), (1, 2))}')`: VM `false`, dart2js `true`; nosso desenvolvimento e -O1 `false`, executável `true`.
3. **Instanciação com tipo anulável, nativo.** `identical(convert(), convert())`: VM e dart2js `[false, true]`; executável `[true, true]`.
4. **Nome no texto de uma closure.** VM `Closure: … from Function 'Ext|same': static.`; nosso executável `'same'`. Em desenvolvimento, uma função instanciada mostra o texto JavaScript.
5. **JS289, resto.** Função genérica recebida por parâmetro e instanciada por `this(...)`, `super(...)` ou inicializador de um construtor `const` tem de ser canônica; o mesmo para um record feito na lista de inicialização.

**Cadeias longas.** `casos/fe117/chain/and.dart`, 5 mil operandos: desenvolvimento, -O1, -O2, executável e `--optimize` imprimem `true`. Não rodei `or`, `ifnull`, `unreached`, `sum`, `back`, `forward`, `fields` e `local`. Falta medir o custo.

**Unificação que falta.** JavaScript e nativo deveriam emitir o objeto constante e comparar chaves de padrão pelo `Value` do avaliador. Lugares que ainda avaliam ou chaveiam por conta própria: `emit_js/src/{ctx,pattern}.rs`; `emit_native/src/lower/{constants,value_keys,primitive_const,environment,written,known_constants,literals,patterns}.rs` e `context/constant_strings.rs`; `world/src/constants.rs`; `types/src/evaluated.rs`.
