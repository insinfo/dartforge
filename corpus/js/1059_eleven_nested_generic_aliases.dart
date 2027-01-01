// sdk-wrong: UP148, language specification, "Type Aliases": `D11<Base>` denotes `Base` after the aliases are expanded, and a class may extend it. The front end of 3.6.2 and 3.14.5 stops with "Crash when compiling: Stack Overflow" in `dart run`, `dart compile js` and dartdevc, because the expansion doubles at each level; with ten levels it compiles. `dart analyze` finds no error.
// A supertype behind eleven generic aliases, each of which uses the previous one twice.
class Base {
  String who() => 'Base';
}

typedef D0<X> = X;
typedef D1<X> = D0<D0<X>>;
typedef D2<X> = D1<D1<X>>;
typedef D3<X> = D2<D2<X>>;
typedef D4<X> = D3<D3<X>>;
typedef D5<X> = D4<D4<X>>;
typedef D6<X> = D5<D5<X>>;
typedef D7<X> = D6<D6<X>>;
typedef D8<X> = D7<D7<X>>;
typedef D9<X> = D8<D8<X>>;
typedef D10<X> = D9<D9<X>>;
typedef D11<X> = D10<D10<X>>;
typedef A = D11<Base>;

class C extends A {}

void main() {
  print(C().who());
  print(C() is Base);
}
