// definicoes: one=1 two=2 same=2 negative=-7 hex=0x1F negativeHex=-0x10 plus=+5 text=abc empty= fraction=1.5 huge=99999999999999999999 t=true f=false one=1
// Each constant of the compilation environment has its own value and its own
// identity: that of the value, not that of the default.
const top = int.fromEnvironment('one');
const top2 = int.fromEnvironment('two');
const topMissing = int.fromEnvironment('missing', defaultValue: top2 * 10);
const name = 'two';

class Box {
  final Object? value;
  final int other;
  const Box(this.value, {this.other = const int.fromEnvironment('two')});
  static const first = Box(int.fromEnvironment('one'));
  static const second = Box(int.fromEnvironment('two'));
}

class Pair<T> {
  final T a;
  final T b;
  const Pair(this.a, this.b);
}

enum Level {
  low(int.fromEnvironment('one')),
  high(int.fromEnvironment('two')),
  none(int.fromEnvironment('missing'));

  final int value;
  const Level(this.value);
}

@Box(int.fromEnvironment('one'))
int parameters([int a = const int.fromEnvironment('one'), int b = const int.fromEnvironment('two')]) => a * 100 + b;

int named({int a = const int.fromEnvironment('negative'), int b = const int.fromEnvironment('hex')}) => a * 100 + b;

String which(int n) => switch (n) {
      const int.fromEnvironment('one') => 'one',
      const int.fromEnvironment('two') => 'two',
      const int.fromEnvironment('missing', defaultValue: 9) => 'missing',
      const int.fromEnvironment('negative') => 'negative',
      _ => 'other',
    };

String statement(int n) {
  switch (n) {
    case const int.fromEnvironment('hex'):
      return 'hex';
    case const int.fromEnvironment('negativeHex'):
      return 'negative hex';
    default:
      return 'other';
  }
}

void main() {
  // The same query in several places, and different ones in a row.
  print(const int.fromEnvironment('one'));
  print(const int.fromEnvironment('two'));
  print(const int.fromEnvironment('missing'));
  print(const int.fromEnvironment('one'));
  print([const int.fromEnvironment('negative'), const int.fromEnvironment('hex'), const int.fromEnvironment('negativeHex'), const int.fromEnvironment('plus')]);

  // What is not an integer takes the default, zero without one.
  print([const int.fromEnvironment('text'), const int.fromEnvironment('empty'), const int.fromEnvironment('fraction'), const int.fromEnvironment('huge'), const int.fromEnvironment('t')]);
  print([const int.fromEnvironment('text', defaultValue: 3), const int.fromEnvironment('empty', defaultValue: 4), const int.fromEnvironment('fraction', defaultValue: -5), const int.fromEnvironment('huge', defaultValue: 1 + 2 * 3)]);

  // One name with different defaults: a present value ignores them.
  print([const int.fromEnvironment('two', defaultValue: 7), const int.fromEnvironment('two', defaultValue: 8), const int.fromEnvironment('missing', defaultValue: 7), const int.fromEnvironment('missing', defaultValue: 8), const int.fromEnvironment('missing', defaultValue: top2), const int.fromEnvironment('missing', defaultValue: int.fromEnvironment('hex'))]);

  // The name can be a constant expression.
  print([const int.fromEnvironment(name), const int.fromEnvironment('t' 'wo'), const int.fromEnvironment('${name}x', defaultValue: 6)]);
  print([top, top2, topMissing, -const int.fromEnvironment('two'), const int.fromEnvironment('one') + const int.fromEnvironment('two')]);

  // Collections and objects.
  print(const [int.fromEnvironment('one'), int.fromEnvironment('two'), int.fromEnvironment('missing')]);
  print(const [int.fromEnvironment('two')]);
  print(const [0]);
  print(const {int.fromEnvironment('one'): 'one', int.fromEnvironment('two'): 'two'});
  print(const {int.fromEnvironment('one'), int.fromEnvironment('two'), int.fromEnvironment('hex')});
  print(const {'k': int.fromEnvironment('one'), 'l': int.fromEnvironment('two')});
  print(const (int.fromEnvironment('one'), b: int.fromEnvironment('two')));
  print([Box.first.value, Box.second.value, Box.first.other, const Box(int.fromEnvironment('hex')).value, const Box(0).value]);
  print([const Pair(int.fromEnvironment('one'), int.fromEnvironment('two')).b, const Pair<Object>(int.fromEnvironment('two'), '').a]);
  print(Level.values.map((l) => '${l.name}=${l.value}').toList());
  print([parameters(), named()]);
  print([1, 2, 9, -7, 0].map(which).toList());
  print([31, -16, 0].map(statement).toList());

  // Identity follows the value.
  print([
    identical(const Box(int.fromEnvironment('one')), const Box(int.fromEnvironment('two'))),
    identical(const Box(int.fromEnvironment('two')), const Box(int.fromEnvironment('same'))),
    identical(const Box(int.fromEnvironment('two')), const Box(2)),
    identical(const Box(int.fromEnvironment('two')), const Box(0)),
    identical(const Box(int.fromEnvironment('missing')), const Box(0)),
    identical(const Box(int.fromEnvironment('two')), const Box(int.fromEnvironment('two', defaultValue: 5))),
    identical(const [int.fromEnvironment('one')], const [1]),
    identical(const [int.fromEnvironment('one')], const [int.fromEnvironment('two')]),
  ]);

  // The other kinds.
  print([const bool.hasEnvironment('two'), const bool.hasEnvironment('missing'), const bool.hasEnvironment('empty')]);
  print([const bool.fromEnvironment('t'), const bool.fromEnvironment('f', defaultValue: true), const bool.fromEnvironment('text', defaultValue: true), const bool.fromEnvironment('missing')]);
  print([const String.fromEnvironment('two'), const String.fromEnvironment('empty', defaultValue: 'd'), const String.fromEnvironment('missing', defaultValue: 'd'), const String.fromEnvironment('missing')]);
  print([const Box(bool.hasEnvironment('two')).value, const Box(bool.hasEnvironment('missing')).value, const Box(String.fromEnvironment('one')).value, const Box(String.fromEnvironment('two')).value]);
  print([
    identical(const Box(String.fromEnvironment('two')), const Box('2')),
    identical(const Box(String.fromEnvironment('two')), const Box(int.fromEnvironment('two'))),
  ]);
  const local = int.fromEnvironment('one');
  const local2 = int.fromEnvironment('two');
  print([local, local2, const [local], const [local2], '$local$local2']);
  if (const int.fromEnvironment('two') > 1) print('two is more than one');
}
