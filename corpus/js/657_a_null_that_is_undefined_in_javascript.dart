// ddc-wrong: dartdevc 3.6.2 has two keys for null in an identity map or set, null and undefined; the VM and dart2js are right.
// A null that is undefined in JavaScript, from every origin that makes one (a hole of
// a list that grew, a group that did not match, a function without a return), in
// every operation that tells a null from another value. Prints only what differs.
import 'dart:async';
import 'dart:collection';
import 'dart:convert';

dynamic noReturn() {
  top;
}

dynamic bare() {
  return;
}

dynamic branch(bool b) {
  if (b) return 1;
}

int? nullableBranch(bool b) {
  if (b) return 1;
}

Future<dynamic> noReturnAsync() async {
  top;
}

Future<dynamic> bareAsync() async {
  return;
}

Stream<dynamic> gen() async* {
  yield noReturn();
}

Iterable<dynamic> syncGen() sync* {
  yield noReturn();
}

int? opt([int? x]) => x;
int? named({int? x}) => x;
int? top;
int? late0() {
  late int? x;
  x = (<int?>[]..length = 1)[0];
  return x;
}

class C {
  int? f;
  late int? l = (<int?>[]..length = 1)[0];
  static int? st;
  m() {
    f;
  }

  void v() {}
  dynamic last = 5;
  set s(int x) {
    last = v2();
  }

  dynamic v2() {
    x;
  }

  int x = 1;
}

class N {
  dynamic noSuchMethod(Invocation i) {
    i;
  }
}

const cm = <Object?, String>{null: 'const', 1: 'one'};
const ci = <int?, String>{null: 'const', 1: 'one'};
T id<T>(T x) => x;
bool eq<T>(T a, T b) => a == b;
bool same<T>(T a, T b) => identical(a, b);
String sw(Object? v) {
  switch (v) {
    case null:
      return 'null';
    case 1:
      return 'one';
    default:
      return 'default';
  }
}

String swe(Object? v) =>
    switch (v) { null => 'null', int _ => 'int', _ => 'other' };
String swi(int? v) {
  switch (v) {
    case 1:
      return 'one';
    case null:
      return 'null';
    default:
      return 'default';
  }
}

String keyed<T>(T v, T n) {
  final m = <T, int>{n: 1};
  final r = StringBuffer();
  r.write('${m[v]} ${m.containsKey(v)} ');
  m[v] = 2;
  r.write('${m.length} ${m[n]} ');
  final s = <T>{n, v};
  r.write('${s.length} ${s.contains(v)} ${[n].contains(v)} ${[n].indexOf(v)} ${[
    v
  ].indexOf(n)} ${[v, n].toSet().length} ');
  final h = HashMap<T, int>()..[n] = 1;
  r.write('${h[v]} ');
  final li = Map<T, int>.identity()..[n] = 1;
  r.write('${li[v]} ');
  final sp = <String, T>{'a': v};
  r.write(
      '${sp.containsValue(n)} ${sp['a'] == null} ${sp.putIfAbsent('a', () => throw 'absent') == null} ');
  r.write(
      '${eq<T>(v, n)} ${same<T>(v, n)} ${m.keys.map((x) => '$x').join(',')}');
  return '$r';
}

