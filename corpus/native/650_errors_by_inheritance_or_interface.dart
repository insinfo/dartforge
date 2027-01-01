// Who has the stack trace of a throw: the classes that extend `Error`, at any
// distance and with mixins between, and not those that only implement it.
import 'dart:async';

mixin OnError on Error {
  int a = 1;
}
mixin Plain {
  Object? first;
  Object? second = 2;
}

class Far extends Near with OnError, Plain {
  Object? last;
}

class Near extends StateError {
  Near() : super('near');
}

class Applied = ArgumentError with Plain;

class Only with Plain implements Error {
  Object? third;
  @override
  StackTrace? get stackTrace => null;
}

class Silent implements StateError {
  Object? x;
  Object? y;
  @override
  dynamic noSuchMethod(Invocation i) => 'missing ${i.memberName == #stackTrace}';
  String toString() => 'Silent $x $y';
}

enum Kind implements Error {
  one, two;

  StackTrace? get stackTrace => null;
}

class Generic<T> extends Error {
  T? value;
  Generic([this.value]);
}

class Overrides extends Error {
  StackTrace? get stackTrace => StackTrace.fromString('own');
}

bool? thrown(Object error) {
  try {
    throw error;
  } catch (e, s) {
    return e is Error && e is! Silent ? e.stackTrace != null && '$s'.isNotEmpty : null;
  }
}

Future<String> later(Object error, StackTrace trace) async {
  try {
    await Future<void>.error(error, trace);
  } catch (e, s) {
    return '${e is Error && e is! Silent ? '${e.stackTrace}' == '$trace' : null} ${'$s' == '$trace'}';
  }
  return 'no error';
}

Future<void> main() async {
  final trace = StackTrace.fromString('given');
  final other = StackTrace.fromString('other');
  final makers = <String, Object Function()>{
    'far': Far.new,
    'near': Near.new,
    'applied': () => Applied('x'),
    'only': Only.new,
    'silent': Silent.new,
    'enum': () => Kind.two,
    'generic': () => Generic<int>(3),
    'overrides': Overrides.new,
    'range': () => RangeError.range(5, 0, 1),
    'index': () => RangeError.index(5, [1]),
    'argument': () => ArgumentError.value(1, 'x'),
    'unsupported': () => UnsupportedError('x'),
    'unimplemented': () => UnimplementedError(),
    'change': () => ConcurrentModificationError([1]),
    'assertion': () => AssertionError('x'),
    'type': () => TypeError(),
    'overflow': () => StackOverflowError(),
    'format': () => FormatException('x', 'y', 0),
    'text': () => 'text',
    'number': () => 1,
  };
  for (final MapEntry(key: name, value: make) in makers.entries) {
    print('$name thrown ${thrown(make())}');
    print('$name later ${await later(make(), trace)}');
    final both = make();
    thrown(both);
    final first = both is Error && both is! Silent ? both.stackTrace : null;
    await later(both, trace);
    if (both is Error && both is! Silent) print('$name first ${identical(first, both.stackTrace) || both is Overrides}');
    final again = make();
    await later(again, trace);
    await later(again, other);
    if (again is Error && again is! Silent) print('$name again ${again.stackTrace}');
  }
  final far = Far();
  await later(far, trace);
  print('${far.a} ${far.first} ${far.second} ${far.last} ${far.message}');
  final generic = Generic<String>('v');
  await later(generic, trace);
  print('${generic.value} ${generic.stackTrace}');
  final silent = Silent();
  thrown(silent);
  await later(silent, trace);
  print(silent);
  // The errors that the runtime itself throws.
  final list = [1];
  for (final f in <Object? Function()>[
    () => list[3],
    () => 1 ~/ (list.length - 1),
    () => (list as dynamic).missing,
    () => (list as dynamic) as String,
    () => const [1].add(2),
  ]) {
    try {
      f();
    } on Error catch (e) {
      final first = e.stackTrace;
      await later(e, trace);
      print('runtime ${first != null} ${identical(first, e.stackTrace)}');
    }
  }
  // Rethrown, and out of an asynchronous generator.
  final rethrown = Near();
  try {
    try {
      Error.throwWithStackTrace(rethrown, trace);
    } catch (_) {
      rethrow;
    }
  } catch (_, s) {
    print('rethrown $s ${rethrown.stackTrace}');
  }
  Stream<int> stream(Object e) async* {
    yield 1;
    yield* Stream<int>.error(e, trace);
  }

  final streamed = Near();
  await stream(streamed).handleError((Object e, StackTrace s) => print('stream $s')).drain<void>();
  print('streamed ${streamed.stackTrace}');
}
