import 'dart:async';

class Named {
  final int number;
  final Object name;
  Named(this.number, this.name);
}

extension type Wrapped(Named value) {}

extension Lengths on Named {
  Object Function() get later => () => name;
}

/// What the closures capture keeps its name, its place and its representation in
/// the next version, and has another type.
Object Function() declared() {
  Named x = Named(1, 'declared');
  return () => x.name;
}

Object Function() tested(Object x) {
  if (x is Named) return () => x.name;
  return () => 'other';
}

Object Function() wrapped() {
  final x = Wrapped(Named(1, 'wrapped'));
  return () => x.value.name;
}

Object Function() bounded<T extends Named>(T x) => () => x.name;

Object Function() cast<T extends Named>(Object o) => () => (o as T).name;

Object Function() lazily() {
  late final Named x = Named(1, 'lazily');
  return () => x.name;
}

class Holder {
  final Object? _field;
  Holder(this._field);

  Object Function() get property {
    if (_field is Named) return () => _field.name;
    return () => 'other';
  }
}

/// A local function that is only called, by code that waits since the old version.
Future<Object> waiting() async {
  Named x = Named(1, 'waiting');
  Object length() => x.name;
  await gate.future;
  return length();
}

final gate = Completer<void>();
Object? waited;

final kept = <Object Function()>[
  declared(),
  tested(Named(1, 'tested')),
  wrapped(),
  bounded(Named(1, 'bounded')),
  cast<Named>(Named(1, 'cast')),
  lazily(),
  Holder(Named(1, 'property')).property,
  Named(1, 'later').later,
];
final Function called = (Named x) => x.name;

void main() {
  print('main');
  kept.length;
  called;
  waiting().then((value) => waited = value);
  Timer.periodic(Duration(milliseconds: 25), (t) => tick());
}

void tick() {
  if (!gate.isCompleted) gate.complete();
  if (waited == null) return;
  final named = Named(1, 'named');
  final fresh = [declared(), tested(named), wrapped(), bounded(named), lazily()];
  print('v2 ${[for (final f in kept) f()]} ${called('text')} $waited '
      '${[for (final f in fresh) f()]}');
}
