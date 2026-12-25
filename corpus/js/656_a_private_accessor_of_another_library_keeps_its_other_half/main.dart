// ddc-wrong: dartdevc 3.6.2 throws a JavaScript TypeError where the member of another library should throw NoSuchMethodError (it calls `NoSuchMethodError.withInvocation`, which its runtime does not have); the VM and dart2js -O2 are right.
// A class that leaves a private setter or getter of another library abstract
// gets a member that throws `NoSuchMethodError`. The getter or the setter that it
// inherits with the same name keeps working.
import 'lib.dart';

class A extends SetterOnly with FinalField {}

class B extends SetterOnly with Getter {}

class C extends GetterOnly with Setter {}

class D extends Field implements SetterOnly {}

class E extends A {}

class F extends Generic<int> with FinalField {}

class G extends SetterOnly {}

class H extends GetterOnly with Setter implements SetterOnly {}

class I extends WithSetter implements GetterOnly {}

class J extends SetterOnly with FinalField {
  int _a = 1;
  int get own => _a;
}

class K extends SetterOnly with FinalField {
  @override
  dynamic noSuchMethod(Invocation i) =>
      'never for a private name of another library';
}

void t(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } on NoSuchMethodError {
    print('$name NoSuchMethodError');
  }
}

void main() {
  final a = A(),
      b = B(),
      c = C(),
      d = D(),
      e = E(),
      f = F(),
      i = I(),
      j = J(),
      k = K();
  for (final (name, o, get) in [
    ('A', a, () => a.a),
    ('B', b, () => b.a),
    ('E', e, () => e.a),
    ('J', j, () => j.a),
    ('K', k, () => k.a)
  ]) {
    t('$name read', get);
    t('$name dynamic read', () => read(o));
    t('$name write', () => writeTyped(o, 1));
    t('$name dynamic write', () => write(o, 2));
    t('$name read again', get);
  }
  t('C read', () => readTyped(c));
  t('C write', () {
    write(c, 3);
    return c.last;
  });
  t('D', () {
    write(d, 4);
    return '${d.a} ${read(d)}';
  });
  t('D typed', () {
    writeTyped(d, 5);
    return d.a;
  });
  t('F', () => f.a);
  t('F write', () => write(f, 5));
  t('G', () => writeTyped(G(), 5));
  t('G read', () => read(G()));
  t('H', () {
    final h = H();
    write(h, 6);
    writeTyped(h, h.last + 1);
    return h.last;
  });
  t('H read', () => read(H()));
  t('I', () {
    write(i, 8);
    return i.last;
  });
  t('I read', () => readTyped(i));
  t('J own', () {
    j._a = 9;
    return '${j.own} ${j.a}';
  });
}
