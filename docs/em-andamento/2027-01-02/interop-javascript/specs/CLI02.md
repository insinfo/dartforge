# CLI02 (#16): o dartforge cria caches na pasta em que é executado

Base: main eb8cf7fec. Código pronto sobre 8d5b3703, guardado em `target/tmp-macrust/saved/cli02.diff` (41 arquivos, +2601 -348, mais da metade em testes). Quatro arquivos do nativo precisam de junção com o main (ponto 4). Sem edição até a aprovação.

## 1. Causa
`cd vazia; dartforge-jsprod ../app/main.dart -O2 -o ../app/main.js`:
- `crates/emit_js/src/lib.rs`, `compile_with_options`, pede `SdkCache::directory()`.
- `crates/elements/src/sdk_cache.rs` 171, `SdkCache::directory`: sem `DARTFORGE_CACHE_DIR` e com o executável fora de uma pasta `target`, devolve o caminho relativo `target/dartforge`, que é o da pasta atual.
- Ali nascem `sdk-<chave>.bin`, `js-sdk-patches/` (`sdk_patches::apply`) e `jsprod-sdk-<chave>.bin` (`emit_js_production/src/cache.rs`).
- As macros usam `<pasta da entrada>/.dart_tool/dartforge/macros`, ao lado do programa e não do `package_config.json`.
- O cache nativo (`emit_native/src/cache.rs`, `native_cache_dir`) cai em `env!("CARGO_MANIFEST_DIR")/../../target/native_cache`, um caminho da máquina que compilou.
Cada pasta de onde se compila paga de novo a leitura do SDK, e o usuário ganha arquivos que não pediu.

## 2. Oficial
O Dart guarda o que é do projeto em `.dart_tool/` ao lado do `package_config.json` e o que é de todos em pasta do usuário (`PUB_CACHE`, `~/.dartServer`). Não há função a portar: o conteúdo é nosso. As pastas do usuário são as de cada sistema (macOS `~/Library/Caches`, Linux `$XDG_CACHE_HOME` ou `~/.cache`, Windows `%LOCALAPPDATA%`). A marca `CACHEDIR.TAG` é a convenção que o Cargo usa.

## 3. Regra
1. **Onde.** O que só depende do SDK e da versão do compilador: `<cache do usuário>/dartforge`. O que depende do projeto: `.dart_tool/dartforge` ao lado do `package_config.json` usado. `DARTFORGE_CACHE_DIR` ou `--cache-dir <pasta>` mudam o lugar do primeiro. Executável dentro de uma pasta de build do Cargo: o cache fica nela, para que os testes do repositório nunca toquem o do usuário.
2. **Escrita.** Arquivo temporário com nome único na mesma pasta e troca de nome: o arquivo aparece inteiro ou não aparece, com qualquer número de processos.
3. **Sem permissão.** Nunca é erro: trabalha sem cache, ou numa pasta temporária só do processo, modo 0700, apagada no fim.
4. **Remoção.** Só sai uma entrada quando as três valem: está numa pasta que o programa criou (tem a marca, posta no mesmo passo que a cria) ou abaixo dela; o nome é exatamente um dos nossos, com chave de 16 dígitos hexadecimais ou mais; não é link simbólico nem junção, nem se chega a ela por um. Nada usado na última hora sai; nada com menos de 30 dias sai, a não ser pelo limite de quantidade do tipo.
5. Pasta dada que já existe sem a marca: nada nela é tocado; o cache vai para `dartforge/` dentro dela.

Por que é correta: o nome de cada entrada já traz a chave de tudo que a invalida (versão do formato, SDK, compilador); mudar de pasta não muda a validade. Dividir entre projetos é seguro porque nada do projeto entra nessas chaves.

Não vale para: o motor de build e o `ngx`, que continuam na raiz do pacote, como o `build_runner`.

### Lista completa do que pode ser apagado
| Lugar | Nomes | Quando |
|---|---|---|
| cache do usuário | `sdk-<16>.bin`, `jsprod-sdk-<16>.bin`, `js-sdk-patches/<16>-<nome>.dart` (256), `lsp/reference-index-<16>.bin` | 30 dias ou limite |
| cache do usuário | `projects/<16>/` (64) | 30 dias ou limite |
| `native/sdk` | `<32>/` e `<32>.tmp.<processo>/` | limite atual; o temporário, só com o processo morto e uma hora parado |
| `native/sdk_ids` | `<32>.tsv` (32) | 30 dias ou limite |
| `native/obj` | `<2>/<32>.obj`, `tmp/<32>.<processo>.<n>/` | limite em MB que já existe; temporário como acima |
| `native/ligacao-macos`, `native/ligacao-windows` | só os temporários de processo morto | como acima |
| pasta das macros e do build | `executor-<16>…`, `libdfsdk_<16>…`, `bootstrap-<16>…`, `blobs/<64>` | quando a chave deixa de ser a atual, como hoje |
| pasta temporária do sistema | `dartforge-cache-<processo>-<hora>-<n>/`, com a marca e do mesmo dono | 30 dias |
| o que versões antigas deixaram no cache do usuário, sem marca | a tabela `OLDER` de `cache_dir.rs`, os mesmos nomes | 30 dias sem uso, no máximo uma vez por dia, só na pasta padrão |
O `target/dartforge` que versões antigas deixaram nos projetos não é apagado: está em pasta do usuário. A documentação diz como apagar.

