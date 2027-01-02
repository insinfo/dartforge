class C {
  const C(this.v, {this.w = alias});
  final List<int> v;
  final List<int> w;
}
const base = <int>[1, 2];
const alias = base;
const c = C(<int>[...alias]);
void main() {
  print(c.v);
  print(identical(c.v, c.w));
}
