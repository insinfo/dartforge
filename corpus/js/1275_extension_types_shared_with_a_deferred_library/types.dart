/// Each of these is constructed only by the deferred libraries.
extension type Number(int n) {
  int call() => n;
  int get twice => n * 2;
  int plus(int k) => n + k;
  int operator +(int k) => n + k;
  int operator [](int i) => n * i;
  set told(int k) => print('told ${n + k}');
}

/// The ones that the first file constructs have the members of the others.
extension type Named(int n) implements Number {}

extension type Cast(int n) {
  String get text => 'cast $n';
}

extension type Callable(int n) {
  int call(int k) => n * k;
}

extension type CallableHeir(int n) implements Callable {}

extension type Bound<T>(List<T> all) {
  T get first => all.first;
}

/// The first file has the primary constructor of each of these as a function.
extension type Torn(int n) {
  Torn.two() : this(2);
}

extension type TornGeneric<T>(T value) {
  TornGeneric.first(List<T> all) : this(all.first);
}

extension type TornNamed.of(int n) {
  TornNamed() : this.of(7);
}

extension type TornConstant(int n) {
  TornConstant.two() : this(2);
}

extension type TornAliased(int n) {
  TornAliased.two() : this(2);
}

typedef Alias = TornAliased;

extension type Source(int n) {
  factory Source.target(int n) = Target;
}

extension type Target(int n) implements Source {
  Target.two() : this(2);
}

class Shape {
  Shape();
  factory Shape.of(Square square) = Box;
  int get sides => 0;
}

class Square extends Shape {
  @override
  int get sides => 4;
}

extension type Box(Square square) implements Square {
  Box.empty() : this(Square());
}

/// The first file only calls the constructor of this one.
extension type Called(int n) {
  Called.two() : this(2);
}

/// The first file only reads a constant of this one.
extension type Level(int n) {
  Level.zero() : this(0);
  static const highest = 9;
  int get next => n + 1;
}
