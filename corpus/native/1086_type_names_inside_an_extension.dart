// In an extension, the type parameters of the class of the receiver are not in scope:
// `Item` is the class of the program.
class Item {
  const Item();
}

class Holder<Item> {}

extension Inspect on Holder<int> {
  bool test(Object x) => x is List<Item>;
  Type type() => Item;
  List<Object> made() => <Item>[];
  bool single(Object x) => x is Item;
  bool matches(Object x) => switch (x) {
        List<Item> _ => true,
        _ => false,
      };
  bool inside(Object x) => [1].map((_) => x is List<Item>).first;
}

extension Same<Item> on Holder<Item> {
  bool own(Object x) => x is List<Item>;
}

/// The same with a name of `dart:core`.
class Box<Object, int> {}

extension Core on Box<String, String> {
  bool accepts(dynamic x) => x is List<Object?>;
  int lengthOf(dynamic x) => (x as List<Object?>).length;
  bool whole(dynamic x) => x is List<int>;
  Future<bool> later(dynamic x) async {
    await Future<void>.value();
    return x is List<Object?>;
  }
}

Future<void> main() async {
  final h = Holder<int>();
  final l = <Item>[const Item()];
  print([h.test(l), h.test(<int>[]), h.single(const Item()), h.single(3), h.matches(l), h.inside(l)]);
  print([h.type() == Item, h.type() == int, h.made() is List<Item>, h.made() is List<int>]);
  print([h.own(l), h.own(<int>[])]);
  final b = Box<String, String>();
  final xs = <String>['hello'];
  print([b.accepts(xs), b.lengthOf(xs), b.whole(<int>[1]), b.whole(xs), await b.later(xs)]);
}
