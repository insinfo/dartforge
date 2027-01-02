import 'dart:async';

class P {
  final int n;
  final String s;
  final String kind = 'new';
  const P(this.n, [this.s = 'two']);
  @override
  String toString() => '$kind $n $s';
}

class K {
  static const k = 'kk';
  static const all = <Object>[P(4)];
}

const String a = 'text';
const List<String> l = ['n'];
const num m = 2;
const p = [3.5];
const int q = 7;
const same = P(9, 'nine');

/// The constants that name it change with its signature.
String f(int x) => '';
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

void tick() {
  if (!gate.isCompleted) gate.complete();
  waiting.then((r) => print('v2 ${now()} | $r'));
}
