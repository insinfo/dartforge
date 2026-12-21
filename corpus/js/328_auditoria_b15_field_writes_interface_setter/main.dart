// Attacks: non-final list fields proven arrays by field_writes.rs (current
// code, docs §16.10, reached by proven_array::this_field_array). The scan
// records a write through an interface's abstract setter as a write of that
// setter (spoiled_setters only affects forwarding setters) and a write
// through an interface's abstract field as a write of the interface's
// variable, never of the implementing class's field. own_sdk::non_virtual_field
// only looks at superclasses and mixins, so the implementing field stays a
// "plain" field. Writes here store a const list, an unmodifiable list and a
// fixed-length list; a later `items.add` read from `this` must throw
// UnsupportedError (push would mutate a const/fixed list).
import 'b15_lib.dart';

class Store implements HasItems, HasNames {
  @override
  List<int> items = [];
  @override
  List<String> names = [];

  String addItem(int v) {
    try {
      items.add(v);
      return 'added ${items.length} ${items.last}';
    } on UnsupportedError {
      return 'UnsupportedError ${items.length}';
    }
  }

  String addName(String v) {
    try {
      this.names.add(v);
      return 'added ${names.length}';
    } on UnsupportedError {
      return 'UnsupportedError ${names.length}';
    }
  }

  void fresh() {
    items = [];
    names = [];
  }
}

void main() {
  final s = Store();
  print(s.addItem(1));
  replaceItems(s, const [7]);
  print(s.addItem(2));
  print(s.items);
  replaceItems(s, List.unmodifiable([8, 9]));
  print(s.addItem(3));
  replaceItems(s, List.filled(2, 5, growable: false));
  print(s.addItem(4));
  s.resetToFixed();
  print(s.addItem(5));
  s.fresh();
  print(s.addItem(6));
  replaceNames(s);
  print(s.addName('n'));
  print(s.names);
  final HasItems h = s;
  h.items = const <int>[];
  print(s.addItem(10));
  print('${s.items.length} ${s.items.isEmpty}');
}
