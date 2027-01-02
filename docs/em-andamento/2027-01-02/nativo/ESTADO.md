Bases dos diffs em `incompleto/`: N105 sobre eaa03643b; N136 e N138 sobre c9de5d8e0 (N138 por cima da N136); N165 sobre 69631f4cb; N173 sobre 1e56ccbd3; N242 sobre f730330d3; N247 perto de 809b73ca2, por cima da N242; N248 perto de ef286c57f, por cima da N173; N249 sobre 40deb5a44; N250 por cima da RAIZES, que já entrou no main; N244 sobre 8e8978f1b; N202 perto de 39f7008ad; N204 por cima da N202; N201 perto de fc492fae0.

As bases foram achadas comparando o conteúdo anterior de cada arquivo com o histórico. "Perto de" quer dizer que nem todos os arquivos batem, porque o patch foi feito sobre outro ainda não integrado: aplique com `git apply --3way`.

# Estado do a1441 em 02/01/2027

## Pronto
Nada pendente. FE169, N436, N435, o conserto do teste do registro e a N441 já estão no main (última: 8e8978f1b).

Não testado por mim: nenhum desses foi compilado por mim. Conferir no primeiro binário que os tiver: `corpus/js` 1297, 1352, 1403, 1404, 1411; `corpus/native/1410`; `corpus/modern/1421`; o teste `symbolic_stack_trace`; e o teste `ordinary_native_registry_alias…` inteiro. Com 2aa68f4ab, 1307, 1374 e 1382 passaram no executável (medida do coordenador). Falta rodar 1374 no JIT e em ARC.

## Incompleto

### N105 (#82), posição de uma chamada na pilha simbólica
- **Feito:** o código antigo refeito sobre eaa03643b, com os programas de teste. Revisão recebida. Todas as medidas que ela pediu estão em `specs/N105.md` §8 e em `incompleto/N105-medidas/`.
- **Falta:** passar o §8 para o código. O diff ainda tem a regra antiga, que dá coluna errada nessas formas: NÃO aplicar como está.
- **Próximo passo:** 1) refazer sobre 8e8978f1b: o único conflito é em `lower/literals.rs`, no laço do spread, que a N441 mudou (manter `of_anything` e `to_check`, e pôr `at_value` em volta de `cast_dynamic_spread_source` e de `downcast_dynamic`); 2) reescrever `call_position` pela primeira tabela; 3) completar `local_names`; 4) as conversões da segunda tabela; 5) ampliar os programas e o `assert`; 6) rustfmt e names.py.
- **Não testado:** nunca compilado nesta forma.

### N440 (#651), `call` sem receptor numa extensão sobre função
- Só a ideia (`specs/N440.md`) e oito programas. Próximo passo: medir os programas nas duas VMs e escrever a tabela. Sem código.

### Desempenho, guardado até acabarem as correções
| Nº | Situação | Próximo passo |
|---|---|---|
| N202 (#169) | ficha debatida, diff inteiro com o caso 897; não compilado | refazer sobre o main, medir só dela |
| N204 (#171) | ficha escrita, diff por cima da N202; as minhas mudanças não foram compiladas | depois da N202 |
| N201 (#168) | ficha escrita; só as regras 1 e 2 têm código (de outro autor, medido); 3 e 4 sem código | escrever as regras 3 e 4 |
| N165 (#15), N247 (#238) | ficha `LEITURAS`, patches antigos | cumprir a condição da ficha `N350-LLVM-LISTAS` antes de voltar |
| N242 (#234) | ficha escrita, patch antigo | revisão e refazer sobre o main |
| N173 (#114), N248 (#239), N249 (#241), N250 (#242) | patches antigos, sem ficha | explicar por escrito os tempos esgotados do ARC com `--gc-stress` |
| N244 (#240) | patch pequeno, sem ficha | medir onde está o custo fixo que resta |
| N136 (#89), N138 (#90) | patches antigos, sem ficha | regra única de cópia em bloco, depois medir contra o Dart |
| N139 (#91), N150 (#97), N162 (#105), N163 (#106), N164 (#107), N251 (#243), N319, N350 (#450) | só medidas e ideias | escrever as fichas |

## Falhas notadas, sem número
- `super.m(x)` com `x` `dynamic` e limite `S extends num` não é recusado por nós; a 3.6.2 recusa, e `a.m(x)` nós recusamos.
- Inicializador de campo estático, `late` ou do topo: um quadro na nossa pilha, dois na da VM.
- `lazy_async_exception_stack_test` falha só no Linux. Causa candidata, não provada: funções locais `dart_main$…` sem `noinline` em `llvm/stack_trace.rs`. Precisa de número, ficha e prova no Linux.
- JavaScript, passadas ao dono do emissor: em -O1, `<int>[...l]` com `List<dynamic>` não converte e o dart2js lança; em desenvolvimento a conversão só vem depois de ler tudo; `for (x in e)` e `await for` sobre um extension type que mostra `dynamic`; `<dynamic, dynamic>{...m}` lê `entries` e não `forEach`. Programa: `corpus/native/1410`.

## Outros
- **UP159, UP175, UP177, UP188, UP189:** texto por escrever; dados em `specs/UP-linhas.md`.
- **Caça no nativo:** faltam bibliotecas adiadas, inicialização estática, mixins com `noSuchMethod`, extension types, async e zonas, e interações com `--optimize`.
- **Testes pedidos:** nenhum meu na fila. Cancelei a medida solo da N202; não há resultado dela.
