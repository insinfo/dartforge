// vm-wrong: the VM rounds the int before it compares it with a double (UP120)
// Equality of 64-bit integers, boxed or not, with each other and with doubles, in every kind of list.
import 'dart:typed_data';

const big = 0x4000000000000000; // The first int that does not fit a small integer.
const values = <Object?>[0, 1, -1, big - 1, big, -big, -big - 1, 9007199254740993, 9223372036854775807, -9223372036854775808];
const keys = <Object?>[0, 0.0, -0.0, 1.0, big, big - 1, 4611686018427387904.0, 9007199254740992.0, 9007199254740993, 9223372036854775807, 9223372036854775808.0, -9223372036854775808.0, double.nan, double.negativeInfinity, null, false, '0'];

String row(bool Function(Object? key) test) => keys.map((k) => test(k) ? '1' : '0').join();

bool same(Object? a, Object? b) => a == b;
bool sameInt(int a, Object? b) => a == b;
bool sameDouble(double a, Object? b) => a == b;
bool sameLeft(Object? a, int b) => a == b;
bool different(num a, Object b) => a != b;

void main() {
  final ints = [for (final v in values) v as int];
  final doubles = [for (final v in ints) v.toDouble()];
  final mixed = <Object?>[...ints, ...doubles, null];
  final lists = <String, List<Object?>>{
    'int': ints,
    'fixed int': List<int>.of(ints, growable: false),
    'unmodifiable int': List<int>.unmodifiable(ints),
    'const': values,
    'double': doubles,
    'mixed': mixed,
    'num': <num>[...ints, ...doubles],
    'Int64List': Int64List.fromList(ints),
    'Uint64List': Uint64List.fromList(ints),
    'Float64List': Float64List.fromList(doubles),
  };
  lists.forEach((name, l) {
    print('${name.padRight(16)} ${row(l.contains)}');
    for (var i = 0; i < l.length; i++) {
      final e = l[i];
      print('  $i ${row((k) => l[i] == k)} ${row((k) => same(e, k))} ${row((k) => e is int && sameInt(e, k))} ${row((k) => e is double && sameDouble(e, k))}');
    }
  });
  print([for (final a in mixed) ints.map((b) => sameLeft(a, b) ? '1' : '0').join()]);
  print([for (final a in mixed) if (a is num) row((k) => k != null && different(a, k))]);
  print([for (final i in ints) mixed.indexOf(i)]);
  print([for (final i in doubles) mixed.lastIndexOf(i)]);
}
