// The constructs whose production form uses an operator newer than ES2017, and
// the ones `--legacy-browsers` writes in another way: order of evaluation, one
// evaluation of each target, and values JavaScript takes for false.
import 'dart:async';

final log = <String>[];

T note<T>(String what, T value) {
  log.add(what);
  return value;
}

void flush(String title, [Object? result]) {
  print('$title: ${log.join(' ')} -> $result');
  log.clear();
}

class Box {
  Object? _b;
  int? count;
  static Object? shared;
  final Map<int, Object?> items = {};
  final String name;
  Box(this.name, [this._b]);

  Object? get b => note('get $name.b', _b);
  set b(Object? v) {
    note('set $name.b=$v', null);
    _b = v;
  }

  Object? operator [](int i) => note('get $name[$i]', items[i]);
  void operator []=(int i, Object? v) {
    note('set $name[$i]=$v', null);
    items[i] = v;
  }
}

class Derived extends Box {
  Derived(super.name);
  Object? viaSuper(Object? v) => super.b ??= note('value $v', v);
  Object? viaSuperIndex(int i, Object? v) =>
      super[note('index $i', i)] ??= note('value $v', v);
}

extension Half on int {
  static final store = <int, int?>{};
  int? get half => note('get $this.half', store[this]);
  set half(int? v) {
    note('set $this.half=$v', null);
    store[this] = v;
  }
}

class Options {
  final int a;
  final int? b;
  final String c;
  final Object? d;
  const Options({this.a = 7, this.b, this.c = 'c', this.d = 'no d'});
  @override
  String toString() => 'Options($a, $b, $c, $d)';
}

class Forwarding extends Options {
  final int own;
  Forwarding(this.own, {super.a, required super.b, super.c, super.d});
}

class Mixed extends Options {
  Mixed({super.a, super.d}) : super(b: note('b', 4), c: note('c', 'mixed'));
}

class Constants {
  static const zero = int.fromEnvironment('missing');
  static const empty = String.fromEnvironment('missing');
  static const off = bool.fromEnvironment('missing');
  static const list = <Object?>[0, '', false, null, Options(a: 0)];
  static const map = <String, Object?>{
    '(K1\$': Options(),
    'nested': [<int>[]]
  };
}

class Delayed {
  late final int zero = note('initialize zero', 0);
  late String text;
  late bool? flag = note('initialize flag', null);
  int _count = 0;
  int next() => ++_count;
}

enum Color { red, green }

String describe(Color? c) {
  switch (note('switch', c)) {
    case Color.red:
      return 'red';
    case null:
      return 'none';
    case Color.green:
      return 'green';
  }
}

String number(int? n) {
  switch (n) {
    case 0:
      return 'zero';
    case null:
      return 'null';
    default:
      return 'other';
  }
}

Future<String> later(Future<int?> n) async {
  switch (await n) {
    case 0:
      return 'zero';
    case null:
      return 'null';
    default:
      return 'other';
  }
}

String attempt(Object? Function() f) {
  try {
    return '${f()}';
  } on RangeError {
    return 'RangeError';
  } on StateError {
    return 'StateError';
  } on Error {
    return 'Error';
  }
}

@pragma('dart2js:noInline')
Object? read(List<Object?> list, int i) => list[i];

@pragma('dart2js:noInline')
int? readInt(List<int?> list, int i) => list[i];

