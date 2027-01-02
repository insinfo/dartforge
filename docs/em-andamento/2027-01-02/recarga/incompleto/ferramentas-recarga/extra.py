# Pairs that the scheme of gen.py does not hold.
E=open('gen.py').read(); H=E.split("H='''")[1].split("'''\nB=")[0].replace("\\'","'")
V1='''
void main() {
  start();
  Timer.periodic(const Duration(milliseconds: 50), (_) => tick());
}

int ticks = 0;

void tick() {
  if (ticks++ > 0) return;
  print('ready ${t(kept.first)}');
  sleep(Duration(seconds: int.parse(Platform.environment['HOLD'] ?? '3')));
}
'''
V2='''
void main() => Timer.periodic(const Duration(milliseconds: 50), (_) => tick());

int ticks = 0;

void tick() {
  if (ticks++ != 5) return;
  for (final f in kept) {
    print('closure     ${t(f)}');
  }
  print('new object  ${t(fresh)}');
  exit(0);
}
'''
K="final kept = <Object? Function()>[];\n"
P={
'closure_inserted':("int Function() make() => () => 1;\nvoid start() { kept.add(make()); }\n","int Function() make() {\n  final other = () => 99;\n  other();\n  return () => 1;\n}\nObject? fresh() => make()();\n"),
'closure_removed':("List<int Function()> make() => [() => 1, () => 2];\nvoid start() { kept.addAll(make()); }\n","List<int Function()> make() => [() => 2];\nObject? fresh() => make().first();\n"),
'extension_to_member':("class A {}\nextension E on A { String who() => 'ext'; }\nObject? Function() make(A a) => () => a.who();\nvoid start() { kept.add(make(A())); }\n","class A { String who() => 'member'; }\nObject? Function() make2(A a) => () => a.who();\nObject? fresh() => make2(A())();\n"),
'extension_and_member':("class A {}\nextension E on A { String who() => 'ext'; }\nObject? Function() make(A a) => () => a.who();\nvoid start() { kept.add(make(A())); }\n","class A { String who() => 'member'; }\nextension E on A { String who() => 'ext2'; }\nObject? Function() make2(A a) => () => a.who();\nObject? fresh() => make2(A())();\n"),
'literal_argument':("String f(num x) => '${x + 0.5}';\nObject? Function() make() => () => f(1);\nvoid start() { kept.add(make()); }\n","String f(double x) => '${x + 0.5}';\nObject? Function() make2() => () => f(1);\nObject? fresh() => make2()();\n"),
'empty_list_argument':("String f(List<num> x) => '${x.runtimeType}';\nObject? Function() make() => () => f([]);\nvoid start() { kept.add(make()); }\n","String f(List<int> x) => '${x.runtimeType}';\nObject? Function() make2() => () => f([]);\nObject? fresh() => make2()();\n"),
'type_argument_added':("List<int> mk() => [1];\nObject? Function() make() => () { List<int> l = mk(); return l.length; };\nvoid start() { kept.add(make()); }\n","List<T> mk<T>() => <T>[];\nObject? Function() make2() => () { List<int> l = mk(); return l.length; };\nObject? fresh() => make2()();\n"),
'result_shown':("int id() => 1;\nObject? Function() make() => () => '${id()}';\nvoid start() { kept.add(make()); }\n","String id() => 'a';\nObject? Function() make2() => () => '${id()}';\nObject? fresh() => make2()();\n"),
'const_first_read_late':("class K { final int a; const K(this.a); }\nObject? Function() make(bool b) => () => b ? const K(3).a : 0;\nvar on = false;\nvoid start() { kept.add(() => on ? (const K(3)).a : 0); }\n","class K { final int z; final int a; const K(this.a, [this.z = 8]); }\nvar on = false;\nObject? fresh() { on = true; final old = kept.first(); return '$old ${const K(3).a} ${const K(3).z}'; }\n"),
}
for n,(a,b) in P.items():
    open(f'p/{n}_v1.dart','w').write(H+K+a+V1); open(f'p/{n}_v2.dart','w').write(H+K+b+V2)
open('EDITS2','w').write('\n'.join(P)+'\n')
