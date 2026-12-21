// Attacks the assumption that the fields read by inlined getters/hoisted
// reads only change through statically-typed code: writes through `dynamic`
// (dput), through a setter invoked dynamically, through a closure called
// between two reads in the same method, and from a callee that receives
// `this`. Only FINAL fields may be hoisted; these are non-final, so every
// read must see the latest value.

class Data {
  int flags = 0;
}

class W {
  int count = 0; // non-final: must never be hoisted
  final Data d = Data(); // final: hoistable, but its contents change
  int get c => count; // trivial getter on a non-final field
  set c(int v) => count = v;
  int get flags => d.flags;
  set flags(int v) => d.flags = v;

  String run(void Function() poke) {
    final a = count;
    final fa = d.flags;
    poke(); // changes count and d.flags through dynamic
    final b = count;
    final fb = d.flags;
    final cc = c;
    final ff = flags;
    return '$a $b $cc | $fa $fb $ff';
  }

  String viaCallee() {
    final a = c;
    bump(this);
    final b = c;
    final fa = flags;
    bumpFlags(this);
    return '$a $b $fa $flags ${count + count}';
  }
}

void bump(dynamic o) {
  o.count = o.count + 10;
}

void bumpFlags(dynamic o) {
  o.flags = 77; // dynamic call of the setter
}

void main() {
  final w = W();
  dynamic dw = w;
  print(w.run(() {
    dw.count = 5;
    dw.d.flags = 6;
  }));
  print(w.run(() {
    dw.c = 8;
    dw.flags = 9;
  }));
  print(w.viaCallee());
  dw.c = 100;
  print(w.c);
  dw.flags = 101;
  print(w.flags);
  try {
    dw.c = 'string';
    print('assigned');
  } on TypeError {
    print('TypeError');
  } on Error {
    print('Error');
  }
  try {
    dw.flags = 1.5;
    print('assigned');
  } on TypeError {
    print('TypeError');
  } on Error {
    print('Error');
  }
  print('${w.c} ${w.flags}');
}
