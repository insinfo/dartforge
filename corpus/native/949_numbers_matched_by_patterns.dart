// vm-wrong: the VM rounds the int before it compares it with a double (UP120)
// Numbers and bools matched by relational, constant and type patterns, by the static type of the value, in every construct with patterns.
const int seven = 7;
const double half = 0.5;
const num seventh = 7.0;
const double notANumber = double.nan;

class Limits {
  static const int low = -1;
  static const double big = 9007199254740992.0;
  static const Object one = 1;
}

const ints = [
  0, 1, -1, 7, 8, 9007199254740991, 9007199254740992, 9007199254740993, //
  -9007199254740993, 9223372036854775807, -9223372036854775808,
];
const doubles = [
  0.0, -0.0, 0.5, 1.0, -1.0, 7.0, 7.5, 9007199254740992.0, 9223372036854775807.0, //
  double.nan, double.infinity, double.negativeInfinity, 5e-324,
];

String ofInt(int v) => [
  if (v case > half) 'a',
  if (v case < 0.0) 'b',
  if (v case 1.0) 'c',
  if (v case seven) 'd',
  if (v case seventh) 'e',
  if (v case > Limits.big) 'f',
  if (v case Limits.big) 'g',
  if (v case >= 9007199254740993) 'h',
  if (v case <= Limits.low) 'i',
  if (v case != notANumber) 'j',
  if (v case == -0.0) 'k',
  if (v case < double.infinity && > double.negativeInfinity) 'l',
  if (v case int _) 'm',
  if (v case double _) 'n',
  if (v case num _) 'o',
  if (v case Object _) 'p',
  if (v case Comparable<num> _) 'q',
  if (v case Comparable<String> _) 'r',
  if (v case Limits.one) 's',
  if (v case 'x' || null || true) 't',
  if (v case < 9223372036854775807.0) 'u',
  if (v case == 9223372036854775807.0) 'v',
].join();

String ofDouble(double v) => [
  if (v case > half) 'a',
  if (v case < 0) 'b',
  if (v case 1) 'c',
  if (v case seven) 'd',
  if (v case seventh) 'e',
  if (v case > 9007199254740991) 'f',
  if (v case 9007199254740993) 'g',
  if (v case <= Limits.low) 'i',
  if (v case != notANumber) 'j',
  if (v case == notANumber) 'J',
  if (v case 0) 'k',
  if (v case -0.0) 'K',
  if (v case < double.infinity && > double.negativeInfinity) 'l',
  if (v case int _) 'm',
  if (v case double _) 'n',
  if (v case num _) 'o',
  if (v case Object _) 'p',
  if (v case Limits.one) 's',
  if (v case 'x' || null || true) 't',
  if (v case >= 9223372036854775807) 'u',
  if (v case double w when w.isNegative) 'w',
].join();

String ofNum(num v) => [
  if (v case > half) 'a',
  if (v case < 0) 'b',
  if (v case 1) 'c',
  if (v case seven) 'd',
  if (v case seventh) 'e',
  if (v case > Limits.big) 'f',
  if (v case 9007199254740993) 'g',
  if (v case != notANumber) 'j',
  if (v case 0.0) 'k',
  if (v case int w when w > 1) 'm',
  if (v case double w when w > 1) 'n',
  if (v case int() && > 0) 'o',
  if (v case double _ && <= 0) 'p',
].join();

String ofT<T extends num>(T v) => [
  if (v case > half) 'a',
  if (v case < 0) 'b',
  if (v case 1) 'c',
  if (v case T _) 'd',
  if (v case int w when w > 1) 'm',
  if (v case double w && > 1) 'n$w',
].join();

String ofNullable(int? v) => [
  if (v case 1) 'c',
  if (v case null) 'z',
  if (v case != null) 'y',
  if (v case final w? when w > 1) 'a$w',
  if (v case (int() && > half)?) 'b',
  if (v case int _ && < 0) 'd',
  if (v case == 7.0) 'e',
  if (v case int _) 'm',
  if (v case num? _) 'o',
].join();

String ofObject(Object? v) => [
  if (v case 1) 'c',
  if (v case 1.0) 'C',
  if (v case null) 'z',
  if (v case int w && > 1) 'a$w',
  if (v case double _ && < half) 'b',
  if (v case num _ && >= 7) 'd',
  if (v case == 0) 'e',
  if (v case -0.0) 'f',
  if (v case bool b when b) 'g',
  if (v case true) 'G',
  if (v case 'x' || seven) 'x',
].join();

String ofDynamic(dynamic v) {
  String test(String name, bool Function() f) {
    try {
      return f() ? name : '';
    } on NoSuchMethodError {
      return '!';
    } on TypeError {
      return '?';
    }
  }

  return [
    test('a', () => switch (v) { > half => true, _ => false }),
    test('b', () => switch (v) { < 0 => true, _ => false }),
    test('c', () => switch (v) { 1 => true, _ => false }),
    test('d', () => switch (v) { >= seven => true, _ => false }),
    test('e', () => switch (v) { == 0 => true, _ => false }),
    test('f', () => switch (v) { int _ && > 1 => true, _ => false }),
    test('g', () => switch (v) { final int w when w > 1 => true, _ => false }),
    test('h', () => switch (v) { final double w when w < 1 => true, _ => false }),
  ].join();
}

