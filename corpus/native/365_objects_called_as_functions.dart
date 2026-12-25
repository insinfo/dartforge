// An object called through `dynamic`: its method `call`, declared, inherited, of a
// mixin, or only in the interface of a class with `noSuchMethod`.
class Direct {
  int call(int v, {int by = 1}) => v + by;
}

class Inherits extends Direct {}

class Overrides extends Direct {
  @override
  int call(int v, {int by = 1}) => super.call(v, by: by) * 10;
}

mixin CallMixin {
  String call(Object? v) => 'mixin $v';
}

class Mixed with CallMixin {}

class MixedTwice extends Mixed with CallMixin {}

abstract class Declares {
  int call(int v);
}

class Answers implements Declares {
  @override
  dynamic noSuchMethod(Invocation i) =>
      (i.positionalArguments.single as int) * 100;
}

class Generic<T> {
  List<T> call(T v) => [v];
}

class Nothing {}

void show(dynamic Function() f) {
  try {
    print(f());
  } on NoSuchMethodError {
    print('NoSuchMethodError');
  } on TypeError {
    print('TypeError');
  }
}

void main() {
  final objects = <dynamic>[
    Direct(),
    Inherits(),
    Overrides(),
    Mixed(),
    MixedTwice(),
    Answers(),
    Generic<int>(),
    Nothing(),
    null,
  ];
  for (final d in objects) {
    show(() => d(5));
    show(() => d.call(6));
    show(() => (d.call)(7));
  }
  show(() => objects[2](1, by: 2));
  show(() => objects[0](1, 2));
  show(() => objects[6]('text'));
  final Function f = Overrides();
  show(() => Function.apply(f, [3], {#by: 4}));
  final Function g = Answers();
  show(() => Function.apply(g, [3]));
}
