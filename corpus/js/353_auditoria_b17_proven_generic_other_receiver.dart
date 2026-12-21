// Attacks: proven arrays read from another receiver (d3921f55,
// accessor_inline::single_target ignores type arguments). Box<int> seen as
// Box<num>: the static element type of `b.items` is num, the reified one int;
// `add(1.5)` must throw TypeError, `push` would not check. Also a local alias
// without a declared type (`final ys = b.items;`, proven by
// body.rs) and the non-final field path. (own_sdk::covariant_field may keep a
// field mentioning T out of the proof; this checks it stays so.)

class Box<T> {
  final List<T> items = [];
  List<T> loose = [];
}

class IntBox extends Box<int> {}

String attempt(String name, void Function() f) {
  try {
    f();
    return '$name ok';
  } on TypeError {
    return '$name TypeError';
  }
}

void main() {
  final Box<num> b = Box<int>();
  print(attempt('final field', () => b.items.add(1.5)));
  print(attempt('final field int', () => b.items.add(2)));
  final ys = b.items;
  print(attempt('alias', () => ys.add(2.5)));
  print(attempt('loose field', () => b.loose.add(3.5)));
  final Box<Object> o = IntBox();
  print(attempt('subclass', () => o.items.add('s')));
  print(attempt('subclass loose', () => o.loose.add('s')));
  final Box<Object> d = Box<String>();
  print(attempt('string box', () => d.items.add(1)));
  print('${b.items} ${b.items.length} ${o.items.length} ${d.items}');
  final Box<Object?> any = Box<String>();
  print(attempt('null into String box', () => any.items.add(null)));
  // Other covariant parameters of SDK collections receiving `null`.
  final List<Object?> strings = <String>['a'];
  print(attempt('insert null', () => strings.insert(0, null)));
  print(attempt('index set null', () => strings[0] = null));
  print(attempt('addAll null', () => strings.addAll(<Object?>[null])));
  print(attempt('contains null', () => print(strings.contains(null))));
  print(attempt('remove null', () => print(strings.remove(null))));
  final Set<Object?> set = <String>{'s'};
  print(attempt('set add null', () => set.add(null)));
  final Map<Object?, Object?> map = <String, int>{'k': 1};
  print(attempt('map key null', () => map[null] = 1));
  print(attempt('map value null', () => map['k'] = null));
  print(attempt('map read null', () => print(map[null])));
  final List<Object?> nullable = <String?>['n'];
  print(attempt('nullable list add null', () => nullable.add(null)));
  print('$strings $set $map $nullable');
  for (final x in b.items) {
    print('item $x ${x.runtimeType}');
  }
}
