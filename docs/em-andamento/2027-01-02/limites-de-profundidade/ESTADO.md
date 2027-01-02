# Estado de a641 (02/01/2027)

Base do `incompleto/`: `2447301e9` para `FE111-leva8.diff`, que aplica também em `8e8978f1b` (conferido com `git apply --check`). Os dois diffs de sonda criam arquivos novos em `sondas/` e aplicam em qualquer base.

`pronto/` está vazio. A JS401 (`f8cead44c`) e a leva 7 do FE111 (`40c9ff707`) já estão no main.

## FE111 (#373): leva 8 incompleta

- **Feito:**
  - o diff tira os limites fixos listados pelo coordenador e todos os laços `0..N` de cadeia em `crates/types`;
  - `ChainCycle` foi para `dartforge_types`;
  - detalhes em `specs/FE111-leva8.md`.
- **Não testado:** nada foi compilado. O diff passou pelo `rustfmt` e não teve revisão.
- **Falta:**
  1. revisão de mesa (uma);
  2. `names.py`;
  3. mensagem de commit, com `Part of #373`;
  4. caso novo em `crates/cli/tests/analyze_long_chains.rs` com a sonda `tv20.dart`: 21 limites em cadeia sobre `void` e `x[0]`, esperando `use_of_void_result`;
  5. a linha de UP, se houver.
- **Depois:** leva 9 com os dez limites `prof > N` da lista em `specs/FE111-leva8.md`. Com ela fecha a #373.
- **Próximo passo exato:** rodar `names.py 2447301e9 FE111-leva8.diff` e mandar a revisão do sonnet com o diff colado.

## JS401 (#657): no main

- **Pedido do coordenador, ainda não feito:** com o binário que tem a JS401 (`bin/e1afee684`), rodar:
  - 1359 e 1409 em desenvolvimento e de -O1 a -O4;
  - um programa só com espalhamento de mapa em produção.
- **Na lista de medições do fim:** o custo do `typeof` no `set`/`add` de desenvolvimento.

## Leva 7 do FE111: no main

- **Pedido, não feito:** com `bin/e1afee684`, rodar `analyze_long_chains` e os casos 1268, 1269 e 1306.

## JS344 (#512): especificação a escrever

- Só há a sonda (`incompleto/JS344-sonda.diff`) e a nota em `specs/JS344.md`.

## Testes na fila

Não deixei nenhum teste meu na fila pesada.
