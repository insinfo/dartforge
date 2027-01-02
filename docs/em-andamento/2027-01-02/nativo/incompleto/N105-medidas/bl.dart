// @dart=3.6
import 'dart:io';

final List<String> text = File.fromUri(Platform.script).readAsLinesSync();
final top = ([int x = 0]) => throw x;
final T Function<T>(T) gen = <T>(T x) => throw 1;
get tget => ([int x = 0]) => throw x;

class A {
  final f = ([int x = 0]) => throw x;
  get g => ([int x = 0]) => throw x;
  void inside() {
    f /* */ (1);
  }
  void inside2() {
    this.f /* */ (1);
  }
  void inside3() {
    g /* */ (1);
  }
}

class B extends A {
  void inside4() {
    super.f /* */ (1);
  }
  void inside5() {
    super.g /* */ (1);
  }
}

extension on int {
  static final f = ([int x = 0]) => throw x;
  static get g => ([int x = 0]) => throw x;
  void inside() {
    f(1, /* */ );
  }
  void inside2() {
    g /* long */ (1, /* */ );
  }
}

extension E on int {
  get ig => ([int x = 0]) => throw x;
  static set w(int x) => throw x;
  static int get r => throw 1;
  void insideE() {
    ig /* */ (1);
  }
}

class Callable {
  void call(int x) => throw x;
}

class H<T extends Function> {
  T t;
  H(this.t);
  void run() {
    t /* */ (1);
  }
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
      print('$name: ${m[2]}:${m[3]} ${row.substring(at, at + 9 > row.length ? row.length : at + 9)}');
      return;
    }
    print('$name: none');
  }
}

typedef F = void Function([int x]);

void main() {
  final a = A();
  final dynamic d = a;
  final c = Callable();
  final l = [([int x = 0]) => throw x];
  F f = ([int x = 0]) => throw x;
  F? n = f;
  final r = (f, g: f);
  void named([int x = 0]) => throw x;
  t('top', () {
    top /* */ (1);
  });
  t('top getter', () {
    tget /* */ (1);
  });
  t('generic', () {
    gen /* */ <int> /* */ (1);
  });
  t('local', () {
    f /* */ (1);
  });
  t('local function', () {
    named /* */ (1);
  });
  t('promoted', () {
    if (n != null) n /* */ (1);
  });
  t('field', () {
    a.f /* */ (1);
  });
  t('getter', () {
    a . /* */ g /* */ (1);
  });
  t('null aware', () {
    (a as A?)?.f /* */ (1);
  });
  t('inside', () => a.inside());
  t('inside2', () => a.inside2());
  t('inside3', () => a.inside3());
  t('inside4', () => B().inside4());
  t('inside5', () => B().inside5());
  t('dynamic', () {
    d.f /* */ (1);
  });
  t('dynamic itself', () {
    final dynamic x = f;
    x /* */ (1);
  });
  t('record', () {
    r.$1 /* */ (1);
  });
  t('record named', () {
    r.g /* */ (1);
  });
  t('callable', () {
    c /* */ (1);
  });
  t('callable field', () {
    H(c.call) . t /* */ (1);
  });
  t('bound', () => H(c.call).run());
  t('index', () {
    l[0] /* */ (1);
  });
  t('index blanks', () {
    l /* */ [0] /* */ (1);
  });
  t('call', () {
    (() => f) /* */ () /* */ (1);
  });
  t('call 2', () {
    a.f.call /* */ (1);
  });
  t('parenthesized', () {
    (f) /* */ (1);
  });
  t('bang', () {
    n! /* */ (1);
  });
  t('bang blanks', () {
    n /* */ ! /* */ (1);
  });
  t('cascade', () {
    a..f /* */ (1);
  });
  t('cascade index', () {
    l..[0] /* */ (1);
  });
  t('unnamed', () => 1.inside());
  t('unnamed getter', () => 1.inside2());
  t('extension getter', () {
    1.ig /* */ (1);
  });
  t('extension getter inside', () => E(1).insideE());
  t('extension explicit', () {
    E(1).ig /* */ (1);
  });
  t('extension set', () {
    E.w = 1;
  });
  t('extension get', () {
    E.r;
  });
  t('extension compound', () {
    E.r.isEven;
  });
  t('function expression', () {
    ((int x) => throw x) /* */ (1);
  });
  t('static', () {
    S.f /* */ (1);
  });
  t('setter call', () {
    (a.f) (1);
  });
}

class S { static final f = ([int x = 0]) => throw x; }
