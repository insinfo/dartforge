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
  `finally` e o `catch` a veem onde quer que o corpo tenha parado.
- **`catch`.** As cláusulas viram testes de tipo em ordem sobre o valor
  apanhado (`Caught`), e o fim sem cláusula que sirva lança de novo o mesmo valor
  (`Rethrow`), com o rastro original. O valor apanhado pode ser qualquer um: o
  JavaScript lança o que quiser, `null` também. O `Rethrow` diz de qual `try` é, e
  o verificador exige que esteja dentro do `catch` dele. Nada se sabe da memória
  na entrada do `catch`, na do `finally` e depois da estrutura.
- **`for`-`in`.** No grafo é o que a linguagem define: `iterator`, `moveNext()` e
  `current`, os três com o efeito de uma chamada qualquer. A escolha da forma é do
  gerador e é a do emissor direto (`open_array_walk`): *array* por índice, com o
  tamanho comparado a cada passo, ou o iterador do Dart. Uma leitura não passa de
  uma volta para outra nem quando o laço é por índice.
- **Escrita em campo.** Só vira `campo = valor` quando o valor cabe no campo. Num
  campo covariante (o tipo declarado cita um parâmetro da classe) o objeto pode
  ter um tipo mais estreito que o do receptor: `Box<num> b = Box<int>()` aceita
  `b.v = 1.5` na análise e a escrita tem de lançar `TypeError`. A escrita sem
  checagem fica para `this` e para o objeto criado ali mesmo; o `this` guardado
  numa variável de tipo mais largo não conta como `this`. Nas outras, o texto é o
  do emissor direto, com a checagem dele. Vale para `=`, `op=`, `++` e `??=`, e
  para o campo `late`, o herdado e o que veio de um mixin.
- **Parâmetro.** Vale o tipo declarado, em todos os níveis. Só o JavaScript pode
  chamar uma função com um argumento de outro tipo, e só uma que perdeu o tipo de
  função. Em `-O1` e `-O2` essa função confere os argumentos na entrada
  (`entry_checks.rs`, JS58 em `PENDENCIAS.md`); em `-O3` e `-O4` o programa
  promete que eles estão certos, como no dart2js.
- **Criação de objeto.** É uma chamada ao construtor escrito pelo emissor
  direto, com o efeito de uma chamada qualquer. A ordem entre inicializadores,
  `super` e corpo é a dele. O grafo só cuida da ordem dos argumentos.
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
Ficam de fora corpos com laço, `try` ou closure e, numa classe genérica, os
membros em que um parâmetro de tipo aparece: aqui ele não teria valor.

Uma função que sempre lança (`throwsAlways`) também fica de fora. Ela roda no
máximo uma vez, e o corpo dela só deixaria maior a função em volta. O que vem
depois da chamada não roda (`Op::Unreachable`), e o grafo sabe disso.

### Regra testada e descartada: funções que só repassam

A ideia era escrever no lugar, sem contar no limite, toda função que só repassa
os parâmetros para outra chamada. A regra não é do dart2js. Ela reduz as chamadas
de `refreshView` (de 15 para 13 no último código do TurboFan), mas não o tempo.
`table detect` contra o emissor direto, `-O4`, `DARTFORGE_JSPROD_THIS=0`:

| Texto | SSA | SSA com a regra | Cópia do emissor |
|---|---|---|---|
| nomes encurtados | +11,6% | +2,5% | — |
| minificado, nomes mantidos | +1,0% | +1,3% | 2,3% |
| legível | +8,8% | +16,4% | 1,8% |

No texto legível, a regra também piora `tree detect` (+4,9%), `rows select`
(+9,6%), `rows swap` (+7,1%) e `rows detect` (+8,2%).

A primeira linha veio de outra medição, com 12 rodadas de 3 cargas. As duas
últimas são de 8 rodadas de 2 cargas, intercaladas. JavaScript idêntico já
variou 14,5% entre cargas, então a diferença entre a primeira e a segunda linha
não pode ser atribuída aos nomes. O que decide é que a regra não ganha em
nenhuma forma medida com cópia, e perde na legível.

