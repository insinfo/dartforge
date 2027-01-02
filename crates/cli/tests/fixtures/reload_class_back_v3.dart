import 'dart:async';

class C {
  String? s;
  int n = 5;
  @override
  String toString() => 'new $s $n';
}

class D<T> {
  List<T>? l;
  T d;
  D(this.d);
  @override
  String toString() => 'D<$T> $l $d';
}

final kept = <Object>[];

void main() {
  print('main');
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v3 ${kept[0] is C} ${kept[0]} ${kept.sublist(1)} ${C()}');
