// The unnamed constructor of an extension type called by its written name, `E.new(…)`: the
// primary constructor, a primary one declared as `E.new`, another one declared in the body, with
// type arguments, inferred, constant, through an alias and inside a closure.
extension type const Id(int value) {
  const Id.next(int value) : this.new(value + 1);
  factory Id.same(int value) = Id.new;
}

extension type Written.new(String text) {
  Written.twice(String text) : this('$text$text');
}

extension type Box<T>(List<T> items) {
  Type get type => T;
}

extension type Checked._(Object value) {
  factory Checked(Object value, {String tag = 'none'}) {
    print('checked $value $tag');
    return Checked._(value);
  }
}

extension type Generic<T>._(T value) {
  Generic.new(T value, [int times = 1]) : this._(value);
  Type get type => T;
}

typedef Alias = Id;
typedef Boxes<X> = Box<List<X>>;
typedef CheckedAlias = Checked;

int order = 0;
int next() => ++order;

void main() {
  print(Id.new(1).value);
  print(Id.next(1).value);
  print(Id.same(3).value);
  print(const Id.new(4).value);
  const Id constant = Id.new(5);
  print(constant.value);
  print(identical(const Id.new(6), const Id(6)));

  print(Written.new('a').text);
  print(Written('b').text);
  print(Written.twice('c').text);

  print(Box.new([1]).type);
  print(Box<num>.new([1]).type);
  final Box<Object> wide = Box.new([1]);
  print(wide.type);

  print(Checked.new('x').value);
  print(Checked.new('y', tag: 'written').value);
  print(Generic.new(1.5).type);
  print(Generic<num>.new(next(), next()).value);

  print(Alias.new(7).value);
  print(Boxes<int>.new([
    [2]
  ]).items);
  print(Boxes<int>.new([
    [2]
  ]).type);
  print(CheckedAlias.new(true).value);

  print([1, 2].map((x) => Id.new(x * 10).value).toList());
  print([1, 2].map(Id.new).toList());
  final Written Function(String) make = Written.new;
  print(make('tear-off').text);
}
