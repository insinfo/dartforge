POR QUE NENHUMA CLASSE NECESSÁRIA FICA DE FORA (JS232 + JS234)

Duas perguntas por classe nativa C do navegador:
 1. Um objeto de C pode chegar ao programa? (`Unnamed::may_arrive`)
 2. Se chegar, alguma coisa distingue C da superclasse, que já responde pelo objeto pela cadeia de protótipos da página?
C fica fora só quando uma das respostas é "não".

1. Caminhos de entrada (cada um chama `native_gives(tipo)`; `Object` quer dizer "qualquer objeto"; a superclasse nativa vai junto)
 a) retorno de membro nativo com tipo: o tipo declarado e todas as subclasses nativas dele (`native_signature_gives`);
 b) tipo amplo (`Element`, `EventTarget`, `Object?`, `dynamic`): o mesmo; `dynamic` e `Object?` dão qualquer objeto;
 c) `@Creates`: as classes do texto. `@Creates('Null')` não traz nenhuma, como no dart2js;
 d) `JS('T', …)` do SDK, inclusive interface genérica (`Rectangle` inclui `_DomRect`); as genéricas da linguagem (`List`, `Map`) são as do JavaScript, como no dart2js;
 e) callback e evento: os parâmetros das funções que o membro nativo recebe;
 f) elemento de lista do navegador: o `[]` de `NodeList` é membro nativo e tem tipo (caso a);
 g) promessa: pelo texto (`JS('creates:Blob;', …)`) ou pelo tipo do Future; sem nenhum dos dois, qualquer objeto. Chamada do programa a `promiseToFuture`: qualquer objeto;
 h) interop: qualquer função viva de `dart:js`, `dart:js_util`, `dart:js_interop`, `dart:js_interop_unsafe`, ou qualquer `external` do programa: qualquer objeto;
 i) exceção do navegador: com um `catch` vivo entram as classes com nome de exceção (`DomException`, `MediaError`…), como no dart2js;
 j) outra janela: o objeto vem por um dos caminhos acima; a classe é achada pela tag, não pelo construtor desta página;
 k) `new` do próprio Dart: marca a classe pelo nome.

2. O que distingue C (cada um marca a classe)
 a) o programa cita C (`is`, `as`, `switch`, tipo declarado, membro estático): marca direto, como sempre;
 b) teste de uma interface que a superclasse não tem: marca quando um objeto pode chegar. Se a superclasse tem a interface, ela já responde certo;
 c) interface cuja superclasse do Dart não está na cadeia da página (`Response`, `KeyframeEffect`…): marca;
 d) membro escrito em Dart ou com outro nome no JavaScript, usado com tipo estático: marca;
 e) uso `dynamic` de um membro de C: marca;
 f) `runtimeType` fora do SDK: marca as que podem chegar ali e têm um membro vivo. As outras mostram o nome da superclasse mais próxima que o programa tem, como no dart2js (um botão é `HtmlElement`).
O nome em mensagem de erro e em `toString` sem membro próprio pode ser o da superclasse, só em produção, onde o dart2js faz o mesmo.

3. As 25 que o dart2js tem e nós não, no programa com `fetch` (f0)
 - só nomes nas tabelas de detecção de navegador do dart2js, sem classe: BeforeUnloadEvent, Clipboard, DataTransfer, Document, HTMLDocument, Geolocation, HTMLElement, Location, MessageEvent, Position, XMLDocument (11);
 - tags que o dart2js aponta para a classe base JavaScriptObject, sem classe própria: ApplicationCacheErrorEvent, DOMError, ErrorEvent, Event, InputEvent, SubmitEvent, MediaError, NavigatorUserMediaError, OverconstrainedError, PositionError, GeolocationPositionError, SensorErrorEvent, SpeechRecognitionError (13): um objeto delas não é distinguível da base nesse programa;
 - classe de verdade: DOMException (1). Agora também a temos.
