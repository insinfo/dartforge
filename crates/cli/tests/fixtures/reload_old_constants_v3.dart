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

Future<String> old() async => '';

String now() =>
    '$a $l ${m * 2} ${K.k} ${K.all} $p $q $same ${const P(7)} $isInt ${const [
      f
    ].runtimeType}';

void main() {
  print('main');
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => waiting.then((r) => print('v3 ${now()} | $r'));
