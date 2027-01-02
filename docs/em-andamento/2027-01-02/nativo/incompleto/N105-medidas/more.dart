// @dart=3.6
import 'dart:io';

final List<String> text = File.fromUri(Platform.script).readAsLinesSync();
Never boom() => throw 1;

class B {
  int get s => 1;
  set s(int x) => throw 'set';
  @override
  String toString() => throw 'x';
}

extension on (int, int) {
  int boom2() => throw 'x';
  int Function(int) get fun => (int x) => throw x;
}

extension E on int {
  static var f = (int x) => throw x;
  static final g = (int x) => throw x;
  static int Function(int) get h => (int x) => throw x;
  static int m(int x) => throw x;
}

class C {
  C(final B b) {
    b.s += 1;
  }
  C.plain(B b) {
    b.s += 1;
  }
  C.formal(this.b) : x = (b!.s += 1);
  C.formal2(B this.b2) : x = (b2.s += 1);
  C.initializer(final B b) : x = (b.s += 1);
  factory C.made(final B b) {
    b.s += 1;
    return C.plain(b);
  }
  B? b;
  late B b2;
  int? x;
}

class D2 {
  D2(this.b);
  final B b;
}

class E2 extends D2 {
  E2(super.b) : x = (b.s += 1);
  int x;
}

extension type X(int i) {
  X.named(final B b) : i = (b.s += 1);
  static var f = (int x) => throw x;
}

void t(String name, void Function() f) {
  try {
    f();
    print('$name: nothing');
  } catch (e, s) {
    for (final line in '$s'.split('\n')) {
      final m = RegExp(r'^#\d+ +(.*) \(file:.*:(\d+):(\d+)\)$').firstMatch(line);
      if (m == null) continue;
      final row = text[int.parse(m[2]!) - 1];
      if (row.contains('throw')) continue;
      final at = int.parse(m[3]!) - 1;
      print('$name: ${m[2]}:${m[3]} ${row.substring(at, at + 6 > row.length ? row.length : at + 6)}');
      return;
    }
    print('$name: none');
  }
}

(B, B) pair() => (B(), B());

void main() {
  final r = (1, 2);
  final q = (B(), 1);
  final n = (a: (int x) => throw x, 1);
  final p = ((int x) => throw x, 1);
  t('record method', () {
    r.boom2();
  });
  t('record getter', () {
    r.fun(1);
  });
  t('record toString', () {
    q.toString();
  });
  t('record hashCode', () {
    (1, 2).boom2().isEven;
  });
  t('record named', () {
    n.a(1);
  });
  t('record positional', () {
    p.$1(1);
  });
  t('record nullable', () {
    (p as (int Function(int), int)?)?.$1(1);
  });
  t('constructor final', () => C(B()));
  t('constructor', () => C.plain(B()));
  t('formal', () => C.formal(B()));
  t('formal2', () => C.formal2(B()));
  t('constructor initializer', () => C.initializer(B()));
  t('factory', () => C.made(B()));
  t('super formal', () => E2(B()));
  t('extension type constructor', () => X.named(B()));
  t('for in element', () {
    [for (final b in [B()]) b.s += 1];
  });
  t('for in element var', () {
    [for (var b in [B()]) b.s += 1];
  });
  t('for element', () {
    [for (final b = B(); true;) b.s += 1];
  });
  t('for element var', () {
    [for (var b = B(); true;) b.s += 1];
  });
  t('for in pattern', () {
    [for (final (a, _) in [pair()]) a.s += 1];
  });
  t('for in pattern var', () {
    [for (var (a, _) in [pair()]) a.s += 1];
  });
  t('for pattern', () {
    [for (final (a, _) = pair(); true;) a.s += 1];
  });
  t('for in set', () {
    ({for (final b in [B()]) b.s += 1});
  });
  t('for in map', () {
    ({for (final b in [B()]) 1: b.s += 1});
  });
  t('for nested', () {
    [if (r.$1 == 1) for (final b in [B()]) if (r.$1 == 1) b.s += 1];
  });
  t('if case', () {
    [if (pair() case (final b, _)) b.s += 1];
  });
  t('if case var', () {
    [if (pair() case (var b, _)) b.s += 1];
  });
  t('for statement in', () {
    for (final b in [B()]) b.s += 1;
  });
  t('closure parameter', () {
    ((final B b) => b.s += 1)(B());
  });
  t('E.f', () {
    E.f(1);
  });
  t('E.g', () {
    E.g(1);
  });
  t('E.h', () {
    E.h(1);
  });
  t('E.m', () {
    E.m(1);
  });
  t('X.f', () {
    X.f(1);
  });
  dynamic d = ['a'];
  dynamic o = 'a';
  dynamic m = {'a': 1};
  t('spread element', () {
    <int>[...d];
  });
  t('spread set element', () {
    <int>{1, ...d};
  });
  t('spread map key', () {
    <int, int>{...m};
  });
  t('spread map value', () {
    <String, String>{...m};
  });
  t('spread nullable', () {
    <int>[...?d];
  });
  t('spread of a call', () {
    <int>[1, ...List<dynamic>.of(d)];
  });
  t('for in cast', () {
    for (final int v in d) {
      v;
    }
  });
  t('for in existing', () {
    int v;
    for (v in d) {
      v;
    }
  });
  t('for in dynamic list', () {
    for (final int v in List<dynamic>.of(d)) {
      v;
    }
  });
  t('for in element cast', () {
    [for (final int v in d) v];
  });
  t('pattern cast', () {
    final (int a, _) = (o, 1);
    a;
  });
  t('pattern list', () {
    final [int a] = d;
    a;
  });
  t('pattern list 2', () {
    final [int a] = d as List<dynamic>;
    a;
  });
  t('pattern map', () {
    final {'a': String a} = m;
    a;
  });
  t('pattern assignment', () {
    int a;
    (a, _) = (o, 1);
    a;
  });
  t('pattern object', () {
    final B(s: int a) = o;
    a;
  });
  t('pattern for in', () {
    for (final (int a, _) in [(o, 1)]) {
      a;
    }
  });
  t('pattern as', () {
    final (a as int, _) = (o, 1);
    a;
  });
  t('pattern null assert', () {
    dynamic z;
    final (a!, _) = (z, 1);
    a;
  });
  t('pattern count', () {
    final [a, b] = [1];
    a;
    b;
  });
  t('assert', () {
    assert(o);
  });
  t('assert call', () {
    assert(List<dynamic>.of(d)[0]);
  });
}
