# CLI01 (#54): a configuração de pacotes é achada, lida e usada como no oficial

Terceira versão: a segunda (CLI01.v2.md) foi revista (CLI01.astra63.md) e tinha uma regressão. Base 8e247a9ae. Diff: `saved/spec/cli01.diff`. Medidas: `saved/spec/cells.py`, `cells2.py`, `r1.jsonl`, `r2.jsonl` (`show.py` imprime a tabela), `cells3.py`, `r3.jsonl` (23 combinações de pacotes aninhados, links e `file:`), com 174 combinações contra `dart` e `dart compile js` de 3.6.2 e 3.14.5, `dart analyze` nas que o dizem, e o nosso binário 0fb37c55f.

## 1. Causa

- `PackageConfig::discover` (`crates/elements/src/config.rs`) sobe as pastas do texto do caminho: `main.dart` não tem pasta acima. `app/../free/main.dart` encontra a de `app`.
- `load_text` usa `path.parent()`, que é vazio em `pc.json`, e canoniza essa pasta: atrás de um link, `rootUri` parte do alvo. **Dá outro pacote, sem aviso.**
- `load_lenient_` (`load.rs`) descarta o erro com `unwrap_or_default()`.
- `package_of_file` fica com o `packageUri` de dentro quando os pacotes se aninham. **Dá outro arquivo num import relativo da entrada, e outra versão da linguagem.**
- O leitor aceita o que o oficial recusa, e recusa a marca de ordem de bytes.

## 2. Oficial

`ProcessedOptions._findPackages` e `_createPackagesFromFile` (`pkg/front_end/lib/src/base/processed_options.dart:737-872`); `KernelTarget.getEntryPointUri` (`kernel_target.dart:321`); versão em `source_loader.dart:529-590`; `parsePackageConfigJson`, `SimplePackage.validate`, `TriePackageTree` e `parseLanguageVersion` de `package:package_config` 2.2.0. O analisador: `packages.dart:28` (qualquer erro dá nenhum pacote) e `package_map_resolver.dart:32` (o `packageUri` de dentro).

## 3. Regra

O caminho do programa e o do arquivo são absolutos pelo texto, e os links só são seguidos no que `rootUri` e `packageUri` dão. O arquivo é lido com as regras do pacote oficial. Um erro para a compilação, mesmo sem import de pacote; a análise segue sem pacotes. O programa é do pacote de fora cujo `packageUri` contém o TEXTO do seu caminho; sem nenhum, do de dentro cuja raiz o contém. Um import `package:` é sempre do pacote que o endereço diz, com ou sem `%`. `configVersion` 0 e 1 valem só com o SDK anterior ao 3.12 (a versão do `package_config` no DEPS de cada SDK).

Não vale para: endereços que não são de arquivo (`http:`), aceitos e sem uso, como no oficial; `.//dep`, em que as duas versões do Dart divergem (fica a resposta da 3.14).

## 4. Lugares

- `config.rs`: `lexical_absolute`, `discover`, `load`, `load_valid`, `package_config_json`, `package_folder`; donos pelo texto em `note_entry`, `text_of`, `owner_by_text`, `entry_address`, `address_in` e `library_package`. `package_of_file` volta a ser o do main (o de dentro), porque a análise e quem só tem o caminho canônico dependem dele; `package_list.rs` (novo): o leitor.
- `load.rs`: `packages_of`, `own_version`, `entry_uri`, `named_file_uri` (em `package_target` e `uri_on_disk`); `address.rs`: `plain_escapes`, tirada de `package_address`.
- Quem usa o arquivo fora da carga passa todo a `load_valid`: geração (`build/src/engine.rs`, `cli/src/engine.rs`, `dev/src/generation.rs`, `emit_js/src/lib.rs`), `lsp` (12 lugares), `parity` e `analysis/src/lints/rules17.rs`. Um arquivo recusado não inicia os geradores, e a carga diz o erro.
- Entradas sintéticas do SDK nativo: `SdkLayout::without_packages`, ligada em `sdk_sources_layout`, usada pelas quatro.
- Execução JIT: `runtime_package_config` (`cli/src/jit.rs`) publica o mesmo caminho que a carga usa; `isolate_patch.dart` aceita `packageUri` vazio, que dava a raiz do disco.
- Leitores do JSON: `build/src/vm.rs`, `build/src/native_executor.rs`, `macros_host/src/vm.rs`, `lsp/src/project.rs` e `cli/src/test_runner.rs`, pela marca de ordem de bytes e pelo mesmo cálculo das pastas (`package_folder`); `native_executor.rs` só lê os nomes; no `lsp`, sem `packageUri` a pasta é a raiz.
- Não mudam: `ngx_generator/src/program.rs`, que porta o leitor do próprio ngx_next, e `dev`, que não observa o arquivo de pacotes (defeito de recarga, com número à parte).

