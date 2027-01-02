// The places that need the class of a list and have no conversion before them (JS370).
import 'dart:js_interop';
import 'dart:js_util' as js_util;
@JS('other')
external JSAny? other(String s);
dynamic foreign(String s) => js_util.callMethod(js_util.globalThis, 'other', [s]);
Object? object(String s) => foreign(s);

class A {
  @pragma('dart2js:never-inline')
  Object? f(Object? x) => x;
  @pragma('dart2js:never-inline')
  Object? n({Object? x}) => x;
  Object? held;
  set put(Object? x) {}
}

class B extends A {
  @override
  @pragma('dart2js:never-inline')
  Object? f(covariant List<Object?> x) => x.last;
  @override
  @pragma('dart2js:never-inline')
  Object? n({covariant List<Object?>? x}) => x!.last;
  Object? seen;
  @override
  set put(covariant List<Object?> x) => seen = x.last;
}

class Fields {
  covariant List<Object?> own = [];
  covariant late List<Object?> later;
}

class Wide {
  Object? own;
  Object? later;
}

class Narrow extends Fields implements Wide {}

class Box<T> {
  @pragma('dart2js:never-inline')
  Object? give(T x) => x;
  T? value;
}

class Lists extends Box<List<Object?>> {
  @override
  @pragma('dart2js:never-inline')
  Object? give(List<Object?> x) => x.last;
}

class Bounded<T extends List<Object?>> {
  @pragma('dart2js:never-inline')
  Object? give(T x) => x.last;
  @pragma('dart2js:never-inline')
  Object? all(List<T> x) => x.last.last;
}

mixin Gives<T> {
  @pragma('dart2js:never-inline')
  Object? give(T x);
}
class Given with Gives<List<Object?>> {
  @override
  Object? give(List<Object?> x) => x.last;
}

class Same {
  @override
  bool operator ==(covariant List<Object?> l) => l.last == 2;
  @override
  int get hashCode => 0;
}

@pragma('dart2js:never-inline')
T same<T>(T x) => x;

void check(String name, Object? Function() f) {
  String r;
  try {
    r = '${f()}';
  } catch (e) {
    r = 'throws';
  }
  print('$name: $r');
}

void main() {
  final A a = B();
  check('covariant', () => a.f(object('[1, 2]')));
  check('covariant named', () => a.n(x: object('[1, 2]')));
  check('covariant setter', () {
    a.put = object('[1, 2]');
    return (a as B).seen;
  });
  check('covariant field', () {
    final Wide w = Narrow();
    w.own = object('[1, 2]');
    return (w as Narrow).own.last;
  });
  check('covariant late field', () {
    final Wide w = Narrow();
    w.later = object('[1, 2]');
    return (w as Narrow).later.last;
  });
  check('argument of a class', () {
    final Box<Object?> b = Lists();
    return b.give(object('[1, 2]'));
  });
  check('field of a class', () {
    final lists = Lists();
    final Box<Object?> b = lists;
    b.value = object('[1, 2]');
    return lists.value!.last;
  });
  check('bound', () {
    final Bounded<List<Object?>> b = Bounded<List<Object?>>();
    return b.give(foreign('[1, 2]'));
  });
  check('mixin', () {
    final Gives<Object?> b = Given();
    return b.give(object('[1, 2]'));
  });
  check('equals', () => (Same() as Object) == object('[1, 2]'));
  check('tear-off', () {
    final f = a.f;
    return f(object('[1, 2]'));
  });
  check('function of a class', () {
    final Box<Object?> b = Lists();
    final f = b.give;
    return f(object('[1, 2]'));
  });
  check('map of Object', () {
    final m = <String, List<Object?>>{};
    final Map<String, Object?> w = m;
    w['a'] = object('[1, 2]');
    return m['a']!.last;
  });
  check('set of Object', () {
    final m = <List<Object?>>{};
    final Set<Object?> w = m;
    w.add(object('[1, 2]'));
    return m.first.last;
  });
  check('list written', () {
    final m = <List<Object?>>[[]];
    final List<Object?> w = m;
    w[0] = object('[1, 2]');
    return m[0].last;
  });
  check('addAll', () {
    final m = <List<Object?>>[];
    m.addAll((<dynamic>[foreign('[1, 2]')]).cast<List<Object?>>());
    return m[0].last;
  });
  check('cast of a list', () => (<Object?>[object('[1, 2]')]).cast<List<Object?>>().first.last);
  check('whereType', () => (<Object?>[object('[1, 2]')]).whereType<List<Object?>>().first.last);
  check('List.from', () => List<List<Object?>>.from(<Object?>[object('[1, 2]')]).first.last);
  check('a list of Object', () {
    final List<Object?> l = <List<Object?>>[];
    try {
      l.add(object('[1, 2]'));
    } catch (e) {
      return 'refused';
    }
    return (l as List<List<Object?>>).last.last;
  });
}
