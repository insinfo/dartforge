// `x op= v`, `x++` and `--x` on a local: the operator is the one of the type that the flow
// gives to the variable there, and not of its declaration or of its first value.
class V {
  final Object v;
  V(this.v);
  V operator +(Object o) => V('$v+$o');
  V operator -(int o) => V('$v-$o');
}

class W extends V {
  W(super.v);
  @override
  W operator +(Object o) => W('W$v+$o');
}

class Any {
  dynamic operator +(Object o) => this;
  dynamic operator *(int n) => 'any $n';
}

extension on String {
  String operator -(int n) => substring(0, length - n);
}

extension on Object {
  String operator ~/(int n) => 'ext $n';
}

extension on num? {
  num? operator +(int n) => n * 100;
}

final bool no = DateTime.now().year < 2000;

void show(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } catch (e) {
    print('$name ${e is TypeError}');
  }
}

Object? parameter(Object? o) {
  if (o is String) {
    o *= 2;
    o += '!';
    o -= 1;
  } else if (o is int) {
    o *= 2;
    ++o;
    o--;
  } else if (o is V) {
    o += 1;
  }
  return o is V ? o.v : o;
}

Object? variable<T>(T t) {
  if (t is Any) t += 1;
  return t is Any ? 'any' : t;
}

T bounded<T extends num>(T t, T u) {
  num n = t;
  n += u;
  n *= 3;
  return n as T;
}

Object? loop(Object? o) {
  var turns = 0;
  while (turns < 3) {
    if (o is String) {
      o *= 2;
      if (turns == 1) o = 5;
    } else if (o is int) {
      o *= 2;
    }
    turns++;
  }
  return o;
}

Object? captured() {
  num o = 1;
  void write() => o = 2.5;
  write();
  o += 1;
  o *= 3;
  return o;
}

void main() {
  show('String after int', () {
    Object? o;
    if (no) {
      o = 1;
    } else {
      o = 'abc';
    }
    o as String;
    o *= 2;
    o += 'd';
    o -= 2;
    return o;
  });
  show('int after String', () {
    Object? o;
    if (no) {
      o = 'a';
    } else {
      o = 5;
    }
    o as int;
    o *= 3;
    o -= 2;
    o++;
    return [o--, --o, o];
  });
  show('double after int', () {
    num? o;
    if (no) {
      o = 1;
    } else {
      o = 7.5;
    }
    o += 1;
    o %= 5;
    o -= 1;
    return [o++, o];
  });
  show('class', () {
    V? o;
    if (no) {
      o = W(1);
    } else {
      o = V(2);
    }
    o += 3;
    o -= 1;
    return [o is W, o.v];
  });
  show('extension on Object', () {
    Object? o;
    if (no) {
      o = 9;
    } else {
      o = [1];
    }
    Object q = o;
    q ~/= 2;
    return q;
  });
  show('null again', () {
    num? o;
    o = 1;
    o = no ? 2 : null;
    o += 3;
    return o;
  });
  show('if null', () {
    Object? o;
    if (no) {
      o = 1;
    } else {
      o = 'x';
    }
    o ??= 2.5;
    o as String;
    o *= 3;
    return o;
  });
  show('dynamic', () {
    dynamic o;
    if (no) {
      o = 1;
    } else {
      o = 'ab';
    }
    o *= 2;
    return o;
  });
  show('pattern', () {
    var (Object? o, int n) = no ? (1, 2) : ('ab', 3);
    o as String;
    o *= n++;
    n *= 2;
    return '$o $n';
  });
  show('late', () {
    late Object o;
    if (no) {
      o = 1;
    } else {
      o = 'ab';
    }
    o as String;
    o *= 2;
    return o;
  });
  for (final Object? o in ['ab', 4, V(1), null]) {
    show('parameter', () => parameter(o));
  }
  for (Object? o in ['ab', 4]) {
    if (o is String) o *= 3;
    if (o is int) o *= 3;
    print(o);
  }
  show('variable', () => [variable<Object>(Any()), variable<Object>(1)]);
  show('bounded', () => [bounded<num>(1, 2), bounded<double>(1.5, 2)]);
  show('loop', () => [loop('a'), loop(3)]);
  show('captured', captured);
}
