// The entry of a member (two): what makes its parameter covariant, by every caller. Another class has its own.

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
  String m(int a, int x) => 'CNone $a $x';
}

class OtherNone extends CNone {
  @override
  String m(int a, Object? x) => 'OtherNone $a $x';
}


void usesNone(String who, CNone v) {
  final dynamic d = v;
  show('$who dynamic 1', () => d.m(1, 1));
  show('$who dynamic x', () => d.m(1, 'x'));
  show('$who dynamic null', () => d.m(1, null));
  final f = v.m;
  final dynamic g = f;
  show('$who torn dynamic 1', () => g(1, 1));
  show('$who apply 1', () => Function.apply(f, [1, 1]));
  show('$who torn dynamic x', () => g(1, 'x'));
  show('$who apply x', () => Function.apply(f, [1, 'x']));
  show('$who torn dynamic null', () => g(1, null));
  show('$who apply null', () => Function.apply(f, [1, null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function(int, int), f is String Function(int, Object?), f is String Function(int, String), f is String Function(int, int?)]}');
  print('$who same ${f == v.m}');
}

void noneCells() {
  usesNone('C', CNone());
  usesNone('Other', OtherNone());
}

// word
abstract class VWord {
  String m(int a, Object? x);
}

class CWord implements VWord {
  @override
  String m(int a, covariant int x) => 'CWord $a $x';
}

mixin UWord on VWord {
  Object? up(Object? x) => super.m(1, x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUWord = CWord with UWord;

class OtherWord extends CWord {
  @override
  String m(int a, Object? x) => 'OtherWord $a $x';
}


void usesWord(String who, VWord v) {
  final dynamic d = v;
  show('$who view 1', () => v.m(1, 1));
  show('$who dynamic 1', () => d.m(1, 1));
  show('$who view x', () => v.m(1, 'x'));
  show('$who dynamic x', () => d.m(1, 'x'));
  show('$who view null', () => v.m(1, null));
  show('$who dynamic null', () => d.m(1, null));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f(1, 1));
  show('$who torn dynamic 1', () => g(1, 1));
  show('$who apply 1', () => Function.apply(f, [1, 1]));
  show('$who torn x', () => f(1, 'x'));
  show('$who torn dynamic x', () => g(1, 'x'));
  show('$who apply x', () => Function.apply(f, [1, 'x']));
  show('$who torn null', () => f(1, null));
  show('$who torn dynamic null', () => g(1, null));
  show('$who apply null', () => Function.apply(f, [1, null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function(int, int), f is String Function(int, Object?), f is String Function(int, String), f is String Function(int, int?)]}');
  print('$who same ${f == v.m}');
}

void wordCells() {
  usesWord('C', CWord());
  usesWord('Other', OtherWord());
  final UWord up = CUWord();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
  final dynamic torn = up.torn;
  show('super torn 1', () => torn(1, 1));
  show('super torn x', () => torn(1, 'x'));
  show('super torn null', () => torn(1, null));
  print('super type ${[torn is String Function(int, int), torn is String Function(int, Object?), torn is String Function(int, String), torn is String Function(int, int?)]}');
  print('super same ${up.same}');
}

// inherited
class VInherited {
  String m(int a, covariant Object? x) => 'VInherited $a $x';
}

class CInherited extends VInherited {
  @override
  String m(int a, int x) => 'CInherited $a $x';
}

mixin UInherited on VInherited {
  Object? up(Object? x) => super.m(1, x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUInherited = CInherited with UInherited;

class OtherInherited extends CInherited {
  @override
  String m(int a, Object? x) => 'OtherInherited $a $x';
}


void usesInherited(String who, VInherited v) {
  final dynamic d = v;
  show('$who view 1', () => v.m(1, 1));
  show('$who dynamic 1', () => d.m(1, 1));
  show('$who view x', () => v.m(1, 'x'));
  show('$who dynamic x', () => d.m(1, 'x'));
  show('$who view null', () => v.m(1, null));
  show('$who dynamic null', () => d.m(1, null));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f(1, 1));
  show('$who torn dynamic 1', () => g(1, 1));
  show('$who apply 1', () => Function.apply(f, [1, 1]));
  show('$who torn x', () => f(1, 'x'));
  show('$who torn dynamic x', () => g(1, 'x'));
  show('$who apply x', () => Function.apply(f, [1, 'x']));
  show('$who torn null', () => f(1, null));
  show('$who torn dynamic null', () => g(1, null));
  show('$who apply null', () => Function.apply(f, [1, null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function(int, int), f is String Function(int, Object?), f is String Function(int, String), f is String Function(int, int?)]}');
  print('$who same ${f == v.m}');
}

void inheritedCells() {
  usesInherited('C', CInherited());
  usesInherited('Other', OtherInherited());
  final UInherited up = CUInherited();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
  final dynamic torn = up.torn;
  show('super torn 1', () => torn(1, 1));
  show('super torn x', () => torn(1, 'x'));
  show('super torn null', () => torn(1, null));
  print('super type ${[torn is String Function(int, int), torn is String Function(int, Object?), torn is String Function(int, String), torn is String Function(int, int?)]}');
  print('super same ${up.same}');
}

// interface
abstract class VInterface {
  String m(int a, covariant Object? x);
}

class CInterface implements VInterface {
  @override
  String m(int a, int x) => 'CInterface $a $x';
}

mixin UInterface on VInterface {
  Object? up(Object? x) => super.m(1, x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUInterface = CInterface with UInterface;

class OtherInterface extends CInterface {
  @override
  String m(int a, Object? x) => 'OtherInterface $a $x';
}


void usesInterface(String who, VInterface v) {
  final dynamic d = v;
  show('$who view 1', () => v.m(1, 1));
  show('$who dynamic 1', () => d.m(1, 1));
  show('$who view x', () => v.m(1, 'x'));
  show('$who dynamic x', () => d.m(1, 'x'));
  show('$who view null', () => v.m(1, null));
  show('$who dynamic null', () => d.m(1, null));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f(1, 1));
  show('$who torn dynamic 1', () => g(1, 1));
  show('$who apply 1', () => Function.apply(f, [1, 1]));
  show('$who torn x', () => f(1, 'x'));
  show('$who torn dynamic x', () => g(1, 'x'));
  show('$who apply x', () => Function.apply(f, [1, 'x']));
  show('$who torn null', () => f(1, null));
  show('$who torn dynamic null', () => g(1, null));
  show('$who apply null', () => Function.apply(f, [1, null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function(int, int), f is String Function(int, Object?), f is String Function(int, String), f is String Function(int, int?)]}');
  print('$who same ${f == v.m}');
}

void interfaceCells() {
  usesInterface('C', CInterface());
  usesInterface('Other', OtherInterface());
  final UInterface up = CUInterface();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
  final dynamic torn = up.torn;
  show('super torn 1', () => torn(1, 1));
  show('super torn x', () => torn(1, 'x'));
  show('super torn null', () => torn(1, null));
  print('super type ${[torn is String Function(int, int), torn is String Function(int, Object?), torn is String Function(int, String), torn is String Function(int, int?)]}');
  print('super same ${up.same}');
}

// subclass
abstract class VSubclass {
  String m(int a, covariant Object? x);
}

class BSubclass {
  String m(int a, int x) => 'BSubclass $a $x';
}

class CSubclass extends BSubclass implements VSubclass {}

mixin USubclass on VSubclass {
  Object? up(Object? x) => super.m(1, x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUSubclass = CSubclass with USubclass;

class OtherSubclass extends CSubclass {
  @override
  String m(int a, Object? x) => 'OtherSubclass $a $x';
}


void usesSubclass(String who, VSubclass v) {
  final dynamic d = v;
  show('$who view 1', () => v.m(1, 1));
  show('$who dynamic 1', () => d.m(1, 1));
  show('$who view x', () => v.m(1, 'x'));
  show('$who dynamic x', () => d.m(1, 'x'));
  show('$who view null', () => v.m(1, null));
  show('$who dynamic null', () => d.m(1, null));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f(1, 1));
  show('$who torn dynamic 1', () => g(1, 1));
  show('$who apply 1', () => Function.apply(f, [1, 1]));
  show('$who torn x', () => f(1, 'x'));
  show('$who torn dynamic x', () => g(1, 'x'));
  show('$who apply x', () => Function.apply(f, [1, 'x']));
  show('$who torn null', () => f(1, null));
  show('$who torn dynamic null', () => g(1, null));
  show('$who apply null', () => Function.apply(f, [1, null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function(int, int), f is String Function(int, Object?), f is String Function(int, String), f is String Function(int, int?)]}');
  print('$who same ${f == v.m}');
}

void subclassCells() {
  usesSubclass('C', CSubclass());
  usesSubclass('Other', OtherSubclass());
  final USubclass up = CUSubclass();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
  final dynamic torn = up.torn;
  show('super torn 1', () => torn(1, 1));
  show('super torn x', () => torn(1, 'x'));
  show('super torn null', () => torn(1, null));
  print('super type ${[torn is String Function(int, int), torn is String Function(int, Object?), torn is String Function(int, String), torn is String Function(int, int?)]}');
  print('super same ${up.same}');
}

// mixin
abstract class VMixin {
  String m(int a, covariant Object? x);
}

mixin MMixin {
  String m(int a, int x) => 'MMixin $a $x';
}

class CMixin extends VMixin with MMixin {}

mixin UMixin on VMixin {
  Object? up(Object? x) => super.m(1, x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUMixin = CMixin with UMixin;

class OtherMixin extends CMixin {
  @override
  String m(int a, Object? x) => 'OtherMixin $a $x';
}


void usesMixin(String who, VMixin v) {
  final dynamic d = v;
  show('$who view 1', () => v.m(1, 1));
  show('$who dynamic 1', () => d.m(1, 1));
  show('$who view x', () => v.m(1, 'x'));
  show('$who dynamic x', () => d.m(1, 'x'));
  show('$who view null', () => v.m(1, null));
  show('$who dynamic null', () => d.m(1, null));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f(1, 1));
  show('$who torn dynamic 1', () => g(1, 1));
  show('$who apply 1', () => Function.apply(f, [1, 1]));
  show('$who torn x', () => f(1, 'x'));
  show('$who torn dynamic x', () => g(1, 'x'));
  show('$who apply x', () => Function.apply(f, [1, 'x']));
  show('$who torn null', () => f(1, null));
  show('$who torn dynamic null', () => g(1, null));
  show('$who apply null', () => Function.apply(f, [1, null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function(int, int), f is String Function(int, Object?), f is String Function(int, String), f is String Function(int, int?)]}');
  print('$who same ${f == v.m}');
}

void mixinCells() {
  usesMixin('C', CMixin());
  usesMixin('Other', OtherMixin());
  final UMixin up = CUMixin();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
  final dynamic torn = up.torn;
  show('super torn 1', () => torn(1, 1));
  show('super torn x', () => torn(1, 'x'));
  show('super torn null', () => torn(1, null));
  print('super type ${[torn is String Function(int, int), torn is String Function(int, Object?), torn is String Function(int, String), torn is String Function(int, int?)]}');
  print('super same ${up.same}');
}

// class
class VClass<T> {
  String m(int a, T x) => 'VClass $a $x';
}

class CClass extends VClass<int> {}

mixin UClass<T> on VClass<T> {
  Object? up(T x) => super.m(1, x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUClass = CClass with UClass<int>;

class OtherClass extends CClass {
  @override
  String m(int a, int x) => 'OtherClass $a $x';
}


void usesClass(String who, VClass<Object?> v) {
  final dynamic d = v;
  show('$who view 1', () => v.m(1, 1));
  show('$who dynamic 1', () => d.m(1, 1));
  show('$who view x', () => v.m(1, 'x'));
  show('$who dynamic x', () => d.m(1, 'x'));
  show('$who view null', () => v.m(1, null));
  show('$who dynamic null', () => d.m(1, null));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f(1, 1));
  show('$who torn dynamic 1', () => g(1, 1));
  show('$who apply 1', () => Function.apply(f, [1, 1]));
  show('$who torn x', () => f(1, 'x'));
  show('$who torn dynamic x', () => g(1, 'x'));
  show('$who apply x', () => Function.apply(f, [1, 'x']));
  show('$who torn null', () => f(1, null));
  show('$who torn dynamic null', () => g(1, null));
  show('$who apply null', () => Function.apply(f, [1, null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function(int, int), f is String Function(int, Object?), f is String Function(int, String), f is String Function(int, int?)]}');
  print('$who same ${f == v.m}');
}

void classCells() {
  usesClass('C', CClass());
  usesClass('Other', OtherClass());
  final UClass<Object?> up = CUClass();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
  final dynamic torn = up.torn;
  show('super torn 1', () => torn(1, 1));
  show('super torn x', () => torn(1, 'x'));
  show('super torn null', () => torn(1, null));
  print('super type ${[torn is String Function(int, int), torn is String Function(int, Object?), torn is String Function(int, String), torn is String Function(int, int?)]}');
  print('super same ${up.same}');
}

// classwide
class BClasswide {
  String m(int a, int x) => 'BClasswide $a $x';
}

abstract class VClasswide<T> {
  String m(int a, T x);
}

class CClasswide extends BClasswide implements VClasswide<int> {}

mixin UClasswide<T> on VClasswide<T> {
  Object? up(T x) => super.m(1, x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUClasswide = CClasswide with UClasswide<int>;

class OtherClasswide extends CClasswide {
  @override
  String m(int a, int x) => 'OtherClasswide $a $x';
}


void usesClasswide(String who, VClasswide<Object?> v) {
  final dynamic d = v;
  show('$who view 1', () => v.m(1, 1));
  show('$who dynamic 1', () => d.m(1, 1));
  show('$who view x', () => v.m(1, 'x'));
  show('$who dynamic x', () => d.m(1, 'x'));
  show('$who view null', () => v.m(1, null));
  show('$who dynamic null', () => d.m(1, null));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f(1, 1));
  show('$who torn dynamic 1', () => g(1, 1));
  show('$who apply 1', () => Function.apply(f, [1, 1]));
  show('$who torn x', () => f(1, 'x'));
  show('$who torn dynamic x', () => g(1, 'x'));
  show('$who apply x', () => Function.apply(f, [1, 'x']));
  show('$who torn null', () => f(1, null));
  show('$who torn dynamic null', () => g(1, null));
  show('$who apply null', () => Function.apply(f, [1, null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function(int, int), f is String Function(int, Object?), f is String Function(int, String), f is String Function(int, int?)]}');
  print('$who same ${f == v.m}');
}

void classwideCells() {
  usesClasswide('C', CClasswide());
  usesClasswide('Other', OtherClasswide());
  final UClasswide<Object?> up = CUClasswide();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
  final dynamic torn = up.torn;
  show('super torn 1', () => torn(1, 1));
  show('super torn x', () => torn(1, 'x'));
  show('super torn null', () => torn(1, null));
  print('super type ${[torn is String Function(int, int), torn is String Function(int, Object?), torn is String Function(int, String), torn is String Function(int, int?)]}');
  print('super same ${up.same}');
}

// nsm
abstract class VNsm {
  String m(int a, covariant Object? x);
}

class CNsm implements VNsm {
  @override
  String m(int a, int x);
  @override
  dynamic noSuchMethod(Invocation i) { final r = 'nsm ${i.typeArguments} ${i.positionalArguments} ${i.namedArguments.length}'; if (i.isSetter || i.memberName == #[]=) print(r); return r; }
}

mixin UNsm on VNsm {
  Object? up(Object? x) => super.m(1, x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUNsm = CNsm with UNsm;

class OtherNsm extends CNsm {
  @override
  String m(int a, Object? x) => 'OtherNsm $a $x';
}


void usesNsm(String who, VNsm v) {
  final dynamic d = v;
  show('$who view 1', () => v.m(1, 1));
  show('$who dynamic 1', () => d.m(1, 1));
  show('$who view x', () => v.m(1, 'x'));
  show('$who dynamic x', () => d.m(1, 'x'));
  show('$who view null', () => v.m(1, null));
  show('$who dynamic null', () => d.m(1, null));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f(1, 1));
  show('$who torn dynamic 1', () => g(1, 1));
  show('$who apply 1', () => Function.apply(f, [1, 1]));
  show('$who torn x', () => f(1, 'x'));
  show('$who torn dynamic x', () => g(1, 'x'));
  show('$who apply x', () => Function.apply(f, [1, 'x']));
  show('$who torn null', () => f(1, null));
  show('$who torn dynamic null', () => g(1, null));
  show('$who apply null', () => Function.apply(f, [1, null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function(int, int), f is String Function(int, Object?), f is String Function(int, String), f is String Function(int, int?)]}');
  print('$who same ${f == v.m}');
}

void nsmCells() {
  usesNsm('C', CNsm());
  usesNsm('Other', OtherNsm());
  final UNsm up = CUNsm();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
  final dynamic torn = up.torn;
  show('super torn 1', () => torn(1, 1));
  show('super torn x', () => torn(1, 'x'));
  show('super torn null', () => torn(1, null));
  print('super type ${[torn is String Function(int, int), torn is String Function(int, Object?), torn is String Function(int, String), torn is String Function(int, int?)]}');
  print('super same ${up.same}');
}

// nsmclass
abstract class VNsmclass<T> {
  String m(int a, T x);
}

class CNsmclass implements VNsmclass<int> {
  @override
  dynamic noSuchMethod(Invocation i) { final r = 'nsm ${i.typeArguments} ${i.positionalArguments} ${i.namedArguments.length}'; if (i.isSetter || i.memberName == #[]=) print(r); return r; }
}

mixin UNsmclass<T> on VNsmclass<T> {
  Object? up(T x) => super.m(1, x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUNsmclass = CNsmclass with UNsmclass<int>;

class OtherNsmclass extends CNsmclass {
  @override
  String m(int a, int x) => 'OtherNsmclass $a $x';
}


void usesNsmclass(String who, VNsmclass<Object?> v) {
  final dynamic d = v;
  show('$who view 1', () => v.m(1, 1));
  show('$who dynamic 1', () => d.m(1, 1));
  show('$who view x', () => v.m(1, 'x'));
  show('$who dynamic x', () => d.m(1, 'x'));
  show('$who view null', () => v.m(1, null));
  show('$who dynamic null', () => d.m(1, null));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f(1, 1));
  show('$who torn dynamic 1', () => g(1, 1));
  show('$who apply 1', () => Function.apply(f, [1, 1]));
  show('$who torn x', () => f(1, 'x'));
  show('$who torn dynamic x', () => g(1, 'x'));
  show('$who apply x', () => Function.apply(f, [1, 'x']));
  show('$who torn null', () => f(1, null));
  show('$who torn dynamic null', () => g(1, null));
  show('$who apply null', () => Function.apply(f, [1, null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function(int, int), f is String Function(int, Object?), f is String Function(int, String), f is String Function(int, int?)]}');
  print('$who same ${f == v.m}');
}

void nsmclassCells() {
  usesNsmclass('C', CNsmclass());
  usesNsmclass('Other', OtherNsmclass());
  final UNsmclass<Object?> up = CUNsmclass();
  show('super 1', () => up.up(1));
  show('super x', () => up.up('x'));
  show('super null', () => up.up(null));
  final dynamic torn = up.torn;
  show('super torn 1', () => torn(1, 1));
  show('super torn x', () => torn(1, 'x'));
  show('super torn null', () => torn(1, null));
  print('super type ${[torn is String Function(int, int), torn is String Function(int, Object?), torn is String Function(int, String), torn is String Function(int, int?)]}');
  print('super same ${up.same}');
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