String ofBool(bool v) => [
  if (v case true) 'a',
  if (v case false) 'b',
  if (v case != true) 'c',
  if (v case bool _) 'd',
  if (v case int _) 'e',
  if (v case Object w when w == true) 'f',
  if (v case < true) 'g',
].join();

// Operators of extensions and of extension types over `int`.
extension on bool {
  bool operator <(bool other) => !this && other;
}

extension type Reversed(int v) {
  bool operator >(int other) => v < other;
  bool operator <=(Object other) => other == 3;
}

extension type Shifted(int v) implements int {
  bool operator >(num other) => v + 100 > other;
}

extension type Kept(int v) implements int {}

String ofExtensionTypes(int v) {
  final a = Reversed(v), b = Shifted(v), c = Kept(v);
  return [
    if (a case > 3) 'a',
    if (a case <= 3) 'b',
    if (a case <= 4) 'c',
    if (a case == 7) 'd',
    if (a case Reversed _) 'e',
    if (b case > 50) 'f',
    if (b case < 50) 'g',
    if (b case 7) 'h',
    if (c case > 3) 'i',
    if (c case seven) 'j',
    if (c case int _) 'k',
    if (c case double _) 'l',
  ].join();
}

class Mine {
  final int v;
  Mine(this.v);
  bool operator >(int other) => v > other + 10;
  dynamic operator <(int other) => v < other;
  int get size => v;
  double get part => v / 2;
}

String statement(int v) {
  switch (v) {
    case < 0:
      return 'negative';
    case 0 || 1:
      return 'small';
    case seven:
      return 'seven';
    case > Limits.big:
      return 'big';
    case >= 8 && < 9.5:
      return 'eight';
    case int w when w.isOdd:
      return 'odd $w';
    default:
      return 'other';
  }
}

String expression(double v) => switch (v) {
  0 => 'zero',
  < half && > -0.5 => 'near',
  double.infinity => 'infinity',
  >= 7 && <= 7.5 => 'seven',
  final w when w != w => 'nan',
  < 0 => 'negative',
  _ => 'other $v',
};

String words(String v) => switch (v) {
  'a' || 'b' => 'first',
  'seven' => 'seven',
  != '' && final w when w.length > 3 => 'long',
  '' => 'empty',
  _ => 'other',
};

String inside(int a, double b) => [
  if ([a, a + 1] case [> 0, < 9]) 'a',
  if ([a, b] case [int _, > half]) 'b',
  if (<num>[a, b] case [== 7.0, _]) 'c',
  if ({'k': a} case {'k': >= 7}) 'd',
  if ({'k': b} case {'k': < 1 && final w}) 'e$w',
  if ((a, x: b) case (> 0, x: 1)) 'f',
  if ((a, x: b) case (int p, :final x) when p > x) 'g',
  if (Mine(a) case Mine(size: > 0, part: < 4)) 'h',
  if (Mine(a) case Mine(:final size) when size == 7) 'i',
  if (Mine(a) case > 5) 'j',
  if (Mine(a) case < 5) 'k',
  if ([
        for (var i = 0; i < 3; i++)
          if (i case > 0 when i != a) i,
      ]
      case [1, ...])
    'l',
].join();

// In a counted loop over a list.
int large(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v case > 9007199254740992.0) s += 1;
    if (v case 9007199254740992.0) s += 10;
    if (v case >= 9223372036854775807) s += 100;
    if (v case < 9223372036854775807.0) s += 1000;
    if (v case == 9223372036854775807.0) s += 10000;
  }
  return s;
}

void main() {
  for (final v in ints) {
    print('$v ${ofInt(v)} ${ofNum(v)} ${ofT(v)} ${ofT<num>(v)} ${ofNullable(v)} ${ofObject(v)}');
    print('  ${ofDynamic(v)} ${ofExtensionTypes(v)} ${statement(v)}');
  }
  for (final v in doubles) {
    print('$v ${ofDouble(v)} ${ofNum(v)} ${ofT(v)} ${ofT<num>(v)} ${ofObject(v)}');
    print('  ${ofDynamic(v)} ${expression(v)}');
  }
  print('${ofNullable(null)} ${ofObject(null)} ${ofDynamic(null)}');
  print('${ofDynamic('x')} ${ofDynamic(true)} ${ofDynamic(Mine(20))} ${ofDynamic(Mine(0))}');
  print('${ofObject(true)} ${ofObject('x')} ${ofBool(true)} ${ofBool(false)}');
  print(['a', 'b', 'seven', '', 'four', 'c'].map(words).join(' '));
  for (final (a, b) in [(7, 1.0), (0, 0.25), (8, -0.0), (-1, double.nan), (1, 1.0)]) {
    print(inside(a, b));
  }
  print(large([
    9007199254740991,
    9007199254740992,
    9007199254740993,
    9223372036854775807,
    -9223372036854775808,
  ]));
}
