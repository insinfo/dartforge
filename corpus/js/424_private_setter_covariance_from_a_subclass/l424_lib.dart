abstract class G<T> {
  T get _g;
  set _g(T v);
}

abstract class Outer {}

class Field {
  num _g = 1;
}

class FieldSub extends Field implements G<num> {}

class BelowSub extends FieldSub {}

class Late {
  late num _g;
}

class LateSub extends Late implements G<num> {}

class Accessors {
  num held = 0;
  num get _g => held;
  set _g(num v) => held = v;
}

class AccessorsSub extends Accessors implements G<num> {}

void writeG<T>(G<T> g, T v) => g._g = v;
Object? readG(G<Object?> g) => g._g;
void bump(Field f) => f._g += 1;
num readField(Field f) => f._g;
