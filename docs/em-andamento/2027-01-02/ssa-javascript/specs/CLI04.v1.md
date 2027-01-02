# CLI04 (#55): códigos de saída

O diff está guardado: `saved/lot6/three/3-cli04.diff`, base eb8cf7fec.

1. **Causa.** `main.rs` devolvia `ExitCode::FAILURE` (1) para qualquer erro.
2. **Oficial.** `dart run`, `dart compile exe` e `dart compile wasm`, medidos em 3.6.2 e 3.14.5: 64 argumento, 254 compilação, 255 não é arquivo, 253 `run` sem `main`.
3. **Regra.** O erro leva o código (`failure.rs`). `compile-js` e `dartforge-jsprod` continuam com 1, como `dart compile js`; falha interna do DartForge também é 1.
4. **Lugares.** `jit.rs`, `native.rs`, `main.rs`; o texto de "sem `main`" virou constante em `emit_native` para o `run` o reconhecer. Nenhum código gerado muda.
5. **Previsto.** Só o código de saída muda. Quem testava "igual a 1" nesses quatro comandos precisa mudar.
6. **Mesa.** Dez programas e dois arquivos de pacotes em `cli/tests/exit_codes.rs`, com o código de cada comando.

## 7. Discussão
Pendente.

## Arquivos e funções que mudam
- `crates/cli/src/failure.rs` (novo): `Failure`, `code`, `usage`, `compilation`, `internal`.
- `crates/cli/src/main.rs`: `run`, `command`.
- `crates/cli/src/jit.rs`: `run_program`, `run`, `sdk_library`, `reload`, `live_reload`.
- `crates/cli/src/native.rs`: `aot`, `compile_aot`, `compile_native`, `compile_wasm`, `dart_flags`, `emit_native_ir`, `run_compile_native`, `run_compile_wasm`.
- `crates/emit_native/src/lib.rs`: `emit_ir`, `emit_ir_internal` (só o texto de "sem `main`" vira constante).
- `crates/cli/tests/exit_codes.rs` (novo); uma linha em `docs/PENDENCIAS.md`.
- Tabelas: nenhuma. Código gerado: nenhum texto muda.
