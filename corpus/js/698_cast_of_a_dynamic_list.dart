// JS117, JS124. A `<dynamic>[]` is not a `List<int>`, even when it is empty: the
// cast has to run and throw, whatever the way the value comes to it. Skipping
// it gives the program a value of the wrong type with no error.
void t(String name, Object? Function() f) {
  try {
    final v = f();
    print('$name: ${v is List<int> ? 'List<int>' : 'other'} $v');
  } on TypeError {
    print('$name: TypeError');
  }
}

List<dynamic> made() => <dynamic>[];
dynamic madeDynamic() => <dynamic>[];
List<T> madeOf<T>() => <T>[];
T same<T>(T x) => x;
Future<List<dynamic>> later() async => <dynamic>[];
Iterable<List<dynamic>> each() sync* {
  yield <dynamic>[];
}

final List<dynamic> top = <dynamic>[];
const List<dynamic> constant = <dynamic>[];
List<dynamic> written = <int>[];

class C {
  static final List<dynamic> shared = <dynamic>[];
  final List<dynamic> field = <dynamic>[];
  List<dynamic> get getter => <dynamic>[];
  List<dynamic> method() => <dynamic>[];
}

class Box<T> {
  final Object? value;
  Box(this.value);
  T get asT => value as T;
  List<T> get asList => value as List<T>;
}

List<int> parameter(List<dynamic> x) => x as List<int>;
List<int> optional([List<dynamic> x = const <dynamic>[]]) => x as List<int>;
int length(List<int> x) => x.length;

String matched(List<dynamic> x) => switch (x) {
      List<int> _ => 'matched',
      _ => 'not matched',
    };

/// The second cast of one value, after a test that says nothing of `int`.
List<int> twice(List<dynamic> x) {
  if (x is List<Object?>) x = x as List<dynamic>;
  final y = x as List<int>;
  return y as List<int>;
}

/// One cast that passes says nothing of the value of the next turn.
String loop(List<List<dynamic>> xs) {
  final out = <String>[];
  for (var i = 0; i < xs.length; i++) {
    try {
      final List<int> y = xs[i] as List<int>;
      out.add('int ${y.length}');
    } on TypeError {
      out.add('TypeError');
    }
  }
  return out.join(', ');
}

Future<void> main() async {
  t('direct', () => <dynamic>[] as List<int>);
  t('direct, elements', () => <dynamic>[1] as List<int>);
  t('direct, no type', () => [] as List<int>);
  t('direct, constant', () => const <dynamic>[] as List<int>);
  t('direct, nullable', () => <dynamic>[] as List<int>?);
  t('direct, set', () => <dynamic>{} as Set<int>);
  t('direct, map', () => <dynamic, dynamic>{} as Map<int, int>);
  t('direct, nested', () => <List<dynamic>>[] as List<List<int>>);
  t('direct, record', () => (<dynamic>[], 1) as (List<int>, int));
  t('final variable', () {
    final x = <dynamic>[];
    return x as List<int>;
  });
  t('variable', () {
    var x = <dynamic>[];
    x.add(1);
    return x as List<int>;
  });
  t('typed variable', () {
    List<dynamic> x = <dynamic>[];
    return x as List<int>;
  });
  t('late variable', () {
    late final List<dynamic> x = <dynamic>[];
    return x as List<int>;
  });
  t('captured variable', () {
    List<dynamic> x = <int>[];
    void change() => x = <dynamic>[];
    change();
    return x as List<int>;
  });
  t('top level', () => top as List<int>);
  t('constant', () => constant as List<int>);
  t('written', () {
    written = <dynamic>[];
    return written as List<int>;
  });
  t('static field', () => C.shared as List<int>);
  t('field', () => C().field as List<int>);
  t('getter', () => C().getter as List<int>);
  t('function', () => made() as List<int>);
  t('dynamic function', () => madeDynamic() as List<int>);
  t('generic function', () => madeOf<dynamic>() as List<int>);
  t('identity', () => same<List<dynamic>>(<dynamic>[]) as List<int>);
  t('method', () => C().method() as List<int>);
  t('closure', () => (() => <dynamic>[])() as List<int>);
  t('generator', () => each().first as List<int>);
  t('parameter', () => parameter(<dynamic>[]));
  t('default value', () => optional());
  t('argument', () => length(made() as List<int>));
  t('type variable', () => Box<List<int>>(<dynamic>[]).asT);
  t('list of a type variable', () => Box<int>(<dynamic>[]).asList);
  t('twice', () => twice(<dynamic>[]));
  t('conditional', () => (top.isEmpty ? <dynamic>[] : <int>[]) as List<int>);
  t('cascade', () => (<dynamic>[]..add(1)) as List<int>);
  t('growable copy', () => List<dynamic>.of(<int>[1]) as List<int>);
  t('pattern, declaration', () {
    final (x as List<int>) = made();
    return x;
  });
  t('pattern, literal', () {
    final (x as List<int>, _) = (<dynamic>[], 1);
    return x;
  });
  t('pattern, assignment', () {
    List<int> x;
    (x as List<int>, _) = (made(), 1);
    return x;
  });
  t('pattern, case', () {
    switch (made()) {
      case final x as List<int>:
        return x;
    }
  });
  t('pattern, element', () {
    final [x as List<int>] = <List<dynamic>>[<dynamic>[]];
    return x;
  });
  print('pattern, test: ${matched(<dynamic>[])} ${matched(<int>[])}');
  if (made() case List<int> _) {
    print('if case: matched');
  } else {
    print('if case: not matched');
  }
  print(loop([
    <int>[],
    <dynamic>[],
    <int>[1],
    <Object>[],
    <Never>[]
  ]));
  try {
    print(await later() as List<int>);
  } on TypeError {
    print('await: TypeError');
  }

  // The same ways with the right value.
  t('right, function', () => madeOf<int>() as List<int>);
  t('right, identity', () => same<List<dynamic>>(<int>[1]) as List<int>);
  t('right, parameter', () => parameter(<int>[1]));
  t('right, Never', () => parameter(<Never>[]));
  t('right, twice', () => twice(<int>[1]));
  t('right, type variable', () => Box<List<int>>(<int>[1]).asT);
  t('right, pattern', () {
    final (x as List<int>) = same<List<dynamic>>(<int>[1]);
    return x;
  });
  t('right, to dynamic', () => <int>[1] as List<dynamic>);
}