A hipótese de que os nomes encurtados causam a perda também foi testada e
descartada. Nas mesmas rodadas, `table detect` com o SSA perde 16,5% com nomes
encurtados, 15,2% com nomes mantidos e 18,8% sem a compressão.

## As formas do emissor direto

O emissor direto escreve muitas operações sem chamada. O SSA cobre as mesmas
funções, então não pode voltar à chamada: cada forma perdida aqui é uma perda no
navegador. O emissor escolhe a forma pela árvore da função (o tipo e o nome do
operando); o SSA não tem essa árvore no gerador e decide pelo grafo.

Formas que o SSA não fazia e agora faz. A função é a de
`corpus/js/410_ssa_formas_do_emissor.dart` cujo texto mudava:

| Forma (chave `DARTFORGE_JSPROD_`) | Função | O que o SSA escrevia |
|---|---|---|
| `NONNEGATIVE_SHIFTS`: `x >>> 1` | `shifted` | `dart.shrCount(x, 1)` |
| `NONNEGATIVE_REMAINDER`, `COUNTER_MODULO`: `x % m` | `shifted`, `remainders` | `x[$modulo](m)`, `(x % 5 + 5) % 5` |
| `INSTANCEOF`: teste de classe sem objetos é `false` | `kindOf` | `o instanceof Missing` |
| Cast sem checagem é o próprio valor | `throughCast` | `trustedCast(...)` |
| `IDENTITY_GUARD`: `a === b \|\| f(a, b)` | `compared` | `f(a, b)` |
| `PRIMITIVE_EQUALS` de tipos diferentes, com `null` | `ofOtherKinds` | `dart.equals(a, b)` |
| `INLINE_ACCESSORS` em classe genérica (getter, setter, corpo vazio) | `boxed` | a chamada |
| `PROVEN_ARRAYS`: `.push` por getter, campo de `this` ou lista global | `boxed`, `count` | `l[$add](v)` |
| `THIS_FIELDS` quando outra classe implementa o nome | `count` | o getter do campo |
| `THIS_FIELDS` em classe genérica: o campo final é lido uma vez | `turn` | `this._data` seis vezes |
| Membro de uma variável de tipo promovida (`X & Data`) | `flagsOf` | `dart.dsend`, `dart.dload` |
| `CHECKED_READS` quando o receptor é uma chamada | `letter` | `textAt(n)[$_get](i)` |
| `PREFER_INLINE` em função com checagens próprias | `unchecked` | `changedInPlace(a, b)` |

As outras:

| Situação | Formas |
|---|---|
| Igual: a função do emissor que escreve o texto é a mesma | `NATIVE_LENGTH`, `INT_PARITY`, `LITERAL_MODULO`, `LITERAL_SHIFTS`, `MASK`, `NON_NULL_CASTS`, `NUMBER_TESTS`, `NUMBER_IDENTITY`, `STR_PRIMITIVES`, `INDEX_SET`, `COMPACT_INDEX_SET`, leituras `LATE_*`, `CONST_*`, `FOLD_CONST_*`, `EAGER_ENUMS`, receitas de tipos |
| Outro caminho: o SSA chega à mesma forma, ou a uma melhor | `STRING_SEARCH` e `codeUnitAt` (`sdk_call`), `IDENTICAL_LITERALS` e `IDENTICAL_NON_NULL` (`Op::Same`, `Op::IsNull`), `INDEXED_LOOPS` (`Op::Walk`), `PREFER_INLINE` e acessores (escritos no grafo) |
| Não faz: a função é recusada e fica com o emissor direto | `TYPED_LOOPS` (`ssa: loop over a typed list`), `BARE_LOOP_LISTS` (literal de lista), `SYNC_ASYNC_BODIES`, `ASYNC_MACHINE`, `TYPED_BIND` (closure), `UNANSWERED_CALLS` (acesso dinâmico), `PRINT_LINE` |
| Não se aplica: vale para a classe ou para o programa, e não para o corpo | `FINAL_SETTERS`, `EMPTY_SUPER_CALLS`, `TOSTRING_FORWARDER`, `ALIAS_SIGNATURES`, `VARIANCE`, `OBJECT_GUARD`, `LATE_INITIALIZERS`, as chaves de `sdk_patches.rs` |
| Não se aplica: passada sobre o texto pronto, igual para os dois | `INLINE`, `INLINE_FORMS`, `COMPRESS`, `FLATTEN`, `UNWRAP`, `SHAPES`, `CONSTRUCTOR_THIS`, `THIS`, `MANGLE`, `PROPS` |
| Desligada por padrão | `FRESH_LIST_APPEND`, `FRESH_LIST_APPEND_CLOSED` |

