// Library of a09: classes with late fields read from receivers of static
// type L in this library (the `(recv[store] ?? recv.x)` read).

int inits = 0;

class L {
  late int noInit; // public, no initializer
  late final int finalNoInit;
  late final int withInit = _init(1);
  late int _privInit = _init(2); // private with initializer
  late int _privNoInit; // private without initializer (lateFields helper)
  late String? nullable; // potentially nullable: not rewritten
  late final int reentrant = _reent();
  late final int throwsOnce = _throwsOnce();
  bool _thrown = false;

  int _init(int k) {
    inits++;
    return k * 100;
  }

  int _reent() {
    // Reads itself during its own initialization: LateError? No: the VM
    // re-runs the initializer; a late final then sees it already set.
    return 7;
  }

  int _throwsOnce() {
    if (!_thrown) {
      _thrown = true;
      throw StateError('first');
    }
    return 42;
  }

  int get privInit => _privInit;
  set privInit(int v) => _privInit = v;
  int get privNoInit => _privNoInit;
  set privNoInit(int v) => _privNoInit = v;
}

class Gen<T> {
  late T value; // T may be nullable
  late final T fin;
}

class GenNN<T extends Object> {
  late T value;
}

String guard(String label, Object? Function() f) {
  try {
    return '$label=${f()}';
  } on StateError {
    return '$label=StateError';
  } on Error {
    return '$label=Error';
  }
}

String readAll(L l) => [
      guard('noInit', () => l.noInit),
      guard('finalNoInit', () => l.finalNoInit),
      guard('withInit', () => l.withInit),
      guard('privInit', () => l._privInit),
      guard('privNoInit', () => l._privNoInit),
      guard('nullable', () => l.nullable),
      guard('reentrant', () => l.reentrant),
      guard('throwsOnce', () => l.throwsOnce),
    ].join(' ');

String readGen<T>(Gen<T> g) => guard('gen', () => g.value);
String readGenFin<T>(Gen<T> g) => guard('genFin', () => g.fin);
String readGenNN<T extends Object>(GenNN<T> g) => guard('genNN', () => g.value);
