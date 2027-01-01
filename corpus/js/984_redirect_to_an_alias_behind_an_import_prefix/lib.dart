import 'main.dart';

typedef Alias = Target;
typedef ClassAlias = ClassTarget;
typedef Generic<X> = GenericTarget<X>;

extension type Target._(Object? data) implements Source {
  factory Target(Object? x) {
    print('unnamed $x');
    return Target._(x);
  }
  factory Target.make(Object? x) {
    print('make $x');
    return Target._(x);
  }
}

extension type GenericTarget<T>(Object? data) implements Source {
  factory GenericTarget.make(Object? x) {
    print('$T $x');
    return GenericTarget(x);
  }
}

class ClassTarget implements Base {
  ClassTarget();
  ClassTarget.named();
}
