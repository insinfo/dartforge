extension type const Far(int value) {
  const Far.next(int value) : this.new(value + 1);
}

extension type const Named._(int value) {
  const Named.next(int value) : this._(value + 1);
}

extension type const One<T>(T value) {}

extension type Box<T>(List<T> items) {
  Type get type => T;
}

extension type Checked._(Object value) {
  factory Checked(Object value) {
    print('checked $value');
    return Checked._(value);
  }
}

typedef FarAlias = Far;
typedef Boxes<X> = Box<List<X>>;
typedef Same<X> = Box<X>;
typedef CheckedAlias = Checked;
