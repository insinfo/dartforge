# Roteiro de otimização avançada: além do SSA

Escrito em 24/12/2026, sobre `ab83ec9f`, a pedido do proprietário. Prioridade: o
desempenho do código **nativo**. O JavaScript entra onde a mesma técnica serve aos dois.

Origem das ideias: quatro análises externas trazidas pelo proprietário e as pesquisas que
o projeto já tinha ([PESQUISA-OTIMIZACAO.md](PESQUISA-OTIMIZACAO.md),
[PESQUISA-LLVM-DART-AOT.md](PESQUISA-LLVM-DART-AOT.md)). O que elas afirmam sobre o nosso
código foi conferido aqui. Os números dos artigos citados **não** foram conferidos: valem
como motivo para ler, não como previsão de ganho.

## 1. Regras

1. **Correção primeiro.** A etapa 0 fecha antes de qualquer passe novo entrar.
2. Todo passe novo nasce com: argumento de correção escrito, casos no corpus (inclusive os
   que ele tem de **recusar**), chave para desligar e prova com o verificador ligado.
3. O ganho é medido na aplicação, em pares alternados contra a versão anterior e contra
   `dart compile exe`, com a máquina livre. Passe que só encurta o grafo não entra ligado.
4. Tempo e memória de compilação e tamanho do executável são medidos junto. Nenhum deles
   pode ficar pior que o da ferramenta oficial por causa de um passe.
5. Primeiro ver como a VM do Dart (`runtime/vm/compiler`, `pkg/vm/lib/transformations`) e o
   dart2js resolvem; portar; só então ir além.

## 2. Onde o nativo está

As análises externas usam a tabela de 12/10 do
[RELATORIO-COMPARATIVO-NATIVO.md](../RELATORIO-COMPARATIVO-NATIVO.md). Ela foi superada
pelas correções da segunda quinzena de outubro
([RELATORIO-DESEMPENHO-TAMANHO-AOT.md](../RELATORIO-DESEMPENHO-TAMANHO-AOT.md) §4). Os
últimos números registrados, no Mac mini arm64, contra o Dart AOT 3.6.2:

| Carga | DartForge | Dart AOT | Situação |
|---|---:|---:|---|
| `fib` | 5 ms | 9 ms | ganha |
| strings | 42 ms | 44 ms | empate |
| JSON | 70 ms | 70 ms | empate |
| HTTP `/json`, CPU por mil pedidos | 34,0–34,5 ms | 33,0 ms | perde por pouco |
| árvores | 17 ms | 11 ms | perde, 1,5× |
| async | 348 ms | 247 ms | perde, 1,4× |
| kernel de cor do dart_ui | 8,6 ms | 5,2 ms | perde, 1,7× |

- As árvores aparecem com 12,5 ms numa medição de 30/10
  ([NATIVO-MAPAS-DE-PILHA-E-EXCECOES.md](NATIVO-MAPAS-DE-PILHA-E-EXCECOES.md) §14.13).
- **Nada disso foi medido de novo desde outubro**, e o comparador passa a ser também o
  Dart 3.14.5. Por isso a etapa 1 começa medindo.
- O File Explorer do dart_ui tinha 28,3 MB contra 11,7 MB em 18/10: o código por operação é
  muito maior que o da VM. Tamanho e velocidade aqui são o mesmo problema.

## 3. As etapas

### Etapa 0: zerar os defeitos (em andamento; condição para todas as outras)

| Item | Situação em 24/12 |
|---|---|
| `corpus/js` 411 e 412 no nativo: membros privados de mesmo nome em bibliotecas diferentes | corrigidos no diff 14; passam em AOT no Mac; faltam `--gc-stress` e JIT |
| 420 e 421 no nativo: conversões que faltam em valores `dynamic` | diff 11 escrito; depende da correção dos operandos `dynamic` na inferência |
| 283, 284, 285, 288 e 379 no nativo: programas com erro que deviam ser recusados | diff 7 escrito, por provar |
| SSA do JS, etapa 2, com o verificador ligado | em prova |
| Defeitos abertos em [PENDENCIAS.md](PENDENCIAS.md) (JS10 a JS34) | em lote, um corpus por defeito |

**Fecha quando:** `corpus/native` e `corpus/js` passam inteiros no nativo em AOT, AOT com
`--gc-stress` e JIT; o corpus JS passa em todos os níveis; o SSA passa na prova completa
com o verificador; e o workflow Heavy fica verde.