Future<void> main() async {
  // `a.b ??= c`.
  Box box() => note('box', Box('x'));
  final a = Box('a');
  flush('property', a.b ??= note('value', 1));
  flush('property set', a.b ??= note('value', 2));
  flush('property of a call', box().b ??= note('value', 3));
  for (final falsy in <Object>[0, '', false]) {
    final f = Box('f', falsy);
    flush('falsy $falsy', f.b ??= note('value', 'wrong'));
    f[0] = falsy;
    log.clear();
    flush('falsy element $falsy', f[0] ??= note('value', 'wrong'));
  }

  // `a[i()] ??= c`.
  var n = 0;
  int i() => note('i', n++);
  flush('index', a[i()] ??= note('value', 'one'));
  n = 0;
  flush('index set', a[i()] ??= note('value', 'two'));
  flush('index of a call', box()[i()] ??= note('value', 'three'));
  final list = <int?>[null, 0, 5];
  n = 0;
  flush('list', list[i()] ??= note('value', 9));
  flush('list zero', list[i()] ??= note('value', 9));
  flush('list out of range', attempt(() => list[note('i', 3)] ??= 1));
  final map = <String, bool?>{'no': false};
  flush('map', map[note<String>('key', 'no')] ??= note('value', true));
  flush('map absent', map[note<String>('key', 'yes')] ??= note('value', true));
  print('$list $map');

  // Nested, null-aware, in a cascade, `super`, static and extension targets.
  Box? none;
  Box? some = Box('s');
  flush('null-aware none', none?.b ??= note('value', 1));
  flush('null-aware some', some.b ??= a[note('i', 8)] ??= note('value', 2));
  final cascade = Box('c')
    ..b ??= note('first', 1)
    ..b ??= note('second', 2)
    ..[note('i', 4)] ??= note('third', 3);
  flush('cascade', cascade.items);
  final d = Derived('d');
  flush('super', d.viaSuper(0));
  flush('super set', d.viaSuper(1));
  flush('super index', d.viaSuperIndex(6, ''));
  flush('super index set', d.viaSuperIndex(6, 'x'));
  flush('static', Box.shared ??= note('value', false));
  flush('static set', Box.shared ??= note('value', true));
  flush('extension', 6.half ??= note('value', 3));
  flush('extension set', 6.half ??= note('value', 4));
  int? local;
  local ??= note('value', 0);
  local ??= note('value', 1);
  flush('local', local);
  flush('throws', attempt(() => box().b ??= throw StateError('value')));

  // The same, with suspensions inside.
  Future<T> wait<T>(String what, T v) async {
    await null;
    return note(what, v);
  }

  flush('await value', a[20] ??= await wait('value', 0));
  flush('await index', a[await wait('index', 20)] ??= await wait('value', 1));
  flush('await target',
      (await wait('target', Box('w'))).b ??= await wait('value', 2));

  // Reads of elements: out of range, `null` and falsy.
  final mixed = <Object?>[0, '', false, null, double.nan];
  for (var k = -1; k <= mixed.length; k++) {
    print('read $k ${attempt(() => read(mixed, k))}');
  }
  print([
    for (var k = 0; k < 3; k++) readInt([null, 0, 1], k)
  ]);

  // `switch` on a value that may be `undefined`.
  print([describe(null), describe(Color.red), describe(Color.green)]);
  flush('switch');
  print([number(null), number(0), number(3)]);
  print([await later(Future.value()), await later(Future.value(0))]);

  // Named parameters passed on only when the call has them.
  print([
    Forwarding(1, b: null),
    Forwarding(1, b: 2, a: 0),
    Forwarding(1, b: 2, c: '', d: null),
    Mixed(),
    Mixed(d: false, a: 1),
  ]);
  flush('mixed');

  // Constants, read more than once.
  for (var k = 0; k < 2; k++) {
    print([Constants.zero, Constants.empty, Constants.off, Constants.list]);
    print(
        '${Constants.map} ${identical(Constants.list[4], const Options(a: 0))}');
  }

  // Fields that are initialized when first read.
  final late = Delayed();
  print([late.zero, late.zero, late.flag, late.flag, late.next(), late.next()]);
  flush('late');
  print(attempt(() => late.text));
  late.text = '';
  print([late.text.isEmpty]);

  // Class type variables, read through a subclass too.
  print([Sub<int>().list(), Sub<String>().sup(), Sub<String>().check(1)]);
}

class Sup<A, B> {
  bool sup() => <A, B>{} is Map<List<String>, String>;
  bool check(Object? o) => o is B;
}

class Sub<T> extends Sup<List<T>, T> {
  bool list() => <T>[] is List<int> && <T>[] is! List<String>;
}
