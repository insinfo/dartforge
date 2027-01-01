// Type aliases in `extends`, `with`, `implements` and `on` that reach their class through a type parameter of another alias: in the same library, in another one, behind an import prefix, without arguments, nested, after a chain of ten aliases, with `super`, and with arguments that the aliases change.
import 'lib.dart' as p;
import 'other.dart' as o;

class Base {
  String who() => 'main.Base';
}

mixin class Mix {
  String mix() => 'Mix.mix';
}

abstract interface class Iface {
  String iface();
}

// Same name as the parameter of `Id`: the parameter is never looked up here.
class T {
  String who() => 'main.T';
}

typedef Id<T> = T;

typedef A = Id<Base>;
typedef W = Id<Mix>;

class C1 extends A with W {}

typedef AA = Id<Id<Base>>;

class C2 extends AA {}

// The argument is written here and names this library's `Base`.
typedef AL = o.Id2<Base>;

class C3 extends AL {}

// The argument is written in `other.dart` and names its `Base`.
class C4 extends o.BL {}

typedef AP = Id<p.Base>;

class C5 extends AP {}

// Without arguments: the parameter takes its bound.
typedef Bounded<X extends Base> = X;
typedef Raw = Bounded;

class C6 extends Raw {}

typedef I = Id<Iface>;

class C7 implements I {
  String iface() => 'C7.iface';
}

typedef On = Id<Base>;

mixin OnMix on On {
  String onMix() => 'OnMix(${who()})';
}

class C8 extends Base with OnMix {}

// Each level doubles the nesting.
typedef D0<X> = X;
typedef D1<X> = D0<D0<X>>;
typedef D2<X> = D1<D1<X>>;
typedef D3<X> = D2<D2<X>>;
typedef D4<X> = D3<D3<X>>;
typedef D5<X> = D4<D4<X>>;
typedef D6<X> = D5<D5<X>>;
typedef D7<X> = D6<D6<X>>;
typedef D8<X> = D7<D7<X>>;
typedef AD = D8<Base>;

class C9 extends AD {}

typedef B0 = Base;
typedef B1 = B0;
typedef B2 = B1;
typedef B3 = B2;
typedef B4 = B3;
typedef B5 = B4;
typedef B6 = B5;
typedef B7 = B6;
typedef B8 = B7;
typedef B9 = B8;
typedef M0 = Mix;
typedef M1 = M0;
typedef M2 = M1;
typedef M3 = M2;
typedef M4 = M3;
typedef M5 = M4;
typedef M6 = M5;
typedef M7 = M6;
typedef M8 = M7;
typedef M9 = M8;
typedef I0 = Iface;
typedef I1 = I0;
typedef I2 = I1;
typedef I3 = I2;
typedef I4 = I3;
typedef I5 = I4;
typedef I6 = I5;
typedef I7 = I6;
typedef I8 = I7;
typedef I9 = I8;

class C10 extends B9 with M9 implements I9 {
  String iface() => 'C10.iface';
}

mixin OnMix2 on B9 {
  String onMix2() => 'OnMix2(${who()})';
}

class C11 extends Base with OnMix2 {}

class C12 extends A {
  @override
  String who() => 'C12 > ${super.who()}';
}

class Box<E> {
  E? value;
}

// The alias changes the arguments on the way: `Lift<int>` is `Box<List<int>>`.
typedef Lift<X> = Id<Box<List<X>>>;

class C13 extends Lift<int> {}

// Each check on its own line: an error in one does not hide the others.
void line(Object? Function() check) {
  try {
    print(check());
  } catch (_) {
    print('error');
  }
}

void main() {
  Object c1 = C1();
  line(() => c1 is Base);
  line(() => c1 is Mix);
  line(() => c1 is T);
  line(() => (c1 as C1).who());
  line(() => (c1 as C1).mix());
  line(() => C2().who());
  line(() => C3().who());
  line(() => C4().who());
  line(() => C5().who());
  line(() => C6().who());
  Object c7 = C7();
  line(() => c7 is Iface);
  line(() => (c7 as Iface).iface());
  line(() => C8().onMix());
  Object c9 = C9();
  line(() => c9 is Base);
  line(() => (c9 as C9).who());
  Object c10 = C10();
  line(() => c10 is Base);
  line(() => c10 is Mix);
  line(() => c10 is Iface);
  line(() => (c10 as C10).mix());
  line(() => (c10 as C10).who());
  line(() => C11().onMix2());
  dynamic d = C1();
  line(() => d.who());
  line(() => d.mix());
  dynamic e = C4();
  line(() => e.who());
  line(() => C12().who());
  Object c13 = C13();
  line(() => c13 is Box<List<int>>);
  line(() => c13 is Box<List<String>>);
  line(() {
    final c = C13()..value = [42];
    return c.value!.single;
  });
}
