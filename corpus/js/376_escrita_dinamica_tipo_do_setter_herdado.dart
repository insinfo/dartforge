// ddc-wrong: dartdevc 3.6.2 finds no 'x=' for a dynamic write when the runtime class overrides the field with a final field (NoSuchMethodError); the VM and dart2js -O2 throw TypeError for a value of the wrong type.
// A dynamic write to a final field that overrides an assignable member calls
// the inherited setter, and checks the value against that setter's type,
// instantiated for the runtime class (375 has the writes that go through).
// dart2js -O4 drops these checks (production_levels.tsv).

class A {
  int x = 1;
}

class B extends A {
  @override
  final int x = 2;
}

class G<T> {
  T? g;
}

class H extends G<int> {
  @override
  final int g = 7;
  int? get superG => super.g;
}

mixin MG<T> {
  T? mg;
}

class CG with MG<String> {
  @override
  final String mg = 'a';
  String? get superMg => super.mg;
}

class P<U> extends G<List<U>> {
  @override
  final List<U> g = <U>[];
  List<U>? get superG => super.g;
}

// The final field declared by a mixin over a setter of the class it is
// applied to.
class Store {
  num _v = 0;
  num get v => _v;
  set v(num n) => _v = n;
  num get raw => _v;
}

mixin FinalOver on Store {
  @override
  final int v = 2;
}

class Applied extends Store with FinalOver {}

String t(void Function() f) {
  try {
    f();
    return 'ok';
  } catch (e) {
    return e is NoSuchMethodError
        ? 'NoSuchMethodError'
        : e is TypeError
            ? 'TypeError'
            : 'other';
  }
}

void main() {
  dynamic b = B();
  print('int ${t(() => b.x = 'str')} ${t(() => b.x = 3)}');
  dynamic h = H();
  print('generico ${t(() => h.g = 'x')} ${t(() => h.g = 4)} ${(h as H).superG}');
  dynamic cg = CG();
  print('mixin generico ${t(() => cg.mg = 1)} ${t(() => cg.mg = 'b')} '
      '${(cg as CG).superMg}');
  dynamic p = P<int>();
  print('subclasse generica ${t(() => p.g = <String>['s'])} '
      '${t(() => p.g = <int>[5])} ${(p as P<int>).superG}');
  dynamic ap = Applied();
  print('final do mixin ${t(() => ap.v = 'x')} ${t(() => ap.v = 1.5)} '
      '${(ap as Applied).raw}');
}
