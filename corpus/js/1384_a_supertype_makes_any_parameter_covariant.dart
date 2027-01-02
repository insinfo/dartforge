// sdk-wrong: UP200, language specification, "Covariant Parameters": a parameter of the interface of a class is covariant when the one of a direct superinterface is, whatever the kind of the member and its name
// A setter, a field and a parameter with a name get the keyword `covariant` from any
// supertype, as a positional parameter of a method does, and the class checks the value
// that comes through the wider type. FE162.

abstract class Wide {
  set size(covariant Object? v);
}

abstract class WideField {
  abstract covariant Object? size;
}

class Base {
  covariant Object? size;
}

class WithField {
  int size = 0;
}

class WithSetter {
  int kept = 0;
  int get size => kept;
  set size(int v) => kept = v;
}

mixin FieldMixin {
  int size = 0;
}

mixin SetterMixin {
  int kept = 0;
  int get size => kept;
  set size(int v) => kept = v;
}

mixin AddsWide implements Wide {}

mixin OnBase on Base {}

class Narrowed extends Base with FieldMixin {}

abstract class Named {
  void grow({covariant Object? by});
}

class Grows {
  void grow({int? by}) => print('grow $by');
}

class GrowsAny {
  void grow({covariant Object? by}) => print('any $by');
}

mixin GrowsMixin {
  void grow({int? by}) => print('mixin $by');
}

mixin AddsNamed implements Named {}

/// The type comes from the argument of the supertype, and the keyword from its member.
abstract class WideOf<T> {
  set size(covariant T v);
  void grow({covariant T? by});
}

class Of<T> {
  T kept;
  Of(this.kept);
  T get size => kept;
  set size(T v) => kept = v;
  void grow({T? by}) => print('of $by');
}

/// The keyword is two supertypes up, and the member between has another type.
abstract class Between implements Wide {
  @override
  set size(num v);
}

/// A supertype without the keyword beside one that has it.
abstract class Plain {
  set size(Object? v);
}

class PlainBase {
  Object? size;
}

class AddsKeyword extends PlainBase {
  @override
  covariant Object? size;
}

class SetterOfWide extends WithSetter implements Wide {}

class SetterOfField extends WithSetter implements WideField {}

class FieldOfWide extends WithField implements Wide {}

class MixinOfWide with FieldMixin implements Wide {}

class SetterMixinOfWide with SetterMixin implements Wide {}

class NamedApplication = WithSetter with AddsWide;

class OwnDeclaration extends WithSetter {
  @override
  set size(covariant Object? v);
}

class TwoUp extends WithSetter implements Between {}

class Beside extends WithSetter implements Plain, Wide {}

class OfWide extends WithSetter with GrowsMixin implements WideOf<num> {}

class OfBoth<T extends num> extends Of<T> implements WideOf<num> {
  OfBoth(super.kept);
}

class CombinedField extends Narrowed implements Base {}

class OverCombined extends CombinedField with FieldMixin {}

class OverMixin extends Narrowed with OnBase, FieldMixin {}

class OverSetter extends Base with SetterMixin {}

abstract class OnlyWide implements Wide {}

class OverInterface extends OnlyWide with FieldMixin {}

class SetterOverInterface extends OnlyWide with SetterMixin {}

class AfterMixin extends Object with AddsWide, FieldMixin {}

class OverKeyword extends AddsKeyword with FieldMixin {}

class Below extends SetterOfWide {
  @override
  set size(int v) => super.size = v + 1;
}

class NamedOfInterface extends Grows implements Named {}

class NamedByMixin = Grows with AddsNamed;

class NamedOfMixin with GrowsMixin implements Named {}

class NamedOverClass extends GrowsAny with GrowsMixin {}

abstract class OnlyNamed implements Named {}

class NamedOverInterface extends OnlyNamed with GrowsMixin {}

void attempt(void Function() body) {
  try {
    body();
  } on TypeError {
    print('TypeError');
  }
}

/// A value that fits and two that do not, through the supertype, the class and `dynamic`.
void sizes(String name, dynamic object, List<void Function(dynamic)> ways) {
  print(name);
  for (final way in ways) {
    for (final Object? value in [7, 'text', null]) {
      attempt(() {
        way(value);
        print(object.size);
      });
    }
  }
  print(object.size);
}

void grows(String name, List<void Function(dynamic)> ways) {
  print(name);
  for (final way in ways) {
    for (final Object? value in [7, 'text', null]) {
      attempt(() => way(value));
    }
  }
}

