import 'dart:async';

class P {
  final int b;
  final int a;
  const P(this.a, this.b);
}

const p = P(1, 2);
final saved = p;

void main() {
  print('main');
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() =>
    print('v3 ${p.a} ${p.b} ${saved.a} ${saved.b} ${identical(saved, p)}');
