# O gerador do ngx_next — modelo, conferência e o que falta

Este documento é o que se tem de saber antes de mexer em
`crates/ngx_generator`. O crate lê os fontes Dart de um pacote do
[ngx_next](https://github.com/insinfo/ngx_next) e gera o `.ngx.dart` de cada
biblioteca, **byte a byte igual** ao do `ngx build`. Para as bibliotecas no
dialeto do AngularDart, gera também o `.template.dart`. É a segunda etapa do item
NG11 de `docs/PENDENCIAS.md`.

Oráculo: o `ngx build` do commit `f67e126` do ngx_next. Tudo o que entrar no
ngx_next depois disso fica de fora até o oráculo ser atualizado.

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
| `codegen::css_urls`, `codegen::style_resources`, `codegen::node_modules` | Os `url()` e `@import` de uma folha e os arquivos que eles nomeiam, também em `node_modules` |
| `codegen::lowering` | O filtro que acha as folhas que os navegadores do Angular 22 obrigam a converter; essas são recusadas |
| `media` | As cópias em `web/media` dos arquivos que os estilos citam |
| `browserslist` | Acha a configuração do browserslist do projeto, que é recusada |
| `incremental` | Regenera só o que uma mudança afeta (seção 4) |
| `cache`, `fingerprint` | O que um processo deixa em disco para o próximo, e quando um arquivo é o mesmo (seção 4) |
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
`enableTemplateSourceLocations`.

### Placar

Conferido contra o `ngx build --no-cache` do oráculo acima. Nenhuma biblioteca
difere.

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
| Sondas (`tests/probe`) | 90 | 0 | 3 |

Além do que está no repositório, outros conjuntos escritos para procurar diferenças
foram comparados uma vez com o oráculo:

| Conjunto | Iguais | Diferentes | Erro nos dois | Só o crate recusa |
| --- | ---: | ---: | ---: | ---: |
| Pacotes que os testes do ngx_next montam (162) | 140 | 0 | 79 | 1 |
| Templates escritos à mão (`cases4`) | 813 | 0 | 613 | 0 |
| Bibliotecas pseudoaleatórias: tipos, membros, literais e saídas | 337 | 0 | 364 | 0 |
| Bibliotecas pseudoaleatórias: nomes, constantes, genéricos e AngularDart | 502 | 0 | 400 | 0 |
| Bibliotecas pseudoaleatórias: inputs, seletores, consultas e eventos do AngularDart | 856 | 0 | 44 | 0 |
| Bibliotecas pseudoaleatórias: membros herdados, `transform`, erros do host e `@Service` | 662 | 0 | 1.238 | 0 |
| Folhas pseudoaleatórias que citam arquivos, num pacote com `web` | 1.135 | 0 | 0 | 365 |
| Folhas pseudoaleatórias que citam arquivos, num pacote sem `web` | 1.108 | 0 | 0 | 392 |

Nas bibliotecas sem erro os avisos também são os mesmos. Fora das folhas, a única
recusa a mais é um fonte Dart com erro de sintaxe. Nas folhas, o crate recusa as
formas de estilo listadas na cobertura. Depois de um erro nos metadados de uma classe
o crate para naquela biblioteca, e o oficial continua e pode listar outros erros.

Com `--sass`, as 29 recusas do corpus também ficam iguais, mas a seção seguinte
explica por que a opção não é o padrão.

O `ngx build` escreve o arquivo mesmo quando relata erro, e por isso a comparação
de arquivos não mostra um erro que o crate deixe passar. `tests/rejected.json`
cobre isso: são 569 templates e bibliotecas que o oficial rejeita, 66 deles no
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
| `optimization` ou `sourceMap` ligados no `ngx.json`, em componente com estilo | só no teste |

As sondas não entram nesta tabela. Outras formas de estilo são recusadas e não
aparecem no corpus, só nos casos escritos para procurá-las:

* folha com regra aninhada, gradiente ou propriedade que algum dos navegadores só
  tem com prefixo. O oficial converte essas folhas com um port do processador de
  CSS do esbuild; o crate porta só o filtro que as encontra. O filtro pode marcar
  uma folha que não precisava de conversão, nunca o contrário;
* `@import` que resolve para um arquivo do projeto, que o oficial embute;
* `url()` ou `@import` numa folha com erro de sintaxe;
* `[propriedade]` ou `[attr.x]` no host de uma classe cujo seletor usa um operador de
  atributo do AngularDart, como `[fim$=z]`: o `ngx build` termina com uma exceção.

Um `url()` comum é coberto: o arquivo é copiado para `web/media` com o nome que o
oficial dá, ou entra na folha como `data:` quando o pacote não tem `web`.

### Opções do `ngx.json`

| Opção | Neste gerador |
| --- | --- |
| `strictUnclaimedEventNames` | respeitada |
| `extendedDiagnostics` | respeitada: `warning` avisa, `error` recusa a biblioteca e `suppress` desliga a verificação |
| `enableTemplateSourceLocations` | respeitada |
| `i18nNormalizeLineEndingsInICUs` | respeitada |
| `configurations` | validada e ignorada, como no `ngx build` sem `-c` |
| `browserslist` | recusada, como qualquer configuração do browserslist no projeto (`.browserslistrc`, `package.json`): só os navegadores padrão do Angular 22 são cobertos |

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

Com `--sass`, as 29 recusas do corpus ficam iguais. Quem quiser medir usa
`Compiler::allow_sass`, `incremental::Options::allow_sass` ou `ngx_compare --sass`.

### Tempo e memória

Contra o `ngx build` do oráculo, compilado com AOT. É o processo inteiro, medido
de fora: mediana de 7 execuções intercaladas, com o pico de memória residente do
`/usr/bin/time -l`. Mac mini M, 16 GB, com a fila de trabalhos pesados reservada.
"Crate" é o padrão (uma thread por processador); entre parênteses, `--threads 1`.

| Cenário | App | Crate | `ngx build` | Memória do crate | Memória do oficial |
| --- | --- | ---: | ---: | ---: | ---: |
| A frio | 20 | 19 ms (18) | 60 ms | 26 MB (13) | 64 MB |
| A frio | 100 | 32 ms (44) | 139 ms | 32 MB (20) | 72 MB |
| A frio | 1.000 | 180 ms (326) | 1.019 ms | 109 MB (98) | 167 MB |
| Sem mudanças | 20 | 4,6 ms (4,1) | 15 ms | 3 MB (3) | 25 MB |
| Sem mudanças | 100 | 5,0 ms (4,6) | 17 ms | 3 MB (3) | 27 MB |
| Sem mudanças | 1.000 | 7,6 ms (8,3) | 39 ms | 3 MB (3) | 35 MB |
| Um template, processo novo | 20 | 12 ms (12) | 40 ms | 13 MB (12) | 39 MB |
| Um template, processo novo | 100 | 12 ms (12) | 41 ms | 13 MB (12) | 39 MB |
| Um template, processo novo | 1.000 | 19 ms (20) | 62 ms | 17 MB (16) | 49 MB |
| Um fonte Dart, processo novo | 20 | 10 ms (10) | 30 ms | 11 MB (11) | 38 MB |
| Um fonte Dart, processo novo | 100 | 11 ms (10) | 32 ms | 11 MB (11) | 39 MB |
| Um fonte Dart, processo novo | 1.000 | 16 ms (18) | 53 ms | 15 MB (15) | 45 MB |
| Partida do residente, sem mudanças | 20 | 14 ms | 21 ms | 4 MB | 25 MB |
| Partida do residente, sem mudanças | 100 | 15 ms | 26 ms | 5 MB | 27 MB |
| Partida do residente, sem mudanças | 1.000 | 23 ms | 47 ms | 10 MB | 35 MB |
| Um template, residente | 20 | 4 ms | 8 ms | 15 MB | 64 MB |
| Um template, residente | 100 | 4 ms | 9 ms | 15 MB | 65 MB |
| Um template, residente | 1.000 | 8 ms | 27 ms | 20 MB | 90 MB |

No residente, o tempo do oficial é o que o `ngx watch` informa, sem os 50 ms que ele
espera por outras mudanças.

A segunda execução custa mais que as seguintes (22 ms no app de 1.000, contra 38 ms do
oficial): os arquivos que a primeira acabou de gravar são conferidos pelo conteúdo. Com
`--no-cache`, um processo sem nada a fazer custa o mesmo que a frio.

### Less: pendente

Depois do oráculo `f67e126`, o ngx_next passou a compilar Less (`1fc029f`, no main em
`d4d4e0f`). O crate não tem um compilador de Less. O que acontece aqui:

| Forma | Neste gerador |
| --- | --- |
| `styleUrl` ou `styleUrls` com `.less` | recusada, também com `--sass` |
| `styles` e `<style>` com `inlineStyleLanguage` `less` | recusada, também com `--sass` |
| `.css` que não existe, com um `.less` do mesmo nome ao lado | recusada, mas a mensagem diz que o arquivo não pôde ser lido, sem citar o Less |
| `web/*.less` | não é deste comando, como as outras folhas globais (seção 5) |
| `url()` ou `@import` de um pacote npm com a condição `less` no `exports` | **resolvida sem a condição**, como no oráculo `f67e126` |

A última linha é a única que pode dar saída diferente da do ngx_next novo. Antes de
trocar o oráculo é preciso acrescentar a condição `less` em `codegen::node_modules`, citar
o Less na mensagem da terceira linha e procurar `.scss`, `.sass` e `.less`, nessa
ordem. O port do compilador de Less fica para depois.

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
* `ngx.json`, `pubspec.yaml` e `package_config.json` recompilam tudo.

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
    [--protocol] [--partial] [--sass] [--no-cache] [--threads N]
```

| Opção | Efeito |
| --- | --- |
| (nenhuma) | gera uma vez; uma recusa impede a escrita de tudo e sai com código 1 |
| `--partial` | grava as outras bibliotecas e lista as recusadas, que ficam para o `ngx build` |
| `--protocol` | fica residente e atende pedidos pela stdin e pela stdout |
| `--sass` | compila Sass (seção 3) |
| `--no-cache` | gera tudo e não deixa cache (seção 4) |
| `--threads N` | threads que compilam |

### Residente

O protocolo é o `dfdev/1` do `dartforge dev --protocol`
([`DEV-PROTOCOLO.md`](DEV-PROTOCOLO.md)), com as mesmas mensagens. O código que o
lê é outro, porque o do `crates/dev` só atende a sessão do compilador de
JavaScript: uma mudança no protocolo precisa ser feita nos dois. O que é próprio
do gerador:

* O diretório de saída é o próprio pacote: `input` e `output` do `hello` são a
  raiz, e `changed` e `removed` da resposta são relativos a ela. `entry` é `null`.
* `changed` traz só o que foi gravado. Um arquivo que já tinha o conteúdo certo não
  aparece, nem na primeira geração.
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

### Checkout sem arquivos gerados

Um fonte pode importar o `.ngx.dart` de outra biblioteca (`import 'x.ngx.dart'`).
Quando esse arquivo não existe, o crate lê o fonte que o gera, como o oficial.

### O que o `ngx build` faz e o comando não

* As folhas globais (`web/**/*.scss` para `.css`).
* Os mapas de template em `.dart_tool/ngx/template_maps`, com que o `ngx check`, o
  `ngx serve` e o editor levam um erro do código gerado até o template.
* A leitura de traduções.
* Os avisos das folhas Sass, que só importam com `--sass`.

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
* **Opções do `ngx.json` mudam os estilos.** `optimization` e `sourceMap` ligados
  fazem o componente com estilo ser recusado.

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

1. Portar o processador de CSS do esbuild que o ngx_next usa, para as folhas que o
   filtro marca e o `@import` de arquivos do projeto (seção 3). Com ele, aceitar
   outros navegadores pelo browserslist.
2. Dirigir o gerador e o `dev --protocol` pelo mesmo processo, com o `ngx build`
   para as bibliotecas recusadas.
3. Sass: fechar a lista da seção 3 até o sass-spec ficar sem diferença e só então
   ligar por padrão. É o único motivo de recusa que resta no corpus.
4. Acompanhar o Less do ngx_next (seção 3): primeiro as três correções do resolvedor e
   da mensagem, depois o port do compilador.
5. Refazer a conferência a cada mudança do gerador no ngx_next (seção 7).
6. Os mapas de template (seção 5), de que o `ngx serve` precisa para apontar o erro
   no template.
7. `optimization` e `sourceMap` dos estilos, `@content` e traduções aplicadas.
