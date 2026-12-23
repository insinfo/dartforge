// `+` joins text only next to a string: a concatenation whose first parts are
// `bool`s needs one before them, also when their code starts with a quote.
String fromLiteral(String t, bool b) => '${'abc'.startsWith(t)}$b';

String fromLocal(String t, bool b) {
  final s = 'abc';
  return '${s.startsWith(t)}$b';
}

String equality(String t, bool b) => '${'abc' == t}${'x' != t}$b';

String negated(String t, bool b) => '${!'abc'.contains(t)}${!b}';

String afterInt(String t, bool b) => '${'abc'.length}$b${'abc'.indexOf(t)}';

String afterDouble(double d, bool b) => '$d$b$d';

String joined(String t, bool b) => '${'a' + t}$b${t + 'z'}';

String conditional(String t, bool b) => '${b ? 'a' : t}$b$b';

String nested(String t, bool b) => '${'${t.isEmpty}$b'}${'$b'}$b';

String nullable(String? t, bool b, bool? c) => '$t$b$c';

String nullableFirst(bool? c, bool b, int? n) => '$c$b$n';

String single(String t) => '${'abc'.startsWith(t)}';

String withText(String t, bool b) => '${'abc'.endsWith(t)}-$b';

T id<T>(T x) => x;

String generic(bool b) => '${id<bool>(b)}${id<Object>(b)}${id<String>('s')}$b';

void main() {
  for (final t in ['a', 'c', '', 'abc']) {
    for (final b in [true, false]) {
      print(fromLiteral(t, b));
      print(fromLocal(t, b));
      print(equality(t, b));
      print(negated(t, b));
      print(afterInt(t, b));
      print(joined(t, b));
      print(conditional(t, b));
      print(nested(t, b));
      print(nullable(t, b, null));
      print(nullable(null, b, b));
      print(nullableFirst(null, b, null));
      print(nullableFirst(b, b, 3));
      print(single(t));
      print(withText(t, b));
      print(generic(b));
    }
  }
  print(afterDouble(0.5, true));
  print(afterDouble(-0.0, false));
}
