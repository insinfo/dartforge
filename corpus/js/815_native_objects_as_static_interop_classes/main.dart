// diverge-ddc: JavaScript interop only exists on the web; the reference is the DDC.
// An object of a native class of the SDK (`window` in a browser, a typed list
// anywhere) is one of every `@staticInterop` class, also where the class is only
// a type argument: of a constant, of a superclass, of the future or the iterable
// of a body, of a function type.
@JS()
library main;

import 'dart:typed_data';
import 'package:js/js.dart';

@JS()
@staticInterop
class Named {}

class Box<T> {
  const Box();
  void accept(T value) => print('accepted ${value is TypedData}');
  T back(Object value) => value as T;
  bool test(Object? value) => value is T;
}

class Derived extends Box<Named> {
  const Derived();
}

mixin Mixed on Object implements Box<Named> {}

Future<Named> later(Object o) async => o as Named;
Stream<Named> many(Object o) async* {
  yield o as Named;
}

Iterable<Named> some(Object o) sync* {
  yield o as Named;
}

void look(String name, void Function() f) {
  try {
    f();
  } catch (e) {
    print('$name ${e is TypeError}');
  }
}

void main() async {
  final List<Object> natives = [
    Uint8List(2),
    ByteData(2),
    Uint8List(1).buffer,
    Float64List(1)
  ];
  for (final o in natives) {
    look('is', () => print('${o is Named} ${(o is Named?)}'));
    look('as', () => print(identical(o as Named, o)));
    look('const', () {
      const b = Box<Named>();
      b.accept(o as Named);
    });
    look('const dynamic', () {
      const dynamic b = Box<Named>();
      b.accept(o);
    });
    look('const derived', () {
      const b = Derived();
      print(identical(b.back(o), o));
      print(b.test(o));
    });
    look('derived', () => print(Derived().test(o)));
    look('const list', () {
      const l = <Named>[];
      print([...l, o as Named].length);
    });
    look('some', () => print(some(o).length));
    try {
      print(identical(await later(o), o));
    } catch (e) {
      print('later ${e is TypeError}');
    }
    try {
      print(await many(o).length);
    } catch (e) {
      print('many ${e is TypeError}');
    }
    look('function', () {
      void f(Named n) {}
      Object g = f;
      print(g is void Function(Named));
      (g as dynamic)(o);
      print('called');
    });
  }
  print(const Box<Named>().test(1));
}
