// requer-dart: 3.10
// Dot shorthands (3.10) of every kind of member, in bodies, in constants, in
// closures and in members with a `this` of their own.
import 'dart:async';

enum Level {
  low(1),
  high(2);

  final int weight;
  const Level(this.weight);
  static const Level usual = .low;
  static Level get top => .high;
  static List<Level> all() => .of(values);
}

class Box<T> {
  final T value;
  const Box(this.value);
  const Box.twice(this.value);
  Box.made(T Function() make) : value = make();
  factory Box.copy(Box<T> other) => .new(other.value);
  static Box<int> count = .new(0);
  static Box<S> of<S>(S value) => .new(value);
  static Box<int> Function(int) get maker => Box.new;
  static Box<int> Function(int) stored = Box.of;
  @override
  String toString() => 'Box<$T>($value)';
}

extension type const Id(int raw) {
  const Id.zero() : raw = 0;
  Id.next(Id other) : raw = other.raw + 1;
  static const Id one = .new(1);
  static Id parse(String text) => .new(.parse(text));
}

class Holder {
  final int value;
  const Holder(this.value);
  // Members of the library, called where the class has a `this`.
  Holder plus(String text) => .new(value + .parse(text));
  Holder? maybe(String text) {
    final int? n = .tryParse(text);
    return n == null ? null : .new(n);
  }

  static const Map<Level, Holder> table = {.low: .new(10), .high: .new(20)};
}

class Named {
  final Level level;
  final Box<int> box;
  final Duration wait;
  const Named({this.level = .usual, this.box = const .twice(4), this.wait = .zero});
  @override
  String toString() => '$level $box $wait';
}

const bool flag = .fromEnvironment('no.such.name', defaultValue: true);
const int number = .fromEnvironment('no.such.number', defaultValue: 7);
const List<Level> levels = [.high, ...<Level>[.usual], if (flag) .low];
const Set<Level> set = {.low, .high};
Level global = .high;

String name(Level level) => switch (level) {
  .low => 'low',
  .high => 'high',
};

int order(String log, int value) {
  print('eval $log');
  return value;
}

Future<Level> later() async => .high;
Stream<Level> stream() async* {
  yield .low;
  yield await later();
}

Iterable<Box<int>> boxes() sync* {
  yield .new(1);
  yield .of(2);
}

void main() async {
  print([for (final l in levels) name(l)]);
  print(set.contains(global));
  print(Level.all());
  print(Holder.table[Level.high]!.value);
  global = .usual;
  print(global.weight);

  // Constructors, static methods, fields, getters.
  Box<String> text = .new('a');
  print(text);
  text = .of('b');
  print(text);
  text = .made(() => 'c');
  print(text);
  text = .copy(text);
  print(text);
  Box<num> wide = .new(1);
  print(wide);
  Box<int> counted = .count;
  print(counted);
  counted = .maker(3);
  print(counted);
  counted = .stored(order('argument', 4));
  print(counted);
  counted = .of<int>(5);
  print(counted);

  // Tear-offs in a chain, called.
  counted = .new.call(7);
  print(counted);
  counted = .of.call(8);
  print(counted);
  text = .copy.call(text);
  print(text);
  Level Function() tear() => () => .top;
  print(tear()());
  print(<int, Box<int>>{}..putIfAbsent(1, () => .new(6)));

  // Constants and their identity.
  const Box<int> a = .new(1);
  const Box<int> b = .twice(1);
  print(identical(a, const Box<int>(1)));
  print(identical(b, a));
  final Box<int> c = const .new(1);
  print(identical(a, c));
  final Box<int> d = .new(1);
  print(identical(a, d));
  print(const Named());
  print(Named(level: .top, box: .new(9), wait: .new(seconds: 2)));
  print('$flag $number');
  const bool local = .fromEnvironment('another.name');
  print(local);
  print(set.elementAt(0) == .low);
  print(set.elementAt(0) != .low);

  // Extension types.
  Id id = .new(3);
  print(id.raw);
  id = .zero();
  print(id.raw);
  id = .next(.one);
  print(id.raw);
  id = .parse('12');
  print(id.raw);
  const Id constant = .zero();
  print(constant.raw);

  // Chains: the context is that of the whole chain.
  final int n = .parse('-7').abs();
  print(n);
  final String s = .fromCharCodes([72, 105]).toUpperCase();
  print(s);
  final Level first = .values.first;
  print(first);
  final int? maybe = .tryParse('x')?.abs();
  print(maybe);

  print(const Holder(1).plus('41').value);
  print(const Holder(1).maybe('5')?.value);
  print(const Holder(1).maybe('no')?.value);

  // Closures, parameters with a default, asynchronous code.
  Level pick([Level level = .high]) => level;
  print(pick());
  print(pick(.low));
  final List<Level> mapped = [1, 2].map<Level>((i) => i == 1 ? .low : .high).toList();
  print(mapped);
  print(await later());
  print(await stream().toList());
  print(boxes().toList());
  final Completer<Level> completer = .new();
  completer.complete(.low);
  print(await completer.future);
  final FutureOr<Level> either = .top;
  print(either);

  // Patterns.
  switch ((global, first)) {
    case (.low, .low):
      print('both low');
    default:
      print('other');
  }
  if (global case .low || .high) print('case');
  final Object object = Level.high;
  if (object case final Level l when l == .high) print('when');

  // An error of the member arrives here (its message differs on the web).
  try {
    final int bad = .parse('nothing');
    print(bad);
  } on FormatException {
    print('not a number');
  }
}
