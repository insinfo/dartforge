// `h.g(f())` where `g` is a getter or a field: the receiver, the arguments, the getter and then the
// call, whatever the type of the getter (a function, a class with `call`, `Function` or `dynamic`).
// A static, top-level or extension getter, and one of `super`, runs before the arguments.
final log = <String>[];

class A {
  int call(int x, {int k = 0}) {
    log.add('call$x');
    return x;
  }
}

class H {
  int Function(int) get function {
    log.add('get');
    return (x) => x;
  }

  A get callable {
    log.add('get');
    return A();
  }

  dynamic get any {
    log.add('get');
    return (int x) => x;
  }

  dynamic get anyGeneric {
    log.add('get');
    return <T>(T x) => x;
  }

  Function get plain {
    log.add('get');
    return (int x) => x;
  }

  T Function<T>(T) get generic {
    log.add('get');
    return <T>(T x) => x;
  }

  static A get fixed {
    log.add('get');
    return A();
  }

  void inside() {
    callable(arg(1));
    any(arg(2));
    anyGeneric<int>(arg(3));
    this.callable(arg(4));
    function(arg(5));
    fixed(arg(6));
  }
}

class K extends H {
  void inherited() {
    super.callable(arg(1));
    super.any(arg(2));
    super.function(arg(3));
  }
}

A get top {
  log.add('get');
  return A();
}

extension X on H {
  A get extended {
    log.add('get');
    return A();
  }
}

int arg(int x) {
  log.add('arg$x');
  return x;
}

H receiver(H h) {
  log.add('receiver');
  return h;
}

void show(String name) {
  print('$name $log');
  log.clear();
}

void main() {
  final h = H();
  final H? maybe = h;
  dynamic d = h;
  h.function(arg(1));
  show('function');
  h.callable(arg(2));
  show('callable');
  h.any(arg(3));
  show('dynamic');
  h.anyGeneric<int>(arg(4));
  show('dynamic with type arguments');
  h.plain(arg(5));
  show('Function');
  h.generic<int>(arg(6));
  show('generic');
  receiver(h).callable(arg(1), k: arg(2));
  show('named');
  h.callable(k: arg(1), arg(2));
  show('named first');
  maybe?.callable(arg(1));
  show('null-aware');
  h
    ..callable(arg(1))
    ..any(arg(2))
    ..function(arg(3));
  show('cascade');
  d.callable(arg(1));
  show('dynamic receiver');
  H.fixed(arg(1));
  show('static');
  top(arg(1));
  show('top level');
  h.extended(arg(1));
  show('extension');
  (h.callable)(arg(1));
  show('parentheses');
  h.callable.call(arg(1));
  show('call by name');
  h.inside();
  show('inside');
  K().inherited();
  show('super');
}
