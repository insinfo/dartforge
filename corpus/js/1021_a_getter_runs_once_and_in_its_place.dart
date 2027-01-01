// A property read may run a getter: once, before what is written after it, and
// even when nothing needs its value.
class Counter {
  int calls = 0;
  int get next => calls++;
  int get zero {
    calls++;
    return 0;
  }
}

class NeverCreated {}

class Throws {
  Object get value => throw 'read';
}

class Plain {
  final int index = 0;
}

class ThrowingIndex {
  int get index => throw 'index';
}

class Both extends ThrowingIndex implements Plain {}

class Changes {
  final void Function() change;
  Changes(this.change);

  dynamic get untyped {
    change();
    return (int n) => n;
  }

  int Function(int) get typed {
    change();
    return (int n) => n;
  }
}

void show(int y, {required int a}) => print('$a $y');

int top = 1;
int get changesTop => top = 5;

class Field {
  int v = 1;
  int get changed => v = 7;

  void call0() => show(a: v, changed);
}

void write(Plain object) {
  final list = const <int>[0];
  try {
    list[object.index] = 1;
  } catch (e) {
    print(e is String ? e : 'list');
  }
}

void main() {
  final c = Counter();
  final list = <int?>[null, 42];
  print(list[c.next]);
  print(c.calls);
  print(list[c.zero]);
  print(c.calls);
  list[c.zero] ??= 4;
  print('${c.calls} $list');

  try {
    print(Throws().value is NeverCreated);
  } catch (e) {
    print(e);
  }

  write(Both());

  var x = 1;
  final h = Changes(() => x = 2);
  print(h.untyped(x));
  x = 1;
  print(h.typed(x));

  x = 1;
  late final y = (x = 2);
  show(a: x, y);
  show(a: top, changesTop);
  Field().call0();
}
