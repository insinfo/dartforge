// ddc-wrong: dartdevc 3.6.2 and 3.14.5 do not find the inherited setter of a final field that overrides an assignable one (UP14); the VM and dart2js are right.
// A setter that a class inherits, and that the word `covariant` of a supertype makes
// covariant, checks the value at every level: `dart2js -O3` leaves the checks of the
// parameters out, and keeps the cast that the front end writes over an inherited member.

abstract class Wide {
  set size(covariant Object? v);
}

mixin AddsWide implements Wide {}

mixin Writes on Wide {
  void write(Object? v) => super.size = v;
}

class WithSetter {
  int kept = 0;
  int get size => kept;
  set size(int v) => kept = v;
}

class WithField {
  int size = 0;
}

class WithLate {
  late int size;
}

class WithOnce {
  late final int size;
}

mixin FieldMixin {
  int size = 0;
}

abstract class WideOf<T> {
  set size(covariant T v);
}

mixin AddsOf<T> implements WideOf<T> {}

class Of<T> {
  T size;
  Of(this.size);
}

class OfSetter extends WithSetter with AddsWide {}

class OfField extends WithField with AddsWide {}

class OfLate extends WithLate with AddsWide {}

class OfOnce extends WithOnce with AddsWide {}

class OfMixin extends Object with FieldMixin, AddsWide {}

class LaterSetter extends WithSetter with AddsWide, Writes {}

class LaterField extends WithField with AddsWide, Writes {}

abstract class Middle extends WithSetter implements Wide {}

class OfMiddle extends Middle {}

class TwoUp extends OfMiddle {}

abstract class Declares extends WithField with AddsWide {
  @override
  set size(Object? v);
}

class OfDeclares extends Declares {}

class OfGeneric extends Of<int> with AddsOf<num> {
  OfGeneric() : super(0);
}

class InBounds<T extends num> extends Of<T> with AddsOf<num> {
  InBounds(super.size);
}

class WithFinal extends WithField with AddsWide {
  @override
  // ignore: overridden_fields
  final int size = 5;
}

class Below extends OfSetter {
  @override
  set size(int v) => super.size = v + 1;
}

void attempt(String name, void Function() body) {
  try {
    body();
    print('$name taken');
  } on TypeError {
    print('$name TypeError');
  }
}

void main() {
  const Object text = 'text';
  final made = <String, Wide Function()>{
    'OfSetter': OfSetter.new,
    'OfField': OfField.new,
    'OfLate': OfLate.new,
    'OfOnce': OfOnce.new,
    'OfMixin': OfMixin.new,
    'LaterSetter': LaterSetter.new,
    'LaterField': LaterField.new,
    'OfMiddle': OfMiddle.new,
    'TwoUp': TwoUp.new,
    'OfDeclares': OfDeclares.new,
    'WithFinal': WithFinal.new,
  };
  for (final MapEntry(key: name, value: make) in made.entries) {
    final w = make();
    attempt(name, () => w.size = text);
    attempt('$name null', () => w.size = null);
    attempt('$name dynamic', () => (w as dynamic).size = text);
    w.size = 7;
    print('$name ${(w as dynamic).size}');
  }
  final Wide below = Below();
  attempt('Below', () => below.size = text);
  attempt('Below dynamic', () => (below as dynamic).size = text);
  below.size = 7;
  print('Below ${(below as dynamic).size}');
  for (final w in <Writes>[LaterSetter(), LaterField()]) {
    final name = w is LaterSetter ? 'LaterSetter' : 'LaterField';
    attempt('$name super', () => w.write(text));
    w.write(8);
    print('$name ${(w as dynamic).size}');
  }
  for (final (name, WideOf<Object?> g) in [
    ('OfGeneric', OfGeneric()),
    ('InBounds', InBounds<int>(0)),
  ]) {
    attempt(name, () => g.size = text);
    attempt('$name double', () => g.size = 1.5);
    g.size = 9;
    print('$name ${(g as dynamic).size}');
  }
}
