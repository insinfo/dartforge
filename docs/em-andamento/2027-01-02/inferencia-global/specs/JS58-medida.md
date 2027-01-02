# JS58 (#309): medida das conferências na entrada das closures

A JS58 está no `main` (`425d2ae98`). Falta medir. Programas: `programas/JS58_medida/entry_checks.dart` (com interop, onde as closures conferem os argumentos) e `no_interop.dart` (o mesmo sem interop, onde não conferem).

- Nível: `-O2`. Em `-O3` e `-O4` nada confere.
- Cada linha da saída: nome, soma de controle, mediana e menor tempo, em µs, de 15 rodadas depois de 5 de aquecimento.
- Células: closure com `int`, com texto, com objeto de uma classe; função estática e método destacados; método chamado direto; `map`/`where`; `sort`; closure com o parâmetro de tipo da classe (`int`, texto e lista dele).
- Comparar com o dart2js 3.6.2 e 3.14.5, com a máquina sozinha, em ordem sorteada. As somas de controle já são iguais nos três compiladores (binário de `bc56af415`, que não tem a JS58). Nenhum tempo foi comparado.
- Falta também uma rodada do corpus com `DARTFORGE_JSPROD_ENTRY_CHECKS=all`.
- Se alguma célula sair mais lenta que no dart2js, a retirada das conferências provadas pela inferência (#276) passa à frente.
