import pathlib
P={}
P['r17_literal']="""void main() {
  print(const <int>[...<int>[1, 2]]);
  print(identical(const <int>[...<int>[1, 2]], const <int>[1, 2]));
  print(const <int, int>{...<int, int>{1: 2}});
  print(const <int>{...<int>{1, 2}});
}"""
P['r18_dynamic_between']="""const base = <int>[1];
const dynamic mid = <num>[...base];
void main() {
  print(const <int>[...mid]);
  print(identical(const <int>[...mid], base));
}"""
P['r19_empty_and_same']="""const none = <int>[];
const noneToo = none;
const base = <int>[1];
void main() {
  print(const <int>[...none, ...noneToo, ...base, ...none]);
  print(identical(const <int>[...none, ...noneToo, ...base, ...none], base));
  print(identical(const <int>[...none, ...noneToo], none));
}"""
P['r20_late_spread_name']="""void main() {
  const x = 1;
  const a = <Object>[x, 'x$x'];
  const b = a;
  {
    const x = 2;
    const a = 'other';
    print([const <Object>[...b], const <Object>[...b, x, a]]);
    print(identical(const <Object>[...b], const <Object>[1, 'x1']));
  }
}"""
P['r21_local_bools']="void main() {\n  const b0 = true;\n"+'\n'.join(f'  const b{i} = b{i-1} && b{i-1};' for i in range(1,11))+"\n  print(const <bool>[b10]);\n  print(const <int>[if (b10) 1]);\n  f() => const <bool>[b9, !b9];\n  print(f());\n}"
P['r22_local_scalars']="""void main() {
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
}"""
for k,v in P.items(): pathlib.Path(k+'.dart').write_text(v+'\n')
