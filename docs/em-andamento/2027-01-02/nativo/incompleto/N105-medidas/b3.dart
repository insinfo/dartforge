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

typedef F = void Function([int x]);

class K {
  final List<dynamic> l = ['a'];
  final Map<dynamic, dynamic> m = {'a': 1};
  dynamic d = ['a'];
  K();
  K.named();
  List<dynamic> mk() => l;
  static List<dynamic> smk() => ['a'];
  static List<dynamic> sl = ['a'];
  dynamic operator [](int i) => l;
}

class KL extends Iterable<dynamic> {
  KL();
  KL.named();
  factory KL.made() => KL();
  Iterator<dynamic> get iterator => ['a'].iterator;
}

List<dynamic> tmk() => ['a'];
List<dynamic> get tg => ['a'];
final List<dynamic> tl = ['a'];

Future<void> main() async {
  final k = K();
  final T Function<T>(T) gen = <T>(T x) => throw 1;
  final gl = [<T>(T x) => throw 1];
  final K? nk = k;
  dynamic o = 'a';
  dynamic d = ['a'];
  List<dynamic> l = ['a'];
  List<dynamic>? nl = l;
  t('paren generic', () {
    (gen) /* */ <int> /* */ (1);
  });
  t('index generic', () {
    gl /* */ [0] /* */ <int> /* */ (1);
  });
  t('spread local', () {
    <int>[... /* */ l];
  });
  t('spread null aware', () {
    <int>[...? /* */ nl];
  });
  t('spread bang', () {
    <int>[... /* */ nl!];
  });
  t('spread field', () {
    <int>[...k.l];
  });
  t('spread method', () {
    <int>[...k.mk()];
  });
  t('spread static', () {
    <int>[...K.smk()];
  });
  t('spread static field', () {
    <int>[...K.sl];
  });
  t('spread top', () {
    <int>[...tmk()];
  });
  t('spread getter', () {
    <int>[...tg];
  });
  t('spread variable', () {
    <int>[...tl];
  });
  t('spread literal', () {
    <int>[...<dynamic>['a']];
  });
  t('spread const literal', () {
    <int>[...const <dynamic>['a']];
  });
  t('spread set literal', () {
    <int>[...<dynamic>{'a'}];
  });
  t('spread map literal', () {
    <int, int>{...<dynamic, dynamic>{'a': 1}};
  });
  t('spread creation', () {
    <int>[...KL()];
  });
  t('spread new', () {
    <int>[...new KL()];
  });
  t('spread named', () {
    <int>[...KL.named()];
  });
  t('spread factory', () {
    <int>[...KL.made()];
  });
  t('spread as', () {
    <int>[...d as List<dynamic>];
  });
  t('spread conditional', () {
    <int>[...o == 1 ? l : tl];
  });
  t('spread if null', () {
    <int>[...nl ?? l];
  });
  t('spread null aware field', () {
    <int>[...?nk?.l];
  });
  t('spread parenthesized', () {
    <int>[...(l)];
  });
  t('spread index', () {
    <int>[...k[0]];
  });
  t('spread dynamic field', () {
    <int>[...k.d];
  });
  t('spread plus', () {
    <int>[...l + l];
  });
  t('spread cascade', () {
    <int>[...l..length];
  });
  t('spread assign', () {
    <int>[...l = ['a']];
  });
  t('spread map field', () {
    <int, int>{...k.m};
  });
  t('spread map value', () {
    <String, String>{...k.m};
  });
  t('spread in if', () {
    <int>[if (o == 'a') ...l];
  });
  t('spread set', () {
    <int>{1, ...l};
  });
  t('spread const set', () {
    <int>{...l, 1};
  });
  t('for existing local', () {
    int x = 0;
    for (x in /* */ l) {}
  });
  t('for existing field', () {
    for (gx in k.l) {}
  });
  t('for existing method', () {
    for (gx in k.mk()) {}
  });
  t('for existing creation', () {
    for (gx in KL.named()) {}
  });
  t('for existing dynamic', () {
    for (gx in k.d) {}
  });
  t('for existing element', () {
    [for (gx in l) gx];
  });
  t('for declared', () {
    for (int x in k.l) {}
  });
  t('for declared element', () {
    [for (int x in k.l) x];
  });
  t('for declared map', () {
    ({for (int x in k.l) x: 1});
  });
  t('for declared nested', () {
    [if (o == 'a') for (int x in k.l) x];
  });
  await ta('await for', () async {
    await for (int x in Stream<dynamic>.value('a')) {}
  });
  await ta('await for existing', () async {
    await for (gx in Stream<dynamic>.value('a')) {}
  });
  await ta('await for element', () async {
    [await for (int x in Stream<dynamic>.value('a')) x];
  });
  await ta('await for source', () async {
    await for (int x in o) {}
  });
}

int gx = 0;

