// sdk-wrong: UP58, Dart language specification, "Fully Implementing an Interface": whether a forwarding method is used is a choice of the implementation, so it cannot change the default values of the inherited method
//
// An abstract class redeclares an inherited method and makes its parameter
// covariant. The method that runs is still the inherited one, with its own
// default values, whatever the redeclaration says and however it is reached.
class P {
  void named({num x = 5}) => print('named $x');
  void positional([num? x = 5]) => print('positional $x');
  void other({num x = 5}) => print('other $x');
}

abstract class Q extends P {
  void named({covariant int x});
  void positional([covariant int? x]);
  void other({covariant int x = 7});
}

class R extends Q {
  void above() {
    super.named();
    super.positional();
    super.other();
  }
}

class G<T> {
  void add([List<T>? x, num y = 5]) => print('add $x $y');
}

abstract class H<T> implements G<T> {
  void add([covariant List<T>? x, covariant int y]);
}

class I extends G<num> implements H<num> {}

mixin M on P {
  void named({covariant int x});
}

class N extends P with M {}

void t(String name, void Function() f) {
  try {
    f();
  } on TypeError {
    print('$name: TypeError');
  }
}

void main() {
  final r = R();
  final Q q = r;
  final P p = r;
  final dynamic d = r;
  t('named', () => r.named());
  t('positional', () => r.positional());
  t('other', () => r.other());
  t('given', () => r.named(x: 1));
  t('torn named', () => (r.named)());
  t('torn positional', () => (r.positional)());
  t('torn other', () => (r.other)());
  t('apply', () => Function.apply(r.named, []));
  t('super', r.above);
  t('Q named', () => q.named());
  t('Q positional', () => q.positional());
  t('Q other', () => q.other());
  t('P named', () => p.named());
  t('P positional', () => p.positional());
  t('P other', () => p.other());
  t('dynamic named', () => d.named());
  t('dynamic positional', () => d.positional());
  t('dynamic other', () => d.other());
  t('wrong value', () => d.named(x: 'a'));
  final H<num> h = I();
  t('generic', () => I().add());
  t('generic, one given', () => h.add([1]));
  t('generic, torn off', () => (h.add)([2]));
  t('mixin', () => N().named());
  t('mixin, torn off', () => (N().named)());
}