void uses(String name, Object? v) {
  dynamic d = v;
  Object? n = null;
  final a = <Object?>[
    '$v',
    v.toString(),
    v == null,
    null == v,
    v == n,
    v != n,
    identical(v, null),
    identical(v, n),
    identical(n, v),
    v is Null,
    v is Object,
    v is int?,
    v is int,
    v ?? 'other',
    v.hashCode == null.hashCode,
    v.runtimeType,
    d == null,
    d == n,
    d.hashCode == null.hashCode,
    d?.foo,
    sw(v),
    swe(v),
    cm[v],
    (v,) == (null,),
    (v, 1).hashCode == (null, 1).hashCode,
    (a: v).toString(),
    Object.hash(v, 1) == Object.hash(null, 1),
    Object.hashAll([v]) == Object.hashAll([null]),
    [v].whereType<int>().length,
    [v].whereType<Null>().length,
    [v].whereType<Object>().length,
    [v].toSet().contains(null),
    <Object?>{v, null}.length,
    [v].toString(),
    {1: v}.toString(),
    jsonEncode([v]),
    jsonEncode({'a': v}),
    '${[v]..sort((a, b) => 0)}',
    StringBuffer(v ?? 'x').toString(),
    [v].join('-'),
    [v, null].toSet().length,
    if (v case null) 'case' else 'no case',
    if (v case var x?) 'q $x' else 'no q',
    if ([v] case [null]) 'list' else 'no list',
    if ({'a': v} case {'a': null}) 'map' else 'no map',
    identityHashCode(v) == identityHashCode(null),
    v as int?,
    id<Object?>(v) == null,
    [1, v, 2].indexOf(null),
    [v].contains(null),
    ListQueue.of([v]).contains(null),
  ];
  for (var i = 0; i < a.length; i++)
    if ('${a[i]}' != '${expected[i]}')
      print('$name use $i: ${a[i]} for ${expected[i]}');
  try {
    v!;
    print('$name !: passes');
  } on TypeError {}
  try {
    v as Object;
    print('$name as Object: passes');
  } on TypeError {}
}

