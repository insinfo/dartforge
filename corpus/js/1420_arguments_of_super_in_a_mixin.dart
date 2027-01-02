// ddc-wrong: UP268, dartdevc and dart2js leave out the argument that the method reached through `super` in a mixin does not have; the VM throws a `NoSuchMethodError`.
// The number of the arguments of a call through `super` in a mixin is that of the method
// that the application has under it, which may take fewer than the `on` types say.

class Box {
  void more(int v) => print('more $v');
  void fewer(int v, int w) => print('fewer $v $w');
  void named(int v, {int? a}) => print('named $v $a');
  void generic<T>(T v) => print('generic $v');
  void optional([int? a]) => print('optional $a');
}

abstract class Wide {
  void more(int v, [int? w]);
  void fewer(int v, [int? w]);
  void named(int v, {int? a, int? b});
  void generic<T>(T v, [T? w]);
  void optional([int? a, int? b]);
}

mixin Calls on Wide {
  void run() {
    attempt(() => super.more(1));
    attempt(() => super.more(1, 2));
    attempt(() => super.fewer(1));
    attempt(() => super.fewer(1, 2));
    attempt(() => super.named(1, a: 2));
    attempt(() => super.named(1, b: 2));
    attempt(() => super.named(1, a: 2, b: 3));
    attempt(() => super.generic<int>(1));
    attempt(() => super.generic<int>(1, 2));
    attempt(() => super.optional());
    attempt(() => super.optional(1));
    attempt(() => super.optional(1, 2));
  }
}

abstract class Base extends Box implements Wide {}

class Child extends Base with Calls {
  void more(int v, [int? w]) => print('own');
  void fewer(int v, [int? w]) => print('own');
  void named(int v, {int? a, int? b}) => print('own');
  void generic<T>(T v, [T? w]) => print('own');
  void optional([int? a, int? b]) => print('own');
}

/// Its `noSuchMethod` does not get the call.
class Silent extends Child {
  noSuchMethod(Invocation i) => print('silent');
}

void attempt(void Function() call) {
  try {
    call();
  } on NoSuchMethodError {
    print('NoSuchMethodError');
  }
}

void main() {
  Child().run();
  Silent().run();
  Child().more(1, 2);
}
