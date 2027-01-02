# Estado de a9a4 (JavaScript: Kernel, SSA e desempenho), 02/01/2027

Nos scripts de `incompleto/`, `@ROOT@` é a pasta do dartforge e `@TOOLS@` a das ferramentas (Dart em `tools/dart/<versão>`, LLVM em `llvm`). Eles ficavam em `target/tmp-js-ssa/`.

## Pronto, sobre 8e8978f1b
- **CIV:** o passo dos oráculos de `proof.yml` imprime todas as linhas `DDC≠VM`, `FAIL`, `VMWRONG!` e `SDKWRONG!` e guarda o `verify.txt` no artefato. O texto do passo foi rodado em bash com quatro saídas simuladas; **não rodou no GitHub**. Próximo passo: ler na próxima prova os cerca de 11 casos antigos com `DDC≠VM` e declarar ou corrigir cada um.
- **UP192D:** só documentação, a UP192 (dart2js, `List.generate` com closure `async`). Estava guardada com a JS274; refeita na ponta de hoje. As respostas das ferramentas são as de 01/01.

## Incompleto
Em todos: **desempenho, só depois do main verde e com medida.** Nenhum entrou no main.

- **JS140 (#34). Base: 8e8978f1b.** Código completo e revisto por leitura, com o caso `corpus/js/1408`. Medido só em instruções (ficha). Falta: compilar, rodar corpus e testes, e medir o tempo sozinho na máquina contra o dart2js 3.6.2 e 3.14.5, de `-O1` a `-O4`. A linha `Closes #34` da mensagem só vale se o tempo fechar. Scripts: `JS140-scripts` (`aw.dart`, `i3.py`, `var*.py`).
- **JS402 (#656). Base: nenhuma, sem código.** Só a ficha. Próximo passo: separar em `minify_for` os passes de velocidade dos de tamanho.
- **JS35 (#26). Base: f18454e58.** Código completo; não aplica na ponta (o contexto de `production_levels.tsv` mudou; o resto não foi conferido). Falta refazer o contexto e medir com 3, 30 e 1.000 elementos, sem crescer o JavaScript dos aplicativos. Scripts: `JS35-scripts` (`lit2.sh`). A ficha da JS274 trata das duas.
- **JS274. Base: f18454e58, depois de JS35.diff.** Mesmo estado da JS35. A parte de documentação da UP192 é o `UP192D`.
- **JS308 (#424). Base: f18454e58, sozinha.** Refeita hoje por junção de três vias a partir da árvore em que foi escrita, só com um conflito, na documentação. **Não foi relida nem compilada depois disso.** Próximo passo: refazer na ponta, rodar `simpatch.py` e `changed_sdk.rs` (toca `sdk_patches.rs`), e medir com `JS308-scripts/solo.sh`.
- **JS133 (#32). Base: 431fbe1e7.** Não aplica na ponta. Falta refazer o contexto em `body.rs` e conferir a exceção do caso 855 de `-O1` a `-O4`, no Node 22 e no 24. Não tem ficha; a mensagem está abaixo.
- **N432 (#634). Base: nenhuma, sem código.** Só a medida (ficha) e o gerador dos programas (`N432-scripts/opt.py`). A causa não está provada. Próximo passo: o `-ftime-report` e o `.ll` editado à mão, na ficha.
- **SSA ligada por padrão (#27). Base: nenhuma, sem código.** Ficha `SSA27.md`, medida `s27.sh`. Próximo passo: provar os pontos 1 a 3 da ficha.

Mensagem da JS133:

```
JS production: a generic constant that is only instantiated is not built (JS133)

A `const` local that holds a generic function was declared even when every
reading of it instantiates the function in a constant of its own. The
declarations that nothing reads are dropped in one pass over the block.

Closes #32
```

## Resultado errado, primeiro da fila
- **JS407 (#675). Sem código.** Produção `-O1` e `-O2`: `<int>[...l]` com `List<dynamic>` não confere os elementos. Causa, regra, lugares e previsto estão na ficha. Próximo passo: escrever a função dos argumentos `dynamic` e trocar a condição do `Spread`. Caso 1424 numerado e não criado; o programa e a resposta das VMs estão em `JS407-scripts/`. Não depende de medida para entrar.

## Já no main
JS85, JS142, JS158 (teste), JS230, JS241, JS243, JS244, JS253, JS263, JS271, JS355, JS361, JS364, JS369, FE79, FE102, CLI01, CLI04, N143, UP205, UP212, UP266, UP267 e os oráculos de 1352, 1353, 1366, 1380, 1381 e 1392. A FE91 não teve diff próprio.

## Ideias sem ficha
- CLI12: `dev` e `serve` não observam o arquivo de pacotes. Número reservado, sem issue.
- Um programa atrás de um link resolve `..` a partir da pasta real. Não medido.
- `l[this.i]` conferido em `-O2`: 1,40 vez o dart2js, medido com a máquina em uso. Medir sozinho antes de abrir issue.
- JS352, a tabela de tempo da JS241 e da JS243, e as medidas da #350 (JS273).

## Testes pedidos
Nenhum na fila. As duas medidas que esperavam (JS308 e JS35) foram canceladas sem rodar.