void main() {
  final setterOfWide = SetterOfWide();
  sizes('SetterOfWide', setterOfWide, [
    (v) => (setterOfWide as Wide).size = v,
    (v) => setterOfWide.size = v,
    (v) => (setterOfWide as dynamic).size = v,
  ]);
  final setterOfField = SetterOfField();
  sizes('SetterOfField', setterOfField, [
    (v) => (setterOfField as WideField).size = v,
    (v) => setterOfField.size = v,
    (v) => (setterOfField as dynamic).size = v,
  ]);
  final fieldOfWide = FieldOfWide();
  sizes('FieldOfWide', fieldOfWide, [
    (v) => (fieldOfWide as Wide).size = v,
    (v) => fieldOfWide.size = v,
    (v) => (fieldOfWide as dynamic).size = v,
  ]);
  final mixinOfWide = MixinOfWide();
  sizes('MixinOfWide', mixinOfWide, [
    (v) => (mixinOfWide as Wide).size = v,
    (v) => mixinOfWide.size = v,
    (v) => (mixinOfWide as dynamic).size = v,
  ]);
  final setterMixinOfWide = SetterMixinOfWide();
  sizes('SetterMixinOfWide', setterMixinOfWide, [
    (v) => (setterMixinOfWide as Wide).size = v,
    (v) => setterMixinOfWide.size = v,
    (v) => (setterMixinOfWide as dynamic).size = v,
  ]);
  final namedApplication = NamedApplication();
  sizes('NamedApplication', namedApplication, [
    (v) => (namedApplication as Wide).size = v,
    (v) => namedApplication.size = v,
    (v) => (namedApplication as dynamic).size = v,
  ]);
  final ownDeclaration = OwnDeclaration();
  sizes('OwnDeclaration', ownDeclaration, [
    (v) => ownDeclaration.size = v,
    (v) => (ownDeclaration as dynamic).size = v,
  ]);
  final twoUp = TwoUp();
  sizes('TwoUp', twoUp, [
    (v) => (twoUp as Wide).size = v,
    (v) => twoUp.size = v,
    (v) => (twoUp as dynamic).size = v,
  ]);
  final beside = Beside();
  sizes('Beside', beside, [
    (v) => (beside as Plain).size = v,
    (v) => beside.size = v,
    (v) => (beside as dynamic).size = v,
  ]);
  final ofWide = OfWide();
  sizes('OfWide', ofWide, [
    (v) => (ofWide as WideOf<Object?>).size = v,
    (v) => ofWide.size = v,
    (v) => (ofWide as dynamic).size = v,
  ]);
  grows('OfWide', [
    (v) => (ofWide as WideOf<Object?>).grow(by: v),
    (v) => ofWide.grow(by: v),
    (v) => (ofWide as dynamic).grow(by: v),
    (v) => (ofWide as WideOf<Object?>).grow.call(by: v),
  ]);
  final ofBoth = OfBoth<int>(0);
  sizes('OfBoth', ofBoth, [
    (v) => (ofBoth as WideOf<num>).size = v,
    (v) => ofBoth.size = v,
    (v) => (ofBoth as dynamic).size = v,
  ]);
  grows('OfBoth', [
    (v) => (ofBoth as WideOf<num>).grow(by: v),
    (v) => ofBoth.grow(by: v),
    (v) => (ofBoth as dynamic).grow(by: v),
    (v) => (ofBoth as WideOf<num>).grow.call(by: v),
  ]);
  final overCombined = OverCombined();
  sizes('OverCombined', overCombined, [
    (v) => (overCombined as Base).size = v,
    (v) => overCombined.size = v,
    (v) => (overCombined as dynamic).size = v,
  ]);
  final overMixin = OverMixin();
  sizes('OverMixin', overMixin, [
    (v) => (overMixin as Base).size = v,
    (v) => overMixin.size = v,
    (v) => (overMixin as dynamic).size = v,
  ]);
  final overSetter = OverSetter();
  sizes('OverSetter', overSetter, [
    (v) => (overSetter as Base).size = v,
    (v) => overSetter.size = v,
    (v) => (overSetter as dynamic).size = v,
  ]);
  final overInterface = OverInterface();
  sizes('OverInterface', overInterface, [
    (v) => (overInterface as Wide).size = v,
    (v) => overInterface.size = v,
    (v) => (overInterface as dynamic).size = v,
  ]);
  final setterOverInterface = SetterOverInterface();
  sizes('SetterOverInterface', setterOverInterface, [
    (v) => (setterOverInterface as Wide).size = v,
    (v) => setterOverInterface.size = v,
    (v) => (setterOverInterface as dynamic).size = v,
  ]);
  final afterMixin = AfterMixin();
  sizes('AfterMixin', afterMixin, [
    (v) => (afterMixin as Wide).size = v,
    (v) => afterMixin.size = v,
    (v) => (afterMixin as dynamic).size = v,
  ]);
  final overKeyword = OverKeyword();
  sizes('OverKeyword', overKeyword, [
    (v) => (overKeyword as PlainBase).size = v,
    (v) => overKeyword.size = v,
    (v) => (overKeyword as dynamic).size = v,
  ]);
  final below = Below();
  sizes('Below', below, [
    (v) => (below as Wide).size = v,
    (v) => below.size = v,
    (v) => (below as dynamic).size = v,
  ]);
  final namedOfInterface = NamedOfInterface();
  grows('NamedOfInterface', [
    (v) => (namedOfInterface as Named).grow(by: v),
    (v) => namedOfInterface.grow(by: v),
    (v) => (namedOfInterface as dynamic).grow(by: v),
    (v) => (namedOfInterface as Named).grow.call(by: v),
  ]);
  final namedByMixin = NamedByMixin();
  grows('NamedByMixin', [
    (v) => (namedByMixin as Named).grow(by: v),
    (v) => namedByMixin.grow(by: v),
    (v) => (namedByMixin as dynamic).grow(by: v),
    (v) => (namedByMixin as Named).grow.call(by: v),
  ]);
  final namedOfMixin = NamedOfMixin();
  grows('NamedOfMixin', [
    (v) => (namedOfMixin as Named).grow(by: v),
    (v) => namedOfMixin.grow(by: v),
    (v) => (namedOfMixin as dynamic).grow(by: v),
    (v) => (namedOfMixin as Named).grow.call(by: v),
  ]);
  final namedOverClass = NamedOverClass();
  grows('NamedOverClass', [
    (v) => (namedOverClass as GrowsAny).grow(by: v),
    (v) => namedOverClass.grow(by: v),
    (v) => (namedOverClass as dynamic).grow(by: v),
    (v) => (namedOverClass as GrowsAny).grow.call(by: v),
  ]);
  final namedOverInterface = NamedOverInterface();
  grows('NamedOverInterface', [
    (v) => (namedOverInterface as Named).grow(by: v),
    (v) => namedOverInterface.grow(by: v),
    (v) => (namedOverInterface as dynamic).grow(by: v),
    (v) => (namedOverInterface as Named).grow.call(by: v),
  ]);
}
