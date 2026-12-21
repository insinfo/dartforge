// Attacks `inline_setter`: the setter's parameter `T a` is covariant by
// class; calling it through `C<num>` on a `C<int>` must throw a TypeError
// for a double. The inlined form writes the field directly: the check of the
// setter parameter is gone when the written field's type is wider
// (`Object?`), or when the field is a private (non-virtual) field.

class Holder {
  Object? o;
}

class C<T> {
  final Holder h = Holder();
  Object? _wide;
  T? _narrow;
  dynamic _dyn;
  set viaChain(T a) => h.o = a;
  set wide(T a) => _wide = a;
  set narrow(T a) => _narrow = a;
  set dyn(T a) {
    _dyn = a;
  }

  String dump() => '${h.o} $_wide $_narrow $_dyn';
}

class N<T extends Object?> {
  Object? _v;
  set v(T a) => _v = a;
  Object? get read => _v;
}

void tryIt(String label, void Function() f) {
  try {
    f();
    print('$label: ok');
  } on TypeError {
    print('$label: TypeError');
  } on Error {
    print('$label: Error');
  }
}

void main() {
  C<num> c = C<int>();
  tryIt('viaChain int', () => c.viaChain = 1);
  tryIt('viaChain double', () => c.viaChain = 1.5);
  tryIt('wide double', () => c.wide = 2.5);
  tryIt('narrow double', () => c.narrow = 3.5);
  tryIt('dyn double', () => c.dyn = 4.5);
  print(c.dump());

  N<Object?> n = N<String>();
  tryIt('n string', () => n.v = 's');
  tryIt('n null', () => n.v = null);
  tryIt('n int', () => n.v = 1);
  print(n.read);

  N<int?> m = N<int>();
  tryIt('m null', () => m.v = null);
  print(m.read);
}
