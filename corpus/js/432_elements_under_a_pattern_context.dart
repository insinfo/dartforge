// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// A pattern gives part of the context of a literal: the literal is of `dynamic`,
// but each `dynamic` element is converted to what the context says, so a wrong
// one throws `TypeError` before the pattern is matched (JS36).
dynamic d = 1, r = (1, 2), n;
void t(String k, Object? Function() f) {
  try {
    print('$k ${f()}');
  } on TypeError {
    print('$k TypeError');
  } on StateError {
    print('$k StateError');
  }
}

void main() {
  t('for-in list', () {
    for (var (String a, _) in [r]) return a;
  });
  t('for-in set', () {
    for (var (String a, _) in {r}) return a;
  });
  t('for-in if', () {
    for (var (String a, _) in [if (d == 1) r else r]) return a;
  });
  t('for-in for', () {
    for (var (String a, _) in [for (var i = 0; i < 1; i++) r]) return a;
  });
  t('for-in spread', () {
    for (var (String a, _) in [
      ...[r]
    ]) return a;
  });
  t('for-in spread dynamic', () {
    dynamic l = [r];
    for (var (String a, _) in [...l]) return a;
  });
  t('for-in null', () {
    for (var (String a, _) in [n]) return a;
  });
  t('for-in conditional', () {
    for (var (String a, _) in d == 1 ? [r] : [r]) return a;
  });
  t('for-in map', () {
    for (var {'k': String a} in [
      {'k': d}
    ]) return a;
  });
  t('list', () {
    var [(String a, _)] = [r];
    return a;
  });
  t('list two', () {
    var [(String a, _), _] = [r, r];
    return a;
  });
  t('list rest', () {
    var [(String a, _), ...] = [r, d];
    return a;
  });
  t('map', () {
    var {'k': (String a, _)} = {'k': r};
    return a;
  });
  t('record', () {
    var ((String a, _), _) = (r, 1);
    return a;
  });
  t('record named', () {
    var (x: (String a, _), y: _) = (x: r, y: 1);
    return a;
  });
  t('record in list', () {
    var [(String a, _)] = [(d, 1)];
    return a;
  });
  t('direct', () {
    var (String a, _) = r;
    return a;
  });
  t('conditional', () {
    var (String a, _) = d == 1 ? r : r;
    return a;
  });
  t('for-in record in record', () {
    for (var ((String a, _), _) in [(r, 1)]) return a;
  });
  t('assignment', () {
    String a;
    (a, _) = (d, 1);
    return a;
  });
  t('assignment nested', () {
    String a;
    ((a, _), _) = (r, 1);
    return a;
  });
  t('assignment list', () {
    String a;
    [(a, _)] = [r];
    return a;
  });
  t('right', () {
    for (var (int a, _) in [r]) return a;
  });
  t('right record', () {
    var ((int a, _), _) = (r, 1);
    return a;
  });
  t('await', () {
    for (var (String a, _) in [(r)]) return a;
  });
  t('cascade', () {
    for (var (String a, _) in [r]..length) return a;
  });
  t('type', () {
    var l;
    for (var (int a, _) in l = [r]) return '${l.runtimeType} $a';
  });
  t('type set', () {
    var l;
    for (var (int a, _) in l = {r}) return '${l is Set<(int, Object?)>} $a';
  });
}
