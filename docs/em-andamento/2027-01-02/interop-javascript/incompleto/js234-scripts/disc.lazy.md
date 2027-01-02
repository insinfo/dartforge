Uma revisão (sonnet), sobre as duas partes juntas, e a leitura de a1737, dono de `native_class_by_tag!`, que não achou conflito.
| Objeção | Resposta |
|---|---|
| Um objeto sem marca responde verdadeiro a `isJsInterop`; listar os outros leitores | Aceita. A lista está na seção 3. Um leitor estava errado: o texto que o emissor escreve para nomes trocados (`body.rs` 753, `call.rs` 1872). Corrigido com `with_native_class`; já errava com objeto de outra janela |
| Acesso por símbolo com tipo estático: `super`, tear-off, padrão, `for-in`, cascata | 20 programas em que essa forma é o primeiro uso da classe (`adv/wf/first_*.dart`). Escritos, não rodados |
| `guard` pode guardar `had` indefinido, e `shield` lançaria | Não pode: `guard` passa adiante quando `!had` ou quando o membro não é configurável (`sdk_patches.rs`, `if (!had \|\| !had.configurable …) continue`), e só depois grava |
| Cada `mark` ainda percorre a tabela de classes | É verdade, como hoje na carga, e `seen` evita ler os mesmos símbolos. A primeira visita tem coluna própria na rodada de tempos |
| `window` como primeiro objeto (a1737): a cadeia tem `WindowProperties`, que não aceita propriedade nova | 14 programas (`adv/wf/window_*.dart`). Escritos, não rodados |
