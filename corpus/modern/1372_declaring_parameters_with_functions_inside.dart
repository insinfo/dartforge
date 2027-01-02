// requer-dart: 3.13
// The field of a declaring parameter written as a function has its whole type, with the
// functions among its own parameters.
class P(final f(void g(int x)));
class Q(
  final int f(void g(), [int h<T>(T x)?]), {
  var k(g(int x), {required int n(int x)})?,
});

enum E(final int f(void g(int x)?)) {
  a(one),
}

int one(void g(int x)?) => 1;
void main() {
  final p = P((g) {
    g(1);
    return 2;
  });
  print(p.f is dynamic Function(void Function(int)));
  print(p.f is dynamic Function(void));
  print(p.f((int x) => print(x)));
  final q = Q((g, [h]) => 3);
  print(
    (q.f as Object) is int Function(void Function(), [int Function<T>(T)?]),
  );
  print(q.f(() {}));
  q.k = (g, {required n}) => n(4);
  print(q.k!((x) => x, n: (x) => x + 1));
  print(E.a.f(null));
}
