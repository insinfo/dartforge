# FE111 leva 8: os últimos limites fixos de profundidade (rascunho, não revisado)

Base: `2447301e9` (aplica também em `8e8978f1b`). Diff: `incompleto/FE111-leva8.diff`. Nada foi compilado nem testado.

## O que o diff faz

- `crates/types/src/table.rs`: tira `MAX_NESTING` (512).
  - `contains_invalid` desce os componentes sem limite e não lê limites de tipo.
  - `referenced_parameters` guarda o caminho dos formais de função cujo limite está lendo; um formal já no caminho não é lido de novo.
- `crates/types/src/extension_types.rs` (`cited`) e `crates/types/src/variance.rs` (`in_non_covariant_position`): a mesma troca, do limite de profundidade pelo caminho dos formais.
- `crates/types/src/ops.rs` (`top_merge_rec`):
  - sem limite, e com o caminho dos formais cujos limites estão sendo fundidos;
  - um `?` que não sai (interseção anulável) dá `None` na hora, a resposta que o teto dava depois de 512 passos.
- `crates/types/src/const_eval/verifier.rs` (`const_forwarded_constructor`):
  - a recursão virou laço pela cadeia de aplicações de mixin;
  - o laço faz no máximo um passo por classe, como `forwards_const`, e dá `None` num ciclo.
- `crates/types/src/chain_cycle.rs` (novo): `ChainCycle`, o teste de Brent.
  - Saiu de `emit_native/src/lower/mod.rs`; o `lower` agora o importa de `dartforge_types`.
- Os laços `for _ in 0..N` de cadeia de limites ou de superclasses viram `while !cycle.repeats(x)`, com a resposta antiga no ciclo:
  - `inference/members.rs`: `resolve_to_bound` e `bound_class`;
  - `best_practices.rs`: `super_member`, 256;
  - `typed_lints3.rs`: `to_interface`;
  - `inference/functions.rs`: `in_superclass_cycle`, que agora acha também o ciclo que não passa por `c`;
  - `inference/expr.rs`: `strictly_non_nullable`, e a cadeia de 16 do `[]` sobre `void`;
  - `emit_native/src/lower/inheritance.rs`: `sdk_super_implementation`, `seen > 64`.

## Defeito visto que o diff corrige (sonda `tv20.dart`)

- Uma classe tem 21 parâmetros de tipo em cadeia sobre `void` (`T0 extends void`, `T1 extends T0` … `T20 extends T19`), e um método lê `x[0]` com `x` do tipo `T20`.
- O `dart analyze` 3.6.2 dá `use_of_void_result`.
- O nosso (`bc56af415`) dá `unchecked_use_of_nullable_value`, porque a cadeia de 16 passos de `expr.rs` para antes do `void`.
- Com 10 parâmetros os dois dão o mesmo.

## Sem defeito observável hoje

- `sup70.dart` e `it70.dart`: superclasses nativas 70 níveis acima de uma classe do SDK dão a mesma saída da VM.
- `tb70.dart`: uma cadeia de 71 limites sobre `String` dá o mesmo aviso do analyzer.

## Fora deste diff (leva 9, para fechar a #373)

Ainda há dez limites `prof > N`:
- `const_eval/exhaustiveness.rs:603` (16)
- `const_eval/verifier.rs:1746` (16)
- `display.rs:168` (32)
- `extension_types.rs:163` (16)
- `inference/expr.rs:3540` (16)
- `inference/patterns.rs:598` (16)
- `resolve.rs:1470` (64)
- `typed_lints5.rs:867` (16)
- `typed_lints5.rs:1140` (16)
- `typed_lints9.rs:108` (32)

Cada um precisa do seu argumento de término: alguns leem representação de extension type ou limite de tipo.

## Observação

`dag28.dart` tem 28 *typedefs* `Map<Tn-1, Tn-1>` em cadeia. Ele passa de 120 s no nosso `analyze` (24 níveis: 15 s), mas também na VM 3.6.2 e no `dart analyze` 3.6.2. É um percurso exponencial de tipos compartilhados, comum aos três. Não é defeito nosso diante do oficial, mas um memo por `TypeId` nos percursos puros o evitaria.
