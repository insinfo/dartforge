// Chamadas dinâmicas de membros que só têm o encaminhador de `noSuchMethod`: a
// de um getter ou campo lê o membro e chama o valor, argumentos que não casam
// vão para `noSuchMethod`, e o nome de um setter privado ausente vem sem `=`.
import 'base.dart';

class N implements A {
  @override
  dynamic noSuchMethod(Invocation i) {
    print(
        'nsm ${i.memberName} m${i.isMethod} g${i.isGetter} s${i.isSetter} ${i.positionalArguments} ${i.namedArguments}');
    return (int x) => 'called $x';
  }
}

class P2 implements A {
  @override
  dynamic noSuchMethod(Invocation i) {
    print('nsm ${i.memberName}');
    return super.noSuchMethod(i);
  }
}

void main() {
  for (final dynamic d in <dynamic>[N(), P2()]) {
    print(t(() => d.g(1)));
    print(t(() => d.f(2)));
    print(t(() => d.h(3)));
    print(kind(() => d.m()));
    print(kind(() => d.m(1, 2)));
    print(t(() => d.g = 1));
    print(t(() => d.m = 1));
    print(t(() => d.s));
    print(t(() => d.s(1)));
    print(kind(() => d.g(1, a: 2)));
    print(kind(() => d.g()));
    priv(d);
  }
  own();
}

abstract class B {
  set _s(int v);
  int? _f;
  void _m(int a);
  int get _g;
}

class Nb implements B {
  @override
  dynamic noSuchMethod(Invocation i) {
    print('nsm ${i.memberName} ${i.memberName == #_s} ${i.memberName == #_nn}');
    return null;
  }
}

class Pb implements B {
  @override
  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

class Q {
  void _m(int a) {}
}

void own() {
  B a = Nb();
  a._s = 1;
  a._f = 2;
  a._f;
  a._m(1);
  dynamic d = a;
  d._s = 1;
  d._f = 2;
  d._nn = 3;
  d._m(1);
  d._m();
  a = Pb();
  d = a;
  print(t(() => a._s = 1));
  print(t(() => a._f = 2));
  print(t(() => d._s = 1));
  print(t(() => d._nn = 1));
  print(t(() => d._m()));
  print(t(() => a._m(1)));
  d = Q();
  print(t(() => d._m()));
  print(t(() => d._nn = 1));
  print(t(() => d._m = 1));
  print(t(() => d._nn()));
  print(t(() => d._m(1, x: 2)));
}
