// `x is I` for interfaces whose rti test reads the type tag
// (`_isTestViaProperty`): the guard for any emission that reads the tag in
// place for a Dart object and keeps the rti call for everything else
// (`docs/JS-PRODUCAO-VELOCIDADE.md` §16.15). Each value below goes through
// one of the two paths: Dart objects (classes, mixins, `implements`,
// enums, records, closures and tear-offs, streams, futures, collections) and
// what is not a Dart object in JS (strings, numbers, bools, arrays, null,
// functions). The binding comparison of the generated views is reproduced
// with a tear-off, a closure, a stream and a record.
import 'dart:async';

abstract interface class Forma {
  double area();
}

class Quadrado implements Forma {
  final double lado;
  Quadrado(this.lado);
  @override
  double area() => lado * lado;
}

mixin Medida implements Forma {
  @override
  double area() => 1;
}

class ComMedida with Medida {}

class Chamavel {
  int call(int x) => x + 1;
}

enum Cor { azul, verde }

class MeuStream extends Stream<int> {
  @override
  StreamSubscription<int> listen(void Function(int)? onData,
          {Function? onError, void Function()? onDone, bool? cancelOnError}) =>
      Stream<int>.empty().listen(onData,
          onError: onError, onDone: onDone, cancelOnError: cancelOnError);

  @override
  bool operator ==(Object other) => other is MeuStream;

  @override
  int get hashCode => 7;
}

class Ponto {
  final int x;
  Ponto(this.x);
  int dobro() => x * 2;
}

int soma(int a, int b) => a + b;

String testa(Object? v) {
  final r = <String>[];
  if (v is Function) r.add('Function');
  if (v is Stream) r.add('Stream');
  if (v is Record) r.add('Record');
  if (v is Forma) r.add('Forma');
  if (v is Comparable) r.add('Comparable');
  if (v is Pattern) r.add('Pattern');
  if (v is Iterable) r.add('Iterable');
  if (v is Map) r.add('Map');
  if (v is Future) r.add('Future');
  if (v is Sink) r.add('Sink');
  if (v is Enum) r.add('Enum');
  if (v is Exception) r.add('Exception');
  if (v is Error) r.add('Error');
  if (v is Type) r.add('Type');
  if (v is Set<dynamic>) r.add('Set');
  if (v is Iterable<int>) r.add('Iterable<int>');
  if (v is Stream<String>) r.add('Stream<String>');
  return r.isEmpty ? '-' : r.join(' ');
}

// The comparison of `bindingUpdated` (ngx `looseIdentical`).
bool igualFrouxo(Object? a, Object? b) {
  if (identical(a, b)) return true;
  if (a is String && b is String) return a == b;
  if (a is num && b is num) return a == b || (a.isNaN && b.isNaN);
  if (a is Function || a is Stream || a is Record) return a == b;
  return false;
}

void main() {
  final p = Ponto(3);
  final controller = StreamController<int>();
  final valores = <String, Object?>{
    'null': null,
    'string': 'abc',
    'int': 1,
    'double': 1.5,
    'bool': true,
    'list': [1, 2],
    'list<String>': <String>['a'],
    'set': {1},
    'map': {'a': 1},
    'keys': {'a': 1}.keys,
    'quadrado': Quadrado(2),
    'mixin': ComMedida(),
    'chamavel': Chamavel(),
    'enum': Cor.verde,
    'record': (1, 'a'),
    'record nomeado': (x: 1),
    'closure': (int x) => x,
    'tear-off': p.dobro,
    'static tear-off': soma,
    'stream': Stream<int>.empty(),
    'meu stream': MeuStream(),
    'controller': controller,
    'controller.stream': controller.stream,
    'future': Future<int>.value(1),
    'exception': const FormatException('x'),
    'error': StateError('x'),
    'type': int,
    'datetime': DateTime(2020),
    'object': Object(),
  };
  for (final e in valores.entries) {
    print('${e.key}: ${testa(e.value)}');
  }

  // Bindings: a fresh tear-off is equal but not identical; a closure is
  // only equal to itself; streams use their `==`; records compare fields.
  final c = (int x) => x;
  print(igualFrouxo(p.dobro, p.dobro));
  print(igualFrouxo(p.dobro, Ponto(3).dobro));
  print(igualFrouxo(c, c));
  print(igualFrouxo(c, (int x) => x));
  print(igualFrouxo(soma, soma));
  print(igualFrouxo(MeuStream(), MeuStream()));
  print(igualFrouxo(Stream<int>.empty(), Stream<int>.empty()));
  print(igualFrouxo(controller.stream, controller.stream));
  print(igualFrouxo((1, 'a'), (1, 'a')));
  print(igualFrouxo((1, 'a'), (1, 'b')));
  print(igualFrouxo((x: [1]), (x: [1])));
  print(igualFrouxo(Ponto(1), Ponto(1)));
  print(igualFrouxo('a', 'a'));
  print(igualFrouxo(double.nan, double.nan));
  print(igualFrouxo(null, 'a'));
  print(igualFrouxo(Object(), p.dobro));
  controller.close();
}
