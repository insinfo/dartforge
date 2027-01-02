JS403: base `8e8978f1b`. JS245 (dez diffs, com JS279 e JS280 dentro): base `eb8cf7fec`, na ordem dos números dos arquivos.

# Estado em 02/01/2027

Nada do que está em `incompleto/` foi compilado sobre a base indicada. `pronto/` está vazio: tudo o que estava pronto já está no `main`.

## No `main`

JS58, JS270, JS275, JS289, JS294, JS303, JS312, JS315, JS331, JS342, JS354, JS358, JS363, JS373, JS374, FE121, FE123, FE130, FE132, FE135, FE137, FE155, FE156, FE158, FE163, FE165, N361, N367, N433. As que têm ficha estão em `specs/`; `CHAMADA.md` é a da família "chamada do valor de uma função".

- **FE165 (#630)**, `e1afee684`: entrou sem compilar. Falta rodar, com o binário dele: o caso 1405 em todos os alvos, `types/tests/bodies.rs` (o teste novo é `a_name_that_two_extensions_give_to_a_type_variable`) e as células de duas extensões ambíguas (`programas/FE165/`).
- **JS58 (#309)**, `425d2ae98`: falta a medida em `-O2` e uma rodada do corpus com `DARTFORGE_JSPROD_ENTRY_CHECKS=all`. Programas em `programas/JS58_medida/`, instruções em `specs/JS58-medida.md`. Nenhum tempo foi comparado.

## Incompleto

### JS403 (#660): função `external` destacada
- Feito: `JS403.diff`, com a correção das funções de topo e estáticas e os casos 1422 e 1423. Os nomes usados existem (`names.py`: 0) e o `rustfmt` aceita. As respostas oficiais dos dois casos foram tiradas do dart2js 3.6.2 e 3.14.5 em `-O1` e `-O4`, e do dartdevc.
- Falta: o valor do JavaScript com tipo de função genérica (destaque de instância, getter), que ainda manda o tipo ao JavaScript; uma revisão; compilar e rodar.
- Próximo passo: `specs/JS403.md`, §6, com `programas/JS403/instance.dart`. Pôr também a linha da UP270 (§5) em `docs/BUGS-DART-UPSTREAM.md`: o caso 1423 a cita.

### JS245 (#276), JS279 (#382) e JS280 (#383): inferência global
- Feito: o porte inteiro como texto, em dez diffs. `00_base` não é trabalho novo: são os diffs de outras áreas sobre os quais a série foi feita, hoje quase todos no `main`. `04` e `05` já entraram no `main` em outra forma (JS275 e JS58) e estão aqui só porque os seguintes aplicam por cima deles.
- Conferido hoje: os dez aplicam, na ordem, sobre `eb8cf7fec`. Foram tirados deles os trechos de `docs/BUGS-DART-UPSTREAM.md`, `docs/PENDENCIAS.md` e `docs/JS-PRODUCAO-VELOCIDADE.md`. Do `08` mudou só uma linha de contexto.
- Falta: refazer a série sobre o `main` de agora (o `01` só não aplica por `crates/types/src/inference/expr.rs`; os outros têm mais conflitos), sem o `00`, o `04` e o `05`; compilar; rodar. O `09`, que liga a inferência, é o último commit e fica fora se aparecer um tipo errado.
- Próximo passo: aplicar o `01` em `8e8978f1b` e resolver `expr.rs`; depois `02` e `03`.
- Condições para ligar: o defeito plantado do `06` tem de ser acusado; tempo de compilação menor que o dos dois dart2js; pico menor que 6 GB. Um caso para cada conferência retirada.

## Só especificação ou ideia

- **FE173 (#661)**: causa, tabela oficial e caminho em `specs/FE173.md`, com o caso `T extends Never`. Próximo passo: `lookup_through_this`.
- **FE159 (#613)**: lista de lugares em `specs/FE159.md`. Próximo passo: dar a biblioteca a `type_parameter_declaration`.
- **FE146 (#569)**: causa e programa em `specs/FE146.md`. Próximo passo: a tabela nas duas versões.

## Testes deixados pedidos

Nenhum na fila. Os scripts de `programas/JS403/` usam duas variáveis, `DARTFORGE` (a raiz do repositório) e `TOOLS` (a pasta com os SDKs e o Node), e guardam caminhos da máquina onde foram escritos: conferir antes de usar.

## Linhas de documentação que faltam

UP149, UP150, UP153, UP155 e UP160 são citadas pela série da inferência, mas as linhas delas não estão em `docs/BUGS-DART-UPSTREAM.md` do `main`. Foram tiradas dos diffs com os outros trechos desse arquivo e têm de ser entregues à parte, antes da série.
