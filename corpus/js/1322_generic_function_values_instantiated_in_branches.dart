// sdk-wrong: UP63, language specification, "Generic Function Instantiation": a branch of `?:`, `??` or of a `switch` expression whose type is a generic function type is instantiated by its context, also when it is not the name of a function. The front end refuses these branches: VM, dart2js and dartdevc, 3.6.2 and 3.14.5. Each line is what the same branch gives when it is converted alone where `F` is expected, which the front end accepts: a constant variable gives a constant, a field, a getter or `alias!` a new function, and `c ? alias : alias` stays one instantiation of the whole.
typedef F = int Function(int);
typedef G = T Function<T>(T);

T id<T>(T x) => x;
int inc(int x) => x + 1;
const alias = id;
final G fin = id;
G get getter => id;
F? n;
Object ob = id;

class O {
  G fld = id;
}

final o = O();
// variable
F f0(bool c, bool d, int k) => c ? alias : id;
// variable, other side
F f1(bool c, bool d, int k) => c ? id : alias;
// plain function
F f2(bool c, bool d, int k) => c ? alias : inc;
// field
F f3(bool c, bool d, int k) => c ? o.fld : id;
// getter
F f4(bool c, bool d, int k) => c ? getter : id;
// final
F f5(bool c, bool d, int k) => c ? fin : id;
// parentheses
F f6(bool c, bool d, int k) => c ? (alias) : id;
// null assertion
F f7(bool c, bool d, int k) => c ? alias! : id;
// cast
F f8(bool c, bool d, int k) => c ? (ob as G) : id;
// cascade
F f9(bool c, bool d, int k) => c ? (alias..hashCode) : id;
// nested, same
F f10(bool c, bool d, int k) => c ? (d ? alias : alias) : id;
// nested, else
F f11(bool c, bool d, int k) => c ? inc : d ? alias : id;
// null assertion of the whole
F f12(bool c, bool d, int k) => (c ? alias : id)!;
// cascade on the whole
F f13(bool c, bool d, int k) => (c ? alias : id)..hashCode;
// if null
F f14(bool c, bool d, int k) => n ?? alias;
// switch
F f15(bool c, bool d, int k) => switch (k) { 0 => alias, 1 => fin, _ => id };

// Both sides the same variable: the front end accepts it and instantiates the
// whole once, which is not a constant.
F same(bool c) => c ? alias : alias;

// In constants: the instantiation of `alias` is a constant.
const F k1 = true ? alias : id;
const F k2 = false ? id : alias;

// The operand of `await`: the value of type `G` is instantiated after it.
final Future<G> fut = Future.value(id);
Future<F> aw(bool c) async {
  F r = c ? await fut : id;
  return r;
}

// Accepted by the front end too, each branch instantiated: the operand of
// `await` and the value of an `async` function.
Future<F> awaitWhole(bool c) async {
  F r = await (c ? alias : id);
  return r;
}
Future<F> asyncValue(bool c) async => c ? alias : id;
Future<F> asyncReturn(bool c) async {
  return c ? alias : id;
}

// Accepted by the front end, which converts the whole: not instantiated. A
// promoted local takes the value of type `Function`, written to an `Object`;
// a branch under a `dynamic` one fails the cast of the whole.
int same2(int x) => x;
bool promotedLocal(bool c) {
  Object o = same2;
  if (o is F) {
    o = c ? alias : id;
    return o is F;
  }
  return true;
}
String underDynamic(bool c) {
  dynamic d = same2;
  try {
    F f = c ? (c ? alias : id) : d;
    return '${f(1)}';
  } on TypeError {
    return 'TypeError';
  }
}
String ifNullDynamic(bool c) {
  dynamic n;
  try {
    F f = n ?? (c ? alias : id);
    return '${f(1)}';
  } on TypeError {
    return 'TypeError';
  }
}

String show(F Function(bool, bool, int) f, bool c, bool d, int k) {
  final a = f(c, d, k), b = f(c, d, k);
  return '${a(20)} ${a is G} ${identical(a, b)} ${a == b}';
}

Future<void> main() async {
  print('variable true true 0: ${show(f0, true, true, 0)}');
  print('variable false false 0: ${show(f0, false, false, 0)}');
  print('variable, other side true true 0: ${show(f1, true, true, 0)}');
  print('variable, other side false false 0: ${show(f1, false, false, 0)}');
  print('plain function true true 0: ${show(f2, true, true, 0)}');
  print('plain function false false 0: ${show(f2, false, false, 0)}');
  print('field true true 0: ${show(f3, true, true, 0)}');
  print('field false false 0: ${show(f3, false, false, 0)}');
  print('getter true true 0: ${show(f4, true, true, 0)}');
  print('getter false false 0: ${show(f4, false, false, 0)}');
  print('final true true 0: ${show(f5, true, true, 0)}');
  print('final false false 0: ${show(f5, false, false, 0)}');
  print('parentheses true true 0: ${show(f6, true, true, 0)}');
  print('parentheses false false 0: ${show(f6, false, false, 0)}');
  print('null assertion true true 0: ${show(f7, true, true, 0)}');
  print('null assertion false false 0: ${show(f7, false, false, 0)}');
  print('cast true true 0: ${show(f8, true, true, 0)}');
  print('cast false false 0: ${show(f8, false, false, 0)}');
  print('cascade true true 0: ${show(f9, true, true, 0)}');
  print('cascade false false 0: ${show(f9, false, false, 0)}');
  print('nested, same true true 0: ${show(f10, true, true, 0)}');
  print('nested, same false false 0: ${show(f10, false, false, 0)}');
  print('nested, else true false 0: ${show(f11, true, false, 0)}');
  print('nested, else false true 0: ${show(f11, false, true, 0)}');
  print('nested, else false false 0: ${show(f11, false, false, 0)}');
  print('null assertion of the whole true true 0: ${show(f12, true, true, 0)}');
  print('null assertion of the whole false false 0: ${show(f12, false, false, 0)}');
  print('cascade on the whole true true 0: ${show(f13, true, true, 0)}');
  print('cascade on the whole false false 0: ${show(f13, false, false, 0)}');
  print('if null true false 0: ${show(f14, true, false, 0)}');
  print('switch true false 0: ${show(f15, true, false, 0)}');
  print('switch true false 1: ${show(f15, true, false, 1)}');
  print('switch true false 2: ${show(f15, true, false, 2)}');
  print('same: ${show((c, d, k) => same(c), true, false, 0)}');
  print('constants: ${k1(1)} ${k2(2)} ${identical(k1, k2)} ${identical(k1, f0(true, false, 0))}');
  print('whole: ${promotedLocal(true)} ${underDynamic(true)} ${underDynamic(false)} ${ifNullDynamic(true)}');
  for (final c in [true, false]) {
    final a = await aw(c), b = await aw(c);
    print('await $c: ${a(20)} ${a is G} ${identical(a, b)} ${a == b}');
  }
  for (final c in [true, false]) {
    final a = await awaitWhole(c), b = await asyncValue(c), r = await asyncReturn(c);
    print('async $c: ${a(20)} ${b(20)} ${r(20)} ${a is G} ${b is G} ${r is G} ${identical(a, alias)} ${identical(b, alias)}');
  }
}
