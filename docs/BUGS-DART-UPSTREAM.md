# Defeitos do Dart oficial (upstream)

Defeitos da VM, do dart2js, do dartdevc (DDC), do compilador comum (CFE) e do
analisador que achamos ao comparar o dartforge com eles. O arquivo existe para
abrir *issues* em <https://github.com/dart-lang/sdk/issues> no futuro. **Nenhuma
foi aberta por nós até agora.**

O título e o texto de cada defeito estão em inglês, prontos para copiar. O
resto está em português, como os outros documentos.

## Regras

- Entra aqui todo defeito do Dart oficial, na hora em que for achado, com um
  número `UP` novo. O número não muda nem é reusado.
- Só entra na lista o que foi **reproduzido** com um programa mínimo na versão
  do projeto (3.6.2) e na mais nova que temos (hoje, 3.14.5). O que ainda não
  foi reproduzido fica em "A confirmar".
- Diferença que a linguagem permite não é defeito: números da web, texto de
  mensagens, ordem de `hashCode`.
- Antes de abrir a *issue*: repetir o programa na versão estável do dia, procurar
  de novo por uma já aberta e preencher a coluna "Issue".
- Defeito que pode ser de segurança não é descrito aqui, porque o repositório é
  público: o Dart pede que ele vá por <https://g.co/vulnz>. O número fica reservado.
- Quando uma versão nova corrigir o defeito, anotar a versão em "Situação". O
  caso do corpus perde a marca `// vm-wrong:` ou `// ddc-wrong:` quando o
  projeto passar a usar essa versão.

## Lista

Medido em 24/12/2026 no macOS arm64, com Dart 3.6.2 e 3.14.5 e Node 24. Nas
buscas desse dia só apareceram as *issues* citadas. Buscar de novo antes de abrir.

