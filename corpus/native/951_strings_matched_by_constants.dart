// Strings matched by constant patterns: the same text in another object, in one or two bytes per unit, with and without the hash read; values of every static type; loops over lists of strings.
import 'dart:convert';

const String alpha = 'alpha';
const Object beta = 'beta';
const String? maybe = 'gamma';
const String? nothing = null;
const joined = 'de' 'lta';
const built = '$alpha-$joined';

class Names {
  static const String empty = '';
  static const nul = 'a\u0000b';
}

class Weird {
  final String text;
  Weird(this.text);
  @override
  bool operator ==(Object other) {
    log.add('Weird == $other');
    return other == text;
  }

  @override
  int get hashCode => 1;
}

final log = <String>[];
List<String> shared = [];
var calls = 0;

bool shrink() {
  calls++;
  if (calls == 3) {
    shared.clear();
    shared.addAll(['alpha', 'x']);
  }
  return false;
}

// The same text as an object of its own.
String copy(String s) => String.fromCharCodes(s.codeUnits);
// From a string with units of two bytes.
String wide(String s) => '\u0100$s'.substring(1);
String buffered(String s) => (StringBuffer()..writeAll(s.split(''))).toString();
// A Latin-1 text with two bytes per unit: a chunk of UTF-8 that ends inside a
// character of three bytes is decoded in the wide form.
String unpacked(String s) {
  final out = <String>[];
  utf8.decoder.startChunkedConversion(ChunkedConversionSink.withCallback(out.addAll))
    ..add([...utf8.encode(s), 0xE2])
    ..add([0x82, 0xAC])
    ..close();
  return s.isEmpty ? s : out.first;
}
String hashed(String s) {
  final c = copy(s);
  return c.hashCode == s.hashCode ? c : '?';
}

int text(String s) {
  switch (s) {
    case alpha:
      return 1;
    case beta || maybe:
      return 2;
    case joined:
      return 3;
    case alpha || 'alphb':
      return 4;
    case Names.empty:
      return 5;
    case Names.nul:
      return 6;
    case 'a':
      return 7;
    case built:
      return 8;
    case 'é':
      return 9;
    case 'e\u0301':
      return 10;
    case '\u{1F600}':
      return 11;
    case '\uD83D':
      return 12;
    case 'Ā':
      return 13;
    case final v when v.length == 5:
      return 14;
    case nothing:
      return 15;
    default:
      return 0;
  }
}

String ofNullable(String? s) => switch (s) {
  'alpha' => 'one',
  null => 'null',
  beta => 'two',
  == '' => 'empty',
  != 'x' && final v? => 'not x: ${v.length}',
  _ => 'x',
};

String ofObject(Object? s) => switch (s) {
  'alpha' => 'one',
  beta || null => 'two',
  const <String>['a'] => 'list',
  == 'weird' => 'equal',
  String v when v == 'x' => 'x',
  _ => 'other',
};

String ofDynamic(dynamic s) => switch (s) {
  '1' => 'text',
  1 => 'number',
  == 'weird' => 'equal',
  _ => 'other',
};

String ofT<T extends Object>(T s) => switch (s) { 'alpha' => 'one', == 'beta' => 'two', _ => 'other' };

String ofNumber(int v, double w) => [
  if (v case 'alpha') 'a',
  if (w case '' || null) 'b',
  if (v case != '1') 'c',
  if (v == 1) 'd',
].join();

extension type Name(String s) {
  bool operator <(Object other) => true;
}

extension type const Kept(String s) implements String {}

const kept = Kept('alpha');

String ofName(Name n, Kept k) => [
  if (n case 'alpha') 'a',
  if (n case kept) 'b',
  if (n case < 'x') 'c',
  if (k case 'alpha') 'd',
  if (k case == kept) 'e',
  if (k case != 'beta') 'f',
].join();

int loop(List<String> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    switch (xs[i]) {
      case 'alpha':
        s += 1;
      case 'beta' || 'gamma':
        s += 10;
        continue;
      case final v when v == 'x' || v != 'delta' && i > 6:
        s += 100;
      default:
        s += 1000;
    }
    final v = xs[i];
    if (v == 'alpha') s += 10000;
    if (v case 'x' || joined) s += 100000;
    s += switch (v) { alpha => 1000000, final w when w == xs[0] => 2000000, _ => 0 };
  }
  return s;
}

int callInGuard(List<String> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    switch (xs[i]) {
      case 'alpha' when shrink():
        s += 1;
      case 'x':
        s += 10;
    }
    s += xs[i].length;
  }
  return s;
}