## 4. Lugares
| Lugar | Muda? |
|---|---|
| `crates/elements/src/cache_dir.rs` (novo), `lib.rs`, `distribution.rs`, `sdk_cache.rs` | sim |
| `crates/emit_js/src/lib.rs` (pedido do cache, pasta das macros), `sdk_patches.rs` (`apply` sem `dir`, `write_by_content`) | sim. Toca o mesmo arquivo que a JS150, a JS215 a JS217, a JS233 e a JS234, em funções diferentes, menos `apply`, que a JS217 também muda |
| `crates/emit_js_production/src/cache.rs`, `main.rs` | sim |
| `crates/emit_native/src/cache.rs`, `object_cache.rs`, `sdk_module.rs`, `linker_macos.rs`, `linker_windows.rs`, `lib.rs` | sim. **Junção com a N239** (`ea51abfa1`): a trava `generating.lock` fica na mesma pasta do cache e não é entrada nossa para remover. A N239 já apaga, sob a trava, o que um processo morto da mesma máquina deixou: esse código fica, e o `remove_unfinished` do `sdk_module.rs` sai do diff. A função `turn` cria a pasta com `create_dir_all`, sem a marca; ela fica sempre abaixo de `native/`, que `own_or_private` já criou com a marca, e por isso conta como nossa. Junção com a N219 (`bd5aaa684`) na pasta de ligação que perdeu arquivos: fica o código do main, trocando só `remove_dir_all` por `cache_dir::remove` |
| `crates/cli/src/{main,jit,macros,test_runner}.rs`, `crates/lsp/src/{main,semantic}.rs`, `crates/build/src/{vm,persistence,native_executor}.rs`, `crates/macros_host/src/{lib,native,vm}.rs`, `crates/dev/src/lib.rs`, `crates/parity/src/analysis.rs` | sim: lugar e escrita inteira |
| scripts `clean.ps1`, `probe-macros-aot.ps1`; `README.md` e seis documentos | sim |
| texto gerado, JS, nativo, `effects.tsv`, `ownership.tsv`, manifesto, níveis, modos de memória | não. A chave do cache nativo não muda: o que já está no cache continua valendo |
| CI e scripts | não: o executável deles está na pasta do Cargo, e o lugar não muda. `language-suite.yml` e `run-language-suite.py` dão `DARTFORGE_CACHE_DIR`; o cache passa a ficar em `<pasta>/dartforge`, dentro do que a CI já guarda. `compare-dev-ddc.mjs` e `limitless-ui.ps1` usam a pasta dada sem olhar os nomes dentro dela |
| Windows | `%LOCALAPPDATA%`; a troca de nome repete enquanto outro processo tem o arquivo aberto; junção tratada como link |

## 5. Previsto
- `cache_location.rs`: 7 testes verdes no macOS e no Linux; no Windows os de link dependem de permissão e dizem isso.
- Nenhum texto gerado muda: a comparação byte a byte das saídas antes e depois dá igual.
- Tempo: medido na versão anterior do diff, JS frio +0,8%, JS quente +2,0%, produção -0,8/-0,7%, `analyze` +0,4/+5,0% (1,4 ms, da criação da pasta com a marca). Meta: nenhum acima de +2% depois da junção; o do `analyze` quente precisa baixar, com uma só ida ao disco para conferir a marca. Tempo do nativo ainda sem medida: a previsão é sem diferença, porque são as mesmas leituras em outra pasta.
- Uso de disco: um cache do SDK por usuário no lugar de um por pasta (cerca de 30 MB cada).

## 6. Mesa
- Pasta atual sem permissão de escrita: hoje falha em silêncio ao gravar e relê o SDK; depois usa o do usuário.
- `HOME` ausente: sem cache compartilhado; pasta do processo.
- `DARTFORGE_CACHE_DIR=/home/x/fotos`, com arquivos do usuário: nasce `/home/x/fotos/dartforge`; nada mais é tocado, nem um arquivo chamado `sdk-0123456789abcdef.bin`.
- Dois processos com o cache vazio: cada um grava o seu temporário; a última troca vence, com o mesmo conteúdo. No nativo, a trava da N239 deixa um só gerar.
- Relógio errado (data em 1970 ou no futuro): a entrada não sai; a data é acertada.
- `~/.cache/dartforge` é link para outro disco: a pasta do link é usada, mas nada é apagado por ela se a marca não está lá.
- Programa que hoje funciona e poderia quebrar: quem lê `target/dartforge` por script. Nos scripts do repositório não há nenhum além de `clean.ps1`, já no diff.

## 7. Lugares exatos
Os arquivos da tabela com "sim".

## Discussão
