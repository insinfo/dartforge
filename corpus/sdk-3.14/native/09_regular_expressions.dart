// The regular expressions of Dart 3.14: modes for a part of the pattern, one
// name for groups that never match together, newer Unicode data and messages.
import 'dart:isolate';

String shown(String text) => [
  for (final c in text.runes)
    c < 127 ? String.fromCharCode(c) : 'U+${c.toRadixString(16)}',
].join();

void match(String pattern, String input, {String flags = ''}) {
  final name = '${shown(pattern)} $flags';
  try {
    final re = RegExp(
      pattern,
      multiLine: flags.contains('m'),
      caseSensitive: !flags.contains('i'),
      unicode: flags.contains('u'),
      dotAll: flags.contains('s'),
    );
    print([
      name,
      for (final m in re.allMatches(input))
        [
          m.start,
          m.end,
          for (var i = 1; i <= m.groupCount; i++) shown('${m[i]}'),
          for (final n in m.groupNames) '${shown(n)}=${m.namedGroup(n)}',
        ],
    ]);
  } on FormatException catch (e) {
    print('$name: ${e.message} ${e.source == pattern} ${e.offset}');
  }
}

void modes() {
  match('a(?i:b)c', 'abc aBc aBC Abc');
  match('a(?-i:b)c', 'abc aBc ABC AbC', flags: 'i');
  match('^a|(?m:^b)', 'a\na\nb\nb');
  match(r'(?m:a$)|b$', 'a\nb\na\nb');
  match('(?s:a.b)|c.d', 'a\nb c\nd a.b c.d');
  match('(?-s:a.b)|c.d', 'a\nb c\nd a.b c.d', flags: 's');
  match('(?-m:^a)', 'a\na', flags: 'm');
  match('^(?-m:a|^b)', 'a\nb', flags: 'm');
  match('(?i:[a-c]+)(?-i:[x])?', 'abCX abcx');
  match('(?i:[^a-c]+)', 'abC XaB z');
  match(r'(a)(?i:\1)\1', 'aAa aaA AAa aaa');
  match(r'(?i:(a)(?-i:\1))', 'aA aa AA');
  match(r'(?i:\w)+', 'k\u212a\u017f a', flags: 'u');
  match(r'\w+', 'k\u212a\u017f a', flags: 'u');
  match(r'(?i:\b)\u017f', 'a\u017f \u017f', flags: 'u');
  match('(?i:\u00e9)|\u00e8', '\u00c9\u00c8\u00e9\u00e8');
  match('(?i:\u0100)x|y', '\u0101x yx');
  match('(?i:a(?-i:b(?i:c)))', 'ABC AbC abc abC aBc');
  match('(?i:a)*?b', 'aAab');
  match('(?i:a)*', 'aAab');
  match('(?<=(?i:a))b', 'ab Ab bb');
  match('(?ims-:a.)', 'A\nab');
  match('(?i-ms:^a.)', 'A1\na\n', flags: 'ms');
  match('(?i:(?<n>a)|(?<n>b))', 'a B b');
}

void names() {
  match('(?<x>a)|(?<x>b)', 'ab');
  match(r'(?:(?<x>a)|(?<x>b))\k<x>', 'aa ab bb ba');
  match(r'(?:(?<x>a)|(?<x>b)|c)+\k<x>', 'abb aba abc cc bac');
  match(r'\k<x>(?:(?<x>a)|(?<x>b))', 'ab');
  match(r'(?<=\k<x>(?:(?<x>a)|(?<x>b)))c', 'aac abc bbc');
  match('(?<b>x)|(?<a>y)|(?<b>z)', 'xyz');
  match('(?<b>x)(?:(?<a>y)|(?<c>z)(?<d>w)?)', 'xy xz xzw');
  match('(?<\u{1D49C}>x)', 'x');
  match(r'(?<\u{1d49c}>x)', 'x');
  match(r'(?<\ud835\udc9c>x)', 'x');
  print(RegExp('(?<x>a)|(?<x>b)').firstMatch('b')!.groupNames);
  try {
    RegExp('(?<x>a)|(?<x>b)').firstMatch('b')!.namedGroup('y');
  } on ArgumentError catch (e) {
    print(e);
  }
}

const invalid = [
  '(', ')', '(a', '[a', '[b-a]', '*', 'a**', 'a{2,1}', '{1}', 'a{', 'a{1', //
  '{', '}', ']', r'\', '(?', '(?a)', '(?<', '(?<a', '(?<>x)', '(?<1>x)',
  '(?<a>x)(?<a>y)', '(?<a>(?<a>x))', '(?<a>x|(?<a>y))',
  '(?:(?<a>x)|(?<a>y))(?<a>z)', '(?:(?<a>x)|b)(?:(?<a>z)|c)', r'\k', r'\k<a>',
  r'(?<a>x)\k', r'(?<a>x)\k<b>', r'(?<a>x)\k<b', r'(?<a>.)[\k]', r'[\k]',
  '(?i)a', '(?-:a)', '(?--i:a)', '(?i-i:a)', '(?ii:a)', '(?x:a)', '(?i=a)',
  '(?i!a)', '(?i<a>b)', '(?i', '(?i:a', '(?i-', '(?:a', '(?=a)*', '(?<=a)*',
  '(?<!a)+', '(?u:a)', r'\u{110000}', r'\u{', r'\u12', r'\x1', r'\c', r'\c1',
  r'\p', r'\p{', r'\p{Foo}', r'\p{L', r'[\p{Foo}]', r'[\d-z]', r'[a-\d]',
  r'[\u{110000}]', r'\1', r'(a)\2', r'\00', r'\01', r'[\01]', r'\-', r'\8',
  r'[\8]', r'[\c]', r'[\x1]', r'x{,2}', '(?<a\u{2764}>x)', r'(?<\u12>x)',
  r'(?<\x41>x)', '[]', '[z',
];

/// How many characters have the property, and their sum.
String property(String name) {
  final re = RegExp('^\\p{$name}\$', unicode: true);
  var count = 0, sum = 0;
  for (var c = 0; c < 0x30000; c++) {
    if (c >= 0xd800 && c < 0xe000) continue;
    if (re.hasMatch(String.fromCharCode(c))) {
      count++;
      sum += c;
    }
  }
  return '$name $count $sum';
}

void main() async {
  modes();
  names();
  for (final flags in ['', 'u']) {
    for (final pattern in invalid) {
      match(pattern, 'a{1 xyz A z x', flags: flags);
    }
  }
  for (final name in [
    'L', 'Lu', 'Nd', 'Cn', 'Alphabetic', 'ID_Start', 'Emoji', //
    'Script=Garay', 'Script_Extensions=Latin', 'sc=Tutg', 'sc=Sidt',
  ]) {
    print(property(name));
  }
  // A copy to another isolate is compiled again there.
  final re = RegExp('(?i:(?<x>a))');
  print(await Isolate.run(() => re.firstMatch('cA')?.namedGroup('x')));
}
