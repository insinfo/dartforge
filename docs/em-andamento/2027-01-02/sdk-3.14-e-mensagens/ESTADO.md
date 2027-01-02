# ESTADO (accc): SDK 3.14.5, mensagens entre isolados, N28, N147

Nenhum diff desta pasta foi compilado nem testado: a regra era provar só no `main`. Conferido na mesa: sintaxe (rustfmt), APIs usadas, aplicação na base. Não deixei teste nenhum pedido na fila.

## Pronto (sobre 8e8978f1b, nesta ordem; cada um por cima do anterior)

| ID | issues | o que faz | o que falta |
|---|---|---|---|
| N444 | #663, #664 | fecha o que a N435 (2447301e9) deixou: o número `.0t…` que a recarga põe no nome de uma variável saía na mensagem do JIT (caso 1377, linha 60); com a 3.14, a extensão sem nome é contada na ordem do texto; o 1377 diz `sdk-3.14: vm-right`; casos 1413 e 1414 | prova |
| N437 | #652 | `ping` e `addOnExitListener` devolvem um objeto igual, não o mesmo; caso 1400 | prova; linhas 19 e 20 do 1120 |
| N438 | #653 | parâmetros de tipo não fazem uma closure segurar o receptor; caso 1401 | prova; linhas 31 e 115 em diante do 1349 |
| N439 | #654 | cada escopo em volta de uma closure conta na ordem da cópia; caso 1402 | prova; linhas 117 e 118 do 1117 |

Próximo passo: pôr no `main`, compilar e rodar 1117, 1120, 1349, 1377, 1400, 1401, 1402, 1413, 1414 no executável, JIT, `--optimize` e `--memory arc`, mais o teste `message_state`.

Revisão da N444: a ficha e a revisão tratam da versão anterior, maior, que a N435 tornou desnecessária. A `pronto/N444.diff` é nova e pequena e não teve revisão de fora. A revisão apontou que, na recarga, acrescentar uma extensão com nome muda o número das sem nome (até a 3.13): uma função guardada antes continua com o corpo antigo. Isso já é assim na ponta e não foi medido.

Medido hoje com o binário do 2aa68f4ab: 333, 1003 e 1005 iguais à VM. 1117, 1120, 1349 e 1377 diferem só nas linhas acima. No 1377, o executável e o `--optimize` diferem em 85 e 88 (`ext:`), que a N435 já deve corrigir; o JIT, também na 60. A VM 3.14.5 dá o texto esperado do 1377 inteiro.

## Já no main hoje
- sdk314l (5458e420e): `gcd` sem teste de null e as listas de fontes revistas. Falta ver os dois testes passarem: `the_sources_of_3_14_are_the_reviewed_ones` (com `DARTFORGE_SDK_LIB_3_14`) e `the_changed_files_of_the_sdk_have_no_new_diagnostic`.
- N272, N393, N409, N349, N347, N330, N321, N320, N281, N280, N279, N153, N95. As fichas ficam como registro. Algumas dizem "nunca compilado": era o estado quando foram escritas.

## Incompleto

### N422.diff (#617): vida do objeto dividido entre isolados
Base: 8e8978f1b com N444, N437, N438 e N439 aplicados.
- Feito: especificação, uma revisão respondida, código inteiro, caso 1391.
- Falta: leitura do coordenador e prova. Não está em `pronto` porque mexe na coleta e em contagem entre threads.
- Próximo passo: ler a ficha, aplicar, rodar 1391 nos quatro modos de memória, `message_state` e o corpus de isolados. Depois medir o custo da trava.

### N147.diff (#94, #380): `kill` imediato num laço contado longo
Base: d21d50561083ec290c2b54887176df948da8349f. Não aplica na ponta (conflito em `lower/statements.rs`).
- Feito: ficha, debate, diff e mensagem. Está em espera por ordem.
- Condições para entrar: `main` verde; uma revisão de fora; medida com a máquina sozinha. Nenhum laço pode ficar mais lento que no `main` nem que no Dart oficial; se ficar, a regra muda.
- Próximo passo: refazer sobre a ponta com `scripts/n147-refazer.sh <base>`. As medidas de tempo nunca rodaram; tirei da fila.

