// A closure made in an instance member that uses type parameters of functions, its own or those
// of the member, holds the receiver only when it also reads it, or a type parameter of the class.
// The type arguments around it are no variable: without one, a message has the same closure.
import 'dart:isolate';
import 'dart:typed_data';

class Base {
  final Object mine;
  Base(this.mine);
  int get count => 1;
}

class H<T> extends Base {
  H(super.mine);
  Object value() => <S>(S x) => x;
  Object fixed() => <S>(int x) => x;
  Object bound() => <S extends num>(S x) => x.abs();
  Object bounds() => <S extends Comparable<S>, R extends List<S>>(R x) => x.length;
  Object ofClass() => <S extends T>(S x) => x;
  Object type() => <S>() => S;
  Object typeOfClass() => <S>() => (S, T);
  Object list() => <S>(S x) => [x];
  Object test() => <S>(Object x) => x is S;
  Object cast() => <S>(Object x) => x as List<S>;
  Object local() {
    S id<S>(S x) => x;
    return id;
  }

  Object nested() => <S>(S x) => () => <S>[x];
  Object nestedReads() => <S>(S x) => () => [x, count];
  Object optional() => <S>([List<S> x = const []]) => x;
  Object named() => <S>({S? x}) => x;
  Object later() => <S>(S x) async => <S>{x};
  Object some() => <S>(S x) sync* {
        yield <S>[x];
      };
  Object ofMember<S>() => () => S;
  Object listOfMember<S>(S x) => () => <S>[x];
  Object both<S>() => <R>() => (S, R);
  Object bothReads<S>() => <R>() => (S, R, count);
  Object bothClass<S>() => <R>() => <(S, R, T)>[];
  Object instantiated<S>() {
    S? id(S? x) => x;
    return id;
  }

  Object catches() => <S extends Object>(Object x) {
        try {
          throw x;
        } on S catch (e) {
          return 'on $e';
        } catch (e) {
          return 'other $e';
        }
      };
  Object pattern() => <S>(Object x) => switch (x) { S _ => 'yes', _ => 'no' };
  Object function() => <S>() => (S x) => x;
  Object dead() => <S>(S x) => x is T ? 1 : 2;
}

class Plain extends Base {
  Plain(super.mine);
  Object value() => <S>(S x) => x;
  Object type() => <S>() => S;
  Object ofMember<S>() => () => S;
}

extension X on Base {
  Object ext() => <S>(S x) => [x];
}

extension type E(Object o) {
  Object et() => <S>(S x) => [x];
}

Object typeOf<S>() => () => S;
Object generic<S>() => <R>() => (S, R);
Object later<S>() => () async => <S>[];
Object holds<S>(S x) => () => <S>[x];
Object same<S>() => () => <S>[];

Future<Object?> shown(Object? made) async => switch (made) {
      T Function<T>(T) f => [f(1), f<Object>('a')],
      int Function<T>(int) f => f<String>(1),
      Type Function<T>() f => [f<int>(), f<List<String>>()],
      List<T> Function<T>(T) f => [f(1).runtimeType, f<Object>('a').runtimeType],
      bool Function<T>(Object) f => [f<int>(1), f<String>(1)],
      List<T> Function<T>([List<T>]) f => f<int>(),
      T? Function<T>({T? x}) f => [f<int>(x: 1), f<String>()],
      Future<Set<T>> Function<T>(T) f => '${(await f(1)).runtimeType}',
      Iterable<List<T>> Function<T>(T) f => f(1).first.runtimeType,
      Object? Function() f => await shown(f()),
      List<Object?> _ => made.runtimeType,
      _ => made,
    };

Future<void> main() async {
  final port = RawReceivePort();
  final h = H<int>(port), plain = Plain(port);
  final all = <String, Object>{
    'value': h.value(),
    'fixed': h.fixed(),
    'bound': h.bound(),
    'bounds': h.bounds(),
    'ofClass': h.ofClass(),
    'type': h.type(),
    'typeOfClass': h.typeOfClass(),
    'list': h.list(),
    'test': h.test(),
    'cast': h.cast(),
    'local': h.local(),
    'nested': h.nested(),
    'nested, inside': (h.nested() as Object Function<S>(S))<int>(1),
    'nestedReads': h.nestedReads(),
    'optional': h.optional(),
    'named': h.named(),
    'later': h.later(),
    'some': h.some(),
    'ofMember': h.ofMember<int>(),
    'listOfMember': h.listOfMember<num>(1),
    'both': h.both<int>(),
    'bothReads': h.bothReads<int>(),
    'bothClass': h.bothClass<int>(),
    'instantiated': h.instantiated<int>(),
    'catches': h.catches(),
    'pattern': h.pattern(),
    'function': h.function(),
    'dead': h.dead(),
    'plain value': plain.value(),
    'plain type': plain.type(),
    'plain ofMember': plain.ofMember<String>(),
    'ext': h.ext(),
    'et': E(port).et(),
    'typeOf': typeOf<int>(),
    'generic': generic<int>(),
    'later, of a function': later<int>(),
    'holds': holds<int>(1),
    'same': same<List<int>>(),
  };
  for (final MapEntry(:key, :value) in all.entries) {
    final received = ReceivePort();
    try {
      received.sendPort.send(value);
    } on ArgumentError {
      print('$key: refused, ${await shown(value)}');
      received.close();
      continue;
    }
    final copy = await received.first;
    print('$key: ${identical(copy, value)}, ${await shown(value)} ${await shown(copy)}');
  }
  port.close();
  print('${identical(typeOf<int>(), typeOf<int>())} ${typeOf<int>() == typeOf<int>()}');

  // Numbers that the closure holds, whatever they are.
  const marks = [0x5C0BE50100000000, 0x5C0BE50000000000, 0x5C0BE50000000002, 7];
  for (final mark in marks) {
    final number = (ByteData(8)..setInt64(0, mark)).getFloat64(0);
    final closures = <Object Function()>[
      numbers(1, mark),
      numbers(mark, 1),
      withDouble(1, number),
      one(mark),
      oneDouble(number),
      listAnd([1], mark),
      typed<int>(1, mark),
    ];
    final received = ReceivePort();
    received.sendPort.send(closures);
    final copies = await received.first as List;
    print([
      for (var i = 0; i < closures.length; i++)
        (identical(copies[i], closures[i]), '${copies[i]()}' == '${closures[i]()}'),
    ]);
  }

  // By another isolate and back.
  final received = ReceivePort();
  final sent = [typeOf<Map<int, H<String>>>(), h.type(), h.both<H<num>>(), h.listOfMember<num>(1), same<H<bool>>()];
  await Isolate.spawn(back, (received.sendPort, sent));
  final answers = await received.take(2).toList();
  print(answers[0]);
  final list = answers[1] as List;
  print([for (var i = 0; i < sent.length; i++) identical(list[i], sent[i])]);
}

Future<void> back((SendPort, List<Object>) message) async {
  final (port, list) = message;
  port.send([for (final x in list) '${await shown(x)}']);
  port.send(list);
}

Object Function() numbers(int a, int b) => () => (a, b);
Object Function() withDouble(int a, double b) => () => (a, b);
Object Function() one(int a) => () => a;
Object Function() oneDouble(double a) => () => a;
Object Function() listAnd(List<int> a, int b) => () => (a, b);
Object Function() typed<T>(int a, int b) => () => (T, a, b);
