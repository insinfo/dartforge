// In an instance member of an extension, a name that the lexical scope does not have is a
// member of `this`, whatever the type after `on` is: `Function`, a function, a record,
// `dynamic` or a type variable with any of them as its bound.

typedef F = int Function(int);
typedef G = String Function<T>(T);
typedef Negative = int Function(num);
typedef Text = String Function();
typedef Shown = String Function(int);
typedef R = (int Function(int), {String Function(int) n});

/// The name of the type that the inference gives to [x].
String type<T>(T x) {
  const names = <(Type, String)>[
    (int, 'int'),
    (num, 'num'),
    (double, 'double'),
    (String, 'String'),
    (bool, 'bool'), //
    (Type, 'Type'),
    (Function, 'Function'),
    (F, 'F'),
    (dynamic, 'dynamic'),
    (Object, 'Object'),
    (Negative, 'Negative'), (Text, 'Text'), (Shown, 'Shown'),
    (List<int>, 'List<int>'),
    (List<String>, 'List<String>'),
    (List<F>, 'List<F>'),
    (List<Function>, 'List<Function>'), (List<dynamic>, 'List<dynamic>'),
    (List<Negative>, 'List<Negative>'),
  ];
  for (final (t, name) in names) {
    if (t == T) return name;
  }
  return 'another';
}

extension OnFunction on Function {
  Object? run() => call(3);
  Object? torn() {
    final g = call;
    return g(4);
  }

  Object? cascade() => (call..toString())(5);
  List<Object?> inside() => [1, 2].map((x) => call(x)).toList();
  List<Object?> applied() =>
      [1, 2].map((x) => Function.apply(call, [x])).toList();
  List<Object?> seen() => [call is F, call == this, hashCode == this.hashCode];
  List<String> types() => [
        type(call),
        type([call]),
        type(call(3)),
        type(hashCode),
        type(toString()),
      ];
}

extension OnF on F {
  int run() => call(3);
  int torn() {
    final g = call;
    return g(4);
  }

  F get self => call;
  List<int> given() => [1, 2].map(call).toList();
  Future<int> later() async {
    final x = await Future.value(8);
    return call(x);
  }

  Iterable<int> each() sync* {
    yield call(1);
    yield call(2);
  }

  List<String> types() => [
        type(call),
        type([call]),
        type(call(3)),
        type([call(3)]),
      ];
}

extension OnG on G {
  String run() => call('a') + call<num>(1);
  String torn() {
    final String Function(int) g = call;
    return g(4);
  }
}

extension OnAnyFunction<W extends Function> on W {
  Object? run() => call(3);
  Object? torn() {
    final g = call;
    return g(4);
  }

  List<String> types() => [
        type(call),
        type([call]),
        type(this.call),
        type(call(3)),
      ];
}

extension OnAnyF<X extends F> on X {
  int run() => call(3);
  int torn() {
    final g = call;
    return g(4);
  }

  X get self => call;
  List<String> types() => [
        type(call),
        type([call]),
        type(this.call),
        type([call(3)]),
      ];
}

String bound<T extends F>(T x) => '${type(x.call)} ${type(x.call(1))}';
String promoted<T>(T x) => x is F ? '${type(x.call)} ${type(x.call(1))}' : '';

extension OnRecord on R {
  List<Object?> run() => [$1(1), n(2), n(length(n(3)))];
  List<Object?> inside() => [1, 2].map((x) => '${$1(x)} ${n(x)}').toList();
  List<Object?> torn() {
    final (f, g) = ($1, n);
    return [f(5), g(6), identical($1, this.$1), hashCode == this.hashCode];
  }

  List<String> types() => [
        type($1(1)),
        type([$1(1)]),
        type(n(1)),
        type([n(1)]),
        type($1),
        type(n),
      ];
}

extension OnAnyRecord<Q extends R> on Q {
  List<Object?> run() => [$1(1), n(2)];
  List<String> types() => [
        type([$1(1)]),
        type([n(1)]),
        type($1),
        type(toString()),
      ];
}

int length(String s) => s.length;

class A {
  dynamic foo = 1;
  dynamic _own = 2;
  int count = 0;
  dynamic fun = (int x) => x * 10;
  T id<T>(T x) => x;
  int add(int x, {int by = 0}) => x + by;
  int Function(int) get twice => (x) => x * 2;
  String call(int x) => 'called $x';
  @override
  String toString({int x = 0}) => 'A$x';
  @override
  dynamic noSuchMethod(Invocation i, [int k = 0]) => k > 0
      ? 'given $k'
      : '${i.isGetter} ${i.memberName == #missing} ${i.positionalArguments}';
}

int top = 0;
int get shared => ++top;

extension OnDynamic on dynamic {
  List<Object?> written() {
    foo = 5;
    foo += 2;
    final before = foo++;
    final after = --foo;
    foo ??= 3;
    final kept = foo;
    foo = null;
    foo ??= 9;
    final given = foo = 4;
    for (foo in [7, 8]) {}
    _own += 1;
    count++;
    return [before, after, kept, given, foo, _own, count, foo..toString()];
  }

  List<Object?> called() => [
        fun(4),
        call(2),
        id<num>(3),
        add(1, by: 2),
        twice(6),
        shared,
      ];
  List<Object?> missed() => [missing, missing(1), _absent(2)];
  List<Object?> inside() => [
        for (final x in [1, 2]) () => foo + x,
      ].map((f) => f()).toList();
  void writeInside(List<int> l) => l.forEach((x) => foo = x);
  Object? local() {
    int f(int n) => n == 0 ? foo : f(n - 1);
    return f(2);
  }

