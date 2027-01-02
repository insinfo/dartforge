// Only an object whose class extends the core `Error` keeps its trace.
import 'dart:async';

class Plain implements Error {
  Plain(this.first, this.second);
  Object? first;
  Object? second;
  @override
  StackTrace? get stackTrace => null;
}

class Count implements Error {
  int count = 0;
  bool flag = false;
  double ratio = 0;
  @override
  StackTrace? get stackTrace => null;
}

class Ratio implements Error {
  double ratio = 0;
  @override
  StackTrace? get stackTrace => null;
}

class Flag implements Error {
  bool flag = false;
  @override
  StackTrace? get stackTrace => null;
}

class Late implements Error {
  late final String text = 'text';
  @override
  StackTrace? get stackTrace => null;
}

class Empty implements Error {
  @override
  StackTrace? get stackTrace => null;
}

class Fixed implements Error {
  const Fixed(this.value);
  final Object? value;
  @override
  StackTrace? get stackTrace => null;
}

enum Level implements Error {
  low(null),
  high('h');

  const Level(this.note);
  final String? note;
  @override
  StackTrace? get stackTrace => null;
}

mixin Noted on Error {
  Object? note;
}

class Real extends Error with Noted {
  Object? extra;
}

class Deeper extends Real {
  int depth = 0;
}

mixin Other implements Error {
  Object? other;
  @override
  StackTrace? get stackTrace => null;
}

class Mixed with Other {
  Object? last;
}

class Like implements Noted {
  @override
  Object? note;
  @override
  StackTrace? get stackTrace => null;
}

extension type Wrapped(Plain plain) implements Plain {}

T thrown<T extends Object>(T o) {
  try {
    throw o;
  } catch (e) {
    return e as T;
  }
}

T thrownWith<T extends Object>(T o) {
  try {
    Error.throwWithStackTrace(o, StackTrace.fromString('given'));
  } catch (e) {
    return e as T;
  }
}

Future<T> later<T extends Object>(T o) async {
  try {
    await Future<void>.delayed(Duration.zero);
    throw o;
  } catch (e) {
    return e as T;
  }
}

/// What the library of futures and streams gives to an error without a trace.
Future<void> given() async {
  final trace = StackTrace.fromString('given');
  final a = Deeper(), b = StateError('b'), c = Real(), d = Count(), e = Real();
  await (Completer<int>()..completeError(a, trace))
      .future
      .catchError((Object _) => 0);
  print('${a.stackTrace} ${a.note}');
  await Future<int>.error(b, trace).catchError((Object _) => 0);
  print(b.stackTrace);
  await Future<int>.error(c).catchError((Object _) => 0);
  print(c.stackTrace != null);
  await Future<int>.error(d, trace).catchError((Object _) => 0);
  print('${d.count} ${d.stackTrace}');
  final s = StreamController<int>()..addError(e, trace);
  s.stream.listen((_) {}, onError: (Object _) {});
  await s.close();
  print('${e.stackTrace} ${e.extra}');
  // The empty trace that the library gives when there is none stays.
  final f = Real();
  await (Completer<int>()..completeError(f)).future.catchError((Object _) => 0);
  print('[${f.stackTrace}] ${f.note}');
  print('[${thrown(f).stackTrace}]');
}

Future<void> main() async {
  final p = thrown(Plain(null, null));
  print('${p.first} ${p.second}');
  final c = thrown(Count());
  print('${c.count} ${c.flag} ${c.ratio}');
  print(thrown(Ratio()).ratio);
  print(thrown(Flag()).flag);
  print(thrown(Late()).text);
  print(thrown(Empty()).stackTrace);
  print(thrown(const Fixed(null)).value);
  print(identical(thrown(const Fixed(null)), const Fixed(null)));
  print(
      '${thrown(Level.low).note} ${Level.low.index} ${Level.low.name} ${thrown(Level.high).note}');
  final r = thrown(Real());
  print('${r.note} ${r.extra} ${r.stackTrace != null}');
  final d = thrown(Deeper());
  print('${d.note} ${d.extra} ${d.depth} ${d.stackTrace != null}');
  final first = d.stackTrace;
  thrown(d);
  print(identical(first, d.stackTrace));
  final m = thrown(Mixed());
  print('${m.other} ${m.last}');
  print(thrown(Like()).note);
  print(thrown(Wrapped(Plain(null, 1))).first);
  final g = thrownWith(Plain(null, 2));
  print('${g.first} ${g.second}');
  print(thrownWith(Real()).stackTrace);
  final l = await later(Plain(null, 3));
  print('${l.first} ${l.second}');
  final n = await later(Count());
  print('${n.count} ${n.flag} ${n.ratio}');
  final done = Completer<Object?>();
  runZonedGuarded(
      () => throw Plain(null, 4), (e, s) => done.complete((e as Plain).first));
  print(await done.future);
  print(thrown(StateError('s')).stackTrace != null);
  await given();
}
