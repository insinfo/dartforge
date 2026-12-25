// JS124, JS141. `dynamic` says nothing of a value: wherever the language
// converts one to another type, the value is tested. Each line gives a wrong
// value and the right one to the same place.
import 'dart:async';

/// Runs [f] with a value of another type, with a list of another element type,
/// with `null` and with the right value.
void t(String name, Object? Function(dynamic) f, [dynamic right = 1]) {
  final out = <String>[];
  for (final dynamic x in <dynamic>['text', <dynamic>[], null, right]) {
    try {
      out.add('${f(x)}');
    } on TypeError {
      out.add('TypeError');
    } on NoSuchMethodError {
      // `null + 1`: on the web it is a `TypeError`.
      out.add('TypeError');
    } on StateError {
      out.add('StateError');
    }
  }
  print('$name: ${out.join(', ')}');
}

Future<void> later(String name, Future<Object?> Function(dynamic) f,
    [dynamic right = 1]) async {
  final out = <String>[];
  for (final dynamic x in <dynamic>['text', <dynamic>[], null, right]) {
    try {
      out.add('${await f(x)}');
    } on TypeError {
      out.add('TypeError');
    } on NoSuchMethodError {
      out.add('TypeError');
    }
  }
  print('$name: ${out.join(', ')}');
}

// Functions and methods, small enough to be written in place.
int short(dynamic x) => x;
int block(dynamic x) {
  return x;
}

@pragma('dart2js:prefer-inline')
@pragma('vm:prefer-inline')
int inlined(dynamic x) => x;

@pragma('dart2js:prefer-inline')
@pragma('vm:prefer-inline')
bool guarded(dynamic a, dynamic b) {
  if (identical(a, b)) return true;
  return a;
}

@pragma('dart2js:prefer-inline')
@pragma('vm:prefer-inline')
int through(int x) => x;

@pragma('dart2js:prefer-inline')
@pragma('vm:prefer-inline')
List<int> listed(dynamic x) => x;

int optional(dynamic x, [int y = 2]) => y;
int optionalOf(dynamic x) => optional(0, x);
int named({int y = 2}) => y;
int withDefault([dynamic x = 'text']) => x;
T same<T>(dynamic x) => x;
List<T> listOf<T>(dynamic x) => x;
T bounded<T extends num>(dynamic x) => x;
void nothing(dynamic x) => x;
FutureOr<int> maybe(dynamic x) => x;
Object object(dynamic x) => x;
num number(dynamic x) => x;
double real(dynamic x) => x;
int Function(int) function(dynamic x) => x;
(int, int) record(dynamic x) => x;

dynamic top;
int typedTop = 0;
int get topGetter => top;
set topSetter(dynamic x) => typedTop = x;
late int lateTop;
final Map<String, dynamic> map = <String, dynamic>{};

class C {
  static dynamic any;
  static int typed = 0;
  static int get sGetter => any;
  static set sSetter(dynamic x) => typed = x;
  static int sMethod(dynamic x) => x;

  dynamic field;
  int number = 0;
  int? nullable;
  num real = 1;
  late int later;
  List<int> list = <int>[0];
  C([this.field]);
  C.formal(this.number);
  C.initializer(dynamic x) : number = x;
  C.redirecting(dynamic x) : this.formal(x);
  factory C.factory(dynamic x) => x;

  int get getter => field;
  int get getterOfThis => this.field;
  int get getterBlock {
    return field;
  }

  int get nested => getter;
  int get sum => field + 1;
  C get chain => this;
  int get chained => chain.field;
  bool get flag => field;
  set setter(dynamic x) => number = x;
  set setterOfThis(dynamic x) => this.number = x;
  set chainedSetter(dynamic x) => chain.number = x;
  set nestedSetter(dynamic x) => setter = x;
  int method(dynamic x) => x;
  int fromField() => field;
  C self(dynamic x) => this;
  int operator [](int i) => i;
  void operator []=(int i, int x) => number = x;
  int operator +(int x) => x;
  int call(int x) => x;
}

class D extends C {
  D(dynamic x) : super.formal(x);
}

