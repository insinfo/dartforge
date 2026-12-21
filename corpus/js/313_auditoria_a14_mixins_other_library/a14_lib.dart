// Library A of a14: class C with trivial accessors used through receivers
// of static type C, and a mixin on C.

class Data {
  int flags = 0;
}

class C {
  final int v;
  final Data d = Data();
  C(this.v);
  int get x => v;
  int get flags => d.flags;
  set flags(int f) => d.flags = f;
  void hook() {}
}

String use(C c) {
  try {
    c.flags = 6;
    c.hook();
    return '${c.x} ${c.flags}';
  } on Error {
    return 'Error';
  }
}

mixin OnC on C {
  // `this` is a C: the trivial getters of C read through a mixin method.
  String fromMixin() => '${x + x} ${flags + flags}';
}
