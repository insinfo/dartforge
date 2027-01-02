// diverge-ddc: the DDC reads a constant that is an object from its variable, so a record with the name of one is another each time
// prod-follows-vm: the dart2js also evaluates a literal, an operation and a cast, and its `(1, 2)` is one object
// A record written without `const` is one object when each of its fields is a constant for
// the front end: the name of one, a type, a function, a symbol, or what has `const`.
import 'dart:async';
import 'dart:core' as core;
import 'dart:core';
import 'dart:math' as math;
import 'dart:math' show pi;
import 'dart:typed_data';

const n = 7;
const s = 'a';
const long = 'a text of thirty-two or more letters';
const num m = 7;
const double d = 1.5;
const Object o = 'a';
const Object p = E.a;
const dynamic any = 1;
const String? maybe = null;
const int? number = 3;
const FutureOr<int> future = 1;
const Function held = top;
const generic = same;
const ofType = int;

enum E {
  a,
  b;

  static const c = a;
  static E get g => a;
}

enum G<T> { x<int>(), y<String>() }

class C<T> {
  const C([this.x]);
  const C.named(this.x);
  final Object? x;
  static const k = 3;
  static int plus(int a) => a + 1;
  static int get computed => 1;
  static final int stored = 1;

  Object ofClass() => (C<T>, n);
  Object tearOff() => (C<T>.named, n);
  Object bare() => (C, n);
  Object bareNew() => (C.new, n);
  Object names() => (k, plus);
  Object method() => (bare, n);
  Object types() => (List<T Function(T)>, List<S Function<S>(S)>);
  Object closedType() => (List<S Function<S>(S)>, n);
}

class Callable {
  const Callable();
  int call() => 1;
}

const callable = Callable();

typedef A = C<int>;
typedef B<X> = C<X>;
typedef F<X> = List<X>;

extension type const Id(int it) {
  static const k = 1;
  static int f() => 1;
}

const Id id = Id(1);

extension type const Gen<T>(T it) {}

extension Ext on int {
  static const e = 4;
  static int f(int a) => a;
}

mixin M {
  static int f() => 1;
}

int top() => 1;
int get getter => 1;
final stored = 3;
T same<T>(T x) => x;

Object typeOf<T>() => (T, n);
Object listOf<T>() => (List<T>, n);
Object instantiated<T>() {
  T Function(T) f(T Function(T) x) => x;
  (T Function(T), int) r = (same, n);
  f(r.$1);
  return r;
}

(int Function(int), int) instantiatedConstant() => (generic, n);
(int, int) castThatHolds() => (any, n);
(Object, int) castToObject() => (any, n);
(Object?, int) anyObject() => (any, n);
({Object? x, int y}) anyNamed() => (x: any, y: n);
(FutureOr<int>, int) aFuture() => (future, n);
(int Function(), int) called() => (callable, n);
(Object, int) asObject() => (n, n);
(double, int) toDouble() => (1, n);

