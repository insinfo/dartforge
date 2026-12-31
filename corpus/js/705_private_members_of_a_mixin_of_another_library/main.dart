// ddc-wrong: UP94, dartdevc 3.6.2 gives a private field of a mixin applied in another library the storage of the superclass's field of the same name, and its checked setter calls itself; the VM and dart2js are right.
// A mixin of another library brings its private members along: they override
// those of the same library as public members do, with the `covariant` of the
// member they override, and one that nobody implements throws.
import 'lib.dart';
import 'other.dart';

class Field extends Base with Narrow {}

class Reader = Base with ReadOnly;

class Writer extends Base with WriteOnly {}

class Shape extends Method with Flexible {}

class ImplicitCheck extends CovariantBase with Inherited {}

class ExplicitCheck extends CovariantBase with Explicit {}

class PublicCheck extends CovariantPublic with InheritedPublic {}

class PublicCheckAgain extends CovariantAgain with InheritedPublic {}

class CheckedAccessors extends CovariantField with Accessors {}

class CheckedField extends CovariantField with NarrowField {}

class Lists extends CovariantGeneric with OfLists {}

class Typed extends Generic<num> with Supply<int> {}

class Concrete extends Contract with Required, Provided {}

class ThroughInterface extends Contract with ViaInterface, Provided {}

enum Choice with First, Last { one }

class WithForwarder extends Forward with Missing {}

class WithoutForwarder with Missing {}

class Independent extends Other with Unrelated {
  int get _name => 12;
}

void check(String what, Object? Function() f) {
  try {
    print('$what: ${f()}');
  } on NoSuchMethodError {
    print('$what: NoSuchMethodError');
  } on TypeError {
    print('$what: TypeError');
  }
}

void main() {
  print(Field().read);
  print(Reader().read);
  print((Writer()..write(0)).read);
  print(Shape().callF());
  for (final num n in [6, 6.5]) {
    check('inherited covariant $n', () => ImplicitCheck().callF(n));
    check('written covariant $n', () => ExplicitCheck().callF(n));
    check('public $n', () => (PublicCheck() as CovariantPublic).f(n));
    check('public again $n', () => (PublicCheckAgain() as CovariantPublic).f(n));
    check('accessors $n', () => (CheckedAccessors()..put(n)).both);
    check('field $n', () => (CheckedField()..put(n)).both);
  }
  final accessors = CheckedAccessors();
  check('accessors kept', () {
    accessors.put(1.5);
    return 0;
  });
  print(accessors.stored + 1);
  final field = CheckedField();
  check('field kept', () {
    field.put(1.5);
    return 0;
  });
  print(field.both + 1);
  print(field.field.isEven);
  check('list', () => Lists().all<int>([1, 2]));
  check('set', () => Lists().all<int>({1, 2}));
  print(Typed().item);
  print(Concrete().id);
  print(ThroughInterface().id);
  print(Choice.one.result);
  for (final Missing m in [WithForwarder(), WithoutForwarder()]) {
    check('missing getter', () => m.missing);
    check('missing setter', () {
      m.setMissing();
      return 0;
    });
    check('missing method', () => m.callMissing());
  }
  final x = Independent();
  print('${x.fromOther} ${x.fromLib} ${x._name}');
}
