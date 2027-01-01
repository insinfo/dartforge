// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// The type variables in scope are not in the type arguments that a constant
// context gives, at any depth; outside of it they are, also right after.
import 'dart:async';

class C<T> {
  final Object? v;
  final List<T> l;
  const C([this.v, this.l = const []]);
  const C.list(this.l) : v = null;
  const factory C.to([Object? v]) = C<T>;
}

extension type const E<T>(List<T> l) {}

enum K<T> {
  a<int>([]),
  b([1]);

  final List<T> l;
  const K(this.l);
}

void f<T>(T x) {
  const List<T> a = [];
  final List<T> b = [];
  const C<T> c = C.to();
  const E<T> e = E([]);
  const C<List<T>> n = C.list([[], []]);
  const Map<String, List<T>> m = {'a': [], 'b': [...[]]};
  const FutureOr<List<T>> o = [];
  const Iterable<T>? i = [];
  const List<T Function(T)> g = [];
  const List<void Function(T)> h = [];
  const (List<T>, {C<T> c}) r = ([], c: C([]));
  const Object? p = 1 == 1 ? <List<Never>>[[]] : [];
  print(m is Map<String, List<Never>>);
  print([a, b, c, e.l, n, n.l, m['a'], m['b'], o, i, g, h, r.$1, r.c, r.c.v, p]
      .map((x) => x.runtimeType)
      .join('\n'));
  List<T> local([List<T> x = const [], C<T> y = const C()]) {
    final List<T> z = [];
    print('${x.runtimeType} ${y.runtimeType} ${z.runtimeType}');
    return z;
  }

  local();
  final closure = ({List<T> x = const [], List<T>? y}) {
    y ??= [];
    print('${x.runtimeType} ${y.runtimeType}');
  };
  closure();
  switch (<T>[] as Object?) {
    case const [1]:
      print('one');
    case <T>[]:
      print('empty');
  }
  final List<T> after = [x];
  print('${after.runtimeType} ${C<T>().runtimeType}');
}

void main() {
  f<int>(1);
  f<String>('x');
  print('${K.a.l.runtimeType} ${K.b.l.runtimeType} ${K.a.runtimeType}');
}
