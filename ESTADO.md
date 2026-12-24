# Estado do DartForge

**Atualizado em 22/12/2026, junto com a correção do `late final` genérico e do enum com
campo `name`.**

O DartForge é um compilador experimental de Dart, escrito em Rust, que gera
JavaScript, WebAssembly e executáveis nativos. **Ainda não está aprovado para
uso geral em produção.** Este documento diz o que funciona, com qual evidência
e de que data, e onde ele perde das ferramentas oficiais. Os números antigos
não foram medidos de novo: a data ao lado de cada um diz quanto confiar nele.

- O que falta, item por item: [docs/PENDENCIAS.md](docs/PENDENCIAS.md).
- Defeitos do Dart oficial que achamos, com o texto pronto para abrir *issues*: [docs/BUGS-DART-UPSTREAM.md](docs/BUGS-DART-UPSTREAM.md).
- Decisões e plano: [PLANO.md](PLANO.md).
- Próximas otimizações, com prioridade para o nativo:
  [docs/ROTEIRO-OTIMIZACAO-AVANCADA.md](docs/ROTEIRO-OTIMIZACAO-AVANCADA.md).
- O diário de trabalho até 10/11/2026, com todas as rodadas de validação:
  [docs/historico/ESTADO-ATE-2026-11-10.md](docs/historico/ESTADO-ATE-2026-11-10.md).
  As citações "`ESTADO.md` §n" em outros documentos e no código se referem a ele.

## Resumo

| Parte | Situação | Evidência mais recente |
|---|---|---|
| JavaScript de desenvolvimento | funciona | 379 de 379 programas do corpus iguais à referência (22/12) |
| JavaScript de produção | funciona; em desenvolvimento ativo | 379 de 379 (22/12); perde do `dart2js` em velocidade no navegador e em tamanho nos aplicativos pequenos |
| Executável nativo (AOT) | funciona | 277 de 277 no corpus e 164 de 164 em `dart:io` no Windows (28/11) |
| JIT com recarga | funciona | 276 de 277 contra a VM, nenhuma diferença em relação ao AOT (28/11) |
| WebAssembly | funciona | 2.829 de 2.863 programas da suíte `tests/language` iguais à VM (03/11); módulos bem maiores que os do `dart2wasm` |
| Análise (`analyze`) | funciona | 22.999 de 23.012 diagnósticos na mesma posição do `dart analyze` (28/11) |
| Servidor LSP | funciona | mais rápido que o oficial na maioria dos pedidos medidos (03/11) |
| `pub` e `test` | funcionam, com lacunas conhecidas | comparação comando a comando com os oficiais (02/11) |
| Gerador de templates do ngx_next | funciona | 36.976 bibliotecas iguais às do gerador oficial, nenhuma diferente (21/12) |

A referência é o Dart 3.6.2: a VM, o DDC (`dartdevc`) ou o `dart2js`, conforme o
alvo. "Corpus" é o conjunto de programas de teste em [corpus/](corpus/), cuja
saída é comparada com a da ferramenta oficial.

## Integração contínua