void main() {
  int function(int x) => x;
  const local = [1];
  const inner = (1, 2), text = 'x';
  final variable = n;
  final forms = <String, Object Function()>{
    'types': () => (int, String),
    'variables': () => (n, s),
    'values of an enum': () => (E.a, E.b),
    'the list of an enum': () => (E.values, E.values),
    'a literal': () => (int, 1),
    'literals': () => (1, 2),
    'texts': () => ('a', 'b'),
    'null and true': () => (null, true),
    'a name and a literal': () => (n, 1),
    'named': () => (a: int, b: String),
    'none': () => (),
    'in the order of the object': () => (E.a, a: s, b: n),
    'another order': () => (E.a, b: n, a: s),
    'a named one first': () => (a: s, E.a),
    'a named literal': () => (E.a, a: 1),
    'functions': () => (top, C.plus, core.identical),
    'an instantiation': () => (same<int>, n),
    'constructors': () => (C<int>.new, C<int>.named, C.new),
    'generic types': () => (List<int>, C<String>, F<int>, F),
    'a record of types': () => ((int, String), n),
    'a record of literals': () => ((1, 2), n),
    'const': () => (const [1], const {}, const C(1), const (1, 2)),
    'a constructor without const': () => (C(1), n),
    'a list without const': () => ([], n),
    'symbols': () => (#a, #b),
    'a local constant': () => (local, n),
    'a local variable': () => (variable, n),
    'members': () => (C.k, Ext.e, core.int),
    'a getter': () => (C.computed, n),
    'a final': () => (stored, n),
    'an operation': () => (n + 1, n),
    'a negative number': () => (-1, n),
    'a text with a constant': () => ('$n$s', '${1}', n),
    'a text with an enum': () => ('${E.a}', n),
    'a text with an operation': () => ('${n + 1}', n),
    'adjacent texts': () => ('a' 'b', n),
    'parentheses': () => ((n), (E.a)),
    'a type parameter': typeOf<int>,
    'a type with a parameter': listOf<int>,
    'an instantiation with a parameter': instantiated<int>,
    'of a class': const C<int>().ofClass,
    'a tear-off of a class': const C<int>().tearOff,
    'an object with call': called,
    'the object itself': () => (callable, n),
    'a function in a constant': () => (held, n),
    'dynamic': () => (any, n),
    'dynamic that fits': castThatHolds,
    'an extension type': () => (const Id(1), Id, M),
    'a condition': () => (n == 7 ? n : 1, n),
    'empty text': () => ('', n),
    'raw text': () => (r'$a', n),
    'one name in a text': () => ('$n', n),
    'one literal in a text': () => ('${'a'}', n),
    'a literal and a text': () => ('${'a'}b', n),
    'a num in a text': () => ('$m', n),
    'a double in a text': () => ('$d', n),
    'an Object in a text': () => ('$o', n),
    'an enum as Object in a text': () => ('$p', n),
    'a dynamic in a text': () => ('$any', n),
    'null in a text': () => ('$maybe', n),
    'a record in a text': () => ('$inner', n),
    'a local text': () => ('$text$text', text),
    'a static of an enum': () => (E.c, n),
    'a getter of an enum': () => (E.g, n),
    'the index': () => (E.a.index, n),
    'a length': () => (text.length, n),
    'a generic enum': () => (G.x, G.y),
    'alias': () => (A.new, A.named, A),
    'generic alias': () => (B.new, B<int>.named, B<int>),
    'alias of a static': () => (C.k, C.plus),
    'extension type': () => (Id.k, Id.f, Id),
    'generic extension type': () => (Gen<int>, Gen, Gen<int>.new),
    'const extension type': () => (const Gen(1), n),
    'extension': () => (Ext.f, Ext.e),
    'mixin': () => (M.f, M),
    'prefix': () => (math.pi, math.max, math.Random, pi),
    'a local function': () => (function, n),
    'a top getter': () => (getter, n),
    'a cast': () => (n as int, n),
    'a local record': () => (inner, n),
    'the parentheses': () => (((n)), (E.a), ('$n')),
    'parentheses around a literal': () => ((1), n),
    'a negated bool': () => (!true, n),
    'nested': () => (a: (b: (c: n)), z: [1, 2] == [1, 2] ? 1 : 2),
    'nested constants': () => (a: (b: (c: n)), z: (E.a, int)),
    'nested in another order': () => ((b: n, a: n), n),
    'in a list': () => ([(n, int)].first,),
    'the SDK': () => (Endian.little, Endian.big, double.infinity, int.parse),
    'the values of the SDK': () => (Duration.zero, Duration.secondsPerDay),
    'bare class': const C<int>().bare,
    'bare new': const C<int>().bareNew,
    'a method': const C<int>().method,
    'a function type': const C<int>().types,
    'a closed function type': const C<int>().closedType,
    'an operator': () => (maybe ?? 'a', n),
    'print and main': () => (print, main),
    'names inside the class': const C<int>().names,
    'a long text': () => (long, n),
    'a type in a constant': () => (ofType, n),
    'a nullable number in a text': () => ('$number', n),
    'an extension type in a text': () => ('$id', n),
    'a literal between parentheses in a text': () => ('${('a')}', n),
    'an instantiated constant': () => (generic<int>, n),
    'a constant that the context instantiates': instantiatedConstant,
    'dynamic to Object': castToObject,
    'dynamic to Object?': anyObject,
    'dynamic to Object? by name': anyNamed,
    'a FutureOr': aFuture,
    'a constant as Object': asObject,
    'an int as a double': toDouble,
  };
  forms.forEach((name, make) {
    final one = make(), other = make();
    print('$name: ${identical(one, other)} ${one == other}');
  });
  print(identical((int, n), const (int, n)));
  print(identical((int, n), (core.int, 7)));
  print([typeOf<int>(), typeOf<String>(), listOf<int>(), listOf<String>()]);
  for (var i = 0; i < 2; i++) {
    const times = 2;
    print(((n, times).$2 * i, (i, n), (text, E.b)));
  }
  // The fields read back.
  final (a, b) = (E.a, n);
  print('$a $b ${(n, s).$1 + 1} ${(x: E.b, y: n).x.index} ${(b: n, a: s).a}');
  print(switch ((E.a, n)) { (E.a, 7) => 'found', _ => 'no' });
}
