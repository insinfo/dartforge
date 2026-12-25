// The ends of the range of `int` and of `double` in every arithmetic operator,
// shift, conversion, loop counter and index: the machine instructions alone are
// undefined for many of these operands.
int op(int k, int a, int b) => switch (k) { 0 => a ~/ b, 1 => a % b, 2 => a.remainder(b), 3 => a << b, 4 => a >> b, 5 => a >>> b, 6 => a + b, 7 => a * b, _ => a - b };
String t(Object? Function() f) { try { return '${f()}'; } catch (e) { return e.runtimeType.toString().replaceAll('_', ''); } }
@pragma('vm:never-inline')
int id(int x) => x;
void main(List<String> args) {
  final lo = id(-0x8000000000000000), hi = id(0x7fffffffffffffff);
  final v = [lo, lo + 1, -65, -64, -63, -1, 0, 1, 2, 31, 32, 62, 63, 64, 65, 1 << 32, hi - 1, hi];
  for (var k = 0; k < 9; k++) {
    final out = StringBuffer();
    for (final a in v) for (final b in v) out.write('${t(() => op(k, a, b))} ');
    var h = 7; for (final c in out.toString().codeUnits) h = (h * 31 + c) & 0xffffffffffff;
    print('$k $h ${out.toString().substring(0, 60)}');
  }
  const m = -0x8000000000000000;
  print([t(() => m ~/ id(-1)), t(() => m % id(-1)), t(() => m.remainder(id(-1))), t(() => lo ~/ -1), t(() => lo % -1), t(() => lo.remainder(-1)), t(() => 1 << id(64)), t(() => 1 << id(-1)), t(() => lo >> 64), t(() => lo >>> 64), t(() => lo.abs()), t(() => -lo)]);
  final d = [0.0, -0.0, 1.5, -1.5, 2147483648.0, -2147483649.0, 4294967296.5, 9223372036854774784.0, 9223372036854775808.0, -9223372036854775808.0, -9223372036854777856.0, 1e300, -1e300, double.nan, double.infinity, double.negativeInfinity];
  for (final x in d) print([t(() => x.toInt()), t(() => x.truncate()), t(() => x.round()), t(() => x.floor()), t(() => x.ceil()), t(() => x ~/ 1), t(() => x ~/ 0.5)]);
  // loop counters that pass the end of the range, and loops with a variable shift
  var n = 0; for (var i = hi - 3; i > 0; i++) n++; print(n);
  n = 0; for (var i = lo + 3; i < 0; i--) n++; print(n);
  n = 0; for (var i = hi - 10; i > 0; i += 4) n++; print(n);
  var s = 0; for (var i = 0; i < 70; i++) s ^= (i + 1) << i; print(s);
  s = 0; for (var i = 0; i < 70; i++) s ^= lo >> i; print(s);
  s = 0; for (var i = 1; i < 70; i++) s ^= lo ~/ (i - 35 == 0 ? -1 : i - 35); print(s);
  final l = List.filled(4, 1); for (final i in [4, -1, hi, lo, 1 << 32, 1 << 61]) print([t(() => l[id(i)]), t(() => l.sublist(id(i))), t(() => 'abcd'.codeUnitAt(id(i))), t(() => 'abcd'.substring(id(i))), t(() => l.getRange(0, id(i)).length)]);
}
