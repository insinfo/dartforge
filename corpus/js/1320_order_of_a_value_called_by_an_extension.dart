// `o.f(…)`, where the `call` of the value of `f` is that of an extension or of an extension
// type: a member of the class of `o` is read after the arguments, any other value before.
int arg(int x) {
  print('arg $x');
  return x;
}

extension type M(int i) {
  String call(int x) => 'M$i $x';
}
extension type I(int i) {
  int Function(int) get call {
    print('I');
    return (x) => x + i;
  }
}

extension OnF on int Function(int)? {
  String call(int x) => 'F $x ${this == null}';
}

extension OnS on String {
  String call(int x) => '$this $x';
}

class Base {
  M get m {
    print('super m');
    return M(9);
  }
}

class H extends Base {
  M get m {
    print('m');
    return M(1);
  }

  I get i {
    print('i');
    return I(1);
  }

  int Function(int)? get f {
    print('f');
    return null;
  }

  String get s {
    print('s');
    return 's';
  }

  static M get st {
    print('st');
    return M(3);
  }

  void run() {
    print(m(arg(1)));
    print(super.m(arg(2)));
    print(s(arg(3)));
    print(st(arg(4)));
  }
}

extension X on H {
  M get x {
    print('x');
    return M(4);
  }

  String get xs {
    print('xs');
    return 'xs';
  }

  void r() {
    print(m(arg(21)));
    print(x(arg(22)));
  }
}

extension type T(H h) {
  M get t {
    print('t');
    return M(5);
  }

  void r() {
    print(t(arg(23)));
  }
}
extension type TI(H h) implements H {}
M get top {
  print('top');
  return M(6);
}

H h() {
  print('h');
  return H();
}

(M, {String n}) rec() {
  print('rec');
  return (M(7), n: 'n');
}

M Function() fun() => () {
      print('fun');
      return M(8);
    };
Future<void> main() async {
  print(h().m(arg(1)));
  print(h().i(arg(2)));
  print(h().f(arg(3)));
  print(h().s(arg(4)));
  print(h().x(arg(5)));
  print(h().xs(arg(6)));
  print(T(h()).t(arg(7)));
  print(TI(h()).m(arg(8)));
  print(top(arg(9)));
  print(rec().$1(arg(10)));
  print(rec().n(arg(11)));
  print(fun()()(arg(12)));
  h().run();
  h().r();
  T(h()).r();
  H? n;
  print(n?.m(arg(13)));
  n = H();
  print(n?.m(arg(14)));
  print((h().m)(arg(15)));
  print([M(1)].first(arg(16)));
  print(h().m.call(arg(17)));
  h()
    ..m(arg(18))
    ..s(arg(19));
  print(X(h()).x(arg(20)));
  var v = H();
  print(v.m((v = H()).hashCode > 0 ? 1 : 2));
  print(h().m(await Future.value(24)));
}
