// `add` into a list made by a literal whose type is not the one the
// receiver's static type gives it: a field without a declared type that
// takes a wider type from the getter it overrides (final and mutable), a
// local declared with a type that is not a `List` and promoted, and a field
// whose type mentions the class's type parameter, filled through `dynamic`
// by an object with another type argument (directly and through a
// forwarding setter). Each `add` of a wrong element throws; the `add`
// through the list's own type is stored (JS311).

abstract class Base {
  List<Object> get stash;
}

abstract class MutableBase {
  List<Object> get stash;
  set stash(List<Object> v);
}

class Fixed implements Base {
  final stash = <int>[];
  void put(Object v) => stash.add(v);
}

class Mutable implements MutableBase {
  var stash = <int>[];
  void put(Object v) => stash.add(v);
}

class Plain {
  final stash = <int>[];
  void put(int v) => stash.add(v);
}

class Box<T> {
  List<T> _stash = [];
  void seed(dynamic dst, T v) {
    dst._stash = [v];
  }

  void put(T v) => _stash.add(v);
}

class Relay<T> {
  List<T> _items = [];
  set _relay(List<T> v) => _items = v;
  void clear() => _relay = [];
  void seed(dynamic dst, T v) {
    dst._relay = [v];
  }

  void put(T v) => _items.add(v);
}

void attempt(String what, void Function() f) {
  try {
    f();
    print('$what: stored');
  } on TypeError {
    print('$what: TypeError');
  }
}

void main() {
  final fixed = Fixed();
  attempt('override final', () => fixed.put('s'));
  final mutable = Mutable();
  attempt('override mutable', () => mutable.put('s'));
  final plain = Plain();
  attempt('own type', () => plain.put(1));

  final Object o = [1];
  if (o is List<Object>) {
    attempt('promoted Object', () => o.add('s'));
  }
  final dynamic d = [1];
  if (d is List<Object>) {
    attempt('promoted dynamic', () => d.add('s'));
  }
  final Object? n = [1];
  if (n is List<Object>) {
    final copy = n;
    attempt('promoted copy', () => copy.add('s'));
  }
  final Iterable<num> it = [1];
  if (it is List<num>) {
    attempt('promoted Iterable', () => it.add(2.5));
  }

  final box = Box<Object>();
  Box<int>().seed(box, 1);
  attempt('dynamic generic', () => box.put('s'));
  final relay = Relay<Object>();
  Relay<int>().seed(relay, 1);
  attempt('dynamic generic relay', () => relay.put('s'));

  print('${fixed.stash} ${mutable.stash} ${plain.stash} $o $d $n $it');
  print('${box._stash} ${relay._items}');
}
