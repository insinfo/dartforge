// The other forms of `super` in a mixin.
class View {
  int? get held => null;
  int Function(int)? get call1 => null;
  set held(int? v) => print('view setter');
}

class Box implements View {
  @override
  int? held = 1;
  @override
  int Function(int)? call1 = (x) => x + 1;
}

mixin Read on View {
  int? read() => super.held;
  void write(int? v) => super.held = v;
  void up() => super.held = super.held! + 1;
  int? fn() => super.call1!(4);
  int fill() => super.held ??= 9;
}

class Concrete extends Box with Read {}

abstract class Middle extends Box implements View {}

class Below extends Middle {
  int? read() => super.held;
}

void t(String n, Object? Function() f) {
  try {
    print('$n ${f()}');
  } catch (e) {
    print('$n error');
  }
}

void run() {
  final c = Concrete();
  t('read', c.read);
  t('write', () {
    c.write(5);
    return c.held;
  });
  t('up', () {
    c.up();
    return c.held;
  });
  t('fn', c.fn);
  t('fill', () {
    c.held = null;
    return '${c.fill()} ${c.held}';
  });
  t('below', () => Below().read());
}
