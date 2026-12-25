// Names of groups with characters above U+FFFF or `\u` escapes. Without the
// unicode mode a surrogate pair and `\u{…}` are not one character of a name, and
// the VM 3.6.2 refuses the expression (the 3.14.5 accepts several of these).
void t(String title, String pattern) {
  for (final unicode in [false, true]) {
    try {
      final m = RegExp(pattern, unicode: unicode).firstMatch('xab');
      print('$title $unicode ${m?.start} ${m?.groupNames.map((n) => n.codeUnits).toList()}');
    } on FormatException catch (e) {
      print('$title $unicode ${e.message.split(' (?<').first}');
    }
  }
}

void main() {
  t('pair at the start', '(?<\u{104A4}>a)');
  t('pair after \$', '(?<\$\u{104A4}>a)');
  t('pair', '(?<a\u{104A4}>a)');
  t('escaped pair', r'(?<a\uD801\uDCA4>a)');
  t('braces', r'(?<a\u{104A4}>a)');
  t('braces, ASCII', r'(?<\u{61}>a)');
  t('escape, ASCII', r'(?<\u0061>a)');
  t('above U+10FFFF', r'(?<a\u{110000}>a)');
  t('U+10FFFF', '(?<a\u{10FFFF}>a)');
  t('lead', '(?<a\uD801>a)');
  t('escaped lead', r'(?<a\uD801>a)');
  t('trail', '(?<a\uDCA4>a)');
  t('escaped trail', r'(?<a\uDCA4>a)');
  t('reference', '(?<a\u{104A4}>.)\\k<a\u{104A4}>');
  t('Greek', '(?<π>a)');
  t('joiner', '(?<a\u200d>a)');
}
