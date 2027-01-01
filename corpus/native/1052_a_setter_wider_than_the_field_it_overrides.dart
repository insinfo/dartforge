// The parameter of the setter that runs decides what the write accepts.
class Base<T> {
  T x;
  Base(this.x);
}

class Wide extends Base<int> {
  Object? written;
  Wide() : super(0);
  @override
  set x(Object? v) => written = v;
}

class Same extends Base<int> {
  Object? written;
  Same() : super(0);
  @override
  set x(int v) => written = v;
}

class Setter<T> {
  Object? written;
  set x(T v) => written = v;
  void m(T v) => written = v;
}

class WideSetter extends Setter<int> {
  @override
  set x(Object? v) => written = 'wide $v';
  @override
  void m(Object? v) => written = 'wide $v';
}

class FieldOver extends Setter<int> {
  @override
  num x = 0;
}

class Plain<T> extends Base<T> {
  Plain(super.x);
}

String run(Object? Function() f) {
  try {
    return '${f()}';
  } on TypeError {
    return 'TypeError';
  }
}

void main() {
  Base<Object?> w = Wide(), s = Same(), p = Plain<int>(1), b = Base<int>(1);
  print(run(() {
    w.x = 'hello';
    return (w as Wide).written;
  }));
  print(run(() {
    s.x = 'hello';
    return (s as Same).written;
  }));
  print(run(() {
    s.x = 4;
    return (s as Same).written;
  }));
  print(run(() {
    p.x = 'hello';
    return p.x;
  }));
  print(run(() {
    b.x = 'hello';
    return b.x;
  }));
  Setter<Object?> ws = WideSetter(), f = FieldOver(), g = Setter<int>();
  print(run(() {
    ws.x = 'hello';
    return ws.written;
  }));
  print(run(() {
    ws.m('hello');
    return ws.written;
  }));
  print(run(() {
    f.x = 1.5;
    return (f as FieldOver).x;
  }));
  print(run(() {
    f.x = 'hello';
    return (f as FieldOver).x;
  }));
  print(run(() {
    g.x = 'hello';
    return g.written;
  }));
  print(run(() {
    g.m('hello');
    return g.written;
  }));
  faces();
}

/// The same with an interface, which leads every write to the method table.
abstract class Face<T> {
  set x(T v);
  T get x;
}

class WideFace implements Face<int> {
  Object? written;
  int get x => 0;
  set x(Object? v) => written = v;
}

class SameFace implements Face<int> {
  Object? written;
  int get x => 0;
  set x(int v) => written = v;
}

class HeldFace implements Face<int> {
  int x = 0;
}

class NumFace implements Face<int> {
  Object? written;
  int get x => 1;
  set x(num v) => written = v;
}

class DoubleFace implements Face<double> {
  double x = 0;
}

class OpenFace implements Face<int> {
  noSuchMethod(Invocation i) => 5;
}

void faces() {
  for (final Face<Object?> b in [WideFace(), SameFace(), HeldFace(), NumFace(), DoubleFace(), OpenFace()]) {
    for (final Object? v in ['s', 4, 1.5, null]) {
      print('${b.runtimeType} $v ${run(() {
        b.x = v;
        return b is WideFace ? b.written : b is SameFace ? b.written : b is NumFace ? b.written : b.x;
      })}');
      print(run(() => b.x = 7));
      print(run(() => b.x = 2.5));
    }
  }
}
