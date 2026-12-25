// The regular expression engine of the runtime (`crates/runtime/src/regexp.rs`)
// against the VM: repeated groups over long texts (they overflowed the stack of
// the thread), a counted repetition of an empty match, lookbehind with groups and
// references, Unicode properties, comparison without case in and out of unicode
// mode, halves of surrogate pairs, names of groups, Annex B and the
// expressions that are not valid.
String q(String? s) => s == null
    ? 'null'
    : s.runes
        .map((r) => r >= 32 && r < 127 ? String.fromCharCode(r) : '\\u{${r.toRadixString(16)}}')
        .join();
void t(String p, String s,
    {bool u = false, bool i = false, bool m = false, bool d = false, int at = -1}) {
  String r;
  try {
    final re = RegExp(p, unicode: u, caseSensitive: !i, multiLine: m, dotAll: d);
    if (at >= 0) {
      final x = re.matchAsPrefix(s, at);
      r = x == null ? 'null' : '${x.start}..${x.end}';
    } else {
      r = re
          .allMatches(s)
          .map((x) => '${x.start}..${x.end}(${[
                for (var g = 1; g <= x.groupCount; g++) q(x.group(g))
              ].join(",")})')
          .join(' ');
    }
  } on FormatException {
    // The messages differ between the versions of the VM.
    r = 'FormatException';
  }
  print(
      '/${q(p)}/${u ? "u" : ""}${i ? "i" : ""}${m ? "m" : ""}${d ? "s" : ""} on ${q(s)}${at >= 0 ? " at $at" : ""}: $r');
}

