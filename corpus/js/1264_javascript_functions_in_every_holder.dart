// diverge-ddc: the DDC gives the owner of the member to the function as `this`, and the VM has no `dart:js_interop`.
// prod-follows-dart2js: the official tools differ in who is `this`.
// JS347: who is `this` for a function of JavaScript that Dart holds, by the kind
// of the member (field, getter, static, library, extension, record), by its type
// (a function type, `Function`, `dynamic`) and with the callee in parentheses. In
// development the answers are the DDC's: the call of a member gives its object,
// in parentheses too, except for a value of type `Function` or `dynamic` read
// in them.
@JS()
library forms;

import 'dart:js_interop';
import '1264_javascript_functions_in_every_holder.dart' as p;

@JS('Function')
external JSFunction make(String parameters, String body);

const who = '"use strict"; return this === undefined ? "none" : "owner";';
final Object raw = make('a', who);
final f0 = raw as String Function();
final Function any0 = raw as Function;
final dynamic dyn0 = raw;
String Function() top = f0;
Function topAny = any0;
dynamic topDyn = dyn0;
String Function() get topGet => f0;

class A {
  String Function() f = f0;
  Function any = any0;
  dynamic dyn = dyn0;
  String Function() get g => f0;
  Function get anyGet => any0;
  dynamic get dynGet => dyn0;
  static String Function() s = f0;
  static Function sAny = any0;
  static dynamic sDyn = dyn0;
}

class B extends A {
  void check() {
    print('super: ${super.f()}');
    print('(super): ${(super.f)()}');
    print('super.g: ${super.g()}');
    print('(super.g): ${(super.g)()}');
    print('super any: ${super.any()}');
    print('super dyn: ${super.dyn()}');
    print('super anyGet: ${super.anyGet()}');
    print('this any: ${any()}');
    print('this dyn: ${dyn()}');
    print('(any): ${(any)()}');
    print('(dyn): ${(dyn)()}');
    print('(this.any): ${(this.any)()}');
  }
}

class G<T> {
  T Function() h;
  void Function(T)? c;
  T v;
  G(this.h, this.v);
}

extension type E(A a) {
  String Function() get f => a.f;
  String Function() get direct => f0;
  Function get any => a.any;
}

extension X on A {
  String Function() get x => f0;
  Function get xAny => any0;
}

void main() async {
  final a = A(), b = B();
  print('f: ${a.f()}');
  print('(f): ${(a.f)()}');
  print('((f)): ${((a.f))()}');
  print('f.call: ${a.f.call()}');
  print('(f).call: ${(a.f).call()}');
  print('g: ${a.g()}');
  print('(g): ${(a.g)()}');
  print('any: ${a.any()}');
  print('(any): ${(a.any)()}');
  print('any.call: ${a.any.call()}');
  print('dyn: ${a.dyn()}');
  print('(dyn): ${(a.dyn)()}');
  print('dyn.call: ${a.dyn.call()}');
  print('anyGet: ${a.anyGet()}');
  print('dynGet: ${a.dynGet()}');
  print('(anyGet): ${(a.anyGet)()}');
  b.check();
  print('static: ${A.s()}');
  print('(static): ${(A.s)()}');
  print('static any: ${A.sAny()}');
  print('(static any): ${(A.sAny)()}');
  print('static dyn: ${A.sDyn()}');
  print('(p.static): ${(p.A.s)()}');
  print('top: ${top()}');
  print('(top): ${(top)()}');
  print('topAny: ${topAny()}');
  print('topDyn: ${topDyn()}');
  print('topGet: ${topGet()}');
  print('(topGet): ${(topGet)()}');
  print('p.top: ${p.top()}');
  print('(p.top): ${(p.top)()}');
  print('(p.topGet): ${(p.topGet)()}');
  final e = E(a);
  print('et: ${e.f()}');
  print('(et): ${(e.f)()}');
  print('et any: ${e.any()}');
  print('ext: ${a.x()}');
  print('(ext): ${(a.x)()}');
  print('ext any: ${a.xAny()}');
  final r = (a.f, n: a.any);
  print('record: ${r.$1()}');
  print('(record): ${(r.$1)()}');
  print('record any: ${r.n()}');
  print('(record any): ${(r.n)()}');
  final l = [a.f], la = [a.any];
  print('list: ${l[0]()}');
  print('(list): ${(l[0])()}');
  print('list any: ${la[0]()}');
  print('first: ${l.first()}');
  print('(first): ${(l.first)()}');
  print('first any: ${la.first()}');
  print('map: ${{1: a.f}[1]!()}');
  final g = G<String>(f0, '');
  print('generic: ${g.h()}');
  print('(generic): ${(g.h)()}');
  final gf = G<String Function()>(() => f0, f0);
  print('type variable: ${gf.v()}');
  print('(type variable): ${(gf.v)()}');
  final gn = G<Function>(() => any0, any0);
  print('type variable any: ${gn.v()}');
  print('(type variable any): ${(gn.v)()}');
  print('await: ${(await Future.value(a)).f()}');
  print('(await): ${((await Future.value(a)).f)()}');
  print('await any: ${(await Future.value(a)).any()}');
  print('dynamic receiver: ${(a as dynamic).f()}');
  print('(dynamic receiver): ${((a as dynamic).f)()}');
  print('null aware: ${(a as A?)?.f()}');
  print('null aware any: ${(a as A?)?.any()}');
  print('null aware dyn: ${(a as A?)?.dyn()}');
  print('cascade: ${(a..f()..any()).f()}');
}
