// A `dynamic` index of `a[i] op= v` is cast to what `[]` takes and to what `[]=`
// takes. The cast of `[]=` comes first when nobody reads the value of the
// assignment, except in `??=`, and last when it is read.
class Cells {
  int? operator [](num i) {
    print('read');
    return 1;
  }

  void operator []=(int i, int? v) => print('write');
}

void step(String name, void Function() f) {
  try {
    f();
    print('$name: done');
  } on TypeError catch (e) {
    final message = '$e';
    print('$name: ${message.contains("'int'") ? 'int' : 'num'}');
  }
}

int value() {
  print('value');
  return 1;
}

void main() {
  for (final dynamic i in <Object>['a', 1.5, 2]) {
    final c = Cells();
    step('$i written', () {
      c[i] = 1;
    });
    step('$i discarded ??=', () {
      c[i] ??= value();
    });
    step('$i read ??=', () {
      print(c[i] ??= value());
    });
  }
  test('a');
  test(1.5);
  test(2);
  loops('a');
  loops(2);
  narrow('a');
  narrow(1.5);
  narrow(2);
  lists(<String>['x']);
  lists(<int>[1]);
}

class Numbers {
  int operator [](num i) {
    print('read');
    return 1;
  }

  void operator []=(int i, int v) => print('write');
}

void test(dynamic i) {
  final c = Numbers();
  step('$i statement ++', () {
    c[i]++;
  });
  step('$i statement +=', () {
    c[i] += value();
  });
  step('$i read ++', () {
    print(c[i]++);
  });
  step('$i read prefix ++', () {
    print(++c[i]);
  });
  step('$i read +=', () {
    print(c[i] += value());
  });
  for (var n = 0; n < 1; n++, step('$i update', () => c[i]++)) {}
}

// Nobody reads the value of an assignment in the header of a `for` either, of a
// statement or of a collection.
void loops(dynamic i) {
  final c = Numbers();
  step('$i for update', () {
    for (var n = 0; n < 1; n++, c[i] += value()) {}
  });
  step('$i for first', () {
    for (c[i]++; false;) {}
  });
  step('$i list update', () {
    print([for (var n = 0; n < 1; n++, c[i] += value()) n]);
  });
  step('$i list update ++', () {
    print([for (var n = 0; n < 1; c[i]++, n++) n]);
  });
  step('$i set update', () {
    print({for (var n = 0; n < 1; n++, c[i]++) n});
  });
  step('$i map update', () {
    print({for (var n = 0; n < 1; n++, c[i] += value()) n: n});
  });
  step('$i list first', () {
    var n = 0;
    print([for (c[i] += value(); n < 1; n++) n]);
  });
  step('$i map first', () {
    var n = 0;
    print({for (c[i]++; n < 1; n++) n: () => n}.length);
  });
}

// `[]` takes less than `[]=`: a value that passes the first cast passes the
// second, but one that fails both is refused by the one that runs first.
class Narrow {
  int? operator [](int i) {
    print('read');
    return 1;
  }

  void operator []=(num i, int? v) => print('write');
}

void narrow(dynamic i) {
  final c = Narrow();
  step('$i narrow statement', () {
    c[i] = 1;
  });
  step('$i narrow discarded ??=', () {
    c[i] ??= 1;
  });
  final n = NarrowNumbers();
  step('$i narrow statement +=', () {
    n[i] += value();
  });
  step('$i narrow statement ++', () {
    n[i]++;
  });
  step('$i narrow read +=', () {
    print(n[i] += value());
  });
  step('$i narrow read ++', () {
    print(n[i]++);
  });
}

class NarrowNumbers {
  int operator [](int i) {
    print('read');
    return 1;
  }

  void operator []=(num i, int v) => print('write');
}

// A list of anything is not one of `int`, whatever it has.
class Lists {
  int operator [](List<dynamic> i) {
    print('read');
    return 1;
  }

  void operator []=(List<int> i, int v) => print('write');
}

void lists(dynamic i) {
  step('list statement', () {
    Lists()[i] += value();
  });
  step('list read', () {
    print(Lists()[i] += value());
  });
}
