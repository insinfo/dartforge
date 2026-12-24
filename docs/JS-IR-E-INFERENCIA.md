# IR do JavaScript de produção: SSA e inferência

O perfil de produção tem dois geradores. O **emissor direto** (`crates/emit_js`,
`FnEmitter`) escreve o JavaScript a partir da árvore. O **SSA** (`crates/js_ir` e
`crates/emit_js/src/ssa`) é o porte do caminho do dart2js (SDK 3.14.5,
`pkg/compiler/lib/src/ssa`): Kernel, grafo, otimizações, JavaScript.

O SSA entra **por função**. O que ele não cobre é recusado com um motivo, e a
função fica com o emissor direto. Uma recusa nunca vira um palpite: na dúvida,
recusa.

**Está desligado por padrão**; `DARTFORGE_JSPROD_SSA=1` liga. Desligado, o emissor
direto escreve tudo, como antes. O que falta para ligar está em
[Para ligar por padrão](#para-ligar-por-padrão).

## Caminho de uma função

| Etapa | Aqui | No dart2js |
|---|---|---|
| Árvore e tipos → forma de Kernel | `js_ir/src/lower.rs`, `kernel.rs` | CFE com `kernel/dart2js_target.dart` |
| Conferência da forma | `js_ir/src/verify.rs` | `pkg/kernel/lib/verifier.dart` |
| Kernel → grafo, com funções pequenas escritas no lugar | `js_ir/src/build.rs` | `ssa/builder.dart` |
| Simplificação, valores repetidos, leituras de memória repetidas | `js_ir/src/assemble.rs` | `ssa/optimize.dart` (`SsaInstructionSimplifier`, `SsaGlobalValueNumberer`, `SsaLoadElimination`) |
| Código morto | `js_ir/src/opt.rs` | `SsaDeadCodeEliminator` |
| Conferência do grafo | `js_ir/src/verify_graph.rs` | `ssa/validate.dart`; aqui também confere que todo campo é lido de quem o tem |
| Grafo → JavaScript | `emit_js/src/ssa/generate.rs` | `ssa/codegen.dart`, `ssa/codegen_helpers.dart` |

A forma de um campo (propriedade simples, acessor, `late`) vem só de
`crate::module::field_form`. O texto de cada operação vem do `FnEmitter`: nomes,
formas de armazenamento e ajudantes têm uma fonte só.

## O grafo

O dart2js guarda blocos básicos e, ao lado, a estrutura do fonte, porque precisa
dela para escrever sem `goto`. Aqui a estrutura **é** o grafo: `if`, laço, bloco
com rótulo e `try` são nós que possuem regiões (`graph.rs`).

- Uma região vê o que vem antes do nó que a possui. A árvore de dominadores é o
  aninhamento, e nenhum passo precisa calculá-la.
- `Break` leva os valores dos `Phi` escritos logo depois da estrutura;
  `Continue` leva os dos parâmetros do laço.
- Quase todas as simplificações acontecem quando o nó entra, porque tudo que o
  domina já está pronto. Só o que depende do que vem depois (código morto) é um
  passo separado.

## O que preserva a semântica

- **Efeitos.** Cada operação diz o que escreve e o que lê entre campos, índices e
  estáticos (`effects.rs`, porte de `universe/side_effects.dart`). Uma chamada
  escreve e lê tudo.
- **Memória.** Um valor lido de um campo vale até um nó que possa escrever esse
  lugar. A entrada de um laço, a saída de um `try` e o começo do `finally`
  esquecem tudo.
- **Junção.** Depois de uma estrutura, só fica o que todas as saídas dela
  concordam.
- **`try`.** Uma variável escrita num `try` mora numa célula, e não num valor: o
  `finally` a vê onde quer que o corpo tenha parado.
- **Exceções.** Um nó que pode lançar não é removido nem movido. Só a leitura
  de um campo que nunca muda sai de um laço, e só quando não pode lançar no
  lugar para onde vai.
- **O que um teste garante.** A leitura de um campo depende de o objeto ter esse
  campo, e não só de não ser `null`: outra classe pode ter um acessor com o mesmo
  nome. Quando essa garantia vem de um teste, de uma promoção ou de um cast sem
  checagem, e não do próprio valor, a leitura passa por um nó `Known` (o
  `HTypeKnown` do dart2js). O `Known` só sai de um laço até onde a garantia já
  valia antes dele, e a leitura não sai sem o `Known`. Ele não gera código.
- **Código não alcançado.** O que vem depois de uma saída (os argumentos depois
  de um que sempre lança) não entra em região nenhuma. Nada o vê, e ele não
  altera o que se sabe da memória.
- **Texto e `+`.** Uma concatenação começa com `""` quando a primeira parte é um
  `bool`. Isso é decidido pelo tipo da parte, nunca pelo começo do código dela.
- **Escrita no lugar de uso.** Um valor usado uma vez só é escrito no uso quando
  nada entre os dois pode afetá-lo (`is_movable`, `absorb`).
  Escrito o texto, a ordem do que se pode observar é comparada com a do grafo em
  toda função; se não for a mesma, a função é recusada (`ssa: order`).
- **`null` e `undefined`** são o mesmo valor para o Dart. `Op::Identical` só vira
  `===` quando um dos lados não pode ser nenhum dos dois.

## Funções escritas no lugar da chamada

A regra é a do dart2js (`InlineWeeder`, `ssa/builder.dart`), em `js_ir/src/inline.rs`:
contam-se os nós do corpo na forma de Kernel, antes de simplificar. O limite é 15
mais 3 por parâmetro; dentro de um laço, 34 mais 4 por parâmetro.
`dart2js:prefer-inline` dispensa o limite. Dentro do valor de um `throw` nada é
escrito no lugar, porque esse código quase nunca roda.

Só entra o membro que a chamada certamente alcança (`Host::single_target`).
Ficam de fora corpos com laço, `try` ou closure e membros de classe genérica.

## O que é recusado, e por quê

A recusa sai de uma passada pelo corpo, antes de haver grafo (`build::covers`), e
por isso quase não custa.

| Construção | Motivo |
|---|---|
| Closure, função local, tear-off, construtor | falta o porte da conversão de closures: variável capturada precisa de uma caixa quando muda |
| `catch`, `rethrow`, `for`-`in`, `switch` | sem nó no grafo |
| Literal de coleção, de registro ou de tipo; constante que não é literal nem nome | sem nó no grafo |
| `super`, acesso dinâmico, chamada de um getter | sem nó no grafo |
| Membro de extensão ou de tipo de extensão | falta o lowering, com as regras de interoperabilidade |
| `async`, `sync*` | precisam da máquina de estados |
| Objeto do SDK, ou chamada que o emissor trata de modo próprio | a forma de criar ou chamar é do emissor direto |
| `ssa: order` | o texto não roda na ordem do grafo. É um defeito do SSA, não uma falta: nenhum caso conhecido |

## Valores

`js_ir/src/value.rs` é o domínio dos valores abstratos: conjuntos de tipos
primitivos e de classes instanciadas. `declared.rs` dá o conjunto de um tipo
estático, `numbers.rs` o do resultado de cada operador, e `global.rs` define o
que a inferência global responde.

**Campos.** O SSA pergunta "que valores este campo pode ter?" num lugar só,
`World::field` (`assemble.rs`). Hoje responde `emit_js/src/ssa/fields.rs`, para
campos privados de tipo `Object?`, `Object` ou `dynamic`; a inferência global
portada o substitui sem mudar o resto. A resposta soma:

| Origem | Como conta |
|---|---|
| Declaração sem valor inicial | `null` |
| Inicializador, lista de inicializadores, `=` e `??=` | o conjunto do tipo estático do valor |
| Parâmetro `this.x`, `op=`, `++`, variável de `for`-`in` | qualquer valor |
| Escrita dinâmica, ou por um setter | alcança todos os campos do nome na biblioteca |
| Escrita por outra classe com o mesmo campo | alcança o campo se alguma classe instanciada tem os dois |
| `undefined` do JavaScript | é `null` no domínio |
| `late` | não é analisado: o campo tem o conjunto do seu tipo |

Dart não tem tear-off de setter, e um nome privado só é escrito na biblioteca
dele.

## Como conferir

- `DARTFORGE_JSPROD_SSA_VERIFY=1` confere cada grafo. O fuzzer liga; numa compilação
  de depuração, como a dos testes, já vem ligado.
- `DARTFORGE_JSPROD_SSA_REPORT=arquivo` lista cada função: aceita, ou o motivo da
  recusa. `DARTFORGE_JSPROD_SSA_DUMP=1` acrescenta a forma de Kernel.
- `scripts/fuzz-js-ssa.py` gera programas e compara VM, SSA ligado e SSA
  desligado; `--reduce SEED` reduz uma falha.
  Quando os dois JavaScripts concordam e a VM não, o `dart2js -O2` do mesmo SDK desempata,
  chamada por chamada. Igual a nós (`vm-differs`): só é relatado. Igual à VM
  (`both-wrong`), ou diferente dos dois (`three-differ`): reprova.
- `scripts/mutate-js-ssa.py` põe 19 defeitos no SSA, um por vez. O gerador só
  serve de prova enquanto acusa todos. Com `--no-verify`, só a saída dos programas
  conta, sem o verificador do grafo.
- `scripts/prove-js-ssa.sh` faz a prova inteira com o SSA ligado: corpus em `-O2`,
  `-O3` e `-O4`, programas aleatórios, defeitos e, com `NGX_NEXT=dir`, os fluxos
  do ngx_next no navegador.
  Ele liga o verificador do grafo e para com erro se `DARTFORGE_JSPROD_SSA_VERIFY`
  pedir outra coisa: um grafo inválido pode imprimir o mesmo que a VM.
- `cargo test -p dartforge-emit-js-production --test ssa -- --ignored` é a versão
  curta: os casos do SSA no corpus e 40 programas aleatórios.
- `corpus/js/383` a `388`, `400` e `405` a `407`: casos do SSA.

### Defeito conhecido da VM

É a única diferença da VM que o gerador acha hoje. Um `return` pendente é
substituído pelo de um `try` interno, mesmo quando o `finally` interno sai com
`break` e abandona esse segundo `return`:

```dart
int f() {
  try {
    return 1;
  } finally {
    a:
    {
      try {
        return 2;
      } finally {
        break a;
      }
    }
  }
}

void main() => print(f());
```

O certo é `1`. VM 3.6.2 e VM 3.14.5: `2`. dart2js 3.6.2 e 3.14.5 em `-O0`, `-O2`
e `-O4`, e dartforge com o SSA ligado e desligado: `1`.

## Para ligar por padrão

O critério: nenhum cenário do ngx_next mais lento no Chrome, com todos na mesma
página, contra o emissor direto. Hoje não passa. SSA contra o emissor direto,
`-O4`, 12 rodadas intercaladas.

Esta tabela foi medida com `DARTFORGE_JSPROD_THIS=0` nos dois lados, ou seja, sem
o passe `alias_this`. A medição que decide ligar por padrão usa o passe como ele
estiver no compilador, também nos dois lados.

| Cenário | Mediana | Faixa |
|---|---|---|
| tree update | −12,3% | −15,2..−6,2 |
| tree detect | −2,4% | −5,7..+0,3 |
| tree create | −1,0% | −2,6..+1,7 |
| table create | −2,9% | −4,3..−1,2 |
| table update | +1,3% | −1,0..+4,8 |
| **table detect** | **+14,0%** | +10,7..+28,9 |
| **rows select** | **+12,9%** | +2,4..+18,2 |
| rows swap | +4,8% | −1,2..+8,6 |
| rows remove | −2,5% | −12,6..+0,6 |
| rows detect | +6,1% | −17,9..+8,3 |

Sozinhos na página, os dois piores são mais rápidos com o SSA: `table detect`
−3,4% (−4,4..−1,7) e `rows select` −13,2% (−15,1..−9,8). A piora vem do que o V8
decidiu nos cenários anteriores, e não do trabalho que o código faz.

Falta:

1. closures, com as variáveis capturadas como no dart2js (`reconcile`);
2. ler um campo `late` no lugar, com a checagem, em vez de chamar o getter;
3. a inferência global no lugar de `ssa/fields.rs`;
4. explicar o tamanho: o synth1000 fica 0,7% menor, e 1,2% maior em gzip.

Custo de compilação no synth1000 em `-O4`, com o SSA ligado: +10% de instruções e
+4% de tempo.
