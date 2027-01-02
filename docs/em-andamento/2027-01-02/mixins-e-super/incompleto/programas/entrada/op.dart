// The entry of a member (op): what makes its parameter covariant, by every caller.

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
  String operator +(int x) => 'CNone $x';
}


void usesNone(String who, CNone v) {
  final dynamic d = v;
  show('$who dynamic 1', () => d + 1);
  show('$who dynamic x', () => d + 'x');
  show('$who dynamic null', () => d + null);
}

void noneCells() {
  usesNone('C', CNone());
}

// word
abstract class VWord {
  String operator +(Object? x);
}

class CWord implements VWord {
  @override
  String operator +(covariant int x) => 'CWord $x';
}

mixin UWord on VWord {
  Object? up(Object? x) => super + x;
}

class CUWord = CWord with UWord;


void usesWord(String who, VWord v) {
  final dynamic d = v;
  show('$who view 1', () => v + 1);
  show('$who dynamic 1', () => d + 1);
  show('$who view x', () => v + 'x');
  show('$who dynamic x', () => d + 'x');
  show('$who view null', () => v + null);
  show('$who dynamic null', () => d + null);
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
  String operator +(covariant Object? x) => 'VInherited $x';
}

class CInherited extends VInherited {
  @override
  String operator +(int x) => 'CInherited $x';
}

mixin UInherited on VInherited {
  Object? up(Object? x) => super + x;
}

class CUInherited = CInherited with UInherited;


void usesInherited(String who, VInherited v) {
  final dynamic d = v;
  show('$who view 1', () => v + 1);
  show('$who dynamic 1', () => d + 1);
  show('$who view x', () => v + 'x');
  show('$who dynamic x', () => d + 'x');
  show('$who view null', () => v + null);
  show('$who dynamic null', () => d + null);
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
  String operator +(covariant Object? x);
}

class CInterface implements VInterface {
  @override
  String operator +(int x) => 'CInterface $x';
}

mixin UInterface on VInterface {
  Object? up(Object? x) => super + x;
}

class CUInterface = CInterface with UInterface;


void usesInterface(String who, VInterface v) {
  final dynamic d = v;
  show('$who view 1', () => v + 1);
  show('$who dynamic 1', () => d + 1);
  show('$who view x', () => v + 'x');
  show('$who dynamic x', () => d + 'x');
  show('$who view null', () => v + null);
  show('$who dynamic null', () => d + null);
}

void interfaceCells() {
  usesInterface('C', CInterface());
  final UInterface up = CUInterface();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

// subclass
abstract class VSubclass {
  String operator +(covariant Object? x);
}

class BSubclass {
  String operator +(int x) => 'BSubclass $x';
}

class CSubclass extends BSubclass implements VSubclass {}

mixin USubclass on VSubclass {
  Object? up(Object? x) => super + x;
}

class CUSubclass = CSubclass with USubclass;


void usesSubclass(String who, VSubclass v) {
  final dynamic d = v;
  show('$who view 1', () => v + 1);
  show('$who dynamic 1', () => d + 1);
  show('$who view x', () => v + 'x');
  show('$who dynamic x', () => d + 'x');
  show('$who view null', () => v + null);
  show('$who dynamic null', () => d + null);
}

void subclassCells() {
  usesSubclass('C', CSubclass());
  final USubclass up = CUSubclass();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

// mixin
abstract class VMixin {
  String operator +(covariant Object? x);
}

mixin MMixin {
  String operator +(int x) => 'MMixin $x';
}

class CMixin extends VMixin with MMixin {}

mixin UMixin on VMixin {
  Object? up(Object? x) => super + x;
}

class CUMixin = CMixin with UMixin;


void usesMixin(String who, VMixin v) {
  final dynamic d = v;
  show('$who view 1', () => v + 1);
  show('$who dynamic 1', () => d + 1);
  show('$who view x', () => v + 'x');
  show('$who dynamic x', () => d + 'x');
  show('$who view null', () => v + null);
  show('$who dynamic null', () => d + null);
}

void mixinCells() {
  usesMixin('C', CMixin());
  final UMixin up = CUMixin();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
}

// class
class VClass<T> {
  String operator +(T x) => 'VClass $x';
}

class CClass extends VClass<int> {}

mixin UClass<T> on VClass<T> {
  Object? up(T x) => super + x;
}

class CUClass = CClass with UClass<int>;


void usesClass(String who, VClass<Object?> v) {
  final dynamic d = v;
  show('$who view 1', () => v + 1);
  show('$who dynamic 1', () => d + 1);
  show('$who view x', () => v + 'x');
  show('$who dynamic x', () => d + 'x');
  show('$who view null', () => v + null);
  show('$who dynamic null', () => d + null);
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
  String operator +(int x) => 'BClasswide $x';
}

abstract class VClasswide<T> {
  String operator +(T x);
}

class CClasswide extends BClasswide implements VClasswide<int> {}

mixin UClasswide<T> on VClasswide<T> {
  Object? up(T x) => super + x;
}

class CUClasswide = CClasswide with UClasswide<int>;


void usesClasswide(String who, VClasswide<Object?> v) {
  final dynamic d = v;
  show('$who view 1', () => v + 1);
  show('$who dynamic 1', () => d + 1);
  show('$who view x', () => v + 'x');
  show('$who dynamic x', () => d + 'x');
  show('$who view null', () => v + null);
  show('$who dynamic null', () => d + null);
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
  String operator +(covariant Object? x);
}

class CNsm implements VNsm {
  @override
  String operator +(int x);
  @override
  dynamic noSuchMethod(Invocation i) { final r = 'nsm ${i.typeArguments} ${i.positionalArguments} ${i.namedArguments.length}'; if (i.isSetter || i.memberName == #[]=) print(r); return r; }
}

mixin UNsm on VNsm {
  Object? up(Object? x) => super + x;
}

class CUNsm = CNsm with UNsm;


void usesNsm(String who, VNsm v) {
  final dynamic d = v;
  show('$who view 1', () => v + 1);
  show('$who dynamic 1', () => d + 1);
  show('$who view x', () => v + 'x');
  show('$who dynamic x', () => d + 'x');
  show('$who view null', () => v + null);
  show('$who dynamic null', () => d + null);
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
  String operator +(T x);
}

class CNsmclass implements VNsmclass<int> {
  @override
  dynamic noSuchMethod(Invocation i) { final r = 'nsm ${i.typeArguments} ${i.positionalArguments} ${i.namedArguments.length}'; if (i.isSetter || i.memberName == #[]=) print(r); return r; }
}

mixin UNsmclass<T> on VNsmclass<T> {
  Object? up(T x) => super + x;
}

class CUNsmclass = CNsmclass with UNsmclass<int>;


void usesNsmclass(String who, VNsmclass<Object?> v) {
  final dynamic d = v;
  show('$who view 1', () => v + 1);
  show('$who dynamic 1', () => d + 1);
  show('$who view x', () => v + 'x');
  show('$who dynamic x', () => d + 'x');
  show('$who view null', () => v + null);
  show('$who dynamic null', () => d + null);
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
