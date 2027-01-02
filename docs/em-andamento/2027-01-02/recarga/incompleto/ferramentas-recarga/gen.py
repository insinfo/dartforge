# Writes p/<edit>_v1.dart and p/<edit>_v2.dart: one edit of the program, and one line for each thing that the
# first text left behind (an object, a closure, a function kept as a value, bodies parked in `await` and
# `sync*`, a message in the queue) plus an isolate created after the edit.
# An edit: name: (T1, make1, decls1, use1, T2, make2, decls2, use2). `o` is the object of type T.
A="class A { int x = 7; int f() => 1; }"
E={}
def same(name,T,make,d1,d2,use,use2=None): E[name]=(T,make,d1,use,T,make,d2,use2 or use)
# classes
E['class_gone']=('A','C()',A+" class C extends A { String p = 'p'; int x = 9; int f() => 2; }","${o.x} ${o.f()} ${o is C} ${C().f()}",'A','A()',A,"${o.x} ${o.f()} ${o is A}")
E['class_stops_extending']=('A','C()',A+" class C extends A { int f() => 2; }","${o.x} ${o.f()} ${o is A}",'A','A()',A+" class C { int f() => 3; }","${o.x} ${o.f()} ${o is A}")
same('class_new_override','A','C()',A+" class C extends A {}",A+" class C extends A { int f() => 2; }","${o.f()}")
E['super_of_gone']=('A','D()',A+" class C extends A {} class D extends C {}","${o.f()} ${o is C}",'A','A()',A+" class C extends A { int f() => 5; }","${o.f()} ${o is C}")
E['super_args']=('P','P()',"class S<T> { T v; S(this.v); bool has(Object? y) => y is T; } class P extends S<int> { P() : super(5); }","${o.v + 1} ${o.has(1)} ${o is S<int>}",'P','P()',"class S<T> { T v; S(this.v); bool has(Object? y) => y is T; } class P extends S<String> { P() : super('five'); }","${o.v.length} ${o.has(1)} ${o is S<int>}")
E['two_forms']=('Object','X()',"class I<T> {} class B {} class X implements B, I<int> {}","${o is B} ${o is I<int>} ${o is I<String>}",'Object','B()',"class I<T> {} class B implements I<String> {}","${o is B} ${o is I<int>} ${o is I<String>}")
E['class_renamed']=('A','A()',"class A { int x = 7; String y = 's'; }","${o.x + 1}",'B','B()',"class B { String y = 's'; int x = 7; }","${o.x + 1}")
E['type_parameter_added']=('G<int>','G<int>()',"class G<T> { T? v; }","${o.v} ${o is G<int>}",'G<int, int>','G<int, int>()',"class G<T, U> { U? u; T? v; }","${o.v} ${o is G<int, int>}")
E['last_creation_gone']=('A','C()',A+" class C implements A { int x = 9; int f() => 2; int g() => 3; }","${o.x} ${o.f()}",'A','A()',A+" class C implements A { int x = 9; int f() => 2; int g() => 3; }","${o.x} ${o.f()} ${o is C ? o.g() : 0}")
E['switch_case_gone']=('Sh','C()',"sealed class Sh {} class D extends Sh {} class C extends Sh {}","${switch (o) { D() => 'd', C() => 'c' }}",'Sh','D()',"sealed class Sh {} class D extends Sh {}","${switch (o) { D() => 'd' }}")
same('class_added','Sh','C()',"abstract class Sh { int a(); } class C implements Sh { int a() => 1; } Sh other() => C();","abstract class Sh { int a(); } class C implements Sh { int a() => 1; } class N implements Sh { int a() => 2; } Sh other() => N();","${other().a()} ${other() is Sh}")
# fields
same('field_order','F','F()..b = 8',"class F { int a = 1; int b = 2; }","class F { int b = 2; int a = 1; }","${o.a} ${o.b}")
same('late_order','F','F()..a = 1..b = 2',"class F { late int a; late int b; }","class F { late int b; late int a; }","${o.a} ${o.b}")
same('late_inserted','F','F()..a = 1..b = 2',"class F { late int a; late int b; }","class F { late int n; late int a; late int b; }","${o.a} ${o.b}")
same('field_type','F','F()',"class F { int a = 1; int b = 2; }","class F { String a = 's'; int b = 2; }","${o.a.hashCode == 1} ${o.b}")
same('field_wider_type','F','F()',"class F { int a = 1; int b = 2; }","class F { num? a = 3; int b = 2; }","${o.a} ${o.b}")
same('field_becomes_late','F','F()..a = 4',"class F { int a = 1; }","class F { late int a; }","${o.a}")
E['field_gone']=('F','F()',"class F { int a = 1; int b = 2; }","${o.b} ${o.a}",'F','F()',"class F { int b = 2; }","${o.b}")
E['field_new_initializer']=('F','F()',"class F { int b = 2; }","${o.b}",'F','F()',"class F { int a = 1; int b = 2; }","${o.b} ${o.a}")
E['field_new_nullable']=('F','F()',"class F { int b = 2; }","${o.b}",'F','F()',"class F { int? a = 42; int b = 2; }","${o.b} ${o.a}")
E['field_new_no_value']=('F','F(3)',"class F { int b; F(this.b); }","${o.b}",'F','F(3, 4)',"class F { int a; int b; F(this.b, this.a); }","${o.b} ${o.a}")
# constants
same('const_scalar','Object','0',"const k = 9;","const k = 90;","$k")
same('const_object','Object','0',"class K { final Object v; const K(this.v); } const k = K(1); const l = [1, 2];","class K { final Object v; const K(this.v); } const k = K(2); const l = ['n'];","${k.v} $l ${const K([5]).v}")
same('const_type','Object','0',"class K { final int v; const K(this.v); } const k = K(1);","class K { final int v; const K(this.v); } const k = [3.5];","${k is K ? (k as K).v : k}")
E['const_class_field_gone']=('Object','0',"class K { final int a; final int b; const K(this.a, this.b); } const k = K(1, 2);","${k.a} ${k.b}",'Object','0',"class K { final int b; const K(this.b); } const k = K(2);","${k.b}")
E['enum_value_gone']=('E','E.b',"enum E { a, b, c }","$o ${o.index} ${o == E.b} ${E.values.length}",'E','E.a',"enum E { a, c }","$o ${o.index} ${o == E.a} ${E.values.length}")
same('enum_order','E','E.b',"enum E { a, b, c }","enum E { c, b, a }","$o ${o.index} ${o == E.b} ${switch (o) { E.a => 'A', E.b => 'B', E.c => 'C' }}")
E['enum_to_class']=('E','E.b',"enum E { a, b }","${o == E.b}",'E','E.b',"class E { static const b = E(); const E(); }","${o == E.b}")
# variables
same('variable_type','Object','0',"var n = 5; var s = 'text';","String n = 'new'; int s = 3;","$n $s")
same('variable_wider_type','Object','0',"int n = 5; double s = 2.5;","num? n = 6; Object s = 3;","$n $s")
same('variable_initializer','Object','0',"var n = 5;","var n = 6;","$n")
E['variable_gone']=('Object','0',"var n = 5;","$n",'Object','0',"","gone")
same('variable_to_getter','Object','0',"var n = 5;","int get n => 6;","$n")
# functions
same('function_body','Object','0',"int g(int x) => x + 1;","int g(int x) => x + 100;","${g(1)}")
same('function_default','Object','0',"int g([int x = 1]) => x;","int g([int x = 2]) => x;","${g()}")
E['function_arity']=('Object','0',"int g(int x) => x;","${g(1)}",'Object','0',"int g(int x, int y) => x + y;","${g(1, 2)}")
E['function_gone']=('Object','0',"int g(int x) => x;","${g(1)}",'Object','0',"","gone")
E['function_to_getter']=('Object','0',"int g() => 1;","${g()}",'Object','0',"int get g => 2;","$g")
E['function_parameter_type']=('Object','0',"int g(int x) => 1;","${g(1)}",'Object','0',"int g(String x) => x.length;","${g('abc')}")
E['function_result_type']=('Object','0',"int g() => 1;","${g() + 1}",'Object','0',"String g() => 'abc';","${g().length}")
E['method_not_cited']=('M','M()',"class M { int a() => 1; int b() => 2; }","${o.a()} ${o.b()}",'M','M()',"class M { int a() => 1; int b() => 20; }","${o.a()}")
E['text_of_the_body']=('Object','0',"","old",'Object','0',"","new")
H='''import 'dart:async';
import 'dart:io';
import 'dart:isolate';

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return 'throws ${e is TypeError ? 'TypeError' : e is NoSuchMethodError ? 'NoSuchMethodError' : e is Error ? 'Error' : 'other'}';
  }
}

'''
B='''
%(T)s make() => %(make)s;
String use(%(T)s o) => '%(use)s';
String useKept() => use(kept);

%(T)s kept = make();
final closures = <Object? Function()>[];
final functions = <String Function()>[];
final functionsOf = <Function>[];
final parked = <Iterator<String>>[];
final waiting = <Future<String>>[];
final go = Completer<void>();
final port = ReceivePort();
final got = <Object?>[];
int ticks = 0;

Object? Function() closure(%(T)s o) => () => '%(use)s';

Future<String> suspended(%(T)s o) async {
  await go.future;
  return t(() => '') + '%(use)s';
}

Future<String> shown(Future<String> f) async {
  try {
    return await f;
  } catch (e) {
    return t(() => throw e);
  }
}

Iterable<String> generator(%(T)s o) sync* {
  yield 'start';
  yield '%(use)s';
}

void probe((SendPort, Object?) m) => m.$1.send(t(() => use(m.$2 as %(T)s)));

Future<Object?> isolate(Object? o) async {
  final p = ReceivePort();
  await Isolate.spawn(probe, (p.sendPort, o));
  final r = await p.first;
  return r;
}

void main() {
  closures.add(closure(kept));
  functions.add(useKept);
  functionsOf.add(use);
  parked.add(generator(kept).iterator..moveNext());
  waiting.add(suspended(kept));
  port.listen(got.add);
  Timer.periodic(const Duration(milliseconds: 50), (_) => tick());
}

'''
V1='''void tick() {
  if (ticks++ > 0) return;
  print('ready ${t(() => use(kept))}');
  port.sendPort.send(make());
  sleep(Duration(seconds: int.parse(Platform.environment['HOLD'] ?? '3')));
}
'''
V2='''Future<void> tick() async {
  if (ticks++ != 5) return;
  print('object      ${t(() => use(kept))}');
  print('closure     ${t(closures.first)}');
  print('function    ${t(functions.first)}');
  print('function(o) ${t(() => functionsOf.first(kept))}');
  go.complete();
  print('await       ${await shown(waiting.first)}');
  print('sync*       ${t(() => (parked.first..moveNext()).current)}');
  print('message     ${got.isEmpty ? 'none' : t(() => use(got.first as %(T)s))}');
  print('isolate     ${await shown(Future(() async => '${await isolate(kept)}'))}');
  print('new object  ${t(() => use(make()))}');
  exit(0);
}
'''
for n,(T1,m1,d1,u1,T2,m2,d2,u2) in E.items():
    for v,T,m,d,u,V in ((1,T1,m1,d1,u1,V1),(2,T2,m2,d2,u2,V2)):
        # `T` of the format is only in B and V2.
        b=B%dict(T=T,make=m,use=u); k=V.replace('%(T)s',T)
        open(f'p/{n}_v{v}.dart','w').write(H+d.replace('} ','}\n')+'\n'+b+k)
open('EDITS','w').write('\n'.join(E)+'\n'); print(len(E),'edits')
