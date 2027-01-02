// ddc-wrong: dartdevc 3.6.2 and 3.14.5 call the object of a getter whose type is a type parameter with a class as its bound as a function of JavaScript (UP214), and it is none; the VM and dart2js are right.
// A getter whose type is a type parameter is read after the arguments of the
// call, like one whose type is the bound.

int fail() => throw StateError('argument');
int say(String s) {
  print(s);
  return 1;
}

class Call {
  void call(int x) => print('called $x');
}

class Box<T extends void Function(int), C extends Call, F extends Function, D extends dynamic> {
  final T callback;
  final C c;
  final F f;
  final D d;
  Box(this.callback, this.c, this.f, this.d);
  T get g {
    print('getter');
    return callback;
  }

  C get k {
    print('getter k');
    return c;
  }

  F get u {
    print('getter u');
    return f;
  }

  D get v {
    print('getter v');
    return d;
  }

  void own() {
    g(say('1'));
    this.g(say('2'));
    k(say('3'));
    u(say('4'));
    v(say('5'));
  }
}

extension Run<T extends void Function(int)> on Box<T, Call, Function, dynamic> {
  void run() {
    g(fail());
  }

  void all() {
    g(say('6'));
    k(say('7'));
    u(say('8'));
    v(say('9'));
  }
}

void main() {
  void f(int x) {}
  final b = Box<void Function(int), Call, Function, dynamic>(f, Call(), f, f);
  try {
    b.run();
  } catch (_) {
    print('caught');
  }
  b.own();
  b.all();
  b.g(say('10'));
  b.k(say('11'));
  b.u(say('12'));
  b.v(say('13'));
  (b as dynamic).g(say('14'));
}
