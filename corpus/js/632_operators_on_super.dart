// Every operator that a class can declare, applied to `super`: the one of the
// superclass runs, also where the subclass and a mixin declare their own.
class Base {
  final List<Object?> log = [];
  final Map<int, int> cells = {1: 10};
  String operator -() => 'base neg';
  String operator ~() => 'base not';
  String operator +(Object? o) => 'base + $o';
  String operator -(Object? o) => 'base - $o';
  String operator *(Object? o) => 'base * $o';
  String operator /(Object? o) => 'base / $o';
  String operator ~/(Object? o) => 'base ~/ $o';
  String operator %(Object? o) => 'base % $o';
  String operator &(Object? o) => 'base & $o';
  String operator |(Object? o) => 'base | $o';
  String operator ^(Object? o) => 'base ^ $o';
  String operator <<(Object? o) => 'base << $o';
  String operator >>(Object? o) => 'base >> $o';
  String operator >>>(Object? o) => 'base >>> $o';
  bool operator <(Object? o) => true;
  bool operator >(Object? o) => false;
  bool operator <=(Object? o) => true;
  bool operator >=(Object? o) => false;
  int? operator [](int i) {
    log.add('get $i');
    return cells[i];
  }

  void operator []=(int i, int? v) {
    log.add('set $i $v');
    if (v != null) cells[i] = v;
  }

  @override
  bool operator ==(Object other) => other is int;
  @override
  int get hashCode => 7;
}

mixin Loud on Base {
  @override
  String operator -() => 'loud ${-super}';
  @override
  String operator +(Object? o) => 'loud ${super + o}';
  @override
  int? operator [](int i) => (super[i] ?? 0) + 1;
}

class Derived extends Base with Loud {
  @override
  String operator -() => 'derived ${-super}';
  @override
  String operator ~() => 'derived ${~super}';
  @override
  String operator +(Object? o) => 'derived ${super + o}';
  @override
  String operator -(Object? o) => 'derived ${super - o}';
  @override
  int? operator [](int i) => -(super[i] ?? 0);
  @override
  void operator []=(int i, int? v) => super[i] = v == null ? null : v * 2;
  @override
  bool operator ==(Object other) => !(super == other);
  @override
  int get hashCode => super.hashCode + 1;
  @override
  bool operator <(Object? o) => !(super < o);

  void arithmetic() {
    print([super * 1, super / 2, super ~/ 3, super % 4]);
    print([super & 1, super | 2, super ^ 3]);
    print([super << 1, super >> 2, super >>> 3]);
    print([super < 1, super > 2, super <= 3, super >= 4]);
    print([super == 1, super == 'x', super != 1, super != 'x', super == null]);
  }

  void indexes() {
    print(super[1]);
    print(super[1] = 5);
    print(super[1] = null);
    print([super[1] = super[1]! + 1, cells]);
    print([super[1]!.isEven, super[1]?.isOdd, super[9]?.isOdd]);
    log.clear();
    print(super[2] ??= 20);
    print(super[2] ??= 21);
    print(log);
    final f = () => [-super, ~super, super + 1, super[2]];
    print(f());
  }
}

class Counter {
  final cells = {1: 10};
  int operator [](int i) => cells[i] ?? 0;
  void operator []=(int i, int v) {
    print('set $i $v');
    cells[i] = v;
  }

  int operator -() => -cells[1]!;
  int operator ~() => ~cells[1]! & 0xff;
}

class DerivedCounter extends Counter {
  void run() {
    print(super[1] += 5);
    print(super[1]++);
    print(++super[1]);
    print(super[1]--);
    print(--super[1]);
    print(super[1] ~/= 2);
    print(super[1] <<= 3);
    print(-super + 1);
    print(~super + 1);
    print((-super).isNegative);
    print(-(-super));
    print(super[super[2]]);
  }
}

class Of<T> {
  final T value;
  Of(this.value);
  Of<T> operator -() => Of(value);
  T operator ~() => value;
}

class OfInt extends Of<int> {
  OfInt(super.value);
  String types() => '${(-super).runtimeType} ${~super + 1}';
}

class OfList<T> extends Of<List<T>> {
  OfList(super.value);
  String types() => '${(-super).runtimeType} ${(~super).length}';
}

void main() {
  final d = Derived();
  print([-d, ~d, d + 1, d - 2, d[1], d < 1, d == 1, d == 'x', d.hashCode]);
  d[3] = 4;
  print(d.cells);
  d.arithmetic();
  d.indexes();
  DerivedCounter().run();
  print(OfInt(3).types());
  print(OfList(['a']).types());
}
