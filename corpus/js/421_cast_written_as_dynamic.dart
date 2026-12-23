// The result of a written `as dynamic` is still `dynamic`: the implicit
// conversion to the type of the place that receives it checks the value,
// `null` included, like that of a variable of type `dynamic`.
import 'dart:async';

final Object? one = 1;
final Object? nothing = null;

T call<T>(T Function() f) => f();

String text(String s) => s;
String optional([String s = '']) => s;
String named({required String s}) => s;

int arrow() => null as dynamic;
int? arrowNullable() => null as dynamic;
String block() {
  return one as dynamic;
}

String blockNull() {
  return null as dynamic;
}

Future<String> future() async => one as dynamic;
Future<String> futureNull() async {
  return null as dynamic;
}

Iterable<String> several() sync* {
  yield 'a';
  yield one as dynamic;
}

T generic<T>() => null as dynamic;
Object objectOf() => null as dynamic;
FutureOr<int> futureOr() => null as dynamic;

class A {
  A(this.field);
  A.initializer() : field = one as dynamic;
  A.initializerNull() : field = null as dynamic;
  String field;
  static String shared = '';
  set value(String v) => field = v;
  String operator [](String k) => '$field$k';
  void operator []=(String k, String v) => field = '$k$v';
  String operator +(String s) => '$field$s';
}

class B extends A {
  B() : super(null as dynamic);
}

void attempt(String label, Object? Function() body) {
  try {
    print('$label: ${body()}');
  } on TypeError {
    print('$label: TypeError');
  }
}

Future<void> attemptLater(String label, Future<Object?> Function() body) async {
  try {
    print('$label: ${await body()}');
  } on TypeError {
    print('$label: TypeError');
  }
}

Future<void> main() async {
  attempt('closure', () => call<int>(() => null as dynamic));
  attempt('closure wrong', () => call<int>(() => 'x' as dynamic));
  attempt('closure nullable', () => call<int?>(() => null as dynamic));
  attempt('arrow', arrow);
  attempt('arrow nullable', arrowNullable);
  attempt('return', block);
  attempt('return null', blockNull);
  attempt('type variable', () => generic<int>());
  attempt('type variable nullable', () => generic<int?>());
  attempt('type variable dynamic', () => generic<dynamic>());
  attempt('object', objectOf);
  attempt('FutureOr', futureOr);
  attempt('argument', () => text(one as dynamic));
  attempt('argument null', () => text(null as dynamic));
  attempt('optional argument', () => optional(null as dynamic));
  attempt('named argument', () => named(s: null as dynamic));
  attempt('parenthesized', () => text((null as dynamic)));
  attempt('constructor argument', () => A(null as dynamic).field);
  attempt('super argument', () => B().field);
  attempt('constructor initializer', () => A.initializer().field);
  attempt('constructor initializer null', () => A.initializerNull().field);
  attempt('initializer', () {
    final String s = one as dynamic;
    return s;
  });
  attempt('initializer null', () {
    final String s = null as dynamic;
    return s;
  });
  attempt('initializer nullable', () {
    final String? s = null as dynamic;
    return s;
  });
  attempt('late initializer', () {
    late final String s = null as dynamic;
    return s;
  });
  attempt('assignment', () {
    String s = '';
    s = null as dynamic;
    return s;
  });
  attempt('field', () => (A('')..field = null as dynamic).field);
  attempt('field wrong', () => (A('')..field = one as dynamic).field);
  attempt('setter', () => (A('')..value = null as dynamic).field);
  attempt('static field', () => A.shared = null as dynamic);
  attempt('index', () => A('')[null as dynamic]);
  attempt('index write', () {
    final a = A('');
    a['k'] = null as dynamic;
    return a.field;
  });
  attempt('operator', () => A('') + (null as dynamic));
  attempt('list element', () => <String>[null as dynamic]);
  attempt('list element wrong', () => <String>['a', one as dynamic]);
  attempt('list element nullable', () => <String?>[null as dynamic]);
  attempt('set element', () => <String>{null as dynamic});
  attempt('map key', () => <String, int>{null as dynamic: 1});
  attempt('map value', () => <String, int>{'a': null as dynamic});
  attempt('spread', () => <String>[...one as dynamic]);
  attempt('list write', () {
    final l = <String>['a'];
    l[0] = null as dynamic;
    return l;
  });
  attempt('list index', () => <String>['a'][null as dynamic]);
  attempt('condition', () {
    if (null as dynamic) return 'yes';
    return 'no';
  });
  attempt('condition wrong', () {
    if (one as dynamic) return 'yes';
    return 'no';
  });
  attempt('condition ok', () {
    if (true as dynamic) return 'yes';
    return 'no';
  });
  attempt('while', () {
    while (null as dynamic) {
      return 'yes';
    }
    return 'no';
  });
  attempt('conditional', () => (nothing as dynamic) ? 'yes' : 'no');
  attempt('not', () => !(null as dynamic));
  attempt('and', () => true && (null as dynamic));
  attempt('or', () => (null as dynamic) || true);
  attempt('branch', () {
    final String s = one == 1 ? null as dynamic : 'x';
    return s;
  });
  attempt('if null', () {
    final String s = (null as dynamic) ?? 'x';
    return s;
  });
  attempt('if null wrong', () {
    final String s = (one as dynamic) ?? 'x';
    return s;
  });
  attempt('for-in', () {
    var out = '';
    for (final String s in <Object?>['a', null] as dynamic) {
      out += s;
    }
    return out;
  });
  attempt('for-in iterable', () {
    for (final String s in null as dynamic) {
      return s;
    }
    return 'empty';
  });
  attempt('switch expression', () {
    final String s = switch (one) {
      1 => null as dynamic,
      _ => 'x',
    };
    return s;
  });
  attempt('generator', () => several().join());
  attempt('function', () {
    final int Function() f = null as dynamic;
    return f;
  });
  await attemptLater('future', future);
  await attemptLater('future null', futureNull);
  await attemptLater('await', () async {
    final String s = await (null as dynamic);
    return s;
  });
}
