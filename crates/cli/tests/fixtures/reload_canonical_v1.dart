import 'dart:async';

class P {
  final int a;
  final int b;
  const P(this.a, this.b);
}

const p = P(1, 2);
final saved = p;

void main() {
  print('main');
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() =>
    print('v1 ${p.a} ${p.b} ${saved.a} ${saved.b} ${identical(saved, p)}');
