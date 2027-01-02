// The entry of a member (set): what makes its parameter covariant, by every caller.

void show(String label, Object? Function() body) {
  try {
    print('$label: ${body()}');
  } on TypeError {
    print('$label: TypeError');
  } on NoSuchMethodError {
    print('$label: NoSuchMethodError');
  }
}

// none
class CNone {
  set m(int x) { print('CNone $x'); }
}


void usesNone(String who, CNone v) {
  final dynamic d = v;
  show('$who dynamic 1', () { d.m = 1; return 'done'; });
  show('$who dynamic x', () { d.m = 'x'; return 'done'; });
  show('$who dynamic null', () { d.m = null; return 'done'; });
}

void noneCells() {
  usesNone('C', CNone());
}

// word
abstract class VWord {
  set m(Object? x);
}

class CWord implements VWord {
  @override
  set m(covariant int x) { print('CWord $x'); }
}

mixin UWord on VWord {
  Object? up(Object? x) {
    super.m = x;
    return null;
  }
}

class CUWord = CWord with UWord;


void usesWord(String who, VWord v) {
  final dynamic d = v;
  show('$who view 1', () { v.m = 1; return 'done'; });
  show('$who dynamic 1', () { d.m = 1; return 'done'; });
  show('$who view x', () { v.m = 'x'; return 'done'; });
  show('$who dynamic x', () { d.m = 'x'; return 'done'; });
  show('$who view null', () { v.m = null; return 'done'; });
  show('$who dynamic null', () { d.m = null; return 'done'; });
}

