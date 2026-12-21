// Attacks `single_target` with private members: `Impl` (another library)
// implements `C` and cannot have C's private members. In the VM, `c._x`,
// `c._flags`, `c._flags = f` and `c._hook()` on an `Impl` throw
// NoSuchMethodError. No class below C declares `_x`/`_flags`/`_hook`, so an
// inlined body (`c._v`, `c._d.flags`) or the dropped empty call would not
// throw. `Other` declares members with the same private names, but of THIS
// library (different members). `WithNsm` has a noSuchMethod.

import 'a05_lib.dart';

class Impl implements C {
  @override
  int get pub => 1;
}

class Other implements C {
  // These are this library's `_x`/`_hook`, not a05_lib's.
  int get _x => 500;
  void _hook() => print('Other._hook (never called from a05_lib)');
  @override
  int get pub => 2;
}

class WithNsm implements C {
  @override
  int get pub => 3;
  @override
  dynamic noSuchMethod(Invocation i) => i.isGetter ? 77 : null;
}

void main() {
  final cs = <C>[C(5, Data()), Impl(), Other(), WithNsm()];
  for (final c in cs) {
    print('${c.pub}: ${readX(c)} ${readFlags(c)} ${writeFlags(c, 9)} ${hook(c)}');
  }
  // keep Other's own private members used
  final o = Other();
  print(o._x);
}
