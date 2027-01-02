// The entry of a member (gen): what makes its parameter covariant, by every caller. Another class has its own.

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
  String m<S>(int x) => 'CNone $x $S';
}

class OtherNone extends CNone {
  @override
  String m<S>(Object? x) => 'OtherNone $x $S';
}


void usesNone(String who, CNone v) {
  final dynamic d = v;
  show('$who dynamic 1', () => d.m<bool>(1));
  show('$who dynamic x', () => d.m<bool>('x'));
  show('$who dynamic null', () => d.m<bool>(null));
  show('$who view inferred', () => v.m(1));
  show('$who dynamic inferred', () => d.m(1));
  final f = v.m;
  final dynamic g = f;
  show('$who torn dynamic 1', () => g<bool>(1));
  show('$who apply 1', () => Function.apply(f, [1]));
  show('$who torn dynamic x', () => g<bool>('x'));
  show('$who apply x', () => Function.apply(f, ['x']));
  show('$who torn dynamic null', () => g<bool>(null));
  show('$who apply null', () => Function.apply(f, [null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function<S>(int), f is String Function<S>(Object?), f is String Function<S>(String), f is String Function<S>(int?)]}');
  print('$who same ${f == v.m}');
}

void noneCells() {
  usesNone('C', CNone());
  usesNone('Other', OtherNone());
}

// word
abstract class VWord {
  String m<S>(Object? x);
}

class CWord implements VWord {
  @override
  String m<S>(covariant int x) => 'CWord $x $S';
}

mixin UWord on VWord {
  Object? up(Object? x) => super.m<bool>(x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUWord = CWord with UWord;

class OtherWord extends CWord {
  @override
  String m<S>(Object? x) => 'OtherWord $x $S';
}


void usesWord(String who, VWord v) {
  final dynamic d = v;
  show('$who view 1', () => v.m<bool>(1));
  show('$who dynamic 1', () => d.m<bool>(1));
  show('$who view x', () => v.m<bool>('x'));
  show('$who dynamic x', () => d.m<bool>('x'));
  show('$who view null', () => v.m<bool>(null));
  show('$who dynamic null', () => d.m<bool>(null));
  show('$who view inferred', () => v.m(1));
  show('$who dynamic inferred', () => d.m(1));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f<bool>(1));
  show('$who torn dynamic 1', () => g<bool>(1));
  show('$who apply 1', () => Function.apply(f, [1]));
  show('$who torn x', () => f<bool>('x'));
  show('$who torn dynamic x', () => g<bool>('x'));
  show('$who apply x', () => Function.apply(f, ['x']));
  show('$who torn null', () => f<bool>(null));
  show('$who torn dynamic null', () => g<bool>(null));
  show('$who apply null', () => Function.apply(f, [null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function<S>(int), f is String Function<S>(Object?), f is String Function<S>(String), f is String Function<S>(int?)]}');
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
  show('super torn 1', () => torn<bool>(1));
  show('super torn x', () => torn<bool>('x'));
  show('super torn null', () => torn<bool>(null));
  print('super type ${[torn is String Function<S>(int), torn is String Function<S>(Object?), torn is String Function<S>(String), torn is String Function<S>(int?)]}');
  print('super same ${up.same}');
}

// inherited
class VInherited {
  String m<S>(covariant Object? x) => 'VInherited $x $S';
}

class CInherited extends VInherited {
  @override
  String m<S>(int x) => 'CInherited $x $S';
}

mixin UInherited on VInherited {
  Object? up(Object? x) => super.m<bool>(x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUInherited = CInherited with UInherited;

class OtherInherited extends CInherited {
  @override
  String m<S>(Object? x) => 'OtherInherited $x $S';
}


void usesInherited(String who, VInherited v) {
  final dynamic d = v;
  show('$who view 1', () => v.m<bool>(1));
  show('$who dynamic 1', () => d.m<bool>(1));
  show('$who view x', () => v.m<bool>('x'));
  show('$who dynamic x', () => d.m<bool>('x'));
  show('$who view null', () => v.m<bool>(null));
  show('$who dynamic null', () => d.m<bool>(null));
  show('$who view inferred', () => v.m(1));
  show('$who dynamic inferred', () => d.m(1));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f<bool>(1));
  show('$who torn dynamic 1', () => g<bool>(1));
  show('$who apply 1', () => Function.apply(f, [1]));
  show('$who torn x', () => f<bool>('x'));
  show('$who torn dynamic x', () => g<bool>('x'));
  show('$who apply x', () => Function.apply(f, ['x']));
  show('$who torn null', () => f<bool>(null));
  show('$who torn dynamic null', () => g<bool>(null));
  show('$who apply null', () => Function.apply(f, [null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function<S>(int), f is String Function<S>(Object?), f is String Function<S>(String), f is String Function<S>(int?)]}');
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
  show('super torn 1', () => torn<bool>(1));
  show('super torn x', () => torn<bool>('x'));
  show('super torn null', () => torn<bool>(null));
  print('super type ${[torn is String Function<S>(int), torn is String Function<S>(Object?), torn is String Function<S>(String), torn is String Function<S>(int?)]}');
  print('super same ${up.same}');
}

// interface
abstract class VInterface {
  String m<S>(covariant Object? x);
}

class CInterface implements VInterface {
  @override
  String m<S>(int x) => 'CInterface $x $S';
}

mixin UInterface on VInterface {
  Object? up(Object? x) => super.m<bool>(x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUInterface = CInterface with UInterface;

class OtherInterface extends CInterface {
  @override
  String m<S>(Object? x) => 'OtherInterface $x $S';
}


void usesInterface(String who, VInterface v) {
  final dynamic d = v;
  show('$who view 1', () => v.m<bool>(1));
  show('$who dynamic 1', () => d.m<bool>(1));
  show('$who view x', () => v.m<bool>('x'));
  show('$who dynamic x', () => d.m<bool>('x'));
  show('$who view null', () => v.m<bool>(null));
  show('$who dynamic null', () => d.m<bool>(null));
  show('$who view inferred', () => v.m(1));
  show('$who dynamic inferred', () => d.m(1));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f<bool>(1));
  show('$who torn dynamic 1', () => g<bool>(1));
  show('$who apply 1', () => Function.apply(f, [1]));
  show('$who torn x', () => f<bool>('x'));
  show('$who torn dynamic x', () => g<bool>('x'));
  show('$who apply x', () => Function.apply(f, ['x']));
  show('$who torn null', () => f<bool>(null));
  show('$who torn dynamic null', () => g<bool>(null));
  show('$who apply null', () => Function.apply(f, [null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function<S>(int), f is String Function<S>(Object?), f is String Function<S>(String), f is String Function<S>(int?)]}');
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
  show('super torn 1', () => torn<bool>(1));
  show('super torn x', () => torn<bool>('x'));
  show('super torn null', () => torn<bool>(null));
  print('super type ${[torn is String Function<S>(int), torn is String Function<S>(Object?), torn is String Function<S>(String), torn is String Function<S>(int?)]}');
  print('super same ${up.same}');
}

// subclass
abstract class VSubclass {
  String m<S>(covariant Object? x);
}

class BSubclass {
  String m<S>(int x) => 'BSubclass $x $S';
}

class CSubclass extends BSubclass implements VSubclass {}

mixin USubclass on VSubclass {
  Object? up(Object? x) => super.m<bool>(x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUSubclass = CSubclass with USubclass;

class OtherSubclass extends CSubclass {
  @override
  String m<S>(Object? x) => 'OtherSubclass $x $S';
}


void usesSubclass(String who, VSubclass v) {
  final dynamic d = v;
  show('$who view 1', () => v.m<bool>(1));
  show('$who dynamic 1', () => d.m<bool>(1));
  show('$who view x', () => v.m<bool>('x'));
  show('$who dynamic x', () => d.m<bool>('x'));
  show('$who view null', () => v.m<bool>(null));
  show('$who dynamic null', () => d.m<bool>(null));
  show('$who view inferred', () => v.m(1));
  show('$who dynamic inferred', () => d.m(1));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f<bool>(1));
  show('$who torn dynamic 1', () => g<bool>(1));
  show('$who apply 1', () => Function.apply(f, [1]));
  show('$who torn x', () => f<bool>('x'));
  show('$who torn dynamic x', () => g<bool>('x'));
  show('$who apply x', () => Function.apply(f, ['x']));
  show('$who torn null', () => f<bool>(null));
  show('$who torn dynamic null', () => g<bool>(null));
  show('$who apply null', () => Function.apply(f, [null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function<S>(int), f is String Function<S>(Object?), f is String Function<S>(String), f is String Function<S>(int?)]}');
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
  show('super torn 1', () => torn<bool>(1));
  show('super torn x', () => torn<bool>('x'));
  show('super torn null', () => torn<bool>(null));
  print('super type ${[torn is String Function<S>(int), torn is String Function<S>(Object?), torn is String Function<S>(String), torn is String Function<S>(int?)]}');
  print('super same ${up.same}');
}

// mixin
abstract class VMixin {
  String m<S>(covariant Object? x);
}

mixin MMixin {
  String m<S>(int x) => 'MMixin $x $S';
}

class CMixin extends VMixin with MMixin {}

mixin UMixin on VMixin {
  Object? up(Object? x) => super.m<bool>(x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUMixin = CMixin with UMixin;

class OtherMixin extends CMixin {
  @override
  String m<S>(Object? x) => 'OtherMixin $x $S';
}


void usesMixin(String who, VMixin v) {
  final dynamic d = v;
  show('$who view 1', () => v.m<bool>(1));
  show('$who dynamic 1', () => d.m<bool>(1));
  show('$who view x', () => v.m<bool>('x'));
  show('$who dynamic x', () => d.m<bool>('x'));
  show('$who view null', () => v.m<bool>(null));
  show('$who dynamic null', () => d.m<bool>(null));
  show('$who view inferred', () => v.m(1));
  show('$who dynamic inferred', () => d.m(1));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f<bool>(1));
  show('$who torn dynamic 1', () => g<bool>(1));
  show('$who apply 1', () => Function.apply(f, [1]));
  show('$who torn x', () => f<bool>('x'));
  show('$who torn dynamic x', () => g<bool>('x'));
  show('$who apply x', () => Function.apply(f, ['x']));
  show('$who torn null', () => f<bool>(null));
  show('$who torn dynamic null', () => g<bool>(null));
  show('$who apply null', () => Function.apply(f, [null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function<S>(int), f is String Function<S>(Object?), f is String Function<S>(String), f is String Function<S>(int?)]}');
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
  show('super torn 1', () => torn<bool>(1));
  show('super torn x', () => torn<bool>('x'));
  show('super torn null', () => torn<bool>(null));
  print('super type ${[torn is String Function<S>(int), torn is String Function<S>(Object?), torn is String Function<S>(String), torn is String Function<S>(int?)]}');
  print('super same ${up.same}');
}

// class
class VClass<T> {
  String m<S>(T x) => 'VClass $x $S';
}

class CClass extends VClass<int> {}

mixin UClass<T> on VClass<T> {
  Object? up(T x) => super.m<bool>(x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUClass = CClass with UClass<int>;

class OtherClass extends CClass {
  @override
  String m<S>(int x) => 'OtherClass $x $S';
}


void usesClass(String who, VClass<Object?> v) {
  final dynamic d = v;
  show('$who view 1', () => v.m<bool>(1));
  show('$who dynamic 1', () => d.m<bool>(1));
  show('$who view x', () => v.m<bool>('x'));
  show('$who dynamic x', () => d.m<bool>('x'));
  show('$who view null', () => v.m<bool>(null));
  show('$who dynamic null', () => d.m<bool>(null));
  show('$who view inferred', () => v.m(1));
  show('$who dynamic inferred', () => d.m(1));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f<bool>(1));
  show('$who torn dynamic 1', () => g<bool>(1));
  show('$who apply 1', () => Function.apply(f, [1]));
  show('$who torn x', () => f<bool>('x'));
  show('$who torn dynamic x', () => g<bool>('x'));
  show('$who apply x', () => Function.apply(f, ['x']));
  show('$who torn null', () => f<bool>(null));
  show('$who torn dynamic null', () => g<bool>(null));
  show('$who apply null', () => Function.apply(f, [null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function<S>(int), f is String Function<S>(Object?), f is String Function<S>(String), f is String Function<S>(int?)]}');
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
  show('super torn 1', () => torn<bool>(1));
  show('super torn x', () => torn<bool>('x'));
  show('super torn null', () => torn<bool>(null));
  print('super type ${[torn is String Function<S>(int), torn is String Function<S>(Object?), torn is String Function<S>(String), torn is String Function<S>(int?)]}');
  print('super same ${up.same}');
}

// classwide
class BClasswide {
  String m<S>(int x) => 'BClasswide $x $S';
}

abstract class VClasswide<T> {
  String m<S>(T x);
}

class CClasswide extends BClasswide implements VClasswide<int> {}

mixin UClasswide<T> on VClasswide<T> {
  Object? up(T x) => super.m<bool>(x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUClasswide = CClasswide with UClasswide<int>;

class OtherClasswide extends CClasswide {
  @override
  String m<S>(int x) => 'OtherClasswide $x $S';
}


void usesClasswide(String who, VClasswide<Object?> v) {
  final dynamic d = v;
  show('$who view 1', () => v.m<bool>(1));
  show('$who dynamic 1', () => d.m<bool>(1));
  show('$who view x', () => v.m<bool>('x'));
  show('$who dynamic x', () => d.m<bool>('x'));
  show('$who view null', () => v.m<bool>(null));
  show('$who dynamic null', () => d.m<bool>(null));
  show('$who view inferred', () => v.m(1));
  show('$who dynamic inferred', () => d.m(1));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f<bool>(1));
  show('$who torn dynamic 1', () => g<bool>(1));
  show('$who apply 1', () => Function.apply(f, [1]));
  show('$who torn x', () => f<bool>('x'));
  show('$who torn dynamic x', () => g<bool>('x'));
  show('$who apply x', () => Function.apply(f, ['x']));
  show('$who torn null', () => f<bool>(null));
  show('$who torn dynamic null', () => g<bool>(null));
  show('$who apply null', () => Function.apply(f, [null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function<S>(int), f is String Function<S>(Object?), f is String Function<S>(String), f is String Function<S>(int?)]}');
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
  show('super torn 1', () => torn<bool>(1));
  show('super torn x', () => torn<bool>('x'));
  show('super torn null', () => torn<bool>(null));
  print('super type ${[torn is String Function<S>(int), torn is String Function<S>(Object?), torn is String Function<S>(String), torn is String Function<S>(int?)]}');
  print('super same ${up.same}');
}

// nsm
abstract class VNsm {
  String m<S>(covariant Object? x);
}

class CNsm implements VNsm {
  @override
  String m<S>(int x);
  @override
  dynamic noSuchMethod(Invocation i) { final r = 'nsm ${i.typeArguments} ${i.positionalArguments} ${i.namedArguments.length}'; if (i.isSetter || i.memberName == #[]=) print(r); return r; }
}

mixin UNsm on VNsm {
  Object? up(Object? x) => super.m<bool>(x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUNsm = CNsm with UNsm;

class OtherNsm extends CNsm {
  @override
  String m<S>(Object? x) => 'OtherNsm $x $S';
}


void usesNsm(String who, VNsm v) {
  final dynamic d = v;
  show('$who view 1', () => v.m<bool>(1));
  show('$who dynamic 1', () => d.m<bool>(1));
  show('$who view x', () => v.m<bool>('x'));
  show('$who dynamic x', () => d.m<bool>('x'));
  show('$who view null', () => v.m<bool>(null));
  show('$who dynamic null', () => d.m<bool>(null));
  show('$who view inferred', () => v.m(1));
  show('$who dynamic inferred', () => d.m(1));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f<bool>(1));
  show('$who torn dynamic 1', () => g<bool>(1));
  show('$who apply 1', () => Function.apply(f, [1]));
  show('$who torn x', () => f<bool>('x'));
  show('$who torn dynamic x', () => g<bool>('x'));
  show('$who apply x', () => Function.apply(f, ['x']));
  show('$who torn null', () => f<bool>(null));
  show('$who torn dynamic null', () => g<bool>(null));
  show('$who apply null', () => Function.apply(f, [null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function<S>(int), f is String Function<S>(Object?), f is String Function<S>(String), f is String Function<S>(int?)]}');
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
  show('super torn 1', () => torn<bool>(1));
  show('super torn x', () => torn<bool>('x'));
  show('super torn null', () => torn<bool>(null));
  print('super type ${[torn is String Function<S>(int), torn is String Function<S>(Object?), torn is String Function<S>(String), torn is String Function<S>(int?)]}');
  print('super same ${up.same}');
}

// nsmclass
abstract class VNsmclass<T> {
  String m<S>(T x);
}

class CNsmclass implements VNsmclass<int> {
  @override
  dynamic noSuchMethod(Invocation i) { final r = 'nsm ${i.typeArguments} ${i.positionalArguments} ${i.namedArguments.length}'; if (i.isSetter || i.memberName == #[]=) print(r); return r; }
}

mixin UNsmclass<T> on VNsmclass<T> {
  Object? up(T x) => super.m<bool>(x);
  Object? get torn => super.m;
  bool get same => super.m == m;
}

class CUNsmclass = CNsmclass with UNsmclass<int>;

class OtherNsmclass extends CNsmclass {
  @override
  String m<S>(int x) => 'OtherNsmclass $x $S';
}


void usesNsmclass(String who, VNsmclass<Object?> v) {
  final dynamic d = v;
  show('$who view 1', () => v.m<bool>(1));
  show('$who dynamic 1', () => d.m<bool>(1));
  show('$who view x', () => v.m<bool>('x'));
  show('$who dynamic x', () => d.m<bool>('x'));
  show('$who view null', () => v.m<bool>(null));
  show('$who dynamic null', () => d.m<bool>(null));
  show('$who view inferred', () => v.m(1));
  show('$who dynamic inferred', () => d.m(1));
  final f = v.m;
  final dynamic g = f;
  show('$who torn 1', () => f<bool>(1));
  show('$who torn dynamic 1', () => g<bool>(1));
  show('$who apply 1', () => Function.apply(f, [1]));
  show('$who torn x', () => f<bool>('x'));
  show('$who torn dynamic x', () => g<bool>('x'));
  show('$who apply x', () => Function.apply(f, ['x']));
  show('$who torn null', () => f<bool>(null));
  show('$who torn dynamic null', () => g<bool>(null));
  show('$who apply null', () => Function.apply(f, [null]));
  show('$who too many', () => g(1, 2, 3, 4));
  show('$who dynamic too many', () => d.m(1, 2, 3, 4));
  show('$who type arguments', () => g<int, int>(1));
  print('$who type ${[f is String Function<S>(int), f is String Function<S>(Object?), f is String Function<S>(String), f is String Function<S>(int?)]}');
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
  show('super torn 1', () => torn<bool>(1));
  show('super torn x', () => torn<bool>('x'));
  show('super torn null', () => torn<bool>(null));
  print('super type ${[torn is String Function<S>(int), torn is String Function<S>(Object?), torn is String Function<S>(String), torn is String Function<S>(int?)]}');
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
