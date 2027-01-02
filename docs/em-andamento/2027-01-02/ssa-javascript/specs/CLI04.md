# CLI04 (#55): os códigos de saída de `run`, `reload`, `aot`, `compile-native` e `compile-wasm`

Segunda versão: a primeira (CLI04.v1.md) foi lida por dois modelos (CLI04.v1.sonnet.md, CLI04.v1.astra63.md) e decidia o motivo pelo texto do erro. Diff: `saved/spec/cli04.diff`. Tabela oficial: `out/cli04/` (`cells.py`, `r_3.6.2.jsonl`, `r_3.14.5.jsonl`; `show.py` imprime), 131 combinações em cada versão.

## 1. Causa

- `crates/cli/src/main.rs:139` dá 1 a todo erro.
- `emit_ir_internal` e `compile_with_flags` (`crates/emit_native/src/lib.rs`) devolvem `String`: erro do programa, falta de `main`, construção não suportada, SDK, Clang e linker ficam iguais antes de chegar ao `main.rs`.
- `jit.rs` e `native.rs` liam uma opção desconhecida como o nome do programa: `dartforge run --help` procurava o arquivo `--help`.

## 2. Oficial

`pkg/dartdev/lib/src/commands/compile.dart:27-28` (255 e 254; `checkFile` antes de compilar, `:311`), `commands/run.dart:45-47`, `dartdev.dart:57-60` (`UsageException`, 64), `runtime/bin/error_exit.h:16-20` (253 erro de API, 254 compilação, 255 o resto). Medido em 3.6.2 e 3.14.5:

| Situação | `dart run` | `dart compile exe`/`wasm` |
|---|---|---|
| O programa não existe ou é uma pasta, também com a lista de pacotes errada | 255 | 255 |
| Erro no programa, import que não existe, versão da linguagem alta demais | 254 | 254 |
| Lista de pacotes errada ou que não existe | 254 | 254 |
| Sem `main` | 253 | 254 |
| `main` que não é função, ou com parâmetro errado | 254 | 254 |
| Opção desconhecida ou sem valor, argumento a mais | 64 | 64 |
| `--help`, `-h` | 0 | 0 |
| Exceção não tratada / `exit(3)` | 255 / 3 | — |

## 3. Regra

O erro leva o motivo de onde nasce: `EmitError { Entry, Program, NoMain, Internal }`. `From<String>` dá `Internal`: o que ninguém classificou continua 1, nunca 254. O comando tira o código do motivo (`compile_code`, `run_code`); os erros dos argumentos são 64 (`failure::usage`).

Não vale para: `compile-js`, `dev`, `serve` e `dartforge-jsprod`, que seguem o `dart compile js` (1 em tudo). Falha nossa é 1, código que o Dart não usa nesses comandos.

## 4. Lugares

- `emit_native/src/error.rs` (novo) e `lib.rs`: as quatro funções `*_with_flags` e `emit_ir_internal`. As outras continuam com `String`.
- `cli/src/failure.rs` (novo), `main.rs` (`command`), `engine.rs` (`with_generator`).
- `cli/src/native.rs`: os três comandos liam as mesmas opções em três lugares, com diferenças; agora `Build` lê todas. `select_destination` só dá 64 nos cinco comandos: ela roda antes de todos os outros.
- `cli/src/jit.rs`: `RunOptions`, `ReloadOptions`; a lista de pacotes do programa em execução é publicada depois da emissão, que é quem diz o que há de errado nela. `reload --restart --once` guarda o erro. Sem `--once`, `reload` continua esperando a próxima edição.
- `differential/src/oracles.rs`: `compile_error_output` adivinhava 254 ou 1 pelo texto; agora usa `run_code()`.
- `scripts/run-language-suite.py`: `no_verdict` (arquivo que não existe agora é 255), `matches` (recusa em comum de `native` e `wasm` exige 254; a do `jit` é a própria igualdade com a VM) e a regra `refused:` (o `jit` recusa com 254).
- `test_runner.rs` repassa o código de `compile-native` ao hospedeiro dos testes, que só olha se é zero.

Quem lê depois: nenhum cache guarda o código; o texto dos erros não muda.

## 5. Previsto

- Muda só o código de saída, e a ordem: num programa sem arquivo, com lista de pacotes errada, o erro é o do programa.
- A suíte da linguagem deixa de contar como recusa em comum um programa que nós não suportamos. Nos resultados guardados (`native.json`, 2870 programas), nenhum caso assim.
- Nenhum código gerado muda.
- Passam a valer `--packages=arquivo` e `-h`. Passam a ser recusadas com 64 as opções que `run` tomava por programa.

## 6. Teste de mesa

`crates/cli/tests/exit_codes.rs`: sete programas em cinco comandos (e `reload --restart`), seis formas de argumento errado e duas de ajuda em cada comando. `scripts/test_run_language_suite.py`: os testes de `matches` rodaram e passam; o erro em `enterContext` é do Python 3.9 desta máquina, também sem o diff.

## Diferenças que ficam

- Arquivo de saída que não pode ser escrito: 1 (o Dart dá 254 em `exe` e 255 em `wasm`).
- `-- programa.dart`: 64; o Dart aceita.
- `run` sem programa: 64 (o Dart procura o `pubspec.yaml` e dá 255).
- `--enable-experiment=nome-desconhecido`: o oficial difere entre comandos e versões (254, 0 e 64); aqui, 64. `-D x` e `-D=1` saem como no oficial em `run` e em `aot`; no `compile-wasm`, `-D` ainda não é suportado (1).
- Fonte com UTF-8 inválido: o Dart avisa e compila; nós recusamos. Outra regra, com issue própria.

## 7. Os quatro motivos

- **Assertiva mudada para passar?** Um teste da suíte mudou: a recusa em comum de `native` com código 1 deixou de contar, que é mais estrito.
- **Retorno antecipado que esconde a falha?** Não: o que não é classificado dá 1.
- **Condição apertada que desliga otimização?** Nenhum código gerado muda.
- **Só serve ao programa da issue?** O motivo é dado em cada retorno de erro do emissor, e a tabela tem 131 combinações.

## APIs conferidas em 87d165707

`rejection::load_errors`, `refusal`, `compile_error` (`emit_native/src/lib.rs:356-379`); `CompilationEnvironment::new` e `contracts::inspect` (erro `String`); `LanguageOptions::read_option`; `ContractMode::from_name`; `Cpu::from_name` (`Cpu: Copy`, `generator.rs:147`); `PackageConfig::discover`; `dartforge_jit::{set_script, set_arguments, set_package_config}` (`jit/src/lib.rs:1071-1100`); `NativeTarget::parse`; `cross::select_bundle`; `target::select`.

## 8. Discussão

Leituras da primeira versão: aceitas (tipo de erro no lugar de texto, `reload --restart --once`, opção lida como programa, `select_destination`, suíte da linguagem). Leitura desta versão (sonnet, sobre uma cópia pública anterior à CLI01):

- **Lista de pacotes errada ignorada** (e dois testes que falhariam): não vale na base. Desde a CLI01, `packages_of` (`crates/elements/src/load.rs:504`) devolve os erros do arquivo e a compilação para.
- **`main` com parâmetros errados não é recusado**: não vale. Três programas no binário c609be332 (`main(int a, int b, int c)`, `main({required int x})`, `main(List<String> a, int b, int c)`) são recusados com a mensagem do Dart, antes da busca do `main`.
- **`--language-version` acima do SDK dava 1**: aceito. O erro é do programa (254), como o de `// @dart=9.9`.
- Erros de Rust e outros lugares: nenhum achado.
