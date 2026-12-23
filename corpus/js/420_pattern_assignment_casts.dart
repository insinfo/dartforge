// A `dynamic` value destructured by an assignment or by a declaration is first
// converted to the type the whole pattern asks for (`needsCoercion` in the
// `TypeAnalyzer` of the CFE; a promoted variable asks for its promoted type).
// Then an assignment casts each `dynamic` part to the declared type of its
// variable (`AssignedVariablePattern.needsCast`), and a declaration tests it.
dynamic pair(Object? a, [Object? b = 2]) => (a, b);
dynamic named(Object? v) => (0, name: v);
dynamic same(Object? v) => v;

class Box<T> {
  Box(this.value);
  final T value;
  dynamic get any => value;
}

void attempt(String label, Object? Function() body) {
  try {
    print('$label: ${body()}');
  } on TypeError {
    print('$label: TypeError');
  } on StateError {
    print('$label: StateError');
  }
}

T store<T>(dynamic v, T initial) {
  T held = initial;
  (held, _) = v;
  return held;
}

class Holder<E> {
  Holder(this.first);
  E first;
  E take(dynamic v) {
    E local = first;
    [local] = v;
    return local;
  }
}

void main() {
  attempt('record', () {
    String a = 'init';
    (a, _) = pair(1);
    return a;
  });
  attempt('record ok', () {
    String a = 'init';
    (a, _) = pair('x');
    return a;
  });
  attempt('named', () {
    String a = 'init';
    (_, name: a) = named(1);
    return a;
  });
  attempt('null', () {
    String a = 'init';
    (a, _) = pair(null);
    return a;
  });
  attempt('null to nullable', () {
    String? a = 'init';
    (a, _) = pair(null);
    return a;
  });
  attempt('wrong to nullable', () {
    String? a = 'init';
    (a, _) = pair(true);
    return a;
  });
  attempt('object', () {
    Object a = 'init';
    (a, _) = pair(true);
    return a;
  });
  attempt('null to object', () {
    Object a = 'init';
    (a, _) = pair(null);
    return a;
  });
  attempt('dynamic', () {
    dynamic a = 'init';
    (a, _) = pair(true);
    return a;
  });
  attempt('nested', () {
    int a = 0;
    String b = '';
    ((a, _), b) = pair((1, 2), 'b');
    return '$a $b';
  });
  attempt('nested wrong', () {
    int a = 0;
    String b = '';
    ((a, _), b) = pair(('a', 2), 'b');
    return '$a $b';
  });
  attempt('list', () {
    int a = 0;
    [a, ...] = same([1, 2]);
    return a;
  });
  attempt('list wrong', () {
    int a = 0;
    [a, ...] = same(['1', 2]);
    return a;
  });
  attempt('typed list', () {
    int a = 0;
    [a] = <dynamic>['1'];
    return a;
  });
  attempt('map', () {
    int a = 0;
    {'k': a} = same({'k': 'v'});
    return a;
  });
  attempt('typed map', () {
    int a = 0;
    {'k': a} = <String, dynamic>{'k': 'v'};
    return a;
  });
  attempt('object pattern', () {
    int a = 0;
    Box<dynamic>(value: a) = Box<dynamic>('v');
    return a;
  });
  attempt('object getter', () {
    int a = 0;
    Box<int>(any: a) = Box<int>(3);
    return a;
  });
  attempt('object getter wrong', () {
    int a = 0;
    Box<String>(any: a) = Box<String>('v');
    return a;
  });
  attempt('parenthesized', () {
    int a = 0;
    ((a), _) = pair('v');
    return a;
  });
  attempt('null assert', () {
    int a = 0;
    (a!, _) = pair('v');
    return a;
  });
  attempt('cast', () {
    int a = 0;
    (a as int, _) = pair('v');
    return a;
  });
  attempt('function', () {
    int Function(int) f = (x) => x;
    (f, _) = pair((int x) => x + 1);
    return f(1);
  });
  attempt('function wrong', () {
    int Function(int) f = (x) => x;
    (f, _) = pair((String x) => 1);
    return f(1);
  });
  attempt('list of', () {
    List<int> l = [];
    (l, _) = pair(<num>[1]);
    return l;
  });
  attempt('promoted', () {
    num n = 1;
    if (n is int) {
      (n, _) = pair(1.5);
    }
    return n;
  });
  attempt('promoted wrong', () {
    num n = 1;
    if (n is int) {
      (n, _) = pair('n');
    }
    return n;
  });
  attempt('promoted object', () {
    Object? n = 1;
    if (n is int) {
      (n, _) = pair('n');
    }
    return n;
  });
  attempt('captured', () {
    int n = 1;
    void set(dynamic v) => (n, _) = v;
    set((2, 0));
    set(('2', 0));
    return n;
  });
  attempt('type variable', () => store<int>((2, 0), 1));
  attempt('type variable wrong', () => store<int>(('2', 0), 1));
  attempt('type variable null', () => store<int?>((null, 0), 1));
  attempt('type variable not null', () => store<int>((null, 0), 1));
  attempt('class type variable', () => Holder<int>(1).take([2]));
  attempt('class type variable wrong', () => Holder<int>(1).take(['2']));
  attempt('value of the assignment', () {
    int a = 0;
    final dynamic r = ((a, _) = pair(3));
    return '$a $r';
  });
  attempt('loop', () {
    int sum = 0;
    int n = 0;
    for (final dynamic v in [
      (1, 0),
      (2, 0),
      ('3', 0),
    ]) {
      try {
        (n, _) = v;
        sum += n;
      } on TypeError {
        sum += 100;
      }
    }
    return sum;
  });

  attempt('list of another type', () {
    int a = 0;
    [a] = same(<Object>[1]);
    return a;
  });
  attempt('list of two types', () {
    int a = 0;
    String b = '';
    [a, b] = same([1, 'b']);
    return '$a $b';
  });
  attempt('list and rest', () {
    int a = 0;
    [a, ..._] = same(<int>[1, 2]);
    return a;
  });
  attempt('not a record', () {
    dynamic a;
    (a, _) = same(1);
    return a;
  });

  // Declarations.
  attempt('declared without type', () {
    final (a, _) = pair('abc');
    return a.length;
  });
  attempt('declared without type, not a record', () {
    final (a, _) = same(1);
    return a;
  });
  attempt('declared without type, wrong shape', () {
    final (a, _, _) = pair(1);
    return a;
  });
  attempt('declared rest', () {
    final [a, ...rest] = same([1, 2]);
    return '$a $rest';
  });
  attempt('declared not a list', () {
    final [a] = same(1);
    return a;
  });
  attempt('declared', () {
    final (String a, _) = pair(1);
    return a;
  });
  attempt('declared ok', () {
    final (String a, _) = pair('x');
    return a;
  });
  attempt('declared list', () {
    final [int a] = same(['1']);
    return a;
  });
  attempt('declared map', () {
    final {'k': int a} = same({'k': 'v'});
    return a;
  });
  attempt('declared object', () {
    final Box<dynamic>(value: int a) = Box<dynamic>('v');
    return a;
  });
  attempt('for-in', () {
    var out = '';
    for (final (int a, _) in <dynamic>[(1, 0), ('2', 0)]) {
      out += '$a';
      print('  $out');
    }
    return out;
  });
  attempt('if-case', () {
    if (pair(1) case (String a, _)) return 'string $a';
    if (pair(1) case (int a, _)) return 'int $a';
    return 'none';
  });
  attempt('switch', () {
    switch (pair('s')) {
      case (int a, _):
        return 'int $a';
      case (String a, _):
        return 'string $a';
    }
    return 'none';
  });
  attempt(
    'switch expression',
    () => switch (same([1])) {
      [String a] => 'string $a',
      [int a] => 'int $a',
      _ => 'none',
    },
  );
}
