import 'dart:async';

class P {
  final int n;
  final String s;
  final String kind = 'old';
  const P(this.n, [this.s = 'one']);
  @override
  String toString() => '$kind $n $s';
}

class K {
  static const k = 10;
  static const all = [P(4), P(5, 'five')];
}

const int a = 5;
const List<int> l = [1, 2];
const num m = 1.5;
const p = P(1);
const q = P(3);
const same = P(9, 'nine');

/// The constants that name it change with its signature.
int f(int x) => x;
const isInt = f is int Function(int);

final gate = Completer<void>();
late final Future<String> waiting;

/// Suspended while the program is reloaded: the rest of the body is the old one.
Future<String> old() async {
  await gate.future;
  return '${a + 1} $l ${l.length} ${m * 2} ${K.k + 1} ${K.all} ${p.n + 1} ${p.s.length} $q '
      '$same ${const P(7)} ${const [P(8)]} ${const {
    'x': P(2)
  }} $isInt ${const [f].runtimeType}';
}

String now() =>
    '${a + 1} $l ${l.length} ${m * 2} ${K.k + 1} ${K.all} ${p.n + 1} ${p.s.length} $q '
    '$same ${const P(7)} ${const [P(8)]} ${const {
      'x': P(2)
    }} $isInt ${const [f].runtimeType}';

void main() {
  print('main');
  waiting = old();
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v1 ${now()}');
