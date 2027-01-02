// The entry of a member (index): what makes its parameter covariant, by every caller. Another class has its own.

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
  void operator []=(int i, int x) { print('CNone $i $x'); }
}

class OtherNone extends CNone {
  @override
  void operator []=(int i, Object? x) { print('OtherNone $i $x'); }
}


void usesNone(String who, CNone v) {
  final dynamic d = v;
  show('$who dynamic 1', () { d[1] = 1; return 'done'; });
  show('$who dynamic x', () { d[1] = 'x'; return 'done'; });
  show('$who dynamic null', () { d[1] = null; return 'done'; });
}

void noneCells() {
  usesNone('C', CNone());
  usesNone('Other', OtherNone());
}

// word
abstract class VWord {
  void operator []=(int i, Object? x);
}

class CWord implements VWord {
  @override
  void operator []=(int i, covariant int x) { print('CWord $i $x'); }
}

mixin UWord on VWord {
  Object? up(Object? x) {
    super[1] = x;
    return null;
  }
}

class CUWord = CWord with UWord;

class OtherWord extends CWord {
  @override
  void operator []=(int i, Object? x) { print('OtherWord $i $x'); }
}


void usesWord(String who, VWord v) {
  final dynamic d = v;
  show('$who view 1', () { v[1] = 1; return 'done'; });
  show('$who dynamic 1', () { d[1] = 1; return 'done'; });
  show('$who view x', () { v[1] = 'x'; return 'done'; });
  show('$who dynamic x', () { d[1] = 'x'; return 'done'; });
  show('$who view null', () { v[1] = null; return 'done'; });
  show('$who dynamic null', () { d[1] = null; return 'done'; });
}

