// ddc-wrong: dartdevc 3.6.2 gives the parameter `math` the JavaScript name of the library `dart:math` (UP84); the VM and dart2js are right.
// sdk-3.14: vm-right
// A default value, the initializer of a field and the elements of a constant read the
// names of the place where they are written, not the variables, the constants and the
// parameters with those names where they are evaluated.
import 'dart:core';
import 'dart:core' as core;
import 'dart:math' as math;

const x = 1;
const text = 'v$x';
const list = <Object>[x, 'v$x', text];
const more = <Object>[...list, 'a$x'];
const set = {x, x + 1};
const map = {'k$x': x};
const flag = x == 1;
const chosen = [if (flag) 'yes' else 'no', if (x == 1) 'first' else 'second'];
const name = 'dart.library.none';
const defined = bool.hasEnvironment(name);
const environment = String.fromEnvironment(name, defaultValue: 'd$name');
const number = int.fromEnvironment(name, defaultValue: x);

T same<T>(T x) => x;
const generic = same;
String plain() => 'plain';

class A {
  const A.named([this.v = 'A']);
  final Object v;
  static const field = 'static';
  static String method() => 'method';
}

class C {
  const C(this.a, {this.b = const ['d$x'], this.c = x, this.d = 'e$x'});
  const C.positional([this.a = 'p$x', this.b = text])
      : c = x,
        d = 'i$x';
  final Object a, b, c, d;
  final Object e = 'f$x';
  final Object f = const [x, 'g$x'];
  List<Object> get all => [a, b, c, d, e, f];
}

class D extends C {
  const D(super.a, {super.b, super.c, super.d});
  const factory D.to(Object a) = D;
}

class Names {
  const Names({
    this.a = generic,
    this.b = math.pi,
    this.c = const A.named(),
    this.d = A.field,
    this.e = A.method,
    this.f = plain,
    this.g = A,
    this.h = const core.Duration(seconds: 1),
    this.i = const [A.named(x), math.e, plain, generic],
  });
  final int Function(int) a;
  final double b;
  final Object c, d, g, h;
  final String Function() e, f;
  final List<Object> i;
  List<Object> get all => [
        a(1), b, (c as A).v, d, e(), f(), g == A, h, //
        (i[0] as A).v, i[1], (i[2] as Function)(), (i[3] as Function)(2),
      ];
}

class Fields {
  Fields(int generic, String math, int A, bool plain, Object core, int x);
  final int Function(int) a = generic;
  final b = math.pi;
  final c = const A.named();
  final d = [A.field, A.method(), math.max(1, 2), plain(), 'f$x'];
  final e = A.method;
  final f = plain;
  final g = A == A;
  final h = core.int == int;
  late final i = [A.method(), math.min(3, 4), plain(), x];
  final j = [for (var i = 0; i < 2; i++) () => x + i];
  List<Object> get all =>
      [a(1), b, c.v, d, e(), f(), g, h, i, j.map((f) => f()).toList()];
}

mixin Mixed {
  final inMixin = math.sqrt(x * 2);
}

class WithMixin with Mixed {
  WithMixin(String math, int x);
}

String function(
        [String a = 'q$x', int b = x, List<Object> c = const ['s$x']]) =>
    '$a $b $c';

class Members {
  static String statics({String a = 'w$x', num b = math.pi}) => '$a $b';
  String method({String a = 'y$x', Object b = const C('z')}) =>
      '$a ${(b as C).d}';
}

String pick(Object o) => switch (o) {
      const C(x) => 'global C',
      const <int>[x] => 'global list',
      _ => 'none',
    };

typedef F = String Function([String, int, List<Object>]);

void calls() {
  print(const C('z').all);
  print(C('z').all);
  print(C.positional().all);
  print(D('z').all);
  print(D.to('z').all);
  print(Names().all);
  print(function());
  final F f = function;
  print(f());
  print(Members.statics());
  print(Members().method());
}

void constants() {
  const x = 2, text = 'other', flag = false, name = 'dart.library.core';
  const generic = 3, math = 'm', A = 4, plain = true, core = 'c';
  print([x, text, flag, name, generic, math, A, plain, core]);
  print(const C('z').all);
  print(const C.positional().all);
  print(const D('z').all);
  print(const D.to('z').all);
  print(C('z').all);
  print(C.positional().all);
  print(D('z').all);
  print(Names().all);
  print(const Names().all);
  print(Fields(generic, math, A, plain, core, x).all);
  print(WithMixin(math, x).inMixin);
  print(function());
  final F f = function;
  print(f());
  print(Members.statics());
  print(Members().method());
  print([
    const [...list],
    const {...map},
    const {...set},
    const {...set, 9}
  ]);
  print([
    const [...chosen],
    const [if (flag) 1, ...chosen, x]
  ]);
  print([
    defined,
    environment,
    number,
    const [environment, number]
  ]);
  print([
    const <Object>[...more, x],
    const {x: 'm$x'}
  ]);
  print([
    identical(const <Object>[...list], list),
    identical(const C(1), const C(x))
  ]);
  print([
    pick(const C(1)),
    pick(const C(x)),
    pick(const <int>[1]),
    pick(const <int>[x])
  ]);
  const inner = <Object>[...list, x];
  {
    const x = 7;
    print([
      const <Object>[...inner, x],
      const C(inner, b: [...list, x]).b
    ]);
    print(const C(x).all);
  }
}

void variables(int x, String text, int generic, String math, int A, bool plain,
    Object core) {
  print([x, text, generic, math, A, plain, core]);
  print(const C('z').all);
  print(C('z').all);
  print(C.positional().all);
  print(D('z').all);
  print(Names().all);
  print(Fields(generic, math, A, plain, core, x).all);
  print(function());
  print(Members.statics());
  print(Members().method());
  print([
    const [...list],
    const {...map}
  ]);
  String local([String a = 'local', Object b = const C('z')]) =>
      '$a $x ${(b as C).b} ${Names().b}';
  print([
    local(),
    [0].map((_) => local()).first
  ]);
}

class T {}

class S {}

X id<X>(X x) => x;

class Box<X> {
  const Box([this.v]);
  final Object? v;
  Type get type => X;
}

const boxes = <Object>[Box<T>(id<T>), T, Box<T>, List<T>, id<T>];

class Types {
  Types(
      {this.a = Box<T>,
      this.b = const Box<T>(id<T>),
      this.c = T,
      this.d = id<T>});
  final Object a, b, c, d;
  final Object e = Box<T>, f = Box<T>(), g = <T>[], h = const Box<T>(id<T>);
  final Object i = () => <S>[];
  List<Object> get all => [
        a == Box<T>, (b as Box).type == T, c == T, d is T Function(T), //
        e == Box<T>, (f as Box).type == T, g is List<T>,
        (h as Box).type == T, //
        (i as Function)() is List<S>,
      ];
}

/// The type variables have the names of the classes.
class TypeVariables<T> {
  Object all([Object f = List<S>]) => [f == List<S>, Types().all, spread()];
  static Object ofStatic<T, S>() {
    List<Object> closure<T>() => [Types().all, TypeVariables<int>().all()];
    return [Types().all, spread(), closure<double>()];
  }

  static Object spread<T>() {
    final all = const <Object>[...boxes];
    return [
      all[1] == T,
      all[2] == Box<T>,
      all[3] == List<T>,
      all[4] is T Function(T)
    ];
  }
}

void main() {
  calls();
  constants();
  variables(5, 'variable', 6, 'm', 7, true, 'c');
  print(TypeVariables<int>().all());
  print(TypeVariables.ofStatic<String, int>());
  print(TypeVariables.spread<T>());
}
