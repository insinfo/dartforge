// `noSuchMethod`, a field of a mixin and an extension.
class Box {
  int? held = 1;
  final List<int> items = [];
}

// answers `held` by noSuchMethod
class Ghost implements Box {
  @override
  dynamic noSuchMethod(Invocation i) =>
      i.isGetter && i.memberName == #held ? 42 : null;
}

class Under extends Ghost {
  @override
  int? get held => (super.held ?? 0) + 1;
}

// one mixin over a class that has the field and over one that does not
mixin Same on Box {
  int? read() => super.held;
  int? add(int v) => super.held = (super.held ?? 0) + v;
}

class Has extends Box with Same {}

class Other implements Box {
  int n = 10;
  @override
  int? get held => ++n;
  @override
  set held(int? v) => print('other $v');
  @override
  final List<int> items = List.filled(2, 7);
}

class HasNot extends Other with Same {}

// the field is private and of a mixin
class View {
  int? get _own => null;
  set _own(int? v) => print('view $v');
}

mixin Own {
  int? _own = 4;
}

class Both = Object with Own implements View;

mixin Read on View {
  int? own() => super._own;
  int? put(int v) => super._own = v;
}

class X extends Both with Read {}

class Empty extends View with Read {}

extension Size on Box {
  int size() => items.length + this.items.length;
  void grow() => items.add(1);
  int? twice() => held! + held!;
}

void t(String n, Object? Function() f) {
  try {
    print('$n ${f()}');
  } on StackOverflowError {
    print('$n stack');
  } on UnsupportedError {
    print('$n unsupported');
  } catch (e) {
    print('$n error');
  }
}

void run() {
  t('ghost', () => Under().held);
  for (final Same x in [Has(), HasNot()]) {
    t('read', x.read);
    t('add', () => x.add(5));
    t('held', () => x.held);
  }
  t('own', X().own);
  t('empty', Empty().own);
  final x = X();
  t('put', () => x.put(8));
  t('after', () => '${x.own()} ${x._own}');
  t('empty put', () => Empty().put(9));
  for (final Box b in [Has(), Other()]) {
    t('size', b.size);
    t('grow', () {
      b.grow();
      return b.size();
    });
    t('twice', b.twice);
  }
}
