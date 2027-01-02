# LEITURAS: a análise de quanto vive um número lido de um objeto (N165 #15, N247 #238)

Fecha a #15, e a #238 junto com `N242` e `RAIZES`. Código que já existe, sem edição: `saved/N165/1.patch` e `saved/n247/1.patch`, os dois em `derived.rs`. Base: `main` eb8cf7fec.

## 1. O que a análise faz e as duas causas
`l.length` é uma leitura que o LLVM pode mover (`!invariant.load`). Se ela descer para depois da coleta que libera `l`, lê memória liberada. `derived.rs`, `Lasting`, responde para cada leitura: `None` (não há perigo), `Here` (segura aqui) ou `After(blocos)` (segura só na saída do laço, para não gastar dentro dele). Errar para `None` corrompe; errar para `Here` só deixa o laço um pouco mais lento.

**Causa A (#238).** Programa: N laços `for (var i = 0; i < l.length; i++) s += l[i] + K;`, um depois do outro. Para saber o que cada desvio decide, `Lasting::walk` caminha pelos dois lados até eles se encontrarem. No desvio de um laço, o lado que sai **nunca encontra** o que fica, e vai até o fim da função, passando pelos laços seguintes. N desvios vezes até N laços. Além disso, a ordem dos blocos (ordem reversa comum) pode pôr o código de depois do laço antes do corpo; aí os dois lados andam juntos até o fim.
Medido em desenvolvimento, com os três trechos: 1.000 laços, 17 s contra 1,0 s do oficial; 2.000, 51 s contra 1,8.

**Causa B (#15).** Programa: um laço de fora com M laços de dentro, todos somando em `s`. `s` liga os `phi` de todos eles. `Lasting::reaches` segue, de cada leitura, tudo o que a soma alcança: os M laços. M leituras vezes M laços. Só esse passo, no nosso compilador: 125 laços, 15 a 32 ms; 500, 0,24 a 0,53 s; 1.000, 0,97 a 2,1 s.

**Causa C (pequena).** `optimize/simplify.rs` e `lower/async_sm.rs` procuram um bloco pelo identificador percorrendo todos, a cada desvio constante e a cada `await` com valores a guardar.

## 2. Como o oficial faz
Não há o que portar: a VM não deixa o LLVM mover leituras. Ela só move o que sabe ser seguro (`redundancy_elimination.cc`, `LICM`), e o coletor dela acha o objeto pelo mapa de cada ponto. A análise existe só porque usamos o LLVM.

## 3. Regras novas
**A. Resumo por bloco do que vem depois.**
1. Para cada bloco, uma conta de trás para a frente guarda o que os caminhos dele até o fim da função encontram (`rest`): efeitos, pontos de coleta, paradas.
2. Quando sobra **um só lado aberto**, a caminhada para e usa `rest`. Nada do que vem depois depende do desvio, porque só um lado chega lá.
3. Exceção tratada: um caminho desse lado pode voltar a um cabeçalho de laço onde o outro lado já chegou. `returning` diz quais blocos voltam a cada cabeçalho. Se um deles vem depois do bloco atual, a caminhada continua como hoje.
4. A ordem dos blocos passa a manter cada laço junto (`together`). Continua sendo uma ordem em que cada bloco vem depois dos que vão para ele. Com ciclo que não é laço natural, fica a ordem de hoje.

**B. Valores que se alcançam num laço são um grupo.** Uma componente fortemente conexa da relação "é calculado a partir de" tem uma resposta só. Cada grupo é examinado uma vez por laço maior e por objeto lido. A busca do que é usado depois do laço acompanha **todas** as saídas que coletam.

**C.** Índice de bloco por identificador.

**Por que são corretas:** as respostas têm de ser **as mesmas** da análise de hoje, pergunta por pergunta. Não há regra nova sobre o que é seguro, só outro jeito de contar.

**A N165 já errou uma vez**, e por isso ficou fora: a primeira versão ignorava saídas sem coleta e as que já tinham uso achado, e dava `Here` ou `After` diferentes em 35 de 1.744.638 perguntas. Uma das duas causas tirava proteção. Corrigida, deu 0 em 7 milhões de perguntas (800 mil funções, 4 sementes). **Falta a comparação dela nos dois corpora e nos quatro modos** (`cmp3.sh`), que é da fase 4. Ela só entra com 0 diferenças.

**Não vale:** com ciclo irredutível, tudo cai no caminho de hoje.

## 4. Lugares afetados
| Lugar | Muda? |
|---|---|
| `derived.rs`: `Lasting` (`new`, `walk`, `reaches`, `ends`, `exits_of`, `gone_under`, `fate`), `Regions`, tipos novos `Covers`, `Gone`, `Groups`, `together` | sim |
| `optimize/simplify.rs` (desvio constante), `lower/async_sm.rs` (`await`) | sim (C) |
| `llvm/object_reads.rs`, `llvm/mod.rs` 246, 1418, 1684 (quem pergunta) | não: mesma assinatura |
| `owners`, `origins`, `lost_address` e quem os usa (`roots.rs`, `optimize/arc/derived_set.rs`) | não |
| Desenvolvimento, `--optimize`, ARC | mesmas respostas; no ARC `releases` também conta como coleta, e isso chega pela mesma entrada |
| Raízes por mapas, tabelas, JIT, Linux, Windows | igual |
| Tabelas, contratos, JS | não |

Os dois patches mexem nas mesmas funções. Ordem: N247 primeiro, N165 por cima.

## 5. Previsto
- **Textos do IR:** nenhum muda. É a prova principal.
- **Tempo, 1.000 laços em desenvolvimento:** de 17 s para perto de 2,5 s, com `N242` e `RAIZES` juntas. O oficial leva 1,0 s; o que sobra é geração do LLVM.
- **Causa B:** 125, 500 e 1.000 laços de dentro: 1, 4 e 8 ms (medido).
- **Passos por bloco:** constantes de 500 a 5.000 blocos; é o que o teste permanente confere, e não tempo.
- **Memória:** um resumo por bloco e um conjunto por cabeçalho perguntado. Pior caso de `returning`: laços aninhados de profundidade P somam P vezes o corpo.

## 6. Teste de mesa
- **Dois laços em sequência:** no desvio do primeiro, o lado "sai" fica sozinho depois que o lado "fica" volta ao cabeçalho; `rest` responde.
- **`return` no meio do laço:** dois lados abertos; cada um para no seu fim. Era o caso que ainda crescia na primeira versão da N247; tem teste.
- **Laço dentro de laço:** o lado que sai do de dentro volta ao cabeçalho do de fora, onde o outro lado pode estar: `headers_back`.
- **Soma que passa por M laços:** um grupo; cada uso é olhado uma vez.
- **Valor definido só no caminho de uma saída:** o defeito antigo da N165; está entre os casos guardados no teste.
- **Chamada que coleta entre a leitura e o uso:** `Here` ou `After`, nunca `None`.
- **Lista que cresce no laço (`l.add`):** a leitura é refeita a cada volta; as raízes do laço não contam de uma volta para outra (`remade`), sem mudança.
- **Laço vazio, função sem laço, função de um bloco:** sem região aberta; `None`, como hoje.
- **`try`/`finally` com salto para trás:** pode dar ciclo irredutível; caminho de hoje.
- **Programa que hoje funciona e poderia quebrar:** qualquer laço com gc-stress. Por isso a comparação é pergunta por pergunta, com erro no fim se o número não for zero.

Testes: sorteio de grafos e de laços contra a conta direta, com os estados que já falharam guardados; passos por bloco nas formas que cresciam. Sem caso de corpus novo.

## 7. Arquivos
`emit_native/src/derived.rs`, `emit_native/src/optimize/simplify.rs`, `emit_native/src/lower/async_sm.rs`.

## 8. Discussão
Pendente.
