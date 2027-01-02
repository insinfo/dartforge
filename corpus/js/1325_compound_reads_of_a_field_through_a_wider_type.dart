// A compound assignment of a field reads its value first. Through a wider static type,
// that value is checked as the plain read of the field checks it, also where the
// assignment resolves to the setter that the field gives.
typedef Sink<T> = void Function(T);

Sink<T> sinkOf<T>() => (T x) {};

class Base<T> {
  Base(this.field);
  Sink<T>? field;
  late Sink<T> lazy = sinkOf<T>();
  var inferred = sinkOf<T>();

  /// Of the class itself: never checked.
  Object? own() => [field ??= sinkOf<T>(), this.field ??= sinkOf<T>()];
}

class OwnSetter<T> extends Base<T> {
  OwnSetter(super.field);
  set field(Sink<T>? value) => super.field = value;
}

class OwnGetter<T> extends Base<T> {
  OwnGetter(super.field);
  Sink<T>? get field => super.field;
}

abstract class Shape<T> {
  abstract Sink<T>? field;
}

class Shaped<T> implements Shape<T> {
  Shaped(this.field);
  Sink<T>? field;
}

mixin Mixed<T> {
  Sink<T>? field = sinkOf<T>();
}

class WithMixin<T> with Mixed<T> {}

class Below extends Base<int> {
  Below() : super((int x) {});
}

extension Plus on void Function(num) {
  void Function(num) operator +(int i) => this;
}

extension type View(Base<int> base) implements Base<num> {}

class Values<T> {
  Values(this.value);
  T value;
  List<T> list = <T>[];
  Map<T, T>? map;
}

Object? bounded<B extends Base<num>>(B b) => b.field ??= (num x) {};

void step(String name, Object? Function() f) {
  try {
    f();
    print('$name: done');
  } on TypeError {
    print('$name: error');
  }
}

void all(String name, Base<num> Function() make) {
  step('$name field ??=', () => make().field ??= (num x) {});
  step('$name field ??= unread', () {
    make().field ??= (num x) {};
    return null;
  });
  step('$name lazy +=', () => make().lazy += 1);
  step('$name inferred +=', () => make().inferred += 1);
  step('$name inferred += unread', () {
    make().inferred += 1;
    return null;
  });
  step('$name bounded', () => bounded(make()));
  step('$name own', () => make().own());
}

void main() {
  all('right', () => Base<num>((num x) {}));
  all('int', () => Base<int>((int x) {}));
  all('below', () => Below());

  final OwnSetter<num> setter = OwnSetter<int>((int x) {});
  step('setter of the class', () => setter.field ??= (num x) {});
  final OwnGetter<num> getter = OwnGetter<int>((int x) {});
  step('getter of the class', () => getter.field ??= (num x) {});
  step('getter seen as Base', () => (getter as Base<num>).field ??= (num x) {});
  final Shape<num> shape = Shaped<int>((int x) {});
  step('abstract field', () => shape.field ??= (num x) {});
  final Mixed<num> mixed = WithMixin<int>();
  step('mixin', () => mixed.field ??= (num x) {});
  final WithMixin<num> mixin = WithMixin<int>();
  step('class with the mixin', () => mixin.field ??= (num x) {});
  final view = View(Base<int>((int x) {}));
  step('view lazy +=', () => view.lazy += 1);
  step('view inferred +=', () => view.inferred += 1);

  // The type parameter is not in a parameter position: only the write is checked.
  final Values<num> values = Values<int>(1);
  step('number +=', () => values.value += 1);
  step('number += a double', () => values.value += 1.5);
  step('list', () => values.list..add(1));
  step('map ??=', () => values.map ??= <int, int>{});
  step('map ??= wider', () {
    values.map = null;
    return values.map ??= <num, num>{};
  });
}
