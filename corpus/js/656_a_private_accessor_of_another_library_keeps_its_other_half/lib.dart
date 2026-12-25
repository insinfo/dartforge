abstract class SetterOnly {
  set _a(num v);
}

abstract class GetterOnly {
  num get _a;
}

mixin FinalField {
  final int _a = 5;
  int get a => _a;
}
mixin Getter {
  int get _a => 6;
  int get a => _a;
}
mixin Setter {
  int last = 0;
  set _a(num v) => last = v as int;
}

class Field {
  num _a = 7;
  num get a => _a;
}

class WithSetter {
  int last = 0;
  set _a(num v) => last = v as int;
}

abstract class Generic<T> {
  set _a(T v);
}

Object? read(dynamic o) => o._a;
void write(dynamic o, Object? v) => o._a = v;
void writeTyped(SetterOnly o, num v) => o._a = v;
num readTyped(GetterOnly o) => o._a;