| Nº | Onde | Gravidade | Defeito | Situação | Issue |
|---|---|---|---|---|---|
| UP01 | VM (JIT) | esgota a memória da máquina | a VM consome toda a memória ao rodar um programa com `X extends FutureOr<X>` | continua no 3.14.5 | — |
| UP02 | VM | resultado errado sem aviso | o `return` abandonado por um `finally` interno substitui o que estava pendente | continua no 3.14.5 | — |
| UP03 | VM e dartdevc | resultado errado sem aviso | campo `late final` genérico aceita valor do tipo errado | continua no 3.14.5 | — |
| UP04 | Compilador comum (CFE) | resultado errado sem aviso | símbolo privado herdado por `super.x` passa a ser o da biblioteca da subclasse | continua no 3.14.5 | — |
| UP05 | dartdevc | resultado errado sem aviso | em função `async`, `sync*` ou `async*`, a função criada no início ou no corpo de um `for` vê a variável da última volta | continua no 3.14.5 | — |
| UP06 | dartdevc | resultado errado sem aviso | a constante `-0.0` perde o sinal | continua no 3.14.5 | talvez relacionada: [#65054](https://github.com/dart-lang/sdk/issues/65054), aberta |
| UP07 | dartdevc | resultado errado sem aviso | ignora o *getter* reescrito na subclasse | continua no 3.14.5 | — |
| UP08 | dartdevc | resultado errado sem aviso | muda o campo final de uma `mixin class` | continua no 3.14.5 | — |
| UP09 | dartdevc | resultado errado sem aviso | muda o campo final de um `enum`, em vez de chamar `noSuchMethod` | continua no 3.14.5 | — |
| UP10 | dartdevc | resultado errado sem aviso | campo privado de *mixin* genérico aceita valor do tipo errado | continua no 3.14.5 | — |
| UP11 | dartdevc | resultado errado sem aviso | campo privado `covariant` estreitado na subclasse aceita valor do tipo errado | continua no 3.14.5 | — |
| UP12 | dartdevc | resultado errado sem aviso | argumento nomeado de método privado herdado não é conferido | continua no 3.14.5 | — |
| UP13 | dartdevc | parada de programa válido | iniciar um campo final privado chama o *setter* de mesmo nome | continua no 3.14.5 | — |
| UP14 | dartdevc | parada de programa válido | escrita dinâmica em campo final herdado dá `NoSuchMethodError` | continua no 3.14.5 | — |
| UP15 | dartdevc | parada de programa válido | chamada dinâmica com argumento nomeado `hasOwnProperty` para o programa | continua no 3.14.5 | — |
| UP16 | dartdevc | parada de programa válido | membro chamado `$ti` quebra os testes de tipo | continua no 3.14.5 | — |
| UP17 | dartdevc | parada em navegador antigo | `WeakReference` e `Finalizer` não têm alternativa em navegador antigo | continua no 3.14.5 | — |
| UP18 | dartdevc | diferença a confirmar | mudar a lista durante o `for`-`in` não lança erro | continua no 3.14.5 | — |
| UP19 | Compilador comum (CFE) | parada do compilador | estoura a pilha ao compilar uma condicional com `X extends FutureOr<X>` | continua no 3.14.5 | relacionada: [#46524](https://github.com/dart-lang/sdk/issues/46524), aberta |
| UP20 | Analisador | parada do analisador | estoura a pilha com `X extends FutureOr<X>` | corrigido até o 3.14.5 | — |
| UP21 | VM | resultado errado sem aviso | a interpolação avalia todas as partes antes de chamar o primeiro `toString` | continua no 3.14.5 | já relatado: [#34223](https://github.com/dart-lang/sdk/issues/34223) e [#53981](https://github.com/dart-lang/sdk/issues/53981), abertas |
| UP22 | VM | resultado errado sem aviso | `FutureOr<FutureOr<int>?>?` não é normalizado | continua no 3.14.5 | — |
| UP23 | VM, dart2js e dartdevc | resultado errado sem aviso | fábrica que redireciona para biblioteca adiada funciona antes do `loadLibrary()` | continua no 3.14.5 | relacionada: [#30273](https://github.com/dart-lang/sdk/issues/30273), aberta |
| UP24 | Compilador comum (CFE) | programa válido recusado | recusa `FutureOr<Object?>` onde se espera `FutureOr<Object>?` | continua no 3.14.5 | — |
| UP25 | Compilador comum (CFE) | programa válido recusado | variável com função genérica, passada como argumento, vira função de `Never` | continua no 3.14.5 | — |
| UP26 | dart2js | resultado errado sem aviso | com otimização, chamada dinâmica não confere a quantidade de argumentos de tipo | continua no 3.14.5 | — |
| UP27 | dartdevc | parada de programa válido | construtor `name` com um estático `name` na superclasse para o programa ao carregar | continua no 3.14.5 | — |
| UP28 | Analisador | programa inválido aceito | aceita função genérica onde se espera `FutureOr` de um tipo de função | continua no 3.14.5 | — |
| UP29 | VM, dart2js e dartdevc | parada de programa válido | chamada dinâmica de método de `extension` usa o limite, não o tipo do objeto | continua no 3.14.5 | — |
| UP30 | Compilador comum (CFE) | resultado errado sem aviso | fábrica que redireciona para um alias perde os argumentos de tipo do alias | continua no 3.14.5 | — |
| UP31 | Compilador comum (CFE) | programa válido recusado | fábrica que redireciona para um alias genérico exige os argumentos da classe | continua no 3.14.5 | — |
| UP35 | VM, dart2js e dartdevc | resultado errado sem aviso | `return futuro;` dentro de `try` em função `async` não espera o futuro | continua no 3.14.5 | já relatado: [#44395](https://github.com/dart-lang/sdk/issues/44395), aberta |
| UP36 | VM (RegExp) | resultado errado sem aviso | com `multiLine`, `^` no início do texto falha dentro de *lookbehind* | corrigido até o 3.14.5 | — |
| UP37 | VM (RegExp) | programa válido recusado | grupo repetido só com *lookbehind* negativo é recusado | corrigido até o 3.14.5 | — |
| UP38 | VM (RegExp) | programa válido recusado | nome de grupo escrito com código Unicode é recusado sem `unicode` | corrigido até o 3.14.5 | — |
| UP39 | VM (RegExp) e V8 | resultado errado sem aviso | o `i` de `(?i:…)` vale também para o `\w` depois do grupo | continua no 3.14.5 | — |
| UP40 | Compilador comum (CFE) | resultado errado sem aviso | argumento nomeado escrito antes de um posicional é avaliado antes da função | continua no 3.14.5 | — |
| UP41 | Compilador comum (CFE) | resultado errado sem aviso | argumento nomeado antes de um posicional é lido tarde demais em método de `extension` | corrigido até o 3.14.5 | — |
| UP42 | Compilador comum (CFE) | resultado errado sem aviso | `dynamic` como argumento de uma classe com limite vira o próprio limite | continua no 3.14.5 | — |
| UP43 | Compilador comum (CFE) | programa válido recusado | argumento `Object` da superclasse não é inferido para o mixin | continua no 3.14.5 | — |
| UP44 | Compilador comum (CFE) | quebra do compilador | quebra em padrão relacional com operador de `extension` genérica | corrigido até o 3.14.5 | — |
| UP45 | Compilador comum (CFE) | programa válido recusado | padrão `||` recusado quando os tipos só são iguais depois de normalizados | continua no 3.14.5 | — |
| UP47 | dart2js | resultado errado sem aviso | `f<int> == f<String>` vale `true` em execução quando o tipo das duas funções é o mesmo | continua no 3.14.5 | parecida, fechada como corrigida: [#47054](https://github.com/dart-lang/sdk/issues/47054) |
| UP48 | VM (AOT) | resultado errado sem aviso | no executável, `NativeFinalizer(p).callback` devolve `null`, que o tipo não aceita | só no 3.14.5: o membro não existe no 3.6.2 | não buscado |
| UP49 | Compilador comum (CFE) | programa inválido aceito | padrão constante `case T<int>.new():` sem `const` é aceito | continua no 3.14.5 | não buscado |
| UP50 | dart2js | resultado errado sem aviso | `void main({int x = 3})`: o valor padrão de um parâmetro nomeado de `main` se perde quando ela não tem posicionais | continua no 3.14.5 | não buscado |
| UP51 | dart2js, dartdevc | resultado errado sem aviso | `await` de um `Future` escrito pelo programa aceita um valor de outro tipo: um `String` fica com `10` | continua no 3.14.5 (dart2js); dartdevc só visto no 3.6.2 | não buscado |
| UP52 | dartdevc | resultado errado sem aviso | `sync*` com parâmetro nomeado: o que uma iteração escreve nele a seguinte vê (`[[1], [2]]` em vez de `[[1], [1]]`) | continua no 3.14.5 | não buscado |
| UP54 | Compilador comum (CFE), visto na VM, no dart2js e no dartdevc | resultado errado sem aviso (VM); quebra do compilador (dart2js) | com `typedef U<T> = A;`, o destaque `U.new` instanciado pelo contexto não é o de `A` | VM corrigida até o 3.14.5; o dart2js continua a quebrar no 3.14.5 | não buscado |
| UP55 | Compilador comum (CFE) | quebra do compilador | destaque do construtor de um *extension type* por um apelido genérico que o contexto instancia | continua no 3.14.5 | não buscado |
| UP56 | VM | programa válido recusado | `set x(covariant int v);` abstrato num *mixin*: a escrita de `1.5` lança `TypeError`, mesmo com o setter concreto `set x(num v)` | só no 3.14.5 (o 3.6.2 está certo) | não buscado |
| UP57 | dartdevc | resultado errado sem aviso | `f as int Function({int a})` passa quando `f` é `int Function({required int a})` | continua no 3.14.5 | não buscado |
| UP58 | Compilador comum (CFE) | resultado errado sem aviso | um método herdado perde o valor padrão quando uma classe abstrata o declara de novo com `covariant` | continua no 3.14.5 | não buscado |
| UP59 | Analisador | programa válido recusado | `Future<Box<int> Function(int)> f() async => Box.new;` dá `return_of_invalid_type`; com uma função genérica no lugar do construtor, é aceito | continua no 3.14.5 | não buscado |
| UP60 | Analisador sintático (CFE e analisador) | programa válido recusado | `await as int`, com `await` como nome de um parâmetro numa função comum; `(await) as int` é aceito | continua no 3.14.5 | não buscado |
| UP61 | Analisador | programa válido recusado | numa extensão de `X Function<X>(X)`, `int Function(int) f() => this;` dá `return_of_invalid_type`; com `this` copiado numa variável, é aceito | continua no 3.14.5 | não buscado |
| UP63 | Compilador comum (CFE) | programa válido recusado | `b ? f : next`, `g ?? f` e o `switch` com `f` num dos braços, quando `f` é uma variável de tipo função genérica e o contexto não é genérico; com o nome da função no lugar de `f`, é aceito | continua no 3.14.5 | não buscado |
| UP64 | Compilador comum (CFE) | programa válido recusado | `switch (1) { var n => n++ }` dá erro de atribuição dentro da guarda, mas não há guarda; `case var n: n++;` é aceito | continua no 3.14.5 | não buscado |
| UP65 | Compilador comum (CFE) | compilador trava | `for (f in <E>[E(1)])`, com `f` de topo ou campo de tipo função e `E` um tipo de extensão com `call`; com uma classe no lugar de `E`, o programa é recusado | corrigido: o 3.14.5 compila | não se aplica |
| UP66 | Compilador comum (CFE) | programa válido recusado | com `T extends List<int>`, `final [value, ...] = list;` dá `Object?` a `value`, e não `int`; o mesmo no padrão de mapa; no `for`, o tipo sai certo | continua no 3.14.5 | não buscado |
| UP67 | Compilador comum (CFE) | compilador trava | uma constante local como anotação de uma declaração com duas variáveis: `const note = 'x'; @note var a = 1, b = 2;`; com uma variável só, ou com a constante no topo do arquivo, compila | continua no 3.14.5 | não buscado |
| UP68 | VM e dart2js `-O0` | resultado errado sem aviso | `d(5)`, com `d` dinâmico e um objeto cujo `call` é campo ou *getter*, chama o valor dele; a linguagem pede `noSuchMethod` com `#call` | VM: corrigido no 3.14.5; dart2js `-O0`: continua no 3.14.5 | não buscado |
| UP69 | dart2js e dartdevc | resultado errado sem aviso | o mesmo *mixin* duas vezes na cadeia de superclasses tem um só conjunto de campos, em vez de um por aplicação | continua no 3.14.5 | não buscado |
| UP70 | dart2js e dartdevc | parada de programa válido | `d.call(5)`, com `d` dinâmico e `call` campo ou *getter*, dá `NoSuchMethodError`; no dart2js, uma leitura de `call` em outro ponto do programa muda o resultado | continua no 3.14.5 | não buscado |
| UP71 | VM | resultado errado sem aviso | o tipo de `void f({int? b, int? a}) {}` é diferente de `void Function({int? b, int? a})`: a VM guarda a ordem declarada dos parâmetros nomeados e compara por ela | continua no 3.14.5 | não buscado |
| UP72 | dartdevc | parada de programa válido | no ramo `else` de um elemento `if (o case int n) … else …` de coleção, `n` é a variável do padrão (`null`) e não a de fora com o mesmo nome | corrigido no 3.14.5 | não buscado |
| UP73 | todas as ferramentas | erro sem captura em programa válido | `stream.cast<int>().first` com um valor de outro tipo completa o mesmo `Future` duas vezes: o `cast` de um `Stream` ignora o `cancelOnError` | continua no 3.14.5 | não buscado |
| UP74 | dartdevc | resultado errado sem aviso | numa função `async`, um local `late` declarado no corpo de um laço é uma só variável para todas as voltas: um *closure* de uma volta lê o valor de outra | corrigido no 3.14.5 | não buscado |
| UP76 | CFE | programa inválido aceito; o dart2js quebra | `this()` com o número errado de argumentos, para o construtor primário de um extension type, é aceito, e a chamada lança `NoSuchMethodError` | corrigido no 3.14.5 | não buscado |
| UP79 | dart2js | parada de programa válido | `debugger()` de `dart:developer` lança `NoSuchMethodError`: o compilador chama uma função global `debugger`, que não existe; `debugger` é uma instrução do JavaScript | continua no 3.14.5 | não buscado |
| UP80 | dart2js | resultado errado sem aviso | os `arguments` de um evento de `Timeline` se perdem, porque viram as opções de `performance.mark`; `{'startTime': -1}` faz a chamada lançar | continua no 3.14.5 | não buscado |
| UP82 | dart2js | resultado errado sem aviso | `JS$class` numa classe `@JS` de `package:js` lê `class` quando o objeto vem de um *getter* e `JS$class` quando a classe é construída ali mesmo; o mesmo objeto dá 5 e depois `undefined` | continua no 3.14.5 | não buscado |
| UP83 | dart2js e dartdevc | parada de programa válido | com um valor em `@JSExport('x')` na classe, que só deveria dar aviso, `createJSInteropWrapper` e `createDartExport` não são transformados: o dart2js recusa o programa e o dartdevc diz que a função não existe | corrigido no 3.14.5 | não buscado |
| UP84 | dartdevc | parada de programa válido | uma variável local chamada `dart` ou `core` esconde o módulo do *runtime* de mesmo nome, e o código gerado que usa o módulo quebra | corrigido no 3.14.5 | não buscado |
| UP85 | dart2js | resultado errado sem aviso | o texto de um número sai diferente conforme a forma: `'$x'` constante de `-0.0` dá `0`, e o de 2^63 dá os algarismos do inteiro; de `-O1` em diante, `'$x'` na execução também perde o sinal de `-0.0` quando o compilador sabe que `x` é inteiro | continua no 3.14.5 | não buscado |
| UP86 | `dart analyze` e CFE | os dois discordam sobre um programa válido | `d() ?? 9007199254740993`, com `d()` do tipo `double?`: o CFE compila (o literal fica `int`), o analisador recusa | continua no 3.14.5 | não buscado |
| UP87 | VM | texto diferente por sistema | `Float32x4.toString` e `Float64x2.toString` usam o `%f` da biblioteca C do sistema: um NaN negativo sai `-nan` no Linux, `-nan(ind)` no Windows e `nan` no macOS | sem efeito no 3.14.5, que escreve `V128` para todo valor | não buscado |
| UP89 | dart2js | comportamento incoerente | `bool.fromEnvironment` e `bool.hasEnvironment` sem `const` respondem na condição de `if` e de `?:`, e lançam `UnsupportedError` em qualquer outro lugar | continua no 3.14.5 | não buscado |
| UP90 | dart2js | resultado errado sem aviso | `-0.0 + 0.0` dá `-0.0`; a VM dá `0.0` | continua no 3.14.5 | não buscado |
| UP93 | VM | perda de informação numa mensagem | o texto de um erro não capturado, o de `RegExp` e o de um registro terminam no primeiro `\0` | continua no 3.14.5 | não buscado |
| UP77 | CFE | programa válido recusado | uma classe que herda, para um membro privado de outra biblioteca, uma implementação sem o tipo da interface é recusada; pela especificação o membro lança `NoSuchMethodError` | corrigido no 3.14.5 | não buscado |
| UP78 | dart analyze | programa válido recusado | o membro de um mixin não herda o `covariant` do membro que sobrescreve: um parâmetro mais estreito dá `invalid_override`, que o CFE não dá | continua no 3.14.5 | não buscado |
| UP94 | dartdevc | resultado errado sem aviso | um *mixin* aplicado em outra biblioteca perde o valor inicial do seu campo privado quando a superclasse tem um campo de mesmo nome; se o da superclasse é `covariant` e o do *mixin* mais estreito, a escrita se chama sem fim | continua no 3.14.5 | não buscado |
| UP95 | dartdevc | programa válido que não roda | um parâmetro com o nome de um parâmetro de tipo da mesma função (`int f<T>(int T)`), ou um local do corpo com esse nome, sai com o mesmo nome em JavaScript, e o módulo tem erro de sintaxe | corrigido no 3.14.5 | não buscado |
| UP96 | VM | resultado errado sem aviso | `(?i:a\|b)` só vale na última alternativa: `RegExp('(?i:a\|b)').hasMatch('A')` dá `false` | só existe no 3.14.5; o 3.6.2 recusa a sintaxe | não buscado |
| UP98 | CFE | programa inválido aceito | o inicializador de um construtor constante pode ler um getter ou uma variável estática, desde que ninguém crie o objeto com `const` | corrigido no 3.14.5 só para o getter de nível superior; o de classe continua | não buscado |
| UP102 | VM | resultado errado sem aviso | um caractere opcional depois de um `(?i:…)` repetido também ignora a caixa: `RegExp('(?i:[a-c]+)x?').stringMatch('abCX')` dá `abCX` | só existe no 3.14.5; o 3.6.2 recusa a sintaxe | não buscado |
| UP103 | dartdevc | programa válido que não roda | um `Iterable` cujo `iterator` vem de uma classe ou de um *mixin* que não é `Iterable` não pode ser percorrido por `for`, *spread* nem `List.of` | continua no 3.14.5 | não buscado |
| UP104 | CFE | programa válido recusado | `continue` com o rótulo de um `for` com padrão, de um `for-in` sobre uma variável de fora ou de um `await for` com padrão dá "A 'continue' label must be on a loop or a switch member." | corrigido no 3.14.5 | não buscado |
| UP105 | VM | resultado errado sem aviso | com `T extends Never`, `T Function<T extends Never>(T)` e `Never Function<T extends Never>(Never)` são o mesmo tipo: `==` e `is` dizem que sim, e o `runtimeType` de duas listas deles dá diferente | continua no 3.14.5 | não buscado |
| UP106 | CFE | programa válido recusado | um *setter* ou um campo herdado, com o tipo mais estreito que o do parâmetro `covariant` da interface, é recusado; o método na mesma situação é aceito, e o `dart analyze` aceita os três | continua no 3.14.5 | não buscado |
| UP111 | dartdevc | resultado errado sem aviso, ou parada | com um campo `static final` e um *setter* estático de mesmo nome, a escrita numa classe chama o *setter* e também muda o campo final; numa `extension`, lança `TypeError` | continua no 3.14.5 | não buscado |
| UP112 | dartdevc | programa válido que não roda | num `for` com rótulo e um *closure* no inicializador, `continue` com o rótulo dá erro de sintaxe no JavaScript | continua no 3.14.5 | não buscado |
| UP107 | dart2js e dartdevc | laço sem fim | `RegExp(…, unicode: true).allMatches(s, i)`, com `i` no meio de um par substituto e um casamento vazio, não termina; `s.indexOf(r, i)` dá uma posição antes de `i` | continua no 3.14.5 | não buscado |
| UP109 | dart2js | resultado errado sem aviso | `r.$1<num>(x)`, com `r` do tipo `dynamic` e um registro como valor, perde os argumentos de tipo: a função recebe `dynamic` | continua no 3.14.5 | não buscado |
| UP110 | dart2js | parada de programa válido | `values` de um mapa com uma chave `NaN` lança `TypeError` ao ser percorrido | corrigido no 3.14.5 | não buscado |
| UP113 | VM e dart2js | resultado errado sem aviso | um registro comparado com ele mesmo responde `true` sem comparar os campos; com um campo `double.nan`, ou com um `==` que responde `false`, a documentação de `Record.==` pede `false` | continua no 3.14.5 | não buscado |
| UP114 | Compilador comum (CFE) | programa válido recusado | por prefixo `deferred`, recusa `p.C<int>.named` e aceita `p.C.named<int>`, que é inválido | continua no 3.14.5 | — |
| UP120 | VM | resultado errado sem aviso | um `int` comparado com um `double` é arredondado antes: `9007199254740993 == 9007199254740992.0` responde `true` e `>` responde `false`; a documentação de `num` pede o valor numérico | continua no 3.14.5 | não buscado |
| UP125 | dart2js | programa válido derruba o compilador | `continue` para o rótulo de um `case`, de dentro de um `try` do mesmo `switch`, com `finally` ou com `catch`, ou do próprio bloco `finally` ou `catch` | continua no 3.14.5 | — |
| UP126 | dart2js | programa válido derruba o compilador | chamada dinâmica de um método genérico cujo limite é o parâmetro de tipo da classe, quando o método também é lido como valor | continua no 3.14.5 | — |
| UP127 | VM | resultado errado sem aviso | `Map.identity`, `Set.identity` e `HashMap` recebidos numa mensagem de isolate não acham as próprias chaves | continua no 3.14.5 | — |
| UP131 | VM | erro diferente por modo | `l[i] = v` numa lista comum, com `i` que não cabe em 63 bits com sinal (`1 << 62`), lança `ArgumentError` em `dart run` e `RangeError` no executável e na leitura `l[i]` | continua no 3.14.5 | não buscado |
| UP135 | dart2js | programa válido derruba o compilador | um método genérico de extensão ou de tipo de extensão guardado como valor, com um limite que cita o parâmetro da extensão e um parâmetro declarado depois | continua no 3.14.5 | não buscado |
| UP128 | dartdevc | laço sem fim | `continue` sem rótulo dentro de um `switch` que tem rótulo num `case`: o `switch` roda de novo, sem fim, em vez de o laço seguir | corrigido no 3.14.5 | — |
| UP129 | dartdevc | resultado errado sem aviso | `continue` para o rótulo de um `case` cuja constante repete a de um `case` anterior vai para o anterior | continua no 3.14.5 | — |
| UP130 | dartdevc | parada de programa válido | um `late` local anulável usado como variável de um `for-in` (`for (name in …)`) é lido como não inicializado | corrigido no 3.14.5 | — |
| UP97 | CFE | queda do compilador | `for (a[0] in xs)` e `for (h?.f in xs)`, programas inválidos, derrubam o compilador em vez de dar o erro de sintaxe | corrigido no 3.14.5 | não buscada |
| UP100 | dart2js | resultado errado sem aviso | `<Object?>[1].runtimeType` é `JSArray<dynamic>` e o da lista `const` é `JSArray<Object?>`: dois tipos diferentes para o mesmo | continua no 3.14.5 | não buscado |
| UP101 | dartdevc | resultado errado sem aviso | `catch (e)` não apanha `null` nem `undefined` lançados pelo JavaScript | continua no 3.14.5 | não buscado |
| UP108 | CFE | programa inválido aceito | `case E<int>.new():` e `case p.C.new():` compilam e rodam; a gramática só permite uma criação num padrão com `const`, e o `dart analyze` recusa | continua no 3.14.5 | não buscado |
| UP117 | CFE | queda do compilador | `import 'lib/src%2Fs.dart'`, com a barra escrita como `%2F`, derruba o compilador em vez de achar o arquivo ou dar um erro; o `dart analyze` aceita | continua no 3.14.5 | não buscado |
| UP119 | CFE | queda do compilador | `import 'dart:core?q'` ou `import 'dart:core#f'`, programas inválidos, derrubam o compilador em vez de dar o erro de biblioteca que não existe | continua no 3.14.5 | não buscado |
| UP123 | analyzer | programa inválido aceito | argumentos de tipo escritos num valor de função que pode ser nulo (`f<int>` com `T Function<T>(T)? f`): os compiladores recusam, o `dart analyze` não | continua no 3.14.5 | não buscado |
| UP139 | dart2js | resultado errado sem aviso | `button.runtimeType == div.runtimeType` dá `true` com `-O1` e `-O2` quando o programa não cita as classes dos dois elementos | continua no 3.14.5 | não achado |
| UP179 | dartdevc | resultado errado sem aviso | `static final a = f();`, em que `f` lê `a`, lança na leitura de dentro, sem rodar `f` outra vez; a VM e o dart2js rodam | continua no 3.14.5 | não buscado |
| UP136 | Compilador comum (CFE) | programa válido recusado | fábrica que redireciona para um alias por um prefixo de import (`= p.Alias.make`): "Couldn't find constructor" | continua no 3.14.5 | — |
| UP116 | dartdevc | resultado errado sem aviso | chamada dinâmica de um nome que o JavaScript dá a todo objeto (`a.hasOwnProperty('x')`, `f.bind(null)`) chega ao método do JavaScript, em vez de dar `NoSuchMethodError` | continua no 3.14.5 | não buscado |
| UP121 | dartdevc | resultado errado sem aviso | uma função do JavaScript guardada num campo de um objeto Dart recebe esse objeto como `this` ao ser chamada | continua no 3.14.5 | não buscado |
| UP194 | dartdevc | resultado errado sem aviso | `o.f(1)`, com `f` um campo ou getter de tipo `Function` ou `dynamic` cujo valor não aceita a chamada, roda o `noSuchMethod` de `o` e devolve o resultado dele, em vez de lançar `NoSuchMethodError` | continua no 3.14.5 | não buscado |
| UP196 | analyzer | parada do `dart analyze` | `import 'package:p/c%23/a.dart'`, com uma pasta `c#` em `lib/` cujo arquivo importa outro da mesma pasta: o programa compila e roda, e o `dart analyze` termina com um erro interno | continua no 3.14.5 | não buscado |
| UP200 | Compilador comum (CFE) | programa válido recusado | um setter, um campo ou um parâmetro nomeado herdado que só uma interface torna `covariant`, com um tipo mais estreito, é recusado, e também o setter de uma *mixin* sobre um setter `covariant`; o parâmetro posicional igual é aceito | continua no 3.14.5 | — |
| UP122 | dart2js | resultado errado sem aviso | depois de um objeto de classe desconhecida, um objeto do navegador sem construtor próprio (`DOMFileSystem`) deixa de ser reconhecido por `is` | continua no 3.14.5 | não buscado |
| UP134 | dartdevc | resultado errado sem aviso | onde `FontFaceSet` não é global (Chrome 103), todo `EventTarget` é um `FontFaceSet` | continua no 3.14.5 | não buscado |
| UP158 | dart2js | resultado errado | uma função do JavaScript criada em outra página (outro objeto global) não pode ser chamada depois de lida de um objeto: `NoSuchMethodError` | continua no 3.14.5 | não buscado |
| UP172 | dart2js | resultado errado sem aviso | `if` e `!` sobre uma variável `final` de valor `true` de uma biblioteca adiada tomam o outro ramo, depois de carregada | continua no 3.14.5 | não buscado |
| UP173 | dart2js | resultado errado sem aviso | uma função usada só como valor padrão de um membro que o `noSuchMethod` responde é compilada como se o parâmetro dela fosse sempre `null` | continua no 3.14.5 | não buscado |
| UP152 | CFE | parada do compilador | `import` ou `part of` com um endereço de arquivo que tem consulta ou fragmento (`a.dart?x`) dá "Crash when compiling" em vez de um erro na diretiva | continua no 3.14.5 | não buscado |
| UP167 | Compilador comum (CFE) | programa válido recusado | uma closure no corpo de um caso de `switch` expressão não pode atribuir à variável do padrão | continua no 3.14.5 | — |
| UP170 | dart2js, dartdevc | resultado errado sem aviso | `'$x'` constante dá outro texto que `'$x'` na execução, para `-0.0` e acima de 2^53 | continua no 3.14.5 | — |
| UP146 | dart2js | resultado errado sem aviso | uma função dentro do inicializador de um campo de instância não compartilha a variável do `for` que ela captura: lê `undefined`, e o que ela escreve se perde; com construtor que redireciona, o compilador cai | continua no 3.14.5 | — |
| UP147 | Compilador comum (CFE) | programa inválido derruba o compilador | ciclo de typedef pelo argumento de um alias genérico (`typedef A = Id<A>;` com `typedef Id<T> = T;`): estouro de pilha em vez de `cyclicTypedef` | continua no 3.14.5 | não buscado |
| UP148 | Compilador comum (CFE) | programa válido derruba o compilador | onze aliases genéricos aninhados, cada um usando o anterior duas vezes (`typedef D1<X> = D0<D0<X>>;`), num `extends`: estouro de pilha no `dart run`, no `dart compile js` e no dartdevc | continua no 3.14.5 | não buscado |
| UP154 | Compilador comum (CFE) | programa inválido derruba o compilador | typedef usado sem argumentos cujo parâmetro tem como limite o próprio typedef cru (`typedef Loop<T extends Loop> = T;` e `typedef A = Loop;`), ou dois assim que se citam: estouro de pilha em vez do erro de ciclo | continua no 3.14.5 | não buscado |
| UP164 | VM | ordem errada | as microtarefas criadas dentro do callback de um `Finalizer` só rodam depois do próximo evento, que pode demorar ou nunca vir | igual no 3.6.2 e no 3.14.5 | não buscado |
| UP137 | VM | programa que não termina | no Linux, `Directory('não existe').watch()` dá o erro certo, mas o observador do inotify fica ligado e o processo nunca acaba | só existe no 3.14.5; o 3.6.2 está certo | — |
| UP141 | VM | queda da VM em programa válido | um laço vazio que nunca termina dentro de um `try` (`try { while (true) {} } finally { … }`) derruba a VM quando ela otimiza a função | só existe no 3.14.5; o 3.6.2 está certo | não buscado |
| UP138 | analyzer | programa válido recusado | `super.x` com `super.new()` escrito: "No associated positional super constructor parameter" | corrigido no 3.14.5 | — |
| UP161 | analyzer | programa inválido aceito | `const f = p.C.new;` com `p` adiado (`deferred`): o compilador recusa, o `dart analyze` não | continua no 3.14.5 | não buscado |
| UP198 | Compilador comum (CFE) | programa válido recusado | `for (var (a) in x)`, um `for` com padrão sobre `x` de tipo `X extends List<int>` (ou `Iterable<int>`; e `await for` com `Stream<int>`), é recusado: "must implement 'Iterable<dynamic>'"; o `for` sem padrão aceita; parente da UP66 | continua no 3.14.5 | não buscado |
| UP199 | dart2js `-O3`, `-O4` | programa válido lança | com `@pragma('dart2js:parameter:check')`, `d.bound<int>()` num método `bound<T extends num>` lança "The type argument 'int' is not a subtype of the type variable bound 'num'"; em `-O1`, em `-O2` e na VM imprime `int` | continua no 3.14.5 | não buscado |
| UP204 | dart2js | parada do compilador | `T? read<T extends (T?, int)>(dynamic value)`, com o parâmetro de tipo dentro de um registro no próprio limite: o compilador termina com "Internal Error" (Stack Overflow) | corrigido no 3.14.5 | não buscado |
| UP201 | dart2js | resultado errado sem aviso | `super.x = v` numa mixin não confere o valor contra o campo `covariant` mais estreito que a superclasse tem: um `int?` guarda um texto | continua no 3.14.5 | não buscado |
| UP186 | dart2js | resultado errado sem aviso e programa válido recusado | o nome de `@JSExport(nome)` ou `@JS(nome)` é ignorado quando a constante depende do ambiente do compilador (`bool.fromEnvironment`) | continua no 3.14.5 | não buscado |
| UP195 | front end (VM, dart2js, dartdevc) | o compilador termina com estouro de pilha | chamar um valor por uma extensão cujo *getter* `call` dá o próprio tipo da extensão | continua no 3.14.5 | não buscado |
| UP206 | Compilador comum (CFE) e analyzer | programa válido derruba o compilador | um `switch` de instrução sobre `x` de tipo `T extends (T, bool)`, com o parâmetro de tipo dentro de um registro no próprio limite: estouro de pilha no `dart run`, no `dart compile js`, no dartdevc e no `dart analyze`; o `switch` expressão e o `if case` aceitam; parente da UP204 | continua no 3.14.5 | não buscado |
| UP205 | dart2js `-O0`, `-O1` | programa válido que não roda | um campo exportado com um nome que não é identificador, `@JSExport('not an identifier')`, dá o nome a uma variável do JavaScript gerado (`_not an identifierMapping`), e o arquivo inteiro não carrega: `SyntaxError` | corrigido no 3.14.5 | não buscado |
| UP202 | dart2js | programa válido derruba o compilador | uma referência fraca (`@pragma('weak-tearoff-reference')`) a uma função que nada mais usa, num programa com `import … deferred` | continua no 3.14.5 | não buscado |
| UP212 | dart2js | resultado errado sem aviso | `x as Object`, com `x` de um tipo `T` que aceita `null`, não confere nada: com `null`, dá `null` onde a VM e o dartdevc lançam `TypeError` | continua no 3.14.5 | não buscado |
| UP207 | Compilador comum (CFE), dart2js | programa inválido aceito, e parada do compilador | `enum C<T> { a; static final b = <T>[]; }`, com a variável de tipo num membro estático de um enum: a VM compila e usa `dynamic`, e o dart2js termina com "Internal Error"; o `dart analyze` recusa. No campo estático de uma extension também é aceito, e ali quem para é o dartdevc, com um literal de tipo (`E<T>`) | continua no 3.14.5 | não buscado |
| UP208 | Compilador comum (CFE) | programa inválido aceito | `extension type Z(int i) { const Z.b(int i) : this(i); }`, um construtor `const` que redireciona para um que não é `const`: o `dart analyze` recusa, e o compilador só quando a constante é usada | continua no 3.14.5 | não buscado |
| UP209 | analyzer | programa inválido aceito | `static Object? m() => E<T>.new;` numa `class C<T>`: o compilador recusa, o `dart analyze` não | continua no 3.14.5 | não buscado |
| UP214 | dartdevc | programa válido lança | chamar um campo ou *getter* cujo tipo é um parâmetro de tipo com uma classe que tem `call` no limite: `greeter()`, com `G extends Greeter`, vira uma chamada de função do JavaScript sobre o objeto, e dá `TypeError` | continua no 3.14.5 | não buscado |
| UP215 | dartdevc | programa válido termina com erro | lançar, ou receber num `await`, um objeto do JavaScript que não aceita propriedade nova (`Object.freeze`, `Object.seal`, um `Proxy`): o `catch` recebe outro erro, e depois do `await` a função não continua | continua no 3.14.5 | não buscado |
| UP217 | dartdevc | resultado errado sem aviso | um `LinkedHashSet` ou `LinkedHashMap` com `equals` e `hashCode` próprios junta `-0.0` e `0.0` mesmo quando a igualdade os separa, e guarda `0.0` quando ela os junta | continua no 3.14.5 | talvez relacionada: [#65054](https://github.com/dart-lang/sdk/issues/65054), aberta |
| UP218 | dart2js e dartdevc | programa inválido aceito | na web, `-0.0` é um inteiro com igualdade primitiva e `-0.0 == 0`, mas `const {-0.0, 0.0}`, `const {-0.0: 1, 0: 2}` e `const {(-0.0, 'a'): 1, (0, 'a'): 2}` passam: o dart2js dá um conjunto com dois elementos iguais, e os dois guardam uma chave só nos mapas | continua no 3.14.5 | não buscado |
| UP230 | Compilador comum (CFE) | programa válido derruba o compilador | `o.hashCode(1)`, com `o` de tipo `dynamic`: a VM e o dart2js param com "Crash when compiling"; o `dart analyze` aceita | continua no 3.14.5 | não buscado |
| UP238 | dart2js `-O1` a `-O4` | resultado errado sem aviso | `o.missing.runtimeType == int` dá `true` para um texto que o `noSuchMethod` devolveu, quando outra classe tem um *getter* `missing` que dá `int` | continua no 3.14.5 | não buscado |
| UP239 | dart2js e dartdevc | resultado errado sem aviso | uma `mixin class` com `noSuchMethod` aplicada sobre uma classe que implementa o método: a chamada vai ao `noSuchMethod`, e não ao método da superclasse. No dart2js, quando a própria `mixin class` também é instanciada | continua no 3.14.5 | não buscado |
| UP240 | analyzer | programa válido recusado e programa inválido aceito | o que uma `mixin class` deixa ao seu `noSuchMethod` conta como implementado na classe que a aplica: recusa a aplicação sobre uma superclasse de tipo mais largo e aceita um `super.m()` que a VM e o dart2js recusam | continua no 3.14.5 | não buscado |
| UP241 | analyzer | queda do analisador | `super.size = v` sobre uma classe que herda o setter e o tem `covariant` por uma interface: "Null check operator used on a null value" | só no 3.14.5 (o 3.6.2 está certo) | não buscado |
| UP242 | analyzer | programa inválido aceito | `super.size = v`, com `v` de tipo `String`, sobre uma classe que herda o setter e o tem `covariant num` por uma interface: a VM recusa, e o `dart analyze` não confere o tipo | 3.6.2; no 3.14.5 o analisador cai antes (UP241) | não buscado |
| UP248 | dartdevc | resultado errado sem aviso | `super.toString == toString` dá `true` numa classe ou num enum com `toString` próprio, onde são dois métodos | só no 3.14.5 (o 3.6.2 está certo) | não buscado |
| UP220 | dart2js `-O3`, `-O4` | programa válido derruba o compilador | uma função local genérica com a variável de tipo da função de fora no limite, `S extends T`: "Internal Error: Runtime type information not available for type_variable_local" | continua no 3.14.5 | não buscado |
| UP221 | dartdevc | programa válido derruba o compilador | um método genérico herdado, que uma interface torna `covariant` num parâmetro cujo tipo usa a variável de tipo do método (`List<T> rest`): "Type parameter … was not found in the unbound parameters" | continua no 3.14.5 | não buscado |
| UP222 | dartdevc | resultado errado sem aviso | o método de um *mixin*, com um tipo mais estreito que o do parâmetro `covariant` da superclasse, não confere o argumento, nem por `super` | continua no 3.14.5 | não buscado |
| UP223 | dartdevc | parada de programa válido | `o == null` lança `TypeError` quando a classe herda o `==` e só uma interface o torna `covariant` | continua no 3.14.5 | não buscado |
| UP224 | dartdevc | resultado errado sem aviso | o método tirado com `super.m` tem o tipo do `m` da classe do objeto, e não o da superclasse: o `is` responde errado, e a chamada dinâmica aceita um argumento de outro tipo | continua no 3.14.5 | não buscado |
| UP225 | dartdevc | resultado errado sem aviso | numa chamada dinâmica que um método genérico recusa, o `noSuchMethod` recebe argumentos de tipo que ninguém escreveu | continua no 3.14.5 | não buscado |
| UP226 | dartdevc e compilador comum (CFE) | parada de programa que o compilador aceita | `o.g(1)`, com `g` de uma classe cujo `call` é um *getter* de tipo `dynamic` ou `Function`: o dartdevc chama o objeto, e não o que o *getter* dá. O `dart analyze` recusa a chamada | continua no 3.14.5 | não buscado |
| UP227 | dartdevc | resultado errado sem aviso | `super.m == m` dá `false` num objeto de uma classe com *mixin*, abaixo da que tem os dois | só no 3.14.5 (o 3.6.2 está certo) | não buscado |
| UP228 | dartdevc | resultado errado sem aviso | num *mixin* sobre uma classe do SDK, `super.add(x)` passa por cima do `add` de um *mixin* que não é do SDK e chega ao da superclasse | corrigido no 3.14.5 | não buscado |
| UP229 | analyzer | programa válido derruba o analisador, ou é recusado | um método herdado de uma classe genérica que só uma interface torna `covariant`: "Internal error" no 3.6.2; no 3.14.5, recusado quando o método também é genérico | em parte no 3.14.5 | não buscado |
| UP231 | Compilador comum (CFE) | resultado errado sem aviso | em `E(x)?.m`, `E(x).m = v` e `E(x).m += v`, com `E` uma extensão, `x` é inferido sem o tipo estendido como contexto: `E(cast(null))?.d` escreve `null` em vez de lançar `TypeError` | corrigido no 3.14.5 | não buscado |
| UP233 | dart2js | resultado errado sem aviso | `HashSet`, `HashMap` e `HashSet.identity` guardam `0.0` onde `-0.0` entrou primeiro, e `lookup(0.0)` de um conjunto com `-0.0` dá `0.0`, o argumento, e não o elemento | continua no 3.14.5 | não buscado |
| UP234 | dart2js | parada de programa válido | `values` de um `HashMap` com uma chave `NaN` lança `TypeError` ao ser percorrido (o UP110, que o 3.14.5 corrigiu no `LinkedHashMap`) | continua no 3.14.5 | não buscado |
| UP235 | dartdevc | resultado errado sem aviso | um `LinkedHashSet` ou `LinkedHashMap` com `equals` e `hashCode` próprios guarda um `NaN` só, quando a igualdade (`==`) separa cada um | continua no 3.14.5 | não buscado |
| UP247 | VM | programa válido que nunca termina | `(-0x8000000000000000).gcd(3)`: com o menor inteiro de um dos lados e outro que não seja `0`, `1`, `-1` nem ele mesmo, `gcd` não volta | continua no 3.14.5 | não buscado |
| UP249 | dartdevc | resultado errado sem aviso | duas instanciações iguais de uma função genérica (`int Function(int) a = id, b = id;`) são `==` mas têm `hashCode` diferente: um `Set` guarda as duas e um `Map` não acha a outra | continua no 3.14.5 | não buscado |
| UP210 | Compilador comum (CFE) | parada do compilador | um membro externo de uma extensão genérica com `@Native` para o compilador ao gravar o programa (`StructuralParameter … is not indexed`) | continua no 3.14.5 | não buscado |
| UP211 | Compilador comum (CFE) | parada do compilador | uma variável externa com `@Native<Pointer<Void>?>` para o compilador (`Invalid type InterfaceType(Pointer<Void>?)`) | só no 3.14.5; o 3.6.2 compila | não buscado |
| UP250 | Compilador comum (CFE) | programa válido recusado | dentro de uma extensão, o nome simples de uma variável `external` dela não é achado | corrigido no 3.14.5 | não buscado |
| UP252 | dart2js | resultado errado sem aviso | a escrita dinâmica num setter que reescreve um campo herdado não confere o tipo: `(B() as dynamic).a = 'x'`, com `set a(int v)`, entra no setter | continua no 3.14.5 | não buscado |
| UP257 | VM | resultado errado sem aviso | `<int?>[1] is List<FutureOr<int>?>` dá `false`, e o mesmo com `Future`; no 3.14.5, também `null is FutureOr<FutureOr<int>?>` quando o tipo vem de um parâmetro | continua no 3.14.5 | não buscado |
| UP258 | dart2js | resultado errado sem aviso | uma lista de JavaScript congelada (`Object.freeze`) tem outro `hashCode` a cada leitura: um `Set` e um `Map` não a acham | continua no 3.14.5 | não buscado |
| UP259 | Compilador comum (CFE) e analyzer | programa válido recusado | `case (int, int) Function(int) f`: um padrão sem `final` com uma função que devolve um *record* é recusado; com `final` é aceito | continua no 3.14.5 | não buscado |
| UP253 | analyzer | programa válido recusado | o limite superior de dois tipos aninhados 100 níveis (`List<List<…int>>` e `List<List<…double>>`) sai `Object?` no 3.14.5, e devolver ou atribuir o resultado ao tipo de mesma forma com `num` dá `return_of_invalid_type`; com 99 níveis não dá, e o analyzer 3.6.2 e `dart run` 3.6.2 e 3.14.5 aceitam | regressão no 3.14.5 | não buscado |
| UP260 | Compilador comum (CFE) | resultado errado sem aviso | a atribuição a um setter de `extension` ou de *extension type*, usada como valor, avalia o lado direito antes do objeto: `print(a().s = b())` chama `b` e depois `a` | continua no 3.14.5 | não buscado |
| UP262 | dart2js | resultado errado sem aviso | um `break` de bloco que passa por dois `try` perde a escrita do `finally` de fora, e com `await` no `finally` outro objeto é escrito no lugar | continua no 3.14.5 | não buscado |
| UP255 | dartdevc | resultado errado sem aviso | um mapa ou conjunto comum (`{}`, `LinkedHashMap`, `HashMap`, `LinkedHashSet`, `HashSet`) guarda um `NaN` só, onde `NaN == NaN` é falso e a VM guarda cada um; as cópias (`Map.of`, `toSet`) também | continua no 3.14.5 | não buscado |
| UP256 | VM | parada de programa válido | `entries` de um `LinkedHashMap` com uma chave `NaN` lança `TypeError` ao ser percorrido (procura o valor de cada chave) | corrigido no 3.14.5 | não buscado |
| UP266 | dartdevc | resultado errado sem aviso | `super.m == m` dá `true` quando uma interface torna `covariant` o parâmetro do método herdado, cujo tipo é o parâmetro de tipo da classe: a classe tem um método próprio, e os dois não são o mesmo | corrigido no 3.14.5 | não buscado |
| UP267 | dartdevc | resultado errado sem aviso | um método genérico de um *mixin* não confere o argumento de tipo contra o limite que a interface torna covariante: `o.make<String>()` roda com `S extends num` | continua no 3.14.5 quando a superclasse também tem o método | não buscado |
| UP192 | dart2js | resultado errado sem aviso | `List.generate(n, (i) async => e)` guarda o valor de `e` na lista, e não o futuro: `Future.wait` da lista cai com `TypeError` | continua no 3.14.5 | não buscado |
| UP263 | dartdevc | resultado errado sem aviso | um conjunto ou mapa constante não lança em sete membros que mudam a coleção (`removeAll`, `retainAll`, `removeWhere` e `retainWhere` do conjunto; `update`, `updateAll` e `removeWhere` do mapa) quando nada mudaria, e chama as funções recebidas | continua no 3.14.5 | não buscado |
| UP271 | dartdevc | resultado errado sem aviso | `first =` e `last =` de uma lista vazia lançam `RangeError`, e não o `StateError` de `first` e `last` | continua no 3.14.5 | não buscado |
| UP268 | dart2js e dartdevc | resultado errado sem aviso | numa *mixin*, `super.m(1, 2)` perde o segundo argumento quando o método que a aplicação alcança só tem um parâmetro; com argumentos a menos, o dart2js termina com erro interno | continua no 3.14.5 | não buscado |
| UP272 | analyzer | programa válido recusado | `super != x` numa *mixin*: a classe que a aplica é recusada por não ter "the super-invoked setter '!'" | continua no 3.14.5 | não buscado |

## Texto para as issues

### UP01

**VM: the JIT uses all memory on a value of type `X extends FutureOr<X>`**

```dart
import 'dart:async';

void f<X extends FutureOr<X>>(X x, FutureOr<Object> y, bool b) {
  final z = b ? x : y;
  print([z].runtimeType);
}

void main() => f<Object>(1, 2, false);
```

- **Expected:** Prints `List<Object?>`, as the executable of `dart compile exe` does in both versions.
- **Actual:** `dart run` 3.6.2 and 3.14.5 never print. Memory grows by about 2 GB per second; both passed 38 GB on a 16 GB machine before they were killed. The program compiles to kernel without a problem (`dart compile kernel`), and running that file fails the same way, so it is not the front end. With `f<int?>(null, 2, true)` as the call, the same.
- **Notes:** Declaring and calling a function with that bound is not enough, nor is creating a class with it: the conditional expression or the list is needed.
- *Origem:* suíte oficial de linguagem, 24/12/2026.

### UP02

**VM: a pending `return` is replaced by one that an inner `finally` abandons with `break`**

```dart
int f() {
  try {
    return 1;
  } finally {
    a:
    {
      try {
        return 2;
      } finally {
        break a;
      }
    }
  }
}

void main() => print(f()); // Expected: 1
```

- **Expected:** Prints `1`. dart2js and dartdevc 3.6.2 and 3.14.5 do.
- **Actual:** The VM 3.6.2 and 3.14.5 print `2`.
- **Notes:** The same happens when the inner `finally` throws and the exception is caught outside. Read #25847 (closed) first, about what the language says of `finally`.
- *Origem:* programas aleatórios do SSA (`docs/JS-IR-E-INFERENCIA.md`).

### UP03

**VM and DDC: the setter of a covariant `late final` field does not check its argument**

```dart
class A<T> {
  late final T x;
}

void main() {
  final a = A<int>();
  final A<Object> b = a;
  b.x = 'text'; // Expected: TypeError
  final int i = a.x;
  print(i);
}
```

- **Expected:** `TypeError` at `b.x = 'text'`. dart2js -O2 throws. A field that is `late T x` or `T? x` is checked in the VM too.
- **Actual:** The VM and dartdevc, 3.6.2 and 3.14.5, store the string and then read it as an `int`: the program prints `text`. The type system is unsound here.
- *Origem:* `corpus/js/374_late_final_covariante`.

### UP04

**CFE: a private symbol as the default value inherited by `super.x` becomes the one of the subclass library**

`base.dart`:

```dart
class Base {
  final Symbol symbol;
  Base([this.symbol = #_own]);
  bool get isOwn => symbol == #_own;
}
```

`main.dart`:

```dart
import 'base.dart';

class Outside extends Base {
  Outside([super.symbol]);
}

void main() {
  print(Base().isOwn); // true
  print(Outside().isOwn); // Expected: true
}
```

- **Expected:** Prints `true` twice: the default value is the constant of the parameter above.
- **Actual:** VM and dartdevc 3.6.2, and VM, dartdevc and dart2js 3.14.5, print `true` and `false`. dart2js 3.6.2 prints `true` twice.
- **Notes:** The front end copies the expression and evaluates it again in the library of the subclass, where `#_own` is another symbol.
- *Origem:* `corpus/js/491_private_symbol_as_an_inherited_default`.

### UP05

**DDC: in an `async`, `sync*` or `async*` function, the closures of a `for` capture the variable of the last iteration**

```dart
Future<void> main() async {
  final fs = <int Function()>[];
  for (var i = 0, first = () => i; i < 3; i++) {
    fs.add(first);
    fs.add(() => i);
  }
  print(fs.map((f) => f()).toList()); // Expected: [0, 0, 0, 1, 0, 2]
}
```

- **Expected:** `[0, 0, 0, 1, 0, 2]`, as the VM and dart2js print, and as dartdevc prints when `main` is not `async`.
- **Actual:** dartdevc 3.6.2 and 3.14.5 print `[3, 3, 3, 3, 3, 3]`: the closures of the body share one variable too.
- **Notes:** `sync*` and `async*` bodies do the same:

```dart
Iterable<int Function()> numbers() sync* {
  for (var i = 0; i < 3; i++) {
    yield () => i;
  }
}

Stream<int Function()> stream() async* {
  for (var i = 0; i < 3; i++) {
    yield () => i;
  }
}

Future<void> main() async {
  final a = numbers().toList(), b = await stream().toList();
  print(a.map((f) => f()).toList()); // Expected: [0, 1, 2]
  print(b.map((f) => f()).toList()); // Expected: [0, 1, 2]
}
```

  dartdevc 3.6.2 and 3.14.5 print `[3, 3, 3]` twice. The variable is a property of the one `asyncScope` object of the loop, which an iteration does not copy. A `for` with no `await` or `yield` in it is right, and so are a `for-in` and a variable declared in the body.
- *Origem:* `corpus/js/274_captura_do_for_e_inferencias_de_retorno.dart`; 01/01/2027, caso da JS142 (`sync*` e `async*`).

### UP06

**DDC: the constant `-0.0` loses its sign**

```dart
const negZero = -0.0;

void main() {
  print(1 / negZero); // Expected: -Infinity
  print(1 / -negZero); // Expected: Infinity
}
```

- **Expected:** `-Infinity` and `Infinity`, as the VM and dart2js print.
- **Actual:** dartdevc 3.6.2 and 3.14.5 print `Infinity` and `-Infinity`.
- **Notes:** The value put in place of the name is written `0`. #65054 (open) is about `-0.0` as an element of a `Set` or a key of a `Map`; it may have another cause.
- *Origem:* `corpus/js/470_signs_next_to_signs.dart`.

### UP07

**DDC: an overriding getter is ignored when the class also brings a covariant setter from an interface**

```dart
abstract class G<T> {
  T get g;
  set g(T v);
}

class P {
  num g = 4;
}

class C extends P implements G<num> {
  @override
  num get g => super.g * 2;
}

void main() => print(C().g); // Expected: 8
```

- **Expected:** Prints `8`, as the VM and dart2js.
- **Actual:** dartdevc 3.6.2 and 3.14.5 print `4`: the getter written in `C` is not called.
- *Origem:* `corpus/js/422_setter_covariance_from_a_subclass.dart`.

### UP08

**DDC: a final field of a `mixin class` is overwritten through the setter of the superclass**

```dart
class A {
  int a = 1;
  int get read => a;
}

mixin class M {
  final int a = 7;
}

class Z extends A with M {}

void main() {
  final Z z = Z();
  final A up = z;
  up.a = 5; // Calls the setter of A; the field of M is final.
  print(z.a); // Expected: 7
}
```

- **Expected:** Prints `7`, as the VM and dart2js: the write goes to the field of `A`.
- **Actual:** dartdevc 3.6.2 and 3.14.5 print `5`.
- *Origem:* `corpus/js/373_campo_sob_acessor_herdado.dart`.

### UP09

**DDC: the `noSuchMethod` setter of an interface changes the final field of an enum**

```dart
abstract class I {
  int _x = 0;
}

enum E implements I {
  a;

  @override
  final int _x = 1;
  @override
  dynamic noSuchMethod(Invocation i) => 'ignored';
}

void main() {
  final I e = E.a;
  e._x = 5; // noSuchMethod
  print(E.a._x); // Expected: 1
}
```

- **Expected:** Prints `1`, as the VM and dart2js: the write calls `noSuchMethod`.
- **Actual:** dartdevc 3.6.2 and 3.14.5 print `5`.
- *Origem:* `corpus/js/373_campo_sob_acessor_herdado.dart`.

### UP10

**DDC: writes to a private covariant field of a mixin are not checked**

```dart
mixin M<T> {
  T? _x;
}

class C<T> with M<T> {}

void main() {
  final c = C<int>();
  final C<Object> o = c;
  o._x = 'text'; // Expected: TypeError
  print(c._x);
}
```

- **Expected:** `TypeError`, as the VM and dart2js -O2. dartdevc throws too if the field is public.
- **Actual:** dartdevc 3.6.2 and 3.14.5 print `text`: an `int?` field holds a string.
- *Origem:* `corpus/js/416_covariant_fields_dartdevc_does_not_check.dart`.

### UP11

**DDC: writes to a private `covariant` field that a subclass narrows are not checked**

```dart
class A {}

class B extends A {}

class Base {
  covariant A _x = A();
}

class Narrow extends Base {
  @override
  B _x = B();
}

void main() {
  final n = Narrow();
  final Base b = n;
  b._x = A(); // Expected: TypeError
  final B y = n._x;
  print(y);
}
```

- **Expected:** `TypeError`, as the VM and dart2js -O2. dartdevc throws too if the field is public.
- **Actual:** dartdevc 3.6.2 and 3.14.5 print `Instance of 'A'`: a variable of type `B` holds an `A`.
- *Origem:* `corpus/js/371_campo_privado_covariante`, `416`.

### UP12

**DDC: the named argument of an inherited private method that an interface makes covariant is not checked**

```dart
abstract class Taker<T> {
  String _m(T x, {T? y});
}

class Plain {
  String _m(num x, {num? y}) => '$x $y';
}

class C extends Plain implements Taker<num> {}

void main() {
  final Taker<Object> t = C();
  print(t._m(1, y: 'text')); // Expected: TypeError
}
```

- **Expected:** `TypeError`, as the VM and dart2js -O2. dartdevc throws too if the method is public.
- **Actual:** dartdevc 3.6.2 and 3.14.5 print `1 text`.
- *Origem:* `corpus/js/412_covariancia_de_nomes_privados`.

### UP13

**DDC: initializing a private final field calls the setter with the same name**

```dart
class P {
  final String _n;
  P(this._n);
  set _n(String v) => print('setter called with $v');
}

void main() => print(P('a')._n); // Expected: only "a"
```

- **Expected:** Prints `a`, as the VM and dart2js.
- **Actual:** dartdevc 3.6.2 and 3.14.5 print `setter called with a` and `null`: the field is never set. A public field works.
- *Origem:* `corpus/js/437_setters_beside_final_variables`.

### UP14

**DDC: dynamic write to a final field that overrides an assignable one throws `NoSuchMethodError`**

```dart
class A {
  int x = 1;
}

class B extends A {
  @override
  final int x = 2;
}

void main() {
  final dynamic b = B();
  b.x = 5; // Calls the setter inherited from A.
  print(b.x); // Expected: 2
}
```

- **Expected:** Prints `2`, as the VM and dart2js: the inherited setter is called.
- **Actual:** dartdevc 3.6.2 and 3.14.5 throw `NoSuchMethodError: 'x='`.
- *Origem:* `corpus/js/370`, `375`, `376`.

### UP15

**DDC: dynamic call with a named argument called `hasOwnProperty` fails**

```dart
void f({int? toString, int? hasOwnProperty}) => print('$toString $hasOwnProperty');

void main() {
  final dynamic g = f;
  g(toString: 1, hasOwnProperty: 2); // Expected: 1 2
}
```

- **Expected:** Prints `1 2`, as the VM and dart2js.
- **Actual:** dartdevc 3.6.2 and 3.14.5 throw `TypeError: optionalNamed.hasOwnProperty is not a function`.
- **Notes:** The names are looked up in plain `{}` objects. `Object.create(null)` and `in` avoid it.
- *Origem:* `corpus/js/355_auditoria_b25_named_prologue.dart`.

### UP16

**DDC: a class with a member called `$ti` breaks type tests**

```dart
class C {
  int $ti = 1;
}

void main() {
  final Object c = C();
  print(c is List<int>); // Expected: false
  print((c as C).$ti); // Expected: 1
  print(c.runtimeType); // Expected: C
}
```

- **Expected:** Prints `false`, `1` and `C`, as the VM.
- **Actual:** dartdevc 3.6.2 and 3.14.5 throw `TypeError: Cannot create property 'Symbol(_isSubtypeCache)' on number '1'`.
- **Notes:** The runtime reads the type of the object from the property `$ti`, which the field of the program takes.
- *Origem:* `corpus/js/443_names_with_dollar.dart`.

### UP17

**DDC: `WeakReference` and `Finalizer` have no fallback, unlike dart2js**

```dart
void main() => print(WeakReference(Object()).target != null);
```

- **Expected:** Prints `true` also where JavaScript has no `WeakRef` (Firefox before 79, Safari before 14.1, Chrome before 84), as dart2js does.
- **Actual:** dartdevc 3.6.2 and 3.14.5: `ReferenceError: WeakRef is not defined`. To see it in a new browser, `delete globalThis.WeakRef` before loading the program.
- **Notes:** `js_runtime/lib/core_patch.dart` looks for the constructor (`_findWeakRefConstructor`); `js_dev_runtime/patch/core_patch.dart` writes `new WeakRef(#)`.
- *Origem:* JS59, Firefox 78 e Safari 11.1.2 reais.

### UP18

**DDC: changing a list during `for`-`in` does not throw `ConcurrentModificationError`**

```dart
void main() {
  final l = [1, 2, 3];
  for (final x in l) {
    print(x);
    if (x == 1) l.add(4);
  } // Expected: ConcurrentModificationError after 1
}
```

- **Expected:** Prints `1` and throws, as the VM and dart2js.
- **Actual:** dartdevc 3.6.2 and 3.14.5 print `1`, `2`, `3` and `4`.
- **Notes:** The loop is written as the `for`-`of` of JavaScript. It may be intended; ask before calling it a defect.
- *Origem:* `corpus/js/408_lista_alterada_durante_o_laco.dart`.

### UP19

**CFE: stack overflow with `X extends FutureOr<X>` in a conditional expression**

```dart
import 'dart:async';

extension S<T> on T {
  T check<R extends T Function(T)>() => this;
}

void f<X extends FutureOr<X>>(X x, bool b) {
  final z = b ? x : ((throw 0) as FutureOr<X>);
  z.check<FutureOr<X> Function(FutureOr<X>)>();
}

void main() => f<Object>(1, true);
```

- **Expected:** Compiles: `dart analyze` 3.14.5 finds no error.
- **Actual:** `dart compile kernel` 3.6.2 and 3.14.5: `Crash when compiling ... Stack Overflow`, in `Types.performSubtypeCheck` (`pkg/kernel/lib/src/types.dart`). In 3.6.2 the line of `check` is not needed. In 3.6.2 an assignment is enough: `void f<X extends FutureOr<X>>(X x) { FutureOr<Object> z = x; }`; 3.14.5 refuses that program with an ordinary error.
- **Notes:** The test of the SDK for this rule, `tests/language/least_upper_bound/least_upper_bound_greatest_closure_2_test.dart`, crashes both versions in the same way. #46524 (open since 2021) reports a stack overflow of the analyzer with that test.
- *Origem:* suíte oficial de linguagem, 24/12/2026.

### UP20

**analyzer: stack overflow in `isNonNullable` with `X extends FutureOr<X>`**

```dart
import 'dart:async';

void f<X extends FutureOr<X>>(X x, FutureOr<Object> y, bool b) {
  final z = b ? x : y;
  print([z].runtimeType);
}

void main() => f<Object>(1, 2, false);
```

- **Expected:** No issue, as 3.14.5 answers.
- **Actual:** `dart analyze` 3.6.2: `Internal error: Stack Overflow`, in `TypeSystemImpl.isNonNullable`.
- **Notes:** Fixed in 3.14.5: no issue to open. Kept for the record.
- *Origem:* a mesma família do UP01.

### UP21

**VM: string interpolation evaluates all expressions before the first `toString`**

```dart
class T { String toString() => throw 'first'; }
void main() {
  try { print('${T()}${throw 'second'}'); } catch (e) { print(e); }
}
```

- **Expected:** Prints `first`: the value of each expression becomes a string before the next expression is evaluated. dart2js and dartdevc 3.6.2 and 3.14.5 do.
- **Actual:** `dart run` and `dart compile exe` 3.6.2 and 3.14.5 print `second`.
- **Notes:** Already reported: #34223 (open) has the cause, #53981 (open) the failure of `tests/language/string/interpolation_and_buffer_test.dart`. Nothing to open.
- *Origem:* suíte oficial de linguagem, 24/12/2026.

### UP22

**VM: `FutureOr<FutureOr<int>?>?` is not normalized**

```dart
import 'dart:async';
typedef N<T> = T?;
Type t<T>() => T;
void main() {
  print(t<N<FutureOr<FutureOr<int>?>>>());
  print(t<N<FutureOr<FutureOr<int>?>>>() == t<FutureOr<FutureOr<int>?>>());
}
```

- **Expected:** Prints `FutureOr<FutureOr<int>?>` and `true`: `T?` is `T` when `T` is `FutureOr<S>` with a nullable `S`. dart2js and dartdevc 3.6.2 and 3.14.5 do.
- **Actual:** `dart run` and `dart compile exe` 3.6.2 and 3.14.5 print `FutureOr<FutureOr<int>?>?` and `false`.
- **Notes:** Cause: `AbstractType::NormalizeFutureOrType` (`runtime/vm/object.cc`) asks whether the result of `UnwrapFutureOr()` is nullable, and that function goes through every nested `FutureOr`, so it returns `int` and the `?` of the inner `FutureOr` is lost. `FutureOr<int?>?` is normalized. The test of the SDK is `tests/language/type_object/futureor_tostring_test.dart`.
- *Origem:* suíte oficial de linguagem, 24/12/2026.

### UP23

**A factory that redirects to a deferred library works before `loadLibrary()`**

`main.dart`:

```dart
import 'lib.dart' deferred as lib;
class C { C(); factory C.a() = lib.D; }
void main() {
  try { print(C.a()); } catch (e) { print('not loaded'); }
}
```

`lib.dart`:

```dart
import 'main.dart';
class D extends C { String toString() => 'D'; }
```

- **Expected:** Prints `not loaded`: `tests/language/deferred/redirecting_factory_test.dart` expects an error before the library is loaded.
- **Actual:** `dart run`, dart2js and dartdevc 3.6.2 and 3.14.5 print `D`.
- **Notes:** All of them fail in the same way, so the cause may be in the front end, which would redirect without the check; we did not confirm it. The status file of the SDK lists that test as a crash and points to #23408 (closed, about another failure) and #30273 (open, the deferred loading of the front end). Read #30273 first.
- *Origem:* suíte oficial de linguagem, 24/12/2026.

### UP24

**CFE: `FutureOr<Object?>` is refused where `FutureOr<Object>?` is expected**

```dart
import 'dart:async';
FutureOr<Object>? f(FutureOr<Object?> b) => b;
void main() => print(f(null));
```

- **Expected:** Compiles and prints `null`. `FutureOr<Object?>` is a subtype of `FutureOr<Object>?` when `Future<Object?>` and `Object?` are, and both are. `dart analyze` 3.6.2 and 3.14.5 finds no error.
- **Actual:** `dart run`, dart2js and dartdevc 3.6.2 and 3.14.5: `A value of type 'FutureOr<Object?>' can't be returned from a function with return type 'FutureOr<Object>?'`.
- **Notes:** At run time the VM and dart2js agree with the analyzer: `<FutureOr<Object?>>[] is List<FutureOr<Object>?>` is `true`, and so is the opposite.
- *Origem:* suíte oficial de linguagem, 24/12/2026.

### UP25

**CFE: a variable with a generic function is instantiated to `Never` as an argument of a generic call**

```dart
T id<T>(T v) => v;
void apply<A>(A Function(A) f, A value) => print(f(value));
void main() {
  final f = id;
  apply(id, 1);
  apply(f, 1);
}
```

- **Expected:** Prints `1` twice: `f` has the same type as `id`. `dart analyze` 3.6.2 and 3.14.5 finds no error.
- **Actual:** `dart run` and dartdevc 3.6.2 and 3.14.5 refuse the last call: `The argument type 'Never Function(Never)' can't be assigned to the parameter type 'int Function(int)'`. `apply(id, 1)` compiles.
- **Notes:** In the source of 3.14.5, a tear-off is instantiated in the context that still has unknown parts (`instantiateTearOff`), and a variable goes through `ensureAssignableResult`, which first closes the context with `computeGreatestClosure`, so the parameter becomes `Never`. The specification, in "Generic Function Instantiation" (`dartLangSpec.tex`), speaks of "an expression whose static type G is a generic function type" and does not separate a tear-off from a variable. It leaves the computation of the type arguments to a future version, and `inference.md` has a TODO for it.
- *Origem:* investigação do JS74, 24/12/2026.

### UP26

**dart2js: with optimizations, a dynamic call does not check the number of type arguments**

```dart
int one() => 1;
void main() {
  dynamic o = one;
  try { print(o<int>()); } on NoSuchMethodError { print('NoSuchMethodError'); }
}
```

- **Expected:** Prints `NoSuchMethodError`, as the VM, dartdevc and dart2js -O0 3.6.2 and 3.14.5 do.
- **Actual:** dart2js 3.6.2 and 3.14.5, from -O1 to -O4, print `1`.
- **Notes:** The same happens to closures, to generic functions with too many type arguments, to methods and to `list.add<int>(1)`. With 3.14.5, `-O1 --disable-rti-optimization` checks again, so the cause is in the optimizations of run-time types. We do not know whether it is an intended trade, but the help of `dart compile js` says that the optimizations of -O2 "respect the language semantics and are safe for all programs".
- *Origem:* suíte oficial de linguagem (`vm/regress_39283_test`), 24/12/2026.

### UP27

**DDC: a named constructor `name` under a static getter `name` of the superclass stops the program when it loads**

```dart
class S {
  static String get name => 'S';
}

class C extends S {
  final int n;
  C.name(this.n);
}

void main() => print(C.name(2).n);
```

- **Expected:** Prints `2`. The VM and dart2js 3.6.2 and 3.14.5 do.
- **Actual:** dartdevc 3.6.2 and 3.14.5: `TypeError: Cannot set property name_ of class S extends core.Object { ... } which has only a getter`, when the module loads.
- **Notes:** Cause (`pkg/dev_compiler/lib/src/kernel/compiler.dart`, and `compiler_new.dart` in 3.14.5): the static member and the constructor are both emitted as `name_`. `_defineValueOnClass` should use `dart.defineValue` here, but it receives the JavaScript name, `name_`, and `_superclassHasStatic` looks for it among the Dart names of the members, where it is `name`. The plain assignment then finds the inherited accessor, which has no setter.
- *Origem:* caso 475 do corpus, 24/12/2026.

### UP28

**analyzer: a generic function is accepted where `FutureOr` of a function type is expected**

```dart
import 'dart:async';
T id<T>(T v) => v;
void main() {
  FutureOr<int Function(int)> f = id;
  print(f is int Function(int));
}
```

- **Expected:** An error at `= id`, as the VM, dart2js and dartdevc 3.6.2 and 3.14.5 give. The specification, in "Generic Function Instantiation" (`dartLangSpec.tex`), instantiates when "the context type is a non-generic function type F", and `FutureOr<F>` is not one.
- **Actual:** `dart analyze` 3.6.2 and 3.14.5: `No issues found!`. The program does not compile.
- **Notes:** Cause: `insertGenericFunctionInstantiation` (`pkg/analyzer/lib/src/generated/resolver.dart`) calls `typeSystem.flatten(contextType)` before it asks whether the context is a function type. It may be better to accept it in the front end too: ask in the issue.
- *Origem:* investigação do JS74, 24/12/2026.

### UP29

**A dynamic call of an extension method uses the bound of the extension, not the type argument of the receiver**

```dart
extension E<S extends num> on List<S> {
  Type kind<R extends S>() => R;
}

void main() {
  dynamic kind = <int>[1].kind;
  print(kind());
}
```

- **Expected:** Prints `int`: `S` is `int` for this receiver, so the missing `R` is `int`. The same method declared in a class does.
- **Actual:** `dart run`, `dart compile exe`, dart2js and dartdevc 3.6.2 and 3.14.5 throw a `TypeError`: in the VM, `type 'num' is not a subtype of type 'int' of 'R'`.
- **Notes:** All the tools fail in the same way, so the cause may be the default type argument that the front end writes in the tear-off of the extension method: `num`, the bound of `S`. We did not confirm it.
- *Origem:* investigação do N47, 24/12/2026.

### UP30

**CFE: a factory that redirects to a type alias loses the type arguments of the alias**

`cfe4.dart`:

```dart
class N<T extends num> implements Base { N(); }
typedef Alias = N<double>;
abstract class Base { factory Base() = Alias; }
void main() {
  print(Base().runtimeType);
  print(Alias().runtimeType);
}
```

`cfe6.dart`:

```dart
class W<A, B> implements Base { W(); }
typedef Swap<X, Y> = W<Y, X>;
abstract class Base { factory Base() = Swap<int, String>; }
void main() {
  print(Base().runtimeType);
  print(Swap<int, String>().runtimeType);
}
```

- **Expected:** Prints `N<double>` twice: `Alias` is `N<double>`.
- **Actual:** `dart run`, dart2js and dartdevc 3.6.2 and 3.14.5 print `N<num>` and then `N<double>`.
- **Notes:** The class is instantiated to its bound, as if the alias were the class itself. `dart analyze` finds no error. In the second program (`cfe6.dart`), the arguments written on the alias go to the class in the order they were written: it prints `W<int, String>` and then `W<String, int>`, and should print the latter twice.
- **Raw generic alias:** in the program below the arguments of the alias are not written. 3.6.2 and 3.14.5 give the same results.

```dart
typedef Alias<X> = Target<X, List<X>>;
class Source<T> {
  Source();
  factory Source.redirect() = Alias.make;
  factory Source.call() {
    return Alias.make();
  }
}
class Target<A, B> implements Source<A> { Target.make(); }
void main() {
  print(Source<double>.redirect().runtimeType);
  print(Source<double>.call().runtimeType);
}
```

  `dart run`, dart2js and dartdevc print `Target<double, dynamic>` and then `Target<double, List<double>>`. The call infers `X` and expands the alias; the redirection infers the parameters of the class, so nothing gives a value to `B`. The expected output is the second line twice. `dart analyze` infers nothing in the redirection: it reads `Alias` as `Alias<dynamic>` and reports `redirect_to_invalid_return_type` ("The return type 'Target<dynamic, List<dynamic>>' of the redirected constructor isn't a subtype of 'Source<T>'"). So the analyzer and the front end also disagree on whether the program is valid. The specification puts both uses in one list ("Type Aliases", an alias used as a class: an instance creation and the redirectee of a redirecting factory), but neither it nor `inference.md` says how the missing arguments of a redirection are inferred; the expected output follows the one of the call.
- *Origem:* suíte oficial de linguagem, 24/12/2026; o alias sem argumentos, prova longa de 01/01/2027.

### UP31

**CFE: a factory that redirects to a generic type alias expects the type arguments of the class**

```dart
class S<T> { S(); factory S.a() = Alias<int>; }
class R<A, B> implements S<B> { R(); }
typedef Alias<X> = R<List<X>, Never>;
void main() { print(S<int>.a().runtimeType); }
```

- **Expected:** Compiles and prints `R<List<int>, Never>`: `Alias` has one type parameter. `dart analyze` 3.6.2 and 3.14.5 finds no error.
- **Actual:** `dart run`, dart2js and dartdevc 3.6.2 and 3.14.5: `Expected 2 type arguments.`
- **Notes:** Probably the same cause as UP30: the redirection looks at the class behind the alias. We did not confirm it in the source.
- *Origem:* suíte oficial de linguagem, 24/12/2026.

### UP35

**`return future;` in the `try` of an `async` function does not wait for the future**

```dart
Future<String> f() async => throw 'f';
Future<String> g() async {
  try { return f(); } catch (e) { return 'caught'; } finally { print('finally'); }
}
Future<void> main() async {
  try { print(await g()); } catch (e) { print('escaped $e'); }
}
```

- **Expected:** Prints `finally` and `caught`: the specification, in "Return", awaits a value that is a future of the returned type before the function returns.
- **Actual:** `dart run`, dart2js and dartdevc 3.6.2 and 3.14.5 print `finally` and `escaped f`.
- **Notes:** Already reported: #44395 (open). `dart analyze` 3.14.5 warns (`unawaited_return_in_try_block`). dartforge does the same as the VM on purpose, since packages depend on the order of the events. Nothing to open.
- *Origem:* suíte oficial de linguagem (`async/return_throw_test`), 24/12/2026.

### UP36

**VM RegExp: with `multiLine`, `^` at the start of the input fails inside a lookbehind**

```dart
void main() {
  // `^` with multiLine, at the very start of the input, inside a lookbehind
  for (final s in ['Bx', 'a\nBx']) {
    print(RegExp(r'(?<=^B)', multiLine: true).allMatches(s).map((m) => '${m.start}..${m.end}').toList());
  }
  print(RegExp(r'(?<=^B)').allMatches('Bx').map((m) => '${m.start}..${m.end}').toList());
}
```

- **Expected:** Prints `[1..1]`, `[3..3]` and `[1..1]`: the start of the input is also the start of a line.
- **Actual:** `dart run` 3.6.2 prints `[]`, `[3..3]` and `[1..1]`. dart2js, dartdevc and the VM 3.14.5 are right.
- **Notes:** Nothing to open.
- *Origem:* motor de expressões regulares (N51), 24/12/2026.

### UP37

**VM RegExp: a quantified group with only a negative lookbehind is refused**

```dart
void main() {
  // a quantified group whose body is a negative lookbehind
  try {
    print(RegExp(r'(?:(?<!x))*').hasMatch('a'));
  } on FormatException catch (e) {
    print('refused: ${e.message}');
  }
}
```

- **Expected:** Prints `true`.
- **Actual:** `dart run` 3.6.2 throws a `FormatException`: `invalid quantifier`. dart2js, dartdevc and the VM 3.14.5 are right.
- **Notes:** Nothing to open.
- *Origem:* motor de expressões regulares (N51), 24/12/2026.

### UP38

**VM RegExp: a group name with a code point escape is refused without `unicode`**

```dart
void main() {
  // group name written with an escape, without the unicode flag
  final src = r'(?<' '\\' r'u{62}>x)';
  print(src);
  try {
    print(RegExp(src).firstMatch('x')!.namedGroup('b'));
  } on FormatException catch (e) {
    print('refused: ${e.message}');
  }
}
```

- **Expected:** The second line is `x`: the group is named `b`.
- **Actual:** `dart run` 3.6.2 throws a `FormatException`: `Invalid Unicode escape sequence`. dart2js, dartdevc and the VM 3.14.5 are right.
- **Notes:** Nothing to open.
- *Origem:* motor de expressões regulares (N51), 24/12/2026.

### UP39

**RegExp: the `i` of an inline modifier leaks into `\w` after the group, with `unicode`**

```dart
void main() {
  // the inline modifier must not reach the part after the group
  final long = 'x' + String.fromCharCode(0x17f);
  try {
    print(RegExp(r'(?i:x)\w', unicode: true).hasMatch(long));
    print(RegExp(r'(?:x)\w', unicode: true).hasMatch(long));
  } on FormatException catch (e) {
    print('refused: ${e.message}');
  }
}
```

- **Expected:** Prints `false` twice: outside `(?i:x)` the case is not ignored, and U+017F is a word character only when it is.
- **Actual:** `dart run` 3.14.5, dart2js and dartdevc print `true` and `false`. The VM 3.6.2 has no inline modifiers and refuses the expression.
- **Notes:** The same happens in Node 24 without Dart, so the defect comes from V8, the origin of the VM engine: report it to V8 too.
- *Origem:* motor de expressões regulares (N51), 24/12/2026.

### UP40

**CFE: a named argument written before a positional one is evaluated before the function expression**

```dart
int f() { print('f'); return 1; }
int g() { print('g'); return 2; }
int Function(int, {int a}) get cbn { print('getter'); return (x, {a = 0}) => x + a; }
class K { static int Function(int, {int a}) get cs { print('static getter'); return (x, {a = 0}) => x + a; } }
int Function(int, {int a}) make() { print('make'); return (x, {a = 0}) => x + a; }
void main() { print(cbn(a: f(), g())); print(K.cs(a: f(), g())); print(make()(a: f(), g())); print(cbn(g(), a: f())); }
```

- **Expected:** The first three calls print `getter`, `static getter` and `make` before `f`: the function expression is evaluated before the arguments, as in the last call.
- **Actual:** `dart run`, dart2js and dartdevc 3.6.2 and 3.14.5 print `f`, `getter`, `g` in the first call, and the same order in the second and the third.
- **Notes:** Only when a named argument comes before a positional one. All the tools agree, so the cause is probably the front end, which moves such arguments to variables before the call. We did not confirm it in the source.
- *Origem:* ordem de avaliação no JavaScript (JS87), 24/12/2026.

### UP41

**CFE: a named argument written before a positional one is read too late in a call of an extension method**

```dart
extension X on int { String ex(Object? p, {Object? a}) => '$this $p a=$a'; }
String f(Object? p, {Object? a}) => '$p a=$a';
void main() { var x = 1; int ch() { x = 2; return 20; } print(5.ex(a: x, ch())); x = 1; print(f(a: x, ch())); x = 1; print(x.ex(a: x, ch())); }
```

- **Expected:** Prints `5 20 a=1`, `20 a=1` and `1 20 a=1`: `x` is read before `ch()` changes it.
- **Actual:** `dart run`, dart2js and dartdevc 3.6.2 print `a=2` in the two calls of the extension method. All are right in 3.14.5.
- **Notes:** Nothing to open.
- *Origem:* ordem de avaliação no JavaScript (JS87), 24/12/2026.

### UP42

**`dynamic` as a type argument of a class with a bound becomes the bound**

```dart
class C<T extends num> {}
void main() {
  print(<C<dynamic>>[].runtimeType);
  print(<C<Object?>>[].runtimeType);
  print(<C<num>>[].runtimeType);
  print(<C<dynamic>>[] is List<C<num>>);
  print(<C<Object?>>[] is List<C<num>>);
}
```

- **Expected:** Prints `List<C<dynamic>>` in the first line and `false` in the fourth: `C<dynamic>` is an allowed super-bounded type, like `C<Object?>`, which is kept.
- **Actual:** `dart run`, dart2js and dartdevc 3.6.2 and 3.14.5 print `List<C<num>>` and `true`. dart2js shortens the names, and answers the same in the fourth line.
- **Notes:** `dart analyze` finds no error. `C<Object?>` in the same place is not changed. All the tools agree, so it may be intended: ask before calling it a defect.
- *Origem:* suíte de tipos (FE11 a FE25), 24/12/2026.

### UP43

**CFE: the type argument `Object` of the superclass is not inferred for a mixin**

```dart
class A<T> {}
mixin M<T> on A<T> {
  Type get t => T;
}
class B extends A<Object> with M {}
void main() => print(B().t);
```

- **Expected:** Prints `Object`: `M` gets the type argument of `A<Object>`. `dart analyze` finds no error.
- **Actual:** `dart run`, dart2js and dartdevc 3.6.2 and 3.14.5: `can't implement both 'A<Object>' and 'A<dynamic>'`.
- **Notes:** With `A<int>` or `A<Object?>` it compiles; `Object?` gives `dynamic`. The cause is probably in the inference of the mixin (`BuilderMixinInferrer`), which takes the bound `Object` for a missing one.
- *Origem:* suíte de tipos (FE11 a FE25), 24/12/2026.

### UP44

**CFE: crash in a relational pattern with an operator of a generic extension**

```dart
class P<T> {
  const P();
}

extension X<T> on P<T> {
  bool operator <(T other) => true;
}

void main() {
  if (P<int>() case < 1) print('matched');
}
```

- **Expected:** Prints `matched`.
- **Actual:** `dart run` and dartdevc 3.6.2 stop while compiling: `Invalid argument(s): Type parameter StructuralParameter(T) is not indexed`. dart2js 3.6.2 writes no output. All are right in 3.14.5.
- **Notes:** Only when the type of the parameter mentions the type parameter of the extension. Nothing to open.
- *Origem:* revisão das correções de `extension` (JS104), 24/12/2026.

### UP45

**CFE: `||` pattern refused when the types of a variable are only equal after normalization**

```dart
import 'dart:async';
void f(Object? v) {
  switch (v) {
    case FutureOr<Object?> x || Object? x:
      print(x);
  }
}
void main() => f(1);
```

- **Expected:** Prints `1`. The feature specification of patterns, "Pattern variable sets", asks for types that are "structurally equivalent after `NORM()`", and `NORM(FutureOr<Object?>)` is `Object?`.
- **Actual:** `dart run`, dart2js and dartdevc 3.6.2 and 3.14.5: `Variable pattern 'x' doesn't have the same type or finality in all cases.`
- **Notes:** `dart analyze` 3.6.2 and 3.14.5 finds no error, only dead code.
- *Origem:* suíte de tipos (FE11 a FE25), 24/12/2026.

### UP47

**dart2js: instantiations of a generic function with different type arguments are equal when their function types are the same**

```dart
void shows<T>() => print(T);
const constant = shows<int> == shows<String>;
const inSet = {shows<int>, shows<String>};
void main() {
  final list = [shows<int>, shows<String>];
  list[0]();
  list[1]();
  print(constant);
  print(list[0] == list[1]);
  print(list.toSet().length);
  final elements = inSet.toList();
  print('${elements.length} ${elements[0] == elements[1]}');
}
```

- **Expected:** Prints `int`, `String`, `false`, `false`, `2` and `2 false`, as `dart run` does. The language specification, "Generic Function Instantiation", says that "no notion of equality is appropriate when the type arguments differ, even if the resulting function objects turn out to have exactly the same type at run time".
- **Actual:** dart2js 3.6.2 and 3.14.5 print `true`, `1` and `2 true` in the last three lines, from -O0 to -O4. The constant comparison is `false`, so the answer depends on when it is computed, and a constant set has two equal elements.
- **Notes:** `Instantiation.operator ==` in `sdk/lib/_internal/js_runtime/lib/instantiation.dart` compares the generic closure and `runtimeType`, which is the type of the function, and not the type arguments. dartdevc 3.6.2 is right. The issue #47054 ("RTI need doesn't take closure equality into account") is similar and was closed as fixed.
- *Origem:* igualdade de destaques constantes (JS109), 24/12/2026.

### UP48

**AOT: `NativeFinalizer.callback` is null in an executable**

```dart
import 'dart:ffi';

void main() {
  final address = Pointer<NativeFinalizerFunction>.fromAddress(4096);
  final callback = NativeFinalizer(address).callback;
  print([callback.runtimeType, callback == address]);
}
```

- **Expected:** `[Pointer<Never>, true]`, as `dart run` 3.14.5 prints. The type of the getter, `Pointer<NativeFinalizerFunction>`, does not accept `null`.
- **Actual:** The executable that `dart compile exe` 3.14.5 makes prints `[Null, false]`. The getter does not exist in 3.6.2.
- *Origem:* biblioteca do 3.14.5 no nativo, 24/12/2026.

### UP49

**CFE: a constructor call with type arguments is accepted as a constant pattern without `const`**

```dart
class T<X> {
  const T();
}

void main() {
  Object? x = const T<int>();
  switch (x) {
    case T<int>.new():
      print('matched');
    default:
      print('not matched');
  }
}
```

- **Expected:** A compile-time error. In the grammar of the patterns specification, a `constantPattern` that creates an object is a `constObjectExpression`, which starts with `const`: `case const T<int>.new():`.
- **Actual:** `dart run` and `dart compile js -O2`, 3.6.2 and 3.14.5, compile the program and it prints `matched`. A named constructor (`case T<int>.n():`) is accepted too. Without the parentheses, `case T<int>.new:` is refused, as it should be.
- **Notes:** `dart analyze` 3.6.2 and 3.14.5 reports `constant_pattern_with_non_constant_expression`.
- *Origem:* padrões com destaque de construtor (FE28), 24/12/2026.

### UP50

**dart2js: the default value of a named parameter of `main` is lost**

```dart
void main({int x = 3}) => print(x);
```

- **Expected:** `3`, as `dart run` prints. The specification lets `main` have optional parameters, and one that receives no argument has its default value.
- **Actual:** `dart compile js`, 3.6.2 and 3.14.5: `null` at `-O0`, `-O1` and `-O2`, `undefined` at `-O3` and `-O4`, in a variable of type `int`.
- **Notes:** The entry calls `main` without the stub that fills in the default values. In `pkg/compiler/lib/src/js_emitter/main_call_stub_generator.dart` the branch for a `main` with named parameters and no positional ones carries the comment "We should not get here".
- *Origem:* formas de `main` (JS115), 24/12/2026.

### UP51

**dart2js, dartdevc: `await` on a user-defined future accepts a value of the wrong type**

```dart
import 'dart:async';

class Wrong implements Future<String> {
  @override
  Future<R> then<R>(FutureOr<R> Function(String) onValue, {Function? onError}) {
    try {
      (onValue as FutureOr<R> Function(dynamic))(10);
      print('delivered');
    } on TypeError {
      print('refused');
    }
    return Future<R>.value();
  }

  @override
  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

Future<void> main() async {
  final String s = await Wrong();
  print(s);
}
```

- **Expected:** `refused`, as `dart run` 3.6.2 and 3.14.5 prints: the function that `then` receives takes a `String`, so the cast throws a `TypeError` and the code after the `await` does not run.
- **Actual:** `dart compile js` at `-O0` to `-O4`, 3.6.2 and 3.14.5, prints `10` and `delivered`: a variable of type `String` holds an `int`. `dartdevc` 3.6.2 does the same.
- **Notes:** `_awaitOnObject` in `sdk/lib/_internal/js_runtime/lib/async_patch.dart` passes a `(dynamic) => void`. The VM gives the callback the type argument of the future (`_awaitUserDefinedFuture`). The official test is `tests/language/async/await_user_defined_future_soundness_test.dart`. It names <https://github.com/dart-lang/sdk/issues/49345>, about the VM, which was corrected.
- *Origem:* testes oficiais de linguagem (JS116), 24/12/2026.

### UP52

**dartdevc: the iterators of a `sync*` function share its named parameters**

```dart
Iterable<int> next({int i = 0}) sync* {
  i++;
  yield i;
}

void main() {
  final values = next();
  print([values.toList(), values.toList()]);
}
```

- **Expected:** `[[1], [1]]`, as `dart run` and `dart compile js -O2`, 3.6.2 and 3.14.5, print: each iterator runs the body from the start, with the arguments of the call.
- **Actual:** `[[1], [2]]` with the `dartdevc` of 3.6.2 and of 3.14.5.
- **Notes:** With a positional parameter the output is right. The generated function copies the positional parameters inside the closure that makes an iterator (`let i = i$;`); of the named ones it copies only the `opts` object, and the variables read from it stay outside.
- *Origem:* testes oficiais de linguagem (JS118), 24/12/2026.

### UP54

**CFE: a constructor torn off through a generic alias of a class without type parameters is instantiated with no type arguments**

```dart
class A {}

typedef U<T> = A;

void main() {
  final A Function() f = U.new;
  print(f == A.new);
}
```

- **Expected:** `true`. The feature specification of constructor tear-offs, "Tearing off constructors from type aliases", says that if the alias is instantiated, "implicitly or explicitly", the result is the same as tearing the constructor off the aliased type directly. It names this case: the class is instantiated "if the class is generic, which it probably is since otherwise the alias doesn't use its type parameter".
- **Actual:** `dart run` and `dart compile exe` 3.6.2 print `false`; 3.14.5 prints `true`. `dart compile js` at `-O0`, `-O2` and `-O4`, 3.6.2 and 3.14.5, crashes: "The member 'instantiate0' was not found in library '_js_helper'". The output of `dartdevc` 3.6.2 throws `RangeError (index): Index out of range: no indices are valid: 0` in `bindingRtiFromList`; the `dartdevc` of 3.14.5 generates the same call (`dart.gbind` without types), which was not run.
- **Notes:** `U<int>.new == A.new` is `true` in all of them. `_applyImplicitInstantiation` in `pkg/front_end/lib/src/type_inference/inference_visitor_base.dart` replaces the function of the alias by that of the class and then always makes an `Instantiation`, here with an empty list of type arguments.
- *Origem:* destaques de construtor por apelido (N82), 24/12/2026.

### UP55

**CFE: crash on a constructor of an extension type torn off through a generic alias that the context instantiates**

```dart
extension type E(int i) {}

typedef U<T> = E;

void main() {
  final E Function(int) f = U.new;
  print(f(3));
}
```

- **Expected:** `3`, as with `U<int>.new`. `dart analyze` finds no issue.
- **Actual:** `dart run`, `dart compile exe`, `dart compile js` and `dartdevc`, 3.6.2 and 3.14.5: "Crash when compiling ... Null check operator used on a null value", in `LoweredTypedefTearOff.fromExpression`. The same happens with `typedef U<T> = G<List<T>>;` of a generic extension type `G<T>`, and not with `typedef U<T> = G<T>;`, which is only another name.
- **Notes:** In `pkg/front_end/lib/src/kernel/constructor_tearoff_lowering.dart` the function reads `target.enclosingClass!`, and the constructor of an extension type is a member of the library, without a class.
- *Origem:* destaques de construtor por apelido (N82), 24/12/2026.

### UP56

**VM: an abstract `covariant` parameter of a mixin is checked in place of the parameter of the inherited method**

```dart
class Base {
  num raw = 0;
  set x(num v) => raw = v;
}

mixin Narrow on Base {
  @override
  set x(covariant int v);
}

class C extends Base with Narrow {}

void main() {
  final Base b = C();
  b.x = 1.5;
  print(b.raw);
}
```

- **Expected:** `1.5`, as `dart run` 3.6.2 and `dart compile js -O2` 3.6.2 and 3.14.5 print. "Assignment" in the specification: "It is a dynamic type error if the dynamic type of o2 is not a subtype of the actual parameter type of said setter", and that setter is the one found by the lookup, the concrete `set x(num v)`.
- **Actual:** a `TypeError` with `dart run` and `dart compile exe` of 3.14.5.
- **Notes:** The same with a method (`String take(covariant int v);`). With the abstract declaration in a class (`abstract class Narrow extends Base`) instead of a mixin, the VM of 3.14.5 prints `1.5` too.
- *Origem:* `corpus/js/375` com a biblioteca do 3.14.5, 24/12/2026.

### UP57

**dartdevc: a cast between function types that differ only in `required` is dropped**

```dart
int required({required int a}) => a;

void main() {
  final int Function({required int a}) f = required;
  print(f is int Function({int a}));
  try {
    print(f as int Function({int a}) == f);
  } on TypeError {
    print('TypeError');
  }
}
```

- **Expected:** `false` and `TypeError`, as `dart run` and `dart compile js`, 3.6.2 and 3.14.5, print. A function type with a required named parameter is not a subtype of one where that parameter is optional (language specification, function subtyping with null safety).
- **Actual:** `false` and `true` with the `dartdevc` of 3.6.2 and of 3.14.5: the test and the cast of one value to one type disagree.
- **Notes:** The generated code has no cast. The cast stays when the value has the static type `Object`. The same happens to `List<int Function({required int a})>` cast to `List<int Function({int a})>`.
- *Origem:* testes oficiais de linguagem (JS124), 24/12/2026.

### UP58

**CFE: an inherited method loses its default values when an abstract class redeclares it with `covariant`**

```dart
class P {
  void named({num x = 5}) => print(x);
  void positional([num? x = 5]) => print(x);
}

abstract class Q extends P {
  void named({covariant int x});
  void positional([covariant int? x]);
}

class R extends Q {}

void main() {
  R().positional();
  R().named();
}
```

- **Expected:** `5` and `5`. The body that runs is that of `P`, with the default values written there. The specification says "It is an implementation specific choice whether or not an implicitly induced forwarding method is used", so the choice cannot change the values that the program sees; the abstract declarations of `Q` have no body to give a default value to.
- **Actual:** the VM of 3.6.2 and of 3.14.5 prints `null` and throws `type 'Null' is not a subtype of type 'num' of 'x'`. `dart compile js` does the same at `-O1` and `-O2`, and at `-O4` prints `null` twice, once from a parameter of type `num`. With `dartdevc` the positional one prints `5` and the named one throws a JavaScript error (`Cannot use 'in' operator`).
- **Notes:** The forwarding method that the front end adds to `R` takes its parameters from the declaration of `Q`, without a default value, and passes `null` on.
- *Origem:* programa escrito para a JS126, 25/12/2026.

### UP59

**Analyzer: a generic constructor tear-off returned from an `async` function is not instantiated**

```dart
class Box<T> {
  final T value;
  Box(this.value);
  static Box<X> make<X>(X x) => Box(x);
}

Future<Box<int> Function(int)> constructor() async => Box.new;
Future<Box<int> Function(int)> function() async => Box.make;
Box<int> Function(int) synchronous() => Box.new;

void main() async {
  print((await constructor())(1).runtimeType);
  print((await function())(1).runtimeType);
  print(synchronous()(1).runtimeType);
}
```

- **Expected:** no error, as for `function`, which returns a generic function in the same place, and for `synchronous`, which returns the same constructor from a function that is not `async`. The program prints `Box<int>` three times.
- **Actual:** `dart analyze` of 3.6.2 and of 3.14.5 reports `return_of_invalid_type` for `constructor` only: "A value of type 'Box<T> Function<T>(T)' can't be returned from the function 'constructor' because it has a return type of 'Future<Box<int> Function(int)>'". The VM and `dart compile js` of both versions compile the program and print `Box<int>` three times.
- **Notes:** The context of the returned expression is `FutureOr<Box<int> Function(int)>`. For a generic function, `ResolverVisitor.insertGenericFunctionInstantiation` calls `typeSystem.flatten` on that context before it looks for a function type. `ConstructorTearOffResolver` passes the context as it is to `InvocationInferenceHelper.inferTearOff`, which infers type arguments only when `contextType is FunctionTypeImpl`, so nothing is instantiated. `FutureOr<Box<int> Function(int)>` as the declared return type gives the same error.
- *Origem:* programa escrito para a FE29, 25/12/2026.

### UP60

**Parser: `await as int` is refused where `await` is an ordinary name**

```dart
int f(Object await) {
  if (await is! int) return 0;
  return await as int;
}

void main() {
  print(f(3));
}
```

- **Expected:** `3`. The function is not `async`, and the specification says that `await` has "no special meaning in the context of a normal function". The grammar has one reading for the line, a type cast of the parameter.
- **Actual:** the VM, `dart compile js` and `dart analyze` of 3.6.2 and of 3.14.5 refuse the cast with `Unexpected token 'await'`, `Expected ';' after this` and `Undefined name 'as'`. The test `await is! int`, one line above, is accepted, and so is `(await) as int`.
- **Notes:** The same line with `yield` in the place of `await` compiles.
- *Origem:* programa escrito para a N35, 25/12/2026.

### UP61

**Analyzer: `this` is not instantiated in an extension of a generic function type**

```dart
X same<X>(X x) => x;

extension on X Function<X>(X) {
  int Function(int) getThis() => this;
  int Function(int) getCopy() {
    final copy = this;
    return copy;
  }
}

void main() {
  const X Function<X>(X) f = same;
  print(f.getThis().runtimeType);
  print(f.getCopy().runtimeType);
}
```

- **Expected:** no error. The context `int Function(int)` instantiates an expression whose static type is a generic function type, as it does with `copy`. The program prints `(int) => int` twice.
- **Actual:** `dart analyze` of 3.6.2 and of 3.14.5 reports `return_of_invalid_type` for `getThis` only. The VM and `dart compile js` of both versions compile the program and print `(int) => int` twice.
- **Notes:** `ResolverVisitor.visitThisExpression` inserts the implicit `call` tear-off, but does not call `insertGenericFunctionInstantiation`, as the visitors of the other expressions of this kind do. `(this)` gives the same error.
- *Origem:* programa escrito para a JS129, 25/12/2026.

### UP63

**CFE: a variable that holds a generic function is not instantiated in a branch of `?:`, `??` or a `switch` expression**

```dart
T same<T>(T x) => x;
int next(int x) => x + 1;

int Function(int) conditional(bool b, T Function<T>(T) f) => b ? f : next;
int Function(int) ifNull(int Function(int)? g, T Function<T>(T) f) => g ?? f;
int Function(int) inSwitch(int n, T Function<T>(T) f) =>
    switch (n) { 0 => f, _ => next };

int Function(int) direct(bool b) => b ? same : next;
int Function(int) plain(T Function<T>(T) f) => f;

void main() {
  print(conditional(true, same)(1));
  print(ifNull(null, same)(1));
  print(inSwitch(0, same)(1));
  print(direct(true)(1));
  print(plain(same)(1));
}
```

- **Expected:** `1`, five times. The branches have the context type `int Function(int)`, and the specification ("Generic Function Instantiation") applies the instantiation to any expression whose static type is a generic function type, not only to the name of a function.
- **Actual:** the VM and `dart compile js` of 3.6.2 and of 3.14.5 refuse `conditional`, `ifNull` and `inSwitch`: "A value of type 'Function' can't be returned from a function with return type 'int Function(int)'". `direct` and `plain` are accepted. `dart analyze` of both versions reports no issue.
- **Notes:** The visitors of the static, constructor and property tear-offs call `instantiateTearOff` with the context. `visitVariableGet` does not, so the value is instantiated only where the whole expression is assigned. In a branch it keeps its generic type, and the upper bound with the other branch is `Function`.
- **Related:** with a class that has a `call` method, `switch (o) { Callable() => o, _ => next }` is refused by the CFE and accepted by the analyzer, while `b ? callable : next` is refused by both. `ResolverVisitor._shouldSkipImplicitCallTearOffDueToForm` names `?:` and `??`, but not the `switch` expression. The specification does not say which is right.
- *Origem:* programa escrito para a FE36, 25/12/2026.

### UP64

**CFE: a pattern variable can't be assigned in the body of a `switch` expression case**

```dart
void main() {
  final v = switch (1) { var n => n++ };
  print(v);
  final w = switch (1) { var n => () { n++; return n; }() };
  print(w);
  switch (1) {
    case var n:
      n++;
      print(n);
  }
  final x = switch (1) { var n => () { (n, _) = (n + 1, 0); return n; }() };
  print(x);
}
```

- **Expected:** `1`, `2`, `2`, `2`. The variable `n` is not final, and both assignments are in the body of the case. There is no guard.
- **Actual:** the VM and `dart compile js` of 3.6.2 and of 3.14.5 report "Pattern variables can't be assigned inside the guard of the enclosing guarded pattern" for the two lines with `n++` in a `switch` expression. The `switch` statement and the pattern assignment `(n, _) = (n + 1, 0)` are accepted. `dart analyze` of both versions reports no issue.
- **Notes:** `BodyBuilder.declaredInCurrentGuard` is cleared when the scope of kind `caseHead` ends. For a `switch` expression, `endSwitchExpressionCase` leaves that scope only after the body, so the body still counts as a guard.
- *Origem:* programa escrito para a JS103, 25/12/2026.

### UP65

**CFE: crash in a `for`-`in` loop that converts an extension type with `call` and assigns to a top level variable or a field**

```dart
extension type E(int v) {
  int call(int x) => x + v;
}

late int Function(int) f;

void main() {
  for (f in <E>[E(1), E(2)]) {
    print(f(10));
  }
}
```

- **Expected:** `11` and `12`.
- **Actual:** the VM 3.6.2 stops with "Crash when compiling", `type 'Arguments' is not a subtype of type 'ArgumentsImpl' in type cast`, in `InferenceVisitorImpl.visitStaticInvocation`; `dart compile js` 3.6.2 gives "Internal Error: The compiler crashed when compiling this element". With a class in the place of the extension type, 3.6.2 refuses the loop: "'int Function(int)?' is nullable and 'int Function(int)' isn't". `dart analyze` reports no issue in either program.
- **Notes:** Fixed: 3.14.5 compiles both programs and gives the expected output. The entry explains the mark of the corpus case; there is no issue to open. With a local variable, 3.6.2 compiles the loop.
- *Origem:* programa escrito para a JS134, 25/12/2026.

### UP66

**CFE: a list or map pattern over a type variable ignores the bound and gives `Object?` to the elements**

```dart
int first<T extends List<int>>(T list) {
  final [value, ...] = list;
  return value;
}

int find<T extends Map<String, int>>(T map) {
  final {'key': value} = map;
  return value;
}

int sum<T extends List<int>>(T list) {
  var total = 0;
  for (final value in list) {
    total += value;
  }
  return total;
}

void main() {
  print(first([1, 2]));
  print(find({'key': 3}));
  print(sum([1, 2]));
}
```

- **Expected:** `1`, `3`, `3`. The patterns specification gives the element type `T` when the matched type "implements `List<T>`", and `Object?` only when it does not. A value of type `T extends List<int>` has the elements of a `List<int>`, as the `for` loop of `sum` shows.
- **Actual:** the VM and `dart compile js` of 3.6.2 and of 3.14.5 refuse `first` and `find`: "A value of type 'Object?' can't be returned from a function with return type 'int'". `sum` is accepted. `dart analyze` of both versions reports no issue and infers `int`.
- **Notes:** Without the `return` the program compiles, and the variable has the static type `Object?`. In `type_inference_engine.dart`, `matchListType` and `matchMapType` look for the superclass only when the type is a `TypeDeclarationType`, so a type parameter gives no match. The analyzer calls `asInstanceOf`, which follows the bound.
- *Origem:* programa escrito para a suíte de linguagem, 25/12/2026.

### UP67

**CFE: crash when a local constant annotates a declaration of two variables**

```dart
void main() {
  const note = 'x';
  @note
  var a = 1, b = 2;
  print(a + b);
}
```

- **Expected:** `3`.
- **Actual:** the VM and `dart compile js` of 3.6.2 and of 3.14.5 stop with "Crash when compiling … Null check operator used on a null value", in `CloneVisitorNotMembers.visitVariableGet` (exit code 252). `dart analyze` of both versions reports no issue.
- **Notes:** The variables of a `for` header crash the same way, in a statement and in a collection. With one variable, or with `note` declared at the top level, the program compiles. The front end copies the annotation for the second variable with a cloner that only knows the variables declared inside the copied expression, and `note` is outside of it.
- *Origem:* caso escrito para os vereditos das anotações, 25/12/2026.

### UP68

**VM: a dynamic invocation of an object calls the value of its field or getter named `call`**

```dart
class Field {
  int Function(int) call = (v) => v + 1;
}

class Getter {
  int Function(int) get call => (v) => v + 1;
}

class Method {
  int call(int v) => v + 1;
}

void run(String name, dynamic Function() f) {
  try {
    print('$name ${f()}');
  } on NoSuchMethodError {
    print('$name NoSuchMethodError');
  }
}

void main() {
  dynamic field = Field(), getter = Getter(), method = Method();
  run('field', () => field(5));
  run('getter', () => getter(5));
  run('method', () => method(5));
}
```

- **Expected:** `field NoSuchMethodError`, `getter NoSuchMethodError`, `method 6`. The specification ("Function Expression Invocation") only looks for a **method** `call`; without one, `noSuchMethod` is invoked with the name `#call`. `tests/language/call/method_must_not_be_field_test.dart` and `method_must_not_be_getter_test.dart` check it.
- **Actual:** the VM 3.6.2 (JIT and AOT) prints `6` in the three lines, and the VM 3.14.5 prints what is expected. `dart compile js -O0` of 3.6.2 and of 3.14.5 prints `6` in the three lines; `-O1` to `-O4` and dartdevc print what is expected.
- **Notes:** The object's own `noSuchMethod` is not called either. dart2js with optimizations prints `6` too when the program also reads the member, as in `(d.call)(5)`, on an object of the same class (UP70).
- *Origem:* JS21, `corpus/js/654`, 25/12/2026. Corrigido na VM 3.14.5.

### UP69

**dart2js, DDC: two applications of the same mixin in one superclass chain share their fields**

```dart
// The same mixin twice in the chain of superclasses: each application has its
// own fields.
int count = 0;
int next() => ++count;

mixin class M {
  int a = next();
  late int b;
}

class C extends M {
  int get lowerA => super.a;
  int get lowerB => super.b;
}

class D extends C with M {}

void main() {
  final d = D();
  print('initializers $count');
  print('two fields ${d.a != d.lowerA}');
  d.a = 7;
  print('written above ${d.lowerA}');
  d.b = 5;
  try {
    print('late ${d.lowerB}');
  } on Error {
    print('late LateInitializationError');
  }
}
```

- **Expected:** `initializers 2`, `two fields true`, `written above 2`, `late LateInitializationError`. A mixin application is a class with the declarations of the mixin, so the class below keeps its own `a` and `b`. The VM of 3.6.2 and of 3.14.5 prints it.
- **Actual:** dart2js (`-O1` to `-O4`) and dartdevc, of 3.6.2 and of 3.14.5, print `initializers 2`, `two fields false`, `written above 7`, `late 5`.
- **Notes:** The same happens with `class C = Object with M, M;` and with private fields. Both compilers copy the members of the mixin to each application and store the field in one property named after it, so the initializer of the application above overwrites the field below.
- *Origem:* JS14, `corpus/js/650`, 25/12/2026.

### UP70

**dart2js, DDC: a dynamic `object.call(…)` does not read a field or getter named `call`**

```dart
class Field {
  int Function(int) call = (v) => v + 1;
}

class Getter {
  int Function(int) get call => (v) => v + 1;
}

void run(String name, dynamic Function() f) {
  try {
    print('$name ${f()}');
  } on NoSuchMethodError {
    print('$name NoSuchMethodError');
  }
}

void main() {
  dynamic field = Field(), getter = Getter();
  run('field', () => field.call(5));
  run('getter', () => getter.call(5));
  run('read, then called', () => (getter.call)(5));
}
```

- **Expected:** `6` in the three lines. `field.call(5)` names the member: the specification ("Ordinary Invocation") reads the getter `call` when there is no such method and calls its value. The VM of 3.6.2 and of 3.14.5 prints it.
- **Actual:** in 3.6.2 and in 3.14.5, dartdevc prints `NoSuchMethodError` in the first two lines, and dart2js `-O2` and `-O4` print it in the first.
- **Notes:** What dart2js does depends on the rest of the program: `(getter.call)(5)`, which reads the getter, is what makes `getter.call(5)` work here. Without that line the call throws, and with it `getter(5)` gives `6` too, wrongly (UP68). An object with a getter `call` and its own `noSuchMethod`, invoked as `object(5)`, throws instead of calling the handler. `-O0` is right.
- *Origem:* JS21, `corpus/js/655`, 25/12/2026.

### UP71

**VM: the runtime type of a function is not equal to its type when the named parameters are not declared in alphabetical order**

```dart
void f({int? b, int? a}) {}
typedef F = void Function({int? b, int? a});

void main() {
  print(f.runtimeType == F);
  print(f.runtimeType);
  print(F);
}
```

- **Expected:** `true` in the first line: the order of the named parameters is not part of a function type.
- **Actual:** `dart run` and `dart compile exe`, 3.6.2 and 3.14.5, print `false`, `({int? b, int? a}) => void` and `({int? a, int? b}) => void`. The two types also have different hash codes, so a `Set` or a `Map` keeps both. `dart compile js -O2` prints `true`.
- **Notes:** The same happens to the tear-offs of static, instance and extension methods and of constructors. The type of a local function, and one written in the program, have the names in alphabetical order. `f is F` is `true`.
- *Origem:* `corpus/native/367_named_parameters_in_another_order.dart`.

### UP72

**DDC: the else branch of an if-case collection element sees the pattern variable**

```dart
void main() {
  final n = 5;
  Object o = 'a';
  print([if (o case int n) n else n]);
}
```

- **Expected:** `[5]`. The pattern variable `n` is in scope only in the `then` element; in the `else` element, `n` is the local variable declared outside (the patterns feature specification, "Scope": the variables of an if-case pattern are in scope in its guard and its then branch only).
- **Actual:** dartdevc 3.6.2 reads the pattern variable, which is `null` there, and throws `TypeError: null: type 'Null' is not a subtype of type 'int'`. With `'else $n'` in place of `n` it also throws (a `TypeError` reading `toString` of `null`). dartdevc 3.14.5, the VM and dart2js of both versions print `[5]`.
- **Notes:** Two such elements with the same variable name in one collection are fine in dartdevc 3.6.2.
- *Origem:* JS144, `corpus/js/711`, 25/12/2026. Corrigido no dartdevc 3.14.5.

### UP73

**`Stream.cast` ignores `cancelOnError`: `first` completes its future twice**

```dart
import 'dart:async';

Future<void> main() async {
  final controller = StreamController<Object>()
    ..add('text')
    ..close();
  try {
    print(await controller.stream.cast<int>().first);
  } on TypeError {
    print('TypeError');
  }
}
```

- **Expected:** `TypeError`, and the program ends. With `map<int>((x) => x as int)` in place of `cast<int>()` it does.
- **Actual:** in 3.6.2 and in 3.14.5, the VM, `dart compile exe` and dart2js print `TypeError` and then stop with an uncaught error: `type 'AsyncError' is not a subtype of type '_FutureListener<dynamic, dynamic>?'`. dartdevc, whose library has the assertions on, stops at `assert(!_isComplete)` in `Future._completeError`.
- **Notes:** `Stream.first` listens with `cancelOnError: true`. `CastStreamSubscription._onData` (`sdk/lib/internal/async_cast.dart`) gives the error of the failed cast to the error handler itself and does not cancel the source, as the subscription of `map` does. The done event then arrives, and `first` completes its future with "No element" after the error.
- *Origem:* N117, `corpus/native/703`, 25/12/2026.

### UP74

**DDC: a `late` local in a loop of an `async` function is one variable for all the iterations**

```dart
Future<void> main() async {
  final reads = <int Function()>[];
  for (var i = 0; i < 2; i++) {
    late int g = i * 10;
    reads.add(() => g);
  }
  print('${reads[1]()} ${reads[0]()}');
}
```

- **Expected:** `10 0`. Each execution of the declaration in the loop body makes a new variable, and each closure keeps the one of its own iteration (the language specification, "Local Variable Declaration" and "Closures"; `late` changes only when the initializer runs).
- **Actual:** dartdevc 3.6.2 prints `10 10`: the variable lives in the object that holds the state of the `async` body, so all the iterations share it, and a closure created in an earlier iteration reads the value of the last one. A `late final` written after an `await` (`[4, 4]` in place of `[3, 4]`) and a `while` loop are wrong too, and an initializer runs only once. Without `late`, or in a function that is not `async`, it is right. dartdevc 3.14.5, the VM and dart2js of both versions print `10 0`.
- *Origem:* JS103, `corpus/js/712`, 25/12/2026. Corrigido no dartdevc 3.14.5.

### UP76

**CFE: a redirection to the primary constructor of an extension type takes any number of arguments**

```dart
extension type E(int c) {
  E.t() : this();
}

void main() {
  print(E.t().c);
}
```

- **Expected:** a compile-time error, `this()` needs one positional argument. 3.14.5 and the analyzer of 3.6.2 report it.
- **Actual:** in 3.6.2 the VM compiles the program, and the call throws `NoSuchMethodError`. dart2js crashes ("The compiler crashed when compiling this element"). The same with `this(c: 1)`; with `this(1, 2)` dart2js compiles too.
- **Notes:** Fixed in 3.14.5.
- *Origem:* N117, `crates/emit_js/tests/rejection/cfe_3_6_2.txt`, 25/12/2026.

### UP79

**dart2js: `debugger()` of `dart:developer` throws**

```dart
import 'dart:developer';

void main() {
  print(debugger());
}
```

- **Expected:** `true`; the program pauses first if a debugger is attached.
- **Actual:** `dart compile js` 3.6.2 and 3.14.5, `-O1` and `-O4`: `TypeError: init.G.debugger is not a function`; a `catch` in the program sees a `NoSuchMethodError`. `dart run` prints `true`.
- **Notes:** `developer_patch.dart` declares `@JS('debugger') external void _jsDebugger();`, so the generated code reads a property `debugger` of the global object. In JavaScript `debugger` is a statement and no such property exists. `debugger(when: false)` works.
- *Origem:* `lib/developer` da suíte oficial; o programa acima.

### UP80

**dart2js: the arguments of a Timeline event are taken as the options of `performance.mark`**

```dart
import 'dart:developer';
import 'dart:js_interop';
import 'dart:js_interop_unsafe';

@JS('performance.getEntriesByName')
external JSArray<JSObject> entries(String name);

void main() {
  Timeline.instantSync('tick', arguments: {'x': 7});
  print(entries('tick').toDart.first['detail'].dartify());
  Timeline.instantSync('tock', arguments: {'startTime': -1});
  print('end');
}
```

- **Expected:** `{x: 7}` and `end`: the arguments are data of the event.
- **Actual:** `dart compile js` 3.6.2 and 3.14.5, `-O1` and `-O4`, print `null`, and the second event stops the program with `TypeError: -1 is not a valid timestamp`.
- **Notes:** the arguments are passed as the second parameter of `performance.mark`, whose members are `detail` and `startTime`. dartdevc passes `{detail: arguments}`.
- *Origem:* `developer_patch.dart` do dart2js, comparado com o do dartdevc.

### UP82

**dart2js: the `JS$` prefix of a `package:js` member is only removed in some accesses**

```dart
@JS()
library names;

import 'package:js/js.dart';

@JS()
external void eval(String code);

@JS()
class Box {
  external Box();
  external int get JS$class;
}

@JS('box')
external Box get box;

void main() {
  eval('self.Box = function () { this["class"] = 5; }; self.box = new Box();');
  print(box.JS$class);
  final other = Box();
  print(other.JS$class);
}
```

- **Expected:** `5` twice. `package:js` escapes a JavaScript name that Dart cannot write with `JS$` (`tests/lib/js/js_util/js_prefix_test.dart`), so both reads are of the property `class`.
- **Actual:** dart2js of 3.6.2 and of 3.14.5, `-O1` to `-O4`, prints `5` and then `undefined`.
- **Notes:** A read through an interceptor uses `computeUnescapedJSInteropName`; when the compiler knows the class of the receiver, it writes the name that `extractJsInteropAnnotations` stored for the member, which still has the prefix. Methods (`JS$for`) fail the same way with `NoSuchMethodError`.
- *Origem:* JS151, teste `legacy_interop_names`, 25/12/2026.

### UP83

**dart2js and DDC: a value in `@JSExport('x')` on a class stops the export wrappers**

```dart
import 'dart:js_util' as util;
import 'dart:js_interop';

@JSExport('x')
class A {
  int a = 1;
}

void main() {
  final o = util.createDartExport(A());
  print(util.getProperty<int>(o, 'a'));
}
```

- **Expected:** `1`, with the warning *The value in the `@JSExport` annotation on the class or mixin 'A' will be ignored.* The value is ignored and the class exports its members, as without it.
- **Actual:** dart2js 3.6.2 prints the warning and then refuses the program: *Non-native external members must be js-interop.* at the declaration of `createDartExport` in `js_util.dart`. dartdevc 3.6.2 compiles it and throws `TypeError: js_util.createDartExport is not a function`. `createJSInteropWrapper(A())` is the same: dart2js 3.6.2 throws `self.createJSInteropWrapper is not a function` and dartdevc 3.6.2 the same `TypeError`. dart2js and dartdevc 3.14.5 print `1`.
- *Origem:* JS157, 25/12/2026. Corrigido no 3.14.5; o dartforge segue o 3.14.5.

### UP84

**DDC: a local variable named `dart` or `core` hides the runtime module**

```dart
int count([int n = 1]) => n;

void main() {
  final dart = count;
  print('${dart()} ${dart(2)}');
}
```

- **Expected:** `1 2`.
- **Actual:** dartdevc 3.6.2 keeps the name `dart` for the local variable, and the interpolation calls `dart.strSafe(...)` on it: `TypeError: dart.strSafe is not a function`. A local named `core` gives `ReferenceError: Cannot access 'core' before initialization`. dartdevc 3.14.5, the VM and dart2js print `1 2`.
- *Origem:* revisão da JS156, `corpus/js/785`, 25/12/2026. Corrigido no dartdevc 3.14.5.

### UP85

**dart2js: a constant string interpolation of a double gives another text than the same interpolation at run time**

```dart
void main() {
  const double z = -0.0;
  const s = 'v=$z';
  double y = -0.0;
  print(s);
  print('v=$y');
  const double w = 9223372036854775808;
  const r = 'v=$w';
  double x = 9223372036854775808;
  print(r);
  print('v=$x');
}
```

- **Expected:** the constant string is the text that `toString` gives: `v=-0.0` twice, then `v=9223372036854776000` twice.
- **Actual:** `dart compile js -O1`, 3.6.2 and 3.14.5, prints `v=0`, `v=-0.0`, `v=9223372036854775808` and `v=9223372036854776000`. The VM prints the same text for the constant and for the variable.
- **Notes:** Two causes. The constant evaluator writes an integral `double` with the digits of the integer: `const c = -0`, `'${-0}'` and `'${n * -1}'` with `int n = 0` never written give `0`. And from `-O1` on, `'$x'` of a value that the compiler knows to be an integer is `"" + x` (`visitStringify` of `ssa/codegen.dart`), where JavaScript drops the sign: `double f() => DateTime.now().year > 0 ? -0.0 : 1;` gives `0` in `'${f()}'` and `-0.0` in `'${f().toString()}'`. With `-O0`, `'$x'` of a static `int?` variable that holds `-0` still gives `-0.0`.
- *Origem:* FE51 (`emit_js/tests/rejection/integer_literals.txt`).

### UP86

**Analyzer and CFE disagree about an integer literal that is not an exact double on the right side of `??`**

```dart
double? d() => null;

void main() {
  var v = d() ?? 9007199254740993;
  print('$v ${v is int}');
}
```

- **Expected:** the same verdict from both.
- **Actual:** in 3.6.2 and 3.14.5, `dart run` and `dart compile exe` accept the program and print `9007199254740993 true`: the literal stays an `int`, because no `double` holds its value, and `v` is a `num`. `dart analyze` refuses it with `integer_literal_imprecise_as_double`.
- **Notes:** The CFE falls back to `int` (`visitIntLiteral`); the analyzer makes every integer literal of a `double` context a `double`. With `double v = 9007199254740993;` both refuse, with different messages.
- *Origem:* `corpus/native/751_integer_literals_that_no_double_holds.dart`.

### UP87

**VM: the text of a NaN in `Float32x4` and `Float64x2` depends on the operating system**

```dart
import 'dart:typed_data';

void main() {
  final bits = ByteData(8)..setUint32(0, 0xfff80000);
  final nan = bits.getFloat64(0);
  print(nan);
  print(Float64x2(nan, 1));
}
```

- **Expected:** the same text on every system. `double.toString` gives `NaN`, and so does dart2js for `Float64x2`.
- **Actual:** `dart run` 3.6.2 prints `NaN` for the number. For the pair it prints `[nan, 1.000000]` on macOS, `[-nan(ind), 1.000000]` on Windows and `[-nan, 1.000000]` on Linux x86-64.
- **Notes:** `Float32x4::ToCString` and `Float64x2::ToCString` (`runtime/vm/object.cc`) format with `%f`, so the text is that of the C library. The documentation gives no format for these two `toString`. On x86-64 the NaN of an invalid operation, such as the square root of a negative number, has the sign set. The code is the same in the sources of 3.13.5; 3.14.5 returns `V128` for every value.
- *Origem:* `lib/typed_data/regress_55879` da suíte oficial.

### UP89

**dart2js: `bool.fromEnvironment` without `const` throws, except in the condition of `if` and `?:`**

```dart
void main() {
  if (bool.fromEnvironment('a')) print('then');
  print(bool.fromEnvironment('a') ? 1 : 2);
  var v = bool.fromEnvironment('a');
  print(v);
}
```

- **Expected:** the three calls behave the same way.
- **Actual:** in 3.6.2 and 3.14.5, from `-O0` to `-O4`, the first two calls give `false` and the third throws `UnsupportedError: bool.fromEnvironment can only be used as a const constructor`. `!`, before the call, is folded too; `&&`, `||` and `while` throw. `bool.hasEnvironment` does the same.
- **Notes:** The front end evaluates these conditions as constants (`const_conditional_simplifier.dart`), and the backend replaces every other call by the throw. dartdevc 3.6.2 throws everywhere.
- *Origem:* DartFuzz, seeds 17, 56, 95, 99, 132, 147, 173, 180, 184 and 195.

### UP90

**dart2js: `-0.0 + 0.0` is `-0.0`**

```dart
double minus() => DateTime.now().year > 0 ? -0.0 : 1;

void main() {
  print((minus() + 0.0).isNegative);
}
```

- **Expected:** `false`: the sum of the two zeros is `0.0`, as the VM and JavaScript itself give.
- **Actual:** `dart compile js`, `-O1` to `-O4`, 3.6.2 and 3.14.5, prints `true`. With `1.5` in place of `1` it prints `false`.
- **Notes:** `visitAdd` of `ssa/optimize.dart` replaces `x + 0` by `x` when both are integers, "as it is not valid for -0.0", but `-0.0` is an integer for the type analysis.
- *Origem:* found next to DartFuzz seed 90.

### UP93

**VM: the text of an uncaught error, of a `RegExp` and of a record ends at the first NUL**

```dart
void main() {
  print('${RegExp('a\x00b', multiLine: true)}'.codeUnits);
  print(Error.safeToString((1, 'a\x00b')).codeUnits);
  throw StateError('a\x00b');
}
```

- **Expected:** `RegExp: pattern=a\x00b flags=m`, `Record (1, a\x00b)` and `Bad state: a\x00b`: a NUL is a character like any other in a Dart string.
- **Actual:** in 3.6.2 and 3.14.5, with `dart run` and with an executable of `dart compile exe`, the texts are `RegExp: pattern=a flags=m`, `Record (1, a)` and `Bad state: a`. The rest of the message is lost.
- **Notes:** the texts are formatted with `%s` (`RegExp::ToCString` and `UnhandledException::ToErrorCString` in `runtime/vm/object.cc`), which stops at the first NUL.
- *Origem:* a comparação do texto dos objetos da VM (N151). Caso: `corpus/native/807`.

### UP77

**CFE: a class is refused for the type of an inherited private member of another library**

```dart
// lib.dart
class A { num get _m => 1; }
abstract class I { int get _m; }
int read(I i) => i._m;

// main.dart
import 'lib.dart';
class F extends A implements I {}
void main() => print(read(F()));
```

- **Expected:** the program compiles, and `read` throws `NoSuchMethodError`. The language specification asks a concrete class to implement the members of its interface that are accessible to its library ("Fully Implementing an Interface"), and forwards a private one that no superclass implements with a correct override ("The Method noSuchMethod", *forced by privacy*).
- **Actual:** 3.6.2 (VM and dart2js) reports "The implementation of '_m' in the non-abstract class 'F' does not conform to its interface". The analyzer of 3.6.2 accepts the program.
- **Notes:** Fixed in 3.14.5, where `F` gets the forwarder.
- *Origem:* FE42/JS161, `corpus/js/706_private_implementation_of_another_type`, 25/12/2026.

### UP78

**Analyzer: the member of a mixin does not inherit `covariant` from the member it overrides**

```dart
class A {
  int m(covariant num n) => 1;
}

mixin M {
  int m(int n) => 2;
}

class F extends A with M {}

void main() {
  print(F().m(1));
}
```

- **Expected:** no error, as for `class F extends A { int m(int n) => 2; }`: a parameter is covariant when the corresponding one of a superinterface is (language specification, "Covariant Parameters").
- **Actual:** `invalid_override` at `M`, in 3.6.2 and 3.14.5. The same with a field `covariant num x` overridden by a setter or field of type `int`. The VM and dart2js accept the program and check the argument.
- **Notes:** The other way round, the analyzer accepts, and the CFE refuses, a parameter of the mixin written `covariant` with a type unrelated to the overridden one (`int m(covariant String n)` over `int m(num n)`), which the specification does not allow.
- *Origem:* FE42, `corpus/js/705_private_members_of_a_mixin_of_another_library`, 25/12/2026.

### UP94

**dartdevc: a private field of a mixin applied in another library is the field of the superclass**

```dart
// lib.dart
class A {
  num _f = 1;
  num get seen => _f;
}

mixin M {
  num _f = 2;
}

// main.dart
import 'lib.dart';

class C extends A with M {}

void main() => print(C().seen);
```

- **Expected:** `2`, as the VM and dart2js print, and as dartdevc prints when `C` is in `lib.dart`: the getter `_f` that `M` brings overrides the one of `A`.
- **Actual:** `1`, in 3.6.2 and 3.14.5. Both fields are the property `[_f]` of the object, and the constructor of the application stores the value of the mixin first and that of `A` after it.
- **Notes:** With `covariant num _f = 1;` in `A` and `int _f = 2;` in `M`, the application gets a setter that checks the type and then does `return this[_f] = value`, which calls itself: `RangeError: Maximum call stack size exceeded` when the object is created.
- *Origem:* FE42, `corpus/js/705_private_members_of_a_mixin_of_another_library`, 25/12/2026.

### UP95

**DDC: a parameter or a local with the name of a type parameter of its function makes a module that does not load**

```dart
int next<T>(int T) => T + 1;

int body<T>(T x) {
  var T = 3;
  return T;
}

void main() => print('${next<String>(1)} ${body<int>(1)}');
```

- **Expected:** `2 3`. The parameters of a function and the locals of its body are in scopes inside the one of its type parameters, so they may hide them.
- **Actual:** `dartdevc` 3.6.2 writes `function next(T, T)` and `function body(T, x) { let T = 3; … }`. The engine refuses the whole module: `SyntaxError: Duplicate parameter name not allowed in this context` and `Identifier 'T' has already been declared`. A method, a local function and a named parameter fail in the same way. dartdevc 3.14.5 renames the parameter (`T$`), and the VM and dart2js of both versions print `2 3`.
- *Origem:* JS189, `corpus/js/814`, 31/12/2026. Corrigido no dartdevc 3.14.5.

### UP98

**CFE: a constant constructor may read a static getter in its initializer, if nobody creates it with `const`.**

```dart
class C {
  static int calls = 0;
  static int get next => ++calls;
}

int get top => 7;

class H {
  const H() : value = C.next;
  final int value;
}

class T {
  const T() : value = top;
  final int value;
}

void main() => print('${H().value} ${H().value} ${T().value}');
```

- **Expected:** a compile-time error at `C.next` and at `top`. The specification asks for a potentially constant expression in every initializer of a constant constructor, and the analyzer reports `invalid_constant` at both.
- **Actual:** the VM, `dartdevc` and `dart2js` 3.6.2 compile it and print `1 2 7`: two objects of one constant constructor have different values. 3.14.5 refuses `top` ("Not a constant expression.") and still accepts `C.next`.
- *Origem:* FE65, 31/12/2026. O dartforge recusa os dois, como o analisador.

### UP96

**VM: `(?i:…)` applies only to the last alternative of the group**

```dart
void main() {
  print(RegExp('(?i:a|b)').hasMatch('A'));
  print(RegExp('(?i:a|b)').hasMatch('B'));
  print(RegExp('a|b', caseSensitive: false).hasMatch('A'));
}
```

- **Expected:** `true`, `true`, `true`, as with dart2js in Node.
- **Actual:** `dart run` and `dart compile exe` 3.14.5 print `false`, `true`, `true`. The same with `(?i:ab|cd)` on `AB`, with captures, and with `z|(?i:a|b)`. Dart 3.6.2 does not accept the syntax.
- **Notes:** ECMAScript 2025 applies the modifiers to the whole disjunction of the group.
- *Origem:* sondagem do motor de expressões regulares do 3.14.5.

### UP102

**VM: an optional character after a repeated `(?i:…)` ignores the case too**

```dart
void main() {
  print(RegExp('(?i:[a-c]+)x?').stringMatch('abCX'));
  print(RegExp('(?i:[a-c]+)[x]?').stringMatch('abCX'));
}
```

- **Expected:** `abC` in both lines, as with dart2js in Node: the group ends before `x?`.
- **Actual:** `dart run` 3.14.5 prints `abCX` and `abC`. Dart 3.6.2 does not accept the syntax.
- **Notes:** The same with `(?-i:x)?` in the place of `x?`.
- *Origem:* sondagem do motor de expressões regulares do 3.14.5, 31/12/2026.

### UP103

**dartdevc: an `Iterable` whose `iterator` comes from a class that is not one cannot be iterated**

```dart
class Holder {
  Iterator<int> get iterator => <int>[3, 4].iterator;
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

class Numbers extends Holder implements Iterable<int> {}

void main() {
  for (final v in Numbers()) {
    print(v);
  }
}
```

- **Expected:** `3` and `4`, as the VM and dart2js print.
- **Actual:** `TypeError: min.Numbers.new is not a function or its return value is not iterable`, in 3.6.2 and 3.14.5. The class gets neither `[Symbol.iterator]` nor the native name of `iterator`, so a spread and `List.of` fail too.
- **Notes:** The same when `iterator` comes from a `mixin class` that is not an `Iterable`.
- *Origem:* JS194, `corpus/js/766_iterables_without_an_iterator_of_their_own`, 31/12/2026.

### UP104

**CFE: `continue` to the label of a `for` with a pattern is rejected from an inner loop.**

```dart
void main() {
  a:
  for (var (i,) = (0,); i < 2; i++) {
    for (;;) {
      continue a;
    }
  }
  print('ok');
}
```

- **Expected:** `ok`. The label is on a loop.
- **Actual:** 3.6.2 and 3.13.4 (VM, `dart2js`, `dartdevc`) report "A 'continue' label must be on a loop or a switch member."; `dart analyze` finds nothing. The same happens with a `for-in` with a pattern or over a variable declared outside, and with an `await for` with a pattern. 3.14.5 prints `ok`.
- *Origem:* JS201, 31/12/2026.

### UP105

**VM: two lists of the same generic function type have different `runtimeType`s when a type parameter extends `Never`.**

```dart
typedef F1 = T Function<T extends Never>(T);
typedef F2 = Never Function<T extends Never>(Never);

void main() {
  print(F1 == F2);
  print(<F1>[].runtimeType == <F2>[].runtimeType);
  print(<F1>[] is List<F2>);
}
```

- **Expected:** `true` three times. A type variable bounded by `Never` normalizes to `Never`, so the two types are equal; `dart2js` prints `true` three times.
- **Actual:** the VM 3.6.2 and 3.14.5 print `true`, `false`, `true`.
- *Origem:* FE71, 31/12/2026.

### UP106

**CFE: an inherited setter or field is rejected against a `covariant` parameter of the interface; the inherited method is accepted.**

```dart
abstract interface class I {
  set y(covariant num value);
}

class A {
  int y = 2;
}

class B extends A implements I {}

void main() {
  print(B().y);
}
```

- **Expected:** `2`. The specification ("A concrete class must fully implement its interface", in the section on classes) adds the missing `covariant` to each parameter of the inherited concrete member before it checks the override, and says so of any concrete member: its example is the same program with a method. The type of the parameter, `int`, is a subtype of `num`, so the additional constraint on covariant parameters holds too.
- **Actual:** the VM and `dart2js` 3.6.2 and 3.14.5 reject it: "The implementation of 'y' in the non-abstract class 'B' does not conform to its interface." A setter `set y(int v)` in place of the field is rejected as well. With `void m(covariant num value)` in `I` and `void m(int value)` in `A`, both versions accept the program, and `(B() as I).m(1.5)` throws a `TypeError`. `dart analyze` reports nothing in the three programs, in both versions.
- *Origem:* 31/12/2026. O dartforge aceita os três e faz a conferência na execução.

### UP111

**dartdevc: a write through a static setter changes the `static final` field of the same name.**

```dart
class C {
  static final int fixed = 7;
  static set fixed(num v) {
    print('fixed = $v');
  }
}

void main() {
  C.fixed = 2;
  print(C.fixed);
}
```

- **Expected:** `fixed = 2` and `7`, as on the VM and in `dart2js`.
- **Actual:** `dartdevc` 3.6.2 and 3.14.5 print `fixed = 2` and `2`: the setter runs, and the final field changes too. With `extension C on int` in place of the class, the write throws "TypeError: Cannot set property C|fixed of [object Object] which has only a getter".
- *Origem:* N183, 31/12/2026.

### UP112

**dartdevc: `continue` to a labelled `for` with a closure in its initializer is a JavaScript syntax error.**

```dart
void main() {
  outer:
  for (var i = 0, last = () => i; i < 2; i++) {
    for (;;) {
      print(last());
      continue outer;
    }
  }
}
```

- **Expected:** `0` twice, as on the VM and in `dart2js`.
- **Actual:** the module written by `dartdevc` 3.6.2 and 3.14.5 does not load: "SyntaxError: Illegal continue statement: 'L0' does not denote an iteration statement". The closure makes the compiler wrap the loop in a block, and the label stays on the block.
- *Origem:* N185, 31/12/2026.

### UP107

**dart2js and dartdevc: `RegExp.allMatches` never ends when it starts in the middle of a surrogate pair.**

```dart
void main() {
  print(RegExp('x?', unicode: true).allMatches('\u{1F600}', 1).length);
}
```

- **Expected:** `2`, as on the VM.
- **Actual:** the program compiled by `dart2js` 3.6.2 and 3.14.5 does not end. JavaScript moves the search back to the start of the pair, so the empty match is at 0, before the start position; `_AllMatchesIterator.moveNext` (`regexp_helper.dart`) decides whether to step over a whole pair by looking at `_nextIndex`, where the search began, instead of at the end of the match, and searches from 1 again. `dartdevc` has the same code. For the same reason `'\u{1F600}'.indexOf(RegExp('.', unicode: true), 1)` is `0`, less than the start; the VM gives `1`.
- *Origem:* JS209, 31/12/2026. O dartforge corrige as duas em desenvolvimento e em produção.

### UP109

**dart2js: a dynamic call of a function kept in a record field loses its type arguments.**

```dart
T Function<T>(T) id = <T>(T x) {
  print(T);
  return x;
};

void main() {
  final dynamic r = (id, 1);
  r.$1<num>(2);
}
```

- **Expected:** `num`, as on the VM.
- **Actual:** `dart2js` 3.6.2 and 3.14.5 print `dynamic`, with `-O1` and `-O2`.
- *Origem:* N187, 31/12/2026.

### UP110

**dart2js: iterating the `values` of a map with a `NaN` key throws.**

```dart
void main() {
  final m = <double, int>{double.nan: 1};
  print(m.values.toList());
}
```

- **Expected:** `[1]`, as on the VM.
- **Actual:** compiled by `dart2js` 3.6.2, the program throws "TypeError: null: type 'JSNull' is not a subtype of type 'int'": `JsLinkedHashMap.values` looks each key up again, and a `NaN` is never found. 3.14.5 prints `[1]`.
- *Origem:* JS199, 31/12/2026.

### UP113

**VM and dart2js: a record is always equal to itself, against the documentation of `Record.==`.**

```dart
void main() {
  var pair = ("a", double.nan);
  if (pair != pair) print("Oops");
  print(pair == pair);
}
```

- **Expected:** `Oops` and `false`. The documentation of `Record.==` uses this very program: it "will print the "Oops", because `pair == pair` is defined to be equal to `"a" == "a" & double.nan == double.nan`, which is false".
- **Actual:** the VM (JIT and AOT) and `dart2js` (`-O1` and `-O2`), 3.6.2 and 3.14.5, print only `true`. `dart2js` answers `false` when the compiler does not know that the field is a `double`. In the VM, `_Record.==` (`record_patch.dart`) starts with `if (identical(this, other)) return true;`. With a field whose own `==` returns `false`, the VM does not call it; `dart2js` calls it and answers `false`.
- *Origem:* N218, revisão da igualdade de registros do nativo, 31/12/2026.

### UP114

**CFE: a constructor tear-off through a deferred prefix is refused with the type arguments of the class, and accepted with type arguments after the name**

`main.dart`:

```dart
import 'lib.dart' deferred as p;
void main() async {
  await p.loadLibrary();
  print(p.G<int>.named);
}
```

`lib.dart`:

```dart
class G<T> { G.named(); }
```

- **Expected:** Prints `Closure: () => G<int> from Function 'G.named': static.`, as it does without `deferred`. `dart analyze` finds no error.
- **Actual:** `dart run` 3.6.2 and 3.14.5 refuse the program: `The static type of the explicit instantiation operand must be a generic function type but is 'Type'.`
- **Notes:** The reverse also happens. `print(p.G.named<int>);` is accepted through the deferred prefix and prints the same closure. Without `deferred` the front end refuses it (`A constructor tear-off can't have type arguments after the constructor name.`), and `dart analyze` refuses it in both cases.
- *Origem:* programa sobre a identidade das instanciações por prefixo `deferred` (N83), 31/12/2026.

### UP120

**VM: an `int` is rounded to a `double` before the two are compared, so `==` is not transitive and `<` and `>` are wrong.**

```dart
void main() {
  num a = 9007199254740993, b = 9007199254740992.0, c = 9007199254740992;
  print('${a == b} ${b == c} ${a == c}');
  print('${a < b} ${a > b} ${a <= b} ${a >= b} ${a.compareTo(b)}');
  print('${<num>{a}.contains(b)} ${<num, int>{a: 1}[b]} ${<num>[a].contains(b)}');
  num m = 9223372036854775807, d = 9223372036854775808.0;
  print('${m == d} ${m < d} ${m.compareTo(d)}');
  print('${<num>{m}.contains(d)} ${<num, int>{m: 1}[d]} ${<num>[m].contains(d)}');
}
```

- **Expected:** `false true false`, `false true false true 1`, `false null false`, `false true -1`, `false null false`. The documentation of `num.==` says that an `int` and a `double` "are equal if the double has an integer value (finite with no fractional part) and the numbers have the same numerical value", and `num.<` and `num.>` are "numerically smaller" and "numerically greater".
- **Actual:** the VM (JIT and AOT), 3.6.2 and 3.14.5, prints `true true false`, `false false true true 1`, `false null true`, `true false -1`, `true 1 true`. `compareTo` is exact and disagrees with the operators.
- **Notes:** A `Set` and a `Map` find the other number only when the two have the same `hashCode`, so they agree with the documentation for the first pair, and `List.contains` does not. In the VM, `_IntegerImplementation` calls `_equalToInteger` and `_greaterThanFromInteger` of `_Double`, which convert the `int`. Constants have the same answers. On the web every number is a `double`, and the program does not apply.
- *Origem:* N225, revisão da igualdade dos números do nativo, 31/12/2026.

### UP125

**dart2js: the compiler crashes on a `continue` to a case label from inside a `try` statement.**

```dart
void main() {
  switch (int.parse('1')) {
    case 1:
      try {
        continue next;
      } finally {
        print('finally');
      }
    next:
    case 2:
      print('next');
  }
}
```

- **Expected:** Prints `finally` and `next`, as the VM 3.6.2 and 3.14.5 do.
- **Actual:** `dart compile js` 3.6.2 and 3.14.5 stop with "The compiler crashed: Null check operator used on a null value", in `KernelSsaGraphBuilder.visitContinueSwitchStatement`, called from `visitTryFinally`.
- **Notes:** A `try` with a `catch` and no `finally` crashes the same way, and so does a `continue next` in the `finally` or `catch` block itself. `continue` with the label of a loop compiles.
- *Origem:* 31/12/2026, um programa da rodada 3 (r52). O dartforge compila. Caso: `corpus/js/934`.

### UP126

**dart2js: the compiler crashes on a dynamic call of a generic method whose bound is the type parameter of its class.**

```dart
class Box<T> {
  R same<R extends T>(R x) => x;
}

void main() {
  final Box<int> box = Box();
  final dynamic tearOff = box.same;
  final dynamic receiver = box;
  print(receiver.same(1));
}
```

- **Expected:** Prints `1`, as the VM 3.6.2 and 3.14.5 do.
- **Actual:** `dart compile js` 3.6.2 and 3.14.5 stop with "The compiler crashed: Null check operator used on a null value", in `LocalsHandler.readThis`, called from `KernelSsaGraphBuilder._computeTypeArgumentDefaultValue` while `_doTryInlineMethod` inlines the call: the default type argument reads `this`, and the function around the call has none.
- **Notes:** Without the tear-off (`box.same`), the program compiles.
- *Origem:* 31/12/2026, um programa da rodada 3 (r50).

### UP127

**VM: an identity map or set, or a `HashMap`, received in an isolate message does not find its own keys.**

```dart
import 'dart:isolate';

class Key {}

void worker(List<Object> message) {
  final map = message[1] as Map<Key, int>;
  final set = message[2] as Set<Key>;
  (message[0] as SendPort).send([
    map.containsKey(map.keys.first),
    map[map.keys.first],
    set.contains(set.first),
  ]);
}

void main() async {
  final port = ReceivePort();
  await Isolate.spawn(worker, [
    port.sendPort,
    Map<Key, int>.identity()..[Key()] = 1,
    Set<Key>.identity()..add(Key()),
  ]);
  print(await port.first);
}
```

- **Expected:** `[true, 1, true]`: the message copies the map and its keys, and a key of the copied map is in it.
- **Actual:** The VM 3.6.2 and 3.14.5 print `[false, null, false]`.
- **Notes:** The keys have no `hashCode` of their own. The same happens with `HashMap<Key, int>()`, and when the message goes to the isolate that sent it. A map literal and a `SplayTreeMap` with the same keys find them. The lookup of a key fails; the iteration is right. A map or set literal is indexed again on arrival, one table after the other, and that fails too: a `hashCode` that reads another map of the same message, which comes after its own, throws `NoSuchMethodError: The getter 'length' was called on null`; a `hashCode` that adds to its own map loses its key; an iterator of a set literal, sent with the set, throws `ConcurrentModificationError` at the first `moveNext()`.
- *Origem:* 31/12/2026, um programa da rodada 3 (r75). No dartforge todos acham as próprias chaves (N231; `corpus/native/938`, `940` e `1338`).

### UP128

**dartdevc: `continue` without a label never ends in a switch that has a case label.**

```dart
void main() {
  for (final x in [1]) {
    switch (x) {
      case 0:
        continue next;
      next:
      case 1:
        continue;
    }
  }
  print('done');
}
```

- **Expected:** `done`, as the VM and `dart2js` print. The `continue` belongs to the `for`.
- **Actual:** the program compiled by dartdevc 3.6.2 never ends: the `continue` starts the switch again with the same value. 3.14.5 prints `done`.
- **Notes:** dartdevc compiles the switch to a loop over a state variable. A `finally` on the way, a generator and an `async` function behave the same.
- *Origem:* 01/01/2027, caso da JS224 (`corpus/js/934`).

### UP129

**dartdevc: `continue` to a case label goes to an earlier case that has the same constant.**

```dart
void main() {
  for (final x in [1, 2]) {
    switch (x) {
      case 1:
        print('first');
      case 2:
        continue again;
      again:
      case 1:
        print('again');
    }
  }
}
```

- **Expected:** `first` and `again`, as the VM 3.6.2 and 3.14.5 and `dart2js` print. The analyzer only warns that the second `case 1` cannot be reached by its value; the label reaches it.
- **Actual:** dartdevc 3.6.2 and 3.14.5 print `first` twice. The `continue` stores the constant of the labeled case and runs the JavaScript switch again, which stops at the first `case 1`.
- **Notes:** The same with strings, and with two enum constants that are the same object.
- *Origem:* 01/01/2027, caso da JS224 (`corpus/js/934`).

### UP131

**VM: a list write with a very large index throws `ArgumentError` in `dart run` and `RangeError` in an executable.**

```dart
void main() {
  final l = [1, 2, 3];
  try {
    l[1 << 62] = 0;
  } catch (e) {
    print(e.runtimeType);
  }
}
```

- **Expected:** a `RangeError`, as `List.operator []=` documents for an index out of bounds. `dart compile exe` gives it, and so does the read `l[1 << 62]` in both modes.
- **Actual:** `dart run` of 3.6.2 and 3.14.5 throws `ArgumentError` ("Invalid argument(s): 4611686018427387904"), so `on RangeError` does not catch it.
- **Notes:** The same happens with a list of fixed length and with any index that is not a Smi, negative ones included. `GrowableList_setIndexed` (`runtime/lib/growable_array.cc`) takes the index as a Smi argument and rejects any other integer before it compares the bounds. Typed lists are right.
- *Origem:* 01/01/2027, caso da N235 (`corpus/native/948`).

### UP135

**dart2js: the compiler crashes on an extension member used as a value when a bound names the extension's type parameter and a later one.**

```dart
extension type T<Z>(int i) {
  void r<Y extends Map<Z, W>, W>() => print('$Y $W');
}

void main() {
  final f = T<int>(1).r;
  f<Map<int, int>, int>();
}
```

- **Expected:** `Map<int, int> int`, as on the VM 3.6.2 and 3.14.5.
- **Actual:** `dart compile js` 3.6.2 and 3.14.5 stop with "The compiler crashed: Null check operator used on a null value", in `DartTypeConverter.visitStructuralParameterType`.
- **Notes:** The members of an extension crash too. It compiles with `W` declared before `Y`, or with a bound that names only one of the two.
- *Origem:* 01/01/2027, um vizinho da N257. O dartforge compila.

### UP130

**dartdevc: a nullable `late` local used as the variable of a `for-in` is read as not initialized.**

```dart
void main() {
  late String? name;
  for (name in ['a', 'b']) {
    print(name);
  }
}
```

- **Expected:** `a` and `b`, as the VM and `dart2js` print.
- **Actual:** the program compiled by dartdevc 3.6.2 throws `LateInitializationError: Local 'name' has not been initialized.` The loop writes the variable without marking it as initialized. 3.14.5 prints `a` and `b`, and so does 3.6.2 with the type `String`.
- *Origem:* 01/01/2027, caso da JS226 (`corpus/js/935`).

### UP139

**dart2js: two objects of different `dart:html` classes have the same `runtimeType` in an optimized program.**

```dart
import 'dart:html';

void main() {
  final Object? button = document.createElement('button');
  final Object? div = document.createElement('div');
  print(button.runtimeType == div.runtimeType);
  print('${button.runtimeType} ${div.runtimeType}');
}
```

- **Expected:** `false`, then `ButtonElement DivElement`, as with `-O0`.
- **Actual:** `dart compile js` 3.6.2 and 3.14.5 at `-O1` and `-O2` print `true`, then `HtmlElement HtmlElement`.
- **Notes:** `prepareNativeClasses` (`js_emitter/native_emitter.dart`) joins a native class that has no live member, check or stub to its superclass, and does not count the use of `runtimeType`. One `button is ButtonElement` and one `div is DivElement` anywhere in the program make both lines right.
- *Origem:* 01/01/2027, caso da JS234.

### UP97

**CFE: crash on an index or null-aware property as the variable of a `for`-`in` loop**

```dart
void main() {
  final a = [0];
  for (a[0] in [1, 2]) {}
}
```

- **Expected:** a compile-time error, as in 3.14.5 ("Unexpected token '['."): the loop variable must be an identifier.
- **Actual:** `dart run` of 3.6.2 stops with "Internal problem: Unhandled IndexSet in handleForInStatementWithoutVariable". `for (h?.f in xs)` stops with "Unhandled NullAwarePropertySet". `dart compile js` gives the error and then stops with "The compiler crashed when compiling this element". `dart analyze` reports `unexpected_token`.
- **Notes:** Fixed in 3.14.5. The other wrong targets (`h.f`, `(x)`, `x++`) give the error in both versions.
- *Origem:* JS28, 31/12/2026.

### UP108

**CFE: a constructor call without `const` is accepted as a constant pattern**

```dart
class E<T> { const E(); }
void main() {
  Object? v = 1;
  switch (v) {
    case E<int>.new(): print(1);
    default: print(2);
  }
}
```

- **Expected:** a compile-time error. A constant pattern takes an object creation only after `const` (`'const' constObjectExpression`), and an object pattern has no name after the type arguments.
- **Actual:** `dart run` of 3.6.2 and 3.14.5 compiles and prints `2`. `case p.E.new():`, with an import prefix, is accepted too; `case E.new():` is refused.
- **Notes:** `dart analyze` reports `constant_pattern_with_non_constant_expression` in both versions.
- *Origem:* FE28, 31/12/2026.

### UP117

**CFE: crash on a directive whose address has `%2F`**

```dart
// main.dart, beside lib/src/s.dart, which has `int c = 1;`
import 'lib/src%2Fs.dart';
void main() => print(c);
```

- **Expected:** an error at the directive, or the file found. `dart analyze` finds it and reports nothing.
- **Actual:** `dart run` of 3.6.2 and 3.14.5 stops with "Crash when compiling file:///…/lib/src%2Fs.dart: Unsupported operation: Illegal path character src/s.dart" and an internal stack trace (exit code 252); `dart compile kernel` stops the same way. `import 'package:p/src%2Fs.dart'` does the same.
- **Notes:** `dart compile js` gives an error at the import, "Error when reading 'lib/src%2Fs.dart': Unsupported operation: Illegal path character src/s.dart". An escaped backslash, `%5C`, gives the usual error of a missing file. `import 'lib/src/s.dart?q'` and `import 'lib/src/s.dart#f'` stop `dart run` in the same way. The exception comes from `Uri.toFilePath`, which the file system of the front end does not catch.
- *Origem:* matriz de endereços de diretivas do FE66, 31/12/2026.

### UP119

**CFE: crash on `import 'dart:core?q'`**

```dart
import 'dart:core?q';
void main() => print(1);
```

- **Expected:** a compile-time error at the import, as for `import 'dart:async?q'` ("Dart library 'dart:async?q' is not available on this platform.").
- **Actual:** `dart run` of 3.6.2 and 3.14.5 stops with "Crash when compiling: Internal problem: Couldn't find 'Object' in '<library 'dart:core?q'>'." and an internal stack trace. In 3.6.2 `dart compile js` says "The compiler crashed when compiling this element"; in 3.14.5 it gives errors about the parts of `dart:core`. `import 'dart:core#f'` does the same in `dart run`.
- **Notes:** `dart analyze` reports `uri_does_not_exist` in both versions.
- *Origem:* matriz de endereços de diretivas da FE80, 31/12/2026.

### UP123

**Analyzer: no error for type arguments written on a nullable function value**

```dart
T same<T>(T x) => x;
void main() {
  T Function<T>(T)? f = DateTime.now().year > 0 ? same : null;
  final a = f<int>;
  print(a);
}
```

- **Expected:** a compile-time error at `f<int>`, because `f` can be null and there is nothing to instantiate then. `dart run` of 3.6.2 and 3.14.5 gives it: "The static type of the explicit instantiation operand must be a non-null generic function type but is 'T Function<T>(T)?'."
- **Actual:** `dart analyze` of 3.6.2 and 3.14.5 says "No issues found!".
- **Notes:** The same happens with a null-aware tear-off, `m?.make<int>`, in 3.14.5; 3.6.2 reports `unchecked_use_of_nullable_value` there.
- *Origem:* caso de junção da N193 com a N170, 31/12/2026.

### UP179

**dartdevc: a final static read by its own initializer throws at the inner read**

```dart
int runs = 0;

class C {
  static final int a = f();
  static final int b = c + 1;
  static final int c = b + 1;
  static int f() => ++runs > 1 ? 7 : a + 1;
}

void main() {
  try {
    print(C.a);
  } catch (e) {
    print('threw after $runs');
  }
  print(C.a);
  try {
    print(C.b);
  } on StackOverflowError {
    print('overflow');
  } catch (e) {
    print(e);
  }
}
```

- **Expected:** `threw after 2`, `7` and `overflow`, as with `dart run` and with dart2js from `-O1` to `-O4`, in 3.6.2 and 3.14.5: the inner read runs the initializer again.
- **Actual:** `threw after 1`, `7` and a `LateInitializationError` for `b`, in both versions.
- **Notes:** `defineLazyField` in `operations.dart` tests `final && initialized` before it calls the initializer. An initializer that catches the error of the inner read even completes, and the field gets a value that the VM and dart2js refuse with an error. In 3.6.2 the message of the error is only the name of the field.
- *Origem:* JS297 (`corpus/js/1163`).

### UP100

**dart2js: the runtime type of `<Object?>[]` is that of `<dynamic>[]`, unless the list is constant**

```dart
void main() {
  print(<Object?>[1].runtimeType);
  print(const <Object?>[1].runtimeType);
  print(<Object?>[1].runtimeType == const <Object?>[1].runtimeType);
}
```

- **Expected:** `Object?` as the type argument of the two lists, and `true`, as in the VM and in dartdevc 3.6.2.
- **Actual:** in 3.6.2 and 3.14.5, `JSArray<dynamic>`, `JSArray<Object?>` and `false`, from `-O0` to `-O4` in 3.6.2 (3.14.5 checked at `-O1`).
- **Notes:** a literal whose type argument is a top type probably gets no type at all, and an array without one is read as `JSArray<dynamic>`.
- *Origem:* the case of JS174 (`corpus/js/797`).

### UP101

**dartdevc: `catch (e)` does not catch a `null` thrown by JavaScript**

```dart
import 'dart:js_interop';

@JS('eval')
external JSAny? evaluate(String source);

void main() {
  try {
    evaluate('throw null');
  } catch (e) {
    print('caught $e');
  }
}
```

- **Expected:** `caught` and a text, as dart2js 3.6.2, which gives `Throw of null ('null' from JavaScript)`: a `catch` without `on` catches everything.
- **Actual:** in 3.6.2 and 3.14.5 the `null` leaves the `try` and ends the program. So does `undefined`.
- **Notes:** the clause is compiled as a test of `Object`, which `null` does not pass, and `getThrown` returns the `null` as it is.
- *Origem:* the case of JS173. Our development profile follows dartdevc; production follows dart2js.

### UP136

**CFE: a factory cannot redirect to a type alias behind an import prefix**

`main.dart`:

```dart
import 'lib.dart' as p;
class Source {
  Source();
  factory Source.named() = p.Alias.named;
}
void main() { print(Source.named().runtimeType); }
```

`lib.dart`:

```dart
import 'main.dart';
typedef Alias = Target;
class Target implements Source { Target(); Target.named(); }
```

- **Expected:** Prints `Target`. `dart analyze` 3.6.2 and 3.14.5 finds no error, and the front end accepts both `= p.Target.named` and, with the import without prefix, `= Alias.named`.
- **Actual:** `dart run` and dart2js 3.6.2 and 3.14.5: `Couldn't find constructor 'p.Alias.named'.` The unnamed constructor (`= p.Alias`), a generic alias and the alias of an extension type fail in the same way.
- **Notes:** UP30 and UP31 are other defects of the redirection to an alias. We did not look for the cause in the source.
- *Origem:* investigação do JS237, 01/01/2027.

### UP116

**dartdevc: a dynamic call of a name that JavaScript gives to every object reaches the JavaScript method**

```dart
class A {}

void main() {
  final dynamic a = A();
  final dynamic f = (int x) => x;
  print(a.hasOwnProperty('x'));
  print(f.bind(null));
}
```

- **Expected:** `NoSuchMethodError` at the first call, as the VM and dart2js throw.
- **Actual:** `false` and a function, in 3.6.2 and 3.14.5. The same for `valueOf`, `isPrototypeOf`, `propertyIsEnumerable` and `toLocaleString` on any Dart object, and for `apply` on a function. A `noSuchMethod` of the class is not called either.
- **Notes:** `callMethod` in `ddc_runtime/operations.dart` takes whatever `obj[name]` gives; a comment there says that a missing type should be a missing method, but nothing tests it.
- *Origem:* JS216, `corpus/js/767_javascript_names_on_dart_objects`, 31/12/2026.

### UP121

**dartdevc: a JavaScript function held by a field of a Dart object is called on that object**

```dart
import 'dart:js_util';

class Holder {
  final bool Function(int) f;
  Holder(this.f);
}

void main() {
  final bool Function(int) f = callMethod(globalThis, 'eval',
      ['(function(a) { "use strict"; return this === undefined; })']);
  print(f(1));
  print(Holder(f).f(1));
  print([1].map(f).first);
}
```

- **Expected:** `true` three times, as dart2js prints: a function value has no receiver.
- **Actual:** `true`, `false`, `false` in 3.6.2 and 3.14.5. The function gets the `Holder`, and in `map` the iterable of the SDK, as `this`. A dynamic call of the field does the same.
- **Notes:** the compiler writes `h.f(1)`, which is a method call in JavaScript, instead of `(0, h.f)(1)`.
- *Origem:* JS215, 31/12/2026.

### UP122

**dart2js: after an object of no known class, native objects without a constructor of their own are not recognized**

```dart
import 'dart:html';
import 'dart:js_util';

void main() async {
  final make = (String code) => callMethod<Object>(globalThis, 'eval', ['($code)']);
  const fileSystem =
      'Object.create(Object.create(Object.prototype, {[Symbol.toStringTag]: {value: "DOMFileSystem"}}))';
  print(make(fileSystem) is FileSystem);
  print(make('Object.create({a: 1})') is FileSystem);
  print(make(fileSystem) is FileSystem);
  if (make('1') == 2) await window.requestFileSystem(1);
}
```

- **Expected:** `true`, `false`, `true`.
- **Actual:** `true`, `false`, `false` in 3.6.2 and 3.14.5, in Node with `globalThis.self = globalThis`.
- **Notes:** the object of the second line inherits its `constructor` from `Object.prototype`, and `getNativeInterceptor` keeps the unknown interceptor on that constructor, which is `Object`. An interface that the page does not show, like that of a file system in Chrome, has no `constructor` of its own either, so its next object finds the kept answer and its tag is not read.
- *Origem:* JS217, 31/12/2026.

### UP134

**dartdevc: every `EventTarget` is a `FontFaceSet` in a browser where that interface is not a global**

```dart
import 'dart:html';
import 'dart:js_util';

void main() {
  final Object target =
      callConstructor(getProperty(globalThis, 'EventTarget'), []);
  print(target is EventTarget);
  print(target is FontFaceSet);
}
```

- **Expected:** `true` and `false`, as dart2js prints.
- **Actual:** `true` and `true` in 3.6.2 and 3.14.5, in Chrome 103.
- **Notes:** `polyfill` in `ddc_runtime/runtime.dart` sets `window.FontFaceSet = Object.getPrototypeOf(window.document.fonts).constructor`. Without the global, that prototype has no constructor of its own, and the inherited one is `EventTarget`. `MemoryInfo`, a few lines below, gets a function of its own.
- *Origem:* JS233, 01/01/2027.

### UP158

**dart2js: a JavaScript function of another page cannot be called once it is torn off**

```dart
@JS()
library realm;

import 'package:js/js.dart';

@JS('eval')
external dynamic eval(String code);

@JS()
class Box {
  external int inc(int x);
}

void main() {
  // In a page: the same with a function made in an `iframe`.
  final b = eval(
      "({inc: require('vm').runInNewContext('(function(x) { return x + 1; })')})") as Box;
  print(b.inc(41));
  final f = b.inc;
  print(f(41));
}
```

- **Expected:** `42` twice, as for a function of the same page.
- **Actual:** `42`, then an error in 3.6.2 and 3.14.5 (`dart compile js`, run with Node): `f.$1 is not a function`, which `catch` gives as a `NoSuchMethodError`.
- **Notes:** the call is `f.$1(41)`, and the compiler gives `$1` only to the `Function.prototype` of its own page.
- *Origem:* JS215, 01/01/2027.

### UP172

**dart2js: a condition over a `final` variable of a deferred library takes the other branch**

```dart
// lib.dart
final bool on = true;

// main.dart
import 'lib.dart' deferred as p;

Future<void> main() async {
  await p.loadLibrary();
  print(p.on);
  if (p.on) {
    print('then');
  } else {
    print('else');
  }
  print(!p.on);
}
```

- **Expected:** `true`, `then`, `false`, as the VM prints.
- **Actual:** `true`, `else`, `true` in 3.6.2 and 3.14.5, at every level from `-O0` to `-O4`, with no warning. `p.on ? 1 : 2` gives `2` too. With a `const` variable they are right, and so are `&&` and `||`.
- **Notes:** the value is a constant of the deferred part (`DeferredGlobalConstantValue`), which is a constant and is not the constant `true`, so a condition on it is decided as false while compiling: the function that has only the `if` becomes `checkDeferredIsLoaded("p"); return "else";`.
- *Origem:* JS265, `corpus/js/1072_constants_of_a_deferred_library`, 01/01/2027.

### UP173

**dart2js: a function that only the default value of a forwarded member names is compiled as if its parameter were always null**

```dart
int helper(int? x) => x == null ? 0 : 42;

abstract class Api {
  int deliver([int Function(int?) callback = helper]);
}

class A implements Api {
  @override
  dynamic noSuchMethod(Invocation invocation) {
    final callback = invocation.positionalArguments[0] as int Function(int?);
    return callback(7);
  }
}

void main() {
  print(helper(null));
  final Api a = A();
  print(a.deliver());
}
```

- **Expected:** `0`, `42`, as the VM prints, and dart2js at `-O0`.
- **Actual:** `0`, `0` in 3.6.2 and 3.14.5, from `-O1` to `-O4`, with no warning.
- **Notes:** the same with a static method as the default value, and with a named parameter. With a constant object that holds the function (`const K(helper)`) it is right. The type inference follows the call `helper(null)` and does not follow the default value that the generated member passes on, so it takes the parameter for `null` and drops the test.
- *Origem:* JS295, `corpus/js/1159_default_values_only_a_forwarder_passes`, 01/01/2027.

### UP152

**CFE: a file address with a query or a fragment stops the compiler instead of giving an error**

`bin/main.dart`:

```dart
import 'a.dart?x';
void main() => print(a);
```

`bin/a.dart`:

```dart
int a = 1;
```

- **Expected:** an error at the directive, as for a file that does not exist. `dart analyze` 3.6.2 and 3.14.5 accepts the program and reads `a.dart`. Inside a package, the same address gives a clean error: `Package URIs must not have a query part`.
- **Actual:** `dart run` 3.6.2 and 3.14.5 print `Crash when compiling file:///.../a.dart?x`, `Unsupported operation: Cannot extract a file path from a URI with a query component` and a stack trace. `part of 'l.dart?x'` and `part of 'l.dart#x'` do the same.
- **Notes:** `_IoFileSystemEntity.readAsBytes` (`pkg/front_end/lib/src/api_prototype/standard_file_system.dart`) calls `File.fromUri` with the address, and `_Uri.toFilePath` throws.
- *Origem:* revisão da FE80 e da FE81, 01/01/2027.

### UP146

**dart2js: a closure in a field initializer does not share the loop variable that it captures.**

```dart
String observe(int Function() read, int value) => '${read()} $value';

class Box {
  final list = [for (var i = 0; i < 2; i++) observe(() => i, i += 4)];
}

void main() {
  print(Box().list);
}
```

- **Expected:** `[4 4]`, as on the VM.
- **Actual:** `dart compile js` 3.6.2 and 3.14.5, at `-O1` and `-O2`, print `[undefined 4]`. With a closure that writes the variable (`[for (var i = 0; i < 6; i++) ...[twice(() => i++), i]]`) the writes are lost.
- **Notes:** only the initializer of an instance field: a static, a top-level variable, a `late` field and the initializer list of a constructor are right. With a constructor that redirects to another one whose initializer list has such a loop, the compiler stops: `Internal Error: Cannot find value local(Box.#i)`, `The compiler is broken`.
- *Origem:* 01/01/2027, revisão da N284.

### UP147

**CFE: stack overflow on a typedef cycle through the argument of a generic alias**

```dart
typedef Id<T> = T;
typedef A = Id<A>;
class C extends A {}
void main() => print(C());
```

- **Expected:** a compile-time error at `typedef A`, as for `typedef A<T> = A<Id<T>>;` ("The typedef 'A' has a reference to itself.", `cyclicTypedef`).
- **Actual:** `dart run`, `dart compile js` and dartdevc of 3.6.2 and 3.14.5 stop with "Crash when compiling: Stack Overflow" (dart2js: "The compiler crashed when compiling this element").
- **Notes:** `dart analyze` reports `type_alias_cannot_reference_itself` in both versions. The stack repeats `TypeAliasBuilder._unaliasDeclaration` and `NamedTypeBuilderImpl.computeUnaliasedDeclaration` (`pkg/front_end/lib/src/builder/type_alias_builder.dart:437,527`, `named_type_builder.dart:982` in 3.14.5): when the chain of aliases ends at a type parameter, the argument is unaliased again, and the cycle through the argument is never noticed.
- *Origem:* FE93, 01/01/2027.

### UP148

**CFE: stack overflow on eleven nested generic aliases**

```dart
class Base {}
typedef D0<X> = X;
typedef D1<X> = D0<D0<X>>;
typedef D2<X> = D1<D1<X>>;
typedef D3<X> = D2<D2<X>>;
typedef D4<X> = D3<D3<X>>;
typedef D5<X> = D4<D4<X>>;
typedef D6<X> = D5<D5<X>>;
typedef D7<X> = D6<D6<X>>;
typedef D8<X> = D7<D7<X>>;
typedef D9<X> = D8<D8<X>>;
typedef D10<X> = D9<D9<X>>;
typedef D11<X> = D10<D10<X>>;
typedef A = D11<Base>;
class C extends A {}
void main() => print(C() is Base);
```

- **Expected:** `true`. `A` denotes `Base`, and a class may extend it.
- **Actual:** `dart run`, `dart compile js` and dartdevc of 3.6.2 and 3.14.5 stop with "Crash when compiling: Stack Overflow". With ten levels (up to `D10`) the program compiles and prints `true`.
- **Notes:** `dart analyze` finds no error. The stack is the same as in UP147: each level unaliases its argument again, so the depth doubles with each alias. The corpus case `corpus/js/1059_eleven_nested_generic_aliases.dart` has the marker `// sdk-wrong: UP148`.
- *Origem:* FE93, 01/01/2027.

### UP154

**CFE: stack overflow on a raw typedef whose parameter is bounded by the typedef itself**

```dart
typedef Loop<T extends Loop> = T;
typedef A = Loop;
class C extends A {}
void main() {}
```

- **Expected:** compile-time errors, as `dart analyze` gives: the typedef references itself (`type_alias_cannot_reference_itself`) and its bound is not instantiated (`not_instantiated_bound`).
- **Actual:** `dart run` of 3.6.2 and 3.14.5 stops with "Crash when compiling: Stack Overflow", and `dart compile js` of 3.14.5 with "The compiler crashed when compiling this element". The same happens with two typedefs whose bounds cite each other raw (`typedef L1<T extends L2> = T; typedef L2<T extends L1> = T; typedef A = L1;`).
- **Notes:** the stack repeats the frames of UP147 (`type_alias_builder.dart:437,527`, `named_type_builder.dart:982` in 3.14.5). `A` uses `Loop` without arguments, so its parameter takes its bound, `Loop` raw again, and the chain of aliases ends at that parameter once more. Unlike UP147, the cycle passes through a bound and not a written argument.
- *Origem:* FE93 (debate da v2), 01/01/2027.
### UP167

**CFE: a closure in the body of a switch expression case cannot assign to the pattern variable**

```dart
int f() => switch (1) {
  var x => (() {
      x = 42;
      return 0;
    })() + x,
};
void main() => print(f());
```

- **Expected:** Prints `42`. The assignment is in the body of the case, not in the guard. `dart analyze` 3.6.2 and 3.14.5 finds no error, and the front end accepts the same closure in the body of a `switch` statement and of an `if` with `case`.
- **Actual:** `dart run` and dart2js 3.6.2 and 3.14.5: `Pattern variables can't be assigned inside the guard of the enclosing guarded pattern.` The loop `for (x in [42]) {}` in the closure fails in the same way.
- *Origem:* investigação da N284, 01/01/2027.

### UP170

**dart2js and dartdevc: a constant interpolation of a number above 2^53 or of negative zero has another text**

```dart
const big = 1e22, zero = -0.0, exact = 4611686018427387904.0;
String text(double x) => '$x';
void main() {
  print(const ['$big', '$zero', '$exact']);
  print([text(big), text(zero), text(exact)]);
}
```

- **Expected:** The same text in both lines, as in the VM: `[1e+22, -0.0, 4611686018427388000]` with the numbers of JavaScript.
- **Actual:** dart2js 3.6.2 and 3.14.5: `[10000000000000000000000, 0, 4611686018427387904]` and `[1e+22, -0.0, 4611686018427388000]`. dartdevc of both versions has the same difference for the first two, and writes `0` for the negative zero in the second line.
- **Notes:** `visitStringConcatenation` of `pkg/front_end/lib/src/kernel/constant_evaluator.dart` writes an integral `double` as a `BigInt` with the number semantics of JavaScript.
- *Origem:* investigação da FE114, 01/01/2027.

### UP141

**VM: the JIT aborts on an empty endless loop inside a `try`**

```dart
void main() {
  try {
    while (true) {}
  } finally {
    print('end');
  }
}
```

- **Expected:** the program runs for ever, as in 3.6.2.
- **Actual:** in 3.14.5 `dart run` aborts as soon as the loop is optimized, with `flow_graph_compiler.cc: 361: error: expected: src.constant().ptr() != Object::optimized_out().ptr()`. Seen on macOS arm64 and Linux x64, with and without `--enable-asserts`, and with `catch` in place of `finally`.
- **Notes:** it does not depend on the variables of the function. A loop that counts (`for (var i = 0;; i++) {}`) does not abort. When another isolate kills the one that loops, the result depends on which comes first, the kill or the optimized code.
- *Origem:* `corpus/native/531` na rodada com a 3.14.5, 01/01/2027.

### UP196

**analyzer: a folder with `#` in its name ends `dart analyze` with an internal error**

A package `p` with four files:

```dart
// bin/main.dart
import 'package:p/c%23/a.dart';
void main() => print(f());

// lib/c#/a.dart
import 'b.dart';
int f() => inner + 1;

// lib/c#/b.dart
const inner = 1;

// lib/b.dart
const inner = 'other';
```

- **Expected:** no error: `dart run bin/main.dart` prints `2` on both versions.
- **Actual:** `dart analyze .` ends with exit code 255 on 3.6.2 (`Bad state: No library: package:p/c#/a.dart`) and 4 on 3.14.5 (`Missing library: package:p/c#/a.dart`). Without `lib/b.dart` only 3.6.2 ends this way.
- **Notes:** `PackageMapUriResolver.pathToUri` (`analyzer/lib/src/source/package_map_resolver.dart`) builds the address of a file by reading `package:p/c#/a.dart` as a text, so the `#` starts a fragment and the file has two addresses.
- *Origem:* 01/01/2027, FE99.

### UP200

**CFE: an inherited setter that only an interface makes `covariant` is refused, and the same method is accepted**

```dart
class Plain {
  set size(int v) {}
  void grow(int v) {}
}

abstract class AnySize {
  set size(covariant num v);
  void grow(covariant num v);
}

class Sized extends Plain implements AnySize {}

void main() => print(Sized());
```

- **Expected:** no error. A parameter of the interface of a class is covariant when the one of a direct superinterface is (language specification, "Covariant Parameters"), and `int` is a subtype of `num`. `dart analyze` 3.6.2 and 3.14.5 finds no issue.
- **Actual:** `dart run` and dart2js 3.6.2 and 3.14.5: *The implementation of 'size' in the non-abstract class 'Sized' does not conform to its interface.* `grow` has no error. The same with an inherited field, a field of a mixin and a class with `noSuchMethod`; with a parameter that has a name (`void grow({covariant Object? by})` over an inherited `void grow({int? by})`); and with the setter of a mixin over the `covariant` setter of the superclass (*Applying the mixin 'M' to 'Base' introduces an erroneous override of 'size'*; the analyzer refuses this last one too, UP78).
- **Notes:** `pkg/front_end/lib/src/source/source_class_builder.dart`: the check of methods takes the `covariant` of both parameters (`declaredParameter.isCovariantByDeclaration || interfaceParameter.isCovariantByDeclaration`), and the one of setters and of parameters with a name only that of the declared parameter, unless the member of the interface is a field (`checkSetterOverride`, `_handleSeenCovariant`).
- *Origem:* investigação da N352, `corpus/js/1289_inherited_setters_that_an_interface_makes_covariant`, 01/01/2027.

### UP194

**dartdevc: a call that the value of a getter refuses runs the `noSuchMethod` of the object that has the getter**

```dart
class A {
  Function f = () => 'f';

  @override
  dynamic noSuchMethod(Invocation i) => 'A.noSuchMethod';
}

void main() {
  try {
    print(A().f(1));
  } on NoSuchMethodError {
    print('NoSuchMethodError');
  }
}
```

- **Expected:** `NoSuchMethodError`, as on the VM and in dart2js: `A` has the member `f`, and it is the function that does not accept one argument.
- **Actual:** `A.noSuchMethod`. The same happens with a field or getter of type `dynamic`, with a wrong name of a named argument, with too many type arguments, and with a `null` value.
- **Notes:** the call is compiled to `dart.dsend(o, 'f', [1])`, and `_checkAndCall` (`ddc_runtime/operations.dart`) reports the refused call to `noSuchMethod(originalTarget, …)`, where `originalTarget` is the object and not the function read from it. `(A().f)(1)`, compiled to `dart.dcall(o.f, [1])`, is right.
- *Origem:* 01/01/2027, `corpus/js/1265_calls_a_getter_value_refuses`.


### UP138

**analyzer 3.6.2: a super parameter is refused when the super constructor is written `super.new()`**

```dart
class A {
  final int x;
  A(this.x);
}
class B extends A {
  B(super.x) : super.new();
}
void main() => print(B(2).x);
```

- **Expected:** No error, as with `: super()`; `dart run` prints `2`.
- **Actual:** `dart analyze` 3.6.2 reports `super_formal_parameter_without_associated_positional` ("No associated positional super constructor parameter"). 3.14.5 finds no error.
- **Notes:** `super.new` and `super` name the same constructor.
- *Origem:* investigação do N263, 01/01/2027.

### UP161

**analyzer: a constructor torn off through a deferred prefix is accepted as a constant**

`lib.dart`:

```dart
class C {
  const C(int x);
}
```

`main.dart`:

```dart
import 'lib.dart' deferred as p;

const f = p.C.new;
void main() {}
```

- **Expected:** An error: nothing that comes through a deferred prefix is a constant. `dart run` reports "'p' can't be used in a constant expression because it's marked as 'deferred'".
- **Actual:** `dart analyze` 3.6.2 and 3.14.5 report nothing. `const f = p.C;` is refused (`const_initialized_with_non_constant_value_from_deferred_library`). The same in a literal, a default value, an annotation and a pattern.
- **Notes:** The constructor reference is evaluated without a look at the prefix of its type.
- *Origem:* leitura da especificação EXTNEW (N263), 01/01/2027.

### UP186

**dart2js: the name in `@JSExport(name)` or `@JS(name)` is ignored when the constant reads the environment**

```dart
import 'dart:js_interop';
import 'dart:js_interop_unsafe';

const name = bool.fromEnvironment('SET') ? 'set' : 'unset';

@JSExport()
class Exported {
  @JSExport(name)
  int value() => 7;
}

void main() {
  final JSObject o = createJSInteropWrapper(Exported());
  print('${o.has('value')} ${o.has('unset')} ${o.has('set')}');
}
```

- **Expected:** `false true false`, and `false false true` with `-DSET=true`. dartdevc 3.6.2 and 3.14.5 write the property `unset` or `set`.
- **Actual:** dart2js 3.6.2 and 3.14.5, `-O1` and `-O4`, print `true false false` with and without `-DSET=true`: the member is exported as `value`, without a message. A constant that does not read the environment (`'un' 'set'`) works.
- **Notes:** The same with `@JS('Math.$part') external double get ratio;` and `const part = bool.fromEnvironment('SET') ? 'E' : 'PI';`: dart2js refuses it with "Only JS interop members may be 'external'", and dartdevc reads `Math.PI` or `Math.E`. dart2js leaves constants that depend on the environment unevaluated until after these checks, and `stringAnnotationValues` (`pkg/_js_interop_checks/lib/src/js_interop.dart`) returns an empty list for anything that is not a `StringConstant`. An empty list means "no name".
- *Origem:* teste da JS312, 01/01/2027.

### UP195

**Front end: stack overflow in the compiler for a getter `call` of an extension that gives the type of the extension**

```dart
typedef F = int Function(int);
extension E on F? {
  F? get call => (x) => x;
}
void main() {
  F? f = [null, (int x) => x].first;
  print(f(1));
}
```

- **Expected:** an error at `f(1)`: the value of the getter may be null, and its `call` is the same getter again.
- **Actual:** the compilers of 3.6.2 and 3.14.5 end with a stack overflow, without a message about the program.
- **Notes:** the call of a value of type `F?` finds the getter, whose value, again of type `F?`, is called in the same way, without an end.
- *Origem:* FE121, 01/01/2027.

### UP201

**dart2js: a write through `super` in a mixin does not check the value of a covariant field**

```dart
class A {
  Object? field;
}

class B extends A {
  @override
  covariant int? field;
}

mixin M on A {
  void write(Object? x) => super.field = x;
}

class C extends B with M {}

void main() {
  final c = C();
  c.write('text'); // Expected: TypeError
  final int? n = c.field;
  print(n);
}
```

- **Expected:** `TypeError`, as the VM gives in 3.6.2 and 3.14.5.
- **Actual:** dart2js 3.6.2 (`-O1`, `-O2`) and 3.14.5 (`-O2`) print `text`: an `int?` variable holds a string. With a setter in the place of the field, the value is checked.
- **Notes:** `visitSuperPropertySet` (`pkg/compiler/lib/src/ssa/builder.dart`) calls the member directly, and for a field that is an assignment: the check belongs to the setter of the field, which is not called.
- *Origem:* N388, `corpus/native/1295_super_in_a_mixin_and_covariant_parameters`, 01/01/2027.

### UP198

**CFE: a pattern `for` over a type variable bounded by an `Iterable` is refused**

```dart
int sum<X extends List<int>>(X x) {
  var total = 0;
  for (var (value) in x) {
    total += value;
  }
  return total;
}

Future<int> sumAll<Y extends Stream<int>>(Y s) async {
  var total = 0;
  await for (var (value) in s) {
    total += value;
  }
  return total;
}

void main() async {
  print(sum([1, 2, 3]));
  print(await sumAll(Stream.fromIterable([1, 2, 3])));
}
```

- **Expected:** `6`, `6`. A value of type `X extends List<int>` is an `Iterable<int>`, and the loop without a pattern (`for (var value in x)`) is accepted and prints `6`.
- **Actual:** the VM and `dart compile js` of 3.6.2 and of 3.14.5 refuse both loops: "The type 'X' used in the 'for' loop must implement 'Iterable<dynamic>'" (the same text, with `Iterable`, for the `await for` over `Y`); 3.6.2 also reports "A value of type 'double' can't be assigned to a variable of type 'int'" at each `total += value`. `dart analyze` of both versions reports no issue. The same with `X extends Iterable<int>`, with `final (int value)`, in a collection `for` (`[for (var (a) in x) a]`), with a class type parameter, and with `X extends List<int>?` after `x != null`. One bound is enough.
- **Notes:** The pattern `for` asks `matchIterableType` (`matchStreamType` for `await for`) for the element type (`type_analyzer.dart`, `analyzePatternForIn`). In `type_inference_engine.dart`, `matchIterableTypeInternal` returns `null` when the type is not a `TypeDeclarationType`, so a type parameter gives no match, and the loop reports that the type is not iterable. The loop without a pattern takes another path, which follows the bound. The same cause as UP66 (`matchListType`, `matchMapType`), where a type parameter gives `Object?` instead of an error.
- *Origem:* programa escrito para a FE111 (limites de tipo em cadeia), 01/01/2027; o dartforge aceita e imprime `6`.

### UP199

**dart2js: at `-O3`, a method with `dart2js:parameter:check` refuses a type argument that is within its bound**

```dart
class M {
  @pragma('dart2js:parameter:check')
  Object? bound<T extends num>() => '$T';
}

void main() {
  final dynamic d = M();
  print(d.bound<int>());
}
```

- **Expected:** `int`, as the VM and `dart compile js -O1` and `-O2` print.
- **Actual:** `dart compile js -O3` and `-O4` of 3.6.2 and of 3.14.5 give a program that throws `TypeError: The type argument 'int' is not a subtype of the type variable bound 'num' of type variable 'T' in 'bound'`.
- **Notes:** The pragma keeps the call of `checkTypeBound` (`ssa/builder.dart`, `_checkTypeBound`), which asks the type rules of the program whether `int` is a subtype of `num`. The output of `-O3` has the call and answers no: the rule for `int` seems not to be emitted when this is the only test that needs it.
- *Origem:* programa escrito para a JS319, 01/01/2027; o dartforge imprime `int` em todos os níveis.

### UP204

**dart2js: a type parameter inside a record in its own bound stops the compiler**

```dart
T? read<T extends (T?, int)>(dynamic value) {
  final T? result = value;
  return result;
}

void main() {
  print(read<Never>(null));
}
```

- **Expected:** `null`, as the VM and 3.14.5 print.
- **Actual:** `dart compile js` of 3.6.2 ends with "Internal Error: The compiler crashed when compiling this element" and "The compiler crashed: Stack Overflow", at every level from `-O1` to `-O4`. The 3.14.5 compiles the program, which prints `null`.
- **Notes:** `CommonMasks._createFromStaticType` and `createFromStaticType` (`inferrer/typemasks/masks.dart`) call each other without an end: the bound of `T` is a record with a field of type `T?`, whose bound is asked again.
- *Origem:* programa escrito por uma revisão da JS190, 01/01/2027; o dartforge compila e imprime `null`.

### UP206

**Front end and analyzer: a `switch` statement over a type parameter inside a record in its own bound overflows the stack**

```dart
void h<T extends (T, bool)>(T x) {
  switch (x) {
    case _:
      print(1);
  }
}

void main() {
  print(0);
}
```

- **Expected:** the program is valid and prints `0`, as it does without the `switch`, or with a `switch` expression (`switch (x) { _ => 1 }`) or an `if (x case (_, true))` in its place.
- **Actual:** in 3.6.2 and 3.14.5, `dart run` ends with "Crash when compiling ... Stack Overflow", `dart compile js` with "Internal Error: The compiler crashed when compiling this element", and dartdevc with "Unhandled exception: Crash when compiling". `dart analyze` also ends with a stack overflow.
- **Notes:** only a `switch` statement asks whether the type is always exhaustive. The front end's `ExhaustiveDartTypeVisitor.visitTypeParameterType` and `visitRecordType` (`front_end/lib/src/kernel/exhaustiveness.dart`), and the analyzer's `TypeSystemImpl.isAlwaysExhaustive` (`analyzer/lib/src/dart/element/type_system.dart`), go from `T` to its bound and from the record to its field `T` with no end. It is related to UP204, the same bound in dart2js's type masks.
- *Origem:* achado ao revisar a FE111 (limites de profundidade), 01/01/2027; o dartforge aceita o programa em `analyze` e imprime `0` em JS (produção e desenvolvimento) e no nativo.

### UP205

**dart2js: an exported field whose JavaScript name is not an identifier gives a file with a syntax error**

```dart
import 'dart:js_interop';
import 'dart:js_interop_unsafe';

class A {
  @JSExport('not an identifier')
  int value = 1;
}

void main() {
  final wrapper = createJSInteropWrapper(A());
  print((wrapper['not an identifier'] as JSNumber).toDartInt);
}
```

- **Expected:** `1`.
- **Actual:** dart2js 3.6.2, `-O0` and `-O1`, compiles without a message, and the file does not load: `SyntaxError: Unexpected identifier 'an'`, at `var _not an identifierMapping, ...`. `-O2` to `-O4` of 3.6.2 and every level of 3.14.5 print `1`. With a method in the place of the field, every level of both versions prints `1`.
- **Notes:** The variable that holds the accessors of the property takes its name from the exported name. At `-O2` and above the names are minified.
- *Origem:* JS361, 01/01/2027. Corrigido no 3.14.5.

### UP202

**dart2js: the compiler crashes on a weak reference to an unused function in a program with a deferred import.**

```dart
// main.dart
import 'late.dart' deferred as later;

@pragma('weak-tearoff-reference')
Function? weak(Function? value) => value;

int unused() => 1;

Future<void> main() async {
  print(weak(unused) == null);
  await later.loadLibrary();
  later.run();
}
```

```dart
// late.dart
void run() => print('run');
```

- **Expected:** `true` and `run`. Without the deferred import dart2js compiles the program and prints `true`.
- **Actual:** `dart compile js` 3.6.2 and 3.14.5 stop with "The compiler crashed: type 'Null' is not a subtype of type 'FunctionEntity' in type cast", in `_ConstantConverter.visitFunction` (`pkg/compiler/lib/src/js_model/js_to_frontend_map.dart`), called from `JClosedWorldBuilder._convertOutputUnitData`.
- **Notes:** The deferred loading gives a unit to the constant of the tear-off (`StaticUseKind.weakStaticTearOff`), but the closed world has no such function.
- *Origem:* 01/01/2027, revisão da especificação JS267.

### UP212

**dart2js: `x as Object` is dropped when `x` is of a type variable that may be null**

```dart
Object boxed<T>(T x) => x as Object;

void main() {
  print(boxed<int?>(null));
}
```

- **Expected:** a `TypeError`, as the VM and dartdevc of both versions throw.
- **Actual:** dart2js 3.6.2 and 3.14.5, `-O0` to `-O4`, print `null`: a variable of the type `Object` holds `null`. The same with `T extends Object?` and with `T extends num?`. `x as num` with `T extends num?` throws, and so does `x as Object` with an `int? x`.
- **Notes:** `visitAsExpression` (`pkg/compiler/lib/src/ssa/builder.dart`) leaves the cast out when the type of the operand is a subtype of the target. In `DartTypes.isSubtype` (`pkg/compiler/lib/src/elements/types.dart`), the rule "Right Object" answers `s is! NullableType` for any `s` that is left, and a type variable whose bound is nullable gets there, after the rule of its bound has failed: `T <: Object` comes out true.
- *Origem:* JS253 e JS317, `corpus/js/1183`, 01/01/2027; o dartforge lança `TypeError` em todos os níveis.

### UP207

**CFE: a type parameter in a static member of an enum is accepted, and dart2js crashes**

```dart
enum C<T> {
  a;

  static final b = <T>[];
}

void main() {
  print(C.b.runtimeType);
}
```

- **Expected:** a compile-time error, as in a class ("Type variables can't be used in static members"). `dart analyze` reports it.
- **Actual:** the VM prints `List<dynamic>`. `dart compile js` ends with "Internal Error: Unexpected type variable in static context." The same in a static method, and with a type parameter in the type of a static field.
- **Notes:** The initializer of a static field of an extension is accepted too (`extension X<T> on List<T> { static final a = <T>[]; }`); there dart2js compiles it, and a static method reports the error. With a type literal (`static final a = E<T>;`) the VM and dart2js print `E<dynamic>`, and dartdevc 3.6.2 and 3.14.5 ends with "Unsupported operation: Unsupported invalid type InvalidType(<invalid>)".
- *Origem:* FE141, 01/01/2027.

### UP208

**CFE: a constant constructor of an extension type may redirect to one that is not constant**

```dart
extension type Z(int i) {
  const Z.b(int i) : this(i);
}

void main() {
  print(Z.b(1));
}
```

- **Expected:** a compile-time error, as in a class ("A constant constructor can't call a non-constant constructor"). `dart analyze` reports REDIRECT_TO_NON_CONST_CONSTRUCTOR.
- **Actual:** the program compiles and prints `1`. Only a constant that uses it, `const Z.b(1)`, is refused.
- *Origem:* FE125, 01/01/2027.

### UP209

**analyzer: a type parameter of the class in the constructor tear-off of a static member is not reported**

```dart
class E<X> {}

class C<T> {
  static Object? m() => E<T>.new;
}

void main() => print(C.m());
```

- **Expected:** TYPE_PARAMETER_REFERENCED_BY_STATIC, as for `E<T>` and `E<T>.new()`. The compiler refuses the program ("Type variables can't be used in static members").
- **Actual:** no issue.
- **Notes:** `ErrorVerifier.visitConstructorReference` does not visit the children of the node.
- *Origem:* FE141, 01/01/2027.

### UP214

**dartdevc: a call of a field or getter whose type is a type parameter bounded by a class with `call` is a call of a JavaScript function**

```dart
class Greeter {
  String call() => 'hello';
}

class Box<G extends Greeter> {
  final G greeter;
  Box(this.greeter);
  String run() => greeter();
}

void main() {
  print(Box(Greeter()).run());
}
```

- **Expected:** `hello`, as `dart run` and `dart compile js`, 3.6.2 and 3.14.5, print.
- **Actual:** the program compiled by dartdevc 3.6.2 and 3.14.5 throws `TypeError: this.greeter is not a function`: the call is written `this.greeter()`, without the `call` of the object.
- **Notes:** with a getter it is the same. A parameter of that type, `run<G extends Greeter>(G g) => g()`, is right, and so is `greeter.call()`. From outside of the class, `Box(Greeter()).greeter()` fails with 3.6.2 only.
- *Origem:* `corpus/js/1073_getter_of_a_type_variable_after_the_arguments`, 02/01/2027.

### UP215

**dartdevc: an object of JavaScript that refuses a new property cannot be thrown, and an `await` that fails with it never goes on**

```dart
import 'dart:js_interop';

@JS('Object.freeze')
external JSObject freeze(JSObject o);

@JS('Object')
extension type Plain._(JSObject o) implements JSObject {
  external Plain();
}

Future<void> main() async {
  final Object error = freeze(Plain());
  try {
    throw error;
  } catch (e) {
    print(identical(e, error));
  }
  try {
    await Future<void>.error(error, StackTrace.empty);
  } catch (e) {
    print(identical(e, error));
  }
  print('end');
}
```

- **Expected:** `true`, `true` and `end`, as `dart compile js` 3.6.2 and 3.14.5 prints.
- **Actual:** with dartdevc 3.6.2 and 3.14.5 the first line is `false`: the `catch` receives `TypeError: Cannot add property Symbol(_jsError), object is not extensible`. The `await` ends the program with the same error, which the `catch` around it does not see.
- **Notes:** the constructor of `DartError` (`js_dev_runtime/private/ddc_runtime/errors.dart`) links the object to the error with `error[_jsError] = this`. `Object.seal`, `Object.preventExtensions` and a `Proxy` whose `set` throws behave the same.
- *Origem:* `corpus/js/1138_objects_that_refuse_a_property`, 02/01/2027.

### UP217

**dartdevc: a set or map with its own equality joins `-0.0` and `0.0`**

```dart
import 'dart:collection';

bool byText(double a, double b) => '$a' == '$b';
int textHash(double a) => '$a'.hashCode;

void main() {
  final s = LinkedHashSet<double>(equals: byText, hashCode: textHash)
    ..add(-0.0)
    ..add(0.0);
  print(s.length);
  final m = LinkedHashMap<double, int>(equals: byText, hashCode: textHash);
  m[-0.0] = 1;
  m[0.0] = 2;
  print('${m.length} ${m[-0.0]} ${m[0.0]}');
  final u = LinkedHashSet<double>(equals: (a, b) => a == b, hashCode: (a) => a.hashCode)
    ..add(-0.0);
  print(u.first.isNegative);
}
```

- **Expected:** `2`, `2 1 2` and `true`, as the VM and `dart compile js` 3.6.2 and 3.14.5 print.
- **Actual:** with dartdevc 3.6.2 and 3.14.5: `1`, `1 2 2` and `false`.
- **Notes:** `CustomHashMap` and `CustomHashSet` (`js_dev_runtime/private/custom_hash_map.dart`, `custom_hash_set.dart`) find the key in their buckets with the given equality, then use it as the key of a JavaScript `Map` or `Set`, which joins `-0` and `0` (`SameValueZero`) and stores `0`.
- *Origem:* `corpus/js/1345_custom_equality_that_separates_the_two_zeros`, 02/01/2027.

### UP218

**dart2js and dartdevc: a constant set or map with `-0.0` and `0` compiles**

```dart
void main() {
  print(const {-0.0, 0.0});
  print(const {-0.0: 1, 0: 2});
  print(const {(-0.0, 'a'): 1, (0, 'a'): 2});
}
```

- **Expected:** a compile-time error in each line. On the web `-0.0` is an integer, which has a primitive equality, and `-0.0 == 0`, so each literal has two equal elements or keys (language specification, "Sets": "It is a compile-time error if two elements of a constant set literal are equal according to their `==` operator"; "Maps", for the keys). `dart compile js` refuses `const {1.0, 1}` for this reason. The VM refuses the three lines because `-0.0` has no primitive equality there.
- **Actual:** `dart compile js` 3.6.2 and 3.14.5 print `{-0.0, 0}`, `{-0.0: 2}` and `{(-0.0, a): 2}`; dartdevc 3.6.2 and 3.14.5 print `{0}`, `{0: 2}` and `{(0, a): 2}`.
- **Notes:** the constant evaluator compares two doubles with `identical`, which tells `-0.0` from `0.0`, where the literal needs `==`.
- *Origem:* JS164, `corpus/js/1360_a_constant_set_with_both_zeros` e `1361_a_constant_map_with_both_zeros_as_keys`, 02/01/2027.

### UP220

**dart2js: -O3 and -O4 crash on a local generic function bounded by a type variable of the function around it**

```dart
Object? outer<T>(T a) {
  Object? inner<S extends T>(S b) => b;
  return inner(a);
}

void main() => print(outer(1));
```

- **Expected:** `1`, as `dart run` and `dart compile js -O2` print.
- **Actual:** `dart compile js -O3` and `-O4`, with 3.6.2 and 3.14.5, end with "Internal Error: Runtime type information not available for type_variable_local(j:type_variable(outer.T)) in (local(outer#b), local(outer#inner)) for j:closure_call(outer_inner.call)" and "The compiler is broken".
- **Notes:** these levels omit the implicit checks, and the type argument of `inner` still needs `T`.
- *Origem:* variante de `corpus/js/1346`, 02/01/2027.

### UP221

**dartdevc: the compiler stops when an interface makes covariant a parameter whose type has the type variable of the method**

```dart
class Base {
  void add<T>(T first, List<T> rest) => print('$first $rest');
}

abstract class Loose {
  void add<T>(T first, covariant Object? rest);
}

class Both extends Base implements Loose {}

void main() {
  final Loose both = Both();
  both.add<int>(1, [2]);
  try {
    both.add<int>(1, 'text');
  } on TypeError {
    print('TypeError');
  }
}
```

- **Expected:** `1 [2]` and `TypeError`, as `dart run` and `dart compile js`, 3.6.2 and 3.14.5, print.
- **Actual:** dartdevc 3.6.2 and 3.14.5 end with "Unsupported operation: Type parameter StructuralParameterType(T%) was not found in the unbound parameters []".
- **Notes:** with `List<int> rest` in `Base` the program compiles and is right. `_emitCovarianceCheckStub` (`pkg/dev_compiler/lib/src/kernel/compiler.dart`) takes the types to check from `computeThisFunctionType`, which has type variables of its own, and does not put those of the method that it writes in their place.
- *Origem:* `corpus/js/1302_covariance_over_an_implementation_of_the_sdk`, `corpus/js/1312_type_arguments_in_a_covariance_check`, 02/01/2027.

### UP222

**dartdevc: the method of a mixin does not check the argument that the superclass takes as `covariant`**

```dart
class Base {
  void put(covariant Object? x) => print('Base $x');
}

mixin Narrow {
  void put(int x) => print('Narrow $x');
}

class Both extends Base with Narrow {}

void main() {
  final Base base = Both();
  try {
    base.put('text');
  } on TypeError {
    print('TypeError');
  }
}
```

- **Expected:** `TypeError`, as `dart run` and `dart compile js`, 3.6.2 and 3.14.5, print: the parameter of `put` is covariant in `Both`, because it is in `Base` (language specification, "Covariant Parameters").
- **Actual:** the program compiled by dartdevc 3.6.2 and 3.14.5 prints `Narrow text`: an `int` holds a text.
- **Notes:** the same when another mixin reaches the method with `super.put(x)`. The class of the application gets a `put` that checks the argument, and `dart.applyMixin` then copies the one of `Narrow` over it. `dart analyze` refuses the mixin (UP78).
- *Origem:* `corpus/js/1309_super_and_a_mixin_that_narrows_a_parameter`, `corpus/js/1313_the_keyword_covariant_of_another_supertype`, 02/01/2027.

### UP223

**dartdevc: `o == null` throws when only an interface makes the operand of the inherited `==` covariant**

```dart
abstract class Loose {
  @override
  bool operator ==(covariant Loose other);
}

class Both implements Loose {}

void main() {
  final List<Both?> values = [Both(), null];
  print(values[0] == values[1]);
}
```

- **Expected:** `false`, as `dart run` and `dart compile js`, 3.6.2 and 3.14.5, print: `==` is not called with `null` (language specification, "Equality").
- **Actual:** the program compiled by dartdevc 3.6.2 and 3.14.5 throws `TypeError: null: type 'Null' is not a subtype of type 'Object'`.
- **Notes:** the class gets an `_equals(other)` that checks the argument and calls the one of the superclass (`_emitCovarianceCheckStub`, `pkg/dev_compiler/lib/src/kernel/compiler.dart`). It does not have the test of `null` that `_emitArgumentInitializers` puts in an `operator ==` that is written.
- *Origem:* `corpus/js/1302_covariance_over_an_implementation_of_the_sdk`, 02/01/2027.

### UP224

**dartdevc: a method taken with `super` has the type of the method of the class of the object**

```dart
class Base {
  String read(String x) => 'Base $x';
}

class Child extends Base {
  @override
  String read(Object? x) => 'Child $x';

  dynamic get above => super.read;
}

void main() {
  final dynamic f = Child().above;
  print(f is String Function(Object?));
  try {
    print(f(1));
  } on TypeError {
    print('TypeError');
  }
}
```

- **Expected:** `false` and `TypeError`, as `dart run` and `dart compile js`, 3.6.2 and 3.14.5, print: the function is the one of `Base`, which takes a `String`.
- **Actual:** the program compiled by dartdevc 3.6.2 and 3.14.5 prints `true` and `Base 1`: the method of `Base` runs with an `int` in a `String`.
- **Notes:** `superTearoff` (`ddc_runtime/operations.dart`) takes the function from the superclass and its type from the object (`context[property]`, `getMethodType(context, property)`).
- *Origem:* `corpus/js/1323_the_type_of_a_detached_method`, 02/01/2027.

### UP225

**dartdevc: `noSuchMethod` receives type arguments that the call does not have**

```dart
class Generic {
  void each<T extends num>(int x) {}

  @override
  dynamic noSuchMethod(Invocation i) => i.typeArguments;
}

void main() {
  final dynamic g = Generic();
  print(g.each(1, 2));
  print(g.each<int>(1, 2));
}
```

- **Expected:** `[]` and `[int]`, as `dart run` and `dart compile js`, 3.6.2 and 3.14.5, print.
- **Actual:** the program compiled by dartdevc 3.6.2 and 3.14.5 prints `[num]` in the first line.
- **Notes:** `callMethod` (`ddc_runtime/operations.dart`) takes the default type arguments of the method before it looks at the arguments, and `_checkAndCall` then gives them to the `Invocation`.
- *Origem:* `corpus/js/1323_the_type_of_a_detached_method`, 02/01/2027.

### UP226

**dartdevc: `o.g(1)` does not reach the function that the getter `call` of `g` gives, when its type is `dynamic` or `Function`**

```dart
class Greeter {
  dynamic get call => (String name) => 'hello $name';
}

class Holder {
  final Greeter greeter = Greeter();
}

void main() {
  print(Holder().greeter('you'));
}
```

- **Expected:** `hello you`, as `dart run` and `dart compile js`, 3.6.2 and 3.14.5, print, or an error of compilation.
- **Actual:** the program compiled by dartdevc 3.6.2 and 3.14.5 throws `NoSuchMethodError: 'call'`, with the `Greeter` as the receiver: the call is written `dart.dcall(t.greeter, ['you'])`.
- **Notes:** with the type `String Function(String)` in the getter the program is right. `dart analyze` refuses the call (`invocation_of_non_function_expression`), and the front end refuses `greeter('you')` of a local variable ("Cannot invoke an instance of 'Greeter' because it declares 'call' to be something other than a method"), but not the same call through a member.
- *Origem:* `corpus/js/1318_value_called_through_getters_named_call`, 02/01/2027.

### UP227

**dartdevc 3.14.5: `super.m == m` is false when the class of the object applies a mixin**

```dart
class Base {
  void read() {}
}

class Child extends Base {
  bool get same => super.read == read;
}

mixin Other on Child {}

class Mixed extends Child with Other {}

void main() {
  print(Child().same);
  print(Mixed().same);
}
```

- **Expected:** `true` and `true`, as `dart run` and `dart compile js`, 3.6.2 and 3.14.5, and dartdevc 3.6.2 print: both are the `read` of `Base`, on the same object.
- **Actual:** the program compiled by dartdevc 3.14.5 prints `true` and `false`.
- **Notes:** the two functions compare the class that has the method (`_boundMethodTarget`), which `superTearoff` and the ordinary read compute each in its own way.
- *Origem:* `corpus/js/1323_the_type_of_a_detached_method`, 02/01/2027.

### UP228

**dartdevc: `super.add` in a mixin on `ListBase` jumps over the `add` of another mixin**

```dart
import 'dart:collection';

class Numbers extends ListBase<int> {
  final List<int> all = [0];
  @override
  int get length => all.length;
  @override
  set length(int n) => all.length = n;
  @override
  int operator [](int i) => all[i];
  @override
  void operator []=(int i, int v) => all[i] = v;
  @override
  void add(int v) => print('Numbers $v');
}

mixin Ints {
  void add(int v) => print('Ints $v');
}

mixin Lists on ListBase<int> {
  void lists() => super.add(1);
}

class Both extends Numbers with Ints, Lists {}

void main() {
  Both().lists();
  Both().add(2);
  final List<int> l = Both();
  l.add(3);
}
```

- **Expected:** `Ints 1`, `Ints 2` and `Ints 3`, as `dart run` and `dart compile js`, 3.6.2 and 3.14.5, print.
- **Actual:** the program compiled by dartdevc 3.6.2 prints `Numbers 1` in the first line. 3.14.5 is right.
- **Notes:** the call is `super[$add](1)`, the name of the members of the SDK, and the class made of `Numbers` and `Ints` has only `add`: the other name is given to `Both`, the last one.
- *Origem:* `corpus/js/1309_super_and_a_mixin_that_narrows_a_parameter`, `corpus/js/1313_the_keyword_covariant_of_another_supertype`, 02/01/2027.

### UP229

**Analyzer: a method inherited from a generic class, which only an interface makes covariant, stops or is refused**

```dart
class Base<E> {
  void add<T>(T first, E rest) => print('$first $rest');
}

abstract class Loose {
  void add<T>(T first, covariant Object? rest);
}

class Both extends Base<int> implements Loose {}

void main() => Both().add('a', 1);
```

- **Expected:** no error: the compilers of both versions accept the program, which prints `a 1`.
- **Actual:** `dart analyze` 3.6.2 ends with "Internal error: type 'ParameterMember' is not a subtype of type 'ParameterElementImpl' in type cast", in `InheritanceManager3._inheritCovariance`. 3.14.5 refuses `Both` with `invalid_implementation_override`: "'Both.add' ('void Function<T₀>(T, E)') isn't a valid concrete implementation of 'Loose.add'", a type that still has the variables of `Base`.
- **Notes:** without the `<T>` of the two methods, 3.6.2 still stops and 3.14.5 is right. With a `Base` that is not generic both are right.
- *Origem:* o programa mínimo do UP221, 02/01/2027.

### UP231

**CFE: the argument of an explicit extension application has no context before `?.` and in a write**

```dart
X cast<X>(Object? o) {
  print(X);
  return o as X;
}

extension E on int {
  int get half => this ~/ 2;
}

void main() {
  E(cast(4)).half;
  E(cast(4))?.half;
}
```

- **Expected:** `int` in both lines: `E(x)` is resolved as a call of a constructor with a parameter of the type `int` (language specification, "Extension Methods"). `dart run` and `dart compile js` of 3.14.5 print it, and `dart analyze` of 3.6.2 and 3.14.5 infers it.
- **Actual:** `dart run` and `dart compile js` of 3.6.2 print `int` and `dynamic`.
- **Notes:** the same with `?[i]`, with the writes `E(x).w = v`, `E(x)[i] = v`, `E(x).w += v` and `E(x).w++`, null-aware or not, and when the extension has written type arguments. So 3.6.2 accepts `E(same(q))?.half` with an `int? q` and `T same<T>(T v)`, which `dart analyze` 3.6.2 refuses.
- *Origem:* FE130, 02/01/2027.

### UP230

**CFE: a dynamic call of `hashCode` crashes the compiler**

```dart
void main() {
  dynamic o = 1;
  try {
    print(o.hashCode(1));
  } on NoSuchMethodError {
    print('NoSuchMethodError');
  }
}
```

- **Expected:** `NoSuchMethodError`: `hashCode` is a getter of `Object`, its value is an `int`, and an `int` has no method `call`. Or a compile-time error, as for `o.runtimeType()` ("'runtimeType' isn't a function or method and can't be invoked") and for `(o.hashCode)(1)` ("The method 'call' isn't defined for the type 'int'").
- **Actual:** the VM and `dart compile js` of 3.6.2 stop with "Crash when compiling … Null check operator used on a null value", and those of 3.14.5 with "Crash when compiling … Unsupported operation: Unexpected target kind ObjectAccessTarget(ObjectAccessTargetKind.dynamic,null)". `dart analyze` of both versions reports no issue.
- **Notes:** the receiver is `dynamic` and the name is a getter of `Object`, so the call goes to `_finishFieldGetterInvocation` (`pkg/front_end/lib/src/type_inference/inference_visitor_base.dart`), whose `switch` on the kind of the target has no case for `dynamic`: its comment says that a getter of `Object` with a function type would be needed to get there. dartforge compiles the program, which throws `NoSuchMethodError`.
- *Origem:* 01/01/2027, tabela da JS386.

### UP238

**dart2js: `runtimeType ==` forgets the values that `noSuchMethod` gives when another class has the member**

```dart
class A {
  @override
  dynamic noSuchMethod(Invocation i) => 'text';
}

class B {
  dynamic get missing => 1;
}

void main() {
  for (final dynamic o in [A(), B()]) {
    final Object? value = o.missing;
    print(value.runtimeType == int);
  }
}
```

- **Expected:** `false` and `true`, as the VM and `dart compile js -O0` of 3.6.2 and of 3.14.5 print.
- **Actual:** `true` and `true` with `-O1`, `-O2` and `-O4` of both versions. `value.runtimeType == String` is `false` for the text, and `value is String` is `true`.
- **Notes:** without the class `B` the answer is right. dartforge prints `false` and `true` at every level.
- *Origem:* 02/01/2027, tabela da JS386.

### UP233

**dart2js: `HashSet` and `HashMap` keep `0.0` for a `-0.0` added first, and `lookup` gives its argument**

```dart
import 'dart:collection';

String d(double x) => x.isNegative ? '-0.0' : '0.0';

void main() {
  print(d((HashSet<double>()..add(-0.0)).first));
  print(d((HashMap<double, int>()..[-0.0] = 1).keys.first));
  print(d((HashSet<double>.identity()..add(-0.0)).first));
  print(d(<double>{-0.0}.lookup(0.0)!));
}
```

- **Expected:** `-0.0` four times, as the VM 3.6.2 and 3.14.5 print: a set or map holds the element or key as it was added, and `lookup` gives "the element in the set that is equal to `object`" (`Set.lookup`).
- **Actual:** `dart compile js` 3.6.2 and 3.14.5 print `0.0` four times.
- **Notes:** `_HashSet` and `_HashMap` (`js_runtime/lib/collection_patch.dart`) keep no cells, and read the elements and keys back from the names of the properties, where `-0` is `"0"`. `lookup` of a number gives the argument. `LinkedHashSet` and `LinkedHashMap` keep the key in a cell and are right. dartdevc prints `0.0` too, for another reason (UP06).
- *Origem:* JS164, `corpus/js/1358_the_first_zero_stays_in_sets_and_maps`, 02/01/2027.

### UP234

**dart2js: iterating the `values` of a `HashMap` with a `NaN` key throws**

```dart
import 'dart:collection';

void main() {
  final m = HashMap<double, int>()..[double.nan] = 1;
  print(m.length);
  print(m.values.toList());
}
```

- **Expected:** `1` and `[1]`, as the VM and dartdevc 3.6.2 and 3.14.5 print.
- **Actual:** `dart compile js` 3.6.2 and 3.14.5 print `1`, then throw a `TypeError` (`null` is not an `int`).
- **Notes:** `values` looks each key up again, and a `NaN` is never found. 3.14.5 fixed it in `LinkedHashMap` (UP110), not in `HashMap`, with or without `equals` and `hashCode` of its own.
- *Origem:* JS382, `corpus/js/1359_nan_keys_of_a_set_or_map_with_its_own_equality`, 02/01/2027.

### UP235

**dartdevc: a set or map with its own equality keeps one `NaN`**

```dart
import 'dart:collection';

void main() {
  final s = LinkedHashSet<double>(equals: (a, b) => a == b, hashCode: (a) => 0)
    ..add(double.nan)
    ..add(double.nan);
  final m = LinkedHashMap<double, int>(equals: (a, b) => a == b, hashCode: (a) => 0);
  m[double.nan] = 1;
  m[double.nan] = 2;
  print('${s.length} ${m.length} ${m.values.toList()}');
}
```

- **Expected:** `2 2 [1, 2]`, as the VM 3.6.2 and 3.14.5 and `dart compile js` 3.14.5 print: `NaN == NaN` is false, so each `NaN` added is an element or key of its own.
- **Actual:** dartdevc 3.6.2 and 3.14.5 print `1 1 [2]`.
- **Notes:** `CustomHashMap` and `CustomHashSet` keep each `NaN` in the bucket, then use it as the key of a JavaScript `Map` or `Set`, where all the `NaN` are one key (`SameValueZero`), as with `-0.0` (UP217).
- *Origem:* JS382, `corpus/js/1359_nan_keys_of_a_set_or_map_with_its_own_equality`, 02/01/2027.

### UP239

**dart2js and dartdevc: a `mixin class` takes its `noSuchMethod` forwarders to the class that applies it**

```dart
class Put {
  String put() => 'Put';
}

mixin class Over implements Put {
  @override
  Object? noSuchMethod(Invocation i) => 'nothing';
}

class A extends Put with Over {}

void main() {
  for (final Put p in [A(), Over()]) {
    print(p.put());
  }
}
```

- **Expected:** `Put` and `nothing`, as the VM of 3.6.2 and of 3.14.5 prints. The mixin of `Over` has only the members that `Over` declares, so `put` of `A` is that of `Put`.
- **Actual:** `nothing` and `nothing` with dartdevc and with `dart compile js -O1` and `-O2` of both versions. With `mixin Over` and no instance of it, all print `Put`.
- **Notes:** the front end writes a forwarder `put` in the class `Over`. The VM leaves it out when it copies the members of the mixin (`procedure.isNoSuchMethodForwarder` in `pkg/vm/lib/modular/transformations/mixin_full_resolution.dart`), and so does the member table of dart2js (`includeNoSuchMethodForwarders: false` in `pkg/compiler/lib/src/kernel/env.dart`). But the code that both web compilers write copies every property of the prototype of `Over` at run time. In dart2js the forwarder is there only when the program can call it on an `Over`; in dartdevc it always is. dartforge prints `Put` and `nothing`.
- *Origem:* 02/01/2027, tabela da JS389.

### UP240

**analyzer: what a `mixin class` leaves to its `noSuchMethod` counts as implemented where the mixin is applied**

```dart
class Put {
  String put(int x) => 'Put $x';
}

mixin class Over implements Put {
  @override
  Object? noSuchMethod(Invocation i) => 'nothing';
}

class Wide extends Put {
  @override
  String put(num x) => 'Wide $x';
}

class A extends Wide with Over {}

class B extends Object with Over {
  String above() => super.put(1);
}

void main() {
  print(A().put(1.5));
}
```

- **Expected:** no error for `A`, whose `put` is that of `Wide`, and an error for `super.put(1)`: the superclass of `B`, `Object with Over`, has no concrete `put`. It is what the front end of the VM and of dart2js does ("Superclass has no method named 'put'"); without `B` the program prints `Wide 1.5`.
- **Actual:** `dart analyze` of 3.6.2 and of 3.14.5 reports for `A` "'Put.put' ('String Function(int)') isn't a valid concrete implementation of 'Wide.put' ('String Function(num)')", and nothing for `B`.
- **Notes:** `_getInterfaceClass` (`pkg/analyzer/lib/src/dart/element/inheritance_manager3.dart`) adds the forwarders of a class to its `implemented` map, and `_addMixinMembers` takes that map whole for an application. The forwarders are listed in `noSuchMethodForwarders`, which it does not look at.
- *Origem:* 02/01/2027, tabela da JS389.

### UP249

**dartdevc: two equal instantiations of a generic function have different hash codes**

```dart
T id<T>(T x) => x;

void main() {
  final int Function(int) a = id, b = id;
  print(a == b);
  print(a.hashCode == b.hashCode);
  print({a, b}.length);
}
```

- **Expected:** `true`, `true` and `1`, as the VM and `dart compile js` 3.6.2 and 3.14.5 print: equal objects have the same `hashCode`.
- **Actual:** dartdevc 3.6.2 and 3.14.5 print `true`, `false` and `2`. The same with an instantiated tear-off of a method (`c.m`) and of a local function.
- **Notes:** `JSFunction.==` (`_internal/js_dev_runtime/private/interceptors.dart`) compares the original function and the type arguments of the instantiation (`_originalFn`, `_typeArgs`), but `JSFunction.hashCode` gives the `identityHashCode` of each instantiation.
- *Origem:* JS343, `corpus/js/1390_equal_instantiations_of_a_generic_function`, 02/01/2027.

### UP253

**analyzer: the upper bound of two lists nested 100 deep is `Object?`**

```dart
typedef I0 = List<int>;
typedef I1 = List<I0>;
// ... I2 to I98, each a list of the one before
typedef I99 = List<I98>;
typedef D0 = List<double>;
// ... D1 to D99 in the same way
typedef N0 = List<num>;
// ... N1 to N99 in the same way

N99 f(bool b, I99 x, D99 y) {
  var z = b ? x : y;
  return z;
}

void main() {
  print(f(true, [], []).length);
}
```

- **Expected:** no issue, as `dart analyze` 3.6.2 reports: the upper bound of `I99` and `D99` is the list type of the same nesting over `num`, which is `N99`. `dart run` 3.6.2 and 3.14.5 print `0`.
- **Actual:** `dart analyze` 3.14.5 reports "A value of type 'Object?' can't be returned from the function 'f' because it has a return type of 'N99'" (`return_of_invalid_type`). With 99 levels (`I98`, `D98`, `N98`) it reports nothing.
- **Notes:** the upper bound stops at a fixed nesting and answers `Object?` beyond it.
- *Origem:* FE111 (limites de profundidade), 02/01/2027; o dartforge recusava o mesmo programa a partir de 257 níveis e passa a aceitá-lo em qualquer profundidade (`cli/tests/analyze_long_chains.rs`).

### UP260

**CFE: the assignment to an extension setter, used as a value, evaluates the right side first**

```dart
T v<T>(String s, T x) {
  print(s);
  return x;
}

class C {}

extension E on C {
  set s(int x) => print('s=$x');
}

extension type W(C c) {
  set s(int x) => print('w=$x');
}

void main() {
  final c = C();
  v('a', c).s = v('b', 1);
  print(v('a', c).s = v('b', 2));
  print(W(v('a', c)).s = v('b', 3));
}
```

- **Expected:** `a` and then `b` in each assignment: the receiver is evaluated before the right side.
- **Actual:** the VM, `dart compile exe` and dart2js, 3.6.2 and 3.14.5, print `a`, `b` for the first assignment, a statement, and `b`, `a` for the other two, whose value is used.
- **Notes:** An instance setter, `[]=` of the extension, `v?.s = x`, `v..s = x` and `E(v).s = x` have the right order.
- *Origem:* matriz de ordem de avaliação, 02/01/2027.

### UP262

**dart2js: a write of a `finally` is lost after a `break` through two `try` statements**

```dart
String b = '';

void f() {
  for (var k = 0, h = () => k; k < 3; k++) {
    block:
    {
      try {
        try {
          b += 't';
          if (k == 1) break block;
        } finally {}
      } finally {
        b += 'G';
      }
      b += 'z';
    }
    b += 'x';
  }
}

void main() {
  f();
  print(b);
}
```

- **Expected:** `tGzxtGxtGzx`, as in the VM and in dart2js at `-O0`.
- **Actual:** dart2js 3.6.2 and 3.14.5, from `-O1` to `-O4`, print `tGzxtxtGzx`: the `G` of the second turn is lost.
- **Notes:** The JavaScript keeps the value of `b` as it was at the `break`, and uses it after the block, where the `finally` has written another one. The program is right without the closure in the `for`, and with `continue` or `return` in the place of the `break`. Where the `finally` of an `async` function of this shape has an `await`, the text of a `StringBuffer` can become `Instance of '_Future<Null>'`.
- *Origem:* matriz de fluxo de controle, 02/01/2027.

### UP255

**dartdevc: a default map or set keeps one NaN**

```dart
void main() {
  final m = <double, int>{};
  m[double.nan] = 1;
  m[double.nan] = 2;
  m[1.5] = 3;
  final s = <double>{}..add(double.nan)..add(double.nan);
  print('${m.length} ${Map.of(m).length} ${s.length} ${s.toSet().length}');
}
```

- **Expected:** `3 3 2 2`, as the VM 3.6.2 and 3.14.5 and `dart compile js` 3.6.2 and 3.14.5 print: `NaN == NaN` is false, so each NaN is a key of its own.
- **Actual:** dartdevc 3.6.2 and 3.14.5 print `2 2 1 1`. The same with keys of type `num`, `Object` and `dynamic`, with `LinkedHashMap`, `HashMap`, `LinkedHashSet` and `HashSet`.
- **Notes:** `LinkedMap`, `LinkedSet`, `IdentityMap` and `IdentitySet` (`_internal/js_dev_runtime/private/linked_hash_map.dart`, `linked_hash_set.dart`, `identity_hash_map.dart`) keep a number key directly in a JavaScript `Map` or `Set`, which compares with `SameValueZero`: every NaN is one key. UP235 is the same with an equality of its own.
- *Origem:* JS401, `corpus/js/1409_nan_keys_of_the_default_maps_and_sets`, 02/01/2027.

### UP256

**VM: the entries of a LinkedHashMap with a NaN key throw**

```dart
void main() {
  final m = <double, int>{};
  m[double.nan] = 1;
  print(m.length);
  print(m.entries.toList());
}
```

- **Expected:** `1` and `[MapEntry(NaN: 1)]`, as the VM 3.14.5 prints; `m.forEach` gives that entry in 3.6.2 too.
- **Actual:** the VM 3.6.2 prints `1` and throws "type 'Null' is not a subtype of type 'int' in type cast".
- **Notes:** in 3.6.2 `entries` is that of `MapBase`, `keys.map((key) => MapEntry(key, this[key] as V))`, and `this[NaN]` is `null`. Fixed in 3.14.5.
- *Origem:* JS401, 02/01/2027; o dartforge segue o 3.6.2 em `entries` e não usa `entries` no espalhamento `{...m}`.

### UP192

**dart2js: `List.generate` with an `async` closure stores the values and not the futures**

```dart
Future<void> main() async {
  final List<Future<int>> all = List.generate(2, (i) async => i + 1);
  final Object first = all.first;
  print(first is Future<int>);
  print(await Future.wait(all));
}
```

- **Expected:** `true` and `[1, 2]`, as the VM of 3.6.2 and 3.14.5 prints.
- **Actual:** dart2js of 3.6.2 and 3.14.5 prints `false`, and `Future.wait` stops with `TypeError: future.then$1$2$onError is not a function`. A closure `(i) async { return i; }` gives `false` too.
- **Notes:** `ListFactorySpecializer.transformListGenerateFactory` (`pkg/compiler/lib/src/kernel/transformations/modular/list_factory_specializer.dart:75` in 3.14.5) replaces the call by a loop that stores the value of the body. `suitableFunctionExpression` (`:272`) looks at the parameters and the body, and not at `asyncMarker`. A closure kept in a variable is right.
- *Origem:* JS274, 01/01/2027.

### UP266

**dartdevc 3.6.2: `super.m == m` is true when an interface makes the parameter of the inherited method covariant**

```dart
class Base<T> {
  String put(T a) => '$a';
  String plain(num a) => '$a';
}

abstract class Loose<T> {
  String put(covariant T a);
  String plain(T a);
}

class Both extends Base<num> implements Loose<num> {
  bool get same => super.put == put;
  bool get samePlain => super.plain == plain;
}

void main() {
  print(Both().same);
  print(Both().samePlain);
}
```

- **Expected:** `false` and `false`, as `dart run` and dart2js 3.6.2 and 3.14.5 print: the class has a method of its own, which checks the argument, over the inherited one.
- **Actual:** dartdevc 3.6.2 prints `true` and `false`. dartdevc 3.14.5 is right.
- *Origem:* `corpus/js/1352_a_class_adds_a_reason_to_check`, 02/01/2027.

### UP267

**dartdevc: the method of a mixin does not check its type argument against the bound that the interface makes covariant**

```dart
class Base {
  String make<S extends num>() => 'Base $S';
}

mixin Mixed {
  String make<S extends num>() => 'Mixed $S';
}

abstract class Loose<T> {
  String make<S extends T>();
}

class Over extends Base implements Loose<num> {}

class Both extends Over with Mixed {}

class Direct = Object with Mixed implements Loose<num>;

void main() {
  for (final Loose<Object?> o in [Over(), Direct(), Both()]) {
    try {
      print(o.make<String>());
    } on TypeError {
      print('TypeError');
    }
  }
}
```

- **Expected:** `TypeError` three times, as dart2js 3.6.2 and 3.14.5 and the VM 3.14.5 print.
- **Actual:** dartdevc 3.6.2 prints `Base String`, `Mixed String` and `Mixed String`; dartdevc 3.14.5 prints `TypeError`, `TypeError` and `Mixed String`. The VM 3.6.2 prints `Base String` and then `TypeError` twice.
- **Notes:** the same family as UP222, with the bound in the place of the type of the parameter.
- *Origem:* `corpus/js/1353_a_bound_that_only_the_interface_makes_covariant`, 02/01/2027.

### UP263

**dartdevc: a constant set or map runs `removeWhere`, `update` and others instead of throwing**

```dart
void main() {
  const {1, 2}.removeWhere((e) => false);
  const {1, 2}.removeAll([]);
  const {'a': 1}.updateAll((k, v) => v);
  const {'a': 1}.update('b', (v) => v, ifAbsent: () => 0);
}
```

- **Expected:** each statement throws `UnsupportedError` before it calls a function, as on the VM and in dart2js.
- **Actual:** dartdevc 3.6.2 and 3.14.5 run the first two without an error, because nothing changes; `updateAll` and `update` call the function and throw only when they store the value. `update` of an absent key without `ifAbsent` throws `ArgumentError`.
- **Notes:** `ImmutableSet` and `ImmutableMap` (`js_dev_runtime/private/linked_hash_set.dart` and `linked_hash_map.dart`) do not override `removeAll`, `retainAll`, `removeWhere` and `retainWhere`, nor `update`, `updateAll` and `removeWhere`.
- *Origem:* matriz da biblioteca principal (JS405), 02/01/2027.

### UP271

**dartdevc: `first =` and `last =` of an empty list throw the error of an index**

```dart
void main() {
  try {
    <int>[].first = 1;
  } on StateError catch (e) {
    print(e);
  }
}
```

- **Expected:** `Bad state: No element`, as on the VM and in dart2js, and as the getter does.
- **Actual:** dartdevc 3.6.2 and 3.14.5 throw an `IndexError`, a `RangeError`, which the handler does not take.
- **Notes:** `set first` and `set last` of `js_dev_runtime/private/js_array.dart` throw `IndexError.withLength`.
- *Origem:* matriz da biblioteca principal (JS406), 02/01/2027.

## Como repetir

- **VM:** `dart run main.dart`. O UP01 precisa de limite de memória e de tempo:
  sem isso ele esgota a memória da máquina.
- **dart2js:** `dart compile js -O2 -o main.js main.dart` e o Node, com
  `globalThis.self = globalThis` antes de carregar o arquivo.
- **dartdevc:** o `dart_sdk.js` de cada versão sai do `ddc_platform.dill` dela
  (`scripts/generate-dart-sdk.ps1`). O programa é compilado com
  `dart <sdk>/bin/snapshots/dartdevc.dart.snapshot --modules=es6 -o main.mjs main.dart`.

## A confirmar

Vistos, mas sem programa mínimo repetido nas duas versões. Não abrir *issue*
antes disso.

- **CFE 3.13.4, recurso experimental `augment`:** quebra com
  `LateInitializationError` em `augmentation` de campo, e com
  `SimpleIdentifier is not NominalParameters?` em `augment extension` sem o `on`
  (`docs/AUGMENTATIONS.md`).
- **CFE 3.6.2, `class_augmentation_test.dart`:** o compilador quebra (código 252)
  num arquivo da suíte oficial que usa macros. As macros foram abandonadas, então
  talvez não interesse.
- **Analisador sintático, `is T?` e `as T?`:** `_ when n is int? => 1`,
  `if (c) n as int? else 2` e `n as int? == 1` são recusados no 3.6.2 e no 3.14.5
  pela VM e pelo `dart analyze`. A lista de símbolos de `computeTypeAfterIsOrAs`
  (`parser_impl.dart`) não tem `=>`, `else` nem `==`. Falta conferir a gramática.
- **Parâmetros nomeados `toString` e `constructor` no dartdevc:** a mesma causa do
  UP15 pode atingir esses nomes; o programa mínimo só cobre `hasOwnProperty`.

### UP241

**analyzer 3.14.5: a write through `super` of a setter that an interface makes `covariant` ends the analysis**

```dart
class Plain {
  set size(int v) {}
}

abstract class Wide {
  set size(covariant num v);
}

abstract class Of extends Plain implements Wide {}

class D extends Of {
  @override
  set size(int v) => super.size = v + 1;
}

void main() => D().size = 1;
```

- **Expected:** no issue, as with `dart analyze` 3.6.2. The program runs on both SDKs.
- **Actual:** `dart analyze` 3.14.5 ends with exit code 4 and *Internal error: Null check operator used on a null value*.
- **Notes:** the error is in `PropertyAccessorElementImpl.variable` (`analyzer/lib/src/dart/element/element.dart`), read by the index of the file (`_IndexContributor.recordRelationOffset`): the setter that the analyzer makes for the interface of `Of` has no variable.
- *Origem:* FE162, 02/01/2027.

### UP242

**analyzer 3.6.2: the type of a value written through `super` to a setter that an interface makes `covariant` is not checked**

```dart
class Box {
  int size = 0;
}

abstract class Wide {
  set size(covariant num v);
}

mixin AddsWide implements Wide {}

class Above extends Box with AddsWide {}

class Under extends Above {
  void write(String v) => super.size = v;
}

void main() {}
```

- **Expected:** an error at `super.size = v`: no type of the setter takes a `String`. The VM and dart2js refuse the program, on both SDKs.
- **Actual:** `dart analyze` 3.6.2: `No issues found!`. 3.14.5 ends with the internal error of UP241 before it gives a result.
- *Origem:* FE166, 02/01/2027.

### UP248

**dartdevc 3.14.5: `super.toString == toString` is true in a class with its own `toString`**

```dart
class Base {
  String read() => 'Base';
}

class Child extends Base {
  @override
  String read() => 'Child';
  @override
  String toString() => 'child';
  bool get same => super.toString == toString;
  bool get sameRead => super.read == read;
}

enum Level {
  low;

  @override
  String toString() => 'level';
  bool get same => super.toString == toString;
}

void main() {
  print([Child().same, Child().sameRead]);
  print(Level.low.same);
}
```

- **Expected:** `[false, false]` and `false`, as `dart run` and `dart compile js`, 3.6.2 and 3.14.5, and dartdevc 3.6.2 print: the two functions run different methods.
- **Actual:** the program compiled by dartdevc 3.14.5 prints `[true, false]` and `true`.
- **Notes:** only `toString`; another method has the right answer. UP227 is the opposite error, in the same comparison.
- *Origem:* `corpus/js/1176_the_function_of_a_member`, 02/01/2027.

### UP164

**VM: microtasks scheduled by the callback of a `Finalizer` wait for the next event**

```dart
import 'dart:async';
import 'dart:isolate';
import 'dart:typed_data';

final clock = Stopwatch()..start();
final finalizer = Finalizer<int>((_) {
  final at = clock.elapsedMilliseconds;
  scheduleMicrotask(() {
    print('the microtask waited for the timer: ${clock.elapsedMilliseconds - at > 500}');
  });
});

@pragma('vm:never-inline')
void attach() => finalizer.attach(Object(), 1);

void main() {
  attach();
  final keep = RawReceivePort((_) {});
  Timer(const Duration(milliseconds: 10), () {
    for (var i = 0; i < 200; i++) {
      Uint8List(1024 * 1024);
    }
    Timer(const Duration(milliseconds: 1000), keep.close);
  });
}
```

- **Expected:** `false`. The callback is an event, and the microtasks that it schedules run when it ends, before the event loop takes the next event.
- **Actual:** 3.6.2 and 3.14.5 print `true`: the microtask runs about a second later, after the callback of the timer. By the source, an isolate that receives nothing more never runs it.
- **Notes:** `IsolateMessageHandler::HandleMessage` (`runtime/vm/isolate.cc`) calls `_handleFinalizerMessage`, and nothing runs the microtasks after it. For an ordinary message `_RawReceivePort._handleMessage` calls `_runPendingImmediateCallback`, and `_Timer._runTimers` does the same after each timer; `_FinalizerImpl._handleFinalizerMessage` (`sdk/lib/_internal/vm/lib/finalizer_patch.dart`) does not.
- *Origem:* leitura da N312, 01/01/2027. O nosso executável imprime `false`.

### UP137

**VM: on Linux, a program that watches a path that does not exist never ends**

```dart
import 'dart:io';

void main() {
  Directory('/does/not/exist').watch().listen(
    (_) {},
    onError: (e) => print('error: $e'),
    onDone: () => print('done'),
  );
}
```

- **Expected:** the error, `done`, and the end of the program, as in 3.6.2.
- **Actual:** 3.14.5 prints both lines and the process stays alive, with `dart run` on Linux x64.
- **Notes:** `_MultiplexingFileSystemWatcher._startWatching` (`sdk/lib/_internal/vm/bin/file_patch.dart`) starts the inotify watcher before it watches the path. When `_watchPath` throws, no `_WatchedPath` was created, so nobody calls `_stopWatcher` and its subscription keeps the isolate alive. Watching a path that exists and cancelling ends the program, because that stops the watcher. macOS accepts a path that does not exist.
- *Origem:* 01/01/2027, `corpus/native/34` com a biblioteca do 3.14.5, no Linux.

### UP245

**VM: the way to an object that a message refuses names a wrong field (fixed in 3.14.5)**

```dart
import 'dart:isolate';

class Box<T> {
  Box(this.held);
  final T held;
}

class Two {
  Two(this.first);
  final Object first;
}

class More extends Two {
  More(super.first, this.second);
  final Object second;
}

void main() {
  final port = RawReceivePort()..close();
  final closed = RawReceivePort()..close();
  for (final message in [Box<Object>(closed), More(closed, 1)]) {
    try {
      port.sendPort.send(message);
    } catch (e) {
      print(e);
    }
  }
}
```

- **Expected:** `<- held in Instance of 'Box<Object>'` and `<- first in Instance of 'More'`.
- **Actual:** 3.6.2 prints `<- Instance of 'Box<Object>'` and `<- second in Instance of 'More'`; 3.14.5 prints what is expected.
- **Notes:** the names of the fields are looked up without those of the superclass and without the position of the type arguments (`runtime/vm/object_graph_copy.cc`, `CollectPath`).
- *Origem:* leitura da N272, 02/01/2027. O nosso executável imprime o esperado.

### UP246

**VM: the way in the error of `Isolate.ping` and `addOnExitListener` shows `null` in the place of a list**

```dart
import 'dart:isolate';

class K {}

void main() {
  final port = RawReceivePort()..close();
  try {
    Isolate.current.ping(port.sendPort, response: [K()]);
  } catch (e) {
    print(e);
  }
}
```

- **Expected:** `<- _List len:1 (from dart:core)` as the first line of the way, the array of the list that holds the object.
- **Actual:** `<- null (from dart:core)`, in 3.6.2 and in 3.14.5. When the object is in a map or a set, 3.6.2 writes no way at all.
- **Notes:** for a message that leaves the isolate group the walk also takes the canonical objects, and with them `null`, which is the separator of its own list of work (`RetainingPath::FindPath`, `runtime/vm/object_graph_copy.cc`).
- *Origem:* leitura da N272, 02/01/2027. O nosso executável escreve a linha da lista.

### UP247

**VM: `gcd` with the smallest integer never returns**

```dart
void main() {
  print((-0x8000000000000000).gcd(3));
}
```

- **Expected:** `1`.
- **Actual:** the program never ends, in 3.6.2 and in 3.14.5. It is the same with the two integers swapped.
- **Notes:** `gcd` gives `this.abs()` and `other.abs()` to `_binaryGcd`, which takes positive integers only, and the smallest integer is its own `abs()` (`sdk/lib/_internal/vm/lib/integers.dart`). Its magnitude is a power of two: the result is the lowest bit of the other integer, `y & -y`. `boxed_int.dart` of dart2wasm has the same text, which was read and not run.
- *Origem:* caça a defeitos no executável, 02/01/2027. O nosso tinha o mesmo defeito (N428). Caso: `corpus/native/1382`.

### UP210

**CFE: an `external` member of a generic extension with `@Native` stops the compiler**

```dart
import 'dart:ffi';
extension X<T extends Object> on T {
  @Native<Int32 Function(Handle)>(symbol: 'abs')
  external int f();
}
void main() {}
```

- **Expected:** the program compiles, as with an extension that is not generic.
- **Actual:** `Invalid argument(s): Type parameter StructuralParameter(T) is not indexed`, in `BinaryPrinter.visitStructuralParameterType` (`pkg/kernel/lib/binary/ast_to_binary.dart`), in 3.6.2 and in 3.14.5.
- *Origem:* matriz de `dart:ffi` da N404 e da N423, 02/01/2027.

### UP211

**CFE: an `external` variable with a nullable pointer as its native type stops the compiler**

```dart
import 'dart:ffi';
@Native<Pointer<Void>?>(symbol: 'environ')
external Pointer<Void>? a;
void main() {}
```

- **Expected:** an error at the annotation, or the program as in 3.6.2, which compiles it.
- **Actual:** in 3.14.5, `Crash when compiling: Invalid type InterfaceType(Pointer<Void>?)`, in `InvalidNativeTypeCfe.generateLoad` (`pkg/vm/lib/modular/transformations/ffi/native_type_cfe.dart`).
- *Origem:* matriz de `dart:ffi` da N404 e da N423, 02/01/2027.

### UP250

**CFE: an `external` variable of an extension is not found by its simple name**

```dart
extension X on String {
  external int a;
  int get own => a;
}
void main() {
  try { ''.own; } catch (e) { print(e.runtimeType); }
}
```

- **Expected:** `NoSuchMethodError`, from the getter without an implementation, as in 3.14.5; `this.a` in the same place gives it in 3.6.2 too.
- **Actual:** 3.6.2 refuses the program: `Undefined name 'a'`, and `Setter not found` for an assignment.
- *Origem:* matriz de `dart:ffi` da N404 e da N423, 02/01/2027.

### UP252

**dart2js: a dynamic write to a setter that overrides a field does not check the value**

```dart
class A {
  int a = 1;
}

class B extends A {
  int get a => 2;
  set a(int v) => print('set $v');
}

String write(dynamic o) {
  try {
    o.a = 'x';
    return 'written';
  } on TypeError {
    return 'TypeError';
  }
}

void main() {
  print(write(A()));
  print(write(B()));
}
```

- **Expected:** `TypeError` twice, as in the VM: the parameter of `B.a=` is an `int`.
- **Actual:** dart2js 3.6.2 and 3.14.5 at `-O1` and `-O2` print `TypeError`, `set x` and `written`: the setter runs with a `String` in its `int`.
- **Notes:** With only `B` in the program, or with a setter that overrides a setter, the write is checked. At `-O3` and `-O4` the implicit checks are off.
- *Origem:* matriz de membros reescritos, 02/01/2027.

### UP257

**VM: `int?` is not a subtype of `FutureOr<int>?` inside a type argument**

```dart
import 'dart:async';

bool test<T>(Object? o) => o is T;

void main() {
  print(test<List<FutureOr<int>?>>(<int?>[1]));
  print(test<Future<FutureOr<int>?>>(Future<int?>.value(1)));
  print(test<FutureOr<FutureOr<int>?>>(null));
}
```

- **Expected:** `true` three times, as in dart2js 3.6.2 and 3.14.5: `int?` is a subtype of `FutureOr<int>?`, because `int` and `Null` are.
- **Actual:** `dart run` and `dart compile exe` 3.6.2 print `false`, `false`, `true`; 3.14.5 prints `false` three times.
- **Notes:** `Class::IsSubtypeOf` (`runtime/vm/object.cc`) checks that `Null` is assignable to the type on the right, and then compares with the argument of `FutureOr` with the left side still nullable: `int?` and `int`. The third line has the cause of UP22: `NullIsAssignableTo` asks `UnwrapFutureOr()`, which goes through both `FutureOr` and loses the `?` of the inner one.
- *Origem:* matriz de valores e tipos, 02/01/2027.

### UP258

**dart2js: the `hashCode` of a frozen JavaScript array changes at each read**

```dart
import 'dart:js_interop';
@JS('Object.freeze')
external JSObject freeze(JSObject o);
void main() {
  final Object a = freeze(<JSAny?>[1.toJS].toJS);
  print(a.hashCode == a.hashCode);
  print({a}.contains(a));
  print({a: 1}[a]);
  final Object b = freeze(JSObject());
  print(b.hashCode == b.hashCode);
  print({b}.contains(b));
}
```

- **Expected:** `true`, `true`, `1`, `true`, `true`: the `hashCode` of an object does not change, as it does not for the frozen plain object.
- **Actual:** dart2js 3.6.2 and 3.14.5, from `-O1` to `-O4`, print `false`, `false`, `null`, `true`, `true`.
- **Notes:** `Primitives.objectHashCode` (`js_helper.dart`) keeps the random code in a property of the object. The write to a frozen object is ignored, and the next read makes another code.
- *Origem:* matriz de valores de JavaScript, 02/01/2027.

### UP259

**CFE and analyzer: a pattern whose type is a function that returns a record is refused without `final`**

```dart
(int, int) pair(int a) => (a, a);

void main() {
  final Object o = pair;
  if (o case final (int, int) Function(int) f) print(f(1));
  if (o case (int, int) Function(int) f) print(f(2));
}
```

- **Expected:** `(1, 1)` and `(2, 2)`: a variable pattern is an optional `final`, a type and a name.
- **Actual:** 3.6.2 and 3.14.5 accept the first `if` and refuse the second: `Expected to find ')'` at `Function`.
- **Notes:** `parsePrimaryPattern` (`parser_impl.dart`) takes the type that starts with `(` only when `isRecordType`, and the type here is a function type. `final` goes to `parseVariablePattern`, which takes any type.
- *Origem:* matriz de tipos em padrões da FE168, 02/01/2027.

### UP268

**dart2js and dartdevc: an argument that the method reached through `super` in a mixin does not have is left out**

```dart
class Box {
  void more(int v) => print('more $v');
}

abstract class Wide {
  void more(int v, [int? w]);
}

mixin Calls on Wide {
  void run() => super.more(1, 2);
}

abstract class Base extends Box implements Wide {}

class Child extends Base with Calls {
  @override
  void more(int v, [int? w]) {}
}

void main() => Child().run();
```

- **Expected:** a compile-time error at `with Calls`, as `dart analyze` gives (`mixin_application_concrete_super_invoked_member_type`), or the `NoSuchMethodError` that the VM throws.
- **Actual:** dart2js from `-O1` to `-O4` and dartdevc, of 3.6.2 and of 3.14.5, print `more 1`. With `void more(int v, int w)` in `Box` and `super.more(1)`, dart2js ends with "The compiler crashed when compiling this element", and dartdevc throws a `NoSuchMethodError`.
- **Notes:** the common front end has no check of the application; it checks the call in the mixin, against `Wide`. Case: `corpus/js/1420`.
- *Origem:* 02/01/2027, tabela da FE175.

### UP272

**analyzer: `super != x` in a mixin makes its application an error**

```dart
mixin Compares on Object {
  bool differs(Object other) => super != other;
}

class Point with Compares {}

void main() {
  final p = Point();
  print(p.differs(p));
  print(p.differs(1));
}
```

- **Expected:** no error; the VM and dart2js print `false` and `true`.
- **Actual:** `dart analyze` of 3.6.2 and of 3.14.5 reports at `Compares`, in the `with` clause, "The class doesn't have a concrete implementation of the super-invoked setter '!'" (`mixin_application_no_concrete_super_invoked_member`).
- **Notes:** `MixinSuperInvokedNamesCollector.visitBinaryOperatorInvocation` (`analyzer/lib/src/dart/ast/mixin_super_invoked_names.dart`) adds the lexeme of the operator, and `_checkForMixinSuperInvokedMembers` takes a name that ends in `=` as that of a setter. `super != x` calls `==`.
- *Origem:* 02/01/2027, tabela da FE175.

## Já relatados por outros

- **dart2js 3.6.2:** `List.unmodifiable(...)` inlinado num método `async` gera uma
  atribuição a uma variável nunca definida
  ([#63337](https://github.com/dart-lang/sdk/issues/63337), corrigido por
  [#59790](https://github.com/dart-lang/sdk/issues/59790)). Caso:
  `corpus/js/203_antigo_unmodifiable_async`.
- **SIMD na VM mais lento que o código escalar:**
  [#62618](https://github.com/dart-lang/sdk/issues/62618) e
  [#61087](https://github.com/dart-lang/sdk/issues/61087).
- **VM 3.6.2 e 3.14.5 (UP92):** um isolado pausado não responde a um `ping` com
  `Isolate.beforeNextEvent` enquanto ninguém o retoma. Pela documentação de
  `Isolate.pause`, a pausa só para os eventos da fila, e o `ping` é uma mensagem
  de controle. O teste oficial `tests/lib/isolate/ping_pause_test.dart` espera a
  resposta e está em `Skip` por causa da
  [#37787](https://github.com/dart-lang/sdk/issues/37787). O `kill` com a mesma
  prioridade, que é a padrão, tem o mesmo defeito: um isolado pausado só termina
  depois do `resume`. Casos: `corpus/native/536` e `corpus/native/1319`.
- **dartdevc 3.6.2 e 3.14.5 (UP133):** `await window.requestFileSystem(10)` lança
  um erro de tipo no Chrome, porque a classe `DOMFileSystem` não tem construtor
  global e o objeto fica sem a classe `FileSystem` do `dart:html`; o dart2js
  acerta. Relatado na [#44314](https://github.com/dart-lang/sdk/issues/44314), e
  a causa na [#53864](https://github.com/dart-lang/sdk/issues/53864), fechada
  sem conserto. Por isso os testes oficiais `tests/lib/html/fileapi_*` ficam de
  fora no dartdevc (`lib_dartdevc.status`).
