// A constructor tear-off called dynamically: without type arguments it creates an
// object with the bounds of the class, and the ones that are passed are checked
// against them.
class H<T extends num> {
  final Object? v;
  H(this.v);
  H.typed(T this.v);
  factory H.made(T v) => H<T>(v);
  factory H.sent(T v) = H<T>.typed;
  String toString() => 'H<$T>';
}

class L<T extends List<num>, U> {
  L([T? v]);
  String toString() => 'L<$T, $U>';
}

class D2<A extends num, B extends List<A>> {
  D2([B? v]);
  String toString() => 'D2<$A, $B>';
}

class C<T extends Comparable<T>> {
  C([T? v]);
  String toString() => 'C<$T>';
}

class R<T extends R<T>?> {
  R([Object? v]);
  String toString() => 'R<$T>';
}

mixin M {}

class A<T extends num> = H<T> with M;

typedef Swapped<X, Y extends num> = H<Y>;
typedef Narrow<X extends int> = H<X>;
typedef Listed<X extends num> = L<List<X>, X>;
typedef Turned<Y extends List<X>, X extends num> = D2<X, Y>;

extension type E<T extends num>(T v) {
  E.of(this.v);
  Object get made => 'E<$T>';
}

void t(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } on NoSuchMethodError {
    print('$name NoSuchMethodError');
  } on TypeError {
    print('$name TypeError');
  }
}

void main() {
  final tearOffs = <String, dynamic>{
    'H.new': H.new,
    'H.typed': H.typed,
    'H.made': H.made,
    'H.sent': H.sent,
    'A.new': A.new,
    'A.typed': A.typed,
    'Swapped.new': Swapped.new,
    'Narrow.typed': Narrow.typed,
    'E.new': E.new,
    'E.of': E.of,
  };
  tearOffs.forEach((name, f) {
    t(name, () => f(3));
    t('$name applied', () => Function.apply(f, [3]));
    t('$name double', () => f(1.5));
    t('$name String', () => f('x'));
    t('$name <int>', () => f<int>(3));
    t('$name <String>', () => f<String>('x'));
    t('$name <String> int', () => f<String>(3));
    t('$name <int, int>', () => f<int, int>(3));
    t('$name <int, String>', () => f<int, String>(3));
  });
  dynamic l = L.new, d = D2.new, c = C.new, r = R.new, q = Listed.new;
  t('L', () => l());
  t('L arg', () => l(<int>[1]));
  t('L bad', () => l(1));
  t('L <List<int>, int>', () => l<List<int>, int>());
  t('L <int, int>', () => l<int, int>());
  t('D2', () => d());
  t('D2 <int, List<int>>', () => d<int, List<int>>());
  t('D2 <int, List<num>>', () => d<int, List<num>>());
  t('C', () => c());
  t('C <int>', () => c<int>());
  t('C <num>', () => c<num>());
  t('C <Object>', () => c<Object>());
  t('R', () => r());
  t('R <Null>', () => r<Null>());
  dynamic u = Turned.new;
  t('Turned', () => u());
  t('Turned <List<int>, int>', () => u<List<int>, int>());
  t('Turned <List<num>, int>', () => u<List<num>, int>());
  t('Listed', () => q());
  t('Listed <int>', () => q<int>());
  t('Listed <String>', () => q<String>());
}
