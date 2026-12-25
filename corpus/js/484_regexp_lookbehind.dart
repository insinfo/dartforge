// Lookbehind, and what an expression with it does in every operation of
// `RegExp` and `String` (Safari before 16.4 refuses these expressions).
String show(Match m) => '${m.start}..${m.end} ${[for (var i = 0; i <= m.groupCount; i++) m[i]]}';

void test(String pattern, String text, {bool u = false, bool i = false, bool m = false, bool s = false}) {
  final re = RegExp(pattern, unicode: u, caseSensitive: !i, multiLine: m, dotAll: s);
  print('${re.pattern} ${re.isUnicode} ${re.isCaseSensitive} ${re.isMultiLine} ${re.isDotAll}');
  print(re.allMatches(text).map(show).toList());
  final first = re.firstMatch(text);
  print([first == null ? null : show(first), re.hasMatch(text), re.stringMatch(text)]);
  print([
    for (var at = 0; at <= text.length; at++)
      if (re.matchAsPrefix(text, at) case final x?) show(x)
  ]);
  print([text.replaceAll(re, r'<$&$1>'), text.replaceFirst(re, '#'), text.replaceFirst(re, '#', text.length ~/ 2)]);
  print(text.replaceAllMapped(re, (x) => '{${x[0]}@${x.start}}'));
  print(text.replaceFirstMapped(re, (x) => '{${x.end}}'));
  print(text.splitMapJoin(re, onMatch: (x) => '|', onNonMatch: (x) => '(${x.length})'));
  print(text.split(re));
  print([text.contains(re), text.contains(re, text.length ~/ 2), text.indexOf(re), text.lastIndexOf(re), text.startsWith(re, 1)]);
}

void main() {
  test(r'(?<=\$)\d+', r'a $12 13 $4');
  test(r'(?<!\$)\b\d+', r'a $12 13 $4 5');
  test(r'(?<!foo)bar', 'foobar bar xbar');
  test(r'(?<=(\d+)(\d+))$', '1053');
  test(r'(?<=(?<int>\d+)\.(?<frac>\d*))%', '1.25% 3.% 4%');
  test(r'(?<=\1(.))x', 'aax bbx abx');
  test(r'(?<=(.)\1)x', 'aax bbx abx');
  test(r'(?<!(?:ab){2,3}|c+)d', 'ababd cd d ccd abd');
  test(r'(?<=^|,)[^,]*', 'a,,b,c');
  test(r'(?<=^\s*)\w+', '  one two\n three', m: true);
  test(r'(?<=a.)c', 'a\nc abc', s: true);
  test(r'(?<=a.)c', 'a\nc abc');
  test(r'(?<=K)s+', 'kSs ks xs', i: true);
  test(r'(?<=\p{Lu})\p{Ll}+', 'Abc De \u00c9t\u00e9', u: true);
  test(r'(?<=.)x', '\u{1f600}x\u{1f601}x', u: true);
  test(r'(?<=[\u{1f600}-\u{1f64f}])\S', '\u{1f600}\u{1f601}y', u: true);
  test(r'(?<=(?<!a)b)c', 'abc bc bbc');
  test(r'(?<=a(?=b.c)b)\w+', 'abxc ab-c abyc');
  test(r'(?<=\b)', 'ab cd');
  test(r'(?<![\w-])[\d.]+(?!%)', '1.2 a3 -4 5% 6');
  test(r'(?<=(?:a|bc)+?)d', 'abcd xd bcd');

  final long = 'ab' * 30000;
  print(RegExp(r'(?<=^(?:ab)*)$').hasMatch(long));
  for (final bad in [r'(?<=a', r'(?<=a)*', r'(?<!a)+b', r'(?<=[b-a])', r'(?<x', r'(?<=\k<y>)(?<x>a)']) {
    try {
      RegExp(bad);
      print('accepted $bad');
    } on FormatException {
      print('refused $bad');
    }
  }
}
