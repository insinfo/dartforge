T id<T>(T x) => x;
const top = id;
typedef I = int Function(int);
final I w = id;
(I,) make() => (top,);
({I f}) named() => (f: top,);
void main() {
  const (I,) d = (top,);
  final (I,) v = (top,);
  final l = <(I,)>[const (top,), (top,)];
  print([w == d.$1, w == v.$1, w == make().$1, w == named().f, l[0] == l[1], w == l[0].$1, d.$1 is I, v.$1 is I, d.$1(3)]);
}
