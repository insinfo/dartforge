// diverge-ddc: gbind: igualdade de tear-offs genéricos instanciados segue o DDC (semântica web)
// Attacks: the gbind SDK patch (219d5614, sdk_patches.rs). With exactly one
// type argument the wrapper is `function(a, b)` switching on
// arguments.length (0, 1, 2, otherwise apply). Covers 0..4 positional
// arguments, optional positional with defaults (passed and omitted), named
// arguments, Function.apply (positional and named), dynamic calls, two type
// arguments (original path), instantiations of static, top-level, instance and
// local generic functions, equality, constant identity and reified types.

T id<T>(T x) => x;
String zero<T>() => '$T';
String two<T>(T a, T b) => '$T $a $b';
String three<T>(T a, T b, T c) => '$T $a $b $c';
String four<T>(T a, T b, T c, T d) => '$T $a $b $c $d';
String opt<T>(T a, [T? b, int c = 7]) => '$T $a $b $c';
String named<T>(T a, {T? b, int c = 5, required String r}) => '$T $a $b $c $r';
String pair<A, B>(A a, B b) => '$A $B $a $b';

class K {
  final String tag;
  K(this.tag);
  String m<T>(T x, [int y = 1]) => '$tag $T $x $y';
  static String s<T>(T x, T y) => 'static $T $x $y';
}

const int Function(int) constId = id<int>;
const int Function(int) constId2 = id;

void main() {
  final String Function() z = zero<int>;
  final int Function(int) i = id<int>;
  final String Function(int, int) t2 = two<int>;
  final String Function(int, int, int) t3 = three<int>;
  final String Function(int, int, int, int) t4 = four<int>;
  final String Function(int, [int?, int]) o = opt<int>;
  final String Function(int, {int? b, int c, required String r}) n = named<int>;
  final String Function(int, String) p = pair<int, String>;
  print(z());
  print(i(3));
  print(t2(1, 2));
  print(t3(1, 2, 3));
  print(t4(1, 2, 3, 4));
  print(o(1));
  print(o(1, 2));
  print(o(1, null, 3));
  print(n(1, r: 'r'));
  print(n(1, c: 9, r: 'r', b: 2));
  print(p(1, 's'));

  print(Function.apply(i, [4]));
  print(Function.apply(t3, [4, 5, 6]));
  print(Function.apply(o, [4]));
  print(Function.apply(o, [4, 5, 6]));
  print(Function.apply(n, [4], {#r: 'x', #b: 8}));
  print(Function.apply(z, []));

  dynamic d = o;
  print(d(7));
  print(d(7, 8));
  print(d(7, 8, 9));
  try {
    print(d('bad'));
  } on TypeError {
    print('TypeError');
  }
  try {
    print(d());
  } on NoSuchMethodError {
    print('NoSuchMethodError');
  }
  dynamic dn = n;
  print(dn(1, r: 'q'));
  try {
    print(dn(1));
  } on NoSuchMethodError {
    print('NoSuchMethodError');
  }

  final k1 = K('a'), k2 = K('b');
  final String Function(int, [int]) m1 = k1.m<int>;
  final String Function(int, [int]) m1b = k1.m<int>;
  final String Function(int, [int]) m2 = k2.m<int>;
  final String Function(String, [int]) m1s = k1.m<String>;
  print(m1(1));
  print(m1(1, 2));
  print(m1s('x'));
  print(m1 == m1b);
  print(m1 == m2);
  print((m1 as Object) == (m1s as Object));
  print(m1.hashCode == m1b.hashCode);
  final String Function(int, int) st = K.s<int>;
  print(st(1, 2));
  print(st == K.s<int>);

  T localId<T>(T v) => v;
  final double Function(double) ld = localId<double>;
  print(ld(1.5));

  print(identical(constId, constId2));
  print(identical(constId, id<int>));
  print(constId == i);
  print(i == (id<int>));
  print(i is int Function(int));
  print(i is String Function(String));
  print(o is String Function(int));
  print(o is String Function(int, [int?, int]));
  print(n is String Function(int, {required String r}));
  final set = <Object>{id<int>, id<int>, id<String>};
  print(set.length);
}
