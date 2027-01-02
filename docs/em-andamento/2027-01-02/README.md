# Trabalho em andamento, guardado em 02/01/2027

O trabalho parou neste dia. Esta pasta guarda o que ainda não é código do compilador: as especificações, os
diffs incompletos, os programas de teste e o estado de cada área. **Nenhum diff daqui está aplicado.** Aplicar um sem
ler o `ESTADO.md` da área quebra o que funciona: cada um diz a base, o que falta e a condição para entrar.

| Pasta | Assunto |
|---|---|
| `linguagem/` | regras da linguagem e recusas: FE172, FE177, FE179, N20 |
| `constantes/` | constantes e memória do compilador: FE77, FE112, JS272, JS320 |
| `limites-de-profundidade/` | limites fixos de profundidade: FE111 (lote 8), JS344 |
| `mixins-e-super/` | `super` e mixins: FE175, FE178, JS395, N352 |
| `inferencia-global/` | inferência global do JavaScript: JS403, FE173, FE159, JS245, JS58 |
| `ssa-javascript/` | SSA e otimização do JavaScript: JS407, JS140, JS402, N432 |
| `interop-javascript/` | objetos do navegador e interoperabilidade: JS400, JS232, JS234, FE149, JS277 |
| `ffi-e-colecoes/` | `dart:ffi` e coleções: N448, JS246, JS307 |
| `nativo/` | executável: N105, N440 e otimizações |
| `sdk-3.14-e-mensagens/` | biblioteca 3.14.5 e mensagens entre isolates: N422, N147, N28 |
| `recarga/` | recarga a quente: N375, N376, N383, N390, N402 |

Dentro de cada uma: `ESTADO.md` (por onde começar), `specs/` (especificações) e `incompleto/` (diffs, programas e roteiros).

## Estado do `main` neste dia

- `e1afee684` compila inteiro (`cargo check` de todos os testes e `release`).
- As correções que entraram depois dele foram lidas, e **não passaram pelos testes**: JS404, FE174, FE176, FE127, N447,
  N441, N444, N437, N438, N439, N334 (segunda parte), N443, N446, FE180, JS405 e JS406.
- Último corpus completo no Mac, de `2aa68f4ab`, no executável: 960 de 962. Os dois que falharam (1297 e 1352) têm
  correção no `main` (FE169 e N436), ainda sem rodar.

## Por onde recomeçar, em ordem

1. Compilar a ponta do `main`, rodar os sete corpora e a prova no GitHub com a biblioteca 3.14.5 (ramo `proof/all-*-sdk314`).
2. **JS407** (#675): `<int>[...l]` com `List<dynamic>` não confere os elementos em `-O1` e `-O2`. Sem código.
3. **N448**: observar arquivos não compila com a biblioteca 3.14.5 (casos nativos 34 e 985). Causa lida, sem código.
4. **Recarga**: um isolate criado depois da edição derruba a sessão (`invalid type`). Reproduzido, sem causa. Dois testes de
   `reload_state` esperam a decisão sobre campo novo com valor inicial.
5. FE175 e FE178, FE172 e FE177, FE111 (lote 8), JS403: código escrito, falta revisar e compilar.
6. JS400 e, depois dela, JS232 e JS234.
7. Desempenho só depois de tudo isso passar.
