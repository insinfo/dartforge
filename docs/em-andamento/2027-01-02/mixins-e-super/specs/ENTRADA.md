# ENTRADA: o que um método confere ao ser chamado, em que ordem, e qual é a função destacada

Base: `main` 8e8978f1bb (local). Uma regra só para o JavaScript e o nativo. Issues: N339 (#429), N365 (#562), N400 (#557), N401 (#558), JS254 (#302), JS329 (#452), JS367 (#566). Já escritas, e de acordo com esta regra: N340, N388, N399, JS339, JS340/341, JS359, JS365, JS366, FE142.

## 1. A regra

**Numa frase:** chamar `o.m` é chamar o membro que a classe de `o` tem no CFE, que é o próprio, o da superclasse, ou um que o CFE criou nessa classe; esse membro, e não quem o chama, decide os parâmetros que confere, a ordem e a função que `o.m` destacado dá.

### 1.1 Que membro a classe tem

`ForwardingNode.finalize` (`pkg/front_end/lib/src/kernel/forwarding_node.dart:120-320`). Para cada classe e cada aplicação de mixin `C`, e cada nome:

| A implementação que `C` recebe | O membro de `C` |
|---|---|
| declarada em `C`, ou copiada da mixin | ela |
| herdada, e já confere todo parâmetro que a interface de `C` torna covariante | a da superclasse: a mesma função |
| herdada, e falta conferir algum | um **encaminhador** em `C`: confere e chama `super.m` |
| não há, e `C` tem `noSuchMethod` próprio | um **que repassa** ao `noSuchMethod`; se a superclasse já tem um que serve, o dela |

O método da classe de baixo só é criado se o da superclasse não servir. É isto que faltava na N365: o nosso criava um por classe.

### 1.2 Quais parâmetros

| Origem | Quando confere |
|---|---|
| não covariante | só numa chamada dinâmica (por `dynamic`, `Function`, `Function.apply`) |
| palavra `covariant`, escrita no membro ou num que ele substitui, na linha de `C` | sempre |
| covariante pela classe (o tipo usa o parâmetro da classe numa posição covariante) | sempre; uma chamada que conhece os argumentos de tipo do objeto pode pular |
| limite de um parâmetro de tipo do método, sem parâmetro da classe | só numa chamada dinâmica |
| limite que usa o parâmetro da classe | como o covariante pela classe |

O tipo conferido é o do parâmetro da **implementação**, com os argumentos de tipo de `C` e os da chamada. `==` com `null` dá `false` antes de tudo.

### 1.3 A ordem

`BuildArgumentTypeChecks` (`kernel_to_il.cc:2465`), `ChooseEntryPointStyle` e `BuildGraphOfFunction` (`kernel_binary_flowgraph.cc:766` e `:798`):

1. a forma (número e nomes dos argumentos, número de argumentos de tipo): `noSuchMethod`;
2. só na chamada dinâmica: limites sem parâmetro da classe; depois os parâmetros não covariantes, na ordem da declaração;
3. no método:

| O método prepara alguma coisa antes? | Ordem |
|---|---|
| não | os da classe, depois os da palavra |
| sim | os da palavra, depois os limites com parâmetro da classe, depois os da classe |

"Prepara" é: parâmetro opcional ou nomeado; parâmetro de tipo; `async`, `async*`, `sync*`; uma função dentro dele que usa um parâmetro ou `this`. Um método com limite a conferir tem parâmetro de tipo, logo prepara.

Dentro de cada grupo, a ordem é a da declaração. Um **encaminhador** e um **que repassa** seguem a mesma tabela, com a assinatura deles e a covariância de `C` (a palavra pode estar só na interface de `C`), e não têm corpo que conte. A cópia de um membro de mixin tem o corpo dele: em `class X extends S with M {}` e em `class X = S with M implements I` o que `S`, `M` ou `I` tornam covariante é conferido pela cópia; em `class X extends S with M implements I {}` o que só `I` torna covariante é de um encaminhador por cima dela (medido, `tmp-native/t/n399/mix.dart`). O encaminhador confere também os parâmetros não covariantes na chamada dinâmica: a implementação só é chamada depois de tudo.

No JavaScript a ordem é a do dart2js (`ssa/builder.dart:1949-2035`): limites na ordem dos parâmetros de tipo, depois os parâmetros na ordem da declaração, os posicionais antes dos nomeados, sem separar os dois tipos de covariância. Só o texto do erro mostra a ordem; o JavaScript não muda por ela.

### 1.4 A função destacada

`BuildGraphOfImplicitClosureFunction` (`kernel_to_il.cc:4274`): chama o membro e não confere nada a mais. Por isso:

| Pergunta | Resposta |
|---|---|
| tipo | o do membro que o objeto **roda**, com `Object?` nos parâmetros covariantes dele |
| `super.m` | o membro da superclasse da classe (ou da aplicação) que contém o código, com o tipo **dele** |
| `==` | mesmo objeto e mesmo membro do CFE. `super.m == m` é `true` quando a classe não criou um membro seu |
| quem destaca | não conta: por interface, por `dynamic`, por `this` ou por `super`, o mesmo membro é a mesma função |
| forma errada, na chamada da função | `NoSuchMethodError`, sem passar pelo `noSuchMethod` do objeto |
| argumentos de tipo que faltam | os padrão do membro; num `noSuchMethod`, a lista vazia (só os escritos) |

## 2. Os lugares

### Nativo

| Lugar | O que decide | Fica |
|---|---|---|
| `typed_entry.rs` `check_order`, `covariant_order`, `written_covariant`, `prepares_arguments` | a ordem (1.3) | **sim: o único lugar da ordem** |
| `covariance_stub`, `added_covariant`, `covariant_in_forwarder` | se `C` tem um membro criado e o que ele confere | juntar em `created_member(ctx, c, fid)` |
| `covariant_parameter`, `inherited_covariant`, `covariant_through`, `narrowed_parameters` | 1.2 | sim |
| `check_target_covariants` | a chamada direta, com os limites (N400) | sim, na mesma ordem |
| `rti.rs` `check_entry_arguments*`, `check_method_type_arguments`, `check_passed_type_argument_bounds` | emitem | passam a seguir uma lista só, com os limites dentro |
| `closures.rs` `method_tearoff_with`, `tearoff_by_selector`, `refuse_arguments`; `rti.rs` `define_method_tearoff_rti`, `tearoff_rti_variants` | 1.4 | um símbolo por membro |
| `sdk_source.rs` `call_by_selector` (`Adapter::Read`, `$d`, `$c`), `members.rs` (1988, 2149, 2196), `inheritance.rs` (209, 533-709), `extensions.rs:257`, `assignment.rs:1307` | usam os de cima | sim |
| `llvm/selectors.rs` `tearoff_key`, `$tearm`; `allocation_certificates.rs`; `sdk_module.rs` | nomes dos símbolos | acompanham |
| `runtime/src/selectors.rs` `dartforge_nsm_mismatch` | a forma | sim |

### JavaScript

| Lugar | O que decide |
|---|---|
| `own_sdk.rs` `covariance_checks`, `user_covariance_checks` | o que o próprio membro confere |
| `covariance_stubs`, `application_stubs`, `compute_setter_stubs` | os encaminhadores de uma classe e de uma aplicação |
| `module.rs` `nsm_forwarder`, `forwarder_type`, `forwarder_checks`, `covariant_parameters` | o que repassa |
| `own_sdk.rs` `reified_method_type`; `module.rs` `setMethodSignature` | o tipo da função destacada |
| `dart.bind`, `_checkAndCall`, `callMethod` (`lib.rs`, `sdk_patches.rs`, `v3_14.rs`) | 1.4, e a chamada dinâmica |

### Front end

`override_checks.rs` (`covariant_in`, `covariant_implementation`): a mesma busca da palavra, para aceitar ou recusar (FE142).

## 3. A tabela

Uma célula é (o que torna covariante) × (forma do membro) × (quem chama). As respostas foram gravadas **antes do código**, nas VMs 3.6.2 e 3.14.5 e no dart2js `-O1` e `-O2`, que concordam em todas.

| Eixo | Valores | Onde |
|---|---|---|
| o que torna covariante | nada; a palavra no próprio; herdada; na interface; só na interface da subclasse; na superclasse de uma mixin; a classe; a classe só na subclasse; repassa ao `noSuchMethod`, pela palavra; idem, pela classe | `entrada/gen.py`, `S` |
| forma | obrigatório, opcional, nomeado, genérico, dois parâmetros, operador, setter, `[]=`; cada um com e sem outra classe que o substitui | `entrada/p/*.dart` (16 programas), `K` |
| quem chama | tipada, `dynamic`, destacada, destacada por `dynamic`, `Function.apply`, `super`, `super` destacada; valor certo, errado e `null`; sem argumento; forma errada; tipo; `==` | idem |
| o método prepara os argumentos | 20 formas de corpo | `corpus/native/1311` (N399) |
| limite com parâmetro da classe | `S extends T`, `S extends num`, `S extends List<T>`, próprio e que repassa | `tmp-native/t/n399/genb.dart` (N400) |
| onde o parâmetro virou covariante em relação a quem tem o corpo | na classe do corpo; na subclasse que herda | `tmp-native/t/n399/stub.dart` (N401) |

Resposta da VM para os dois últimos (a letra é o parâmetro que o erro cita; `S`, o limite):

| Programa | `f(1,'b','c')` | `f(1,'b',2)` | `f('a','b','c')` |
|---|---|---|---|
| `f(String a, double b, int c)`, palavra em `a` e classe em `b`, só na subclasse | c | b | c |
| `g`, com `c` opcional | c | a | c |
| `f` destacada | c | b | c |

| Programa, com `String` como argumento de tipo | `(1,'b','c')` | `(1,'b',2)` | `('a','b',2)` |
|---|---|---|---|
| `a<S extends T>` | c | a | S |
| `n<S extends num>` | S | S | S |
| `l<S extends List<T>>` | c | a | S |

### O que erra hoje

| Célula | JavaScript | Nativo |
|---|---|---|
| `super.m == m`, com membro da superclasse que serve | `false` (N365) | `false` (N365) |
| tipo de `super.m`, quando a classe do objeto tem outro `m` | o dela (JS329, JS254) | certo |
| forma errada na função destacada de um membro que repassa | certo | passa pelo `noSuchMethod` (N339) |
| a mesma função por interface, `dynamic` e `super` | certo | diferentes quando há uma implementação só (N339) |
| argumentos de tipo no `noSuchMethod` | os padrão (JS367) | certo |
| ordem com limite que usa o parâmetro da classe | não se aplica | o limite antes de tudo (N400) |
| ordem num membro criado na subclasse | não se aplica | a da superclasse (N401) |
| opcional omitido num encaminhador | o padrão da implementação; o CFE passa `null` (UP58) | idem: mantido |

## 4. Quem lê o resultado depois

| Quem | O que muda |
|---|---|
| tabela de métodos (seletores) | nada na N400. Na N401 a entrada de `C` já é a que confere (`covariance_stub`): recebe a classe `C` para a ordem |
| chamada direta (`check_target_covariants`, `calls.rs:657`) | a mesma lista, sem os não covariantes |
| devirtualização, funções embutidas | só escolhem o destino; a conferência vai junto |
| certificados de alocação | o símbolo da função destacada muda na N339/N365 |
| as três memórias | a função destacada guarda o objeto, como hoje: uma referência |
| recarga | o texto novo de uma superclasse muda quem tem membro criado. A entrada de cada classe já é refeita com a tabela |
| divisão em partes, minificação do JS | sem nome novo na JS329 e na JS367 |

## 5. O código, por commit

| Commit | Dono | O quê |
|---|---|---|
| JS329, JS254 | af63 | `dart.bind` lê o tipo e os argumentos padrão da classe que tem o membro; `super.m` passa a superclasse. **Escrito** |
| JS367 | af63 | `noSuchMethod` recebe só os argumentos de tipo escritos. **Escrito** |
| N400 | a1441 | os limites entram na lista de `check_order`: `EntryCheck::Bound(i)` ou `EntryCheck::Parameter(i)`, na ordem de 1.3. Quem emite percorre a lista, sem passo próprio para os limites |
| N401 | a1441 | `check_order` recebe a classe do membro criado (`created_in`), no lugar de `forwarder`, que é um caso dela: a covariância e a palavra são procuradas a partir dela, e `prepares_arguments` não olha o corpo |
| N365, N339 | af63 | um símbolo por membro do CFE: `super.m`, `o.m` por interface e por `dynamic` dão a mesma função; a função destacada de um membro que repassa confere a forma e lança. No JS, a classe não ganha um encaminhador que a superclasse já tem |

Assinatura proposta, para os dois donos usarem a mesma:

```rust
/// What the entry of a member checks, in the order of the VM.
pub enum EntryCheck { Bound(usize), Parameter(usize) }

/// The member is that of class `created_in`, when the front end makes one there: one that
/// checks for the inherited `fid`, or one that passes the call to `noSuchMethod`.
pub fn entry_checks(ctx: &Context, fid: usize, created_in: Option<ClassId>, only_covariants: bool) -> Vec<EntryCheck>;
```

`only_covariants` tira os passos de 1.3 (2): os limites sem parâmetro da classe e os não covariantes.

## 6. O que fica de fora

- O valor de um opcional omitido num encaminhador (UP58): mantemos o padrão da implementação, que é o que o programa escreveu.
- Uma diferença de texto do erro entre a VM e o dart2js não é defeito.

## 7. Resposta à revisão do sonnet

Os cinco programas foram rodados nas VMs 3.6.2 e 3.14.5, no dart2js e no nosso compilador (0fb37c55f); estão em `deb/r21/`.

| Programa | VM | Nós | O que muda |
|---|---|---|---|
| A, um corpo herdado com duas ordens | a, b, a | a, a, a (nativo) | aceito: a N401 precisa de uma entrada própria do membro criado |
| B, `super.m == m` com membro criado | `false` | `true` (nativo) | aceito: entra na N365, um símbolo por membro |
| C, limite e palavra numa chamada tipada | cita `x` | cita `S` (nativo) | aceito: a N400 vale também no lugar da chamada |
| D, a mesma mixin duas vezes, sem `super` dentro | `true` | `true` | recusado: a previsão era `false`; nada muda |
| E, o que repassa com os dois tipos de covariância | cita `b` | cita `a` no nativo de 0fb37c55f | a N399 já trata; conferir no main de agora |

- **O nome do membro criado.** O revisor propõe a classe (`base$c@C`). Para um mesmo objeto, cada membro criado mais abaixo confere mais parâmetros que o de cima, senão não seria criado. O conjunto dos acrescentados identifica o membro, e duas classes com o mesmo conjunto dividem o código. A função destacada usa esse conjunto no símbolo.
- **PENDENCIAS com "feito" na parte JavaScript da N365:** as duas partes entram num commit só.
