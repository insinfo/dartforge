# dartforge num MacBook de 2009 (Core 2 Duo P8700, 8 GB, macOS 10.11.6)

**Dá para compilar e rodar quase todos os testes.** Não liga: o binário que usa o wasmtime (falta `__unw_add_dynamic_fde` no sistema).

| Parte | Passou | Falhou | Ignorado | Compilação |
|---|---:|---:|---:|---:|
| analisador e base (`a`) | 1007 | 46 | 113 | 131 a 3128 s por parte |
| `b1` | 354 | 0 | 8 | 980 s |
| `b2` | 344 | 3 | 25 | 18102 s |
| `b3` runtime | 462 | 0 | 3 | 3795 s |
| `b4` LLVM | 27 | 0 | | |
| `b5` nativo | 1242 | 23 | 54 | |
| `b6` JIT | 47 | 0 | 56 | |
| `b8` comando | 68 | 0 | 3 | |
| `c1` desenvolvimento | 160 | 20 | 107 | |
| `c2` | 91 | 6 | 27 | 1666 s |

Falhas: falta do `dart` na máquina; clang de 2016 sem ponteiros opacos nem WebAssembly; `ld64.lld` ausente; símbolos do SDK antigo. Nenhum defeito só do MacBook. Compilador de produção 974 s; nativo 2502 s.

Nativo x86_64, 60 programas: desenvolvimento 59 de 59 certos, e o 795 é recusado como deve; `--optimize` 58 de 59 (o 791 é a diferença conhecida). O erro `ld: file not found: _dartforge_init` era do nosso embrulho do `ld64.lld`, que lia `@rpath/…` como arquivo de argumentos; corrigido em `macbook/ld64.lld`.

Corpus no Chrome 103 (`main` c1b8d1ae, 613 programas): 1.1 607, 2.1 606, 2.0 606, 4.1 537, 4.0 537, desenvolvimento 598.

Interrompida hoje: a rodada com bc56af415 em Chrome, Firefox 78 e WebKit antigo. Parou no Chrome (produção), com resultado parcial. Falta ela, e `dart2js` no mesmo motor para 16, 257, 298, 353, 421, 429, 483, 700, 701, 702, 704, 795, 838 e 839, antes de completar `engine-differences.tsv`. O 838 e o 839 só entram na lista se o dart2js der o mesmo ali.
