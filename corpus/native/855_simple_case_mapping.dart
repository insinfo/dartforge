// toUpperCase and toLowerCase change each character by itself, one to one.
String points(String s) => s.runes.map((r) => r.toRadixString(16)).join(' ');

int digest(String Function(String) change) {
  var hash = 0;
  for (var start = 0; start < 0x110000; start += 0x1000) {
    final block = String.fromCharCodes(List.generate(0x1000, (i) => start + i));
    for (final unit in change(block).codeUnits) {
      hash = (hash * 65599 + unit) & 0xffffffff;
    }
  }
  return hash;
}

void main() {
  // The full mapping of Unicode has more than one character for these.
  for (final c in ['ᾳ', 'ᾼ', 'İ', 'ß', 'ẞ', 'ŉ', 'ǰ', 'ΐ', 'ﬃ', 'ᾀ', 'ῼ']) {
    print('${points(c)}: ${points(c.toUpperCase())} / ${points(c.toLowerCase())}');
  }
  // Letters that received a pair in later versions of Unicode do not change.
  for (final c in ['ɪ', 'Ɪ', 'ა', 'Ა', 'Ꭰ', 'ꭰ', '𐓐', '𞤀']) {
    print('${points(c)}: ${points(c.toUpperCase())} / ${points(c.toLowerCase())}');
  }
  // No neighbour matters: neither the final sigma nor the dot above.
  for (final s in ['ΟΔΥΣΣΕΥΣ', 'ΑΣ ΒΣ.', 'Σ', 'I\u{307}', 'Iı İi', 'Straße']) {
    print('${points(s.toUpperCase())} / ${points(s.toLowerCase())}');
  }
  // From one byte per character to two, and back.
  final y = String.fromCharCode(0x178).toLowerCase();
  print([y == 'ÿ', y.hashCode == 'ÿ'.hashCode, {'ÿ': 1}[y], y.toUpperCase() == 'Ÿ']);
  // A lone surrogate stays, and a pair changes as one character.
  final lone = String.fromCharCodes([0xd801, 0x61, 0xdc28, 0xd801, 0xdc28]);
  print(lone.toUpperCase().codeUnits);
  // Nothing to change gives the same string.
  for (final s in ['ABC 1', 'ß'.padLeft(3), 'ᾼ', '漢字']) {
    print(identical(s, s.toUpperCase()));
  }
  print(digest((s) => s.toUpperCase()));
  print(digest((s) => s.toLowerCase()));
}
