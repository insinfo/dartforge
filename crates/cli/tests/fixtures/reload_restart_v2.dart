import 'dart:async';

class E {
  const E();
  static const b = E();
}

class G<T, U> {
  U? u;
  T? v;
}

class S<T> {
  T v;
  S(this.v);
}

class P extends S<String> {
  P() : super('five');
}

String n = 'one';
final List<Object> kept = [E.b, G<int, int>()..v = 3, P()];

int sum() => (kept[1] as G<int, int>).v! + (kept[2] as P).v.length;

void main() {
  print('main');
  kept.length;
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v2 $n ${sum()} ${kept[0] == E.b}');
