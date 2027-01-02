// An object of the initial file whose members only the parts call.
int ofGo() => 1;
int ofLateField() => 2;
int ofSub() => 3;
int ofMixedIn() => 4;
int ofDynamic() => 5;
int ofSetter() => 6;
int ofOperator() => 7;
int ofTorn() => 8;
int ofOptional() => 9;

mixin Extra {
  int mixedIn() => ofMixedIn();
}

class Thing {
  int seen = 0;
  int go() => ofGo();
  late final int field = ofLateField();
  int byName() => ofDynamic();
  set value(int n) => seen = n + ofSetter();
  int operator +(int n) => n + ofOperator();
  int torn() => ofTorn();
  int optional([int Function() f = ofOptional]) => f();
}

class Sub extends Thing with Extra {
  @override
  int go() => ofSub() + super.go();
}

List<Thing> things = [Thing(), Sub()];
int Function() closure = () => things.length;

List<Object?> use(List<Thing> all) {
  return [
    for (final x in all) ...[
      x.go(),
      x.field,
      (x as dynamic).byName(),
      (x..value = 1).seen,
      x + 1,
      [0].map((_) => x.torn).first(),
      x.optional(),
      if (x is Sub) x.mixedIn(),
    ],
    closure(),
  ];
}
