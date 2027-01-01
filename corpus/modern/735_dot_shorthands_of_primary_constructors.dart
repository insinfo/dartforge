// requer-dart: 3.10
// Dot shorthands (3.10) of the primary constructor of an extension type, which
// the element model does not keep as a function (FE56), and of generic
// constructors torn off in a chain (FE57).

extension type const Id(int raw) {
  static const Id one = .new(1);
  static const List<Id> all = [.new(1), one, const .new(2)];
}

extension type const Named.of(String text) {
  static const Named empty = .of('');
}

extension type Plain(int raw) {
  Plain.twice(int raw) : this(raw * 2);
}

extension type const Cell<T>(T value) {
  T get twice => value;
}

class Holder {
  final Id id;
  final Cell<num> cell;
  const Holder([this.id = const .new(7), this.cell = const .new(2.5)]);
}

class Box<T extends Object> {
  final T value;
  const Box(this.value);
  Box.list(List<T> values) : value = values.first;
  factory Box.copy(Box<T> other) => Box<T>(other.value);
  @override
  String toString() => 'Box<$T>($value)';
}

void show(Cell<Object?> cell, [Id id = const .new(9)]) {
  final value = cell.value;
  print('${value is int} $value ${id.raw}');
}

void main() {
  print(Id.one.raw);
  print(identical(Id.one, Id.all[1]));
  print([for (final id in Id.all) id.raw]);
  print(Named.empty.text.isEmpty);
  const Named named = .of('text');
  print(named.text);
  const holder = Holder();
  print('${holder.id.raw} ${holder.cell.value}');

  Plain plain = .new(3);
  print(plain.raw);
  plain = .twice(3);
  print(plain.raw);
  Cell<int> cell = .new(4);
  print(cell.twice);
  Cell<num> wide = .new(4);
  List<num> values = [wide.value];
  print(values);
  Cell<List<num>> list = .new([1, 2]);
  print(list.value is List<int>);
  Cell<List<int>>? nullable = .new([1]);
  print(nullable.value is List<int>);
  show(.new(5));
  show(.new('text'), .new(6));

  Id id = .new.call(8);
  print(id.raw);
  cell = .new.call(9);
  print(cell.value);
  Box<int> box = .new.call(7);
  print(box);
  box = .list.call([1, 2]);
  print(box);
  Box<num> number = .new.call(1);
  print(number);
  number = .copy.call(number);
  print(number);
  try {
    number = .copy.call(box);
    print(number);
  } on TypeError {
    print('type error');
  }
}