O [CI](https://github.com/insinfo/dartforge/actions/workflows/ci.yml) roda a cada
envio à `main`. O último concluído, sobre `cf8d984a` em 22/12, terminou sem
falhas:

| Job | Testes aprovados | Falhas |
|---|---:|---:|
| Windows (projeto inteiro) | 3.834 | 0 |
| Nativo e JIT, macOS arm64 | 1.403 | 0 |
| Nativo e JIT, Linux | 1.396 | 0 |
| Compilador JS, geradores e Sass, Linux | 379 | 0 |

- O job de Linux do compilador JS deixa de fora 102 testes que precisam do Dart e
  do Node. Eles rodam no job do Windows ou localmente.
- O corpus JS completo não faz parte desse CI. Roda localmente, nos dois modos,
  antes de cada commit do compilador JS.
- A validação pesada (corpus inteiro no nativo, JIT, GC sob estresse,
  determinismo) passou inteira pela última vez em 28/11, sobre `3f044696`. O
  agendamento noturno foi desligado nessa data e ela **não foi repetida**. De lá
  até `cf8d984a`, o código próprio do nativo mudou em 3 arquivos, mas a parte
  comum de análise e tipos mudou em 38.

## JavaScript de produção contra o `dart2js`

É a frente em que o projeto trabalha agora.

**Onde ganha: tempo e memória de compilação** (20/12, Mac mini de 16 GB, `-O4`):

| Aplicativo | DartForge | `dart2js -O4` |
|---|---:|---:|
| 1.000 componentes | 9,8 s; 1,2 GB | 41,9 s; 2,7 GB |
| 100 componentes | 1,7 s; 371 MB | 6,6 s; 820 MB |

**Onde perde: velocidade no navegador** (22/12, sobre `b1c726ce`, aplicativo de
medição do ngx_next no Chrome, Mac mini de 16 GB, em µs; menor é melhor). Os commits seguintes não
mudaram o JS dos aplicativos em `-O4`.

| Operação | DartForge | `dart2js` 3.6.2 | Diferença |
|---|---:|---:|---:|
| detectar mudanças na árvore | 174,5 | 175,8 | empate |
| criar a árvore | 3.220 | 2.605 | +24% |
| criar a tabela | 6.763 | 5.400 | +25% |
| atualizar a árvore | 337,5 | 262,5 | +29% |
| remover linhas | 165,5 | 121,5 | +36% |
| atualizar a tabela | 970 | 710 | +37% |
| detectar mudanças na tabela | 284 | 204 | +39% |
| detectar mudanças nas linhas | 40,8 | 29,2 | +40% |
| trocar linhas | 45,2 | 31,3 | +44% |
| selecionar linha | 45,8 | 30,2 | +52% |

**Tamanho.** O aplicativo de medição fica com cerca de 106 KB comprimidos, contra
75 KB do `dart2js`. No de 1.000 componentes o DartForge fica menor (880 contra
967 KB, em 20/12).

**Por que perde.** O `dart2js` transforma cada função num grafo e o otimiza com os
tipos inferidos do programa inteiro. O DartForge escreve o JavaScript direto da
árvore sintática, com otimizações pontuais.

**O que está sendo feito.** O porte dessas etapas do código do `dart2js` começou em
22/12 e ainda não gera código:

1. uma forma intermediária no nível do Kernel do Dart e o grafo de otimização, que
   entram função por função;
2. a inferência global de tipos;
3. em paralelo, otimizações diretas no gerador atual (campos `late`, construtores,
   literais de coleção).

**Defeitos conhecidos** (rodada de correções de dezembro):

- closures com parâmetro `_` têm o tipo de execução errado (JS16);
- num campo `final` com um setter explícito de mesmo nome, o construtor chama o setter
  (JS17);
- um campo com `$` no nome, num formato como `_$P$_a`, pode colidir com um nome
  interno (JS13).

Os programas mínimos estão em [docs/PENDENCIAS.md](docs/PENDENCIAS.md).

Medições e argumentos de correção:
[docs/JS-PRODUCAO-VELOCIDADE.md](docs/JS-PRODUCAO-VELOCIDADE.md) e
[docs/JS-PRODUCAO-TAMANHO.md](docs/JS-PRODUCAO-TAMANHO.md).

## Desenvolvimento web

Medido em 20/12 no aplicativo de 1.000 componentes, contra o DDC:

| Operação | DartForge | DDC |
|---|---:|---:|
| compilar do zero | 3,3 s | 16,8 s |
| editar o texto de um template | 5 ms | 21 ms |
| editar o corpo de uma função compartilhada | 1 ms | 14,9 s |
| função pública nova na biblioteca compartilhada | 2,5 s | 15,0 s |

O gerador de templates do ngx_next leva 179 ms para gerar esse aplicativo do zero,
contra 1.005 ms do gerador oficial
([docs/GERADOR-NGX.md](docs/GERADOR-NGX.md)). A recarga da lógica Dart no navegador
sem perder o estado está planejada, não implementada.

## Nativo, JIT e WebAssembly

Sem trabalho novo relevante desde novembro.

- **AOT:** servidor HTTP com `dart:io` a 97–99% da vazão do `dart compile exe`
  (30–31/10). Executáveis pequenos são menores que os oficiais; o de um projeto
  grande ficou 1,37 vez maior, e compilá-lo gastou 11,6 vezes mais CPU (01/11).
- **Suíte `tests/language`** (2.863 programas, 02/11): 2.832 iguais à VM e 13
  falhas no nativo.
- **WebAssembly:** 2.829 iguais e 11 falhas na mesma suíte (03/11). O programa
  mínimo tem 565 KB com o Binaryen, contra 47 KB do `dart2wasm`. Perde de 1,2 a 3 vezes em
  alocação, JSON e strings, e ganha em operações de lista.
- **Coletor de lixo:** o padrão é o rastreador. O modo de contagem de referências é
  experimental e mais lento (2,5 vezes os ciclos por pedido HTTP em 01/11).

## Análise, LSP, `pub` e `test`

- **`analyze`:** 1 diagnóstico a mais e 13 a menos que o oficial em 23.012 (28/11).
- **LSP:** numa sessão longa, reage a uma edição de corpo em 30–31 ms, contra
  34–39 ms do oficial; no Windows ainda perde nesse caso (76 contra 60 ms, 03/11).
- **`pub`:** `pub get` idêntico ao oficial em 51 de 51 projetos (31/10). Faltam o
  `login`, os avisos de segurança no `outdated` e os SDKs do Flutter.
- **`test`:** usa o executor do próprio `package:test`. Não tem `--coverage` e só roda
  na plataforma `vm`.

## Como ler e atualizar este arquivo

- Só entra resultado observado, com data. Medição de desempenho leva também a
  máquina ou o documento onde ela está descrita.
- Este arquivo descreve o presente: ao mudar um número, substitua a linha. O
  histórico fica no git e em `docs/`.
