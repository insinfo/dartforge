// vm-wrong: the implicit setter of a `late final` field whose type uses a type parameter of its class is covariant by class and must check its argument (a non-final `late T` and a `T?` field do throw TypeError); the VM 3.6.2 and 3.14.5 skip the check for `late final` alone, after which a getter of type `int` returns a `String`. dart2js -O2 checks; DDC skips it like the VM.
// A covariant `late final` field without an initializer (written once) is
// checked like any covariant field: the write of a value of the wrong type
// through a supertype is a TypeError, also when the field is already set
// (the check comes before the "already initialized" test). The private
// field stored through the `dart.lateFields` helper had no check, and the
// accessor pair tested "already initialized" first.

import 'l374_lib.dart';

class A<T> {
  late final T _p;
  late final T pub;
  T get p => _p;
}

class S<T> extends A<T> {}

// A class implemented elsewhere: its field is an accessor pair.
class B<T> {
  late final T _p;
  late final T pub;
}

class BI<T> implements B<T> {
  @override
  late final T _p;
  @override
  late final T pub;
}

mixin M<T> {
  late final T _m;
  late final T mp;
}

class WithM<T> with M<T> {}

// Only its existence matters: it makes `L` implemented outside its
// prototype chain. (A write of `_lf` through it calls the forwarder of a
// private member of another library, which the VM and dart2js order
// differently; not this case.)
class LI<T> implements L<T> {
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

class Init<T> {
  late final T _i = (null as T);
}

String k(Object e) => e is TypeError
    ? 'TypeError'
    : e is NoSuchMethodError
        ? 'NoSuchMethodError'
        : '$e'.contains('LateInitialization')
            ? 'LateError'
            : 'other';

String t(void Function() f) {
  try {
    f();
    return 'ok';
  } catch (e) {
    return k(e);
  }
}

void main() {
  for (final (name, make) in <(String, A<Object> Function())>[
    ('proprio', () => A<int>()),
    ('herdado', () => S<int>()),
  ]) {
    A<Object> a = make();
    print('$name privado: ${t(() => a._p = 's')} ${t(() => a._p = 1)} '
        '${t(() => a._p = 's')} ${t(() => a._p = 2)} ${(a as A<int>).p}');
    a = make();
    print('$name publico: ${t(() => a.pub = 's')} ${t(() => a.pub = 1)} '
        '${t(() => a.pub = 's')} ${t(() => a.pub = 2)}');
    dynamic d = make();
    print('$name dinamico: ${t(() => d._p = 's')} ${t(() => d._p = 1)} '
        '${t(() => d.pub = 's')} ${t(() => d.pub = 1)} ${t(() => d.pub = 's')}');
  }
  for (final (name, make) in <(String, B<Object> Function())>[
    ('com implementador', () => B<int>()),
    ('implementador', () => BI<int>()),
  ]) {
    B<Object> b = make();
    print('$name: ${t(() => b._p = 's')} ${t(() => b._p = 1)} '
        '${t(() => b._p = 's')} ${t(() => b.pub = 's')} ${t(() => b.pub = 1)} '
        '${t(() => b.pub = 's')}');
  }
  M<Object> m = WithM<int>();
  print('mixin: ${t(() => m._m = 's')} ${t(() => m._m = 1)} '
      '${t(() => m.mp = 's')} ${t(() => m.mp = 1)}');
  final L<int> l = L<int>();
  print('implementado em outra biblioteca: ${writeL(l, 's', t)} '
      '${writeL(l, 1, t)} ${writeL(l, 's', t)} ${writeL(l, 2, t)} ${l.lf} '
      '${LI<int>() is L<int>}');
  dynamic i = Init<int>();
  print('com inicializador: ${t(() => i._i = 1)}');
}
