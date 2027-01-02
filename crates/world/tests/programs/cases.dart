// Closed-world cases (crates/world/tests/world.rs).

abstract class I {
  void f();
}

class SoTipo {}

class A implements I {
  void f() => print('A.f');
  void g() => print('A.g');
  void morto() {}
}

class B {
  void f() => print('B.f');
}

class NaoInstanciada {
  void f() {}
}

class Comp implements Comparable<Comp> {
  final int v;
  Comp(this.v);
  int compareTo(Comp o) => v - o.v;
  String toString() => 'C$v';
  void naoUsado() {}
}

class Base {
  void s() => print('Base.s');
}

class Deriv extends Base {
  void s() {
    super.s();
  }
}

mixin M {
  void doMixin() => print('M');
  void mixinMorto() {}
}

class ComMixin with M {}

class Nsm {
  noSuchMethod(Invocation i) => 'nsm';
}

class Estat {
  static int contador = 0;
  static void usado() {}
  static void naoUsado() {}
}

enum Cor { verde, azul }

class Json {
  Map toJson() => {};
}

int topoUsado() => 1;
int topoMorto() => 2;
var preguicoso = topoMorto2();
int topoMorto2() => 3;

extension E on String {
  String grita() => toUpperCase();
  String cala() => this;
}

// Extension members only resolve on a receiver of their `on` type: a call on
// another class or a dynamic call never keeps them live.
class Pedra {}

class Rio {
  int corre() => 1;
  int some() => 2;
}

extension EPedra on Pedra {
  int corre() => 3;
  int some() => 4;
  int rola() => 5;
}

// A compound write on an extension accessor runs the getter and the setter,
// though the target resolves to only one of them (and another extension has a
// getter of the same name).
class Saco {
  int n = 0;
}

extension ESaco on Saco {
  int get cheio => n;
  set cheio(int v) => n = v;
}

extension on int {
  int get cheio => this;
}

class Fab {
  Fab._();
  factory Fab() = Fab._;
}

class Tear {
  Tear();
}

// Selector kind: read (`v`) and write (`v=`) are independent.
class SoLeitura {
  int _v = 0;
  int get v => _v;
  set v(int x) {
    _v = x;
  }
}

class SoEscrita {
  int _w = 0;
  int get w => _w;
  set w(int x) {
    _w = x;
  }
}

class ConstUsada {
  const ConstUsada();
}

class ConstMorta {
  const ConstMorta();
}

// Restriction by receiver type: `toca` called only on `Sopro` keeps
// `toca` in `Sopro` and its subclasses, but not in `Flauta` (disjoint).
class Sopro {
  void toca() => print('Sopro.toca');
}

class Gaita extends Sopro {
  void toca() => print('Gaita.toca');
}

class Flauta {
  void toca() => print('Flauta.toca');
  void assobia() => print('Flauta.assobia');
}

// The `call` that an extension type inherits is used by the conversion of its
// value to a function, and by nothing else here.
extension type Converted(int n) {
  int call() => n;
}

extension type ConvertedHeir(int n) implements Converted {}

extension type Silent(int n) {
  int call() => n;
}

extension type SilentHeir(int n) implements Silent {}

const usada = ConstUsada();
const morta = ConstMorta();

void main() {
  dynamic d = A();
  d.f();
  B().f();
  Object o = 1;
  print(o is SoTipo);
  var l = [Comp(2), Comp(1)]..sort();
  print(l);
  Deriv().s();
  ComMixin().doMixin();
  print(Nsm());
  Estat.usado();
  Estat.contador++;
  print(Cor.verde);
  print(topoUsado());
  print('x'.grita());
  print(Rio().corre());
  dynamic rio = Rio();
  print(rio.some());
  print(Pedra().rola());
  final saco = Saco();
  print(3.cheio);
  saco.cheio += 2;
  saco.cheio++;
  Fab();
  var t = Tear.new;
  t();
  print(usada);
  var sl = SoLeitura();
  print(sl.v);
  var se = SoEscrita();
  se.w = 1;
  print(se._w);
  Sopro s = Gaita();
  s.toca();
  print(Flauta());
  int Function() converted = ConvertedHeir(1);
  print(converted());
  print(SilentHeir(2));
}
