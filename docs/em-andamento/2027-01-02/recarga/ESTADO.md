# Estado da área de desempenho e recarga (a33f), 02/01/2027

Nada do que está em `pronto/` e em `incompleto/` foi compilado nem testado no nosso binário.

## pronto/ (sobre `8e8978f1b`, nesta ordem)

| ID | o que faz | conferido | falta |
|---|---|---|---|
| `n334b` | chamada do código antigo que omite um parâmetro que virou obrigatório lança `NoSuchMethodError` | leitura, `types.py`, `fields.py`, `names.py` na base anterior (e1afee684); as linhas esperadas do teste foram medidas | rodar `cli_old_code_takes_the_default_values_of_the_new_text` |
| `n443` (#670) | tipo de extensão que muda de representação é outro tipo | o mesmo; o defeito foi reproduzido em 2aa68f4ab | rodar `cli_an_extension_type_with_another_representation_is_another_type` |
| `n446` | números da recarga fora do nome na pilha simbólica; a entrada de uma assinatura antiga não é um quadro | leitura, `types.py`, `fields.py` e `names.py` na base anterior | rodar o teste de nomes de `llvm/stack_trace.rs` |

A revisão por um modelo dos três foi interrompida sem resposta. O pedido está em `target/tmp-perf/fichas/N443.prompt`.

## incompleto/

| arquivo | base | estado e próximo passo |
|---|---|---|
| `n375.diff` (#504) | `8e8978f1b` mais os três de `pronto/` | código escrito, com `fields.py` limpo, sem teste e sem linha no PENDENCIAS. Faltam: reler os empréstimos de `reload_classes.rs` e de `reload_super.rs` (`Supers::entries`, tempos de vida de `Tables`, `Classes::left`), teste e fixtures a partir de `programas-recarga/left_v*.dart` e `leftm_v*.dart`, mensagem com `Closes #504`, revisão. Limites na seção 12 de `specs/RECARGA.md` |
| `n342.diff` (#441) | `8e8978f1b` | só `ranges.rs`, sem quem o chame. Faltam as provas 1 a 6 da ficha e a medida |
| `n331.diff` (#177) | nenhuma exata: 10 dos 15 arquivos são os de `8e8978f1b` | aprovado como desenho; refazer sobre a ponta e escrever a mensagem |
| `n254.diff` (#245) | aplica em `8e8978f1b` | pico de memória do ARC preparado. Falta medir etapa por etapa contra o ARC comum antes de entrar |
| `n359.diff` | `3a5cd6762` | segunda revisão não respondeu; refazer sobre a ponta |
| `n200-1-map`, `n200-2-receiver`, `n200-3-loops`, `n200-4-phis` (#167) | lote 5 v21, que não é um commit do `main` (só o 4 aplica em `8e8978f1b`) | refazer sobre N312, N281 e N147, com a diferença linha a linha; `specs/N349-nota.md` diz o que muda |
| `isolate-tipo-invalido/` | | `stress.py` e os dois textos que derrubam a sessão |
| `programas-recarga/` | | programas da N375 (`left`, `leftm`), da N443 (`p`, `er`) e da N446 (`tn`, que precisa da pilha simbólica) |
| `ferramentas-recarga/` | | `state.py` roda as sessões de `reload_state.rs` num binário pronto; `oursn.py` roda um programa com edições; `irsame.sh` compara o IR de executáveis; `gen.py`, `extra.py`, `warm.py`, `table.py`, `short.py` são a tabela de edições |

## Os três testes vermelhos de `reload_state` (Linux, 2aa68f4ab)

Detalhe na seção 13 de `specs/RECARGA.md`.

1. `cli_an_isolate_created_later_sees_the_type_arguments_of_an_old_object`: **defeito do produto, o mais grave.** O processo cai com `invalid type`. Repetido no Mac na primeira tentativa, com o programa de `isolate-tipo-invalido/`. Causa ainda não achada. Próximo passo: rodar o mesmo `stress.py` em binários mais velhos para achar o commit, e imprimir o número e quem o pediu.
2. `cli_old_code_calls_functions_with_another_signature` e `cli_old_code_makes_objects_of_the_new_classes`: a recusa do campo novo não anulável com valor inicial é estreita demais; a linha esperada está certa. Isto é leitura do código e dos programas, sem outro teste. Próximo passo: o passo 2 da recarga (campo novo que roda o inicializador na primeira leitura), depois de decidido pelo coordenador.

## Números sem código

- N376 (#505): isolate novo não conhece as classes que saíram. Registro das classes apagadas no processo, no fim de `register_rti_table` (gancho `KEPT_RULES`). Depende da N375.
- N383 (#524): duas formas da mesma interface. Guardar todas em `derived_rules` e testar todas em `sub`.
- N390 (#533): argumentos da superclasse que mudam. Uma ligação com outros argumentos conta como perdida. Hoje a edição é recusada (N413).
- N402 (#560): closure guardada roda o corpo novo. Nome da closure pelo hash do corpo resolvido, das capturas e da assinatura.
- Recarga sem pilha simbólica, e a sessão que cai com a variável interna: sem número, sem issue.
- N337, N338, N212, #183: só ideia ou medida, nas fichas e em `CAUSAS.md`.

## O que não rodou, e os testes que deixei pedidos

- `reload_state` inteiro em 2aa68f4ab (`state.py`): estava na fila e foi cancelado. Repetir no binário de `e1afee684` ou mais novo.
- IR de executáveis antes e depois das correções de recarga (`irsame.sh e6bc84eea 2aa68f4ab`): só `01_print.dart`, memória `tracing`, sem `--optimize`, e deu igual. O resto parou no limite de tempo.
- `cli_evaluated_constants_follow_the_edit` em bc56af415: a linha certa em `tracing`; ARC não rodou.
- Programas da #398 e da #399 em e1afee684, e as tabelas de edições nas versões novas.
- Custo de uma sessão de recarga (chamadas pela tabela, `super`, argumentos omitidos): não medido.