  Object? torn() {
    final c = call;
    return c(6);
  }

  Object? shown() {
    final top = foo;
    return '$top $foo ${foo.runtimeType == int}';
  }

  Future<Object?> later() async {
    foo = await Future.value(11);
    return foo;
  }

  List<Object?> ofObject() => [
        toString(),
        toString(x: 3),
        noSuchMethod(Invocation.getter(#a), 4),
      ];
  List<String> types() => [
        type(hashCode),
        type(toString()),
        type(runtimeType),
        type(toString),
        type(toString(x: 3)), //
        type(foo), type(add(1)), type([hashCode]),
      ];
}

extension OnAnyDynamic<T extends dynamic> on T {
  List<Object?> run() {
    foo = 6;
    foo++;
    return [foo, foo is T, call(1), add(2), toString()];
  }

  Object? callIt() => call(1);
  List<String> types() => [
        type(hashCode),
        type(toString()),
        type(foo),
        type([add(1)]),
      ];
}

extension OnA<T extends A> on T {
  List<Object?> run() => [add(1, by: 2), id(3), twice(4)];
  List<String> types() => [
        type(add(1)),
        type([add(1)]),
        type(id<num>(3)),
        type(twice(4)),
      ];
}

extension OnInt<T extends int> on T {
  List<String> types() => [
        type(abs()),
        type([abs()]),
        type(toDouble()),
        type(compareTo(1)),
        type(clamp(1, 2)),
        type(remainder(2)),
      ];
}

extension OnList<E, T extends List<E>> on T {
  List<Object?> run() => [
        sublist(1),
        indexOf(last),
        map((x) => '<$x>').toList(),
      ];
  List<String> types() => [
        type(indexOf(last)),
        type(map((x) => '$x').toList()),
        type([first]),
      ];
}

extension OnNever on Never {
  void none() {
    foo;
    foo(1);
    foo = 1;
    foo += 2;
    toString();
  }
}

// An extension on any type does not hide the field of a record.
typedef Label = ({String label});
typedef Work = ({int Function(int) work});

extension OnAny<T> on T {
  String get label => 'extension';
  String work(int x) => 'extension';
}

extension OnLabel<Q extends Label> on Q {
  List<Object?> run() => [
        label,
        this.label,
        [1].map((_) => label).first
      ];
}

extension OnWork on Work {
  List<Object?> run() => [work(4), this.work(4), work is F];
}

extension OnAnyWork<Q extends Work> on Q {
  List<Object?> run() => [work(4), this.work(4), work is F];
}

List<Object?> fields<Q extends Label, N extends Label?, W extends Work>(
  Q q,
  N n,
  W w,
) =>
    [q.label, n?.label, n.label, w.work(5), w.work is F, 1.label];

int neg(int x) => -x;
int negative(num x) => -(x as int);
String show<T>(T x) => '<$x>';

Future<void> main() async {
  final Function f = neg;
  print([
    OnFunction(f).run(),
    OnFunction(f).torn(),
    f.cascade(),
    OnFunction(f).inside(),
  ]);
  print([f.applied(), f.seen()]);
  print(OnFunction(f).types());
  print([
    OnF(neg).run(),
    OnF(neg).torn(),
    OnF(neg).self(7),
    neg.given(),
    neg.each().toList(),
  ]);
  print([await neg.later(), OnF(neg).types()]);
  print([OnG(show).run(), OnG(show).torn()]);
  print([OnAnyFunction(negative).run(), OnAnyFunction(negative).torn()]);
  print(OnAnyFunction(negative).types());
  print([
    OnAnyF(negative).run(),
    OnAnyF(negative).torn(),
    OnAnyF(negative).self(2.5.ceil()),
  ]);
  print(OnAnyF(negative).types());
  print([bound(negative), promoted<Object>(negative)]);

  final record = ((int x) => -x, n: (int x) => 's$x');
  print([
    OnRecord(record).run(),
    OnRecord(record).inside(),
    OnRecord(record).torn(),
  ]);
  print(OnRecord(record).types());
  print([OnAnyRecord(record).run(), OnAnyRecord(record).types()]);

  const label = (label: 'field');
  final work = (work: (int x) => x * 2);
  print([OnLabel(label).run(), OnWork(work).run(), OnAnyWork(work).run()]);
  print(fields(label, label, work));

  final a = A();
  print(OnDynamic(a).written());
  print(OnDynamic(a).called());
  print(OnDynamic(a).missed());
  print(OnDynamic(a).inside());
  OnDynamic(a).writeInside([3, 4]);
  print([OnDynamic(a).local(), OnDynamic(a).torn(), OnDynamic(a).shown()]);
  print([await OnDynamic(a).later(), OnDynamic(a).ofObject()]);
  print(OnDynamic(a).types());
  print([OnAnyDynamic<A>(a).run(), OnAnyDynamic<A>(a).types()]);
  final dynamic closure = (int x) => x + 1;
  print([OnDynamic(closure).torn(), OnAnyDynamic<dynamic>(closure).callIt()]);
  for (final Object? o in [3, 's', null]) {
    try {
      print(OnDynamic(o).inside());
    } on NoSuchMethodError {
      print('NoSuchMethodError');
    }
    try {
      print(OnDynamic(o).written());
    } on NoSuchMethodError {
      print('NoSuchMethodError');
    }
  }

  print([OnA(a).run(), OnA(a).types()]);
  print([
    (-3).types(),
    OnList([1, 2, 3]).run(),
    OnList([1, 2, 3]).types(),
  ]);
  final Object never = (Never x) => OnNever(x).none();
  print(never is Function);
}
