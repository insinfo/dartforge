import 'dart:async';

enum E { a, b }

class G<T> {
  T? v;
}

class S<T> {
  T v;
  S(this.v);
}

class P extends S<int> {
  P() : super(5);
}

int n = 1;
final List<Object> kept = [E.b, G<int>()..v = 3, P()];

int sum() => (kept[1] as G<int>).v! + (kept[2] as P).v;

void main() {
  print('main');
  n = 41;
  kept.length;
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v1 $n ${sum()} ${kept[0] == E.b}');
