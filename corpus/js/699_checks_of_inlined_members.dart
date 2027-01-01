// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// JS141. A getter, a setter or a method written in place of its call keeps the checks
// that its body and its parameters make: a `dynamic`, alone or inside a type,
// says nothing of the value.
import 'dart:collection';

void t(String name, Object? Function() f) {
  try {
    print('$name: ${f()}');
  } on TypeError {
    print('$name: TypeError');
  }
}

class Data {
  final dynamic any;
  final List<dynamic> list;
  int number = 0;
  List<int> ints = <int>[];
  Object? object;
  Data(this.any, this.list);
}

class View {
  final Data _d;
  View(this._d);

  int get number => _d.any;
  bool get flag => _d.any;
  List<int> get ints => _d.any;
  Object get object => _d.any;
  int? get nullable => _d.any;
  dynamic get any => _d.any;
  int get through => any;

  set number(dynamic v) => _d.number = v;
  set ints(dynamic v) => _d.ints = v;
  set block(dynamic v) {
    _d.number = v;
  }

  int next(dynamic x) => x;
  int firstOf(List<int> x) => x.length;
}

abstract class Sink {
  int take(List<dynamic> x);
  set value(List<dynamic> x);
}

class IntSink implements Sink {
  List<int> _value = <int>[];
  final Data _d = Data(0, <int>[]);
  int take(covariant List<int> x) => x.length;
  set value(covariant List<int> x) => _value = x;
  int get size => _value.length;
}

class SinkOf<T> {
  T? last;
  int take(List<T> x) => x.length;
  set value(List<T> x) => kept = x;
  List<T> kept = <T>[];
}

/// `[]` takes any list and `[]=` only a list of `int`.
class ByList {
  int operator [](List<dynamic> key) => key.length;
  void operator []=(List<int> key, int value) => print('$key = $value');
}

class A<T> {
  final T value;
  A(this.value);
}

class ADynamic implements A<dynamic> {
  final dynamic value = 'text';
}

List<A<int>> window(dynamic x) {
  final out = <A<int>>[];
  out.add(x);
  return out;
}

T run<T>(T Function() f) => f();

String kept(List<int> x) => x is List<dynamic> ? '${[x[0]].runtimeType}' : '';

Future<List<int>> later(dynamic x) async => x;
Iterable<List<int>> each(dynamic x) sync* {
  yield x;
}

Future<void> main() async {
  final text = View(Data('text', <dynamic>[]));
  final nothing = View(Data(null, <dynamic>[]));
  final list = View(Data(<dynamic>[], <dynamic>[]));
  final right = View(Data(1, <dynamic>[]));

  t('getter int', () => text.number);
  t('getter bool', () => text.flag ? 1 : 2);
  t('getter list', () => text.ints);
  t('getter list of dynamic', () => list.ints);
  t('getter null', () => nothing.number);
  t('getter null to Object', () => nothing.object);
  t('getter null to int?', () => nothing.nullable);
  t('getter to int?', () => text.nullable);
  t('getter through dynamic', () => text.through);
  t('getter in an operation', () => text.number + 1);
  t('getter in a string', () => '${text.number}');
  t('getter, right', () => right.number + right.through);

  t('setter', () {
    text.number = 'a';
    return text._d.number;
  });
  t('setter null', () {
    text.number = null;
    return text._d.number;
  });
  t('setter block', () {
    text.block = 'a';
    return text._d.number;
  });
  t('setter list', () {
    text.ints = <dynamic>[];
    return text._d.ints;
  });
  t('setter, right', () {
    text.number = 3;
    text.ints = <int>[3];
    return [text._d.number, text._d.ints];
  });

  t('method', () => text.next('a'));
  t('method null', () => text.next(null));
  t('method, right', () => text.next(4));
  t('method, list', () => text.firstOf(list._d.any));

  final Sink sink = IntSink();
  t('covariant method', () => sink.take(<dynamic>[]));
  t('covariant setter', () {
    sink.value = <dynamic>[];
    return (sink as IntSink).size;
  });
  t('covariant, right', () {
    sink.value = <int>[1, 2];
    return sink.take(<int>[1]) + (sink as IntSink).size;
  });
  final SinkOf<dynamic> of = SinkOf<int>();
  t('class parameter', () => of.take(<dynamic>[]));
  t('class parameter, setter', () {
    of.value = <dynamic>[];
    return of.kept;
  });
  t('class parameter, field', () {
    of.last = 'a';
    return of.last;
  });
  t('class parameter, right', () {
    of.value = <int>[1];
    of.last = 1;
    return of.take(<int>[1]) + of.kept.length;
  });

  final by = ByList();
  dynamic key = <dynamic>[1];
  t('index', () => by[key]);
  t('index write', () {
    by[key] = 1;
    return 'written';
  });
  t('index read and write', () {
    by[key] += 1;
    return 'written';
  });
  key = <int>[1];
  t('index, right', () {
    by[key] += 1;
    return 'written';
  });

  t('append', () => window(ADynamic()).length);
  t('append, right', () => window(A<int>(1)).length);
  t('append to a list', () {
    final xs = <A<int>>[];
    final List<A<dynamic>> ys = xs;
    ys.add(ADynamic());
    return xs.length;
  });
  t('write in a list', () {
    final List<A<dynamic>> ys = <A<int>>[A<int>(1)];
    ys[0] = ADynamic();
    return ys.length;
  });
  t('queue', () {
    final Queue<List<dynamic>> q = Queue<List<int>>();
    q.add(<dynamic>[]);
    return q.length;
  });

  final dynamic any = <dynamic>[];
  t('closure', () {
    final List<int> Function() f = () => any;
    return f();
  });
  t('closure, its type', () {
    final List<int> Function() f = () => any;
    return f is List<int> Function();
  });
  t('closure argument', () => run<List<int>>(() => any));
  t('local function', () {
    List<int> f() => any;
    return f();
  });
  t('generator', () => each(any).first);
  t('generator, right', () => each(<int>[1]).first);
  print('promotion: ${kept(<int>[1])}');
  try {
    print(await later(any));
  } on TypeError {
    print('async: TypeError');
  }
  print('async, right: ${await later(<int>[1])}');
}