### Etapa 1: verificador da HIR e medição (primeiro trabalho depois da etapa 0)

**Verificador.** O nativo já tem peças, em `crates/emit_native/src`:

| Peça | O que confere | O que falta |
|---|---|---|
| `optimize/arc/ssa.rs` | alvos, definição única, ordem no bloco, dominância e `phi` por aresta, para todas as instruções | só roda nos planos do modo ARC; não confere os tipos físicos em geral |
| `lower/verifier.rs` | representação e tags | roda uma vez, na saída da conversão para a HIR |
| `contracts/ssa.rs` | CFG, dominância, `phi` e tipos exatos | só aceita um subconjunto das instruções |
| `llvm/verify_shadow.rs` e `llvm/verify_maps.rs` | as raízes do coletor, já no LLVM IR | não veem a HIR |

Nenhuma roda depois de cada passe do modo padrão. O verificador novo parte do
`optimize/arc/ssa.rs`, sai do ARC e passa a conferir, em todas as instruções:

- **CFG:** terminadores, alvos existentes, predecessores;
- **SSA:** uma definição por valor, definição que domina o uso, ordem dentro do bloco, e o
  valor de cada entrada de `phi` disponível na sua aresta;
- **tipos físicos** de operandos, `phi`, argumentos e retorno;
- **exceção pendente:** conferida depois de cada operação que pode lançar.

Roda depois de cada passe nos testes, no corpus e por `DARTFORGE_HIR_VERIFY=1`; fica
desligado na produção para não custar compilação. Acompanham:

- o gerador de programas aleatórios (`scripts/fuzz-js-ssa.py`) também contra o nativo;
- defeitos plantados na HIR que o verificador ou o corpus têm de pegar, como já se faz em
  `scripts/mutate-js-ssa.py`.

**Medição.** Refazer a tabela do §2 contra o Dart 3.6.2 e o 3.14.5, e contra Swift e Go nos
núcleos em que o algoritmo é o mesmo (com entrada lida em execução, para o otimizador não
resolver o laço na compilação). Contar, por ponto do programa e em execução: objetos e
bytes alocados, caixas numéricas, chamadas por seletor e verificações de tipo. A ordem das
etapas 2 a 6 é revista com esses números.

### Etapa 2: chamadas (alvo, efeitos, inlining)

- **Alvo único pelo mundo fechado também nos membros do SDK.** Em 18/10 uma chamada como
  `m['id']` ou `moveNext()` só virava direta quando a biblioteca fechava o membro, não
  quando o programa só tinha uma implementação viva.
- **Resumo de efeitos entre funções.** No nativo, `optimize/effects.rs` só resume exceções:
  falta quem lê e escreve campos, listas e estáticos. No JS, o SSA assume o pior caso:
  `effects()` em `emit_js/src/ssa/host.rs` devolve `SideEffects::ALL`; a interface para o
  resumo já existe em `js_ir/src/global.rs`. Primeiro uso: não repetir uma leitura de campo
  quando a chamada no meio comprovadamente não o altera.
- **Inlining por custo que some**, e não só por tamanho; braços iguais de um despacho
  compartilhados em vez de copiados.

### Etapa 3: representação dos valores

- `int` e `double` sem caixa em campos, parâmetros, retornos e `num` local.
- Versões especializadas de funções e coleções genéricas (`int`, `double`, referência),
  mantendo a versão genérica e os tipos reificados. Só onde o perfil ou o número de usos
  paga o código a mais.
- Verificações de tipo redundantes eliminadas com a inferência global.

É a etapa que ataca o kernel de cor.

### Etapa 4: alocação

- **Análise de escape parcial.** Hoje `optimize/escape.rs` desiste do objeto inteiro se
  algum caminho o deixa escapar (argumento, retorno, `phi`, gravação em outro objeto). O
  objeto passa a existir só no caminho em que escapa. Ordem: objeto simples com um ramo de
  escape; depois `phi` por campo; depois referências, com raízes e barreiras conferidas sob
  `--gc-stress`; por fim laços e `try`. O passe equivalente da VM 3.14.5
  (`AllocationSinking_Sink`) não roda em função com `try`: ali há espaço para passar dela.
