// A static call, a constructor or a literal whose arguments wait. No other line names the same member: the production text keeps only the static members that it cites.
import 'dart:collection';
import 'dart:typed_data';

import 'later.dart' deferred as later;
import 'shapes.dart' as shapes;

Future<T> wait<T>(T value) async => value;

class Own {
  final Object value;
  Own.named(this.value);
  factory Own.made(Object value) => Own.named('made $value');
  static String method(Object a, [Object? b]) => 'method $a $b';
  static String inTry(Object a) => 'inTry $a';
  static String inLoop(Object a) => 'inLoop $a';
  static String Function(Object) field = (x) => 'field $x';
  @override
  String toString() => 'Own($value)';
}

class Generic<T> {
  final T value;
  Generic.of(this.value);
  static List<S> twice<S>(S a) => [a, a];
  @override
  String toString() => 'Generic<$T>($value)';
}

enum Kind {
  one,
  two;

  static Kind pick(int i) => values[i];
}

mixin Mixed {
  static String shared(Object a) => 'shared $a';
}

extension Text on String {
  String joined(String other) => '$this+$other';
  static String made(Object a) => 'made $a';
}

extension type Id(int value) {
  Id.next(int value) : this(value + 1);
  static String label(int i) => 'id $i';
}

Future<void> own() async {
  print(Own.method(await wait(1)));
  print(Own.method(1, await wait(2)));
  print(Own.named(await wait(3)));
  print(Own.made(await wait(4)));
  print(Own.field(await wait(5)));
  print(Generic<num>.of(await wait(6)));
  print(Generic.twice(await wait('7')));
  print(Kind.pick(await wait(1)));
  print(Mixed.shared(await wait(8)));
  print(Text('a').joined(await wait('b')));
  print(Text(await wait('c')).joined(await wait('d')));
  print(Text.made(await wait(9)));
  print(Id.next(await wait(10)).value);
  print(Id.label(await wait(11)));
}

Future<void> sdk() async {
  print(int.parse(await wait('12')));
  print(double.tryParse(await wait('1.5')));
  print(num.parse(await wait('2.5')));
  print(List.filled(await wait(2), await wait('x')));
  print(List.generate(await wait(3), (i) => i * i));
  print(List.of(await wait([1, 2])));
  print(List<int>.unmodifiable(await wait([3])));
  print(Map.fromIterables(await wait([1]), await wait(['a'])));
  print(Map.fromEntries(await wait([const MapEntry(1, 2)])));
  print(SplayTreeMap.of(await wait({2: 'b', 1: 'a'})));
  print(LinkedHashSet.of(await wait([1, 1, 2])).length);
  print(HashSet.of(await wait([1])));
  print(Queue.of(await wait([1, 2])));
  print(String.fromCharCodes(await wait([65, 66])));
  print(String.fromCharCode(await wait(67)));
  print(Uint8List.fromList(await wait([1, 2])));
  print(Uint16List.sublistView(await wait(Uint8List(4))).length);
  print(DateTime.utc(await wait(2024), 2, await wait(3)));
  print(Duration(minutes: await wait(2)));
  print(Uri.https(await wait('a.b'), await wait('/c')));
  print(Uri.encodeComponent(await wait('a b')));
  print(BigInt.from(await wait(5)));
  print(RegExp(await wait('b+')).stringMatch('abbc'));
  print(Function.apply(Own.method, await wait([1])));
  print(Object.hash(1, await wait(2)) == Object.hash(await wait(1), 2));
  print(await Future.value(await wait(13)));
  print(StackTrace.fromString(await wait('trace')));
  print(ArgumentError.value(await wait(1), 'n').name);
  print(await Stream.fromIterable(await wait([1, 2])).toList());
  print(Symbol(await wait('s')) == const Symbol('s'));
}

Future<void> literals() async {
  print({await wait(1), 2});
  print({await wait('a'): 1, 'b': await wait(2)});
  print({1.5: await wait(1)});
  print({const Duration(seconds: 1): await wait(1)}.length);
  print([await wait(1), 2]);
  print({
    0,
    ...await wait([1, 2])
  });
  print({if (await wait(true)) 1: 2});
  print((await wait(1), b: await wait(2)));
  print('${await wait(1)} ${await wait(2)}');
}

Future<void> guarded() async {
  try {
    print(Own.inTry(await wait(1)));
    print({await wait(1), await wait(2)});
    print(Generic<int>.of(await wait(throw 'thrown')));
  } catch (e) {
    print(await wait(e));
  } finally {
    print(HashMap.of(await wait({1: 2})));
  }
  for (var i = 0; i < await wait(2); i++) {
    print(Own.inLoop(await wait(i)));
    print({i, await wait(i + 1)});
    print({i: await wait(i + 1)});
  }
  await for (final x in Stream.fromIterable(await wait([1, 2]))) {
    print(ListQueue.of(await wait([x])));
  }
}

Future<void> prefixed() async {
  print(shapes.Shape.method(await wait(1)));
  print(shapes.Shape.named(await wait(2)).side);
  print(shapes.Shape.made(await wait(3)).side);
  print(shapes.top(await wait(4)));
  print(shapes.getter(await wait(5)));
}

Future<void> loadedLater() async {
  try {
    print(later.Later.early(await wait(1)));
  } on Error {
    print('not loaded');
  }
  await later.loadLibrary();
  print(later.Later.method(await wait(1)));
  print(later.Later.named(await wait(2)).side);
  print(later.Later.made(await wait(3)).side);
  print(later.top(await wait(4)));
}

Future<void> main() async {
  await own();
  await sdk();
  await literals();
  await guarded();
  await prefixed();
  await loadedLater();
}
