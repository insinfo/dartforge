// `super` of a mixin in a suspended body, over a class with the field and over one with accessors
class View {
  int? get held => null;
  set held(int? v) => print('view $v');
}

class Box implements View {
  @override
  int? held = 1;
}

class Other implements View {
  int? n = 10;
  @override
  int? get held => n;
  @override
  set held(int? v) {
    print('other $v');
    n = v;
  }
}

mixin Read on View {
  Future<int?> later() async {
    final a = super.held;
    await null;
    super.held = (super.held ?? 0) + 1;
    await null;
    return (a ?? 0) * 100 + super.held!;
  }

  Iterable<int?> all() sync* {
    yield super.held;
    super.held = 7;
    yield super.held;
  }
}

class One extends Box with Read {}

class Two extends Other with Read {}

Future<void> run() async {
  for (final Read x in [One(), Two()]) {
    print(await x.later());
    print(x.all().toList());
    print(x.held);
  }
}
