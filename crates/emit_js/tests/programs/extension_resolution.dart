const name = 'library';

extension type Box<T>(String name) {
  String get label => name;
  Type get type => T;
  int get length => 9;
  bool operator <(int other) => T == num;
}

extension type Counter(String data) implements Box<num> {
  Type inherited() => type;
}

extension Read<T> on Box<T> {
  Type method([Type? argument]) => argument ?? T;
  Type get resolved => T;
  static const name = 'extension';
  static const message = '$name';
}

extension RecordRead on (int,) {
  int get $01 => 2;
}

extension type Source<T>(Object? data) {
  factory Source.create(T x) = Target<T, List<T>>.make;
}

extension type Target<T, U>(Object? data) implements Source<T> {
  factory Target.make(Object? x) {
    print(U);
    return Target(x);
  }
}

void main() {
  final counter = Counter('representation');
  print(counter.label);
  print(counter.inherited());
  var Counter(:length) = counter;
  print(length);
  var Box(:type) = counter;
  print(type);
  print(switch (counter) { < 0 => true, _ => false });
  final read = Read<Object>(counter).method;
  print(read());
  print(read(String));
  print(counter.resolved);
  final make = Source.create;
  make<double>(1.5);
  print(Read.message);
  print((1,).$01);
  Source<int>.create(1);
}
