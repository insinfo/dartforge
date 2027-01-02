abstract class Key {
  final int id;
  final String name;
  const Key(this.id, this.name);
  bool same(Object other);
}
class Key0 extends Key {
  const Key0(super.id, super.name);
  @override
  bool operator ==(Object other) => other is Key0 && other.id == id && other.name == name;
  @override
  bool same(Object other) => other is Key0 && other.id == id && other.name == name;
  @override
  int get hashCode => id;
}
class Key1 extends Key {
  const Key1(super.id, super.name);
  @override
  bool operator ==(Object other) => other is Key1 && other.id == id && other.name == name;
  @override
  bool same(Object other) => other is Key1 && other.id == id && other.name == name;
  @override
  int get hashCode => id;
}
class Key2 extends Key {
  const Key2(super.id, super.name);
  @override
  bool operator ==(Object other) => other is Key2 && other.id == id && other.name == name;
  @override
  bool same(Object other) => other is Key2 && other.id == id && other.name == name;
  @override
  int get hashCode => id;
}
class Key3 extends Key {
  const Key3(super.id, super.name);
  @override
  bool operator ==(Object other) => other is Key3 && other.id == id && other.name == name;
  @override
  bool same(Object other) => other is Key3 && other.id == id && other.name == name;
  @override
  int get hashCode => id;
}
class Key4 extends Key {
  const Key4(super.id, super.name);
  @override
  bool operator ==(Object other) => other is Key4 && other.id == id && other.name == name;
  @override
  bool same(Object other) => other is Key4 && other.id == id && other.name == name;
  @override
  int get hashCode => id;
}
class Key5 extends Key {
  const Key5(super.id, super.name);
  @override
  bool operator ==(Object other) => other is Key5 && other.id == id && other.name == name;
  @override
  bool same(Object other) => other is Key5 && other.id == id && other.name == name;
  @override
  int get hashCode => id;
}
class Key6 extends Key {
  const Key6(super.id, super.name);
  @override
  bool operator ==(Object other) => other is Key6 && other.id == id && other.name == name;
  @override
  bool same(Object other) => other is Key6 && other.id == id && other.name == name;
  @override
  int get hashCode => id;
}
class Key7 extends Key {
  const Key7(super.id, super.name);
  @override
  bool operator ==(Object other) => other is Key7 && other.id == id && other.name == name;
  @override
  bool same(Object other) => other is Key7 && other.id == id && other.name == name;
  @override
  int get hashCode => id;
}
class Key8 extends Key {
  const Key8(super.id, super.name);
  @override
  bool operator ==(Object other) => other is Key8 && other.id == id && other.name == name;
  @override
  bool same(Object other) => other is Key8 && other.id == id && other.name == name;
  @override
  int get hashCode => id;
}
@pragma('vm:never-inline')
int equal(Object a, Object b) => a == b ? 1 : 0;
@pragma('vm:never-inline')
int same(Key a, Object b) => a.same(b) ? 1 : 0;

void main() {
  final all = <Key>[Key0(0, "k"),Key1(1, "k"),Key2(2, "k"),Key3(3, "k"),Key4(4, "k"),Key5(5, "k"),Key6(6, "k"),Key7(7, "k"),Key8(8, "k"), const Key2(2, 'k2')];
  final a = all[2], b = Key2(3, 'k3'), c = Key2(2, 'k2'), d = Key2(2, 'k2');
  var found = all.where((k) => k.same(c)).length;
  void time(String name, int Function() body) {
    var best = 1 << 60;
    for (var k = 0; k < 9; k++) {
      final watch = Stopwatch()..start();
      for (var i = 0; i < 2000000; i++) found += body();
      if (watch.elapsedMicroseconds < best) best = watch.elapsedMicroseconds;
    }
    print('$name ${(best / 2000).toStringAsFixed(1)} ns');
  }

  time('nothing', () => 1);
  time('== different', () => equal(a, b));
  time('== equal', () => equal(c, d));
  time('same by the table, different', () => same(a, b));
  time('same by the table, equal', () => same(c, d));
  print(found);
}
