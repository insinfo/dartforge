// A closure made in an instance member holds the receiver only when its body uses it: by name,
// through a member, or in a type with a type parameter of the class. A message with a closure
// that does not hold it goes, also where the object has something that cannot go.
import 'dart:isolate';

/// Sends the closure that [f] makes, and runs the copy.
Future<void> check(String name, Object? Function() f) async {
  final port = ReceivePort();
  final made = f();
  try {
    port.sendPort.send(made);
  } catch (e) {
    print('$name: refused');
    port.close();
    return;
  }
  final copy = await port.first;
  final results = [
    for (final f in [made, copy]) f is Object? Function() ? await shown(f()) : f is Object? Function(int) ? f(4) : null
  ];
  print('$name: sent, ${results[0]} ${results[1]}');
}

Future<Object?> shown(Object? made) async => switch (made) {
      Object? Function() f => await shown(f()),
      Iterable<Object?> _ => made.toList(),
      Stream<Object?> _ => await made.toList(),
      Future<Object?> _ => await made,
      Base _ => 'an object',
      _ => made,
    };

int top = 0;
T id<T>(T x) => x;

class Base {
  final Object mine;
  Base(this.mine);
  int get count => 1;
  void go() {}
  static int shared = 3;
}

class H<T> extends Base {
  H(super.mine);
  T? t;
  Object unused() => () => 1;
  Object param() => (int x) => x + 1;
  Object paramT() => (T x) => 1;
  Object returnT() => () => id<T?>(null);
  Object captured(Object b) => () => b;
  Object nullable(int? b) => () => b;
  Object two(int a, int b) => () => a + b;
  Object written(int a) => () => a++;
  Object stat() => () => Base.shared;
  Object statBare() => () => top;
  Object direct() => () {
        int f(int x) => x == 0 ? 0 : f(x - 1);
        return f(2);
      };
  Object directT() => () {
        int f(int x) => count;
        return f(2);
      };
  Object local() {
    int f(int x) => x + 1;
    return () => f(1);
  }

  Object localItself() {
    int f(int x) => x + 1;
    return f;
  }

  Object nested() => () => () => 1;
  Object nestedReads() => () => () => mine;
  Object asyncOne() => () async => 1;
  Object asyncAwait(int a) => () async {
        await null;
        return a;
      };
  Object asyncReads() => () async {
        await null;
        return count;
      };
  Object syncStar() => () sync* {
        yield 1;
      };
  Object asyncStar() => () async* {
        yield 1;
      };
  Object listOfT() => () => <T>[];
  Object listInferred() => () {
        final x = [t];
        return x;
      };
  Object isT() => (Object? x) => x is T;
  Object asT() => (Object? x) => x as T;
  Object localT() => () {
        T? x;
        return x == null;
      };
  Object localTused() => (dynamic d) {
        T x = d;
        return x;
      };
  Object typeT() => () => T;
  Object onT() => () {
        try {
          top++;
        } on T {
          top--;
        }
      };
  Object caseT() => (Object? x) => switch (x) { T _ => 1, _ => 2 };
  Object generic() => <S>(S x) => x;
  Object genericT() => <S extends T>(S x) => 1;
  Object supers() => () => super.count;
  Object tear() => () => go;
  Object forIn() => () {
        for (t in <T>[]) {}
      };
  Object lately() {
    late final int x = count;
    return () => x;
  }

  Object latelyInside() => () {
        late final int x = count;
        return x;
      };

  Object latelyNot() {
    late final int x = 4;
    return () => x;
  }

  Object defaultT() => ([List<T> x = const []]) => 1;
  Object shadow(int count) => () => count;
  Object recordT() => () => (t,);
  Object functionT() => () => (T x) => 1;
  Object instantiated() => () => id<T>;
  Object mapT() => () => <T, int>{};
  Object dead() => () {
        if (false) print(mine);
        return 1;
      };
  Object interpolated() => () => '$count';
  Object staticCall() => () => id(1);
  Object inferredCall() => () => [1].map((e) => e + 1).toList();
  Object created() => () => Base(1);
  Object createdT() => () => H<T>(1);
}