void main() {
  t(r'^(?:a*){3}$', '');
  t(r'^(?:a?){2,4}$', 'aa');
  t(r'(?:a?b??)*', 'ab');
  t(r'(z)((a+)?(b+)?(c))*', 'zaacbbbcac');
  t(r'(?<\u0061>x)\k<a>', 'xx');
  t(r'(?<é>x)', 'x');
  t('\u017f', 's', u: true, i: true);
  t(r'\w', '\u017f\u212a', u: true, i: true);
  t(r'\W', '\u017f\u212aS', u: true, i: true);
  t(r'\b', '\u017f', u: true, i: true);
  t(r'[^x]', 'X\u017f', u: true, i: true);
  t('[\\u0000-\\uffff]', 'a\u00ff\u4e00', i: true);
  t(r'\p{P}', r'$+<=>^`|~!_-', u: true);
  t(r'\p{S}', r'$+!', u: true);
  t(r'\p{Lu}', 'A\u01c5\u2160\u24b6', u: true);
  t(r'\p{L}', 'a\u2160\u0345', u: true);
  t(r'\p{Nd}', '1\u0660\u00b2', u: true);
  t(r'\p{Script=Greek}+', 'a\u03b1\u03b2', u: true);
  t(r'\p{Lt}', '\u01c5', u: true);
  t(r'\p{Emoji}', '\u{1f600}', u: true);
  t(r'\p{Cn}', '\u0378', u: true);
  t(r'\p{}', 'a', u: true);
  t(r'\p{L', 'a', u: true);
  t(r'\udf06', '\u{1f306}', u: true);
  t(r'^|\udf06', '\u{1f306}', u: true);
  t(r'', '\u{1f306}\u{1f306}', u: true);
  t(r'.', 'a\u{1f306}b', u: true, at: 2);
  t(r'(?<=^.)b', '\u{1f306}b', u: true);
  t(r'(?<=(\d+)(\d+))$', '1053');
  t(r'(?<=\1(.))x', 'aax');
  t(r'(?<!(?:ab){2,3}|c+)d', 'ababd cd d ccd abd');
  t(r'(?<=a)*b', 'b');
  t(r'(?=a)*b', 'b');
  t(r'(?=a)*b', 'b', u: true);
  t(r'\k<x>', 'k<x>');
  t(r'(?<a>.)\k', 'ak');
  t(r'\k<a>(?<a>.)\k<a>', 'aa');
  t(r'[\c_]', '\u001f');
  t(r'\c1', r'\c1');
  t(r'[\b]', '\b');
  t(r'[\B]', 'B');
  t(r'\u{61}', 'u' * 61);
  t(r'\u{110000}', 'a', u: true);
  t(r'\-', '-', u: true);
  t(r'[\-]', '-', u: true);
  t(r'a{2,1}', 'a');
  t(r'a{,5}', 'a{,5}');
  t(r'x{99999999999999999999}', 'x');
  t(r'x{0,99999999999999999999}', 'xx');
  t(r'(?:)', 'a');
  t(r'()\2(\1)', 'a');
  t(r'\8\9', '89');
  t(r'\00', '\u0000');
  t(r'\01', '\u0001', u: true);
  t(r'[^]', '\n');
  t(r'[]', 'a');
  t(r'(a', 'a');
  t(r'a)', 'a');
  t(r'[a', 'a');
  t(r'[b-a]', 'a');
  t(r'\', 'a');
  t(r'*', 'a');
  t(r'^*', 'a');
  t(r'\b+', 'a');
  t(r'ß', 'ẞßSS', i: true);
  t('\u1e9e', '\u00df', i: true, u: true);
  t('\u03c3', '\u03c2\u03a3', i: true);
  t('\u0390', '\u1fd3', i: true, u: true);
  t('\u{10400}', '\u{10428}', i: true, u: true);
  t('\\u{10400}+', '\u{10428}\u{10400}', i: true, u: true);
  t('[\\u{10400}]\$', 'x\u{10428}', i: true, u: true);
  t('\ud83d', '\u{1f600}');
  t('\ud83d', '\u{1f600}', u: true);
  t(r'^b', 'a\u2028b', m: true);
  t(r'a.b', 'a\u2029b a\u0085b');
  t(r'\s', '\u180e\ufeff\u0085');
  t(r'^(?:){2}$', '');
  t(r'^(?:|a){2,3}$', 'aa');
  t(r'^\p{Nd}$', '\u0661', u: true);
  t(r'^\p{L}$', '\u2160', u: true);
  t(r'\b\u212a\b', '\u212a', u: true, i: true);
  t(r'^\u03c2$', '\u03c3', u: true, i: true);
  t(r'^(\u{10400})\1$', '\u{10400}\u{10428}', u: true, i: true);
  t(r'(?<=\1(\u{10400}))$', '\u{10428}\u{10400}', u: true, i: true);
  t(r'\uDE00', '\u{1f600}', u: true);
  t(r'^[\u0000-\uFF3A]$', '\uff41', u: true, i: true);
  t(r'(?<\u0061>x)\k<a>', 'xx', u: true);
  t(r'^\p{WSpace}\P{White_Space}$', '\u2003x', u: true);
  t(r'(?<$𐒤>a)\k<$𐒤>', 'baab', u: true);
  t(r'(?<\ud835\udc9c>a)', 'bab', u: true);
  t(r'(?<𐒤>a)', 'bab', u: true);
  // A branch that needs a character that the text cannot have is not tried:
  // each of these would take exponential time.
  final ascii = 'An ASCII string that could take forever, foo';
  for (final branch in [
    r'(((.*)*)*x)Ā', r'Ā(((.*)*)*x)', r'(((.*)*)*x)[ćăĀ]|foo',
    r'(((.*)*)*x)[^\x00-\xff]', r'(?!(((.*)*)*x)Ā)foo', r'(?=(((.*)*)*x)Ā)foo',
    r'(z|(((.*)*)*x)ă|(((.*)*)*x)Ā)' //
  ]) {
    print('$branch ${RegExp(branch).firstMatch(ascii)?.start}');
  }
  final long = 'ab' * 200000;
  print(RegExp(r'^(a|b)*$').firstMatch(long)?.group(1));
  print(RegExp(r'(?<=^(?:ab)+)$').hasMatch(long.substring(0, 2000)));
  print(RegExp(r'^(?:ab)*$').hasMatch(long));
  print(RegExp(r'^(?:a|b)*$').hasMatch(long));
}