int callInEquality(List<Object> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (xs[i] case == 'alpha') s += 1;
    switch (xs[i]) {
      case 'alpha':
        s += 10;
    }
  }
  return s;
}

int writes(List<String> xs) {
  var s = 0, last = '';
  for (var i = 0; i < xs.length; i++) {
    switch (last) {
      case '' when i > 0:
        s += 1;
      case 'alpha':
        s += 10;
      case 'beta' when (last = 'alpha') == xs[i]:
        s += 100;
      case 'alpha' || 'beta':
        s += 1000;
    }
    if (last != 'alpha') last = xs[i];
  }
  return s;
}

int labels(List<String> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    switch (xs[i]) {
      case 'alpha':
        s += 1;
        continue rest;
      second:
      case 'beta':
        s += 10;
        break;
      case 'gamma':
        s += 100;
        continue second;
      rest:
      default:
        s += 1000;
    }
  }
  return s;
}

// Equal and different strings of every length, in one and in two bytes per
// unit, with a difference in each position.
String lengths() {
  var equal = 0, different = 0, wrong = 0;
  void check(String a, String b, bool same) {
    final ok = (a == b) == same && (b == a) == same && (a != b) != same && (a.hashCode == b.hashCode || !same);
    ok && (a == b) == same ? (same ? equal++ : different++) : wrong++;
  }

  for (final unit in [0x61, 0xFF, 0x100, 0xD800]) {
    List<String> forms(List<int> units) {
      final s = String.fromCharCodes(units);
      return [s, String.fromCharCodes(units), if (unit < 0x100) ...[unpacked(s), unpacked(s)]];
    }

    for (var n = 0; n < 20; n++) {
      final units = List.filled(n, unit);
      for (final a in forms(units)) {
        for (final b in forms(units)) {
          check(a, b, true);
        }
        check(a, '$a${String.fromCharCode(unit)}', false);
      }
      for (var i = 0; i < n; i++) {
        for (final (k, a) in forms(units).indexed) {
          check(a, forms([...units]..[i] = unit ^ 1)[k], false);
          check(a, forms([...units]..[i] = unit ^ 1)[k ^ (unit < 0x100 ? 2 : 1)], false);
        }
      }
    }
  }
  return '$equal $different $wrong';
}

void main() {
  print(lengths());
  const texts = [
    'alpha', 'beta', 'gamma', 'delta', 'alphb', '', 'a\u0000b', 'a', 'alpha-delta', 'é', //
    'e\u0301', '\u{1F600}', '\uD83D', '\uDE00', 'Ā', 'ALPHA', 'alph', 'alphabet', 'a\u0000c', 'ā',
  ];
  for (final t in texts) {
    final all = [t, copy(t), wide(t), buffered(t), hashed(t), if (t.codeUnits.every((u) => u < 0x100)) unpacked(t)];
    print('${t.codeUnits} ${all.map(text).toList()} ${all.map(ofNullable).toSet()} ${all.map(ofObject).toSet()} ${all.map(ofDynamic).toSet()} ${all.map(ofT).toSet()}');
  }
  print([ofNullable(null), ofNullable(copy('x')), ofObject(null), ofObject(['a']), ofObject(const ['a']), ofObject(copy('x'))]);
  print([ofDynamic(copy('1')), ofDynamic(1), ofDynamic(1.0), ofDynamic(null), ofT(1), ofT(1.5), ofT(true)]);
  print([ofObject(Weird('weird')), ofDynamic(Weird('weird')), ofObject(Weird('alpha')), ofT(Weird('alpha')), ofT(Weird('beta'))]);
  print(log);
  print([ofNumber(1, 2.5), ofName(Name(copy('alpha')), Kept(wide('alpha'))), ofName(Name('beta'), Kept('beta'))]);
  final words = [for (var i = 0; i < 12; i++) copy(texts[i * 5 % 4]), 'x', wide('alpha'), wide('delta'), hashed('x')];
  print([loop(words), loop(List.unmodifiable(words)), loop(const ['x', 'alpha']), loop([]), writes(words), labels(words)]);
  shared = [...words, ...words];
  try {
    print(callInGuard(shared));
  } on RangeError {
    print('RangeError');
  }
  print('$calls $shared');
  log.clear();
  print(callInEquality([copy('alpha'), 1, Weird('alpha'), 2.5, wide('alpha')]));
  print(log);
}