void wordCells() {
  usesWord('C', CWord());
  usesWord('Other', OtherWord());
  final UWord up = CUWord();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

// inherited
class VInherited {
  void operator []=(int i, covariant Object? x) { print('VInherited $i $x'); }
}

class CInherited extends VInherited {
  @override
  void operator []=(int i, int x) { print('CInherited $i $x'); }
}

mixin UInherited on VInherited {
  Object? up(Object? x) {
    super[1] = x;
    return null;
  }
}

class CUInherited = CInherited with UInherited;

class OtherInherited extends CInherited {
  @override
  void operator []=(int i, Object? x) { print('OtherInherited $i $x'); }
}


void usesInherited(String who, VInherited v) {
  final dynamic d = v;
  show('$who view 1', () { v[1] = 1; return 'done'; });
  show('$who dynamic 1', () { d[1] = 1; return 'done'; });
  show('$who view x', () { v[1] = 'x'; return 'done'; });
  show('$who dynamic x', () { d[1] = 'x'; return 'done'; });
  show('$who view null', () { v[1] = null; return 'done'; });
  show('$who dynamic null', () { d[1] = null; return 'done'; });
}

void inheritedCells() {
  usesInherited('C', CInherited());
  usesInherited('Other', OtherInherited());
  final UInherited up = CUInherited();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

// interface
abstract class VInterface {
  void operator []=(int i, covariant Object? x);
}

class CInterface implements VInterface {
  @override
  void operator []=(int i, int x) { print('CInterface $i $x'); }
}

mixin UInterface on VInterface {
  Object? up(Object? x) {
    super[1] = x;
    return null;
  }
}

class CUInterface = CInterface with UInterface;

class OtherInterface extends CInterface {
  @override
  void operator []=(int i, Object? x) { print('OtherInterface $i $x'); }
}


void usesInterface(String who, VInterface v) {
  final dynamic d = v;
  show('$who view 1', () { v[1] = 1; return 'done'; });
  show('$who dynamic 1', () { d[1] = 1; return 'done'; });
  show('$who view x', () { v[1] = 'x'; return 'done'; });
  show('$who dynamic x', () { d[1] = 'x'; return 'done'; });
  show('$who view null', () { v[1] = null; return 'done'; });
  show('$who dynamic null', () { d[1] = null; return 'done'; });
}

void interfaceCells() {
  usesInterface('C', CInterface());
  usesInterface('Other', OtherInterface());
  final UInterface up = CUInterface();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

// subclass
abstract class VSubclass {
  void operator []=(int i, covariant Object? x);
}

class BSubclass {
  void operator []=(int i, int x) { print('BSubclass $i $x'); }
}

class CSubclass extends BSubclass implements VSubclass {}

mixin USubclass on VSubclass {
  Object? up(Object? x) {
    super[1] = x;
    return null;
  }
}

class CUSubclass = CSubclass with USubclass;

class OtherSubclass extends CSubclass {
  @override
  void operator []=(int i, Object? x) { print('OtherSubclass $i $x'); }
}


void usesSubclass(String who, VSubclass v) {
  final dynamic d = v;
  show('$who view 1', () { v[1] = 1; return 'done'; });
  show('$who dynamic 1', () { d[1] = 1; return 'done'; });
  show('$who view x', () { v[1] = 'x'; return 'done'; });
  show('$who dynamic x', () { d[1] = 'x'; return 'done'; });
  show('$who view null', () { v[1] = null; return 'done'; });
  show('$who dynamic null', () { d[1] = null; return 'done'; });
}

void subclassCells() {
  usesSubclass('C', CSubclass());
  usesSubclass('Other', OtherSubclass());
  final USubclass up = CUSubclass();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

// mixin
abstract class VMixin {
  void operator []=(int i, covariant Object? x);
}

mixin MMixin {
  void operator []=(int i, int x) { print('MMixin $i $x'); }
}

class CMixin extends VMixin with MMixin {}

mixin UMixin on VMixin {
  Object? up(Object? x) {
    super[1] = x;
    return null;
  }
}

class CUMixin = CMixin with UMixin;

class OtherMixin extends CMixin {
  @override
  void operator []=(int i, Object? x) { print('OtherMixin $i $x'); }
}


void usesMixin(String who, VMixin v) {
  final dynamic d = v;
  show('$who view 1', () { v[1] = 1; return 'done'; });
  show('$who dynamic 1', () { d[1] = 1; return 'done'; });
  show('$who view x', () { v[1] = 'x'; return 'done'; });
  show('$who dynamic x', () { d[1] = 'x'; return 'done'; });
  show('$who view null', () { v[1] = null; return 'done'; });
  show('$who dynamic null', () { d[1] = null; return 'done'; });
}

void mixinCells() {
  usesMixin('C', CMixin());
  usesMixin('Other', OtherMixin());
  final UMixin up = CUMixin();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

// class
class VClass<T> {
  void operator []=(int i, T x) { print('VClass $i $x'); }
}

class CClass extends VClass<int> {}

mixin UClass<T> on VClass<T> {
  Object? up(T x) {
    super[1] = x;
    return null;
  }
}

class CUClass = CClass with UClass<int>;

class OtherClass extends CClass {
  @override
  void operator []=(int i, int x) { print('OtherClass $i $x'); }
}


void usesClass(String who, VClass<Object?> v) {
  final dynamic d = v;
  show('$who view 1', () { v[1] = 1; return 'done'; });
  show('$who dynamic 1', () { d[1] = 1; return 'done'; });
  show('$who view x', () { v[1] = 'x'; return 'done'; });
  show('$who dynamic x', () { d[1] = 'x'; return 'done'; });
  show('$who view null', () { v[1] = null; return 'done'; });
  show('$who dynamic null', () { d[1] = null; return 'done'; });
}

void classCells() {
  usesClass('C', CClass());
  usesClass('Other', OtherClass());
  final UClass<Object?> up = CUClass();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

// classwide
class BClasswide {
  void operator []=(int i, int x) { print('BClasswide $i $x'); }
}

abstract class VClasswide<T> {
  void operator []=(int i, T x);
}

class CClasswide extends BClasswide implements VClasswide<int> {}

mixin UClasswide<T> on VClasswide<T> {
  Object? up(T x) {
    super[1] = x;
    return null;
  }
}

class CUClasswide = CClasswide with UClasswide<int>;

class OtherClasswide extends CClasswide {
  @override
  void operator []=(int i, int x) { print('OtherClasswide $i $x'); }
}


void usesClasswide(String who, VClasswide<Object?> v) {
  final dynamic d = v;
  show('$who view 1', () { v[1] = 1; return 'done'; });
  show('$who dynamic 1', () { d[1] = 1; return 'done'; });
  show('$who view x', () { v[1] = 'x'; return 'done'; });
  show('$who dynamic x', () { d[1] = 'x'; return 'done'; });
  show('$who view null', () { v[1] = null; return 'done'; });
  show('$who dynamic null', () { d[1] = null; return 'done'; });
}

void classwideCells() {
  usesClasswide('C', CClasswide());
  usesClasswide('Other', OtherClasswide());
  final UClasswide<Object?> up = CUClasswide();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

// nsm
abstract class VNsm {
  void operator []=(int i, covariant Object? x);
}

class CNsm implements VNsm {
  @override
  void operator []=(int i, int x);
  @override
  dynamic noSuchMethod(Invocation i) { final r = 'nsm ${i.typeArguments} ${i.positionalArguments} ${i.namedArguments.length}'; if (i.isSetter || i.memberName == #[]=) print(r); return r; }
}

mixin UNsm on VNsm {
  Object? up(Object? x) {
    super[1] = x;
    return null;
  }
}

class CUNsm = CNsm with UNsm;

class OtherNsm extends CNsm {
  @override
  void operator []=(int i, Object? x) { print('OtherNsm $i $x'); }
}


void usesNsm(String who, VNsm v) {
  final dynamic d = v;
  show('$who view 1', () { v[1] = 1; return 'done'; });
  show('$who dynamic 1', () { d[1] = 1; return 'done'; });
  show('$who view x', () { v[1] = 'x'; return 'done'; });
  show('$who dynamic x', () { d[1] = 'x'; return 'done'; });
  show('$who view null', () { v[1] = null; return 'done'; });
  show('$who dynamic null', () { d[1] = null; return 'done'; });
}

void nsmCells() {
  usesNsm('C', CNsm());
  usesNsm('Other', OtherNsm());
  final UNsm up = CUNsm();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

// nsmclass
abstract class VNsmclass<T> {
  void operator []=(int i, T x);
}

class CNsmclass implements VNsmclass<int> {
  @override
  dynamic noSuchMethod(Invocation i) { final r = 'nsm ${i.typeArguments} ${i.positionalArguments} ${i.namedArguments.length}'; if (i.isSetter || i.memberName == #[]=) print(r); return r; }
}

mixin UNsmclass<T> on VNsmclass<T> {
  Object? up(T x) {
    super[1] = x;
    return null;
  }
}

class CUNsmclass = CNsmclass with UNsmclass<int>;

class OtherNsmclass extends CNsmclass {
  @override
  void operator []=(int i, int x) { print('OtherNsmclass $i $x'); }
}


void usesNsmclass(String who, VNsmclass<Object?> v) {
  final dynamic d = v;
  show('$who view 1', () { v[1] = 1; return 'done'; });
  show('$who dynamic 1', () { d[1] = 1; return 'done'; });
  show('$who view x', () { v[1] = 'x'; return 'done'; });
  show('$who dynamic x', () { d[1] = 'x'; return 'done'; });
  show('$who view null', () { v[1] = null; return 'done'; });
  show('$who dynamic null', () { d[1] = null; return 'done'; });
}

void nsmclassCells() {
  usesNsmclass('C', CNsmclass());
  usesNsmclass('Other', OtherNsmclass());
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
  print('== subclass');
  subclassCells();
  print('== mixin');
  mixinCells();
  print('== class');
  classCells();
  print('== classwide');
  classwideCells();
  print('== nsm');
  nsmCells();
  print('== nsmclass');
  nsmclassCells();
}
