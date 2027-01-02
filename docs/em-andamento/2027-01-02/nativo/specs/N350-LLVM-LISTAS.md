# Desempenho: medidas guardadas e ideias, sem código novo

- **N350 (#450):** só a especificação, com um número por causa. A N200 já cobre o mapa de referências na escrita de campo, o teste de nulo na leitura e os fatos da lista uma vez por laço. Ver também N342, N349 e N352.
- **Listas (N136 #89, N138 #90, N139 #91)**, nosso e oficial, em ns por elemento: literal de 2.000: 0,23 a 0,48 e 0,29 a 0,31; literal de 4: 1,8 a 3,1 e 1,5; `List<num>`: cerca de 11 e 0,3 a 0,4; `addAll` de 1.000: 0,27 e 1,2; `List.of` de 8: 12 e 1,2; cópias curtas: 171/19, 160/19, 81/24, 576/83. Conjunto e mapa de 4: 22 e 41 contra 9 e 17. Regra pedida: cópia em bloco para formas iguais, uma só barreira, a mesma base para `addAll`, `setRange`, `setAll`, `List.of`, `List.from`, `toList`, `sublist`, `removeRange`, `insert`, `removeAt` e spread; no ARC, contagem por elemento sem chamada por elemento; nenhum ponto de coleta no meio da cópia.
- **Registros e enums (N201 #168), ms:** enums 71,0 (main), 9,43 (com a mudança), 3,55 (3.6.2), 4,02 (3.14.5); registros 73,99 / 6,16 / 2,42 / 2,70; classes seladas 7,22 / 3,81 / 4,86 / 4,66.
- **N150 (#97), Linux:** programa de uma linha com `--optimize`: cache vazio 2.559 MB e 103 s; com cache 249 MB e 2,9 s.
- **N244 (#240), Mac:** 3,35 s frio e 2,19 s com cache.
- **Passos do LLVM, s (base / sem descida / sem divisão / intervalos / básico):** uma linha 46,1/6,3/8,6/8,0/8,5; 1.000 variáveis 61,3/48,5/51,9/56,5/29,6; 500 laços 141,6/83,9/100,3/88,5/99,4; mapa de 1.000 6,7/6,5/6,9/7,3/7,2. 4.000 variáveis: 3.245 s e 1.817 MB.
- **Grupos:** #114, #239, #106 com partes de #242 e #243; #241 só; #105 com #107; #97 com #240; #89 com #90; #91 só.
- **N319:** as linhas `; df.live` e `live.rs`; há sobreposição com a N384.
- **Condição da N165 (#15):** só volta com nenhuma diferença contra a análise do main, ou com um argumento escrito para cada tipo de diferença e um programa com `--gc-stress`.
- **Condição da pilha N173 a N250:** explicar antes, por escrito, os tempos esgotados do ARC com `--gc-stress`. Na N248: raízes, mapas e ARC; nenhum ponteiro derivado através de uma coleta; exceções; `stack_need`; determinismo; velocidade medida só dela de um laço quente numa função de mais de 400 blocos.
