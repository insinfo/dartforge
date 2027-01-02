# #27: a SSA de produção ligada por padrão

Sem código novo. Hoje ela é ligada com `DARTFORGE_JSPROD_SSA=1`. Descrição do que existe: `docs/JS-IR-E-INFERENCIA.md`.

## Regras da passagem
- Uma função por vez; o que a SSA não sabe fazer é recusado com o motivo contado, e a função sai pelo emissor de hoje.
- `module::field_form` é a única fonte da forma de um campo.
- Na dúvida, recusa: falha de compilação ou recusa nunca vira código errado.

## O que falta provar antes de ligar
1. Em `-O1` e `-O2`, uma função que o JavaScript pode chamar confere cada parâmetro na entrada, com e sem a inferência. Aí `Op::Param` pode supor o tipo declarado.
2. Exceção: valores crus (`ParameterFlags::UNCHECKED`) em closures do SDK, closures genéricas, parâmetros do SDK cujo tipo usa um parâmetro de tipo ou é uma função, e parâmetros de fábrica que redireciona. Conferir o que a SSA supõe em cada um.
3. Parâmetro cru de função genérica: recusar quando `ctx.filter.is_some_and(|l| l.checks_arguments(Callable::Member(f)))` e o tipo do parâmetro cita um parâmetro de tipo de `f` (`outline.functions[f].type_params`, `dartforge_types::ops::mentions_parameters`). É a condição da guarda de `entry_checks.rs`. Em funções do SDK, recusar também um tipo que cita qualquer parâmetro de tipo e um parâmetro de tipo função (`is_unchecked_in_sdk`, `js_infer/src/program.rs`).
4. O fluxo de variáveis e campos do dart2js perde escritas em algumas formas (UP149, UP150, UP155): não copiar `mergeDiamondFlow`.

## Medido (programa sintético de 1.000 classes)
Bytes do JavaScript, bytes comprimidos, instruções da compilação e memória:

| Nível | Sem SSA | Com SSA |
|---|---|---|
| `-O1` | 18.143.716; 1.378.935; 273,47 G; 1.128 MB | 17.657.646; 1.348.843; 306,05 G; 1.129 MB |
| `-O2` | 5.069.121; 475.437; 340,50 G; 1.128 MB | 5.052.727; 480.368; 371,68 G; 1.130 MB |
| `-O4` | 5.060.989; 473.819; 338,67 G; 1.130 MB | 5.044.485; 478.881; 369,16 G; 1.129 MB |

A compilação gasta de 9 a 12 % mais instruções com a SSA, e em `-O2` e `-O4` o comprimido cresce cerca de 1 %. Os dois têm de ser resolvidos ou pagos com velocidade medida.

## Ordem
JS85, JS245, JS58, #279 e depois esta. A ficha final é escrita com o dono da inferência. Medidas de tempo sozinhas na máquina, contra o dart2js 3.6.2 e 3.14.5.
