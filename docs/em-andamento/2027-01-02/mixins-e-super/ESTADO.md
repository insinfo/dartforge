Bases dos diffs de `incompleto/`: FE175 e depois FE178 sobre `8e8978f1b` (aplicam também em `4bb75b65e`); N352 sobre `f8d99c794`; CLI11 sobre `8e8978f1b` (a linha de `docs/PENDENCIAS.md` está à parte, em `CLI11.pendencias.txt`); N236, N237, N240, N245 e N252, nesta ordem, sobre `d70f2ec6f` (em N240 e N252, também sem `docs/PENDENCIAS.md`). Conferido com `git apply --cached` em índice temporário.

# Estado da af63 em 02/01/2027

`pronto/` está vazio: nenhum diff tem ao mesmo tempo revisão respondida e base atual. **Nenhum código de `incompleto/FE175.diff` e `incompleto/FE178.diff` foi compilado.**

## Defeitos abertos

| Número | Feito | Falta | Próximo passo exato |
|---|---|---|---|
| FE175 (#662), programa inválido aceito: `super.m(...)` numa mixin perde um argumento | Código, caso 1420, 26 programas na lista `rejection`, documentos, mensagem e ficha. As respostas esperadas foram rodadas na VM e no dart2js das duas versões | A revisão por um modelo foi encerrada sem resposta. Nada compilado nem testado | Pedir a revisão de `specs/FE175.md`, tratar as objeções, entregar. Com o binário: caso 1420 em todos os níveis, no executável e no JIT, e a lista `rejection` nas duas versões do SDK |
| FE178 (#674), programa válido recusado: `super != x` numa mixin | Código, um programa na lista, documentos, mensagem e ficha | Entra depois da FE175. Nada compilado. Falta `spec.py add 674` | Vai na mesma revisão. Depois, `programas/fe178.dart` deve dar `false` e `true` em todos os alvos |
| JS395 (#638), `--sdk-ddc` sem as correções do runtime | Plano em `specs/JS395.md` e ensaio sem compilar em cerca de 60 programas | Não há código | Trocar `patch_what_the_code_needs` por `patch_dart_sdk` em `compile_here`, e conferir `cache.rs` e a poda |
| sem número: `Uint8List.fromList` lança `TypeError` com `--sdk-ddc` | Reproduzido (`programas/js395_uint8list.dart`); com `--no-user-prune` funciona | Número, issue, causa na poda | Reservar número JS e abrir a issue |
| CLI11 (#308), `ngx`: nome de marcador fora do ASCII | Diff escrito em 01/01 | Ficha, revisão e a linha de PENDENCIAS. Não sei se foi testado: conferir antes de usar | Refazer o diff sobre o main e escrever a ficha |
| N332, tipo dos ponteiros de `dart:ffi` na execução | Só o número reservado | Issue, ficha, código | Escrever um programa e comparar com a VM |
| N348, ordem de duas conferências de covariância | Só o número; a regra da ordem está em `specs/ENTRADA.md` 1.3 e a N399 e a N401 podem já ter resolvido | Conferir no main e abrir issue se ainda errar | Rodar os programas de `programas/entrada/` |

## Desempenho (esperam o fim das correções)

| Número | Feito | Falta |
|---|---|---|
| N352 (#451), membro que noutra subclasse é campo | Código, caso 1254, ficha e revisões | Refazer sobre o main. Falta uma segunda leitura das conferências de covariância |
| N240 (#244), soma condicional de `double` | Diff antigo, com testes | Ficha, base nova, medida |
| N236, N237, N245, N252: `switch` e padrões sobre números e textos | Diffs antigos, em cadeia | Confirmar se ainda valem, abrir issues, base nova, ficha |
| N255 (#248), campo capturado num laço | Nada escrito por mim | Tudo |

## Já no main

Os outros números com ficha em `specs/`, entre eles N229, N231, N365, N339, JS254, JS329, FE142, FE161, FE162, FE166, JS387 a JS397 e N442. As fichas são o registro do que foi decidido.

## O que não foi testado

- Casos 1396 (FE166) e 1411 (N442): esperavam o binário `e1afee684`, que ainda não existia. Rodar em desenvolvimento, `-O1` a `-O4`, executável e JIT.
- Casos 1384, 1289, 1392, 1395 e 1399 foram rodados no binário `2aa68f4ab` e deram o esperado.
- Nada meu ficou na fila, e não deixei teste pedido.

## Documentos a escrever em `docs/BUGS-DART-UPSTREAM.md`

Reproduzir nas duas versões antes: erro interno do `dart analyze` 3.6.2; `super.show<Set<T>>` no dart2js; `1 / (a % 2.0)`; função genérica destacada de um membro que repassa, no dart2js.

## Scripts

`scripts/`: `tri9.py` compara um programa em todos os alvos, `seq.py` confere a aplicação de uma lista de diffs, `exp.py` compara com a saída esperada, `js395_run.py` é o ensaio da JS395. `series.py`, `rebase.sh`, `series-run.sh`, `withdiff.sh` e `union.py` mantêm a série de diffs. Alguns dependem de arquivos que não foram copiados (`tri.py`, binários, SDKs) e dos caminhos desta máquina.