List<Object?> expected = [];
void main() async {
  expected = [
    'null',
    'null',
    true,
    true,
    true,
    false,
    true,
    true,
    true,
    true,
    false,
    true,
    false,
    'other',
    true,
    Null,
    true,
    true,
    true,
    null,
    'null',
    'null',
    'const',
    true,
    true,
    '(a: null)',
    true,
    true,
    0,
    1,
    0,
    true,
    1,
    '[null]',
    '{1: null}',
    '[null]',
    '{"a":null}',
    '[null]',
    'x',
    'null',
    1,
    'case',
    'no q',
    'list',
    'map',
    true,
    null,
    true,
    1,
    true,
    true
  ];
  uses('null', null);
  try {
    final int? v = (<int?>[1]..length = 3)[1];
    uses('grown', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('grown keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('grown direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('grown swi');
    if (ci[v] != 'const') print('grown const map: ${ci[v]}');
  } catch (e) {
    print('grown throws ${e.runtimeType}');
  }
  try {
    final String? v = (<String?>[]..length = 1)[0];
    uses('grown String', v);
    final k = keyed<String?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('grown String keyed: $k');
    final String? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('grown String direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('grown String throws ${e.runtimeType}');
  }
  try {
    final bool? v = (<bool?>[]..length = 1)[0];
    uses('grown bool', v);
    final k = keyed<bool?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('grown bool keyed: $k');
    final bool? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('grown bool direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('grown bool throws ${e.runtimeType}');
  }
  try {
    final double? v = (<double?>[]..length = 2)[1];
    uses('grown double', v);
    final k = keyed<double?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('grown double keyed: $k');
    final double? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('grown double direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('grown double throws ${e.runtimeType}');
  }
  try {
    final Object? v = (<Object?>[]..length = 2)[1];
    uses('grown Object', v);
    final k = keyed<Object?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('grown Object keyed: $k');
    final Object? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('grown Object direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('grown Object throws ${e.runtimeType}');
  }
  try {
    final int? v = (<int?>[]..length = 3).first;
    uses('first', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('first keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('first direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('first swi');
    if (ci[v] != 'const') print('first const map: ${ci[v]}');
  } catch (e) {
    print('first throws ${e.runtimeType}');
  }
  try {
    final int? v = (<int?>[]..length = 3).last;
    uses('last', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('last keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('last direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('last swi');
    if (ci[v] != 'const') print('last const map: ${ci[v]}');
  } catch (e) {
    print('last throws ${e.runtimeType}');
  }
  try {
    final int? v = (<int?>[]..length = 3).removeLast();
    uses('removeLast', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('removeLast keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('removeLast direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('removeLast swi');
    if (ci[v] != 'const') print('removeLast const map: ${ci[v]}');
  } catch (e) {
    print('removeLast throws ${e.runtimeType}');
  }
  try {
    final int? v = (<int?>[]..length = 3).removeAt(1);
    uses('removeAt', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('removeAt keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('removeAt direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('removeAt swi');
    if (ci[v] != 'const') print('removeAt const map: ${ci[v]}');
  } catch (e) {
    print('removeAt throws ${e.runtimeType}');
  }
  try {
    final int? v = (<int?>[]..length = 3).sublist(1)[0];
    uses('sublist', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('sublist keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('sublist direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('sublist swi');
    if (ci[v] != 'const') print('sublist const map: ${ci[v]}');
  } catch (e) {
    print('sublist throws ${e.runtimeType}');
  }
  try {
    final int? v = (<int?>[]..length = 3).toList()[1];
    uses('toList', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('toList keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('toList direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('toList swi');
    if (ci[v] != 'const') print('toList const map: ${ci[v]}');
  } catch (e) {
    print('toList throws ${e.runtimeType}');
  }
  try {
    final int? v = (<int?>[]..length = 3).map((x) => x).toList()[1];
    uses('map', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('map keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('map direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('map swi');
    if (ci[v] != 'const') print('map const map: ${ci[v]}');
  } catch (e) {
    print('map throws ${e.runtimeType}');
  }
  try {
    final int? v = (() {
      int? r = 7;
      for (final x in <int?>[]..length = 1) r = x;
      return r;
    })();
    uses('forin', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('forin keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('forin direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('forin swi');
    if (ci[v] != 'const') print('forin const map: ${ci[v]}');
  } catch (e) {
    print('forin throws ${e.runtimeType}');
  }
  try {
    final int? v = [...(<int?>[]..length = 1)][0];
    uses('spread', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('spread keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('spread direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('spread swi');
    if (ci[v] != 'const') print('spread const map: ${ci[v]}');
  } catch (e) {
    print('spread throws ${e.runtimeType}');
  }
  try {
    final int? v = List.of(<int?>[]..length = 1)[0];
    uses('List.of', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('List.of keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('List.of direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('List.of swi');
    if (ci[v] != 'const') print('List.of const map: ${ci[v]}');
  } catch (e) {
    print('List.of throws ${e.runtimeType}');
  }
  try {
    final int? v = (<int?>[]..length = 3).elementAt(1);
    uses('elementAt', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('elementAt keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('elementAt direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('elementAt swi');
    if (ci[v] != 'const') print('elementAt const map: ${ci[v]}');
  } catch (e) {
    print('elementAt throws ${e.runtimeType}');
  }
  try {
    final int? v = ((<int?>[]..length = 3).iterator..moveNext()).current;
    uses('iterator', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('iterator keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('iterator direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('iterator swi');
    if (ci[v] != 'const') print('iterator const map: ${ci[v]}');
  } catch (e) {
    print('iterator throws ${e.runtimeType}');
  }
  try {
    final int? v = List<int?>.unmodifiable(<int?>[]..length = 1)[0];
    uses('unmodifiable', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('unmodifiable keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('unmodifiable direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('unmodifiable swi');
    if (ci[v] != 'const') print('unmodifiable const map: ${ci[v]}');
  } catch (e) {
    print('unmodifiable throws ${e.runtimeType}');
  }
  try {
    final int? v = (<int?>[1]
      ..insertAll(0, [2, 3])
      ..length = 5)[4];
    uses('insertAll', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('insertAll keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('insertAll direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('insertAll swi');
    if (ci[v] != 'const') print('insertAll const map: ${ci[v]}');
  } catch (e) {
    print('insertAll throws ${e.runtimeType}');
  }
  try {
    final int? v = List<int?>.filled(2, null)[1];
    uses('filled', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('filled keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('filled direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('filled swi');
    if (ci[v] != 'const') print('filled const map: ${ci[v]}');
  } catch (e) {
    print('filled throws ${e.runtimeType}');
  }
  try {
    final int? v = List<int?>.filled(200, null)[100];
    uses('filled big', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('filled big keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('filled big direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('filled big swi');
    if (ci[v] != 'const') print('filled big const map: ${ci[v]}');
  } catch (e) {
    print('filled big throws ${e.runtimeType}');
  }
  try {
    final int? v = List<int?>.filled(2, null, growable: true)[1];
    uses('filled grow', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('filled grow keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('filled grow direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('filled grow swi');
    if (ci[v] != 'const') print('filled grow const map: ${ci[v]}');
  } catch (e) {
    print('filled grow throws ${e.runtimeType}');
  }
  try {
    final String? v = RegExp("(a)|(b)").firstMatch("b")!.group(1);
    uses('regexp', v);
    final k = keyed<String?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('regexp keyed: $k');
    final String? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('regexp direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('regexp throws ${e.runtimeType}');
  }
  try {
    final String? v = RegExp("(a)|(b)").firstMatch("b")![1];
    uses('regexp []', v);
    final k = keyed<String?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('regexp [] keyed: $k');
    final String? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('regexp [] direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('regexp [] throws ${e.runtimeType}');
  }
  try {
    final String? v = RegExp("(a)|(b)").firstMatch("b")!.groups([1, 2])[0];
    uses('regexp groups', v);
    final k = keyed<String?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('regexp groups keyed: $k');
    final String? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('regexp groups direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('regexp groups throws ${e.runtimeType}');
  }
  try {
    final String? v = RegExp("(?<x>a)|(b)").firstMatch("b")!.namedGroup("x");
    uses('regexp named', v);
    final k = keyed<String?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('regexp named keyed: $k');
    final String? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('regexp named direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('regexp named throws ${e.runtimeType}');
  }
  try {
    final int? v = Expando<int>()[Object()];
    uses('expando', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('expando keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('expando direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('expando swi');
    if (ci[v] != 'const') print('expando const map: ${ci[v]}');
  } catch (e) {
    print('expando throws ${e.runtimeType}');
  }
  try {
    final int? v = <int, int>{}[1];
    uses('map miss', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('map miss keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('map miss direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('map miss swi');
    if (ci[v] != 'const') print('map miss const map: ${ci[v]}');
  } catch (e) {
    print('map miss throws ${e.runtimeType}');
  }
  try {
    final String? v = <String, String>{}["a"];
    uses('map miss String', v);
    final k = keyed<String?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('map miss String keyed: $k');
    final String? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('map miss String direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('map miss String throws ${e.runtimeType}');
  }
  try {
    final Object? v = <Object, Object>{}["toString"];
    uses('map miss toString', v);
    final k = keyed<Object?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('map miss toString keyed: $k');
    final Object? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('map miss toString direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('map miss toString throws ${e.runtimeType}');
  }
  try {
    final int? v = <Object, int>{}[Object()];
    uses('map miss linked', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('map miss linked keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('map miss linked direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('map miss linked swi');
    if (ci[v] != 'const') print('map miss linked const map: ${ci[v]}');
  } catch (e) {
    print('map miss linked throws ${e.runtimeType}');
  }
  try {
    final int? v = Map<Object, int>.identity()[1];
    uses('identity miss', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('identity miss keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('identity miss direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('identity miss swi');
    if (ci[v] != 'const') print('identity miss const map: ${ci[v]}');
  } catch (e) {
    print('identity miss throws ${e.runtimeType}');
  }
  try {
    final int? v = <int, int?>{1: (<int?>[]..length = 1)[0]}[1];
    uses('hole in map', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('hole in map keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('hole in map direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('hole in map swi');
    if (ci[v] != 'const') print('hole in map const map: ${ci[v]}');
  } catch (e) {
    print('hole in map throws ${e.runtimeType}');
  }
  try {
    final int? v = (<int, int?>{1: (<int?>[]..length = 1)[0]}).values.first;
    uses('map value', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('map value keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('map value direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('map value swi');
    if (ci[v] != 'const') print('map value const map: ${ci[v]}');
  } catch (e) {
    print('map value throws ${e.runtimeType}');
  }
  try {
    final int? v = <int, int>{}.remove(1);
    uses('remove miss', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('remove miss keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('remove miss direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('remove miss swi');
    if (ci[v] != 'const') print('remove miss const map: ${ci[v]}');
  } catch (e) {
    print('remove miss throws ${e.runtimeType}');
  }
  try {
    final int? v = <int, int?>{1: (<int?>[]..length = 1)[0]}.remove(1);
    uses('remove hole', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('remove hole keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('remove hole direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('remove hole swi');
    if (ci[v] != 'const') print('remove hole const map: ${ci[v]}');
  } catch (e) {
    print('remove hole throws ${e.runtimeType}');
  }
  try {
    final int? v = SplayTreeMap<int, int>()[1];
    uses('splay', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('splay keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('splay direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('splay swi');
    if (ci[v] != 'const') print('splay const map: ${ci[v]}');
  } catch (e) {
    print('splay throws ${e.runtimeType}');
  }
  try {
    final int? v = HashMap<int, int>()[1];
    uses('hashmap', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('hashmap keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('hashmap direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('hashmap swi');
    if (ci[v] != 'const') print('hashmap const map: ${ci[v]}');
  } catch (e) {
    print('hashmap throws ${e.runtimeType}');
  }
  try {
    final dynamic v = (() {
      print;
    })();
    uses('no return', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('no return keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('no return direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('no return throws ${e.runtimeType}');
  }
  try {
    final dynamic v = noReturn();
    uses('no return named', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('no return named keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('no return named direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('no return named throws ${e.runtimeType}');
  }
  try {
    final dynamic v = bare();
    uses('bare return', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('bare return keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('bare return direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('bare return throws ${e.runtimeType}');
  }
  try {
    final dynamic v = branch(false);
    uses('no return branch', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('no return branch keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('no return branch direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('no return branch throws ${e.runtimeType}');
  }
  try {
    final int? v = nullableBranch(false);
    uses('nullable branch', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('nullable branch keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('nullable branch direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('nullable branch swi');
    if (ci[v] != 'const') print('nullable branch const map: ${ci[v]}');
  } catch (e) {
    print('nullable branch throws ${e.runtimeType}');
  }
  try {
    final dynamic v = C().m();
    uses('method', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('method keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('method direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('method throws ${e.runtimeType}');
  }
  try {
    final dynamic v = (C().v as dynamic Function())();
    uses('void as dynamic', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('void as dynamic keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('void as dynamic direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('void as dynamic throws ${e.runtimeType}');
  }
  try {
    final dynamic v = (C() as dynamic).v();
    uses('dynamic call', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('dynamic call keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('dynamic call direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('dynamic call throws ${e.runtimeType}');
  }
  try {
    final dynamic v = (C()..s = 1).last;
    uses('setter value', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('setter value keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('setter value direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('setter value throws ${e.runtimeType}');
  }
  try {
    final int? v = C().f;
    uses('field', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('field keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('field direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('field swi');
    if (ci[v] != 'const') print('field const map: ${ci[v]}');
  } catch (e) {
    print('field throws ${e.runtimeType}');
  }
  try {
    final int? v = C().l;
    uses('late lazily', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('late lazily keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('late lazily direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('late lazily swi');
    if (ci[v] != 'const') print('late lazily const map: ${ci[v]}');
  } catch (e) {
    print('late lazily throws ${e.runtimeType}');
  }
  try {
    final int? v = C.st;
    uses('static', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('static keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('static direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('static swi');
    if (ci[v] != 'const') print('static const map: ${ci[v]}');
  } catch (e) {
    print('static throws ${e.runtimeType}');
  }
  try {
    final int? v = opt();
    uses('optional', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('optional keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('optional direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('optional swi');
    if (ci[v] != 'const') print('optional const map: ${ci[v]}');
  } catch (e) {
    print('optional throws ${e.runtimeType}');
  }
  try {
    final int? v = named();
    uses('named', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('named keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('named direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('named swi');
    if (ci[v] != 'const') print('named const map: ${ci[v]}');
  } catch (e) {
    print('named throws ${e.runtimeType}');
  }
  try {
    final int? v = Function.apply(opt, []);
    uses('tearoff', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('tearoff keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('tearoff direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('tearoff swi');
    if (ci[v] != 'const') print('tearoff const map: ${ci[v]}');
  } catch (e) {
    print('tearoff throws ${e.runtimeType}');
  }
  try {
    final int? v = (() {
      int? x;
      return x;
    })();
    uses('local', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('local keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('local direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('local swi');
    if (ci[v] != 'const') print('local const map: ${ci[v]}');
  } catch (e) {
    print('local throws ${e.runtimeType}');
  }
  try {
    final int? v = top;
    uses('top', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('top keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('top direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('top swi');
    if (ci[v] != 'const') print('top const map: ${ci[v]}');
  } catch (e) {
    print('top throws ${e.runtimeType}');
  }
  try {
    final dynamic v = jsonDecode("[null]")[0];
    uses('json', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('json keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('json direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('json throws ${e.runtimeType}');
  }
  try {
    final dynamic v = jsonDecode("{}")["a"];
    uses('json miss', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('json miss keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('json miss direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('json miss throws ${e.runtimeType}');
  }
  try {
    final dynamic v = jsonDecode("{}")["toString"];
    uses('json proto', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('json proto keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('json proto direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('json proto throws ${e.runtimeType}');
  }
  try {
    final String? v = Uri.parse("http://a/?b=1").queryParameters["c"];
    uses('env', v);
    final k = keyed<String?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('env keyed: $k');
    final String? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('env direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('env throws ${e.runtimeType}');
  }
  try {
    final dynamic v = (N() as dynamic).foo;
    uses('invocation', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('invocation keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('invocation direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('invocation throws ${e.runtimeType}');
  }
  try {
    final dynamic v = (N() as dynamic).foo(1);
    uses('nsm call', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('nsm call keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('nsm call direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('nsm call throws ${e.runtimeType}');
  }
  try {
    final int? v = (((<int?>[]..length = 1)[0]),).$1;
    uses('record', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('record keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('record direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('record swi');
    if (ci[v] != 'const') print('record const map: ${ci[v]}');
  } catch (e) {
    print('record throws ${e.runtimeType}');
  }
  try {
    final int? v = (Queue<int?>()..add((<int?>[]..length = 1)[0])).first;
    uses('queue', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('queue keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('queue direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('queue swi');
    if (ci[v] != 'const') print('queue const map: ${ci[v]}');
  } catch (e) {
    print('queue throws ${e.runtimeType}');
  }
  try {
    final int? v = <int?>[].firstOrNull;
    uses('typed first', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('typed first keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('typed first direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('typed first swi');
    if (ci[v] != 'const') print('typed first const map: ${ci[v]}');
  } catch (e) {
    print('typed first throws ${e.runtimeType}');
  }
  try {
    final int? v = <int?>{1}.lookup(2);
    uses('lookup', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('lookup keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('lookup direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('lookup swi');
    if (ci[v] != 'const') print('lookup const map: ${ci[v]}');
  } catch (e) {
    print('lookup throws ${e.runtimeType}');
  }
  try {
    final int? v = <int?>{null}.lookup((<int?>[]..length = 1)[0]);
    uses('lookup hole', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('lookup hole keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('lookup hole direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('lookup hole swi');
    if (ci[v] != 'const') print('lookup hole const map: ${ci[v]}');
  } catch (e) {
    print('lookup hole throws ${e.runtimeType}');
  }
  try {
    final dynamic v = Zone.current["x"];
    uses('zone', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('zone keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('zone direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('zone throws ${e.runtimeType}');
  }
  try {
    final int? v = int.tryParse("x");
    uses('tryParse', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('tryParse keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('tryParse direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('tryParse swi');
    if (ci[v] != 'const') print('tryParse const map: ${ci[v]}');
  } catch (e) {
    print('tryParse throws ${e.runtimeType}');
  }
  try {
    final double? v = double.tryParse("x");
    uses('tryParse d', v);
    final k = keyed<double?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('tryParse d keyed: $k');
    final double? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('tryParse d direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('tryParse d throws ${e.runtimeType}');
  }
  try {
    final int? v = late0();
    uses('late set', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('late set keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('late set direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('late set swi');
    if (ci[v] != 'const') print('late set const map: ${ci[v]}');
  } catch (e) {
    print('late set throws ${e.runtimeType}');
  }
  try {
    final dynamic v = await noReturnAsync();
    uses('async no return', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('async no return keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('async no return direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('async no return throws ${e.runtimeType}');
  }
  try {
    final dynamic v = await bareAsync();
    uses('async bare', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('async bare keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('async bare direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('async bare throws ${e.runtimeType}');
  }
  try {
    final int? v = await Future<int?>.value();
    uses('Future.value', v);
    final k = keyed<int?>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('Future.value keyed: $k');
    final int? z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('Future.value direct: ${v == z} ${identical(v, z)} ${z == v}');
    if (swi(v) != 'null') print('Future.value swi');
    if (ci[v] != 'const') print('Future.value const map: ${ci[v]}');
  } catch (e) {
    print('Future.value throws ${e.runtimeType}');
  }
  try {
    final dynamic v = await (Completer<dynamic>()..complete()).future;
    uses('completer', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('completer keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('completer direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('completer throws ${e.runtimeType}');
  }
  try {
    final dynamic v =
        await ((Completer<void>()..complete()).future as Future<dynamic>);
    uses('completer void', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('completer void keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('completer void direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('completer void throws ${e.runtimeType}');
  }
  try {
    final dynamic v = (await Future.wait([noReturnAsync()]))[0];
    uses('wait', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('wait keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('wait direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('wait throws ${e.runtimeType}');
  }
  try {
    final dynamic v = await Future.value(1).then((x) {
      x;
    });
    uses('then', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('then keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('then direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('then throws ${e.runtimeType}');
  }
  try {
    final dynamic v = await gen().first;
    uses('stream', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('stream keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('stream direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('stream throws ${e.runtimeType}');
  }
  try {
    final dynamic v = syncGen().first;
    uses('sync*', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('sync* keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('sync* direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('sync* throws ${e.runtimeType}');
  }
  try {
    final dynamic v = await Future.delayed(Duration.zero);
    uses('delayed', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('delayed keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('delayed direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('delayed throws ${e.runtimeType}');
  }
  try {
    final dynamic v = await Future.sync(() {});
    uses('sync', v);
    final k = keyed<dynamic>(v, null);
    if (k != '1 true 1 2 1 true true 0 0 1 1 1 true true true true true null')
      print('sync keyed: $k');
    final dynamic z = null;
    if (!(v == z) || !identical(v, z) || !(z == v))
      print('sync direct: ${v == z} ${identical(v, z)} ${z == v}');
  } catch (e) {
    print('sync throws ${e.runtimeType}');
  }
  print('done');
}
