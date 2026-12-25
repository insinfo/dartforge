// A padded length that overflows is an OutOfMemoryError.
void t(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } on OutOfMemoryError {
    print('$name OutOfMemoryError');
  }
}

void main() {
  for (final n in [1 << 60, 1 << 61, (1 << 61) + 1, 1 << 62, (1 << 62) + 1, (1 << 62) + 2, 0x7FFFFFFFFFFFFFFF]) {
    for (final p in ['ab', 'abc', 'abcd', 'abcdefgh']) {
      t('padLeft $n $p', () => 'a'.padLeft(n, p).length);
      t('padRight $n $p', () => 'abc'.padRight(n, p).length);
    }
  }
  t('empty', () => 'abc'.padLeft(10, '') + 'abc'.padRight(10, ''));
  t('small', () => 'abc'.padLeft(5, 'xy') + 'abc'.padRight(5, 'xy') + 'abc'.padLeft(2) + 'abc'.padRight(-1));
  t('two bytes', () => '\u0100'.padLeft(3, 'xy') + 'a'.padRight(3, '\u0100'));
}