**Por que o resto pode ser o do JavaScript.** `js_ir/src/kinds.rs` calcula, sobre o
grafo inteiro, que tipos de número cada valor pode ter, começando de "nenhum" e
somando até nada mudar, com as regras de `numbers.rs`. `x % m` só fica nu quando
`x` não pode ser negativo nem `-0`: `-0 % 5` é `-0` em JavaScript e `0` em Dart.
`>>>` só vale para um valor nunca negativo.

**O que impede a volta.** `no_form_of_the_direct_emitter_is_lost`
(`emit_js_production/tests/ssa.rs`) lê o texto de cada função da primeira tabela
com o SSA ligado e desligado. Uma forma nova do emissor direto entra no programa
410 e nesse teste.

## O que é recusado, e por quê

A recusa sai de uma passada pelo corpo, antes de haver grafo (`build::covers`), e
por isso quase não custa.

| Construção | Motivo |
|---|---|
| Closure, função local, tear-off, construtor | falta o porte da conversão de closures: variável capturada precisa de uma caixa quando muda |
| `switch`, `await for` | sem nó no grafo |
| Literal de coleção que não é `const [...]` de literais, literal de registro ou de tipo; constante que não é literal nem nome | sem nó no grafo |
| Objeto de *factory*, de `enum` ou de tipo de extensão | a forma de criar é do emissor direto |
| `super`, acesso dinâmico, chamada de um getter | sem nó no grafo |
| Membro de extensão ou de tipo de extensão | falta o lowering, com as regras de interoperabilidade |
| `async`, `sync*` | precisam da máquina de estados |
| Chamada que o emissor trata de modo próprio | a forma de chamar é do emissor direto |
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
  desligado; `--reduce SEED` reduz uma falha. Um programa em cada três tem duas
  bibliotecas que se importam, com herança e `implements` entre elas e os mesmos
  nomes privados nas duas: campo, método, getter e setter, construtor, `super._x`
  e `noSuchMethod`. Um `_x` de cada biblioteca é um membro diferente, e toda busca
  de membro pelo nome recebe a biblioteca do acesso (`Ctx::lookup_member`).
  Classes genéricas vistas por um tipo mais largo recebem escritas que cabem no
  tipo estático e não cabem no objeto.
  Quando os dois JavaScripts concordam e a VM não, o `dart2js -O2` do mesmo SDK desempata,
  chamada por chamada. Igual a nós (`vm-differs`): só é relatado. Igual à VM
  (`both-wrong`), ou diferente dos dois (`three-differ`): reprova.
- `scripts/mutate-js-ssa.py` põe 34 defeitos no SSA, um por vez. O gerador só
  serve de prova enquanto acusa todos. O 36 aparece em poucos programas: em 4 de
  30 com uma semente e em nenhum de 30 com outra. A taxa dele numa amostra maior
  não foi medida, porque há um caso fixo do corpus, o `413`, que o acusa com
  qualquer semente (`FIXED`). Com `--no-verify`, só a saída dos programas conta,
  sem o verificador do grafo. Aí o 16 não aparece: o gerador nota a ordem
  errada (`ssa: order`) e devolve a função ao emissor direto.