void wordCells() {
  usesWord('C', CWord());
  final UWord up = CUWord();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

// inherited
class VInherited {
  set m(covariant Object? x) { print('VInherited $x'); }
}

class CInherited extends VInherited {
  @override
  set m(int x) { print('CInherited $x'); }
}

mixin UInherited on VInherited {
  Object? up(Object? x) {
    super.m = x;
    return null;
  }
}

class CUInherited = CInherited with UInherited;


void usesInherited(String who, VInherited v) {
  final dynamic d = v;
  show('$who view 1', () { v.m = 1; return 'done'; });
  show('$who dynamic 1', () { d.m = 1; return 'done'; });
  show('$who view x', () { v.m = 'x'; return 'done'; });
  show('$who dynamic x', () { d.m = 'x'; return 'done'; });
  show('$who view null', () { v.m = null; return 'done'; });
  show('$who dynamic null', () { d.m = null; return 'done'; });
}

void inheritedCells() {
  usesInherited('C', CInherited());
  final UInherited up = CUInherited();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

// interface
abstract class VInterface {
  set m(covariant Object? x);
}

class CInterface implements VInterface {
  @override
  set m(int x) { print('CInterface $x'); }
}

mixin UInterface on VInterface {
  Object? up(Object? x) {
    super.m = x;
    return null;
  }
}

class CUInterface = CInterface with UInterface;


void usesInterface(String who, VInterface v) {
  final dynamic d = v;
  show('$who view 1', () { v.m = 1; return 'done'; });
  show('$who dynamic 1', () { d.m = 1; return 'done'; });
  show('$who view x', () { v.m = 'x'; return 'done'; });
  show('$who dynamic x', () { d.m = 'x'; return 'done'; });
  show('$who view null', () { v.m = null; return 'done'; });
  show('$who dynamic null', () { d.m = null; return 'done'; });
}

void interfaceCells() {
  usesInterface('C', CInterface());
  final UInterface up = CUInterface();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

// class
class VClass<T> {
  set m(T x) { print('VClass $x'); }
}

class CClass extends VClass<int> {}

mixin UClass<T> on VClass<T> {
  Object? up(T x) {
    super.m = x;
    return null;
  }
}

class CUClass = CClass with UClass<int>;


void usesClass(String who, VClass<Object?> v) {
  final dynamic d = v;
  show('$who view 1', () { v.m = 1; return 'done'; });
  show('$who dynamic 1', () { d.m = 1; return 'done'; });
  show('$who view x', () { v.m = 'x'; return 'done'; });
  show('$who dynamic x', () { d.m = 'x'; return 'done'; });
  show('$who view null', () { v.m = null; return 'done'; });
  show('$who dynamic null', () { d.m = null; return 'done'; });
}

void classCells() {
  usesClass('C', CClass());
  final UClass<Object?> up = CUClass();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

// classwide
class BClasswide {
  set m(int x) { print('BClasswide $x'); }
}

abstract class VClasswide<T> {
  set m(T x);
}

class CClasswide extends BClasswide implements VClasswide<int> {}

mixin UClasswide<T> on VClasswide<T> {
  Object? up(T x) {
    super.m = x;
    return null;
  }
}

class CUClasswide = CClasswide with UClasswide<int>;


void usesClasswide(String who, VClasswide<Object?> v) {
  final dynamic d = v;
  show('$who view 1', () { v.m = 1; return 'done'; });
  show('$who dynamic 1', () { d.m = 1; return 'done'; });
  show('$who view x', () { v.m = 'x'; return 'done'; });
  show('$who dynamic x', () { d.m = 'x'; return 'done'; });
  show('$who view null', () { v.m = null; return 'done'; });
  show('$who dynamic null', () { d.m = null; return 'done'; });
}

void classwideCells() {
  usesClasswide('C', CClasswide());
  final UClasswide<Object?> up = CUClasswide();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

// nsm
abstract class VNsm {
  set m(covariant Object? x);
}

class CNsm implements VNsm {
  @override
  set m(int x);
  @override
  dynamic noSuchMethod(Invocation i) { final r = 'nsm ${i.typeArguments} ${i.positionalArguments} ${i.namedArguments.length}'; if (i.isSetter || i.memberName == #[]=) print(r); return r; }
}

mixin UNsm on VNsm {
  Object? up(Object? x) {
    super.m = x;
    return null;
  }
}

class CUNsm = CNsm with UNsm;


void usesNsm(String who, VNsm v) {
  final dynamic d = v;
  show('$who view 1', () { v.m = 1; return 'done'; });
  show('$who dynamic 1', () { d.m = 1; return 'done'; });
  show('$who view x', () { v.m = 'x'; return 'done'; });
  show('$who dynamic x', () { d.m = 'x'; return 'done'; });
  show('$who view null', () { v.m = null; return 'done'; });
  show('$who dynamic null', () { d.m = null; return 'done'; });
}

void nsmCells() {
  usesNsm('C', CNsm());
  final UNsm up = CUNsm();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

// nsmclass
abstract class VNsmclass<T> {
  set m(T x);
}

class CNsmclass implements VNsmclass<int> {
  @override
  dynamic noSuchMethod(Invocation i) { final r = 'nsm ${i.typeArguments} ${i.positionalArguments} ${i.namedArguments.length}'; if (i.isSetter || i.memberName == #[]=) print(r); return r; }
}

mixin UNsmclass<T> on VNsmclass<T> {
  Object? up(T x) {
    super.m = x;
    return null;
  }
}

class CUNsmclass = CNsmclass with UNsmclass<int>;


void usesNsmclass(String who, VNsmclass<Object?> v) {
  final dynamic d = v;
  show('$who view 1', () { v.m = 1; return 'done'; });
  show('$who dynamic 1', () { d.m = 1; return 'done'; });
  show('$who view x', () { v.m = 'x'; return 'done'; });
  show('$who dynamic x', () { d.m = 'x'; return 'done'; });
  show('$who view null', () { v.m = null; return 'done'; });
  show('$who dynamic null', () { d.m = null; return 'done'; });
}

void nsmclassCells() {
  usesNsmclass('C', CNsmclass());
  final UNsmclass<Object?> up = CUNsmclass();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

void main() {
  print('== none');
  noneCells();
  print('== word');
  wordCells();
  print('== inherited');
  inheritedCells();
  print('== interface');
  interfaceCells();
  print('== class');
  classCells();
  print('== classwide');
  classwideCells();
  print('== nsm');
  nsmCells();
  print('== nsmclass');
  nsmclassCells();
}
