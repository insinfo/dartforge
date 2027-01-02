import 'dart:async';

class Named {
  final int number;
  final Object name;
  Named(this.number, this.name);
}

extension type Wrapped(String value) {}

extension Lengths on String {
  Object Function() get later => () => length;
}

/// What the closures capture keeps its name, its place and its representation in
/// the next version, and has another type.
Object Function() declared() {
  String x = 'text';
  return () => x.length;
}

Object Function() tested(Object x) {
  if (x is String) return () => x.length;
  return () => 'other';
}

Object Function() wrapped() {
  final x = Wrapped('text');
  return () => x.value.length;
}

Object Function() bounded<T extends String>(T x) => () => x.length;

Object Function() cast<T extends String>(Object o) => () => (o as T).length;

Object Function() lazily() {
  late final String x = 'text';
  return () => x.length;
}

class Holder {
  final Object? _field;
  Holder(this._field);

  Object Function() get property {
    if (_field is String) return () => _field.length;
    return () => 'other';
  }
}

/// A local function that is only called, by code that waits since the old version.
Future<Object> waiting() async {
  String x = 'text';
  Object length() => x.length;
  await gate.future;
  return length();
}

final gate = Completer<void>();
Object? waited;

final kept = <Object Function()>[
  declared(),
  tested('text'),
  wrapped(),
  bounded('text'),
  cast<String>('text'),
  lazily(),
  Holder('text').property,
  'text'.later,
];
final Function called = (String x) => x.length;

void main() {
  print('main');
  kept.length;
  called;
  waiting().then((value) => waited = value);
  Timer.periodic(Duration(milliseconds: 25), (t) => tick());
}

void tick() {
  final fresh = [declared(), tested('text'), wrapped(), bounded('text'), lazily()];
  print('v1 ${[for (final f in kept) f()]} ${called('text')} $waited '
      '${[for (final f in fresh) f()]}');
}
