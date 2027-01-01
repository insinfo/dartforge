// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// The type a parameter gets when nobody writes it, and its bound mentions a type parameter: `Never`
// where the parameter of a function puts it, `dynamic` or the bound elsewhere. A dynamic call of a
// generic function without type arguments takes the same types and checks them against the bounds.
typedef Inv<Y> = Y Function(Y);
typedef Con<Y> = void Function(Y);
typedef Unused<Y> = int;

class A<T extends Inv<T>> {}

class B<T extends Con<T>> {}

class C<T extends T Function(T)> {}

class D<T extends void Function(U), U> {}

class E<T extends void Function(U), U extends num> {}

class F<T extends void Function(void Function(T))> {}

class G<T extends void Function<S extends T>()> {}

class L<X extends L<X>> {}

// The type of one parameter is not the one that goes into the bound of another.
class Both<X extends void Function(Y), Y extends X Function()> {}

class Swapped<Y extends X Function(), X extends void Function(Y)> {}

class Third<X extends void Function(Y), Y extends X Function(), Z extends List<Y>> {}

class First<Z extends Map<X, Y>, X extends void Function(Y), Y extends X Function(), W> {}

class Beside<X extends void Function(X), Y extends List<X>, Z extends num, W extends Con<Y>> {}

class Outer<Z> {
  void m<X extends void Function(X), Y extends List<Z>>() => print('$X $Y');
}

typedef FBoth<X extends void Function(Y), Y extends X Function()> = void Function(X, Y);

typedef FL<X extends L<X>> = void Function(X);
typedef FI<X extends L<X>> = X Function(X);
typedef FN<X extends num> = void Function(X);

class M {
  void m<T extends void Function(T)>() => print(T);
  void n<T extends void Function(U), U extends num>() => print('$T $U');
}

void f<T extends void Function(T)>() => print(T);
void g<T extends Con<U>, U extends num>() => print('$T $U');

Type typeOf<X>() => X;

void main() {
  print([B, C, D, E, F, L].join('\n'));
  print([<B>[], <C>[], <D>[], <E>[], <F>[], <L>[]].map((x) => x.runtimeType).join('\n'));
  print([FL, FI, FN].join('\n'));
  print([typeOf<FL>(), typeOf<FI>(), typeOf<FN>()].join('\n'));
  print([Both, Swapped, Third, First, Beside, FBoth].join('\n'));
  print([<Both>[], <Swapped>[], <Third>[], <First>[], <Beside>[]].map((x) => x.runtimeType).join('\n'));
  final Object x = (L<Never> v) {};
  print('${x is FL} ${x is FI}');
  print('$P $Q $R ${<P>[].runtimeType} ${P().runtimeType}');
  final dynamic d = M();
  attempt(() => d.m());
  attempt(() => d.n());
  final dynamic df = f;
  attempt(() => df());
  final dynamic dg = g;
  attempt(() => dg());
  void local<T extends void Function(T)>() => print(T);
  final dynamic dl = local;
  attempt(() => dl());
  final dynamic dh = h;
  attempt(() => dh());
  final dynamic outer = Outer<int>();
  attempt(() => outer.m());
  void both<X extends void Function(Y), Y extends X Function()>() => print('$X $Y');
  final dynamic db = both;
  attempt(() => db());
}

class P<T extends Object?> {}

class Q<T extends Object> {}

class R<T extends dynamic> {}

void h<T extends Object?>() => print(T);

void attempt(void Function() call) {
  try {
    call();
  } on TypeError {
    print('TypeError');
  }
}
