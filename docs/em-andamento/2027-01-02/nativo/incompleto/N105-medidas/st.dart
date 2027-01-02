// @dart=3.6
import 'dart:io';
import 'st_lib.dart' as p;

final List<String> text = File.fromUri(Platform.script).readAsLinesSync();
final top = ([int x = 0]) => throw x;

class C {
  static final f = ([int x = 0]) => throw x;
  static get g => ([int x = 0]) => throw x;
  static void inside() {
    f(1);
  }
}

mixin M {
  static final f = ([int x = 0]) => throw x;
}

enum N {
  a;

  static final f = ([int x = 0]) => throw x;
}

extension E on int {
  static final f = ([int x = 0]) => throw x;
  static get g => ([int x = 0]) => throw x;
  static late final l = ([int x = 0]) => throw x;
  static final T Function<T>(T) gen = <T>(T x) => throw 1;
  static final Object call_ = Callable();
  static final Callable object = Callable();
  static void inside() {
    f(1);
  }

  void inside2() {
    f(1);
  }
}

extension type X(int i) {
  static final f = ([int x = 0]) => throw x;
  static void inside() {
    f(1);
  }
}

class Callable {
  void call(int x) => throw x;
}

void t(String name, void Function() f) {
  try {
    f();
    print('$name: nothing');
  } catch (e, s) {
    for (final line in '$s'.split('\n')) {
      final m = RegExp(r'^#\d+ +(.*) \(file:.*st.dart:(\d+):(\d+)\)$').firstMatch(line);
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

void main() {
  t('top', () {
    top(1);
  });
  t('class', () {
    C.f(1);
  });
  t('class getter', () {
    C.g(1);
  });
  t('class inside', () => C.inside());
  t('mixin', () {
    M.f(1);
  });
  t('enum', () {
    N.f(1);
  });
  t('prefix', () {
    p.f(1);
  });
  t('prefix class', () {
    p.L.f(1);
  });
  t('prefix extension', () {
    p.LE.f(1);
  });
  t('E', () {
    E.f(1);
  });
  t('E no argument', () {
    E.f();
  });
  t('E blanks', () {
    E.f /* ( */ ( /* ) */ 1 , ) ;
  });
  t('E long', () {
    E.f(1 + 2 * (3 - 1));
  });
  t('E getter', () {
    E.g(1);
  });
  t('E late', () {
    E.l(1);
  });
  t('E generic', () {
    E.gen<int>(1);
  });
  t('E callable', () {
    E.object(1);
  });
  t('E inside', () => E.inside());
  t('E inside 2', () => 1.inside2());
  t('X', () {
    X.f(1);
  });
  t('X inside', () => X.inside());
  t('E parenthesized', () {
    (E.f)(1);
  });
  t('E call', () {
    E.f.call(1);
  });
  t('E null', () {
    E.f(1)?.isEven;
  });
}
