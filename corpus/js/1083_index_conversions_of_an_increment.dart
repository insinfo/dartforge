// The `dynamic` index of `x[i] op= v` is converted for `[]` and again for `[]=`: when,
// depends on the form, and on whether the value is used.
class Value {
  final bool fails;
  Value([this.fails = false]);
  Value operator +(Object? n) {
    print('plus');
    if (fails) throw 'operator';
    return this;
  }

  Value operator -(Object? n) => this + n;
}

class Store {
  final String fails;
  Store([this.fails = '']);
  Value operator [](Object? i) {
    print('read');
    if (fails == 'read') throw 'read';
    return Value(fails == 'operator');
  }

  void operator []=(int i, Value v) {
    print('write');
    if (fails == 'write') throw 'write';
  }
}

/// The index is converted for both operators.
class Strict {
  Value operator [](num i) {
    print('read');
    return Value();
  }

  void operator []=(int i, Value v) => print('write');
}

class Maybe {
  Value? operator [](Object? i) {
    print('read');
    return i == 'a' || i == 1 ? null : Value();
  }

  void operator []=(int i, Value? v) => print('write');
}

class Plain {
  final Map<Object?, Value> held = {};
}

extension Operators on Plain {
  Value operator [](Object? i) {
    print('read');
    return Value();
  }

  void operator []=(int i, Value v) => print('write');
}

extension type View(Plain p) {
  Value operator [](Object? i) {
    print('read');
    return Value();
  }

  void operator []=(int i, Value v) => print('write');
}

class Inner extends Store {
  Object? after(dynamic i) => super[i]++;
  Object? before(dynamic i) => ++super[i];
}

Value value() {
  print('value');
  return Value();
}

dynamic index(Object? i) {
  print('index');
  if (i == null) throw 'index';
  return i;
}

void show(String name, Object? Function() f) {
  print('- $name');
  try {
    print(f() is Value);
  } on TypeError {
    print('TypeError');
  } on String catch (e) {
    print('thrown $e');
  }
}

void forms(String name, Store Function() make, Object? i) {
  show('$name x++', () => make()[index(i)]++);
  show('$name x--', () => make()[index(i)]--);
  show('$name ++x', () => ++make()[index(i)]);
  show('$name +=', () => make()[index(i)] += value());
  show('$name x++ as a statement', () {
    make()[index(i)]++;
    return null;
  });
  show('$name ++x as a statement', () {
    ++make()[index(i)];
    return null;
  });
  show('$name += as a statement', () {
    make()[index(i)] += value();
    return null;
  });
  show('$name x++ in a loop', () {
    final x = make();
    for (var n = 0; n < 1; x[index(i)]++) {
      n++;
    }
    return null;
  });
}

void main() {
  for (final i in ['a', 1, null]) {
    for (final fails in ['', 'read', 'operator', 'write']) {
      forms('$i $fails', () => Store(fails), i);
    }
  }
  for (final dynamic i in ['a', 1, 1.5]) {
    show('strict x++', () => Strict()[i]++);
    show('strict ++x', () => ++Strict()[i]);
    show('extension x++', () => Plain()[i]++);
    show('extension ++x', () => ++Plain()[i]);
    show('extension type x++', () => View(Plain())[i]++);
    show('extension type ++x', () => ++View(Plain())[i]);
    show('super x++', () => Inner().after(i));
    show('super ++x', () => Inner().before(i));
    final Store? some = Store();
    show('null-aware x++', () => some?[i]++);
    show('null-aware ++x', () => ++some?[i]);
    final dynamic loose = Store();
    show('dynamic x++', () => loose[i]++);
    show('dynamic ++x', () => ++loose[i]);
    show('dynamic +=', () => loose[i] += value());
    show('??=', () => Maybe()[i] ??= value());
    show('??= as a statement', () {
      Maybe()[i] ??= value();
      return null;
    });
    show('dynamic ??=', () => (Maybe() as dynamic)[i] ??= value());
  }
  Store? none;
  show('null', () => none?[index(1)]++);
}
