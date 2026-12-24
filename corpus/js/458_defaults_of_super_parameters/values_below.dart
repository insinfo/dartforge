import 'values.dart';

class ValuesBelow extends Values {
  ValuesBelow([
    super.list,
    super.set,
    super.map,
    super.record,
    super.instantiated,
    super.implicit,
    super.static,
    super.function,
    super.text,
    super.symbol,
    super.public,
    super.type,
    super.level,
    super.pair,
    super.named,
    super.sum,
    super.chosen,
    super.same,
    super.length,
    super.tiny,
    super.or,
  ]);
}

class ValuesNamedBelow extends ValuesNamed {
  ValuesNamedBelow({
    super.choice,
    super.symbol,
    super.text,
    super.instantiated,
    super.record,
    super.list,
  });
}

// A named parameter whose type does not take the value, with and without the
// call of the superclass written.
class Taken {
  Object? x;
  Taken({this.x = 't'});
}

class Narrower extends Taken {
  Narrower({int? super.x});
}

class NarrowerCalled extends Taken {
  NarrowerCalled({int? super.x}) : super();
}

class NarrowerBelow extends Narrower {
  Object? seen;
  NarrowerBelow({super.x}) {
    seen = x;
  }
}

class SameType extends Taken {
  SameType({super.x});
}

void values() {
  for (final x in ValuesBelow().all) {
    print(x);
  }
  for (final x in ValuesNamedBelow().all) {
    print(x);
  }
  print(identical(ValuesBelow().all.first, Values().all.first));
  print(lazily().first);
  later().then(print);
  print([Narrower().x, NarrowerCalled().x, NarrowerBelow().seen]);
  print([SameType().x, SameType(x: null).x, Narrower(x: 3).x]);
}
