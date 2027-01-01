// ddc-wrong: dartdevc 3.6.2 has no setter beside a `static final` field of the same name in an extension, and the write throws (UP111); the VM and dart2js are right.
// `E.x = v`, `E.x += v`, `E.x++` and `E.x ??= v` through the name of an extension, where the
// setter takes a wider type than the getter gives (`Object?`, `num`), and a final static field with
// a setter of its own. The setters of the library, of a class and of an instance go the same way.
extension E on int {
  static Object? _any;
  static Object? get any => _any;
  static set any(Object? v) {
    _any = v;
  }

  static num _number = 10;
  static int get number => _number.toInt();
  static set number(num v) {
    _number = v;
  }

  static int? _maybe;
  static int? get maybe => _maybe;
  static set maybe(int? v) {
    _maybe = v;
  }

  static final int fixed = 7;
  static set fixed(num v) {
    print('fixed = $v');
  }

  static bool _flag = false;
  static bool get flag => _flag;
  static set flag(Object v) {
    _flag = v == true;
  }

  static set sink(Object? v) {
    print('sink = $v');
  }

  static void inside() {
    any = 1;
    print(any);
    any = 2.5;
    print(any);
    number = 3;
    number += 4;
    number++;
    print(number);
    maybe ??= 5;
    maybe ??= 6;
    print(maybe);
    fixed = 3;
    fixed += 1;
    fixed++;
    sink = 4;
  }
}

Object? _any;
Object? get any => _any;
set any(Object? v) {
  _any = v;
}

num _number = 1;
int get number => _number.toInt();
set number(num v) {
  _number = v;
}

class C {
  static Object? _any;
  static Object? get any => _any;
  static set any(Object? v) {
    _any = v;
  }

  num _n = 1;
  int get n => _n.toInt();
  set n(num v) {
    _n = v;
  }

  Object? _o;
  Object? get o => _o;
  set o(Object? v) {
    _o = v;
  }
}

extension F on C {
  int get x => n;
  set x(num v) {
    n = v;
  }

  Object? get y => o;
  set y(Object? v) {
    o = v;
  }
}

extension type T(C c) {
  int get x => c.n;
  set x(num v) {
    c.n = v;
  }

  Object? get y => c.o;
  set y(Object? v) {
    c.o = v;
  }
}

void main() {
  E.any = 42;
  print('${E.any} ${E.any is int}');
  E.any = 3.5;
  print('${E.any} ${E.any is double}');
  E.any = true;
  print('${E.any} ${E.any is bool}');
  E.any = 'text';
  print(E.any);
  E.any = null;
  E.any ??= 12;
  E.any ??= 13;
  print(E.any);

  print(E.number = 7);
  print(E.number += 5);
  print(E.number++);
  print(++E.number);
  print(E.number--);
  print(E.number);

  E.maybe ??= 5;
  print(E.maybe);
  E.maybe = null;
  print(E.maybe ??= 8);

  E.fixed = 2;
  E.fixed += 1;
  E.fixed++;
  print(E.fixed);
  E.flag = true;
  print(E.flag);
  E.flag = 3;
  print(E.flag);
  E.sink = 1;
  E.sink = 1.5;
  E.sink = false;
  E.inside();

  any = 1;
  print(any);
  any = 1.5;
  print(any);
  any = null;
  any ??= 3;
  print(any);
  number = 2;
  number += 3;
  number++;
  print(number);
  C.any = 1;
  print(C.any);
  C.any = null;
  C.any ??= 4;
  print(C.any);

  final c = C();
  c
    ..o = 3
    ..n = 8
    ..n += 2;
  print('${c.o} ${c.n}');
  c.x = 3;
  c.x += 4;
  c.x++;
  c.y = 6;
  print('${c.x} ${c.y}');
  final t = T(c);
  t.x = 3;
  t.x += 4;
  t.x++;
  t.y = 1.25;
  print('${t.x} ${t.y}');
}
