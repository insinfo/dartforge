// vm-wrong: the VM rounds the int before it compares it with a double (UP120)
// An int and a double are equal when the double is integral and has the same
// numerical value, and the order follows the numerical values too: an int that
// has no equal double is not rounded first (documentation of num).
import 'dart:typed_data';

const ints = [0, 1, -1, 9007199254740991, 9007199254740992, 9007199254740993, -9007199254740992, -9007199254740993, 4611686018427387903, 4611686018427387904, 4611686018427387905, 9223372036854774784, 9223372036854775806, 9223372036854775807, -9223372036854775807, -9223372036854775808];
const doubles = [0.0, -0.0, 1.0, 1.5, -0.5, 9007199254740991.0, 9007199254740992.0, 9007199254740994.0, -9007199254740992.0, 4611686018427387904.0, 9223372036854774784.0, 9223372036854775808.0, 9223372036854777856.0, -9223372036854775808.0, -9223372036854777856.0, 5e-324, 1.7976931348623157e308, double.infinity, double.negativeInfinity, double.nan];

@pragma('vm:never-inline')
String scalars(int i, double d) => _bits([i == d, d == i, i != d, i < d, d < i, i <= d, d <= i, i > d, d > i, i >= d, d >= i]);
@pragma('vm:never-inline')
String boxed(num i, num d) => _bits([i == d, d == i, i != d, i < d, d < i, i <= d, d <= i, i > d, d > i, i >= d, d >= i]);
@pragma('vm:never-inline')
String dynamics(dynamic i, dynamic d) => _bits([i == d, d == i, i != d, i < d, d < i, i <= d, d <= i, i > d, d > i, i >= d, d >= i]);
@pragma('vm:never-inline')
String halfInt(int i, num d) => _bits([i == d, d == i, i != d, i < d, d < i, i <= d, d <= i, i > d, d > i, i >= d, d >= i]);
@pragma('vm:never-inline')
String halfDouble(num i, double d) => _bits([i == d, d == i, i != d, i < d, d < i, i <= d, d <= i, i > d, d > i, i >= d, d >= i]);

String _bits(List<Object?> l) => l.map((b) => b == true ? '1' : '0').join();

const big = 9007199254740993, near = 9007199254740992.0;
const constants = [
  big == near, near == big, big != near, big > near, near < big, big <= near, near >= big, big >= near, near <= big, //
  9223372036854775807 == 9223372036854775808.0, 9223372036854775807 < 9223372036854775808.0, 9223372036854775808.0 <= 9223372036854775807,
  -9223372036854775808 == -9223372036854775808.0, 9007199254740992 == near, 0 == -0.0, 0 == double.nan, 0 < double.nan,
  identical(big, near),
];

const text = '${big == near} ${near == big} ${big > near} ${near >= big} ${9223372036854775807 < 9223372036854775808.0}';

String kind(num n) => switch (n) {
      9007199254740992.0 => 'the double',
      9007199254740993 => 'the int',
      > 9007199254740992.0 => 'above',
      _ => 'other',
    };

int count(double limit) {
  var n = 0;
  for (var i = 9007199254740990; i < limit; i++) n++;
  return n;
}

void main() {
  for (final i in ints) {
    for (final d in doubles) {
      final s = scalars(i, d), c = i.compareTo(d);
      print('$i $d $s $c ${d.compareTo(i)}');
      for (final other in [boxed(i, d), dynamics(i, d), halfInt(i, d), halfDouble(i, d)]) {
        if (other != s) print('  another answer: $other');
      }
      if (i == d && i.hashCode != d.hashCode) print('  another hash');
      if (s[0] == '1' && c != 0 && d != 0) print('  compareTo disagrees');
    }
  }
  print(_bits(constants));
  print(text);
  // == is transitive: the double is equal to one int at most.
  final a = ints[5], b = doubles[6], c = ints[4];
  print('${a == b} ${b == c} ${a == c}');
  print(<num>{a, b, c});
  print(<num, String>{c: 'int', b: 'double', a: 'next'});
  print([<num>{a}.contains(b), <num>{c}.contains(b), <int>{a, c}.contains(b), <double>{b}.contains(a), <num, int>{a: 1}[b], <num, int>{c: 1}[b]]);
  print([<num>[a].contains(b), <num>[b].indexOf(a), <num>[a, c].indexOf(b), [b].contains(a), Int64List.fromList([a, c]).contains(b), Float64List.fromList([b]).contains(a)]);
  print([for (final n in <num>[a, b, c, a + 1, near + 2]) kind(n)]);
  print([count(near), count(near + 2)]);
  final sorted = <num>[9223372036854775808.0, 9223372036854775807, a, b, 9223372036854774784.0, 9007199254740994.0]..sort();
  print(sorted);
  print([a.clamp(0, b), b.clamp(a, a + 2), 1.5.clamp(1, 2)]);
}
