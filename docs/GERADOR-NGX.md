# O gerador do ngx_next — modelo, conferência e o que falta

Este documento é o que se tem de saber antes de mexer em
`crates/ngx_generator`. O crate lê os fontes Dart de um pacote do
[ngx_next](https://github.com/insinfo/ngx_next) e gera o `.ngx.dart` de cada
biblioteca, **byte a byte igual** ao do `ngx build`. Para as bibliotecas no
dialeto do AngularDart, gera também o `.template.dart`. É a segunda etapa do item
NG11 de `docs/PENDENCIAS.md`.

Oráculo: o `ngx build` do commit `afa0013` do ngx_next (rodada 15; até a rodada 14, `ff6d761`; até a
rodada 11, `ac3c952`). Tudo o que entrar no ngx_next depois disso fica de fora até o oráculo ser
atualizado.

## 1. Regras

1. **Nunca adivinhar.** Uma biblioteca que usa algo não coberto é recusada, com
   o nome da forma, o arquivo, a linha e a coluna. Saída quase certa compila e
   faz outra coisa.
2. **Erro do oficial também é recusa.** O crate confere os mesmos erros que
   impediriam a geração, mas não repete as mensagens do oficial ao usuário: quem
   as publica é o `ngx build`.
3. **Três contagens, nunca duas.** Igual, diferente e recusada são relatadas em
   separado. Recusada não conta como acerto.

## 2. Arquitetura

```
.dart_tool/package_config.json ──► program (bibliotecas, exports, nomes)
                                      │
scanner (port do scanner do ngx) ─────┤
                                      ▼
                metadata (componentes, diretivas, pipes, injetáveis)
                                      │
template: ml ──► i18n ──► transform ──► ast
                                      │
codegen: view, host, styles, i18n ────┤
                                      ▼
                            emit (o texto do .ngx.dart)
```

| Módulo | O que faz |
| --- | --- |
| `scanner` | Declarações e anotações, sem analisar corpos |
| `program` | Resolve URIs, exports e nomes entre bibliotecas |
| `metadata` | Lê as anotações e monta o que cada classe declara |
| `host_directives` | Resolve `hostDirectives`: ordem, inputs e outputs expostos, conflitos |
| `template` | HTML, blocos de controle, mensagens ICU e metadados de i18n |
| `template::dialect`, `compat` | O que muda no dialeto do AngularDart: espaço em branco, `<template>`, provedores e tipos do DOM |
| `expr` | Expressões de template |
| `codegen` | Classes de visão, ligações do host, consultas e folhas de estilo |
| `deferred` | Imports que só um `@defer` usa |
| `emit` | Escopo do componente e o texto da biblioteca |
| `source_names` | Os nomes que o código gerado copia de outra biblioteca: transformações, localizadores, tokens e tipos herdados |
| `constants` | Strings e listas constantes dos metadados: nomes, concatenações, interpolações, spreads, de qualquer biblioteca |
| `member_types` | O tipo declarado do que um template lê, quando muda o código gerado (ligação nos dois sentidos, método passado sem chamar) |
| `certain_types` | O mesmo, mas só quando as declarações dão certeza: é o que sustenta o `NGX2339` |
| `extended_diagnostics`, `codegen::checks` | Os avisos do oficial (`NG8xxx`) e as opções que os controlam |
| `codegen::locations` | Onde um ponto do template está no arquivo, em unidades UTF-16, também dentro de um literal com escapes |
| `initializer_checks` | Onde `input()`, `output()`, `model()` e as consultas por signal podem ser chamados |
| `paths` | Caminhos como URIs `file:`, também no Windows |
| `codegen::style_resources`, `codegen::node_modules` | Os arquivos que os `url()` e `@import` de uma folha nomeiam, também em `node_modules` |
| `css` | Port do processador de CSS do esbuild 0.28.2, pelo port do ngx_next: lê, converte para os navegadores do projeto, junta os `@import`, minifica e escreve, com os mapas de fontes quando pedidos |
| `project` | O `ngx.json` com as configurações de `-c` aplicadas, e as opções `optimization` e `sourceMap` |
| `codegen::lowering` | O filtro que acha as folhas que os navegadores do projeto podem obrigar a converter. As outras não passam pelo `css` |
| `media` | As cópias em `web/media` dos arquivos que os estilos citam |
| `browserslist` | Port do browserslist 4.29.6: acha a configuração do projeto e diz a versão mais antiga de cada navegador |
| `incremental` | Regenera só o que uma mudança afeta (seção 4) |
| `cache`, `fingerprint` | O que um processo deixa em disco para o próximo, e quando um arquivo é o mesmo (seção 4) |
| `global_styles` | As folhas globais de `web/` (`.scss`, `.sass`, `.less`) compiladas para o `.css` ao lado (seção 3, "Folhas globais") |
| `template_maps` | Os mapas de template em `.dart_tool/ngx/template_maps`: marcas, impressão digital e formato `NGXM` (seção 3, "Mapas de template") |
| `command` | A linha de comando e o processo residente (seção 5) |

### Por que o scanner foi portado

O compilador do ngx tem um scanner próprio, pequeno, que pula os corpos. O crate
porta esse scanner em vez de usar o `frontend`: a saída copia trechos do fonte
(tipos, argumentos de provedores) e depende do que o scanner oficial aceita e
ignora. Com outro analisador, cada diferença de tolerância seria uma diferença
de saída.

## 3. Conferência

`ngx_compare` gera em memória e compara com os `.ngx.dart` e `.template.dart` que
o `ngx build` deixou no disco:

```
cargo run -p dartforge-ngx-generator --bin ngx_compare -- <pacote>...
```

| Opção | Efeito |
| --- | --- |
| `--all` | lista também as iguais |
| `--summary` | só os totais e os motivos de recusa |
| `--warnings` | lista também os avisos das bibliotecas geradas |
| `--sass` | compila Sass, que por padrão é recusado (veja a cobertura) |
| `--maps` | confere também o mapa de template de cada biblioteca (`.dart_tool/ngx/template_maps`) |
| `-c NOME[,NOME]` | aplica as configurações do `ngx.json`, como o `ngx build -c` |
| `--filter TEXTO` | só os fontes cujo caminho contém o texto |
| `--time N` | mede a geração do pacote inteiro, melhor de N |
| `--jobs N` | threads da medição |

O código de saída é 0 quando nada difere, 1 quando algo difere e 2 em erro de
uso ou de configuração.

`tests/probe` é um pacote pequeno com uma biblioteca por forma e a saída do
oficial ao lado. Para refazer a saída, rode `ngx build --no-cache` numa cópia
dele. As bibliotecas `refused_*` não têm saída: o teste confere o motivo da
recusa. `tests/warnings.json` tem os avisos que o oficial imprime para as sondas, e
`tests/source_locations.ngx.dart`, a saída da sonda desse nome com
`enableTemplateSourceLocations`. `tests/configured/production` e `tests/configured/development`
têm a saída do oficial com `-c production` e `-c development` onde ela não é a das
sondas sem configuração.

### Placar

Conferido contra o `ngx build --no-cache` do oráculo acima. Nenhuma biblioteca
difere.

Rodada 15 (`afa0013`), com `ngx_compare --sass --maps`, que confere também o mapa de
template de cada biblioteca, byte a byte, e com cada corpus nos modos em que foi gerado
(sem configuração, `-c production`, `-c development`): 36.976 bibliotecas iguais, com o
mapa igual, 0 diferentes e 7.270 recusadas, todas por erro do oficial (as do Sass sem
`--sass` deixam de existir com a opção). Por grupo:

| Corpus (rodada 15, com mapas) | Iguais | Diferentes | Recusadas |
| --- | ---: | ---: | ---: |
| ngx_next (a raiz, com as fixtures de `test/`) | 220 | 0 | 0 |
| `e2e/apps` (extras, forms, router, showcase) | 25 | 0 | 0 |
| Sondas, nas 9 variantes (`errors`, `locations`, `web`, `crlf`, `crlf_option`, `prod`, `deve`, `eager`) | 850 | 0 | 14 |
| `cases4`–`cases11*`, nos três modos | 28.612 | 0 | 7.244 |
| Apps sintéticos (20, 100, 1.000; CSS, SCSS, Less), nos três modos | 6.912 | 0 | 0 |
| Less e mapas de Sass (`less_*`, `sassmaps*`) | 165 | 0 | 12 |
| Aplicações (`app_*`, `lib_*`) e outros | 192 | 0 | 0 |

| Corpus | Iguais | Diferentes | Recusadas |
| --- | ---: | ---: | ---: |
| ngx_next (a raiz do repositório) | 200 | 0 | 0 |
| `e2e/apps` (extras, forms, router, showcase) | 16 | 0 | 9 |
| `test/compiler/e2e/fixture*` e `test/devtools/fixture` | 20 | 0 | 0 |
| App sintético, 1.000 componentes | 1.003 | 0 | 0 |
| App sintético, 100 componentes | 103 | 0 | 0 |
| App sintético, 20 componentes | 23 | 0 | 0 |
| App sintético, 20 componentes com CSS | 23 | 0 | 0 |
| App sintético, 20 componentes com SCSS | 3 | 0 | 20 |
| Sondas (`tests/probe`) | 93 | 0 | 3 |

Além do que está no repositório, outros conjuntos escritos para procurar diferenças
foram comparados uma vez com o oráculo:

| Conjunto | Iguais | Diferentes | Erro nos dois | Só o crate recusa |
| --- | ---: | ---: | ---: | ---: |
| Pacotes que os testes do ngx_next montam (175) | 162 | 0 | 79 | 1 |
| Templates escritos à mão (`cases4`) | 813 | 0 | 613 | 0 |
| Bibliotecas pseudoaleatórias: tipos, membros, literais e saídas | 337 | 0 | 364 | 0 |
| Bibliotecas pseudoaleatórias: nomes, constantes, genéricos e AngularDart | 502 | 0 | 400 | 0 |
| Bibliotecas pseudoaleatórias: inputs, seletores, consultas e eventos do AngularDart | 856 | 0 | 44 | 0 |
| Bibliotecas pseudoaleatórias: membros herdados, `transform`, erros do host e `@Service` | 530 | 0 | 993 | 0 |
| Folhas pseudoaleatórias que citam arquivos, num pacote com `web` | 1.500 | 0 | 0 | 0 |
| Folhas pseudoaleatórias que citam arquivos, num pacote sem `web` | 1.500 | 0 | 0 | 0 |
| Folhas pseudoaleatórias para o processador de CSS (aninhamento, cores, gradientes, prefixos, `@import` com condições, URLs `data:`, comentários legais, erros de sintaxe), em 5 pacotes: sem configuração, `package.json`, `.browserslistrc` com navegadores antigos, `"browserslist": []` e as consultas padrão do browserslist | 3.500 | 0 | 0 | 0 |

Os mesmos conjuntos (a raiz do ngx_next, as `e2e/apps`, as fixtures, os apps
sintéticos, as sondas e os conjuntos pseudoaleatórios) também foram gerados pelo
oráculo com `-c production` e com `-c development`, e comparados com `ngx_compare -c`:
nenhuma biblioteca difere nas duas configurações, e as contagens são as da tabela. A
única recusa a mais é uma folha com comentário sem fim, que só é erro quando passa pelo
processador, e é erro nos dois.

Nas bibliotecas sem erro os avisos também são os mesmos, inclusive os do processador
de CSS. A única recusa a mais é um fonte Dart com erro de sintaxe. Depois de um erro nos metadados de uma classe
o crate para naquela biblioteca, e o oficial continua e pode listar outros erros.

Com `--sass`, as 29 recusas do corpus também ficam iguais, mas a seção seguinte
explica por que a opção não é o padrão.

O `ngx build` escreve o arquivo mesmo quando relata erro, e por isso a comparação
de arquivos não mostra um erro que o crate deixe passar. `tests/rejected.json`
cobre isso: são 568 templates e bibliotecas que o oficial rejeita, 65 deles no
dialeto do AngularDart, e o teste exige que todos sejam recusados. Para o
`NGX0003` e o `NGX2339`, exige também os mesmos erros, com o mesmo texto e na mesma
posição. O mesmo vale para os erros do host e de `@Service` que têm código.

O contrário é raro, mas existe: o crate recusa `@defer (on )`, um template com o
caractere NUL e alguns fontes Dart com erro de sintaxe, que o oficial aceita.

### Cobertura

Cobertos: interpolação; ligações de propriedade, atributo, classe e estilo;
eventos e ligação nos dois sentidos; componentes filhos, inputs e outputs;
`@if`, `@for`, `@switch`, `@let`, `@defer` e `@boundary`; pipes; diretivas e
diretivas estruturais; projeção; consultas por anotação e por signal; injeção e
injetáveis, com o registro dos que só uma lista de provedores cita;
`hostDirectives`, `readInput` e `readOutput`, e transformações de input;
ligações do host; animações; estilos CSS com encapsulamento; i18n e
ICU, sem traduções aplicadas; formulários e roteador, que não têm nada próprio no
gerador.

O dialeto do AngularDart também está coberto: `<template>` e as regras de espaço
em branco, argumentos nomeados, `$pipe`, `exports`, membros estáticos, métodos
passados sem chamar, ordem dos inputs e da destruição, `Visibility`, consultas
com tipo do DOM, provedores e `Module`, `ComponentLoader` e `@GenerateInjector`.
Uma biblioteca pode misturar os dois dialetos: quem decide é a anotação de cada
classe.

Recusados, por ordem de impacto no corpus:

| Forma | Bibliotecas recusadas |
| --- | ---: |
| Arquivo de estilo Sass ou Less | 23 |
| Estilo embutido em linguagem diferente de CSS | 6 |
| `@content`, bloco dentro de ICU | só nas sondas |

As sondas não entram nesta tabela.

As folhas CSS passam pelo port do processador do esbuild (`css`), como no oficial:
regras aninhadas, cores e gradientes novos e propriedades com prefixo são escritos
para os navegadores do projeto; o `@import` de um arquivo do projeto, de um pacote
npm ou de uma URL `data:` é embutido, com as condições (`layer`, `supports`, mídia);
os comentários legais (`/*!`) seguem a regra do esbuild. Com `optimization`, cada folha
é minificada como no `esbuild --minify`; com `sourceMap`, a folha leva o seu mapa no
fim, num comentário com uma URL `data:` em base64, como no oficial (o CLI liga um
arquivo). O port passa nos testes que o ngx_next tirou do esbuild (`tests/css`): os
1.307 casos de `css_parser_test.go`, minificados ou não, os 311 de conversão, as 16
folhas de conversão nos dois modos e três conjuntos de navegadores, com os mapas, as
80 junções de `@import`, com os mapas, e as 20 de minificação.

Com `--sass` e `sourceMap`, a folha Sass leva o mapa do Dart Sass composto pelo
esbuild, como no `ngx build` (seção "Mapas das folhas Sass"). Recusado ainda: um
`sourceMappingURL` de folha CSS que não é um caminho relativo, um `file:` ou uma URL
`data:` (com `?`, `#` ou `%`).

Um `url()` comum é coberto: o arquivo é copiado para `web/media` com o nome que o
oficial dá, ou entra na folha como `data:` quando o pacote não tem `web`.

### Opções do `ngx.json`

| Opção | Neste gerador |
| --- | --- |
| `strictUnclaimedEventNames` | respeitada |
| `extendedDiagnostics` | respeitada: `warning` avisa, `error` recusa a biblioteca e `suppress` desliga a verificação |
| `enableTemplateSourceLocations` | respeitada |
| `i18nNormalizeLineEndingsInICUs` | respeitada |
| `configurations` | aplicadas na ordem com `-c`, como no `ngx build -c`; `production` e `development` existem sempre, a não ser que o `ngx.json` as redefina |
| `optimization` | respeitada: `true` ou `{"styles": true}` minifica as folhas dos componentes |
| `sourceMap` | respeitada: `true` ou `{"styles": true}` põe o mapa na folha; `hidden`, `vendor` e `sourcesContent` como no oficial |
| `browserslist` | respeitada, como a configuração do browserslist do projeto (`.browserslistrc`, `browserslist`, `package.json` e as variáveis `BROWSERSLIST*`); sem nenhuma, os navegadores do Angular 22 |
| `defaultChangeDetection` | respeitada: como no Angular 22, um componente do ngx_next sem `changeDetection` gera `onPush: true`; com `eager`, não gera; `ChangeDetectionStrategy.eager` explícito não gera, e os componentes do dialeto AngularDart nunca geram; outro valor é o erro do oficial |
| `stylePreprocessorOptions` | `includePaths` respeitado (Less; uma folha Sass com eles é recusada); com `sass`, recusado |
| `browser` e as opções da saída de aplicação | o código gerado as segue: sem `-c`, a configuração é `defaultConfiguration` (senão `production`, que agora tem `outputHashing: all`; `development` tem `extractLicenses: false`); os `url()` das folhas usam `deployUrl`, `outputPath.media` e o nome sem hash com `outputHashing` `none` ou `bundles`; as opções são validadas como no `normalizeApplicationOptions` (mesmos erros, antes de gerar; desde `afa0013`, `serviceWorker`, `localize`, `security.autoCsp` e `"compiler": "dart2wasm"` são aceitos, com os erros de valor do oficial). O que vem depois do código gerado (dart2js e `dist/`) é do CLI do ngx_next: o comando gera os `.ngx.dart` e diz `unsupported:` com a razão. `--codegen-only` faz como o oficial (sem a configuração padrão) |

Uma opção recusada aqui impede a geração do pacote inteiro, com a mensagem
`ngx.json: ...`.

### Avisos

Os avisos são os do oficial: mesmo código, mesma posição, mesmo texto e mesma
ordem dentro da biblioteca. São os diagnósticos estendidos (`NG8011`, `NG8021`,
`NG8101` a `NG8119`), `NG8017`, do dialeto do AngularDart, e `NGX0006`, a anotação
em algo que não é classe. Uma biblioteca que não gera nada também pode ter avisos. `NG8102` e `NG8107`
existem só como nome de opção, aqui e no oficial: dependem dos tipos, que o
gerador não tem. Uma biblioteca recusada mostra só os erros.

Eles vão para a stderr. O protocolo residente não os envia, porque o `dfdev/1` só
tem diagnósticos de severidade `error`; se os avisos passarem a ser enviados, é o
protocolo que precisa mudar primeiro. Quem usa a API os lê em `Update::warnings`.

### Membros que o código gerado não pode ler

| Código | O que é |
| --- | --- |
| `NGX0003` | membro privado usado num template, no host ou numa anotação: o código gerado fica em outra biblioteca |
| `NGX2339` | membro que não existe no tipo de quem é lido |
| `NG1010`, `NG2012`, `NGX0002` | entradas inválidas de `directiveTypes` |
| `NG1006`, `NG1010`, `NG2028` | `@Service` com outra anotação do Angular, com `autoProvided` que não é literal ou com construtor que recebe parâmetros |

Um erro do host aponta para a expressão em `host:` ou para a anotação, e não para a
classe. A exceção é o que vem de uma superclasse de outra biblioteca.

O `NGX2339` segue a regra do oficial: só acusa quando as declarações dão certeza.
Ficam sem diagnóstico, nos dois compiladores, a leitura de algo `dynamic`, de
inferência que só o Dart faz, de classe com supertipo desconhecido ou com
`noSuchMethod`, de biblioteca trocada por import condicional e de nome que uma
extensão alcançável declara. Esses casos quem acusa é o compilador Dart, sobre o
código gerado.

### Sass

O Sass fica de fora por padrão. O do ngx_next é port do Dart Sass 1.108.2, e o
`dartforge-sass` só tem um modo parcial para essa versão
(`DartSassVersion::V1_108_2`). Duas medidas, contra o port do ngx_next:

| Folhas | Total | De acordo | Saída diferente | Aceita sem dever | Só este rejeita |
| --- | ---: | ---: | ---: | ---: | ---: |
| Trechos escritos na primeira busca | 113 | 113 | 0 | 0 | 0 |
| Trechos escritos na segunda busca | 158 | 147 | 7 | 0 | 4 |
| Folhas de entrada do sass-spec | 14.243 | 13.495 | 192 | 117 | 436 |

"De acordo" é CSS igual byte a byte ou erro nos dois. Nenhuma folha causa pânico.
Outras 3 derrubam o port do ngx_next e não contam em nenhuma coluna. Antes das correções, 12.716 folhas do sass-spec estavam de acordo.

A primeira busca não bastava para ligar o padrão: ela acertou tudo, e o sass-spec
ainda achou código comum que saía errado. O que falta, do mais ao menos provável
numa aplicação:

* `meta.load-css` com `$with` ou dentro de uma regra; `@import` de uma folha que usa
  `@use`/`@forward`, quando aninhado, configurado ou com `@extend`.
* `&` no nível de cima e em `@at-root`, recusado aqui.
* A sintaxe indentada (`.sass`) com expressões em várias linhas e `;`. É o maior
  grupo: cerca de um terço do que falta.
* `@extend`: a ordem dos seletores em ciclos, em `@import` de módulos e na
  unificação de `+` e `~`; seletores com combinadores repetidos, que o 1.108.2
  descarta.
* Escapes em identificadores, o maior code point e `\0`.
* Espaços e comentários em lugares que o 1.108.2 passou a aceitar.
* `meta.get-mixin`, `meta.apply`, `meta.get-module`, `meta.css` e `meta.load`.
* Erros que faltam: membros em conflito no `@forward`, nome global chamado pelo
  módulo (`map.map-get`), argumento com nome errado nas funções embutidas, arquivo
  ambíguo no `@use`, unidades incompatíveis nos cálculos.
* CSS puro carregado por `@use`: aninhamento, `if()` e `@function`.
* `url()` numa folha de outro diretório, que o oficial reescreve e o crate recusa.

#### Mapas das folhas Sass

Com `sourceMap` (por exemplo `-c development`), o oficial compila a folha com
`sourceMap: true`, converte o `SingleMapping` do Dart Sass num mapa de entrada do
esbuild (fontes = URLs `file:` das folhas, conteúdo = texto carregado passado por
`joinRebasedUrls`, sem nomes) e o esbuild compõe o mapa final. O crate faz o mesmo:
`dartforge_sass::from_path_with_source_map` devolve o CSS de `CompileResult.css` e o
`SingleMapping` (o `SourceMapBuffer` do Dart Sass já portado no crate), e
`codegen/sass.rs` o converte para o mapa de entrada que o port do esbuild já compunha
para o Less. Duas correções no `dartforge-sass`, que só mudam o mapa: o valor padrão
de um parâmetro de mixin ou função passa a ter o nó da variável que ele lê
(`argument.defaultValue.andThen(_expressionNode)`), e a variável lida por um módulo
que a recebe de `@forward` passa a ter o nó da declaração original (`_memberMap`).

Recusados, com mensagem: folha carregada por um link simbólico (o oficial usa o
caminho, não o alvo, na URL) e folha com `\r` sozinho (o `SourceFile` do Dart conta
como fim de linha). Continua valendo o que a seção acima diz do CSS: o mapa só é igual
quando o CSS é.

Conferido contra o oficial (`ff6d761`, `-c development`, `--sass`):
`synth_20_scss_deve` (23 bibliotecas), dois pacotes de 32 componentes com aninhamento,
`@use`/`@forward`/`@import`, `with`, mixins com `@content` e `using`, funções,
`@extend`, `@media`/`@supports`/`@at-root`, `@each`/`@for`/`@while`, interpolação,
comentários, propriedades aninhadas, `calc`, Unicode fora do BMP, CRLF e sintaxe
indentada, um deles com `inlineStyleLanguage: scss`, e um terceiro pacote de 22
componentes com variáveis que atravessam parâmetros, módulos configurados, `@each`,
`@for`, sombras e `!global`: todos iguais byte a byte.

Com `--sass`, as 29 recusas do corpus ficam iguais. Quem quiser medir usa
`Compiler::allow_sass`, `incremental::Options::allow_sass` ou `ngx_compare --sass`.

### Tempo e memória

Contra o `ngx build` do oráculo, compilado com AOT. É o processo inteiro, medido
de fora: mediana de 7 execuções intercaladas, com o pico de memória residente do
`/usr/bin/time -l`. Mac mini M, 16 GB, com a fila de trabalhos pesados reservada.
"Crate" é o padrão (uma thread por processador); entre parênteses, `--threads 1`.

| Cenário | App | Crate | `ngx build` | Memória do crate | Memória do oficial |
| --- | --- | ---: | ---: | ---: | ---: |
| A frio | 20 | 18 ms (18) | 59 ms | 21 MB (14) | 64 MB |
| A frio | 100 | 33 ms (44) | 138 ms | 33 MB (20) | 73 MB |
| A frio | 1.000 | 179 ms (327) | 1.005 ms | 110 MB (98) | 167 MB |
| Sem mudanças | 20 | 4,5 ms (4,3) | 16 ms | 3 MB (3) | 26 MB |
| Sem mudanças | 100 | 5,2 ms (4,6) | 18 ms | 3 MB (3) | 28 MB |
| Sem mudanças | 1.000 | 7,7 ms (8,3) | 39 ms | 4 MB (4) | 36 MB |
| Um template, processo novo | 20 | 12 ms (12) | 39 ms | 13 MB (13) | 40 MB |
| Um template, processo novo | 100 | 13 ms (12) | 41 ms | 13 MB (13) | 40 MB |
| Um template, processo novo | 1.000 | 18 ms (19) | 62 ms | 17 MB (17) | 49 MB |
| Um fonte Dart, processo novo | 20 | 10 ms (10) | 29 ms | 12 MB (12) | 39 MB |
| Um fonte Dart, processo novo | 100 | 11 ms (10) | 32 ms | 12 MB (12) | 40 MB |
| Um fonte Dart, processo novo | 1.000 | 16 ms (17) | 52 ms | 16 MB (16) | 45 MB |
| Partida do residente, sem mudanças | 20 | 14 ms | 23 ms | 6 MB | 26 MB |
| Partida do residente, sem mudanças | 100 | 16 ms | 26 ms | 7 MB | 28 MB |
| Partida do residente, sem mudanças | 1.000 | 18 ms | 46 ms | 12 MB | 36 MB |
| Um template, residente | 20 | 3,9 ms | 8 ms | 13 MB | 65 MB |
| Um template, residente | 100 | 3,8 ms | 10 ms | 13 MB | 66 MB |
| Um template, residente | 1.000 | 4,4 ms | 24 ms | 19 MB | 90 MB |
| Folhas para o processador de CSS, a frio (700 componentes, navegadores antigos) | 700 | 139 ms | 1.089 ms | 51 MB | 74 MB |
| Folhas para o processador de CSS, a frio (700 componentes, Angular 22) | 700 | 133 ms | 552 ms | 41 MB | 73 MB |
| Folhas que citam arquivos, a frio (1.500 componentes, com `web`) | 1.500 | 528 ms | 1.029 ms | 86 MB | 95 MB |

No residente, o tempo do oficial é o que o `ngx watch` informa, sem os 50 ms que ele
espera por outras mudanças. Uma edição de template no residente custa 0,7 ms (app de
100) e 0,8 ms (app de 1.000) entre o pedido e a resposta quando as edições vêm uma
atrás da outra. Com 150 ms de pausa entre elas, sobe para 3,7 e 5,4 ms: não é o
gerador, é o processador que baixa a frequência parado (um laço aritmético fixo vai de
0,4 para 1,5 ms depois da mesma pausa). O oficial sente o mesmo. O cache não é gravado
a cada edição: só depois da primeira resposta e ao encerrar.

A segunda execução custa mais que as seguintes (22 ms no app de 1.000, contra 38 ms do
oficial): os arquivos que a primeira acabou de gravar são conferidos pelo conteúdo. Com
`--no-cache`, um processo sem nada a fazer custa o mesmo que a frio.

Com `-c production` (folhas minificadas) e `-c development` (folhas com o mapa), nos
dois lados, com as mesmas medidas:

| Cenário | App | Crate, produção | `ngx build`, produção | Crate, desenvolvimento | `ngx build`, desenvolvimento |
| --- | --- | ---: | ---: | ---: | ---: |
| A frio | 20 | 18 ms / 21 MB | 54 ms / 64 MB | 18 ms / 21 MB | 55 ms / 64 MB |
| A frio | 100 | 33 ms / 33 MB | 134 ms / 73 MB | 33 ms / 34 MB | 140 ms / 73 MB |
| A frio | 1.000 | 194 ms / 111 MB | 1.026 ms / 166 MB | 186 ms / 112 MB | 1.078 ms / 167 MB |
| Sem mudanças | 1.000 | 8,2 ms / 4 MB | 40 ms / 36 MB | 8,0 ms / 4 MB | 39 ms / 36 MB |
| Um template, processo novo | 1.000 | 19 ms / 18 MB | 56 ms / 49 MB | 19 ms / 18 MB | 56 ms / 49 MB |
| Um fonte Dart, processo novo | 1.000 | 17 ms / 17 MB | 54 ms / 46 MB | 17 ms / 17 MB | 53 ms / 45 MB |
| Partida do residente, sem mudanças | 1.000 | 23 ms / 12 MB | 47 ms / 36 MB | 21 ms / 13 MB | 49 ms / 36 MB |
| Um template, residente | 1.000 | 5,2 ms / 20 MB | 27 ms / 90 MB | 5,7 ms / 20 MB | 28 ms / 91 MB |
| Folhas para o CSS, navegadores antigos (700 componentes) | 700 | 137 ms / 51 MB | 663 ms / 73 MB | 152 ms / 60 MB | 1.165 ms / 84 MB |
| Folhas para o CSS, Angular 22 (700 componentes) | 700 | 136 ms / 40 MB | 474 ms / 72 MB | 141 ms / 42 MB | 597 ms / 74 MB |
| Folhas que citam arquivos, com `web` (1.500 componentes) | 1.500 | 516 ms / 86 MB | 1.046 ms / 95 MB | 522 ms / 87 MB | 1.129 ms / 97 MB |

Os apps de 20 e de 100 componentes ficam na mesma proporção.

### Browserslist

O módulo `browserslist` é port do port do ngx_next (browserslist 4.29.6, com os dados
do caniuse-lite 1.0.30001835 e do baseline-browser-mapping 2.11.45). As consultas
que dependem de dados que o ngx_next não tem são erro nos dois (Node.js, Electron,
uso por país, `extends`). `cover N% in my stats` desempata versões com o mesmo uso
pela ordem do `browserslist-stats.json`, como o `jsonDecode` do Dart a guarda (uma
chave repetida fica no primeiro lugar com o último valor; `null` conta como 0 e para a
soma). Por isso o arquivo é lido por `browserslist/json.rs`, e não pelo `serde_json`,
que ordena as chaves. Recusados, com mensagem: inteiros acima de 2^53 no arquivo, ou
inteiros que somam 2^53 ou mais (o `int` do Dart é exato, o `f64` não), e chaves com
meio par substituto (`\uD800` sozinho), que uma `String` do Rust não guarda. Conferido
contra o oficial com 300 arquivos aleatórios, com empates, repetições, `null`, `-0.0` e
`1e400`, e 8 consultas cada: as 2.400 respostas iguais.
`tests/browserslist/queries.json` tem o que o oficial responde a 230 consultas.

Os navegadores são lidos a cada processo, porque `last 2 years` e `baseline widely
available` dependem da data e as variáveis do ambiente podem mudar. Eles entram na
chave do cache. Os avisos do oficial (navegador sem módulos ES, navegador fora dos do
Angular 22) vão para a stderr como `warning: ...`, também quando nada mudou.

### Less

O crate compila Less como o `ngx build` (ngx_next `99304e5`, mesmo compilador de
`ac3c952`): `src/less/` é port do port do less.js 4.9.1 que o ngx_next tem em
`lib/src/third_party/less`, módulo por módulo (parser, árvore, avaliação, visitantes,
funções, gerenciador de arquivos, mapas), com a saída igual byte a byte: CSS, mapas e
erros com as mesmas posições e textos. Os nós ficam numa arena (`tree.rs`), em blocos
pequenos; os deslocamentos são de bytes e viram unidades UTF-16 só na posição dos erros
e nas colunas dos mapas, como no Dart.

A referência é a suíte do less.js que o ngx_next usa (`test/third_party/less`):
`src/less/suite.rs` roda os mesmos casos sobre a mesma fixture
(`tests/less/test_data.json`) e passa os mesmos 251; os 31 que o ngx_next pula ficam
pulados com a mesma razão (plugins e JavaScript embutido, que nenhum dos dois executa,
e o import por HTTP).

A integração (`codegen/less.rs`) segue `_compileLess` e `less_files.dart`: `styleUrl`
com `.less`, `styles`/`<style>` com `inlineStyleLanguage` `less`, `@import` de um
`.less` numa folha CSS, e o `.css` ausente com um `.less` ao lado (ordem `.scss`,
`.sass`, `.less`). Os imports são procurados pelo gerenciador do Less (relativo, os
`includePaths` de `stylePreprocessorOptions`, `node_modules` pela condição `less` do
`exports`, o diretório do pacote) e depois como `package:`. Todo arquivo procurado,
achado ou não, entra nos recursos da biblioteca: o cache e a regeneração incremental
refazem o componente quando um import muda ou aparece. `rewriteUrls` é `all`; com
mapas (`sourceMap`), o mapa do Less entra como mapa de entrada do esbuild. O erro do
Less sai no arquivo e na linha/coluna que o oficial dá. `stylePreprocessorOptions`
passa a ser aceito com `includePaths`; com `sass` continua recusado, e uma folha Sass
com `includePaths` é recusada pelo nome.

O que o port não faz é recusado pelo nome, nunca compilado diferente: `replace()` com
expressão regular que o crate `regex` não reproduz (look-around, referência para trás,
flags `m` e `u`, captura dentro de grupo repetido) e avaliação aninhada além de 2.500
níveis (onde o oficial pode estourar a pilha). A avaliação roda numa thread com pilha
de 256 MB (reservada, não usada).

Conferência (oráculo: `ngx.exe` de `ac3c952`), sem configuração, `-c production` e
`-c development`: um app com o Bootstrap 3.4.1 inteiro (`bootstrap.less` e
`theme.less`), mixins do Bootstrap numa folha própria, `@import` de `node_modules`
(condição `less`), de `includePaths` e de `package:`, o `.css` ausente com o `.less` ao
lado, uma folha CSS que importa um `.less`, e erros (variável indefinida, entrada não
reconhecida num import); estilos embutidos com `inlineStyleLanguage` `less`, também
com erro; e `synth_20/100/1000` com uma folha Less por componente. Saída idêntica em
tudo (1.131 bibliotecas idênticas por modo, 0 diferentes, e as 3 com erro nos dois); os erros saem no mesmo arquivo, linha
e coluna, com o mesmo texto.

Tempo e pico de memória (`/usr/bin/time -l`, mediana de 5; início residente, de 21),
contra o `ngx build`/`ngx watch` oficial, com a trava do `heavy.sh`:

| Cenário | Sem config. (nativo / oficial) | production | development |
| --- | --- | --- | --- |
| less_app a frio | 83 ms 48 MB / 132 ms 87 MB | 85 ms 51 MB / 110 ms 78 MB | 91 ms 50 MB / 138 ms 89 MB |
| less_app sem mudança | 4,8 ms 3 MB / 16 ms 26 MB | 4,8 ms / 15 ms | 4,7 ms / 15 ms |
| less_app um `.less` editado | 82 ms 48 MB / 130 ms 87 MB | 83 ms 51 MB / 107 ms 78 MB | 89 ms 50 MB / 136 ms 90 MB |
| synth_1000_less a frio | 203 ms 115 MB / 1.217 ms 169 MB | 208 ms 114 MB / 1.266 ms 170 MB | 206 ms 120 MB / 1.387 ms 171 MB |
| synth_1000_less um `.less` editado | 19 ms 19 MB / 67 ms 57 MB | 19 ms 21 MB / 61 ms 58 MB | 19 ms 22 MB / 61 ms 58 MB |
| residente, less_app, início | 16,8 ms 6 MB / 24,6 ms 27 MB | — | 15,8 ms 6 MB / 24,6 ms 27 MB |
| residente, less_app, `.less` editado | 92 ms 57 MB / 146 ms 182 MB | 94 ms 60 MB / 126 ms 85 MB | 98 ms 58 MB / 148 ms 182 MB |
| residente, synth_1000_less, `.less` editado | 12 ms 22 MB / 92 ms 97 MB | 13 ms 23 MB / 92 ms 97 MB | 13 ms 21 MB / 92 ms 96 MB |

Nenhum cenário perde. O custo do Bootstrap está na avaliação do Less (cerca de 25 ms
por folha) e no ShadowCss da saída. A arena em blocos pequenos importa no residente:
com um vetor só, o alocador do macOS guardava os blocos grandes liberados e o processo
crescia 22 MB por edição.

### Rodada 12: OnPush como padrão e a saída de aplicação

Oráculo `ff6d761`. Todos os corpora refeitos com ele (as sondas, o próprio ngx_next e
seus apps e2e, `cases4`–`cases11*`, `synth_*`, os de Less), nos três modos, mais
pacotes de aplicação (`browser` com `deployUrl`, `outputPath.media`,
`outputHashing` `none`/`media`/`bundles`, `defaultConfiguration`), bibliotecas com
`defaultChangeDetection` e erros de opção: 0 saídas diferentes; os erros de opção
saem com o texto do oficial. O erro de Less num `.less` importado por uma folha CSS
agora sai no arquivo, linha e coluna do oficial.

| Cenário (nativo / oficial) | Tempo | Pico de memória |
| --- | --- | --- |
| synth_1000 a frio | 196 / 1.080 ms | 110 / 168 MB |
| synth_1000 sem mudança | 7,0 / 39 ms | 3,7 / 37 MB |
| synth_1000 residente, template editado | 1,4 / 75 ms | 17 / 85 MB |
| app_default (aplicação) a frio | 21 / 59 ms | 22 / 65 MB |
| app_default residente, início | 15 / 24 ms | 6 / 26 MB |

Com `-c production` o quadro é o mesmo. No app, o tempo oficial é só o do código
gerado: o dart2js dele não roda nesta máquina sem `--dart-sdk`.

### Rodada 13: mapas das folhas Sass

Com `--sass` e `-c development`, contra o `ngx build` de `ff6d761`, mediana de 5,
pico de memória do processo (`/usr/bin/time -l`), `synth_20_scss_deve`:

| Cenário | Nativo | Oficial |
| --- | ---: | ---: |
| A frio | 23,2 ms, 22,6 MB | 59,4 ms, 64,8 MB |
| Sem mudanças | 7,4 ms, 3,1 MB | 15,2 ms, 26,4 MB |
| Um template editado | 7,5 ms, 3,1 MB | 15,2 ms, 26,3 MB |
| Residente, início | 8,2 ms, 6,4 MB | 22,6 ms, 26,4 MB |
| Residente, um template editado | 4,9 ms, 14,8 MB | 74,0 ms, 63,9 MB |

As 23 saídas iguais nos três cenários em lote. O caminho padrão (sem `--sass`) não
mudou nesta rodada.

### Rodada 15: folhas globais e mapas de template

Contra o `ngx build`/`ngx watch` de `afa0013` (que também escreve os mapas), mediana de 7,
pico de memória do processo (`/usr/bin/time -l`), com a trava do `heavy.sh`. As saídas
(bibliotecas, mapas e folhas globais) foram comparadas depois de cada cenário: iguais.

| Cenário (nativo / oficial) | Tempo | Pico de memória |
| --- | --- | --- |
| synth_20 a frio | 19,7 / 62,2 ms | 21,9 / 65,9 MB |
| synth_100 a frio | 40,5 / 142,3 ms | 36,5 / 74,1 MB |
| synth_1000 a frio | 245,7 / 1.033,2 ms | 137,3 / 167,9 MB |
| synth_20 sem mudanças | 4,8 / 15,6 ms | 3,1 / 26,8 MB |
| synth_100 sem mudanças | 5,5 / 17,8 ms | 3,2 / 28,8 MB |
| synth_1000 sem mudanças | 7,6 / 37,8 ms | 4,1 / 36,9 MB |
| synth_1000 um template, processo novo | 19,1 / 62,0 ms | 18,3 / 50,2 MB |
| synth_20 residente, início | 17,9 / 21,5 ms | 6,2 / 26,8 MB |
| synth_1000 residente, início | 20,9 / 48,3 ms | 13,0 / 37,6 MB |
| synth_100 residente, template editado (resposta) | 4,2 / 74,6 ms | 13,6 / 65,9 MB |
| synth_1000 residente, template editado (resposta) | 5,6 / 91,1 ms | 20,9 / 84,7 MB |
| gs_basic (folhas globais, `--sass`) a frio | 9,7 / 32,9 ms | 9,3 / 31,4 MB |
| gs_basic sem mudanças | 6,7 / 14,4 ms | 3,1 / 26,4 MB |
| gs_basic residente, início | 22,1 / 23,4 ms | 6,1 / 26,6 MB |
| gs_basic `-c development` a frio | 10,1 / 20,4 ms | 9,4 / 31,4 MB |

Nenhum cenário perde. Os mapas custam no frio: o synth_1000 passou de 196 ms e 110 MB
(rodada 12) para 246 ms e 137 MB, por causa das marcas, da remoção delas e dos 1.003
arquivos a mais. O início do residente do gs_basic é o caso mais apertado (a mediana do
nativo tem saltos; o mínimo é 9,4 contra 19,4 ms).

## 4. Regeneração incremental

`dartforge_ngx_generator::incremental` é a API para quem vigia os arquivos. O
comando da seção 5 é feito com ela.

```rust
let (mut generator, first) = Generator::open(Path::new("app"), Options::default())?;
first.write()?;
let update = generator.update(&[PathBuf::from("lib/hero.html")])?;
update.write()?;
```

| Chamada | O que faz |
| --- | --- |
| `Generator::open(root, options)` | lê o pacote, gera tudo e devolve a primeira `Update` |
| `Generator::update(&paths)` | recebe os caminhos que mudaram, apareceram ou sumiram |
| `Generator::rebuild()` | gera tudo de novo |
| `Update::changes` | os arquivos cujo conteúdo é outro agora; `text: None` é um que não deve mais existir |
| `Update::refused` | as bibliotecas recusadas, com os motivos |
| `Update::warnings` | os avisos de cada biblioteca gerada, também das que não mudaram |
| `Update::compiled` | as bibliotecas compiladas de novo |
| `Update::write()` | grava no disco, sem tocar no que já é igual |

O que precisa ser compilado de novo segue a regra do oficial:

* A saída de uma biblioteca depende do próprio fonte e da **forma** (tudo menos
  os corpos) das que ela alcança por `import`, `export` e `part`. Editar só o
  corpo de um método recompila só aquela biblioteca.
* Um template ou uma folha de estilo recompila quem os usa. Um template também
  recompila os componentes que usam aquele, porque eles leem os `<ng-content>`.
* `ngx.json`, `pubspec.yaml`, `package_config.json`, `package.json` e a configuração do
  browserslist recompilam tudo.

### O cache em disco

Com `Options::cache`, que o comando liga, a geração grava
`.dart_tool/dartforge/ngx_cache.bin`: o que foi lido, com o tamanho, a data, o número
e o hash de cada arquivo; o que foi gerado; e de que cada biblioteca depende. O
processo seguinte compara. Se nada mudou, ele acaba ali, sem ler um fonte. Se algo mudou, o
gerador parte do cache e compila só o que a mudança afeta.

* A chave tem a versão do formato, a identidade do binário, as opções (`--sass`
  inclusive), o `ngx.json`, o `package_config.json` e o pacote. As entradas incluem
  os diretórios listados e os arquivos que a resolução procurou e não achou: criar um
  deles refaz quem o procurou.
* Um cache cortado, corrompido, de outra versão ou de outro binário é como nenhum.
* A gravação é atômica: um arquivo temporário e uma renomeação.
* O resultado com cache é o mesmo, byte a byte, do de uma geração completa. Os testes
  de `command/cache_tests.rs` e `tests/incremental.rs` conferem isso.

`--no-cache` gera tudo e não deixa nada. Sem o cache, o arquivo gerado de um fonte
que foi apagado fica no disco, como no `ngx build --no-cache`.

Três cuidados para quem chama:

* Uma biblioteca **recusada** não muda nada no disco: o arquivo que está lá é do
  compilador oficial. Quem chama precisa rodar o oficial para ela.
* `write` só apaga arquivos com o cabeçalho de código gerado. A primeira geração
  também apaga os que sobraram de um fonte que não gera mais nada, como o oficial.
* Um caminho pode ser um diretório, e caminhos relativos partem da raiz do
  pacote.

`tests/incremental.rs` aplica 120 edições pseudoaleatórias e, depois de cada uma,
compara o resultado com o de uma geração completa.

## 5. O comando

O binário `dartforge-ngx` do crate gera o pacote no disco. O `dartforge ngx` chama o
mesmo código (`dartforge_ngx_generator::command::run`).

```
cargo run -p dartforge-ngx-generator --bin dartforge-ngx -- [<pacote>]
    [--protocol] [--partial] [--sass] [--no-cache] [--no-global-styles] [--threads N] [-c NOME[,NOME]]
```

| Opção | Efeito |
| --- | --- |
| (nenhuma) | gera uma vez; uma recusa impede a escrita de tudo e sai com código 1 |
| `--partial` | grava as outras bibliotecas e lista as recusadas, que ficam para o `ngx build` |
| `--protocol` | fica residente e atende pedidos pela stdin e pela stdout |
| `--sass` | compila Sass (seção 3) |
| `--no-cache` | gera tudo e não deixa cache (seção 4) |
| `--no-global-styles` | não compila as folhas globais de `web/`, como o `globalStyles: false` do `BuildOptions` do ngx_next; é o que o `ngx serve` deve passar, porque ele compila e serve essas folhas sozinho |
| `--threads N` | threads que compilam |
| `-c NOME[,NOME]` | aplica as configurações do `ngx.json` na ordem, como o `ngx build -c` (pode repetir) |

### Residente

O protocolo é o `dfdev/1` do `dartforge dev --protocol`
([`DEV-PROTOCOLO.md`](DEV-PROTOCOLO.md)), com as mesmas mensagens. O código que o
lê é outro, porque o do `crates/dev` só atende a sessão do compilador de
JavaScript: uma mudança no protocolo precisa ser feita nos dois. O que é próprio
do gerador:

* O diretório de saída é o próprio pacote: `input` e `output` do `hello` são a
  raiz, e `changed` e `removed` da resposta são relativos a ela. `entry` é `null`.
* `changed` traz só o que foi gravado. Um arquivo que já tinha o conteúdo certo não
  aparece, nem na primeira geração. Os mapas de template não aparecem em `changed` nem em
  `removed`: só as ferramentas do ngx os leem, e o oficial também não os conta.
* As folhas globais (`web/x.css` e `web/x.css.map`) aparecem como qualquer arquivo gerado. Uma
  folha global recusada vem em `refused` pelo caminho dela (`web/x.scss`).
* Um pedido sem `changed` nem `removed` gera tudo de novo e também refaz os
  arquivos gerados que alguém editou ou apagou. Com uma das listas, só o que ela
  afeta, e mudanças nos próprios arquivos gerados são ignoradas.
* Uma mudança no `package_config.json` ou no `ngx.json` não pede um processo novo:
  basta citar o arquivo.
* Na recusa, o que já estava certo fica na memória e é gravado pelo próximo pedido
  que der certo.
* `refused` é um campo a mais: os fontes recusados. Com `--partial` o pedido dá certo
  mesmo com recusas, o campo diz para quais falta rodar o oficial, e os motivos
  vão para a stderr.
* `code` é `ngx_unsupported` quando falta suporte neste gerador, e `null` quando o
  erro é do programa.

### Avisos no `dfdev/1`

Implementados como a proposta da rodada 13 (aprovada): o `hello` do gerador tem
`"features": ["warnings"]`, um `compile` com `"warnings": true` recebe em
`compiled` a lista inteira dos avisos do programa (a da última revisão que deu
certo, numa recusa), e o `crates/dev` responde `"features": []` e ignora o pedido.
O contrato está em [`DEV-PROTOCOLO.md`](DEV-PROTOCOLO.md), seção "Avisos". Os
avisos continuam também na stderr. `tests/command.rs` confere os dois sentidos:
cliente que não pede (resposta sem o campo) e cliente que pede (lista inteira,
mantida numa recusa, vazia depois da correção).

### Checkout sem arquivos gerados

Um fonte pode importar o `.ngx.dart` de outra biblioteca (`import 'x.ngx.dart'`).
Quando esse arquivo não existe, o crate lê o fonte que o gera, como o oficial.

### O que o `ngx build` faz e o comando não

* A leitura de traduções.
* Os avisos das folhas Sass (os do logger do Dart Sass, como as depreciações), que só
  importam com `--sass`. Vale também para as folhas globais.
* Um mapa de template editado à mão: o oficial só confere se o mapa existe; o crate
  confere o conteúdo e o reescreve.

As folhas globais e os mapas de template, que estavam nesta lista até a rodada 14,
estão descritos nas seções "Folhas globais" e "Mapas de template" abaixo.

### Folhas globais

Como o `ngx build` (`lib/src/cli/global_styles.dart`): todo `.scss`, `.sass` e `.less`
de `web/` (recursivo, sem seguir links, também em diretórios ocultos e pacotes
aninhados) cujo nome não começa com `_` vira o `.css` ao lado, com a linha
`/* GENERATED CODE - DO NOT MODIFY BY HAND. Compiled by ngx from x.scss. */`. Os
`url()` ficam relativos à própria folha, não ao documento; o pacote de estilos globais
do CLI decide os comentários legais (`inline`, ou nenhum com
`optimization.styles.removeSpecialComments`); com `sourceMap`, o mapa vai para
`x.css.map` (as linhas começam uma abaixo, depois da do cabeçalho) e o CSS o cita no fim,
a não ser com `sourceMap.hidden`. Um `.css` gerado cuja folha sumiu é apagado, e o
`.css.map` de um `.css` gerado que a geração não escreveu também. Os arquivos citados vão
para `web/media` com os dos componentes.

No crate, cada folha global é uma fonte como as bibliotecas (`global_styles`): o `.css`
é o arquivo principal e o mapa, o companheiro. Valem o cache, a regeneração incremental
(um `_parcial.scss` editado refaz quem o importa), o residente e `--partial`. São
recusadas, com o caminho da folha em `refused`: a segunda de um par que dá o mesmo
`.css` (`x.scss` e `x.sass`, erro do oficial), a folha cujo `.css` existe e não foi
gerado (erro do oficial), a com erro de Sass ou Less, Sass sem `--sass`, e a folha cujo
nome é só a extensão (`web/.scss`, que o oficial trata como CSS).

`--no-global-styles` (`Options::global_styles`) desliga tudo isso, como
`globalStyles: false`: é o que o `ngx serve --compiler dartforge` deve passar, porque
ele compila e serve as folhas globais sozinho. A opção entra na chave do cache.

Conferência, contra `afa0013`, nos modos sem configuração, `production`,
`development`, `sourceMap.hidden` e `removeSpecialComments` (com e sem minificação):
8 pacotes (Sass com `@use`, sintaxe indentada, Less com `@import`, subdiretórios,
diretório oculto, pacote aninhado, Unicode, folha vazia, `url()` de `web/`, de outro
diretório, de `package:`, externo e sem arquivo, `@import` de CSS, `.css` e `.css.map`
velhos, conflito, `.css` escrito à mão, erro de Less e de Sass), 48 árvores comparadas
inteiras depois do `--partial`: todas iguais. Uma sequência de 12 edições com cache
(parcial editado, folha apagada e criada, `sourceMap` ligado e desligado, `.css` escrito
à mão e retirado, diretório novo, conflito criado e desfeito) também deixa as duas
árvores iguais a cada passo. Os avisos do processador de CSS e da resolução de URLs
saem com o texto e o lugar do oficial; os do Dart Sass não (seção anterior).

### Mapas de template

Como o `ngx build`: cada `.ngx.dart` gerado tem o seu mapa em
`.dart_tool/ngx/template_maps/<caminho do .ngx.dart>.map`, no formato `NGXM` versão 2
(LEB128, zigue-zague, deltas, caminhos relativos à raiz), com a impressão digital de 128
bits do código (`ngx/fingerprint.dart`: duas trilhas no estilo do xxHash64, não o hash do
cache). É com ele que o `ngx serve`, o `ngx check` e o editor levam um erro do código
gerado até o template.

* O parser de expressões guarda o intervalo de cada nó (`Expr`: nó, intervalo e, na raiz
  de uma ligação, o texto inteiro de onde veio, como o `ASTWithSource`), com as mesmas
  regras do oficial: início no token seguinte, fim no último token lido, a troca quando
  o início passa do fim, a expressão vazia que cobre a entrada, os nomes (`nameSpan`) e
  o desvio da expressão regular.
* As marcas `\x01id\x02`…`\x03id\x04` ficam nos mesmos pontos que no oficial: cada
  nó traduzido (`_v`), o nome de cada membro (`_name`), a raiz de uma ligação com o texto
  inteiro, a atribuição de cada input (estático, por ligação e com transformação), o
  corpo de cada listener, as ligações de host (no arquivo Dart, pelo literal quando ele
  tem o texto da expressão) e o nome da classe em volta do código do template. Na
  emissão elas saem do código (`template_maps::strip`), com a regra do oficial para os
  trechos repetidos.
* O fim de um intervalo num template embutido segue `toFileEnd`: dentro de literais
  adjacentes, o fim do literal anterior.
* O mapa entra no cache como os outros arquivos gerados: só é escrito quando os bytes
  mudam, é apagado com o `.ngx.dart`, e uma biblioteca cujo mapa sumiu é gerada de novo.
  Uma biblioteca recusada não tem o mapa tocado: é o oficial que o escreve. Os mapas não
  aparecem nas contagens nem em `changed`/`removed` do protocolo.

Conferido contra `afa0013` em todos os corpora (placar acima, `--maps`) e, para a
escrita no disco, em 7 pacotes gerados pelo comando a partir do zero e comparados inteiros
com o oficial, mapas incluídos. `tests/command.rs` cobre a escrita, a regeneração do mapa
apagado, a remoção e o protocolo; os testes de `template_maps` conferem a impressão digital
e a codificação com valores impressos pelo próprio Dart.

## 6. Armadilhas

* **Ordem dos contadores.** Os nomes `_b0`, `_t1` e `a2` vêm de um contador por
  visão. Trocar a ordem de duas chamadas muda todos os nomes seguintes.
* **i18n visita a árvore duas vezes**, antes e depois de tirar o espaço em
  branco. O identificador da mensagem vem da primeira visita e o texto, da
  segunda.
* **Cada uso de um atributo traduzido declara uma mensagem.** O mesmo atributo
  pode gerar várias: no elemento, no injetor e em cada input.
* **As chaves dos casos de ICU** seguem a ordem do JavaScript: primeiro as que
  são índices de array.
* **`@defer` depende do import inteiro.** Uma biblioteca só é adiada quando todos
  os símbolos importados dela são usados só em blocos adiados.
* **Gere cada fixture da sua própria raiz.** Um `ngx build` na raiz do ngx_next
  também reescreve os `.ngx.dart` das fixtures aninhadas, com outros caminhos, e
  a comparação delas passa a acusar diferenças que não existem.
* **No dialeto do AngularDart a mesma expressão gera outro código.** A escolha
  segue a classe do componente para o template e a classe da diretiva para o
  host, os inputs e as consultas de conteúdo. Trocar uma pela outra só aparece
  numa biblioteca que mistura os dois dialetos (`tests/probe/lib/compat_mixed.dart`).
* **Um caminho do Windows não vira URI com `format!("file://{}")`.** Use o módulo
  `paths`: ele tira o prefixo `\\?\` do `canonicalize`, troca as barras e escreve a
  letra do drive em maiúscula. O `package_config.json` pode dizer `file:///c:/...`
  onde o sistema diz `C:\...`; sem isso, a mesma biblioteca teria dois nomes. Os
  testes dele cobrem os dois sistemas em qualquer máquina.
* **Opções do `ngx.json` mudam os estilos.** Com `optimization` ou `sourceMap`, toda
  folha passa pelo processador, também a que não tem nada a converter.
* **Um nome de símbolo tem o lugar do primeiro uso.** No esbuild, classes, ids e nomes
  de `@keyframes` são símbolos do arquivo, e o mapa usa o lugar onde o arquivo cita o
  nome pela primeira vez (`symbolForName`), também nos usos seguintes.
* **O esbuild muda listas de seletores no lugar.** Ao converter `&` sem `:is()`, a
  primeira combinação dos pais troca o `&` de dentro de um `:is(&)` no seletor
  original, e as seguintes já o encontram trocado. O port repete isso
  (`css::nesting`).

## 7. Dois geradores em sincronia

O ngx_next continua mudando, e o gerador em Dart é a referência. Toda mudança de
saída lá exige a mesma mudança aqui. O que protege:

* o `.ngx.dart` do oficial é conferido byte a byte, e não por comportamento;
* as sondas têm a saída do oficial no repositório;
* uma forma nova que o crate não conhece deve virar recusa, não saída velha.

O terceiro ponto não é automático: uma mudança na saída de uma forma **já
coberta** só aparece quando as sondas e o corpus são refeitos com o ngx_next
novo. Ao atualizar o oráculo, refaça as duas coisas antes de usar o gerador.

## 8. Próximos passos

1. Portar o Less (seção 3).
2. Dirigir o gerador e o `dev --protocol` pelo mesmo processo, com o `ngx build`
   para as bibliotecas recusadas.
3. Sass: fechar a lista da seção 3 até o sass-spec ficar sem diferença e só então
   ligar por padrão. É o único motivo de recusa que resta no corpus.
4. Refazer a conferência a cada mudança do gerador no ngx_next (seção 7).
5. `@content` e traduções aplicadas.
