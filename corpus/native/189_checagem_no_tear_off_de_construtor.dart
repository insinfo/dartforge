// A constructor torn off and called through `dynamic` or `Function.apply`
// checks each argument against its parameter, with the type arguments of the
// instantiation — also when a mixin application or an alias forwards them.
class P {
  final String s;
  P(this.s);
  P.named({required this.s, int? n});
  P.opt([this.s = 'default', num n = 1]);
  factory P.make(List<int> l) => P('${l.length}');
  factory P.redirect(String s) = P;
  factory P.redirectNamed({String s}) = PDefault;
}

class PDefault extends P {
  PDefault({String s = 'target'}) : super(s);
}

class Q {
  final num n;
  Q(this.n);
  Q.object(Object o) : n = 1;
  Q.any(Object? o, dynamic d) : n = 2;
}

class G<T> {
  final T v;
  G(this.v);
  G.list(List<T> l) : v = l.first;
  G.function(T Function(T) f, T x) : v = f(x);
  factory G.make(T v) => G(v);
}

mixin M {}
class H<T> = G<T> with M;
class J<T> = G<List<T>> with M;
class K = G<int> with M;

class Bound<T extends num> {
  final T v;
  Bound(this.v);
}

typedef Lists<T> = G<List<T>>;
typedef Swap<A, B> = Two<B, A>;

class Two<A, B> {
  final A a;
  final B b;
  Two(this.a, this.b);
}

extension type X(int i) {
  X.twice(int a) : i = a * 2;
}
extension type E<T>(T v) {
  E.first(List<T> l) : v = l.first;
}
extension type W(X x) {}
typedef ELists<T> = E<List<T>>;

void t(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } on TypeError {
    print('$name type error');
  } on NoSuchMethodError {
    print('$name no such method');
  }
}

G<T> inside<T>(Object? v) => (G<T>.new as dynamic)(v);
E<T> insideE<T>(Object? v) => (E<T>.new as dynamic)(v);

void main() {
  t('P', () => (P.new as dynamic)(1));
  t('P ok', () => (P.new as dynamic)('a').s);
  t('P null', () => (P.new as dynamic)(null));
  t('P.named', () => (P.named as dynamic)(s: 1));
  t('P.named n', () => (P.named as dynamic)(s: 'a', n: null).s);
  t('P.named missing', () => (P.named as dynamic)());
  t('P.opt', () => (P.opt as dynamic)().s);
  t('P.opt 2', () => (P.opt as dynamic)('x', 'y').s);
  t('P.make', () => (P.make as dynamic)(<String>[]));
  t('P.make ok', () => (P.make as dynamic)(<int>[1, 2]).s);
  t('P.redirect', () => (P.redirect as dynamic)(3));
  t('P.redirectNamed', () => (P.redirectNamed as dynamic)().s);
  t('P.redirectNamed 2', () => (P.redirectNamed as dynamic)(s: 2).s);
  t('apply', () => Function.apply(P.new, [1]));
  t('apply ok', () => Function.apply(P.named, [], {#s: 'k'}).s);
  t('Q', () => (Q.new as dynamic)('x'));
  t('Q ok', () => (Q.new as dynamic)(2.5).n);
  t('Q.object', () => (Q.object as dynamic)(null));
  t('Q.any', () => (Q.any as dynamic)(null, null).n);

  t('G<int>', () => (G<int>.new as dynamic)('x'));
  t('G<int> ok', () => (G<int>.new as dynamic)(4));
  t('G<int?>', () => (G<int?>.new as dynamic)(null));
  t('G<int> extra', () => (G<int>.new as dynamic)<int>(4));
  t('G.list', () => (G<int>.list as dynamic)(<String>['a']));
  t('G.list ok', () => (G<num>.list as dynamic)(<int>[7]).v);
  t('G.function', () => (G<int>.function as dynamic)((String s) => s, 1));
  t('G.function ok', () => (G<int>.function as dynamic)((int s) => s + 1, 1).v);
  t('G.make', () => (G<int>.make as dynamic)('x'));
  final g = G.new, h = H.new, two = Swap.new, lists = Lists.new;
  t('g<int>', () => (g as dynamic)<int>('x'));
  t('g<int> ok', () => (g as dynamic)<int>(5));
  t('g', () => (g as dynamic)('x').v);
  t('inside', () => inside<int>('x'));
  t('inside ok', () => inside<String>('x'));

  t('H', () => (H<int>.new as dynamic)('x'));
  t('H.list', () => (H<int>.list as dynamic)(<int>[3]));
  t('h<int>', () => (h as dynamic)<int>('x'));
  t('h<int> ok', () => (h as dynamic)<int>(1));
  t('J', () => (J<int>.new as dynamic)(<String>[]));
  t('J ok', () => (J<int>.new as dynamic)(<int>[]));
  t('J.list', () => (J<int>.list as dynamic)(<List<int>>[<int>[1]]).v);
  t('K', () => (K.new as dynamic)('x'));
  t('K ok', () => (K.new as dynamic)(1));
  t('Bound', () => (Bound<int>.new as dynamic)(1.5));
  t('lists', () => (lists as dynamic)<int>(<String>[]));
  t('lists ok', () => (lists as dynamic)<int>(<int>[8]));
  t('Swap', () => (two as dynamic)<int, String>(1, 'a'));
  t('Swap ok', () => (two as dynamic)<int, String>('a', 1));
  t('static', () => [1, 2].map(H.new).toList());

  t('X', () => (X.new as dynamic)('x'));
  t('X ok', () => (X.new as dynamic)(3));
  t('X.twice', () => (X.twice as dynamic)('x'));
  t('X.twice ok', () => (X.twice as dynamic)(4));
  t('W', () => (W.new as dynamic)('x'));
  t('W ok', () => (W.new as dynamic)(5));
  t('E<int>', () => (E<int>.new as dynamic)('x'));
  t('E<int> ok', () => (E<int>.new as dynamic)(6));
  t('E.first', () => (E<int>.first as dynamic)(<String>['a']));
  t('E.first ok', () => (E<int>.first as dynamic)(<int>[9]));
  final e = E.new, el = ELists.new, ef = ELists.first;
  t('e<int>', () => (e as dynamic)<int>('x'));
  t('e<int> ok', () => (e as dynamic)<int>(7));
  t('el<int>', () => (el as dynamic)<int>(<String>[]));
  t('el<int> ok', () => (el as dynamic)<int>(<int>[1]));
  t('ef<int>', () => (ef as dynamic)<int>(<int>[1]));
  t('ef<int> ok', () => (ef as dynamic)<int>([<int>[1]]));
  t('insideE', () => insideE<int>('x'));
  t('insideE ok', () => insideE<int>(8));
  print('${identical(E<int>.new, E<int>.new)} ${E<int>.new == E<String>.new} '
      '${E<int>.new.runtimeType} ${E<String>.new.runtimeType} ${e.runtimeType} ${el.runtimeType}');
  print('${ELists<int>.first([[4]])} ${[1, 2].map(E.new).toList()} ${[1].map(X.twice).toList()}');
}
