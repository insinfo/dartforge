// A class with only the interface of an SDK class keeps `Object.==`, also where
// the implementation in the SDK takes a parameter of another type (`DateTime`).
class Later implements DateTime {
  final int days;
  const Later(this.days);
  @override
  dynamic noSuchMethod(Invocation i) => days;
}

class Noted with Notes implements DateTime {}

mixin Notes {
  @override
  bool operator ==(Object other) => other is Notes;
  @override
  int get hashCode => 1;
  @override
  dynamic noSuchMethod(Invocation i) => 0;
}

void main() {
  final DateTime a = const Later(1), b = Later(1);
  print('${a == a} ${a == b} ${a == DateTime(2020)} ${DateTime(2020) == a}');
  print('${a.year} ${b.day}');
  final DateTime c = Noted(), d = Noted();
  print('${c == d} ${c == a} ${{c, d}.length} ${c.month}');
}
