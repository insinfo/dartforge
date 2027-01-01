// A small function written in place of its call keeps the precedence of its result, also after a
// guard.
@pragma('dart2js:prefer-inline')
bool guardOr(bool stop, bool a, bool b) {
  if (stop) return false;
  return a || b;
}

@pragma('dart2js:prefer-inline')
bool guardAnd(bool pass, bool a, bool b) {
  if (pass) return true;
  return a && b;
}

@pragma('dart2js:prefer-inline')
bool twoGuards(bool s1, bool s2, bool a, bool b) {
  if (s1) return false;
  if (s2) return true;
  return a || b;
}

@pragma('dart2js:prefer-inline')
bool guardNot(bool stop, bool a, bool b) {
  if (stop) return false;
  return !guardOr(a, a, b);
}

@pragma('dart2js:prefer-inline')
bool either(bool a, bool b) => a || b;

@pragma('dart2js:prefer-inline')
bool pick(bool c, bool a, bool b) => c ? a : b;

@pragma('dart2js:prefer-inline')
bool both(bool a, bool b) => a && b;

@pragma('dart2js:prefer-inline')
bool nested(bool stop, bool a, bool b) {
  if (stop) return false;
  return either(a, b);
}

@pragma('dart2js:prefer-inline')
bool negated(bool a, bool b) => !either(a, b);

bool mark(List<String> log, String tag, bool value) {
  log.add(tag);
  return value;
}

void main() {
  for (final s in [true, false]) {
    for (final a in [true, false]) {
      for (final b in [true, false]) {
        print([
          guardOr(s, a, b),
          guardAnd(s, a, b),
          twoGuards(s, !s, a, b),
          twoGuards(s, s, a, b),
          guardNot(s, a, b),
          nested(s, a, b),
          negated(a, b),
          !either(a, b),
          either(a, b) && s,
          s && either(a, b),
          both(either(a, s), b),
          either(a, b) == s,
          s == both(a, b),
          either(a, b) ? 1 : 2,
          guardOr(s, a, b) != guardAnd(s, a, b),
          !guardOr(s, a, b),
        ]);
        final l = [
          either(a, b) || s,
          pick(s, a, b) && b,
          b || pick(s, a, b),
          !pick(s, a, b),
          pick(s, a, b) ? 1 : 2,
          pick(pick(s, a, b), b, a),
          a && (s && b),
          a || (b || s),
          a && (b || s),
          if (pick(s, a, b) && a) 'if',
        ];
        if (either(a, b) && s) l.add('statement');
        print(l);
      }
    }
  }
  final log = <String>[];
  final r = guardOr(mark(log, 's', false), mark(log, 'a', false), mark(log, 'b', true));
  print('$r $log');
  print(!either(mark(log, 'c', false), mark(log, 'd', false)));
  print(log);
}