class Generic<T> {
  T? value;
  dynamic any;
  Generic([this.any]);
  T get getter => any;
  List<T> get list => any;
  set setter(dynamic x) => value = x;
  T method(dynamic x) => x;
  T local(dynamic x) {
    T y = x;
    return y;
  }
}

extension Ints on int {
  int plus(int x) => this + x;
}

extension on C {
  int get extended => field;
  set extendedSetter(dynamic x) => this.number = x;
}

extension type E(int i) {
  E.of(dynamic x) : i = x;
  int get getter => i;
  int method(dynamic x) => x;
}

enum Kind {
  a;

  int method(dynamic x) => x;
}

Iterable<int> yields(dynamic x) sync* {
  yield x;
}

Iterable<int> yieldsEach(dynamic x) sync* {
  yield* x;
}

Stream<int> streams(dynamic x) async* {
  yield x;
}

Future<int> asynchronous(dynamic x) async => x;
Future<int> asynchronousBlock(dynamic x) async {
  await null;
  return x;
}

Future<int> asynchronousFuture(dynamic x) async => await Future.value(x);

Future<void> main() async {
  t('function', short);
  t('function, called', (x) => short(x));
  t('function, block', (x) => block(x));
  t('function, inlined', (x) => inlined(x));
  t('function, guard', (x) => guarded(x, 0), true);
  t('function, argument', (x) => through(x));
  t('function, list', (x) => listed(x), <int>[1]);
  t('optional argument', (x) => optionalOf(x));
  t('named argument', (x) => named(y: x));
  t('default value', (x) => withDefault());
  t('type parameter', (x) => same<int>(x));
  t('list of a type parameter', (x) => listOf<int>(x), <int>[1]);
  t('bounded type parameter', (x) => bounded<int>(x));
  t('void', (x) {
    nothing(x);
    return 'returns';
  });
  t('FutureOr', (x) => maybe(x));
  t('Object', (x) => object(x));
  t('num', (x) => number(x));
  t('double', (x) => real(x), 1.5);
  t('function type', (x) => function(x)(1), (int x) => x);
  t('record type', (x) => record(x), (1, 2));

  t('top-level getter', (x) {
    top = x;
    return topGetter;
  });
  t('top-level variable', (x) {
    typedTop = x;
    return typedTop;
  });
  t('top-level setter', (x) {
    topSetter = x;
    return typedTop;
  });
  t('late variable', (x) {
    lateTop = x;
    return lateTop;
  });

  t('static getter', (x) {
    C.any = x;
    return C.sGetter;
  });
  t('static setter', (x) {
    C.sSetter = x;
    return C.typed;
  });
  t('static field', (x) => C.typed = x);
  t('static method', (x) => C.sMethod(x));

  t('getter', (x) => C(x).getter);
  t('getter of a variable', (x) {
    final c = C(x);
    return c.getter;
  });
  t('getter of this', (x) => C(x).getterOfThis);
  t('getter, block', (x) => C(x).getterBlock);
  t('getter, nested', (x) => C(x).nested);
  t('getter, sum', (x) => C(x).sum);
  t('getter, chain', (x) => C(x).chained);
  t('getter, bool', (x) => C(x).flag, true);
  t('getter, extension', (x) => C(x).extended);
  t('setter', (x) => (C()..setter = x).number);
  t('setter of a variable', (x) {
    final c = C();
    c.setter = x;
    return c.number;
  });
  t('setter of this', (x) => (C()..setterOfThis = x).number);
  t('setter, chain', (x) => (C()..chainedSetter = x).number);
  t('setter, nested', (x) => (C()..nestedSetter = x).number);
  t('setter, extension', (x) => (C()..extendedSetter = x).number);
  t('field', (x) => (C()..number = x).number);
  t('field, late', (x) => (C()..later = x).later);
  t('field, null-aware', (x) {
    C? c = C();
    c?.number = x;
    return c.number;
  });
  t('method', (x) => C().method(x));
  t('method, field', (x) => C(x).fromField());
  t('method, cascade', (x) => (C()..number = C().self(x).method(x)).number);
  t('initializing formal', (x) => C.formal(x).number);
  t('initializer', (x) => C.initializer(x).number);
  t('redirecting constructor', (x) => C.redirecting(x).number);
  t('super constructor', (x) => D(x).number);
  t('factory', (x) => C.factory(x).number, C(1));
  t('enum method', (x) => Kind.a.method(x));
  t('extension type', (x) => E.of(x).getter);
  t('extension type, method', (x) => E(1).method(x));
  t('extension type, argument', (x) => E(x).i);
  t('extension argument', (x) => 1.plus(x));
  t('extension override', (x) => Ints(x).plus(1));

  t('generic getter', (x) => Generic<int>(x).getter);
  t('generic list', (x) => Generic<int>(x).list, <int>[1]);
  t('generic setter', (x) => (Generic<int>()..setter = x).value);
  t('generic field', (x) => (Generic<int>()..value = x).value);
  t('generic method', (x) => Generic<int>().method(x));
  t('generic local', (x) => Generic<int>().local(x));

  t('variable', (x) {
    int y = x;
    return y;
  });
  t('variable, assigned', (x) {
    int y = 0;
    y = x;
    return y;
  });
  t('variable, captured', (x) {
    int y = 0;
    void write() => y = x;
    write();
    return y;
  });
  t('??=', (x) {
    int? y;
    y ??= x;
    return y;
  });
  t('??= of a field', (x) {
    final c = C();
    c.nullable ??= x;
    return c.nullable;
  });
  t('??', (x) {
    final int? y = null;
    final int z = y ?? x;
    return z;
  });
  t('+=', (x) {
    num y = 1;
    y += x as dynamic;
    return y;
  });
  t('+= of a field', (x) {
    final c = C();
    c.real += x as dynamic;
    return c.real;
  });
  t('+= of a dynamic', (x) {
    dynamic d = x;
    int y = 1;
    d += y;
    y = d;
    return y;
  });
  t('+= of an element', (x) {
    final l = <num>[1];
    l[0] += x as dynamic;
    return l;
  });
  t('|=', (x) {
    int y = 2;
    y |= x as dynamic;
    return y;
  });
  t('element', (x) {
    final l = <int>[1];
    l[0] = x;
    return l;
  });
  t('element of a map', (x) {
    final m = <String, int>{};
    m['a'] = x;
    return m;
  });
  t('index', (x) => <int>[7, 8][x]);
  t('operator []=', (x) => (C()..[0] = x).number);
  t('operator [], index', (x) => C()[x]);
  t('operator +', (x) => C() + x);
  t('call', (x) => C()(x));
  t('arithmetic', (x) => 1 + (x as dynamic));
  t('comparison', (x) => 1 < x);

  t('list element', (x) => <int>[x]);
  t('list spread', (x) => <int>[...x], <int>[1]);
  t('list for', (x) => <int>[for (var i = 0; i < 1; i++) x]);
  t('list if', (x) => <int>[if (x != 0) x]);
  t('set element', (x) => <int>{x});
  t('map value', (x) => <String, int>{'a': x});
  t('map key', (x) => <int, int>{x: 1});
  t('list add', (x) => <int>[]..add(x));
  t('list of a list', (x) => <List<int>>[x], <int>[1]);

  t('for-in', (x) {
    var s = 0;
    for (int y in <dynamic>[x]) s += y;
    return s;
  });
  t('for-in, variable', (x) {
    int y = 0;
    for (y in <dynamic>[x]) {}
    return y;
  });
  t('for-in, dynamic', (x) {
    var n = 0;
    for (final int y in x) n += y;
    return n;
  }, <int>[1]);
  t(
      'for-in, element',
      (x) => [
            for (int y in <dynamic>[x]) y
          ]);

  t('condition', (x) => x ? 'yes' : 'no', true);
  t('if', (x) {
    if (x) return 'yes';
    return 'no';
  }, true);
  t('while', (x) {
    while (x) return 'yes';
    return 'no';
  }, true);
  t('not', (x) => !x, true);
  t('and', (x) => true && x, true);
  t('or', (x) => false || x, true);
  t('conditional value', (x) {
    final int y = top == top ? x : 0;
    return y;
  });
  t('switch value', (x) {
    final int y = switch (1) { 1 => x, _ => 0 };
    return y;
  });
  t('throw', (x) {
    try {
      throw x;
    } on int catch (e) {
      return 'int $e';
    } on String catch (e) {
      return 'String $e';
    } on List<int> catch (e) {
      return 'List<int> $e';
    } on List catch (e) {
      return 'List $e';
    }
  });

  t('pattern, declaration', (x) {
    final (int y) = x;
    return y;
  });
  t('pattern, record', (x) {
    final (int y, _) = (x, 0) as (dynamic, int);
    return y;
  });
  t('pattern, whole record', (x) {
    final (int y, int z) = x;
    return y + z;
  }, (1, 2));
  t('pattern, list', (x) {
    final [int y] = <dynamic>[x];
    return y;
  });
  t('pattern, assignment', (x) {
    int y;
    (y, _) = (x, 0) as (dynamic, int);
    return y;
  });
  t('pattern, case', (x) => switch (x) { int y => 'int $y', _ => 'other' });
  t('pattern, case of a list',
      (x) => switch (x) { List<int> y => 'ints $y', _ => 'other' }, <int>[1]);
  t('pattern, guard', (x) => switch (1) { 1 when x => 'yes', _ => 'no' }, true);
  t('pattern, cast', (x) {
    final (y as int, _) = (x, 0) as (dynamic, int);
    return y;
  });
  t('pattern, object', (x) {
    final C(field: int y) = C(x);
    return y;
  });
  t('pattern, map', (x) {
    final {'a': int y} = <String, dynamic>{'a': x};
    return y;
  });
  t('pattern, for-in', (x) {
    var s = 0;
    for (final (int y, _) in <(dynamic, int)>[(x, 0)]) s += y;
    return s;
  });
  t('pattern, comparison', (x) => switch (x) { > 0 => 'more', _ => 'less' });

  t('closure', (x) {
    int f() => x;
    return f();
  });
  t('closure in a variable', (x) {
    final int Function() f = () => x;
    return f();
  });
  t('closure in a list', (x) => <int>[1].map<int>((_) => x).toList());
  t('closure with a block', (x) {
    final int Function(int) f = (y) {
      return x;
    };
    return f(1);
  });
  t('closure, its type', (x) {
    final int Function() f = () => x;
    final Iterable<int> Function() g = () sync* {
      yield x;
    };
    final Future<int> Function() h = () async => x;
    final List<int> Function() l = () => x;
    return [f is int Function(), g is Iterable<int> Function()].toString() +
        [h is Future<int> Function(), l is List<int> Function()].toString();
  });
  t('closure, generator', (x) {
    final Iterable<int> Function() g = () sync* {
      yield x;
    };
    return g().first;
  });
  t('fold', (x) => <int>[1].fold<int>(0, (a, b) => x));
  t('record field', (x) {
    final (int, {int b}) r = (x, b: x);
    return r;
  });
  t('string', (x) {
    final String s = x;
    return s;
  }, 'right');
  t('assert', (x) {
    map['a'] = x;
    final int y = map['a'];
    return y;
  });

  t('yield', (x) => yields(x).toList());
  t('yield*', (x) => yieldsEach(x).toList(), <int>[1]);
  await later('async', asynchronous);
  await later('async, block', asynchronousBlock);
  await later('async, await', asynchronousFuture);
  await later('async*', (x) => streams(x).toList());
  await later('await', (x) async {
    final int y = await x;
    return y;
  });
  await later('await of a future', (x) async {
    final int y = await Future<dynamic>.value(x);
    return y;
  });
  await later('await, argument', (x) async => short(await x));
  await later('await, compound', (x) async {
    num y = 1;
    y += await x as dynamic;
    return y;
  });
  await later('await for', (x) async {
    var s = 0;
    await for (int y in Stream<dynamic>.value(x)) s += y;
    return s;
  });
  await later('then', (x) => Future.value(1).then<int>((_) => x));
  await later('Completer', (x) {
    final c = Completer<int>();
    c.complete(x);
    return c.future;
  });
}
