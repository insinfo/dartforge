# Estado de a543 em 02/01/2027

`pronto/` está vazio de propósito: nenhum diff meu está completo e conferido. Tudo está em `incompleto/`. Nenhum dos diffs desta pasta foi compilado na forma em que está.

Base de cada um, para `git apply`:

| Arquivo em `incompleto/` | Base |
|---|---|
| `JS400.diff` | `8e8978f1b` |
| `JS232-JS234.diff` | `8e8978f1b`, sozinho ou depois da JS400 |
| `JS267.diff` | `8e8978f1b` |
| `JS267.docs.diff` | não aplica mais (`docs/PENDENCIAS.md` mudou): copiar a linha à mão |
| `JS260.diff`, `JS247-toda.diff` | `eb8cf7fec` |
| `JS247-parte1.diff` | árvore `429f366e3043a2e18c1aa7e8e00ef0e3b6974ce9`, que não é um commit e só existe no repositório local; em `8e8978f1b` há conflito e é preciso refazer |

## JS400 (#645): a classe do navegador se instala com o primeiro objeto
- Feito: código, teste, três programas, ficha, mensagem e linha do PENDENCIAS. Nomes conferidos por `names.py`; aplica na base.
- Rodado, só o texto novo do runtime e sobre um `main` sem a JS158: 880 programas, 0 diferenças no Chrome 103 e no 153; 32 de 32 no Node.
- Não testado: nada sobre um `main` com a JS158; a mudança do emissor (`with_native_class`); os quatro programas de objeto de outra janela; `window` como primeiro objeto; os testes html/js do SDK; tempo da primeira visita a cada classe.
- Próximo passo: com um binário publicado que tenha a JS158, rodar `browser-880/all7.sh` (ele espera o binário, usa `sim7.py` e faz tudo em sequência). Com 0 diferenças, passa a pronto. Foi interrompido antes de começar.

## JS232 (#237) e JS234 (#247): quais classes o programa tem
- Feito: código, teste, cinco programas, ficha, argumento, mensagem e linhas do PENDENCIAS.
- Hoje mudaram duas regras, aceitas pelo coordenador: `runtimeType` só conta a classe com membro vivo, e `@Creates('Null')` não traz classe. A versão de hoje não rodou.
- A versão anterior: 49 diferenças em 880, 43 iguais ao dart2js e 6 com uma terceira resposta. Previsto agora: nenhuma terceira resposta. É previsão.
- Próximo passo: entra depois da JS400. Publicado o diff, repetir as 880 e refazer a tabela de bytes da ficha.
- Falta registrar dois defeitos do dart2js, depois de reproduzir na 3.14.5: `CustomEvent.detail` com objeto da página, e `runtimeType` que muda com o resto do programa. Programas em `browser-880/wg/rv_detail_*` e `rv_type_*`.

## FE149 (#576): avisos sobre o `analysis_options.yaml`
- Feito: leitura das fontes da 3.14.5, plano e 322 casos (`fe149/cells.py`). Nenhum código.
- Falta: as respostas oficiais. `official.py` e `ours.sh` foram cancelados na fila antes de rodar.
- Próximo passo: `cells.py`, `official.py 3.14.5`, `official.py 3.6.2`, `ours.sh <binário>`; comparar; depois o código do plano.

## FE148 (#575): opções `strict-*`
- Só três programas. Próximo passo na ficha.

## JS277 (#361): usos de `dynamic` que passam pelo runtime
- A escrever. Só tempo. Espera a JS247.

## Esperam a vez do desempenho e do tamanho
- JS267 (#331): diff e medidas de tamanho prontos, debatida; falta refazer a linha do documento.
- JS247 (#279): a parte 1 falta ser refeita sobre o `main`, com a regra da JS386 nos atalhos, e medida sozinha.
- JS260 (#316): falta responder às objeções listadas na ficha e medir com três colunas.
- JS327 (#445): falta medir as formas F e G; a forma A para todas as funções não foi aprovada.
- JS291 (#374): só a medida.

## Já no `main`
JS150, FE84, JS261, JS347, JS333, JS295, JS315, JS357, JS360, JS362, FE140, FE145, FE150, JS386, CLI02, CLI13, CLI14 e o lote 6. As fichas estão em `specs/`.

## MacBook
- Resultado em `specs/MACBOOK.md`; roteiros em `macbook/`.
- A rodada do corpus com bc56af415 foi interrompida no Chrome. Firefox, WebKit e a comparação com o dart2js nesses motores não rodaram.
- Pedido para depois: `dev` e `--optimize` com os binários novos, quando o `main` estiver verde.

## Testes pedidos
Nenhum ficou na fila. Os roteiros usam `$MACBOOK`, `$WINDOWS` e `$DISK` no lugar do nome das máquinas e do disco.
