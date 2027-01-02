// The word `covariant` of an interface lets a parameter take more than the one of the
// inherited member. `super.m(x)` and `super.x = v` then have the type of the interface,
// and the superclass checks the value, after all the arguments.

const Object? text = 'text';
const Object? seven = 7;

void attempt(String name, Object? Function() body) {
  try {
    print('$name: ${body()}');
  } on TypeError {
    print('$name: TypeError');
  }
}

int seen(String s) {
  print('seen $s');
  return 1;
}

class Box {
  int size = 0;
  int written = 0;
  int _hidden = 0;
  late final int once;
  set both(int v) => written = v;
  void grow(int v) => size += v;
  void named({int by = 1}) => size += by;
  void optional([int v = 2]) => size += v;
  int operator +(int v) => size + v;
  void operator []=(int i, int v) => size = i * v;
  void two(int a, int b) => print('two $a $b');
  void list(List<int> v) => print('list $v');
  T same<T>(T v, int w) => v;
}

abstract class Wide {
  set size(covariant Object? v);
  set both(covariant Object? v);
  set once(covariant Object? v);
  set _hidden(covariant Object? v);
  void grow(covariant Object? v);
  void named({covariant Object? by});
  void optional([covariant Object? v]);
  int operator +(covariant Object? v);
  void operator []=(covariant Object? i, covariant Object? v);
  void two(covariant Object? a, covariant Object? b);
  void list(covariant List<Object?> v);
  T same<T>(T v, covariant Object? w);
}

mixin AddsWide implements Wide {}

mixin Plain {}

// Every form, in the class that has the mixin.
class Direct extends Box with AddsWide {
  Direct() {
    attempt('constructor', () {
      super.grow(text);
      return size;
    });
  }

  void all(Object? v) {
    attempt('field', () => super.size = v);
    attempt('setter', () {
      super.both = v;
      return written;
    });
    attempt('private field', () {
      super._hidden = v;
      return _hidden;
    });
    attempt('late final', () {
      super.once = v;
      return once;
    });
    attempt('method', () {
      super.grow(v);
      return size;
    });
    attempt('named', () {
      super.named(by: v);
      return size;
    });
    attempt('optional', () {
      super.optional(v);
      return size;
    });
    attempt('operator', () => super + v);
    attempt('index', () {
      super[2] = v;
      return size;
    });
    attempt('index of another type', () {
      super[v] = 3;
      return size;
    });
    attempt('generic', () => super.same<String>('a', v));
    attempt('tear-off', () {
      final void Function(Object?) f = super.grow;
      f(v);
      return size;
    });
    attempt('closure', () {
      final f = () => super.size = v;
      return f();
    });
  }

  void order(Object? v, dynamic d) {
    attempt('order', () {
      super.two(v, seen('second'));
      return 'taken';
    });
    attempt('order of a dynamic value', () {
      super.two(d, seen('second'));
      return 'taken';
    });
  }

  // The context of the literal is `List<Object?>`.
  void lists() {
    attempt('literal', () {
      super.list([1]);
      return 'taken';
    });
    attempt('list of int', () {
      super.list(<int>[1]);
      return 'taken';
    });
  }

  // Values that the implementation takes, with the accesses that read too.
  void compound() {
    super.size = 3;
    super.size += 2;
    super.size++;
    super.grow(4);
    print(super.size);
  }
}

// The member over the inherited one is further up, or under another mixin.
class Above extends Box with AddsWide {}

class Under extends Above {
  void put(Object? v) => super.size = v;
  void add(Object? v) => super.grow(v);
}

class UnderPlain extends Above with Plain {
  void put(Object? v) => super.size = v;
  void add(Object? v) => super.grow(v);
}

class BesidePlain extends Box with AddsWide, Plain {
  void put(Object? v) => super.size = v;
  void add(Object? v) => super.grow(v);
}

// An abstract declaration of the mixin itself.
mixin Declares {
  set size(covariant Object? v);
  void grow(covariant Object? v);
}

class OfMixin extends Box with Declares {
  void put(Object? v) => super.size = v;
  void add(Object? v) => super.grow(v);
}

// The class has the members too.
class Overrides extends Box with AddsWide {
  @override
  set size(covariant num v) => print('own $v');
  @override
  void grow(covariant num v) => print('own $v');
  void put(Object? v) => super.size = v;
  void add(Object? v) => super.grow(v);
}

// A field of the superclass over the inherited setter.
class WithFinal extends Box with AddsWide {
  @override
  final int size = 5;
}

class UnderFinal extends WithFinal {
  void put(Object? v) => super.size = v;
  void add(Object? v) => super.both = v;
}

// The word is in the implementation, and the interface takes more by its type argument.
class Checked {
  int size = 0;
  int kept = 0;
  void grow(covariant int v) => kept += v;
  set most(covariant int v) => kept = v;
}

abstract class Of<T> {
  void grow(T v);
  set most(T v);
}

mixin AddsOf<T> implements Of<T> {}

class OfNumber extends Checked with AddsOf<num> {
  void put(num v) => super.most = v;
  void add(num v) => super.grow(v);
}

void put(String name, void Function(Object?) put, void Function(Object?) add) {
  for (final v in [seven, text, null]) {
    attempt('$name put $v', () {
      put(v);
      return 'taken';
    });
    attempt('$name add $v', () {
      add(v);
      return 'taken';
    });
  }
}

void main() {
  Direct()
    ..all(seven)
    ..all(text)
    ..all(null)
    ..order(text, text)
    ..lists()
    ..compound();
  final u = Under(), p = UnderPlain(), b = BesidePlain(), m = OfMixin();
  put('Under', u.put, u.add);
  put('UnderPlain', p.put, p.add);
  put('BesidePlain', b.put, b.add);
  put('OfMixin', m.put, m.add);
  final o = Overrides(), f = UnderFinal();
  put('Overrides', o.put, o.add);
  put('UnderFinal', f.put, f.add);
  print([u.size, p.size, b.size, m.size, f.size, f.written]);
  final n = OfNumber();
  attempt('OfNumber put', () => n.put(1.5));
  attempt('OfNumber add', () => n.add(1.5));
  n
    ..put(1)
    ..add(2);
  print(n.kept);
}
