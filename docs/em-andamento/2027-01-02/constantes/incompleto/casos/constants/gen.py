import pathlib
P={}
import sys
L=int(sys.argv[1]) if len(sys.argv)>1 else 10
chain=lambda first,step,n,kw='const':'\n'.join([first]+[f'{kw} '+step.replace('@',str(i)).replace('#',str(i-1))+';' for i in range(1,n+1)])
# --- scope: what a library constant reads when a local of the same name exists
P['s1_spread_text']="""const x = 1;
const a = <String>['v$x'];
void main() {
  const x = 2;
  print([const <String>[...a], x]);
}"""
P['s2_spread_nested']="""const x = 1;
const a = <Object>[<int>[x]];
void main() {
  const x = 2;
  print([const <Object>[...a], const <int>[x]]);
  print(identical((const <Object>[...a])[0], const <int>[1]));
}"""
P['s3_spread_map']="""const x = 1;
const m = <int, Object>{x: 'k$x'};
const s = <Object>{x, 's$x'};
void main() {
  const x = 2;
  print([const <int, Object>{...m, 5: x}, const <Object>{...s, x}, x]);
}"""
P['s4_spread_if']="""const x = true;
const a = <int>[if (x) 1 else 2, if (!x) 3];
void main() {
  const x = false;
  print([const <int>[...a, if (x) 9 else 8], x]);
}"""
P['s5_object_argument']="""class C {
  const C(this.v, [this.w = x]);
  final Object v, w;
  String toString() => 'C($v, $w)';
}
const x = 1;
const a = <C>[C(x), C('t$x')];
void main() {
  const x = 2;
  print([const <C>[...a, C(x)], x]);
}"""
P['s6_local_inner_scope']="""void main() {
  const x = 1;
  const a = <Object>['v$x', <int>[x]];
  {
    const x = 2;
    print([const <Object>[...a], const <Object>[...a, x]]);
    f() {
      const x = 3;
      return const <Object>[...a, x];
    }
    print(f());
  }
}"""
P['s7_switch']="""const x = 1;
const a = <int>[x];
String f(Object o) {
  const x = 2;
  switch (o) {
    case const <int>[...a]:
      return 'one';
    case const <int>[x]:
      return 'two';
  }
  return 'none';
}
void main() {
  print([f(const <int>[1]), f(const <int>[2])]);
}"""
P['s8_fold_twice']="""const x = 1;
const a = <int>[x];
void main() {
  const x = 2;
  const d = <int>[2];
  print(identical(const <int>[...a], d));
  print([const <int>[...a], d, x]);
}"""
P['s9_alias_spread']="""const base = <int>[1, 2];
const alias = base;
const Object wide = base;
void main() {
  print([const <int>[...alias], const <int>[...(alias), ...(wide as List<int>)]]);
  print(identical(const <int>[...alias], base));
}"""
P['e1_order']="""const dynamic no = false;
const e = <int>[if ((no)) 1];
void main() {
  switch (<int>[]) {
    case const <int>[...e]:
      print('a');
    default:
      print('b');
  }
  print(identical(const <int>[...e], const <int>[]));
}"""
# --- growth
P['g1_empty_spread']=chain('const n0 = <Object>[];','n@ = <Object>[...n#, ...n#]',L)+f"""
void main() {{
  print(identical(n{L}, const <Object>[]));
}}"""
P['g2_local_sum']="void main() {\n"+chain('const a0 = 1;','a@ = a# + a# - a#',L)+f"\n  print(const <int>[a{L}]);\n}}"
P['g3_crossed']="class P {\n  const P(this.a, this.b);\n  final Object a, b;\n}\nvoid main() {\n  const a0 = P(1, 2), b0 = P(2, 1);\n"+'\n'.join(f'  const a{i} = P(a{i-1}, b{i-1}), b{i} = P(b{i-1}, a{i-1});' for i in range(1,L+1))+f"\n  print(identical(a{L}, b{L}));\n}}"
P['g4_crossed_lists']="void main() {\n  const a0 = <Object>[1], b0 = <Object>[2];\n"+'\n'.join(f'  const a{i} = <Object>[a{i-1}, b{i-1}], b{i} = <Object>[b{i-1}, a{i-1}];' for i in range(1,L+1))+f"\n  print(identical(a{L}, b{L}));\n}}"
P['g5_global_lists']=chain('const a0 = <Object>[1];','a@ = <Object>[a#, a#]',L)+f"\nvoid main() {{\n  print(identical(const <Object>[a{L-1}, a{L-1}], a{L}));\n}}"
P['g6_local_lists']="void main() {\n"+chain('const a0 = <Object>[1];','a@ = <Object>[a#, a#]',L)+f"\n  print(identical(const <Object>[a{L-1}, a{L-1}], a{L}));\n}}"
P['g7_global_sum']=chain('const a0 = 1;','a@ = a# + a# - a#',L)+f"\nvoid main() {{\n  print(const <int>[a{L}]);\n}}"
P['g8_empty_text']=chain("const s0 = '';","s@ = '$s#$s#'",L)+f"\nvoid main() {{\n  print('[${{s{L}}}]');\n  print(const bool.fromEnvironment(s{L}));\n}}"
P['g9_local_text']="void main() {\n"+chain("const s0 = '';","s@ = '$s#$s#'",L)+f"\n  print('[${{s{L}}}]');\n  print(const <String>[s{L}]);\n}}"
P['g10_bool']=chain('const b0 = true;','b@ = b# && b#',L)+f"\nvoid main() {{\n  print(const <bool>[b{L}]);\n  print(const <int>[if (b{L}) 1]);\n}}"
P['g11_objects']="class P {\n  const P(this.a, this.b);\n  final Object a, b;\n}\n"+chain('const a0 = P(1, 2);','a@ = P(a#, a#)',L)+f"\nvoid main() {{\n  print(identical(const P(a{L-1}, a{L-1}), a{L}));\n}}"
P['g12_switch']=chain('const a0 = <Object>[1];','a@ = <Object>[a#, a#]',L)+f"\nvoid main() {{\n  Object o = a{L};\n  switch (o) {{\n    case const <Object>[a{L-1}, a{L-1}]:\n      print('same');\n    default:\n      print('other');\n  }}\n}}"
P['g13_local_empty_spread']="void main() {\n"+chain('const n0 = <Object>[];','n@ = <Object>[...n#, ...n#]',L)+f"\n  print(identical(n{L}, const <Object>[]));\n}}"
P['g14_map_empty_spread']=chain('const n0 = <Object, Object>{};','n@ = <Object, Object>{...n#, ...n#}',L)+f"\nvoid main() {{\n  print(identical(n{L}, const <Object, Object>{{}}));\n}}"
P['g15_conditional']=chain('const c0 = 1;','c@ = c# > 0 ? c# : c#',L)+f"\nvoid main() {{\n  print(const <int>[c{L}]);\n}}"
for k,v in P.items(): pathlib.Path(k+'.dart').write_text(v+'\n')
print(len(P))