## 5. Previsto

- As 174 combinações iguais ao oficial, fora a versão 3.13 com o SDK 3.6.2, que aceitamos de propósito (D2 de VERSOES-LINGUAGEM).
- Mudam de resultado: programa chamado de dentro de uma subpasta (passa a ter a versão da linguagem do pacote, e `lib/main.dart` passa a ser `package:`), atrás de link, com pacotes aninhados, e arquivo inválido. Nenhum `package_config.json` do repositório é inválido (38 conferidos por script).
- Custo: uma ordenação e duas tabelas por leitura; `package_of_file` é o de antes; `owner_by_text` compara os pacotes uma vez por programa e por biblioteca de endereço `file:`, que são poucas.

## 6. Mesa

`{outer: lib/, inner: lib/n + lib/}`, entrada `lib/n/lib/main.dart`: dos textos, `lib` é o de fora, e a entrada é `package:outer/n/lib/main.dart`; `../value.dart` é `lib/n/value.dart` (1, como o oficial; hoje 2). `package:inner/a%20b.dart`: `address_in("inner")` dá `package:inner/a b.dart`; `package:outer/n/lib/a%20b.dart` fica em `outer` (1; hoje 2). `inner` em `../alias/`, link para `lib/n`: a entrada `alias/bin/main.dart` guarda o par (`lib/n`, `alias`), seu texto só está na raiz de `inner`, e ela é `file:` com a versão 3.13 (hoje recusada); `lib/n/lib/main.dart` não tem link e é de `outer`, 3.6. `file:dep`: `file:/dep`, a raiz do disco. `rootUri: "dep "`: `%20` antes de `Url::join`, que corta espaços nas pontas. `%64ep`: `plain_escapes` dá `dep` antes da comparação. `65536.0` sem uso: guarda o maior número e não recusa; com uso, a mensagem mostra o texto. `link/main.dart` com a configuração na pasta do alvo: não acha, como o oficial.

## 7. Quatro motivos

- Asserção mudada: nenhuma; dois testes de `jit.rs` passam a partir da pasta temporária canônica, porque o caminho publicado deixou de seguir links.
- Retorno antecipado: `packages_of` só devolve vazio na análise, como o analisador.
- Condição apertada: o que passa a ser recusado é o que os dois SDKs recusam.
- Só serve à issue: a regra é a do pacote oficial, medida por combinação.

## 8. Discussão

Objeções do revisor da segunda versão e a resposta:

- **Import com `%` mudava de pacote:** procede, era regressão. `named_file_uri` mantém o pacote do endereço; com teste.
- **Um link fazia dois `packageUri` parecerem aninhados:** procede. O dono é pelo texto, e o caminho canônico só serve para ler; com teste.
- **`file:dep` recusado por partir da pasta do arquivo:** procede; é a raiz do disco nos dois SDKs; com teste.
- **Arquivo inválido com respostas diferentes na análise, e geração antes do erro:** procede; todos usam `load_valid`.
- **JIT recusava um caminho que a carga aceita:** procede; `lexical_absolute` vem antes de `metadata`.
- **Limite do `configVersion`:** procede; é 3.12, e não 3.14; com teste nos dois lados.
- **Trabalho a mais:** os prefixos de `without_conflicts` são textos curtos, uma vez por leitura, e a leitura fica guardada. Sem medida, porque nada se compila antes do main.

Fora desta regra: `dev` e `serve` não observam o arquivo de pacotes (CLI12).

Diferença que fica: se o texto do programa não está em pacote nenhum e o caminho canônico está (programa pelo caminho físico e `--packages` por um link), vale o canônico; no oficial, o programa não tem pacote. Um import relativo com `..` de um programa atrás de um link parte da pasta canônica, como no main.

## 9. Estado

Nada foi compilado nem rodado: os resultados desta ficha são os do oficial e do binário 0fb37c55f; os do diff são previstos. A conferir depois do main: `cargo test -p dartforge_elements --test package_config`, os testes de `cli`, `build`, `macros_host` e `lsp`, e as três tabelas.