- **Alocação do próprio runtime** (strings, listas, mapas) pelo mesmo caminho rápido dos
  objetos do programa, e política da geração jovem.
- **`async`** com menos objetos por ativação e por `await`.

É a etapa que ataca árvores e async.

### Etapa 5: coleções e laços

`where`, `map`, `fold` e `for`-`in` sobre lista conhecida viram um laço sem iterador, sem
closure e sem caixa por elemento, mantendo a avaliação preguiçosa, a ordem dos callbacks,
as exceções e o `ConcurrentModificationError`. Depende das etapas 2 a 4. Em seguida,
conferências de índice provadas por intervalo e SIMD nos laços que ficarem simples.

### Etapa 6: perfil de execução (PGO)

Um executável instrumentado grava contagens, classes de receptor e ramos; a compilação
seguinte usa o perfil para inlining, despacho com guarda para a classe frequente,
especialização da etapa 3 e ordem do código. Perfil de outra versão do programa é
descartado. Treino e avaliação usam cargas diferentes.

### Etapa 7: experimentos

Só começam quando as anteriores estiverem medidas, e fora do caminho normal de compilação:

- **e-graphs acíclicos** (a forma usada no Cranelift) em trechos aritméticos puros da HIR;
- **Alive2** para conferir as simplificações aritméticas que nós mesmos escrevemos;
- **busca de sequências SIMD** (Minotaur) nos kernels de imagem do dart_ui, com o resultado
  gravado como regra depois de verificado;
- **layout de objetos guiado por perfil**.

## 4. O que foi avaliado e fica de fora

| Ideia | Por quê |
|---|---|
| Contagem de referências com reuso (Perceus) no lugar do coletor | Já medimos contagem de referências: 5 a 9 vezes o tempo do coletor nos núcleos que alocam (12/10) e 2,5 vezes os ciclos por pedido HTTP (01/11). O coletor continua o padrão. O reuso de memória pode voltar como otimização local, sem contagem. |
| Raízes por mapas de pilha como padrão | Medido em 30/10: 25% mais instruções por pedido HTTP, árvores 43% mais lentas e executável 73% maior no macOS. Só volta com a forma em registrador funcionando nesse alvo. |
| Trocar a HIR por RVSDG ou MLIR | Reescrever a base sem ganho medido. As regiões do SSA do JS e a HIR tipada já guardam o que as etapas acima precisam. |
| Modelo poliédrico | Programas Dart comuns têm poucos laços aninhados regulares. Reavaliar se a medição do dart_ui mostrar um. |
| Heurísticas aprendidas (MLGO) | Precisa antes de heurística própria boa e de uma base grande de medições. |
| BOLT no executável gerado | A documentação que lemos cobre só ELF ([PESQUISA-OTIMIZACAO.md](PESQUISA-OTIMIZACAO.md) §15): não serve ao macOS nem ao Windows. A ordem do código vem do PGO da etapa 6. |

## 5. Leituras, por etapa

| Etapa | Trabalhos |
|---|---|
| 1 | Lopes et al., *Alive2* (PLDI 2021); Yang et al., *Csmith* (PLDI 2011); Le et al., *EMI* (PLDI 2014) |
| 2 | Dean, Grove e Chambers, *CHA* (ECOOP 1995); Bacon e Sweeney, *RTA* (OOPSLA 1996); Prokopec et al., inlining incremental (CGO 2019) |
| 3 | Leroy, *Unboxed Objects* (POPL 1992); Kennedy e Syme, genéricos do CLR (PLDI 2001); D'Souza et al., *TASTyTruffle* (OOPSLA 2023) |
| 4 | Stadler et al., *Partial Escape Analysis* (CGO 2014); Choi et al., *Escape Analysis* (OOPSLA 1999); Blackburn e McKinley, *Immix* (PLDI 2008) |
| 5 | Coutts et al., *Stream Fusion* (ICFP 2007); Møller e Veileborg, *Streamliner* (OOPSLA 2020); Bodík et al., *ABCD* (PLDI 2000) |
| 6 | Hölzle e Ungar, *type feedback* (PLDI 1994); Pettis e Hansen, *code positioning* (PLDI 1990) |
| 7 | Willsey et al., *egg* (POPL 2021); Fallin, *aegraphs* (EGRAPHS 2023); Liu et al., *Minotaur* (OOPSLA 2024); Kloibhofer et al., externalização de campos (ECOOP 2025) |
