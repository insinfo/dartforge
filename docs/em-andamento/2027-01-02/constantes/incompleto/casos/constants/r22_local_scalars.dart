void main() {
  const i = 1 + 2;
  const d = 1.5;
  const double e = 2;
  const n = -i;
  const z = -0.0;
  const s = 'a$i';
  const Null u = null;
  const c = i > 2 ? 'yes' : 'no';
  const num m = i;
  const Object o = d;
  const big = 9223372036854775807;
  const q = i == 3;
  const list = <Object?>[i, d, e, n, z, s, u, c, m, o, big, q];
  print(list);
  f() => const <Object?>[i, d, e, n, z, s, u, c, m, o, big, q, <num>[i, m], {i: d, s: u}];
  print(f());
  print(const <double>[e, d, z]);
}
