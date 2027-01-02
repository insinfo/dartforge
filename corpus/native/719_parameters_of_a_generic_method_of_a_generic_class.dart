// A generic method of a generic class whose parameter mixes the type variables of both (`E f(R x)`, `R f(E x)`,
// `Map<R, E>`): the VM checks it with the type arguments of the receiver and with those of the call, in a dynamic
// call, in a call through a less precise static type and in a function taken from the method.
void check(String name, Object? Function() f) {
  try {
    print('$name: ${f()}');
  } catch (e) {
    print('$name: ${e is NoSuchMethodError ? 'NoSuchMethodError' : '$e'.split('\n').first}');
  }
}

class D<E> {
  E e;
  D(this.e);
  E make<R>(E f(R x), R y) => f(y);
  void set<R>(E f(R x), R y) => e = f(y);
  Object? map<R>(Map<R, E> x) => x.length;
  Object? record<R>((R, E) x) => x;
  Object? call1<R>(R f(E x), [R g(R x, E y)?]) => f(e);
  Object? named<R>({required R Function(E) f}) => f(e);
  Object? inside<R>(R Function(List<E>) f) => f([e]);
  Object? generic<R>(R Function<S>(S, E) f) => f<int>(1, e);
  Object? bounded<R extends E>(R f(E x)) => f(e);
  Object? order<R extends num>(E a, R b, int c) => '$a $b $c';
}

class Sub extends D<String> {
  Sub() : super('sub');
}

class Over<E> extends D<E> {
  Over(super.e);
  @override
  E make<S>(E g(S x), S y) => g(y);
}

class Animal {}

class Dog extends Animal {
  void eat<T>(covariant Dog other, T x) {}
}

class Puppy extends Dog {
  @override
  void eat<T>(covariant Puppy other, T x) => print('eats $x');
}

int next(int x) => x + 1;
Object any(Object? x) => 'any';
int length(String s) => s.length;
T same<T>(T x) => x;

// The parameters that are not covariant are checked first, then the ones with `covariant`, then the ones that are
// covariant by the class. (Without optional or type parameters the last two change places: case 1311.)
class Order<E> {
  Object? m(E a, int b, [covariant num c = 1, int d = 2]) => 'ok';
  Object? n({E? a, int b = 1, covariant num c = 1, int d = 2}) => 'ok';
  Object? g<R extends num>(E a, R b, [covariant num c = 1, R? d]) => 'ok';
}

class Inherits extends Order<String> {
  @override
  Object? m(String a, int b, [int c = 1, int d = 2]) => 'ok';
}

void order() {
  dynamic a = Order<String>(), b = Inherits();
  check('order, b', () => a.m(1, 'b', 'c', 'd'));
  check('order, d', () => a.m(1, 2, 'c', 'd'));
  check('order, c', () => a.m(1, 2, 'c', 4));
  check('order, a', () => a.m(1, 2, 3, 4));
  check('order, inherited b', () => b.m(1, 'b', 'c', 'd'));
  check('order, inherited d', () => b.m(1, 2, 'c', 'd'));
  check('order, inherited c', () => b.m(1, 2, 'c', 4));
  check('order, inherited a', () => b.m(1, 2, 3, 4));
  check('order, named b', () => a.n(a: 1, b: 'b', c: 'c', d: 'd'));
  check('order, named d', () => a.n(d: 'd', c: 'c', b: 1, a: 1));
  check('order, named c', () => a.n(c: 'c', b: 1, a: 1));
  check('order, generic R', () => a.g<String>(1, 'b', 'c', 'd'));
  check('order, generic b', () => a.g<int>(1, 'b', 'c', 'd'));
  check('order, generic d', () => a.g<int>(1, 2, 'c', 'd'));
  check('order, generic c', () => a.g<int>(1, 2, 'c', 4));
  check('order, generic a', () => a.g<int>(1, 2, 3, 4));
  final Order<Object> o = Order<String>(), i = Inherits();
  check('order, static', () => o.m(1, 2, 3, 4));
  check('order, static inherited c', () => i.m(1, 2, 3.5, 4));
  check('order, static inherited a', () => i.m(1, 2, 3, 4));
  dynamic t = a.m, u = a.g;
  check('order, taken b', () => t(1, 'b', 'c', 'd'));
  check('order, taken c', () => t(1, 2, 'c', 4));
  check('order, taken generic d', () => u<int>(1, 2, 'c', 'd'));
}