extension X on Base {
  Object ext() => () => 1;
  Object extReads() => () => count;
}

extension type E(Object o) {
  Object et() => () => 1;
  Object etReads() => () => o;
}

mixin M {
  Object get mine;
  Object mix() => () => 1;
}

class WithM with M {
  final Object mine;
  final Object made;
  Object Function() inField = () => 1;
  late final Object lateField = () => 1;
  WithM(this.mine) : made = (() => 1);
}

enum En {
  a;

  Object unused() => () => 1;
}

Future<void> main() async {
  final port = RawReceivePort();
  final h = H<int>(port);
  final all = <String, Object? Function()>{
    'unused': h.unused,
    'param': h.param,
    'paramT': h.paramT,
    'returnT': h.returnT,
    'captured': () => h.captured(1),
    'nothing captured': () => h.nullable(null),
    'two': () => h.two(1, 2),
    'written': () => h.written(1),
    'stat': h.stat,
    'statBare': h.statBare,
    'direct': h.direct,
    'directT': h.directT,
    'local': h.local,
    'localItself': h.localItself,
    'nested': h.nested,
    'nestedReads': h.nestedReads,
    'asyncOne': h.asyncOne,
    'asyncAwait': () => h.asyncAwait(1),
    'asyncReads': h.asyncReads,
    'syncStar': h.syncStar,
    'asyncStar': h.asyncStar,
    'listOfT': h.listOfT,
    'listInferred': h.listInferred,
    'isT': h.isT,
    'asT': h.asT,
    'localT': h.localT,
    'localTused': h.localTused,
    'typeT': h.typeT,
    'onT': h.onT,
    'caseT': h.caseT,
    'generic': h.generic,
    'genericT': h.genericT,
    'supers': h.supers,
    'tear': h.tear,
    'forIn': h.forIn,
    'lately': h.lately,
    'latelyInside': h.latelyInside,
    'latelyNot': h.latelyNot,
    'defaultT': h.defaultT,
    'shadow': () => h.shadow(1),
    'recordT': h.recordT,
    'functionT': h.functionT,
    'instantiated': h.instantiated,
    'mapT': h.mapT,
    'dead': h.dead,
    'interpolated': h.interpolated,
    'staticCall': h.staticCall,
    'inferredCall': h.inferredCall,
    'created': h.created,
    'createdT': h.createdT,
    'ext': h.ext,
    'extReads': h.extReads,
    'et': E(port).et,
    'etReads': E(port).etReads,
    'mix': WithM(port).mix,
    'in a field': () => WithM(port).inField,
    'in a late field': () => WithM(port).lateField,
    'in an initializer': () => WithM(port).made,
    'enum': En.a.unused,
  };
  for (final MapEntry(:key, :value) in all.entries) await check(key, value);
  final other = H<int>(1);
  print('${identical(h.unused(), h.unused())} ${h.unused() == other.unused()}');
  print('${identical(h.stat(), other.stat())} ${identical(h.captured(1), h.captured(1))} ${identical(h.listOfT(), h.listOfT())}');
  print('${identical(h.paramT(), h.paramT())} ${identical(h.asyncOne(), h.asyncOne())} ${identical(h.generic(), h.generic())}');
  for (final MapEntry(:key, :value) in all.entries) {
    final made = value();
    if (made is! Object? Function()) continue;
    final given = await shown(made());
    print('$key: ${given is ReceivePort || given is RawReceivePort ? 'the port' : given}');
  }
  Object ofNull(Object? b) => () => b;
  for (final made in [h.unused(), h.stat(), h.generic(), h.captured(1), h.nullable(null), h.nullable(1), ofNull(null), ofNull(1)]) {
    final port = ReceivePort();
    port.sendPort.send(made);
    print('the same in the message: ${identical(made, await port.first)}');
  }
  Object plain() => () => 1;
  print('${identical(plain(), plain())} ${plain() == plain()}');
  port.close();
}