- `scripts/prove-js-ssa.sh` faz a prova inteira com o SSA ligado: corpus em `-O2`,
  `-O3` e `-O4`, programas aleatórios, defeitos e, com `NGX_NEXT=dir`, os fluxos
  do ngx_next no navegador.
  Ele liga o verificador do grafo e para com erro se `DARTFORGE_JSPROD_SSA_VERIFY`
  pedir outra coisa: um grafo inválido pode imprimir o mesmo que a VM.
- `cargo test -p dartforge-emit-js-production --test ssa -- --ignored` é a versão
  curta: os casos do SSA no corpus e 40 programas aleatórios.
- `corpus/js/383` a `388`, `400` a `402`, `405` a `407`, `409` e `410`: casos do SSA.
  `411` a `413`: os mesmos nomes privados em duas bibliotecas. `415`: a escrita em
  campo covariante. `416`: a mesma, nos campos que o dartdevc 3.6.2 não
  checa: o de um mixin e o `covariant` que uma subclasse declara de novo.

### Defeito conhecido da VM

É a única diferença da VM que o gerador acha hoje. Um `return` pendente é
substituído pelo de um `try` interno, mesmo quando o `finally` interno sai com
`break`, ou lança, e abandona esse segundo `return`:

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

O critério: nenhum cenário do ngx_next com a faixa inteira acima da cópia do
emissor direto, no Chrome, com todos os cenários na mesma página. Passa. `-O4`, 12
rodadas de 2 cargas intercaladas, contra o emissor direto. A faixa é o intervalo
de 95%.

| Cenário | SSA, nomes encurtados | SSA, nomes mantidos | Cópia do emissor | dart2js 3.14.5 |
|---|---|---|---|---|
| tree detect | −6,3% (−7,5..−5,8) | −6,5% (−7,4..−4,0) | 1,4% | −0,1% |
| tree update | −17,6% (−19,5..−16,9) | −17,7% (−19,1..−16,0) | 3,0% | −19,9% |
| tree create+destroy | −5,7% (−6,4..−4,9) | −4,6% (−5,7..−3,7) | 0,8% | −15,8% |
| table update | −7,1% (−8,8..−6,1) | −6,7% (−7,7..−5,7) | 1,8% | −27,6% |
| table detect | −9,8% (−11,8..−8,8) | −10,1% (−11,9..−9,4) | 1,5% | −25,4% |
| table create+destroy | −5,8% (−6,5..−4,9) | −4,6% (−5,8..−3,5) | 0,8% | −18,5% |
| rows select | −10,5% (−11,5..−8,2) | −8,1% (−9,9..−6,4) | 1,8% | −31,4% |
| rows swap | −14,4% (−14,9..−14,0) | −14,0% (−14,9..−13,9) | 1,2% | −24,9% |
| rows remove | −12,7% (−13,6..−11,9) | −12,4% (−13,6..−12,4) | 1,2% | −25,2% |
| rows detect | −16,9% (−17,9..−15,8) | −16,9% (−17,9..−15,0) | 2,6% | −22,7% |

O dart2js 3.14.5 ainda é mais rápido que o SSA em oito dos dez cenários. Em `tree
update` as faixas se cruzam, e em `tree detect` o SSA é mais rápido.

Antes das formas do emissor direto, `table detect` perdia 16,5% e `rows select`
8,1%, embora sozinhos na página fossem mais rápidos com o SSA. No perfil da página
inteira, `JSArray.add` passou de 0 para 49 µs por operação. O V8 o embutia, mas
`add` lê `fixed$length` num ponto só para todas as listas do programa, e essa
leitura já tinha visto quatro formas de lista. Escrito como `.push`, some do
perfil. As correções foram medidas juntas: a parte de cada uma não foi separada.

Falta:

1. closures, com as variáveis capturadas como no dart2js (`reconcile`);
2. ler um campo `late` no lugar, com a checagem, em vez de chamar o getter;
3. a inferência global no lugar de `ssa/fields.rs`;
4. explicar o tamanho em gzip, maior com o SSA.

Custo de compilação no synth1000 em `-O4`, com o SSA ligado: cerca de 9% mais
instruções e 3% mais tempo; na memória, nenhuma diferença clara.
