import 'dart:async';

class C {
  int n = 1;
  @override
  String toString() => 'old $n';
}

class D<T> {
  T d;
  D(this.d);
  @override
  String toString() => 'D<$T> $d';
}

final kept = <Object>[C(), D<int>(2)];

void main() {
  print('main');
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v1 ${kept[0]} ${kept.sublist(1)}');
