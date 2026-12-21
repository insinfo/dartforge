// Shared library of a13: the base class whose trivial accessors are
// overridden only in the deferred library a13_deferred.dart.

final List<String> log = <String>[];

class Base {
  final int v;
  int _w = 0;
  Base(this.v);
  int get x => v; // overridden only in the deferred library
  set w(int a) => _w = a; // overridden only in the deferred library
  int get w => _w;
  void hook() {} // overridden only in the deferred library
  late final int lazy = v * 2;
}

String use(Base b) {
  b.w = 3;
  b.hook();
  return '${b.x} ${b.w} ${b.lazy}';
}
