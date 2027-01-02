# Estado de a49a em 02/01/2027

Bases, uma por diff. Todas são commits do `main` publicado; a aplicação na ordem dada foi testada.

| Diff | Base | Ordem |
|---|---|---|
| `pronto/ZERO`, `pronto/FE180` | `8e8978f1b` | esta |
| `incompleto/FE77` | `8e8978f1b` com ZERO e FE180 | depois deles |
| `incompleto/ORD-1` a `ORD-3` | `0fb37c55f` | 1, 2, 3 |
| `incompleto/ordenacao-antes/ORD-1` a `ORD-5` | `d0e6df1f5` | 1 a 5 |
| `incompleto/N171-R1`, `N171-R2`, `N22`, `N22-test` | `d0e6df1f5` | esta |
| `incompleto/N23` | `5d0a67645` | sozinho |
| `incompleto/MEM-1` a `MEM-7` | `c8560c357` | 1 a 7 |

**Nenhum diff desta pasta foi compilado nem testado na forma em que está.** As exceções antigas estão ditas abaixo.

## Blocos da prova com o SDK 3.14.5 (log do 2aa68f4ab)
As listas estavam certas nos seis blocos, conferidas com o CFE 3.14.5.
- **1 e 4:** já corrigidos no `main` (FE171 #647, FE170 #646).
- **2 e 3 (chaves `-0.0` e `0`):** `pronto/ZERO`. Os programas passam de `cfe_3_6_2.txt` para `specification.txt`. A recusa fica.
- **5 (`if` com condição que não é `bool`):** `pronto/FE180`, #673.
- **6 (enum com `final int x = 1 ~/ 0`, ciclo `final x = a`, `final x = [1]`):** FE177 (#669), de aad1, junto com a FE172 (#655). Não escrevi nada dela.

## Pronto
### ZERO
Feito: as duas mudanças de lista. Falta: rodar `crates/emit_js/tests/rejection.rs`. Não fecha issue.
### FE180 (#673)
Feito: regra, tabela de 15 formas recusadas e 2 aceitas, conferida na VM e no dartdevc das duas versões linha a linha. O dart2js das duas recusa o programa, mas não conferi as linhas dele. Falta: compilar e rodar `rejection.rs` com o SDK 3.6.2 e o 3.14.5. A revisão por outro modelo foi encerrada sem resposta. Ficha `specs/FE180.md`.

## Começado
### FE77 (#162)
Não compila. **Próximo passo:** em `crates/types/src/const_eval/citations.rs`, `sdk_pieces`, pôr o braço `Cited::Annotation { .. } => {}`; depois seguir a lista de sete pontos de `specs/FE77.md`. Renovar o número do caso 853 com `num.py`.
### ORDENACAO (#172, #180, #181, #293)
Desenho aprovado nas causas 1 a 3. **Próximo passo:** levar ORD-1 a ORD-3 ao `main` de hoje (ORD-1 ainda aplica) e redesenhar a causa 4 por causa da N349. Ver `specs/ORDENACAO.md` e `specs/DESEMPENHO-NOTAS.md`.
### N171 (#112), N22 (#68), N23 (#69, #70)
Aprovadas em ficha; ficaram para depois dos defeitos. **Próximo passo:** refazer só o contexto sobre o `main` e então medir: SHA-256 de 1 MiB até 5200 µs, PBKDF2 até 7484 µs, `allocating` até 1,0 ns.
### Memória do compilador (MEM-1 a MEM-7)
Estas camadas foram compiladas e medidas em dezembro, sobre outra base. **Próximo passo:** refazer sobre o `main` e conferir saída byte a byte igual e `--gc-stress`.

## Só ficha ou medida
- **JS272 (#349):** tabela de 35 células medida; nenhum código. Próximo passo em `specs/JS272.md`.
- **JS320 (#443):** medido; dois desenhos; nenhum código. Próximo passo: emitir o objeto pelo `Value` do avaliador.
- **FE112 (#377):** só a ideia; último da família.
- **N246 (#236), N159 (#102), N172 (#113), N180 (#126), N72 (#73):** notas em `specs/DESEMPENHO-NOTAS.md`.
- **Achados sem número:** `specs/CONSTANTES-ABERTAS.md`, cinco itens.

## Já no `main`
FE104 a FE106, FE111 (constantes), FE113 a FE117, FE119, FE120, FE127 a FE129, FE133, FE139, FE143, FE147, FE152, FE154, FE167, FE170, FE171, FE174, FE176, JS250, JS269, JS278, JS289, JS292, JS317, JS318, JS372, JS383, JS404, N170, N300, N306, N325, N326, N336, N408, N412, N421. As fichas que têm texto próprio estão em `specs/`.

## Testes
- **Cancelados na fila:** três medidas `--solo`: buscas da N170, custo da FE116, custo da JS317. Nenhum número saiu delas.
- **Pedidos de antes e sem resposta aqui:** caso 1085 no JIT e com `--optimize`; 1067 com `DARTFORGE_EXCEPTIONS=tables`; 1174, 1110 e 1325 no executável; casos 1397, 1412, 1415 e 1416 com um binário que tenha as correções; cadeias de 5 mil operandos, menos a de `&&`, que passou.

## Programas
`incompleto/casos/`: `js272`, `js320`, `v314` (blocos do 3.14 e FE180), `constants`, `fe117`, `fe127`, `relational`, `desempenho`, e `seq.py`, que testa a ordem de uma lista de diffs. Nos roteiros, `/path/to/dartforge`, `/path/to/tools` e `/tmp/work` substituem os caminhos desta máquina. As revisões de outros modelos não foram copiadas; as respostas estão dentro das fichas.
