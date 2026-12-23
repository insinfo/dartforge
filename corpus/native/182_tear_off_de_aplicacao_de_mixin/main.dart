import 'a3l.dart' as p;
import 'a3l.dart';

// Tear-offs of the constructors a mixin application forwards.
class A {
  final int v;
  A([this.v = 1]);
  A.named({this.v = 2});
}

mixin M {
  int f = 5;
  String m() => 'm$f ${this.runtimeType}';
}
mixin N {
  String n() => 'n';
}
class B = A with M;
class C = B with N;

class G<T> {
  final T v;
  final List<T> l;
  G(this.v) : l = <T>[];
  G.named(this.v, {required T o}) : l = <T>[o];
}

class H<T> = G<T> with M;
class J<T> = G<List<T>> with M, N;
class K = G<int> with M;

abstract class Abs {
  int get z => 3;
}

class Impl = Abs with N;
typedef AB = B;
typedef AImpl = Impl;
typedef AH<X> = H<X>;
typedef AHI = H<int>;
typedef AP<X, Y> = H<Map<X, Y>>;
T make<T>(T Function() f) => f();
void main() {
  print(
      '${AB(2).m()} ${AH<int>(3).m()} ${AHI(3).m()} ${B.new(4).m()} ${H.new('s').m()} ${B.named(v: 5).v}');
  print('${new AB(2).m()} ${new AH<int>(3).m()} ${new AB.named(v: 6).v} ${p.LB(5).who()}');
  final b = B.new, c = C.new, bn = B.named, cn = C.named;
  print('${b(3).v} ${b().m()} ${c(4).v} ${c().m()} ${c().n()} ${bn(v: 8).v} ${cn().m()} ${cn().v}');
  print('${b.runtimeType} ${c.runtimeType} ${bn.runtimeType}');
  print(
      '${b is A Function()} ${b is C Function()} ${c is B Function(int)} ${identical(B.new, C.new)} ${identical(B.new, A.new)} ${B.new == b} ${A.new == B.new}');
  final h = H.new;
  final j = J<int>.new;
  final k = K.new;
  print('${h<int>(1).l.runtimeType} ${h('s').m()} ${j([1]).l.runtimeType} ${j([
        2
      ]).m()} ${k(3).l.runtimeType} ${k.runtimeType}');
  print('${h.runtimeType} ${j.runtimeType} ${H<int>.new.runtimeType}');
  print(
      '${identical(H<int>.new, H<int>.new)} ${H<int>.new == H<String>.new} ${H<int>.new == G<int>.new}');
  final hn = H<num>.named;
  print('${hn(1, o: 2.5).l} ${hn(1, o: 2).l.runtimeType}');
  print(
      '${AB.new(2).m()} ${identical(AB.new, B.new)} ${AH<int>.new(3).m()} ${AHI.new(3).m()} ${AHI.named(3, o: 4).l} ${AP<int, String>.new({}).m()}');
  final ah = AH.new;
  print('${ah<double>(1.5).m()} ${ah.runtimeType}');
  print('${p.LB.new(5, s: 'q').log} ${p.LB.new(5).who()} ${p.AL(4).who()} ${p.AL.new(4).a} ${LB.new(1).extra} ${[
    1,
    2
  ].map(LB.new).map((x) => x.a).toList()}');
  print('${make(B.new).m()} ${make<A>(B.named).v} ${Impl().z}');
  print('${AImpl().z} ${Impl.new().n()} ${AImpl.new().n()} ${new AImpl().z} ${new Impl.new().z} ${new Impl().z}');
  print('${new p.LB(6).who()} ${new p.LB.new(6).a} ${new p.AL(7).a} ${new H<int>.named(1, o: 2).l} ${new p.LImpl().z} ${p.LImpl().z}');
  B Function(int) ctx = B.new;
  H<String> Function(String) hs = H.new;
  print('${ctx(7).v} ${hs('t').m()}');
  try {
    print((b as dynamic)('x'));
  } on TypeError {
    print('type error');
  }
  try {
    print((b as dynamic)(1, 2));
  } on NoSuchMethodError {
    print('nsm');
  }
}
