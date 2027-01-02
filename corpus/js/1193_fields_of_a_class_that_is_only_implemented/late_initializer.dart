// A `late` field of a mixin whose initializer reads `super`, and the mixin twice
// in the chain of superclasses.
class View {
  int? get held => null;
}

class Box implements View {
  @override
  int? held = 1;
}

class Other implements Box {
  int n = 10;
  @override
  int? get held => ++n;
  @override
  set held(int? v) => n = v!;
}

mixin Lazy on View {
  late int? first = super.held;
  late final int? last = (super.held ?? 0) + 100;
}

class One extends Box with Lazy {}

class Two extends One with Lazy {}

class Three extends Other with Lazy {}

class Four extends Three with Lazy {}

// every class that applies it has the field
mixin Same on Box {
  late int? copy = super.held;
}

class Five extends Box with Same {}

class Six extends Five with Same {}

// the mixin overrides what its own initializer reads above it
mixin Step on View {
  @override
  int? get held => super.held! + 1;
  late final int? previous = super.held;
}

class Fixed implements View {
  @override
  final int? held = 10;
}

class Seven extends Fixed with Step {}

class Eight extends Seven with Step {}

void run() {
  for (final Lazy x in [One(), Two(), Three(), Four()]) {
    print([x.first, x.last, x.first, x.last]);
    x.first = 5;
    print([x.first, x.held]);
  }
  for (final Same x in [Five(), Six()]) {
    x.held = 7;
    print([x.copy, x.held]);
    x.copy = 8;
    print([x.copy, x.held]);
  }
  for (final Step x in [Seven(), Eight()]) {
    print([x.held, x.previous]);
  }
}
