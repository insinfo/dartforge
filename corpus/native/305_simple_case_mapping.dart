// toUpperCase and toLowerCase map one code point to one code point.
void main() {
  for (final s in [
    '\u0130', '\u1f80', '\u1ff3', '\u00df', '\u0149', '\u01c5', '\u03c2', '\u017f', '\u1e9e', '\u212a', '\u212b', //
    '\u00b5', '\u00ff', '\ufb01', '\u10d0', '\u1c90', '\u019b', '\u{10400}', '\u{10428}', '\u{1e900}', //
    'Stra\u00dfe', 'na\u00efve', 'ab\u0130CD', 'plain', 'PLAIN', '', '\ud801x', 'x\udc00Y',
  ]) {
    print('${s.codeUnits} ${s.toUpperCase().codeUnits} ${s.toLowerCase().codeUnits}');
  }
  // The result has the narrowest form that holds it.
  print('\u212a'.toLowerCase() == 'k');
  print({'\u212a'.toLowerCase(): 1}['k']);
  final same = 'na\u00efve';
  print(identical(same.toLowerCase(), same));
  // Every code point.
  for (final upper in [true, false]) {
    var changed = 0, hash = 0;
    for (var first = 0; first < 0x110000; first += 0x1000) {
      final s = String.fromCharCodes([for (var c = first; c < first + 0x1000; c++) c]);
      final m = upper ? s.toUpperCase() : s.toLowerCase();
      if (m.length != s.length) print('length of $first');
      for (var i = 0; i < m.length; i++) {
        final u = m.codeUnitAt(i);
        if (u != s.codeUnitAt(i)) changed++;
        hash = (hash * 31 + u) & 0x3fffffffffff;
      }
    }
    print('$changed $hash');
  }
}