### accept-3-14, ci-3-14, js116-3-14, js217-3-14: aceitar o SDK 3.14.5
Base: 61ddb4a01b39858c84fa97290800f8db8293c966, nessa ordem. Na ponta, só `accept-3-14` ainda aplica; os outros três têm conflito (`ci.yml`, `proof.yml`, `emit_js/src/lib.rs`).
- Condição para entrar: o corpus com a 3.14.5 passar no `main`, com as falhas conhecidas aceitas e nenhuma outra.
- Até lá, o binário do `main` recusa a 3.14.5 no alvo nativo.
- Próximo passo: corpus da 3.14.5 verde, refazer os três diffs sobre a ponta, pôr os quatro.

### N28.diff (#72): recursos da linguagem presos à versão da biblioteca
Base: 126fccc355d73df86bed59215fbf6cd293e83ad5. Aplicar com `git apply --unidiff-zero`.
- Feito: parte do parser (`new` como nome de construtor, argumentos de enum em biblioteca antiga, `>>>`, padrões) e limites de tipo genérico (`simple_bounds.rs`).
- **Errado como está**: em `crates/types/src/inference/expr.rs`, o trecho posto em `instantiation_without_report` está no lugar errado e deve sair, com `names_function`. Não compila.
- Falta, no lugar dele, com `has = ConstructorTearoffs`:
  1. `instantiate_whole`: sem `has`, devolve `t`, e também não tenta os ramos. `instantiate_implicit_call` e `conversion_to_function`: sem `has`, não instanciam.
  2. `instantiate_at_node`: ao compilar, igual a hoje; na análise, antes da 2.15, só quando a expressão é um nome.
  3. `X<T>.nome(…)` antes da 2.15, com X que não é classe: erro de construtor não achado.
  4. `constructor_tearoff`: antes da 2.15, `C.n` é membro não achado; ao compilar, `C.new` sem chamada também.
  5. Literais e `for-in` (`literal_element_verifier.dart:303`), parâmetro de tipo em constante (`potentially_constant.dart:255`), tipo `Record` antes da 3.0, classe que implementa `Enum` antes da 2.17.
  6. Testes: `N28.testes-antigos.diff` (base d4fd85a6d4703e984a2db637ab68d9702b830ede) traz os 15 casos da versão anterior; refazer no fim da tabela atual, com a opção de compilação ligada.
  7. Reescrever a ficha (a atual descreve a versão anterior), uma revisão, docs `PENDENCIAS.md` e `VERSOES-LINGUAGEM.md`.
- Diferença conhecida que ficará: `a(x = 1, 2 = 3)` nos argumentos ignorados de um enum antigo; o oficial aceita e nós recusamos.
- Programas medidos: `programas/n28` e `programas/n28c`; resultado do analisador em `programas/n28-analisador.txt`. Scripts `n28-*`.

## Só ideia
- N107 (#83), pilha simbólica deixa o executável mais lento: nada escrito além de um teste inicial de LLVM. Próximo passo: medir e achar a causa.
- CLI8 (#192), `format` recusa sintaxe nova: nada escrito. O plano é o porte fiel do dart_style na revisão 5a9534fad9ff (front_end 7.123 linhas, piece 3.840, back_end 1.866), com os testes oficiais dele como prova. Próximo passo: o mapa arquivo a arquivo.
- N105 (#82) e N20 (#67): passadas ao a1441. Aqui só ficaram as listas de APIs.
- Ficha da série 3.14: falta o gerador de um programa grande e público, para comparar textos e número de rodadas.
- A testar: `extension type` que implementa `Pointer` ou `Struct` como campo de uma `Struct` pode perder o layout.

## Nunca medido ou testado
- Tempos da N281 (fib), N320, N349, do registro da N393 e o tamanho do executável com a N272.
- Os sete casos da N279 no nosso JavaScript e a contagem de laços com versão dupla.
- Recarga com finalização pendente (N280).
- A lista de alvos da 3.14.5: macOS, `-O2`, `-O3`, `-O4`, SSA, coleta em estresse.

## Scripts
`fp.py` soma de `dart:core`; `merge.py` e `iso.py` texto juntado da 3.14; `casos-por-modo.sh` roda casos por modo; `build.sh` monta um diff. Dependem de pastas de `target/` e servem de referência.
