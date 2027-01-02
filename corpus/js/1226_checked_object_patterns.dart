// ddc-wrong: dartdevc 3.6.2 does not check the value that an object pattern reads from a member whose type has the class's type parameter in a parameter position; the VM and dart2js do.
typedef Sink<T> = void Function(T);

class Base<T> {
  Base(this.field);
  Sink<T>? field;
  Sink<T>? get getter => field;
  Sink<T> method(int i) => (T x) {};

  /// Of the class itself: never fails.
  Object? own() {
    final Base<T>(:field, :getter, :method) = this;
    return [field, getter, method];
  }
}

class Child extends Base<int> {
  Child(super.field);
}

extension On on Base<num> {
  Object? read() {
    final Base<num>(field: value) = this;
    return value;
  }
}

extension type View(Base<int> base) implements Base<num> {
  Object? read() {
    final View(field: value) = this;
    return value;
  }
}

class Plain<T> {
  Plain(this.value, this.list);
  final T value;
  final List<T> list;
}

void step(String name, Object? Function() f) {
  try {
    f();
    print('$name: done');
  } on TypeError {
    print('$name: error');
  }
}

Object? bounded<B extends Base<num>>(B b) {
  final B(:field) = b;
  return field;
}

Future<Object?> later(Base<num> b) async {
  final Base<num>(:field) = await Future.value(b);
  return field;
}

Future<void> reads(String name, Base<num> b) async {
  step('$name own', b.own);
  step('$name field', () {
    final Base<num>(field: value) = b;
    return value;
  });
  step('$name getter', () {
    final Base<num>(:getter) = b;
    return getter;
  });
  step('$name method', () {
    final Base<num>(:method) = b;
    return method;
  });
  step('$name assigned', () {
    Object? value;
    Base<num>(field: value) = b;
    return value;
  });
  step('$name matched', () {
    if (b case Base<num>(field: final value?)) return value;
    return null;
  });
  step('$name logical', () {
    if (b case Base<num>(field: null) || Base<num>(getter: null)) return 1;
    return null;
  });
  step('$name switch', () {
    return switch (b as Object) {
      Base<num>(getter: final value?) => value,
      _ => null,
    };
  });
  step('$name compared', () {
    return switch (b) {
      Base<num>(field: == 1) => 1,
      _ => 2,
    };
  });
  step('$name for', () {
    for (final Base<num>(:field) in [b]) {
      if (field == null) return null;
    }
    return null;
  });
  step('$name nested', () {
    final (Base<num>(:field), _) = (b, 1);
    return field;
  });
  step('$name bound', () => bounded(b));
  step('$name extension', b.read);
  try {
    await later(b);
    print('$name async: done');
  } on TypeError {
    print('$name async: error');
  }
}

Future<void> main() async {
  await reads('right', Base<num>((num x) {}));
  await reads('int', Base<int>((int x) {}));
  await reads('child', Child((int x) {}));
  await reads('empty int', Base<int>(null));

  final view = View(Base<int>((int x) {}));
  step('view', () {
    final View(:field) = view;
    return field;
  });
  step('view this', view.read);

  final Plain<num>(:value, :list) = Plain<int>(1, [2]);
  print('$value $list');
  sharedReads(Once<int>());
  inferred(Bounded<int>((int x) => print('int $x')));
}

class Once<T> {
  Sink<T>? get f {
    print('read');
    return (T x) {};
  }
}

/// The patterns of one value share the read, and each one checks the value by its
/// own type.
void sharedReads(Object x) {
  step('shared or', () {
    if (x case Once<int>(f: null) || Once<num>(f: _)) print('matched');
    return null;
  });
  step('shared switch', () {
    switch (x) {
      case Once<int>(f: null):
        print('null');
      case Once<num>(f: _):
        print('matched');
    }
    return null;
  });
  step('shared expression', () {
    print(switch (x) {
      Once<int>(f: null) => 'null',
      Once<num>(f: _) => 'matched',
      _ => 'other',
    });
    return null;
  });
  step('shared of one type', () {
    switch (x) {
      case Once<int>(f: null):
        print('null');
      case Once<int>(f: final f?) when f is Sink<num>:
        print('num');
      case Once<int>(:final f?):
        print('matched ${f is Sink<int>}');
    }
    return null;
  });
}

class Bounded<T extends num> {
  Bounded(this.f);
  final Sink<T> f;
}

/// The type arguments that the pattern does not write are those of the value's static
/// type, and the bounds when it says nothing.
void inferred(Bounded<int> b) {
  step('inferred', () {
    final Bounded(:f) = b;
    f(7);
    return null;
  });
  step('inferred switch', () {
    switch (b) {
      case Bounded(:final f):
        f(8);
    }
    return null;
  });
  step('inferred nested', () {
    final (Bounded(f: g), n) = (b, 9);
    g(n);
    return null;
  });
  step('inferred bound', () {
    final Object o = b;
    if (o case Bounded(:final f)) return f;
    return null;
  });
}
