Bases: `incompleto/FE172.diff` e `incompleto/CASOS-697-709.diff` aplicam sobre `e1afee684` (conferido com `git apply --check`). `N20-antigo.diff` e `FE34-antigo.diff` são só referência e não aplicam na base de hoje.

# Estado dos meus números em 02/01/2027

Nada está pronto para entrar: `pronto/LISTA` está vazia de propósito.

## FE172 (#655) e FE177 (#669): campos de um objeto constante
- **Feito:** o código (`incompleto/FE172.diff`, um diff só para os dois), passado no rustfmt; os casos de `rejection` com o veredito oficial medido; a ficha `specs/FE172.md`.
- **Não testado:** nada foi compilado nem executado, e nenhum modelo revisou. O diff não aplica sobre `8e8978f1b`: conflito em `crates/emit_js/tests/rejection/cfe_3_6_2.txt`, que só recebe casos no fim.
- **Falta:** refazer sobre o `main`; conferir à mão os tipos das expressões novas; caso de `analyzer_rules` (respostas em `incompleto/FE172-casos/*.off`); uma revisão; a mensagem com `Closes #655` e `Closes #669`.
- **Próximo passo:** no `main` do dia, aplicar só a parte de `crates/elements` e `crates/types`, e pôr os casos de novo com `FE172-casos/tests.py` (lê `c/*.txt`; acertar os caminhos do começo do arquivo).
- **Arquivos:** em `FE172-casos/`, `X.VERSÃO.off` é o `dart analyze` oficial de `X.dart` (vazio quer dizer nenhum erro); em `c/`, `new`, `ex`, `ex2` e `newer` são listas de programas de uma linha, e `new.362`, `new.3145` e `newer.3145`, os vereditos do compilador. `e1.dart` e `f1.dart` são a tabela do outro agente que achou a FE177.

## FE179: interpolação não é contexto constante no `analyze` 3.6.2
Só ideia e medida (`specs/FE179.md`). Próximo passo: abrir a issue e escrever a ficha completa.

## UP265: posição errada de um erro no analyzer 3.14.5
Medido (`specs/UP265.md`). Próximo passo: escrever a entrada em `docs/BUGS-DART-UPSTREAM.md`.

## N20 (#67): texto do `NoSuchMethodError` no nativo
- **Feito:** a ficha `specs/N20.md` e a tabela `incompleto/N20-tabela/` (`.vm` é o `dart run`, `.exe` é o `dart compile exe`, nas duas versões).
- **Falta:** todo o código. A N435, de que ele depende, já está no `main`.
- **Próximo passo:** escrever o código pela ficha, aproveitando de `N20-antigo.diff` só os textos, a receita e o runtime.

## N105 (#82)
Não começado. Programa: `incompleto/N105-programa/st.dart`. Vem depois da N20.

## FE34 (#7): anotação cujo construtor falha
Ficha e revisões em `specs/FE34*.md`. Sem código novo; `FE34-antigo.diff` é a tentativa antiga. Vem depois da N105.

## FE125, FE118 e N357
No `main` em `17652065f`. **Não rodei nenhum teste com o código que entrou.** `FE125-casos/` tem os programas do `analyze`.

## Casos 697 e 709 (`CASOS-697-709.diff`)
Dois casos de argumentos de tipo em destaques de construtor, que nunca entraram. Não conferi se passam hoje, e faltam números livres para eles.

## Já no `main` (as fichas estão em `specs/`)
EXTNEW, FE81, FE92, FE99, FE109, FE141, FE151, FE157, JS286, JS391, N93 e os diffs do LOTE5. Da FE157, não rodei `rejection`, `crates/parity/tests/suspension.rs` nem o passo 3.14 do `proof.yml`.

## Testes pedidos, para o primeiro binário que tiver a FE125
Nesta ordem: `rejection`; `analyzer_rules`; `js/1406` e `js/1407` em todos os alvos; a `tests/language`. Os trabalhos que eu tinha na fila foram cancelados sem rodar.
