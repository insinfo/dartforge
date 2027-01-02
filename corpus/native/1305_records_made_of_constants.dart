// A record written without `const` is one object when each of its fields names a constant, a
// type or a function, is `const` or is a symbol. A literal number, text, `bool` or `null` is
// not enough, nor are fields written in another order.
import 'dart:core' as core;
import 'dart:core';

const n = 7;
const s = 'a';
const dynamic any = 1;
const Function held = top;

enum E { a, b }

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
}

class Callable {
  const Callable();
  int call() => 1;
}

const callable = Callable();

extension type const Id(int it) {}
extension Ext on int {
  static const e = 4;
}
mixin M {}
typedef F<X> = List<X>;

int top() => 1;
T same<T>(T x) => x;

Object typeOf<T>() => (T, n);
Object listOf<T>() => (List<T>, n);
Object instantiated<T>() {
  T Function(T) f(T Function(T) x) => x;
  (T Function(T), int) r = (same, n);
  f(r.$1);
  return r;
}

(String, int) cast() => (any, n);
(int, int) castThatHolds() => (any, n);
(int Function(), int) called() => (callable, n);

void main() {
  const local = [1];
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
    'a final': () => (C.stored, n),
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
  };
  forms.forEach((name, make) {
    final one = make(), other = make();
    print('$name: ${identical(one, other)} ${one == other}');
  });
  print(identical((int, n), const (int, n)));
  print(identical((int, n), (core.int, 7)));
  print([typeOf<int>(), typeOf<String>(), listOf<int>(), listOf<String>()]);
  try {
    print(cast());
  } on TypeError {
    print('TypeError');
  }
  // The fields read back.
  final (a, b) = (E.a, n);
  print('$a $b ${(n, s).$1 + 1} ${(x: E.b, y: n).x.index}');
  print(switch ((E.a, n)) { (E.a, 7) => 'found', _ => 'no' });
}
