// The `call` that an extension type inherits from another one is a static
// function that the source does not name when the value is converted to a
// function or called through a type variable. Each line has extension types of
// its own: another use of the same `call` would keep it in the program.
typedef F = int Function();

extension type P1(int n) {
  int call() => n;
}
extension type C1(int n) implements P1 {}

extension type P2(int n) {
  int call() => n;
}
extension type C2(int n) implements P2 {}

extension type P3(int n) {
  int call() => n;
}
extension type C3(int n) implements P3 {}

extension type P4(int n) {
  int call() => n;
}
extension type C4(int n) implements P4 {}

extension type P5(int n) {
  int call() => n;
}
extension type C5(int n) implements P5 {}

extension type P6(int n) {
  int call() => n;
}
extension type C6(int n) implements P6 {}

extension type P7(int n) {
  int call() => n;
}
extension type C7(int n) implements P7 {}

extension type P8(int n) {
  int call() => n;
}
extension type C8(int n) implements P8 {}

extension type P9(int n) {
  T call<T>(T x) => x;
}
extension type C9(int n) implements P9 {}

extension type P10(int n) {
  int call() => n;
}
extension type C10(int n) implements P10 {}

extension type P11(int n) {
  int call() => n;
}
extension type C11(int n) implements P11 {}

extension type P12(int n) {
  int call() => n;
}
extension type C12(int n) implements P12 {}

extension type P13(int n) {
  int call() => n;
}
extension type C13(int n) implements P13 {}

extension type P14(int n) {
  int call() => n;
}
extension type C14(int n) implements P14 {}

extension type P15<T>(T n) {
  T call() => n;
}
extension type C15<T>(T n) implements P15<T> {}

extension type P16(int n) {
  int call() => n;
}
extension type M16(int n) implements P16 {}
extension type C16(int n) implements M16 {}

extension type P17(int n) {
  int call() => n;
}
extension type C17(int n) implements P17 {}
extension type Held<X extends C17>(X value) {
  int get result => value();
}

// A `call` of its own, of a type that no constructor makes.
extension type P18(int n) {
  int call() => n;
}
extension type P19(int n) {
  int call() => n;
}

// The `call` of a class that the extension type implements.
class Callable {
  final int n;
  Callable(this.n);
  int call() => n;
}

extension type C20(Callable it) implements Callable {}

int run(F f) => f();
int runGeneric(int Function(int) f) => f(9);

int direct<X extends C2>(X x) => x();
int implicit<X extends C3>(X x) => run(x);
int nested<X extends C4, Y extends X>(Y y) => y();
int promoted<X>(X x) => x is C5 ? x() : 0;
int promotedImplicit<X>(X x) => x is C6 ? run(x) : 0;
int asserted<X extends C7?>(X x) => x!();
int notNull<X extends C8?>(X x) => x == null ? 0 : run(x);
int own<X extends P19>(X x) => x();

Future<F> later(C10 c) async => c;
Iterable<F> each(C11 c) sync* {
  yield c;
}

extension on F {
  C12 operator +(int i) => C12(this() + i);
}

bool yes = true;

void main() async {
  print('argument ${run(C1(1))}');
  print('type variable ${direct(C2(2))}');
  print('type variable, converted ${implicit(C3(3))}');
  print('bound of a bound ${nested<C4, C4>(C4(4))}');
  print('promoted ${promoted<Object?>(C5(5))}');
  print('promoted, converted ${promotedImplicit<Object?>(C6(6))}');
  print('asserted ${asserted(C7(7))}');
  print('not null ${notNull(C8(8))}');
  print('generic ${runGeneric(C9(0))}');
  print('async ${(await later(C10(10)))()}');
  print('sync* ${each(C11(11)).first()}');
  F sum = () => 10;
  sum += 2;
  print('compound ${sum()}');
  for (F f in [C13(13)]) {
    print('for-in ${f()}');
  }
  F chosen = yes ? C14(14) : C14(0);
  print('conditional ${chosen()}');
  print('generic type ${run(C15(15))}');
  print('two levels ${run(C16(16))}');
  print('representation ${Held(C17(17)).result}');
  print('cast ${run(18 as P18)}');
  print('cast, type variable ${own(19 as P19)}');
  print('class ${run(C20(Callable(20)))}');
}
