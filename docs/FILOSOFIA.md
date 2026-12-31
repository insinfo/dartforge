# Filosofia de engenharia

Serve para decidir quando dois objetivos entram em conflito. Reúne regras que o projeto já
seguia e a ideia, vinda da filosofia da linguagem Pony, de escrever a ordem das prioridades.
Os detalhes ficam no [PLANO.md](../PLANO.md) e no
[ROTEIRO-OTIMIZACAO-AVANCADA.md](ROTEIRO-OTIMIZACAO-AVANCADA.md).

## A ordem

1. **Correção.** O programa faz o que a linguagem Dart manda. Recusar um programa válido,
   aceitar um inválido em silêncio e corromper memória são defeitos de correção.
2. **Desempenho do programa gerado: velocidade e memória, com o mesmo peso.** O tamanho do
   JavaScript conta aqui, mas reduzi-lo nunca pode deixar a execução no navegador mais lenta.
3. **Tempo e memória da compilação.** No modo de desenvolvimento, a recompilação e a recarga
   sobem para o segundo lugar.
4. **Simplicidade para quem escreve Dart.** A complexidade fica dentro do compilador.
5. **Simplicidade interna.**
6. **Quantidade de recursos.** Melhor menos recursos que funcionem inteiros. O que falta dá um
   diagnóstico claro, nunca um resultado errado.

Quando a forma correta é lenta, o trabalho não acabou: procura-se outra arquitetura que seja
correta e rápida. Até ela existir, fica a forma correta.

## O que isso exige

- **Só o comportamento observável obriga.** Toda abstração que não seja necessária para
  produzi-lo é candidata a sumir: objetos, closures, iteradores, getters, genéricos. O que não
  pode mudar está no §3 do roteiro.
- **Provar antes de apagar.** Trocar `where`/`map`/`fold` por um laço, por exemplo, só vale se a
  lista não muda durante o percurso (`ConcurrentModificationError`) e se a ordem das chamadas e
  das exceções continua a mesma.
- **Usar o mundo fechado** no executável e no JavaScript de produção. No JIT, a suposição
  precisa de uma verificação e de um modo de desfazê-la na recarga.
- **Quem não usa não paga.** HTTP, sockets, JSON, isolates, expressões regulares e FFI não ficam
  no arquivo de um programa que não chega a eles.
- **Medir, não supor.** O ganho aparece na aplicação, contra a versão anterior e contra a
  ferramenta oficial. Todo defeito corrigido ganha um caso de regressão.
- **Compatível com Dart, livre por dentro.** A semântica é obrigatória; a arquitetura da VM e do
  dart2js não é. Primeiro se estuda e se porta o que eles fazem; depois se vai além.

## Perfis: desempenho e tamanho

Decisão do proprietário em 31/12/2026. São dois perfis, e um não é sacrificado pelo outro:

- **Desempenho** é o `--optimize`, com programa de qualquer tamanho. Nenhuma troca de velocidade
  por tamanho entra sozinha porque o programa cresceu.
- **Tamanho** é uma opção à parte, para quem pede o menor executável.

O equilíbrio vale nos dois sentidos. Um executável pequeno e muito lento não serve; um
executável bem maior por um ganho pequeno também não. Por isso, no perfil de desempenho, a troca
que aumenta o arquivo só entra com um ganho medido na aplicação que a pague. O código
comprovadamente frio (registro do programa, tabelas, lançamento de erros, inicialização) pode ser
gerado para ocupar pouco nos dois perfis.

## O limite, e a única exceção

Nenhum passe pode deixar o tempo de compilação, a memória da compilação ou o tamanho do
executável pior que o da ferramenta oficial. Vale para o desenvolvimento e para o `--optimize`.

A exceção, decidida pelo proprietário em 25/12/2026, é um terceiro modo, `max`, que **ainda não
existe**. Ele só é criado quando houver um passe que precise dele, e obedece a isto:

- só vale quando a pessoa o pede; nunca é o padrão;
- cada passe que só roda nele tem um ganho de execução medido, contra o `--optimize`;
- há um teto: até duas vezes o tempo e a memória da ferramenta oficial no mesmo programa. É um
  valor inicial, revisto com a primeira medição real;
- a correção é a mesma, com a mesma prova completa dos outros modos.

O `max` não serve de desculpa para um custo que já existe. A primeira compilação otimizada do
nativo, com o cache vazio, usa cerca de 2,5 GB: é um problema a corrigir no `--optimize`.
