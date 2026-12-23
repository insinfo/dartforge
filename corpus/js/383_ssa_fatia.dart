// Funções pequenas escritas no lugar da chamada: identidade, ordem de avaliação, junções, leituras repetidas e sobrescritas.
final List<String> log = [];

T say<T>(String s, T v) {
  log.add(s);
  return v;
}

void flush(String title) {
  print('$title: ${log.join(' ')}');
  log.clear();
}

bool loose(Object? a, Object? b) =>
    identical(a, b) || (a is num && b is num && a.isNaN && b.isNaN);

bool sameDouble(double a, double b) => identical(a, b);
bool sameNum(num? a, num? b) => identical(a, b);
bool sameInt(int a, int? b) => identical(a, b);
bool sameSelf(double a) => identical(a, a);
bool equalSelf(double a) => a == a;
bool equalIntDynamic(int? a, dynamic b) => a == b;
bool equalObjects(Object? a, Object? b) => a == b;

String str(Object? v) => v == null ? '' : (v is String ? v : v.toString());

class Node {
  Node(this.value, this.next);
  int value;
  Node? next;
  final List<int> seen = [];
  int reads = 0;
  int get counted {
    reads = reads + 1;
    return value;
  }

  set doubled(int v) {
    value = v * 2;
  }

  int bump(int by) {
    value = value + by;
    return value;
  }

  bool update(Object? v) {
    if (identical(last, v)) return false;
    last = v;
    return true;
  }

  Object? last;
}

class Special extends Node {
  Special(super.value, super.next);
  int hidden = 7;
}

class Animal {
  String name() => 'animal';
  String twice() => name() + name();
}

class Dog extends Animal {
  @override
  String name() => 'dog';
}

// The field through the interface: another class answers with accessors.
class Counter {
  int count = 1;
}

class Loud implements Counter {
  int hidden = 10;
  @override
  int get count {
    log.add('get');
    return hidden = hidden + 1;
  }

  @override
  set count(int v) {
    log.add('set$v');
    hidden = v;
  }
}

int readsCounter(Counter c) => c.count * 100 + c.count;
int writesCounter(Counter c) {
  c.count = 5;
  c.count = 5;
  return c.count;
}

bool notNumber(num a) => a.isNaN;
bool bothNumbers(Object? a, Object? b) {
  if (a is num && b is num) return identical(a, b) || a.isNaN && b.isNaN;
  return false;
}

String joined(int a, String b, Object? c) => '$a$b${c}!';
String alone(Object? a) => '$a';
String assigned(int a) => '${a = a + 1}$a${a + a}';
String quoted(bool a, double b) => '$a$b';

int leaves(bool a, bool b, int x) {
  if (a) {
    log.add('a');
    if (x > 1) return 1;
  } else {
    if (b) return 2;
    log.add('b');
  }
  return 3;
}

int viaInline(bool a, bool b, int x) => leaves(a, b, x) * 10 + 1;

class Money {
  Money(this.cents);
  final int cents;
  @override
  bool operator ==(Object other) {
    log.add('==');
    return other is Money && other.cents == cents;
  }

  @override
  int get hashCode => cents;
  @override
  String toString() => 'Money($cents)';
}

// The write through one name is seen through the other.
int aliased(Node a, Node b) {
  final before = a.value;
  b.value = 100;
  return before * 1000 + a.value;
}

int callBetween(Node a) {
  final x = a.value;
  a.bump(5);
  return x * 100 + a.value;
}

int oldValue(Node a) {
  final x = a.value;
  a.value = x + 1;
  final y = a.value;
  a.value = 50;
  return x * 10000 + y * 100 + a.value;
}

int readsTwice(Node a) => a.counted + a.counted;

int assignParameter(int x, bool c) {
  if (c) {
    x = x + 1;
  } else {
    x = x * 2;
  }
  final y = x;
  x = 0;
  return y + x;
}

int swap(int a, int b, bool c) {
  if (c) {
    final t = a;
    a = b;
    b = t;
  }
  return a * 10 + b;
}

int inExpression(int x) => x + (x = 3) + x;

String early(int n) {
  if (n < 0) return 'negative';
  if (n == 0) {
    return 'zero';
  } else if (n > 100) {
    if (n.isEven) return 'big even';
  } else {
    n = n + 1000;
  }
  return 'n=' + n.toString();
}

int nested(bool a, bool b, int x) {
  int r = 1;
  if (a) {
    if (b) {
      r = x;
    } else {
      if (x > 3) return -1;
      r = 5;
    }
    r = r + 1;
  }
  return r;
}

int pick(bool c, int a, int b) => c ? a : b;
bool both(bool a, bool b) => a && b;
bool either(bool a, bool b) => a || b;
bool nor(bool a, bool b) => !(a || b);
bool xor(bool a, bool b) => a ? !b : b;

int order(Node a) => pick(
    say('c', a.value > 0), say('a', a.bump(1)), say('b', a.bump(10)));

int named(int a, {required int b, int c = 9}) => a * 100 + b * 10 + c;
int namedOrder(Node n) =>
    named(b: n.bump(1), n.bump(1), c: n.bump(1));

int optional(int a, [int b = 5, int? c]) => a + b + (c ?? 100);
int callsOptional() => optional(1) + optional(1, 2) + optional(1, 2, 3);

const int limit = 10;
int shadow(int limit) => limit + usesLimit();
int usesLimit() => limit;

int x$s0 = 40;
int odd(int x, bool x$s1) {
  if (x$s1) x = x + 1;
  return x + x$s0;
}

