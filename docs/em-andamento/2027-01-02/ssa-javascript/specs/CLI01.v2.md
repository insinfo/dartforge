# CLI01 (#54): a configuração de pacotes é achada, lida e usada como no oficial

Segunda versão; a primeira foi revista (CLI01.v1.*) e refeita pela regra. Base 9b6f78022. Diff: `saved/spec/cli01.diff`. Medidas: `saved/spec/cells.py`, `cells2.py`, `r1.jsonl`, `r2.jsonl` (`show.py` imprime a tabela), com 174 combinações contra `dart` e `dart compile js` de 3.6.2 e 3.14.5, `dart analyze` nas que o dizem, e o nosso binário 0fb37c55f.

## 1. Causa

- `PackageConfig::discover` (`crates/elements/src/config.rs`) sobe as pastas do texto do caminho: `main.dart` não tem pasta acima. `app/../free/main.dart` encontra a de `app`.
- `load_text` usa `path.parent()`, que é vazio em `pc.json`, e canoniza essa pasta: atrás de um link, `rootUri` parte do alvo. **Dá outro pacote, sem aviso.**
- `load_lenient_` (`load.rs`) descarta o erro com `unwrap_or_default()`.
- `package_of_file` fica com o `packageUri` de dentro quando os pacotes se aninham. **Dá outro arquivo num import relativo da entrada, e outra versão da linguagem.**
- O leitor aceita o que o oficial recusa, e recusa a marca de ordem de bytes.

## 2. Oficial

`ProcessedOptions._findPackages` e `_createPackagesFromFile` (`pkg/front_end/lib/src/base/processed_options.dart:737-872`); `KernelTarget.getEntryPointUri` (`kernel_target.dart:321`); versão em `source_loader.dart:529-590`; `parsePackageConfigJson`, `SimplePackage.validate`, `TriePackageTree` e `parseLanguageVersion` de `package:package_config` 2.2.0. O analisador: `packages.dart:28` (qualquer erro dá nenhum pacote) e `package_map_resolver.dart:32` (o `packageUri` de dentro).

## 3. Regra

O caminho do programa e o do arquivo são absolutos pelo texto, e os links só são seguidos no que `rootUri` e `packageUri` dão. O arquivo é lido com as regras do pacote oficial. Um erro para a compilação, mesmo sem import de pacote; a análise segue sem pacotes. Um arquivo é do pacote de fora cujo `packageUri` o contém; sem nenhum, do de dentro cuja raiz o contém. `configVersion` 0 e 1 valem só com o SDK anterior ao 3.14.

Não vale para: endereços que não são de arquivo (`http:`), aceitos e sem uso, como no oficial; `.//dep`, em que as duas versões do Dart divergem (fica a resposta da 3.14).

## 4. Lugares

- `config.rs`: `lexical_absolute`, `discover`, `load`, `load_valid`, `package_of_file`, `library_package`, `package_config_json`; `package_list.rs` (novo): o leitor.
- `load.rs`: `packages_of`, `own_version`, a entrada; `address.rs`: `plain_escapes`, tirada de `package_address`.
- Quem para num arquivo com erro: o motor de geração (`build/src/engine.rs`, `cli/src/engine.rs`), com `load_valid`. `detect` (`cli/src/engine.rs`) e `build_stage` (`dev/src/generation.rs`) seguem com `.ok()`: a carga que vem depois diz o erro.
- Entradas sintéticas do SDK nativo: `SdkLayout::without_packages`, ligada em `sdk_sources_layout`, usada pelas quatro.
- Execução JIT: `runtime_package_config` (`cli/src/jit.rs`) publica o mesmo caminho que a carga usa; `isolate_patch.dart` aceita `packageUri` vazio, que dava a raiz do disco.
- Leitores do JSON: `build/src/vm.rs`, `build/src/native_executor.rs`, `macros_host/src/vm.rs`, `lsp/src/project.rs` e `cli/src/test_runner.rs`, pela marca de ordem de bytes; no `lsp`, sem `packageUri` a pasta é a raiz.
- Não mudam: `ngx_generator/src/program.rs`, que porta o leitor do próprio ngx_next, e `dev`, que não observa o arquivo de pacotes (defeito de recarga, com número à parte).

## 5. Previsto

- As 174 combinações iguais ao oficial, fora a versão 3.13 com o SDK 3.6.2, que aceitamos de propósito (D2 de VERSOES-LINGUAGEM).
- Mudam de resultado: programa chamado de dentro de uma subpasta (passa a ter a versão da linguagem do pacote, e `lib/main.dart` passa a ser `package:`), atrás de link, com pacotes aninhados, e arquivo inválido. Nenhum `package_config.json` do repositório é inválido (38 conferidos por script).
- Custo: uma ordenação e duas tabelas por leitura; `package_of_file` faz as mesmas consultas de antes, com o pacote de fora já no índice.

## 6. Mesa

`{outer: lib/, inner: lib/n + lib/}`, entrada `lib/n/lib/main.dart`: o índice de `lib/n/lib` guarda o pacote de `lib`, e a entrada é `package:outer/n/lib/main.dart`; `../value.dart` é `lib/n/value.dart` (1, como o oficial; hoje 2). `rootUri: "dep "`: `%20` antes de `Url::join`, que corta espaços nas pontas. `%64ep`: `plain_escapes` dá `dep` antes da comparação. `65536.0` sem uso: guarda o maior número e não recusa; com uso, a mensagem mostra o texto. `link/main.dart` com a configuração na pasta do alvo: não acha, como o oficial.

## 7. Quatro motivos

- Asserção mudada: nenhuma; dois testes de `jit.rs` passam a partir da pasta temporária canônica, porque o caminho publicado deixou de seguir links.
- Retorno antecipado: `packages_of` só devolve vazio na análise, como o analisador.
- Condição apertada: o que passa a ser recusado é o que os dois SDKs recusam.
- Só serve à issue: a regra é a do pacote oficial, medida por combinação.
