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
  check('pattern', () {
    final List<Object?> l;
    (l, _) = (foreign('[1, 2]'), 1);
    return l.last;
  });
  check('noSuchMethod', () => Missing().held.last);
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
}
