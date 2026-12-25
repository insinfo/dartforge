// requer-dart: 3.10
// A dot shorthand names a constructor that the mixin application of the context
// forwards, and creates an object of the application.
class Parent<T> {
  final T value;
  final int extra;
  Parent(this.value, [this.extra = 1]);
  Parent.named(this.value, {this.extra = 2});
  const Parent.constant(this.value) : extra = 3;
}

mixin M {
  String get m => 'm of $runtimeType';
}
mixin N {}

class One = Parent<int> with M;
class Two = One with N;
class Open<T> = Parent<T> with M;
class OpenTwo<T> = Open<List<T>> with N;

void show(Parent<Object?> p) => print(
  '${p.runtimeType} ${p.value} ${p.extra} ${p is M ? (p as M).m : ''}',
);

Two make([Two value = const .constant(0)]) => value;

void main() {
  One one = .new(1);
  show(one);
  Two two = .new(1, 5);
  show(two);
  two = .named(2, extra: 6);
  show(two);
  Open<int> open = .named(3);
  show(open);
  OpenTwo<int> openTwo = .new([4]);
  show(openTwo);
  const Two constant = .constant(5);
  show(constant);
  print(identical(constant, const Two.constant(5)));
  print(identical(constant, const One.constant(5)));
  const OpenTwo<int> constantOpen = .constant([6]);
  show(constantOpen);
  print(constantOpen.value is List<int>);
  final Two explicit = const .constant(5);
  print(identical(constant, explicit));
  show(make());
  show(make(.named(7)));
}