int fact(int n) => n <= 1 ? 1 : n * fact(n - 1);

int initialized = 0;
int start() {
  initialized = initialized + 1;
  return 3;
}

int lazy = start();
int plain = 1;
int readLazy() => lazy + lazy;
int staticTwice() {
  final a = plain;
  bumpPlain();
  return a * 10 + plain;
}

void bumpPlain() {
  plain = plain + 1;
}

String promoted(Node n) {
  if (n is Special) return 'special ' + n.hidden.toString();
  return 'node';
}

String kinds(Object? o) {
  if (o is int) return 'int';
  if (o is double) return 'double';
  if (o is String) return 'string';
  if (o is bool) return o ? 'true' : 'false';
  if (o == null) return 'null';
  return 'object';
}

int length(Node? n) => n == null ? 0 : 1 + length(n.next);
int force(Node? n) => n!.value;
int forceTwice(Node? n) => n!.value + n.value;

bool changed(Node n, Object? v) => n.update(v);
void twice(Node n, Object? v) {
  if (n.update(v)) log.add('changed');
  if (n.update(v)) log.add('again');
}

int unused(Node a) {
  a.bump(1);
  a.counted;
  a.value;
  return a.reads;
}

bool guard(Node? n) => n != null && n.value > 0 && n.next == null;

double arithmetic(double a, double b) => (a + b) * (a - b) / 2;
double minusZero(double a) => a * -1.0;
int division(int a, int b) => a ~/ b;
void unusedDivision(int a, int b) {
  a ~/ b;
}

Future<int> later(int x) async => x + 1;
Future<int> callsLater(int x) => later(x);

String attempt(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return e is TypeError ? 'TypeError' : 'error';
  }
}

void main() async {
  final values = <Object?>[
    null, 0, 1, 1.5, double.nan, double.infinity, 'a', 'b', true, false //
  ];
  for (final a in values) {
    print([for (final b in values) loose(a, b) ? 1 : 0].join());
  }
  final a = Money(1), b = Money(1);
  print([loose(a, a), loose(a, b), equalObjects(a, b), equalObjects(null, a)]);
  flush('equals');
  print([sameNum(null, null), sameNum(null, 0), sameNum(1, 1), sameNum(1, 2)]);
  print([sameInt(1, null), sameInt(1, 1), sameDouble(1.5, 1.5)]);
  print([equalSelf(double.nan), equalSelf(1), sameSelf(2.5)]);
  print([equalIntDynamic(1, 1), equalIntDynamic(null, null)]);
  print([equalIntDynamic(1, '1'), equalIntDynamic(0, ''), equalIntDynamic(1, true)]);
  print([str(null), str('x'), str(12), str(a), str(true)]);
  print([readsCounter(Counter()), writesCounter(Counter())]);
  print([readsCounter(Loud()), writesCounter(Loud())]);
  flush('counter');
  print([notNumber(double.nan), notNumber(1), notNumber(double.infinity)]);
  print([bothNumbers(double.nan, double.nan), bothNumbers(1, double.nan)]);
  print([bothNumbers(1, 1), bothNumbers('a', 'a'), bothNumbers(1, null)]);
  print([joined(1, 'x', null), joined(2, '', a), alone(null), alone(3)]);
  print([assigned(1), quoted(true, 1.5), quoted(false, double.nan)]);
  print([
    for (final p in [true, false])
      for (final q in [true, false])
        for (final x in [1, 2]) viaInline(p, q, x)
  ]);
  flush('leaves');
  final n = Node(1, null);
  print([aliased(n, n), aliased(n, Node(2, null)), callBetween(n)]);
  print([oldValue(n), readsTwice(n), n.reads]);
  n.doubled = 21;
  print(n.value);
  print([assignParameter(5, true), assignParameter(5, false)]);
  print([swap(1, 2, true), swap(1, 2, false), inExpression(1)]);
  print([early(-1), early(0), early(5), early(102), early(103)]);
  print([
    for (final p in [true, false])
      for (final q in [true, false])
        for (final x in [2, 9]) nested(p, q, x)
  ]);
  print([
    for (final p in [true, false])
      for (final q in [true, false])
        [both(p, q), either(p, q), nor(p, q), xor(p, q)]
            .map((v) => v ? 1 : 0)
            .join()
  ]);
  print(order(n));
  flush('order');
  print(namedOrder(Node(0, null)));
  print([callsOptional(), shadow(1), odd(1, true), odd(1, false), fact(6)]);
  print([initialized, readLazy(), initialized, staticTwice()]);
  print([promoted(n), promoted(Special(1, null))]);
  print([kinds(1), kinds(1.5), kinds('s'), kinds(true), kinds(null), kinds(n)]);
  print([length(null), length(Node(1, Node(2, Node(3, null))))]);
  print([attempt(() => force(n) == n.value), attempt(() => force(null))]);
  print([attempt(() => forceTwice(null)), guard(null), guard(n), guard(Node(0, n))]);
  print([changed(n, 'v'), changed(n, 'v'), changed(n, null), changed(n, null)]);
  twice(n, 'w');
  twice(n, 'w');
  flush('update');
  print(unused(Node(3, null)));
  print([arithmetic(3.5, 1.25), 1 / minusZero(0.75), division(7, 2)]);
  print(attempt(() => division(1, 0)));
  print(attempt(() {
    unusedDivision(1, 0);
    return 'kept';
  }));
  print([Animal().twice(), Dog().twice()]);
  print([await later(1), await callsLater(2)]);
}
