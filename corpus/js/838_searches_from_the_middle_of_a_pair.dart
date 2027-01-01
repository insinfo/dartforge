// ddc-wrong: `allMatches` never ends when it starts in the middle of a pair and the match is empty
// prod-follows-vm: dart2js has the same endless loop, in 3.6.2 and 3.14.5 (UP107)
// A search that starts between the two halves of a surrogate pair, with `unicode: true`, starts at
// the pair; without it, at the position given. `take` ends the loop of the official JavaScript.
// The pairs are in groups: the V8 of Node 22 searches a pattern that is only text from the position given.
List<String> all(RegExp r, String s, int start) =>
    [for (final m in r.allMatches(s, start).take(20)) '${m.start}-${m.end}'];

void main() {
  const s = '\u{1F600}x\u{1F601}\u{1F601}';
  for (final unicode in [true, false]) {
    for (final source in ['.', 'x?', '[^x]', r'(?:\u{1F600})', '(?:\u{1F601})', r'$', '^', '^.', r'(?<=x).', r'\b', '']) {
      final r = RegExp(source, unicode: unicode);
      print('$unicode "$source" ${[for (var i = 0; i <= s.length; i++) all(r, s, i)]}');
      print([for (var i = 0; i <= s.length; i++) r.matchAsPrefix(s, i)?.start]);
      print('${r.firstMatch(s)?.end} ${s.indexOf(r, 1)} ${s.lastIndexOf(r)} ${s.split(r).length} '
          '${s.replaceFirst(r, '-', 1).length}');
    }
  }
  const lone = '\u{1F600}'; // Its first half after a first half.
  final broken = '${lone[0]}$lone${lone[1]}';
  final any = RegExp('.', unicode: true);
  print([for (var i = 0; i <= broken.length; i++) all(any, broken, i)]);
}
