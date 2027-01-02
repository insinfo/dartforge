Uma revisão (sonnet), sobre as duas partes juntas. As causas foram confirmadas. Cada contraexemplo foi rodado no Chrome 103.
| Objeção | Resposta |
|---|---|
| A: `runtimeType` de uma classe sem interface viva (`StyleElement.sheet`) mostra a superclasse, e a regra dizia "marca todas" | O texto da regra estava largo demais e foi corrigido. O dart2js 3.6.2 também não mostra a classe: dá `JavaScriptObject` |
| B: `'${getProperty(window, 'screen')}'` mostra o texto do JavaScript, e não `Instance of 'Screen'` | Não conferido: o programa (`wg/rv_*.dart`) está escrito e não rodou. O `main` já dá o mesmo texto do JavaScript |
| C: argumento de tipo é deixado de lado (`List<Entry>`, `MutationObserver`) | Nenhuma assinatura de callback do `dart:html` 3.6.2 usa `List<X>` (`MutationCallback` usa `List` sem argumento e `@Creates('MutationRecord')`). `List<PerformanceEntry> getEntries()` funciona no dart2js; o nosso lado não foi conferido |
| Membro nativo que é campo no SDK não passa por `native_signature_gives` | Não existe: nas cinco bibliotecas web do 3.6.2 nenhuma classe `@Native` tem campo nativo; os dois campos que há são do Dart (`CustomEvent._dartDetail`, `DocumentFragment._docChildren`) |
| f2, f3, f4 e f6 crescem | É verdade e está na tabela. São classes que o dart2js instancia pela mesma regra e depois junta à superclasse quando nenhum membro está vivo. Por isso esta parte entra depois da JS400, e o tempo é medido na rodada do fim |
| Marcar todas as que podem chegar, como o dart2js, seria mais simples | O dart2js só pode fazer isso porque depois tira do arquivo as que não têm membro vivo. Aqui a pergunta "algo distingue a classe?" faz as duas coisas de uma vez |

As 6 terceiras respostas do conjunto de 880 tinham duas causas, as duas no dart2js, provadas citando a classe no fim do mesmo programa (Chrome 103, dart2js 3.6.2 -O1). As duas regras foram mudadas para seguir o dart2js:
| Programa | `main` | versão anterior | dart2js | dart2js com a classe citada | agora (previsto) |
|---|---|---|---|---|---|
| `x.runtimeType`, botão que veio do JavaScript (4 programas) | `Node` | `ButtonElement` | `HtmlElement` | `ButtonElement` | `HtmlElement` |
| `event.detail.size`, `Blob` posto pela página, sem interop (2 programas) | erro | `3` | erro | `3` | erro |
1. Sem membro vivo de `ButtonElement`, `prepareNativeClasses` aponta a tag dela para `HtmlElement`.
2. `CustomEvent._get__detail` tem `@Creates('Null')` no SDK, e o dart2js conclui que nenhum objeto nativo sai dali.

O diff não pode ser compilado antes de entrar no `main`, então a última coluna é previsão. Com ela somem as terceiras respostas, e mais 9 programas que hoje mostram `DivElement`, `ButtonElement` ou `HtmlHtmlElement` passam a mostrar `HtmlElement`, como o dart2js.
