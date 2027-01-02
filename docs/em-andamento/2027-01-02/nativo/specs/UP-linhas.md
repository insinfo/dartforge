# Linhas do BUGS-DART-UPSTREAM.md ainda por escrever

Programas em `incompleto/UP-programas/`. Medidos antes na 3.6.2 e na 3.14.5. Falta passar para o formato do documento (linha da tabela e seção com esperado, obtido e notas).

| Nº | Onde | Defeito | Situação |
|---|---|---|---|
| UP159 | CFE 3.6.2 | duas `const` no mesmo cabeçalho de `for` param o compilador ("Cannot change the length of a fixed-length list") | corrigido na 3.14.5 |
| UP175 | dart2js, as duas | `const a = x is FutureOr<(int, int)>` dá `false` com `x is (int, int)` verdadeiro | aberto |
| UP177 | dart2js, as duas | `const {-0: 1, 0: 2}` tem comprimento 2 e uma só chave | aberto |
| UP188 | CFE 3.6.2 | `a!` é aceito como constante | corrigido na 3.14.5 |
| UP189 | dart2js 3.14.5 | o padrão de registro `const (top,)` não casa com `(id<int>,)` | aberto |
| UP176 | | o programa original não foi identificado | rever o número |
