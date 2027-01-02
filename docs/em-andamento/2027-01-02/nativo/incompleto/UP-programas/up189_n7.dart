T id<T>(T x) => x;
const top = id;
typedef I = int Function(int);
void main() {
  I w = id<int>;
  (I,) r = (w,);
  const c = (top,); const (I,) d = (top,), e = (id,);
  print([switch (r) { const (top,) => 2, _ => 0 }, switch (r) { const (id,) => 2, _ => 0 }, r == d, r == e, d == e, identical(d, e), w == d.$1, switch (r) { d => 2, _ => 0 }]);
}
