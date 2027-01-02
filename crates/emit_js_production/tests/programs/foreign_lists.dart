// JS190: each way in which a list of another window becomes a `List` of Dart.
// `other` makes each value in a window of its own, so no line helps the next.
import 'dart:js_interop';
import 'dart:js_util' as js_util;
import 'dart:async';

@JS('other')
external JSAny? other(String s);
@JS('globalThis')
external JSObject get global;

dynamic foreign(String s) => js_util.callMethod(js_util.globalThis, 'other', [s]);

void check(String name, Object? Function() f) {
  String r;
  try {
    r = '${f()}';
  } catch (e) {
    r = 'throws';
  }
  print('$name: $r');
}

T pick<T>(dynamic d) => d;
FutureOr<T> maybe<T>(dynamic d) => d;
T bounded<T extends List<Object?>>(dynamic d) => d;

@pragma('dart2js:never-inline')
@pragma('dart2js:as:trust')
List<Object?> recover<T>(T value) {
  final result = value as List<Object?>;
  return result;
}

@pragma('dart2js:never-inline')
@pragma('dart2js:as:trust')
List<Object?> first<T>((T, int) value) => (value as (List<Object?>, int)).$1;

@pragma('dart2js:as:trust')
List<Object?> trust(Object? value) => value as List<Object?>;

class Box<T> {
  T? value;
  void put(dynamic d) => value = d;
}

class Shape {
  Object? take(List<Object?> l) => l.last;
  Object? named({List<Object?> l = const []}) => l.last;
  List<Object?> held = [];
}

extension type Wrapped(List<Object?> list) implements List<Object?> {}

extension type E(Object? o) {}
extension type Held(List<Object?> held) {}
extension type Pair((List<Object?>, int) r) {}
extension type Of<T>(T held) {}
extension type Deep(Of<List<Object?>> of) {}

@pragma('dart2js:never-inline')
@pragma('dart2js:as:trust')
Object? last(E e) => (e as List<Object?>).last;
@pragma('dart2js:never-inline')
Object? held(Held h) => h.held.last;
@pragma('dart2js:never-inline')
Object? pair(Pair p) => p.r.$1.last;
@pragma('dart2js:never-inline')
Object? of(Of<List<Object?>> p) => p.held.last;
@pragma('dart2js:never-inline')
Object? deep(Deep p) => p.of.held.last;
@pragma('dart2js:never-inline')
@pragma('dart2js:as:trust')
Object? cast(Held h) => (h as List<Object?>).last;

class Keys {
  List<Object?>? key;
  int operator [](Object? k) => 0;
  void operator []=(List<Object?> k, int v) => key = k;
}

class Plus {
  Object? seen;
  Plus operator +(List<Object?> l) {
    seen = l.last;
    return this;
  }
  bool operator <(List<Object?> l) => l.last == 2;
  Object? operator [](List<Object?> l) => l.last;
}

@pragma('dart2js:never-inline')
@pragma('dart2js:as:trust')
List<Object?> unpack(Record value) => (value as (List<Object?>, int)).$1;

@pragma('dart2js:never-inline')
T below<T extends (Object?, int)>(dynamic value) {
  final T result = value;
  return result;
}

@pragma('dart2js:never-inline')
T anyRecord<T extends Record>(dynamic value) => value;

abstract class Source<T> {
  T get();
}

class MissingSource<T> implements Source<T> {
  @override
  dynamic noSuchMethod(Invocation i) => foreign('[5, 7]');
}

class Missing implements Shape {
  @override
  dynamic noSuchMethod(Invocation i) => foreign('[5, 6]');
}

