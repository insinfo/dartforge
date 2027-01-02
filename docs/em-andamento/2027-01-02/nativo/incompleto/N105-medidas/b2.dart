// @dart=3.6
import 'dart:io';

final List<String> text = File.fromUri(Platform.script).readAsLinesSync();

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

Future<void> ta(String name, Future<void> Function() f) async {
  try {
    await f();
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

extension E on int {
  get ig => ([int x = 0]) => throw x;
  get ih => ([int x = 0]) => throw x;
  void inside() {
    this.ig /* */ (1);
  }
  void inside2() {
    ig /* */ (1);
  }
}

extension type X(int i) {
  get g => ([int x = 0]) => throw x;
  get h => ([int x = 0]) => throw x;
  static get s => ([int x = 0]) => throw x;
  static final f = ([int x = 0]) => throw x;
  void inside() {
    g /* */ (1);
  }
  void inside2() {
    this.g /* */ (1);
  }
  void inside3() {
    f(1); //////////
  }
  void inside4() {
    s(1); //////////
  }
}

extension type Y(int Function([int]) f) {
  void inside() {
    f /* */ (1);
  }
  void inside2() {
    this.f /* */ (1);
  }
}

extension G<T> on List<T> {
  get g => ([int x = 0]) => throw x;
  static final f = ([int x = 0]) => throw x;
  void inside() {
    g /* */ (1);
  }
  void inside2() {
    f(1); //////////
  }
}

mixin M {
  static final f = ([int x = 0]) => throw x;
  get g => ([int x = 0]) => throw x;
  void inside() {
    f /* */ (1);
  }
  void inside2() {
    g /* */ (1);
  }
}

class A with M {
  final T Function<T>(T) gen = <T>(T x) => throw 1;
  late final l = ([int x = 0]) => throw x;
  static get s => ([int x = 0]) => throw x;
  void parameter(int f([int x])) {
    f /* */ (1);
  }
  void getter() {
    s /* */ (1);
  }
  void late_() {
    l /* */ (1);
  }
}

typedef TA = A;

void main() {
  final x = X(1);
  final y = Y(([int x = 0]) => throw x);
  final a = A();
  late final z = ([int x = 0]) => throw x;
  t('E this', () => 1.inside());
  t('E implicit', () => 1.inside2());
  t('E null aware', () {
    (1 as int?)?.ig /* */ (1);
  });
  t('E cascade', () {
    1..ig /* */ (1);
  });
  t('E getter of parenthesized', () {
    (1).ig(1);
  });
  t('X getter', () {
    x.g /* */ (1);
  });
  t('X static getter', () {
    X.s(1); ////////
  });
  t('X implicit', () => x.inside());
  t('X this', () => x.inside2());
  t('X static inside', () => x.inside3());
  t('X static getter inside', () => x.inside4());
  t('X representation', () {
    y.f /* */ (1);
  });
  t('X representation implicit', () => y.inside());
  t('X representation this', () => y.inside2());
  t('X explicit', () {
    X(1).g /* */ (1);
  });
  t('X null aware', () {
    (x as X?)?.g /* */ (1);
  });
  t('G', () {
    [1].g /* */ (1);
  });
  t('G explicit', () {
    G([1]).g /* */ (1);
  });
  t('G explicit argument', () {
    G<int>([1]).g /* */ (1);
  });
  t('G implicit', () => [1].inside());
  t('G static', () => [1].inside2());
  t('G static outside', () {
    G.f(1); ////////
  });
  t('M static', () => a.inside());
  t('M getter', () => a.inside2());
  t('M static outside', () {
    M.f /* */ (1);
  });
  t('generic member', () {
    a.gen /* */ <int> /* */ (1);
  });
  t('generic member inferred', () {
    a.gen /* */ (1);
  });
  t('function typed parameter', () => a.parameter(([int x = 0]) => throw x));
  t('static getter', () => a.getter());
  t('late field', () => a.late_());
  t('late local', () {
    z /* */ (1);
  });
  t('alias', () {
    TA.s /* */ (1);
  });
}