void main() {
  order();
  for (final o in <D<Object>>[D<Object>('o'), D<String>('abc'), Sub(), Over<String>('over')]) {
    dynamic d = o;
    final n = o.runtimeType;
    check('$n make<int>', () => d.make<int>((int x) => 'a$x', 1));
    check('$n make', () => d.make((int x) => 'a$x', 1));
    check('$n make, dynamic', () => d.make((x) => 'a$x', 1));
    check('$n make, wrong result', () => d.make<int>((int x) => 5, 1));
    check('$n static make', () => o.make<int>((int x) => 'a$x', 1));
    check('$n static make, wrong result', () => o.make<int>((int x) => 5, 1));
    check('$n static set', () => o.set<int>((int x) => 5, 1));
    check('$n value', () => o.e);
    check('$n map', () => d.map<int>(<int, String>{1: 'a'}));
    check('$n map, wrong key', () => d.map<int>(<String, String>{'1': 'a'}));
    check('$n static map, wrong value', () => o.map<int>(<int, int>{1: 2}));
    check('$n record', () => d.record<int>((1, 'a')));
    check('$n static record, wrong field', () => o.record<int>((1, 2)));
    check('$n any', () => d.call1(any));
    check('$n next', () => d.call1(next));
    check('$n any as int', () => d.call1<int>(any));
    check('$n length', () => d.call1<int>(length));
    check('$n same', () => d.call1(same));
    check('$n second', () => d.call1<Object>(any, (Object a, Object b) => 1));
    check('$n second, wrong', () => d.call1<Object>(any, (int a, Object b) => 1));
    check('$n named', () => d.named(f: any));
    check('$n named, wrong', () => d.named(f: next));
    check('$n list', () => d.inside((List<Object> x) => x.length));
    check('$n list, wrong', () => d.inside((List<int> x) => x.length));
    check('$n generic', () => d.generic(<S>(S a, Object b) => '$a $b'));
    check('$n generic, wrong', () => d.generic((Object a, Object b) => 1));
    check('$n bounded', () => d.bounded<String>((Object x) => 'k'));
    check('$n bounded, wrong', () => d.bounded<String>(any));
    check('$n order', () => d.order<String>(1, 2, 3));
    check('$n order, class first', () => d.order<int>(#a, 'b', 'c'));
    check('$n order, method second', () => d.order<int>('a', 'b', 'c'));
    check('$n order, last', () => d.order<int>('a', 2, 'c'));
    dynamic taken = d.call1;
    check('$n taken', () => taken(next));
    check('$n taken any', () => taken(any));
    final typed = o.call1;
    check('$n typed', () => typed(any));
    check('$n typed, wrong', () => (typed as dynamic)<int>(next));
    final fixed = o.call1<int>;
    check('$n fixed', () => fixed((Object x) => 3));
    check('$n fixed, wrong', () => (fixed as dynamic)(any));
  }
  final Dog dog = Puppy();
  check('covariant', () => dog.eat<int>(Puppy(), 1));
  check('covariant, wrong', () => dog.eat<int>(Dog(), 1));
  // The members of the SDK.
  dynamic list = <String>['abc'], set = <String>{'abc'}, map = <String, int>{'a': 1};
  check('list', () => list.map(length).toList());
  check('list, wrong', () => list.map(next));
  check('list, generic', () => list.map(same));
  check('list<int>', () => list.map<int>(length).toList());
  check('set, wrong', () => set.map(next));
  check('iterable, wrong', () => list.where((x) => true).map(next));
  check('expand, wrong', () => list.expand(same));
  check('fold', () => list.fold(0, (a, b) => '$a$b'));
  check('fold<int>', () => list.fold<int>(1, (int a, String b) => a + b.length));
  check('fold, wrong', () => list.fold<int>(1, (int a, int b) => a + b));
  check('map', () => map.map((k, v) => MapEntry<Object, Object>(v, k)));
  check('map, wrong', () => map.map((int k, int v) => MapEntry(v, k)));
  check('static list', () => <Object>['a', 1].map((x) => '$x').toList());
}
