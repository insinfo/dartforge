// A local, parameter or type parameter named `t` that another binding in
// scope already uses gets a new name in JavaScript, and the new name must not
// be one of the temporaries of the same function (`t$0`, `t$1` of cascades).
class Box {
  int a = 0, b = 0;
  @override
  String toString() => 'Box($a, $b)';
}

void run(void Function(int) f) => f(1);

String cascades() {
  final x = Box()
    ..a = 1
    ..b = 2;
  final y = Box()
    ..a = 3
    ..b = 4;
  run((t) => print('closure $t'));
  final t = Box()..a = 5;
  return '$x $y $t';
}

String nested() {
  final out = <String>[];
  for (final t in [1, 2]) {
    final b = Box()
      ..a = t
      ..b = t * 2;
    out.add('$b');
  }
  final t = Box()
    ..a = 9
    ..b = 8;
  final u = Box()..a = 7;
  {
    final t = Box()..b = 6;
    out.add('$t');
  }
  return '$out $t $u';
}

extension Pick<t> on List<t> {
  List<Object?> twice<t>(t x) {
    final a = <Object?>[x]..add(x);
    final b = <Object?>[]
      ..addAll(a)
      ..add(first);
    return b;
  }
}

String Function(int) maker() {
  final p = Box()..a = 1;
  final q = Box()..b = 2;
  return (t) {
    final r = Box()..a = t;
    final s = Box()..b = t;
    return '$p $q $r $s';
  };
}

void main() {
  print(cascades());
  print(nested());
  print(['z'].twice<int>(4));
  print(maker()(3));
}