void main() async {
  check('implicit', () {
    final dynamic d = foreign('[1, 2]');
    List<Object?> l = d;
    return l.last;
  });
  check('type variable', () => pick<List<Object?>>(foreign('[1, 2]')).last);
  check('FutureOr', () => (maybe<List<Object?>>(foreign('[1, 2]')) as List<Object?>).last);
  check('bounded', () => bounded<List<Object?>>(foreign('[1, 2]')).last);
  check('field of a type variable', () => (Box<List<Object?>>()..put(foreign('[1, 2]'))).value!.last);
  check('dynamic argument', () {
    final dynamic s = Shape();
    return s.take(foreign('[1, 2]'));
  });
  check('dynamic named argument', () {
    final dynamic s = Shape();
    return s.named(l: foreign('[1, 2]'));
  });
  check('dynamic set', () {
    final dynamic s = Shape();
    s.held = foreign('[1, 2]');
    return (s as Shape).held.last;
  });
  check('function called by JavaScript', () {
    Object? seen;
    js_util.callMethod(js_util.globalThis, 'callBack', [js_util.allowInterop((List<Object?> l) => seen = l.last)]);
    return seen;
  });
  check('Function.apply', () => Function.apply((List<Object?> l) => l.last, [foreign('[1, 2]')]));
  check('extension type', () {
    final Wrapped w = foreign('[1, 2]');
    return w.last;
  });
  check('record', () {
    final dynamic r = (foreign('[1, 2]'), 1);
    final (List<Object?>, int) q = r;
    return q.$1.last;
  });
  check('record in a record', () {
    final dynamic d = ((foreign('[1, 2]'), 1), 1);
    final ((List<Object?>, int), int) q = d;
    return q.$1.$1.last;
  });
  check('three records', () {
    final dynamic d = (((foreign('[1, 2]'), 1), 1), 1);
    final (((List<Object?>, int), int), int) q = d;
    return q.$1.$1.$1.last;
  });
  // The second read of the fields of this record throws.
  check('proxy of a record', () {
    final dynamic proxy = js_util.callMethod(js_util.globalThis, 'throwsLater', [(1, 2)]);
    final Object? kept = (Box<Object?>()..put(proxy)).value;
    return identical(kept, proxy);
  });
  check('trusted cast of a Record', () => unpack((foreign('[1, 2]'), 1)).last);
  check('bound with a record', () => below<(List<Object?>, int)>((foreign('[1, 2]'), 1)).$1.last);
  check('bound Record', () => anyRecord<(List<Object?>, int)>((foreign('[1, 2]'), 1)).$1.last);
  check('pattern', () {
    final List<Object?> l;
    (l, _) = (foreign('[1, 2]'), 1);
    return l.last;
  });
  check('records in records', () {
    var d = foreign('[1, 2]');
    for (var i = 0; i < 20000; i++) {
      d = (d, d);
    }
    // Once for each record, and not once for each way to it.
    Object? r = (Box<Object?>()..put(d)).value;
    var depth = 0;
    while (r is (Object?, Object?)) {
      r = r.$1;
      depth++;
    }
    return '$depth ${trust(r).last}';
  });
  check('trusted cast of a type variable', () => recover<Object?>(foreign('[1, 2]')).last);
  check('trusted cast of a record', () => first<Object?>((foreign('[1, 2]'), 1)).last);
  check('noSuchMethod', () => Missing().held.last);
  check('noSuchMethod of a generic class', () => MissingSource<List<Object?>>().get().last);
  check('for', () {
    var s = '';
    for (final List<Object?> l in foreign('[[1, 2], [3, 4]]')) {
      s += '${l.last}';
    }
    return s;
  });
  check('spread', () => [...foreign('[1, 2]')].last);
  check('toDart bytes', () => (other('new Uint8Array([1, 2])') as JSUint8Array).toDart.last);
  check('getProperty', () => js_util.getProperty<List<Object?>>(foreign('({l: [1, 2]})'), 'l').last);
  final List<Object?> p = await js_util.promiseToFuture<List<Object?>>(foreign('Promise.resolve([1, 2])'));
  check('promise', () => p.last);
  final List<Object?> a = await (() async => foreign('[1, 2]'))();
  check('await', () => a.last);
  final c = Completer<List<Object?>>()..complete(foreign('[1, 2]'));
  final b = await c.future;
  check('completer', () => b.last);
  final s = StreamController<List<Object?>>();
  s.add(foreign('[1, 2]'));
  final f = await s.stream.first;
  check('stream', () => f.last);
  check('bytes implicit', () {
    final dynamic d = foreign('new Uint8Array([1, 2])');
    List<int> l = d;
    return l.last;
  });
  check('map entry', () {
    final m = <String, List<Object?>>{};
    m['a'] = foreign('[1, 2]');
    return m['a']!.last;
  });
  check('E', () => last(E(foreign('[1, 2]'))));
  check('Held', () {
    final Held h = foreign('[1, 2]');
    return held(h);
  });
  check('Held cast', () {
    final Held h = foreign('[1, 2]');
    return cast(h);
  });
  check('Pair', () {
    final dynamic d = (foreign('[1, 2]'), 1);
    final Pair h = d;
    return pair(h);
  });
  check('Of', () {
    final Of<List<Object?>> h = foreign('[1, 2]');
    return of(h);
  });
  check('Deep', () {
    final Deep h = foreign('[1, 2]');
    return deep(h);
  });
  check('index write', () {
    final c = Keys();
    final dynamic d = foreign('[1, 2]');
    c[d] = 1;
    return c.key!.last;
  });
  check('index update', () {
    final c = Keys();
    final dynamic d = foreign('[1, 2]');
    c[d] += 1;
    return c.key!.last;
  });
  check('index step', () {
    final c = Keys();
    final dynamic d = foreign('[1, 2]');
    c[d]++;
    return c.key!.last;
  });
  check('index read', () {
    final dynamic d = foreign('[1, 2]');
    return Plus()[d];
  });
  check('plus', () {
    final dynamic d = foreign('[1, 2]');
    return (Plus() + d).seen;
  });
  check('plus update', () {
    final dynamic d = foreign('[1, 2]');
    var p = Plus();
    p += d;
    return p.seen;
  });
  check('less', () {
    final dynamic d = foreign('[1, 2]');
    return Plus() < d;
  });
}
