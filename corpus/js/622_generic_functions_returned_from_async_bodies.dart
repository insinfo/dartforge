// A generic function returned from an `async` body is instantiated from the
// future value type of the body, though the context of the value is a
// `FutureOr` of it, which instantiates nothing by itself: `=> top` and
// `return top;`, of functions, methods, getters, extensions and closures. An
// object with a generic `call` is torn off the same way.
import 'dart:async';

X top<X>(X x) => x;
Map<K, V> pair<K, V>(K k, V v) => {k: v};

class Box<T> {
  final T value;
  Box(this.value);
  static X same<X>(X x) => x;
}

class Callable {
  X call<X>(X x) => x;
}

class Plain {
  int call(int x) => x;
}

typedef OnInt = int Function(int);

Future<OnInt> arrow() async => top;
Future<OnInt> block() async {
  return top;
}

Future<OnInt> parenthesized() async => (top);
Future<OnInt> afterAwait() async {
  await null;
  return top;
}

FutureOr<OnInt> futureOr() async => top;
Future<OnInt?> nullable() async => top;
Future<OnInt>? nullableFuture() async => top;
Future<OnInt> local() async {
  X inside<X>(X x) => x;
  return inside;
}

Future<OnInt> parameter(X Function<X>(X) f) async => f;
Future<OnInt> nullableChoice(bool b) async => b ? top : Box.same;
Future<OnInt> statically() async => Box.same;
Future<Box<int> Function(int)> constructor() async => Box.new;
Future<Map<int, String> Function(int, String)> two() async => pair;
Future<OnInt> callable() async => Callable();
Future<OnInt> callableChoice(bool b) async => b ? Callable() : Callable();
Future<Function> callableFunction() async => Callable();
Future<Object> callableObject() async => Callable();
Future<OnInt> plainCallable() async {
  return Plain();
}

Future<OnInt> awaited() async => await generic();
Future<OnInt> chosenNull(X Function<X>(X)? f) async => f ?? top;
Future<OnInt?> maybe(Service<int>? s) async => s?.field;
Future<OnInt> caught() async {
  try {
    throw 'x';
  } catch (_) {
    return top;
  } finally {
    await null;
  }
}

Future<OnInt> nested() {
  Future<OnInt> inside() async => top;
  Future<OnInt> block() async {
    return top;
  }

  return identical(inside, block) ? inside() : block();
}

Future<T Function(T)> ofParameter<T>() async => top;
Future<bool Function(T)> bounded<T extends num>() async => isBig;
bool isBig<N extends num>(N n) => n > 9;
Future<OnInt> already() async => top<int>;
Future<OnInt> ofFuture() async => arrow();
Future<Function> function() async => top;
Future<Object> object() async => top;
Future<X Function<X>(X)> generic() async => top;
Future<dynamic> dynamically() async => top;
inferred() async => top;

class Service<T> {
  final X Function<X>(X) field;
  Service(this.field);
  Future<T Function(T)> method() async => top;
  Future<T Function(T)> fromField() async {
    return field;
  }

  Future<OnInt> get getter async => top;
  static Future<OnInt> statically() async => top;
}

extension on int {
  Future<OnInt> later() async => top;
}

Iterable<OnInt> many() sync* {
  yield top;
  yield* [top, Box.same];
}

Stream<OnInt> stream() async* {
  yield top;
  yield* Stream.fromIterable([top]);
}

Future<R> run<R>(Future<R> Function() body) => body();
Future<OnInt> Function() closure() => () async => top;
Future<OnInt> Function() closureBlock() => () async {
      return top;
    };

void show(String name, Object? f) =>
    print('$name ${f is OnInt} ${f is X Function<X>(X)}');

void main() async {
  final tops = <String, FutureOr<Object?>>{
    'arrow': arrow(),
    'block': block(),
    'parenthesized': parenthesized(),
    'after await': afterAwait(),
    'FutureOr': futureOr(),
    'nullable': nullable(),
    'nullable future': nullableFuture(),
    'local': local(),
    'parameter': parameter(top),
    'choice': nullableChoice(true),
    'other choice': nullableChoice(false),
    'static': statically(),
    'callable': callable(),
    'callable choice': callableChoice(true),
    'callable Function': callableFunction(),
    'callable Object': callableObject(),
    'plain callable': plainCallable(),
    'awaited': awaited(),
    'chosen': chosenNull(null),
    'chosen value': chosenNull(top),
    'maybe': maybe(Service<int>(top)),
    'maybe null': maybe(null),
    'caught': caught(),
    'nested': nested(),
    'of a parameter': ofParameter<int>(),
    'already': already(),
    'future': ofFuture(),
    'Function': function(),
    'Object': object(),
    'generic': generic(),
    'dynamic': dynamically(),
    'inferred': inferred(),
    'method': Service<int>(top).method(),
    'field': Service<int>(top).fromField(),
    'getter': Service<int>(top).getter,
    'static method': Service.statically(),
    'extension': 1.later(),
    'closure': closure()(),
    'closure block': closureBlock()(),
    'argument': run<OnInt>(() async => top),
    'argument block': run<OnInt>(() async {
      return top;
    }),
    'stream': stream().first,
  };
  for (final MapEntry(:key, :value) in tops.entries) {
    show(key, await value);
  }
  final Future<OnInt> Function() variable = () async => top;
  show('variable', await variable());
  show(
      'several',
      await run<OnInt>(() async {
        if (tops.isEmpty) return Box.same;
        return top;
      }));
  for (final f in many()) {
    show('sync*', f);
  }
  print((await arrow())(1));
  print((await constructor())(2).value);
  print((await two())(3, 'x'));
  print((await Service<String>(top).fromField())('y'));
  print((await bounded<int>())(10));
  print((await bounded<double>()) is bool Function(int));
  print((await ofParameter<String>()) is String Function(String));
  print((await callableObject()) is Callable);
  print((await callableFunction()) is Callable);
  print((await arrow()) == top<int>);
  print((await arrow()).runtimeType == (await block()).runtimeType);
}
