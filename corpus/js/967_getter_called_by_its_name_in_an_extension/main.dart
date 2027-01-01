// A getter that returns a function, called by its name inside an extension: the arguments come before
// the read, as in `this.g(x)` and in the body of a class, and so does an `await` among them. A static
// getter, one of a library and one of the extension itself are read first.
import 'library.dart';
import 'library.dart' as p;

String Function(Object?) get top {
  print('get top');
  return (x) => 'top $x';
}

Function get topFunction {
  print('get topFunction');
  return (x) => 'topFunction $x';
}

class Callable {
  String call(Object? x) => 'callable $x';
}

class A {
  static String Function(Object?) get s {
    print('get s');
    return (x) => 's $x';
  }

  static Callable get sc {
    print('get sc');
    return Callable();
  }

  void statics() {
    print(s(arg(10)));
    print(sc(arg(10)));
    print(top(arg(10)));
    print(topFunction(arg(10)));
    print(p.imported(arg(10)));
    print(shown(arg(10)));
  }

  Future<void> staticsLater() async {
    print(s(await later(11)));
    print(sc(await later(11)));
    print(top(await later(11)));
    print(topFunction(await later(11)));
    print(p.imported(await later(11)));
    print(shown(await later(11)));
  }

  String Function(Object?) get g {
    print('get g');
    return (x) => 'g $x';
  }

  Function get f {
    print('get f');
    return (x) => 'f $x';
  }

  dynamic get d {
    print('get d');
    return (x) => 'd $x';
  }

  Callable get c {
    print('get c');
    return Callable();
  }

  T Function<T>(T) get generic {
    print('get generic');
    return <T>(T x) => x;
  }

  String Function(Object?, {int? n}) get named {
    print('get named');
    return (x, {n}) => 'named $x $n';
  }
}

mixin M on A {
  void inMixin() {
    print(g(arg(1)));
    print(f(arg(1)));
    print(c(arg(1)));
  }
}

class B extends A with M {
  void inClass() {
    print(g(arg(2)));
    print(super.g(arg(2)));
    print(super.c(arg(2)));
  }
}

extension on A {
  static String Function(Object?) get es {
    print('get es');
    return (x) => 'es $x';
  }

  static Function get ef {
    print('get ef');
    return (x) => 'ef $x';
  }

  String Function(Object?) get eg {
    print('get eg');
    return (x) => 'eg $x';
  }

  Callable get ec {
    print('get ec');
    return Callable();
  }

  void others() {
    print(es(arg(12)));
    print(ef(arg(12)));
    print(eg(arg(12)));
    print(this.eg(arg(12)));
    print(ec(arg(12)));
    print(top(arg(12)));
    print(topFunction(arg(12)));
    print(p.imported(arg(12)));
    print(shown(arg(12)));
    print(A.s(arg(12)));
  }

  Future<void> othersLater() async {
    print(es(await later(13)));
    print(ef(await later(13)));
    print(eg(await later(13)));
    print(this.eg(await later(13)));
    print(ec(await later(13)));
    print(top(await later(13)));
    print(topFunction(await later(13)));
    print(p.imported(await later(13)));
    print(shown(await later(13)));
    print(A.s(await later(13)));
  }

  void own() {
    print(g(arg(3)));
    print(f(arg(3)));
    print(d(arg(3)));
    print(c(arg(3)));
    print(generic<int>(arg(3)));
    print(generic(arg(3)));
    print(named(arg(3), n: arg(4)));
    print(this.g(arg(3)));
    print(g(5));
  }

  Future<void> ownLater() async {
    print(g(await later(6)));
    print(f(await later(6)));
    print(d(await later(6)));
    print(c(await later(6)));
    print(named(await later(6), n: await later(7)));
    print(this.g(await later(6)));
  }
}

extension on List<String Function(Object?)> {
  String run() => first(arg(8));
}

extension type Wrapped(A a) {
  String Function(Object?) get g => a.g;
  void own() {
    print(g(arg(9)));
    print(this.g(arg(9)));
  }
}

Future<void> main() async {
  B()
    ..inMixin()
    ..inClass();
  A().own();
  await A().ownLater();
  A().statics();
  await A().staticsLater();
  A().others();
  await A().othersLater();
  print(A().eg(arg(14)));
  print(A().eg(await later(14)));
  print([(Object? x) => 'list $x'].run());
  Wrapped(A()).own();
}
