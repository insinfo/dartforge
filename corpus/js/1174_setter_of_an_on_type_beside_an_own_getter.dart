// A bare name that its own class or mixin declares as a getter, and whose setter
// comes from an `on` type or from an interface: the native compiler refused the
// write. The value read by a compound one is the one of the own getter.
import 'dart:collection';

class Base {
  int n = 1;
  int get value => n;
  set value(int v) => n = v;
}

class Field {
  int value = 1;
  late int later;
  num wide = 1;
  int? maybe;
}

abstract class Reads {
  int get value;
}

abstract class Writes {
  set value(int v);
}

class Both implements Reads, Writes {
  int n = 1;
  int get value => n;
  set value(int v) => n = v;
}

mixin Doubled on Base {
  int get value => n * 2;

  void add() {
    value += 1;
  }

  void assign() {
    value = 5;
  }

  void increment() {
    value++;
    ++value;
    print('${value++} ${--value}');
  }

  void inClosure() {
    for (final f in [() => value += 1, () => value++]) {
      print(f());
    }
  }

  void overElements() {
    for (value in [3, 4]) {
      print('$n $value');
    }
  }

  void withThis() {
    this.value += 1;
    this.value++;
  }

  void withSuper() {
    super.value += 1;
    super.value++;
  }
}

class Counter extends Base with Doubled {}

/// The getter that the compound reads, and the setter that it writes, are then of a
/// class below the one of the mixin.
class Loud extends Base with Doubled {
  int get value => 100;

  set value(int v) {
    print('set $v');
    super.value = v;
  }
}

/// The write goes to the field of the object, as the read does.
class Kept extends Base with Doubled {
  int value = 10;
}

class KeptLate extends Base with Doubled {
  late int value = 20;
}

class KeptBelow extends Counter {
  int value = 30;
}

mixin OverField on Field {
  int get value => super.value * 2;
  int get later => 50;
  int get wide => 20;
  int? get maybe => null;

  void write() {
    value += 1;
    value = value + 1;
    later = 4;
    later += 1;
    wide += 1;
    wide = 2.5;
    wide++;
    maybe ??= 9;
    print('${super.value} ${super.later} ${super.wide} ${super.maybe}');
  }
}

class Fields extends Field with OverField {}

class SetFields extends Field with OverField {
  set value(int v) {
    print('field $v');
    super.value = v;
  }
}

mixin OnTwo on Reads, Writes {
  int get value => 10;

  void write() {
    value += 1;
    value = value + 2;
    value++;
  }
}

class Two extends Both with OnTwo {}

mixin Implementing on Reads implements Writes {
  int get value => 20;

  void write() {
    value += 1;
    value = value + 2;
    value++;
  }
}

class Implemented extends Both with Implementing {}

mixin First on Base {
  int get value => 30;
}

mixin Second on First {
  int get value => 40;

  void write() {
    value += 1;
  }
}

class Layers extends Base with First, Second {}

abstract class Abstract implements Writes {
  int get value => 5;

  void write() {
    value = 6;
    value += 1;
    value++;
  }
}

class Concrete extends Abstract {
  int n = 0;
  int get value => n * 10;
  set value(int v) => n = v;
}

class KeptAbstract extends Abstract {
  int value = 40;
}

class OnlySetter extends Abstract {
  set value(int v) => print('only $v');
}

abstract mixin class ForEnums implements Writes {
  int get value => 5;

  void write() {
    value = 6;
    value += 1;
  }
}

enum Level with ForEnums {
  low;

  set value(int v) => print('$name $v');
}

class Stack<T> {
  final List<T> all = [];
  T get value => all.last;
  set value(T v) => all.add(v);
}

mixin Bottom<T> on Stack<T> {
  T get value => all.first;

  void push(T v) {
    value = v;
    this.value = v;
  }
}

class Ints extends Stack<int> with Bottom<int> {}

class Hidden {
  int n = 1;
  int get _value => n;
  set _value(int v) => n = v;
}

mixin OverHidden on Hidden {
  int get _value => n * 2;

  void write() {
    _value += 1;
    _value++;
  }
}

class Shown extends Hidden with OverHidden {}

mixin FirstOfSdk on ListBase<int> {
  int get first => 7;

  void write() {
    first = 5;
    first += 1;
    first++;
  }
}

class Numbers extends ListBase<int> {
  final List<int> all = [1, 2];
  int get length => all.length;
  set length(int n) => all.length = n;
  int operator [](int i) => all[i];
  void operator []=(int i, int v) => all[i] = v;
}

class Marked extends Numbers with FirstOfSdk {}

void doubled(Doubled Function() make) {
  final forms = {
    'add': (Doubled d) => d.add(),
    'assign': (Doubled d) => d.assign(),
    'increment': (Doubled d) => d.increment(),
    'closure': (Doubled d) => d.inClosure(),
    'elements': (Doubled d) => d.overElements(),
    'this': (Doubled d) => d.withThis(),
    'super': (Doubled d) => d.withSuper(),
  };
  forms.forEach((name, form) {
    final d = make();
    form(d);
    print('$name ${d.n} ${d.value}');
  });
}

void main() {
  doubled(Counter.new);
  doubled(Loud.new);
  doubled(Kept.new);
  doubled(KeptLate.new);
  doubled(KeptBelow.new);
  final outside = Counter();
  outside.value += 1;
  outside.value++;
  print(outside.n);
  Fields().write();
  SetFields().write();
  print((Two()..write()).n);
  print((Implemented()..write()).n);
  print((Layers()..write()).n);
  print((Concrete()..write()).n);
  print((KeptAbstract()..write()).value);
  OnlySetter().write();
  Level.low.write();
  final ints = Ints()..push(4);
  print(ints.all);
  print((Shown()..write()).n);
  print((Marked()..write()).all);
}
