// Rounding at the edges of the format, and the spaces that `trim` removes.
// (Safari 11 rounds the double below one half up, and trims U+180E.)
String show(num x) => x == 0 && x.isNegative ? '-0' : x.toStringAsExponential();

@pragma('vm:never-inline')
@pragma('dart2js:noInline')
void rounding(double x) {
  print('${show(x)}: ${show(x.round())} ${show(x.roundToDouble())} '
      '${show(x.floor())} ${show(x.ceilToDouble())} ${show(x.truncate())} ${x.toInt() == x.truncate()}');
}

String units(String s) => s.codeUnits.map((c) => c.toRadixString(16)).join(' ');

void main() {
  const two52 = 4503599627370496.0;
  for (final x in [
    0.0,
    0.5,
    0.49999999999999994,
    0.5000000000000001,
    0.9999999999999999,
    1.4999999999999998,
    1.5,
    2.5,
    3.5,
    5e-324,
    1e-17,
    two52 / 2 - 0.5,
    two52 / 2 + 0.5,
    two52 - 1.5,
    two52 - 1,
    two52 - 0.5,
    two52,
    two52 + 1,
    two52 * 2 - 1,
  ]) {
    rounding(x);
    rounding(-x);
  }
  print([1.5, -1.5, 0.49999999999999994].map((x) => x.round()).toList());
  for (final x in [double.nan, double.infinity, double.negativeInfinity]) {
    print(x.roundToDouble());
    try {
      print(x.round());
    } on UnsupportedError {
      print('unsupported');
    }
  }

  const spaces = [
    0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x20, 0x85, 0xa0, 0x1680, 0x2000, 0x2005, //
    0x200a, 0x2028, 0x2029, 0x202f, 0x205f, 0x3000, 0xfeff,
    0x08, 0x0e, 0x1f, 0x84, 0x180e, 0x200b, 0x2060, 0x61,
  ];
  for (final c in spaces) {
    final s = '${String.fromCharCode(c)} b ${String.fromCharCode(c)}';
    print('${c.toRadixString(16)}: [${units(s.trim())}] [${units(s.trimLeft())}] [${units(s.trimRight())}]');
  }
  print([''.trim(), ' '.trimLeft(), '\n\t'.trimRight()]);
  print(units('\u0085 \u0085a\u0085 \u0085'.trimLeft()));
  print(units('\u0085 \u0085a\u0085 \u0085'.trimRight()));
}
