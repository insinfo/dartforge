// Two cases of an enum with one body, which a `continue` or the `default` also reach,
// with variables that come changed from there.
enum E { a, b, c, d, e }

int twoCases(E x) {
  var n = 1;
  switch (x) {
    case E.c:
      n = 2;
      continue both;
    both:
    case E.a:
    case E.b:
      return n;
    default:
      return 0;
  }
}

String withDefault(E x) {
  var s = 'direct', d = 0.5;
  switch (x) {
    case E.a:
      s = 'from a';
      d *= 3;
      continue rest;
    case E.b:
      return 'b';
    rest:
    case E.c:
    case E.d:
    default:
      s += ' $x $d';
  }
  return s;
}

int nullable(E? x) {
  var n = 1;
  switch (x) {
    first:
    case E.a:
    case E.b:
      n *= 10;
      if (n < 1000) continue first;
    case E.c:
      n = 7;
      continue second;
    second:
    case E.d:
    case E.e:
      n += 1;
      if (n < 20) continue second;
    default:
      n = -n;
  }
  return n;
}

int counted(List<E> values) {
  var total = 0, last = 0;
  for (final x in values) {
    switch (x) {
      case E.e:
        last = total;
        continue add;
      add:
      case E.a:
      case E.c:
        total += x.index + last;
      case E.b:
      case E.d:
        last++;
    }
  }
  return total * 100 + last;
}

Future<String> waiting(E x) async {
  Object? held = 'none';
  switch (x) {
    case E.d:
      held = await Future.value([x]);
      continue both;
    both:
    case E.a:
    case E.b:
      await null;
      return 'both $held';
    default:
      return 'other $held';
  }
}

int throwing(E x) {
  var n = 1;
  try {
    switch (x) {
      case E.c:
        n = 2;
        continue both;
      both:
      case E.a:
      case E.b:
        throw StateError('$n');
      default:
        n = 3;
    }
  } on StateError catch (e) {
    return -int.parse(e.message);
  } finally {
    n++;
  }
  return n;
}

void main() async {
  print([for (final x in E.values) twoCases(x)]);
  print([for (final x in E.values) withDefault(x)]);
  print([for (final x in [...E.values, null]) nullable(x)]);
  print(counted([...E.values, ...E.values.reversed]));
  print([for (final x in E.values) await waiting(x)]);
  print([for (final x in E.values) throwing(x)]);
}
