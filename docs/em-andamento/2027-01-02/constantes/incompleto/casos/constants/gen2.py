import pathlib
P={}
P['r1_local_alias']="""void main() {
  const a = <int>[1, 2];
  const b = a;
  print(const <int>[...b]);
  print(identical(const <int>[...b], a));
}"""
P['r2_local_in_closure']="""void main() {
  const a = <int>[1, 2];
  f() => const <int>[...a];
  g() {
    const b = a;
    return const <int>[...b];
  }
  print(identical(f(), g()));
}"""
P['r3_cast']="""const base = <int>[1, 2];
const Object wide = base;
void main() {
  print(const <int>[...(wide as List<int>)]);
  print(identical(const <int>[...(wide as List<int>)], base));
}"""
P['r4_parenthesized_alias']="""const base = <int>[1, 2];
const alias = (base);
void main() {
  print(const <int>[...(alias)]);
  print(identical(const <int>[...(alias)], base));
}"""
P['r5_conditional']="""const yes = true;
const base = <int>[1, 2];
const other = <int>[3];
void main() {
  print(const <int>[...(yes ? base : other)]);
  print(identical(const <int>[...(yes ? base : other)], base));
  print(identical(const <int>[...(!yes ? base : other)], other));
}"""
P['r6_static_alias']="""class A {
  static const base = <int>[1, 2];
  static const alias = base;
  static const copy = <int>[...alias];
}
enum E {
  one;
  static const all = E.values;
  static const copy = <E>[...all];
}
void main() {
  print(A.copy);
  print(identical(A.copy, A.base));
  print(identical(E.copy, E.values));
  print(const <E>[...E.values]);
}"""
P['r7_map_set_alias']="""const map = <int, String>{1: 'a'};
const mapToo = map;
const set = <int>{1, 2};
const setToo = set;
void main() {
  print(const <int, String>{...mapToo});
  print(identical(const <int, String>{...mapToo}, map));
  print(const <int>{...setToo});
  print(identical(const <int>{...setToo}, set));
  print(const <int>[...setToo]);
  print(const <int>{...<int>[1, 2]});
}"""
P['r8_null_aware']="""const List<int>? base = <int>[1, 2];
const alias = base;
const List<int>? none = null;
const noneToo = none;
void main() {
  print(const <int>[...?alias, ...?noneToo]);
  print(identical(const <int>[...?alias], base));
  print(identical(const <int>[...?noneToo], const <int>[]));
}"""
P['r9_other_type']="""const base = <int>[1, 2];
const alias = base;
void main() {
  print(const <num>[...alias]);
  print(identical(const <num>[...alias], base));
  print(const <num>[...alias] is List<int>);
}"""
P['r10_chain']="""const a = <int>[1, 2];
const b = a;
const c = <int>[...b];
const d = c;
const e = <int>[...d];
void main() {
  print(e);
  print([identical(a, c), identical(c, e), identical(a, e)]);
}"""
P['r11_switch']="""const base = <int>[1, 2];
const alias = base;
void main() {
  Object o = base;
  switch (o) {
    case const <int>[...alias]:
      print('same');
    default:
      print('other');
  }
}"""
P['r12_object']="""class C {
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
}"""
P['r13_default_value']="""const base = <int>[1, 2];
const alias = base;
List<int> f([List<int> v = const <int>[...alias]]) => v;
class K {
  final v = const <int>[...alias];
}
void main() {
  print(f());
  print(identical(f(), base));
  print(identical(K().v, base));
}"""
P['r14_large']="""const base = <int>["""+', '.join(map(str,range(300)))+"""];
const alias = base;
void main() {
  const copy = <int>[...alias];
  print(copy.length);
  print(identical(copy, base));
}"""
P['r15_generic_local']="""List<Object> f<T>() {
  const a = <Object>[1];
  const b = a;
  return const <Object>[...b];
}
void main() {
  print(identical(f<int>(), f<String>()));
  print(identical(f<int>(), const <Object>[1]));
}"""
P['r16_if']="""const yes = true;
const base = <int>[1, 2];
const alias = base;
void main() {
  print(const <int>[if (yes) ...alias]);
  print(identical(const <int>[if (yes) ...alias], base));
  print(identical(const <int>[if (!yes) 7 else ...alias], base));
}"""
for k,v in P.items(): pathlib.Path(k+'.dart').write_text(v+'\n')
