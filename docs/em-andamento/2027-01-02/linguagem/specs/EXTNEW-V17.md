# EXTNEW: o construtor escrito `new` (FE87, FE88, FE89, JS238, N263)

Issues que fecha: #258 (FE87), #259 (JS238), #260 (FE88), #261 (N263), #262 (FE89).

Estado: código escrito antes da regra; o diff guardado muda na implementação em dois pontos, marcados **[novo]** abaixo (`target/tmp-lang/saved/extnew-after5/extnew.diff`, sha256 `38cfb30e…`), sobre eb8cf7fec + lote 5 v17. Linhas citadas: fonte publicada em eb8cf7fec.

## 1. Causa provada

Em `extension type E.new(int v)`, `E.new` declara o construtor sem nome. O parser guarda o nome como foi escrito, em `ExtensionTypeDecl::constructor = Some("new")`. O construtor primário não é um elemento do modelo: cada leitor olha a árvore e compara nomes por conta própria. Os construtores do corpo são elementos, e o outline já os guarda com a chave `""` (`elements/src/outline.rs:1853` e `:2065`).

- **FE87** (#258), todos os alvos. `extension type E.new(int v) {}` e `E(1)`. A inferência procura a chave `""`; `constructor_or_primary` (`types/src/inference/calls.rs:2945`) compara `et.constructor` (`new`) com `""`, responde `None`, e sai "The constructor 'E' couldn't be found". O mesmo em `const_constructor` (`const_eval/verifier.rs:496`).
- **JS238** (#259). Com `extension type E._(int v) { E.new(int v) : this._(v); }`, o emissor procura o corpo de `E.new` com a chave `new` (`emit_js/src/extension_type.rs:1141`); o modelo o tem em `""`, o `continue` pula o membro, e a chamada dá "E.new is not a function". Em `: this.new(x)`, `constructor_text` (`:1434`) passa `"new"` a `ext_type_construct`, que não acha o construtor; o corpo fica `$this = null`, sem erro.
- **N263** (#261). `E.new(1)` no executável: a função que reconhece a criação (`emit_native/src/lower/extension_types.rs:245`) compara `primary_name` (`""`) e as chaves do modelo com `new`; não reconhece, a chamada segue como estática comum e para em "static call `new`" (`calls.rs:785`). `: this.new(x)` (`:530`) cai em "redirected constructor not found" (`:555`). `const E.new(1)` passa por `expressions.rs:1863` com o mesmo nome cru.
- **FE88** (#260), só `analyze`. `typedef A = E; const a = A(1);`. `extension_type_named` (`const_eval/evaluation.rs:2772`) só segue o alias quando `for_compile`; no `analyze` responde `None`, a criação cai na regra geral e dá `const_eval_method_invocation`. `const f = E.new;`: `extension_primary_tearoff` (`:2688`) sai logo quando não é compilação, a leitura fica sem valor e dá `const_initialized_with_non_constant_value`.
- **FE87, com prefixo de importação [novo]**, todos os alvos. `import 'e.dart' as p; const a = p.E(1);`. `creation_via_extension_primary` (`const_eval/evaluation.rs:3068`) trata todo `X.nome(…)` como "construtor `nome` de `X`" e pergunta o que `p` é. `p` é um prefixo, `extension_type_named` responde `None`, e sai `const_eval_method_invocation`. A inferência já gravou, no nó inteiro `p.E`, a declaração (`record_reference`, `inference/calls.rs:2868`); `forwarded_call` (`evaluation.rs:4214`) já olha o nó inteiro antes, e esta função não. O mesmo vale para `E<int>(1)`: o alvo é `TypeArguments`, que a função não conhece. O diff guardado não corrige isso: o programa c16 desta especificação mostrou a falta.
- **FE89** (#262), só em biblioteca de linguagem 3.6, ao compilar. `class B extends A { B(super.x) : super.new(); }`. `super_constructor` (`inference/functions.rs:1845`) devolve `None` para a chave `new`, para imitar o analisador 3.6.2; `super_parameters` lê `None` como "sem parâmetros" e recusa cada `super.x`. Com a referência 3.13 em diante `super_parameters` sai antes de conferir (`v313`, `:1909`), e o efeito é o contrário: `class A { A(); } class B extends A { B(super.x) : super.new(); }` é inválido e passa, na compilação e no `analyze`. O CFE e o `dart analyze` 3.14.5 recusam (programas s1, s4 e s8).

## 2. Como o oficial faz

O CFE troca `new` por `''` ao guardar e ao procurar. Ao guardar: `_createConstructorName` em `front_end/lib/src/source/fragment_factory_impl.dart` (`if (name == 'new') … name: ''`). Ao procurar: `lookupConstructor` em `builder/declaration_builder.dart:97`, `source_class_builder.dart:665`, `source_extension_type_declaration_builder.dart:1018` e `type_alias_builder.dart:627`. A VM, o dart2js e o DDC recebem o Kernel já com `''`. No analisador 3.14.5 o nome guardado é `new` nos dois casos.

## 3. Regra que passa a valer

**O construtor `C` e o construtor `C.new` têm a mesma chave, a vazia, em toda procura.** `ast::constructor_key(name, names)` é a única função que dá a chave de um nome escrito; `ExtensionTypeDecl::constructor_key` a aplica ao primário. É correta porque `new` é palavra reservada: nenhum outro membro pode se chamar assim, e a gramática só o aceita depois do ponto como construtor sem nome.

- **Prefixo e argumentos de tipo [novo]:** em `creation_via_extension_primary`, o nó do alvo, sem os argumentos de tipo, é procurado primeiro: se ele nomeia uma classe ou um `typedef`, a criação é a do construtor sem nome. Só depois se lê `X.nome` como construtor `nome` de `X`. É a mesma ordem de `forwarded_call`. Não há ambiguidade: a inferência só grava uma declaração no nó inteiro quando ele é um nome com prefixo.
- **FE88:** no `analyze`, a criação e a leitura do construtor primário, também por alias, são constantes, como na compilação.
- **FE89 [novo]:** `super.new()` é `super()` sempre, menos no `analyze` com referência `V3_6`, em que `super_constructor` continua a devolver `None`, porque o analisador 3.6.2 dá o erro (UP138). A condição passa de `!for_compile` a `!for_compile && reference == V3_6`. Com isso o `analyze` da linguagem nova confere `super.x` como o 3.14.5.

Não vale para mostrar um nome: as mensagens continuam com o nome escrito.

## 4. Lugares

| Lugar | Muda? |
|---|---|
| Parser e árvore | Não: o nome escrito fica, porque os lints (`unnecessary_constructor_name`) e o editor precisam dele |
| `elements/outline.rs` | Não: já usa a chave vazia |
| `analysis/duplicates.rs:776` e `:781` | Não: já trata `new` como o sem nome, e por isso `E.new` com `E` no corpo já era "duplicado" |
| `analysis/members.rs:1025` | Não: compara com nomes de parâmetros de tipo, que não podem ser `new` |
| `inference/functions.rs:702`, `:949`, `:1681`, `:1759` | Não: já trocam `new` pelo sem nome |
| `inference/calls.rs`, `const_eval/verifier.rs`, `const_eval/evaluation.rs` | Sim (FE87, FE88) |
| `const_eval/potential.rs:154` | O texto não muda, mas a resposta no `analyze` muda junto com `extension_primary_tearoff` |
| `inference/functions.rs:1845` | Sim (FE89), e a resposta muda também no `analyze` de referência 3.13 |
| Leitores de `super_constructor` | Um só, `super_parameters` |
| JS de desenvolvimento e de produção, -O1 a -O4, com e sem SSA, legacy | Sim, só em `emit_js/extension_type.rs`, que é comum a todos |
| AOT, JIT, `--optimize`, quatro modos de memória, Linux e Windows | Sim, no rebaixamento comum (`extension_types.rs`, `expressions.rs`); nenhum modo tem código próprio aqui |
| Poda (`crates/world`) | Não: trabalha com elementos, que já têm a chave vazia |
| `effects.tsv`, `ownership.tsv`, contratos, manifesto, `sdk_patches.rs`, `production_levels.tsv` | Não: nenhum arquivo do SDK muda, e nenhum caso depende de verificação retirada |
| Outros leitores do nome do primário nos emissores (`expressions.rs:442`, `:455`, `:1395`, `:1453`, `:1715`, `mod.rs:1167`; `call.rs:1605`) | Não mudam de texto: já trocam `new` por `""` antes de perguntar. O que muda é a resposta de `primary_name`, que era `new` só em `E.new` declarado assim |
| Bibliotecas dos SDKs 3.6.2 e 3.14.5 | Nenhuma escreve `extension type X.new(`, `: this.new(` ou `: super.new(`. No cache local de pacotes públicos só há `: super.new()` sem `super.x`, num teste do analisador |

## 5. Resultado previsto antes de rodar

- **Casos 986 a 991:** iguais à VM 3.6.2 em todos os modos.
- **Passam a ser aceitos ao compilar:** os programas de FE87, JS238, N263 e FE89.
- **Passam a ser recusados ao compilar:** nenhum que o CFE aceite. Em linguagem 3.13 em diante, `super.x` com `super.new()` cujo construtor não tem esse parâmetro passava em silêncio e agora é recusado.
- **Textos do `analyze` que mudam:** saem `const_eval_method_invocation` e `const_initialized_with_non_constant_value` de constantes feitas com o primário por alias ou lidas de `E.new`. No lugar podem aparecer os erros que a constante certa tem (elementos iguais num conjunto, por exemplo).
- **Texto gerado:** idêntico em todo programa que não escreve `.new` em extension type. Tamanho, memória, tempo de execução e de compilação: iguais (a troca é uma comparação de nome por procura de construtor).
- Previsão por programa, escrita antes de qualquer rodada: `fichas/EXTNEW-previsto.txt`; os programas estão em `fichas/EXTNEW-programas.py`.

## 6. Teste de mesa (seguido no código novo)

- **`E.new(int v)` com `E(1)`:** `constructor_key(Some(new))` = `""`; a inferência pergunta `""`; iguais; primário. Certo.
- **`E(int v)` com `E.new(1)`:** já funcionava na inferência; no nativo a chave agora é `""`. Certo.
- **Duplicado** (`E.new(int v) { E(int v) … }` e o inverso): `duplicates.rs` já dava o erro com as duas grafias. Não muda.
- **Primário com outro nome e sem construtor sem nome** (`P._`; `P(1)`, `P.new(1)`): chave `""` contra `_`: recusado, como hoje.
- **`: this(v)` dentro de `E.new` do corpo:** a chave `""` é o próprio construtor: ciclo, recusado.
- **Mixin:** em `class B extends A with M { B(super.x) : super.new(); }`, `super_constructor` com a chave `""` atravessa a aplicação de mixin e acha o de `A`. Igual a `super()`.
- **`super.new` sem construtor sem nome** (`A.n` apenas): a procura não acha, `None`, erro. Certo.
- **Construtor implícito** (`class A {}`): `Constructor::Implicit`, sem parâmetros, `super.x` recusado. Certo.
- **Factory no lugar do construtor da superclasse:** `NON_GENERATIVE_CONSTRUCTOR`, dado por outra função. Não muda.
- **Genérico e nomeado** (`A<T>(this.x, {this.y})`): o tipo de `super.x` já vinha de outra função (`:1759`), que trata `new`. Só a verificação muda.
- **Constante por alias, primário sem `const`:** `extension_primary` responde não constante: recusado.
- **Argumento não constante por alias:** o argumento é avaliado e dá o seu próprio erro. Recusado.
- **Leitura por alias genérico:** `alias_that_changes_the_class` já distingue o alias que não é simples troca de nomes; `G.new` e `A.new` continuam constantes diferentes nesse caso e iguais nos outros.
- **Alias com `?`** (`typedef A = E?; A(1)`): `extension_type_named` ignora o `?`. Pela leitura não sei se outra verificação recusa; é o programa `c8_nullable`.
- **`const dynamic d = 's'; A(d)`:** `extension_primary` avalia o argumento e não confere o tipo. Já era assim com `E(d)`; é o programa `c7_dynamic`.
- **Prefixo `deferred`:** na leitura de `p.E.new`, a pergunta do primário vem antes da do prefixo. É o programa `c15_deferred`.
- **`dynamic`, nulo, exceção, reentrada, laço e limites de número:** não entram; a mudança decide um nome durante a compilação.

## 7. Resultado dos 32 programas (oficial 3.6.2 e 3.14.5, main, main + lote 5 + diff guardado)

Nenhum programa ficou pior. As recusas falsas de c1, c3, c4, c5, c9, c10, c13, c14, s3, s5 e s7 somem. Previsões erradas: c13 é válido (previ recusado); c16 continua recusado (causa no ponto 1); s1, s4 e s8 em linguagem nova (causa no ponto 1). Diferenças de texto do `analyze` que já existiam e não são desta mudança: c2, c6, c7, c11, c12, c15, d1, d2 e d5; vão para uma especificação própria.

## 8. Código a escrever

O diff guardado, com duas trocas.

`types/src/const_eval/evaluation.rs`, corpo de `creation_via_extension_primary`:

```rust
        let u = cx.unit;
        let a = self.ast(u);
        // The declaration that `e` names: `E`, `p.E`, `E<int>`.
        let named = |e: ExprId| {
            let e = match &a.expr(e).kind {
                ExprKind::TypeArguments { target, .. } => *target,
                _ => e,
            };
            self.extension_type_named(self.resolved(u, e)?)
        };
        let (k, the_name) = match &a.expr(tgt).kind {
            // `.new(1)`, `.name(1)`: the declaration is the context's.
            ExprKind::DotShorthand { name, .. } => (named(tgt)?, Some(name.sym)),
            _ if let Some(k) = named(tgt) => (k, None),
            ExprKind::Property { target, name, .. } => (named(*target)?, Some(name.sym)),
            _ => return None,
        };
        self.extension_primary(cx, e, k, the_name, arguments, in_const)
```

`types/src/inference/functions.rs`, em `super_constructor`, no lugar do trecho do diff:

```rust
    let mut key = the_name.or(inf.sym.empty)?;
    if Some(key) == inf.sym.new_ {
        // `super.new()` is `super()`. The analyzer 3.6.2 does not find it and refuses every
        // `super.x` of the constructor (UP138); the front end and the later analyzers do.
        let unit = inf.program.class(c).decl.map(|d| d.unit);
        let old = unit.is_none_or(|u| {
            inf.program.reference(u) == dartforge_diagnostics::AnalyzerReference::V3_6
        });
        if old && !inf.table.for_compile {
            return None;
        }
        key = inf.sym.empty?;
    }
```

Casos novos no diff: no 991, `p.E(1)`, `p.A(1)` e `p.G<int>(1)` em `const`; em `types/tests/bodies.rs`, s1, s4 e s8 com a referência 3.13.

## 9. Definições abertas e conferidas (eb8cf7fec)

| Nome | Onde | O que foi conferido |
|---|---|---|
| `creation_via_extension_primary`, `extension_primary`, `extension_type_named`, `extension_primary_of`, `extension_primary_tearoff` | `types/src/const_eval/evaluation.rs:3070`, `:3185`, `:2769`, `:3164`, `:2687` | |
| `Engine::resolved`, `Engine::ast` | `evaluation.rs:327`, `:299` | devolvem `Option<&'a Resolved>` e `&'a Ast`: não prendem `self` |
| `forwarded_call` | `evaluation.rs:4196` | a mesma ordem de procura |
| `record_reference` | `types/src/inference/calls.rs:2868` | grava a declaração no nó `p.E` e `Prefix` em `p` |
| `ExprKind::TypeArguments`, `Property`, `DotShorthand` | `frontend/src/ast.rs:1056` | `target: ExprId` |
| `if let` em guarda de `match` | `emit_native/src/lower/assignment.rs:122` | já usado no projeto |
| `Interner::lookup`, `resolve` | `intern/src/lib.rs:86`, `:146` | |
| `Program::reference`, `AnalyzerReference::V3_6` | `elements/src/model.rs:911`, `diagnostics/src/lib.rs:230` | |
| `ClassElement::decl` | usado em `functions.rs`, `super_parameters` | `Option`, com `unit` |
| `constructor_key` | novo, no diff, `frontend/src/ast.rs` | |

## 10. Arquivos, funções e tabelas que mudam (fase 3)

- `crates/emit_js/src/extension_type.rs`: `primary_constructor_name`, `emit_extension_type`, `constructor_text`
- `crates/emit_native/src/lower/calls.rs`: `constructor_key`
- `crates/emit_native/src/lower/expressions.rs`: `lower_expr_internal`
- `crates/emit_native/src/lower/extension_types.rs`: `primary_name`, `creation_te`, `lower_constructor_te`
- `crates/frontend/src/ast.rs`: `ExtensionTypeDecl`, `constructor_key`
- `crates/types/src/const_eval/evaluation.rs`: `is_cfe_access`, `extension_primary_tearoff`, `behind_deferred_prefix`, `extension_type_named`, `extension_primary_of`
- `crates/types/src/const_eval/verifier.rs`: `const_constructor`
- `crates/types/src/inference/calls.rs`: `constructor_or_primary`
- `crates/types/src/inference/functions.rs`: `super_constructor`
- `crates/types/tests/bodies.rs`: `constant_modern_explicit_shorthand_constructor_defaults`, `super_parameters_with_a_written_super_new`, `MISSING`
- `docs/BUGS-DART-UPSTREAM.md`
- `docs/PENDENCIAS.md`
- `corpus/`: 986, 987, 988, 989, 990, 991
- `crates/types/src/const_eval/evaluation.rs`: também `creation_via_extension_primary`
