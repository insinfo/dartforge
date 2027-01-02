# Estado de a1737 em 02/01/2027

Bases dos diffs de `incompleto/`:
- `JS307.diff`: `0012f3e4f` (a linha da tabela está em `JS307.linha-PENDENCIAS.txt`)
- `JS246.diff`: `8e8978f1b`; `JS246.resto.diff`: não aplica em commit publicado, refazer à mão
- `UP187-UP191.diff`: `8e8978f1b`
- `ferramentas/`: programas e roteiros; não dependem de base. Os caminhos do disco foram trocados por `/Volumes/DISK`.

## Prontos (aplicam em `8e8978f1b`, na ordem da LISTA)

Nenhum dos três foi compilado em Rust, e nenhum teve revisão de outro modelo.

- **JS405 (#671)**: conjunto e mapa constantes lançam em todo membro que muda. Nos dois perfis.
- **JS406 (#672)**: `first =` e `last =` de lista vazia lançam `StateError`. Nos dois perfis. Depende do JS405 só pela posição das linhas.
- **UP263**: as linhas e as seções UP263 e UP271 de `BUGS-DART-UPSTREAM.md`. Os programas rodaram no dartdevc 3.6.2 e 3.14.5.
- O que foi conferido: os casos 1417 e 1418 são iguais na VM 3.6.2, na 3.14.5 e no dart2js. Os textos dos dois consertos foram postos à mão numa cópia da biblioteca 3.6.2 e no `dart_sdk.js`, e o binário `2aa68f4ab` deu 0 linhas diferentes de `-O1` a `-O4`, com e sem SSA, e em desenvolvimento. Os remendos acham o texto também no 3.14.5. Campos e nomes: 0 pendências.
- Falta: a compilação, a bateria e os casos 1417 e 1418 com o binário que tiver os dois.

## Já no main, com conferência por fazer

- **N447 (#668)**: entrou em `410142ea8`. Rodar 1376, 1393 e 1419 com binário de `8e8978f1b` ou posterior. Não sei se ela cobre o 1376: o texto do erro é o mesmo, mas não olhei a causa nele.
- **FE168 (#644)**: falta o teste `a_type_and_a_name_before_any_token`, a tabela de 1765 combinações e o caso 1398 em todos os alvos, com `e1afee684` ou posterior. Roteiros: `ferramentas/padroes/unit.sh` e `wait.sh`. Os dois estavam na espera e foram cancelados; nada rodou.

## Começados

- **N448**: `corpus/native/34` e `985` não compilam com a biblioteca do 3.14.5. Causa achada lendo o código: desde a N311, o valor de `@Native` só é guardado para o programa, e o 3.14.5 tem um `Native.addressOf` dentro da biblioteca. Defeito da N311, minha. Não reproduzi aqui: a minha rodada foi recusada antes, por faltar `DARTFORGE_ANY_SDK=1`. Não há código, e a issue NÃO foi aberta. Próximo passo: `specs/N448.md`, último parágrafo.
- **JS307 (#423)**: campo de classe genérica como propriedade simples. Código inteiro e debatido, espera a fase de desempenho. Na ponta há conflito em `own_sdk.rs`, `production_levels.tsv` e na tabela. Refazer, medir com a máquina sozinha e rodar o teste `fields_of_generic_classes`. A série de medidas que estava na fila foi cancelada.
- **JS246 (#277)**: teste de tipo de valores de JSON. Espera a JS234. Refazer `module.rs` e `own_sdk.rs` por cima dela. Não medido na forma atual.
- **JS223 (#207)**: só tamanho; há ficha e medida por rodar (`ferramentas/js223/go.sh`), sem diff.
- **UP187 e UP191**: linhas e seções que nunca entraram, embora o caso 1213 cite o UP187. Falta rodar de novo os programas nas duas versões.

## H42 com `--optimize`

A compilação parou com "Failed to rename temporary file" no cache `thinlto` de `tmp-main/tree`. A pasta `thinlto/outliner` foi criada de novo às 02:37, na hora da falha: alguém a apagou enquanto o ligador a usava. Nenhum código do dartforge que li apaga essa pasta, então parece uma limpeza de disco, mas não provei quem foi. Não abri issue. Próximo passo: duas compilações `--optimize` ao mesmo tempo com o mesmo cache, sem limpeza; se falhar, é defeito nosso. Mesmo sem isso, vale decidir se um cache apagado deve derrubar a compilação.

## Resultados com o binário 2aa68f4ab

- `native_classes`: os 6 programas certos nas 8 combinações (-O1 a -O4, com e sem SSA).
- Tabelas H41, H43, H44, H51, H61 e H71 em executável, `--optimize` e JIT: iguais à VM, fora os defeitos anotados da VM (UP257, UP260), os `assert` ligados no executável comum e `hashCode` ao acaso. H42: executável e JIT iguais, `--optimize` não compilou.
- FFI, 155 células: 4 recusadas sem dever. Três são a N447 e uma é a N405 (#565, `.address` numa chamada `isLeaf`), ainda sem código.

## Achados sem issue

- Escritas que nada mudam em `asUnmodifiableView()` de dados tipados lançam em JavaScript, e não na VM nem no dart2js.
- Textos de erro da biblioteca diferentes do dart2js em listas, conjuntos, `~/` e `toInt` (só texto).
- Texto de "Only local variables can be assigned in pattern assignments" e do `NoSuchMethodError` de membros externos (só texto).

## Por começar

#123 (JS193), #197 (JS218), #264 (JS239), #335 (JS262), JS385, N405 (#565); medida do laço de `childNodes`; o caso `Event.target`; continuar as tabelas de JavaScript por fluxo de controle e ordem de avaliação.

## Testes que deixei pedidos

Nenhum. Cancelei a série de medidas da JS307, o teste da FE168 e as duas esperas por binários.

As respostas inteiras dos revisores ficaram só na minha pasta; as fichas trazem o resumo.
