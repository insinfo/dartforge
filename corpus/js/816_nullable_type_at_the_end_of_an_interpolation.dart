// A nullable type after `is` and `as` right before the `}` that closes an interpolation: the `?`
// belongs to the type there, as before `)`, `]` and `,`, and never starts a conditional. The other
// places where such a type can end, and the conditionals that look like them, come first.
class Named {
  const Named(this.name);
  final String name;
  T id<T>(T x) => x;
  R both<R>(R Function<T>(T) f) => f as R;
}

T id<T>(T x) => x;

class Box<T> {
  Box([this.v]);
  T? v;
  static String kind<S>() => '$S';
}

class Init {
  Init(Object? x) : before = x is int?, after = x is int? {
    print('body $before $after');
  }
  Init.conditional(Object? x) : before = x is int ? {1} : {2}, after = x is int? ? [1] : {2} {
    print('body $before $after');
  }
  final Object? before, after;
}

void places(Object? x, dynamic d) {
  print([(x is int?), [x is int?], [x is int?, 1], {x is int?: 1}, {1: x is int?}, {x is int?}]);
  print([x is int? && true, x is int? || false, (x as dynamic) ?? 3, (x is int?) == true]);
  print((() => x is int?)());
  final chained = x is int?..hashCode;
  print(chained);
  print(d == 1 ? x is int? : 0);
  print(switch (x) { var y when (y is int?) => 'arrow', _ => 'other' });
  switch (x) {
    case var y when y is int?:
      print('case');
    case var y when y is String ? d == 'a' : d == 2:
      print('conditional case');
    default:
      print('default');
  }
  print(x is int ? 'a' : 'b');
  print(x is int? ? 'a' : 'b');
  print(x is int ? [1] : {2});
  print(x is int?[1]:[2]);
  print(x is int ? {} : {2: 3});
  print(x is int ? -1 : !true);
  print('${x is int ? 'a' : 'b'} ${x is int? ? 'a' : 'b'} ${x is int ? [1] : {2}} ${x is int? ? {1} : [2]}');
  print('${x is int ? d is int? ? 1 : 2 : 3} ${[if (x is int?) 1 else 2]} ${(x is int?, a: x is int?)}');
  Init(x);
  Init.conditional(x);
}

void main() {
  places(null, null);
  places(1, 1);
  places('a', 'a');
  for (final Object? o in [null, 1, const Named('n')]) {
    print('${o is Named?}');
    print('a ${o is Named?} b ${o is! int?} c');
    print('${(o is int?)} ${[o is int?]} ${o is int? ? 'y' : 'n'}');
    print('${o is int ? 'yes' : 'no'} ${o is List<int>?}');
    print('''
${o is Named?}
''');
    print('${o is int? Function(int)?}|${o is (int, int)?}');
    print("${"${o is Named?}"}");
  }
  final Object? n = null;
  print('${n as int?}');
  print('${n as int?}, ${n as String?}!');
  int Function(int) f = id<int>;
  print(f(2));
  print('${id<int>}'.isNotEmpty);
  print('${id<int>} x'.isNotEmpty);
  print('${Box<int>}');
  print('${Box<int>} ${Box<int?>}');
  print('${const Named('q').id<int>}'.isNotEmpty);
  print('${n is int? && true} ${n is int? || false} ${(n as int?) ?? 3} ${n as int? ?? 4}');
  print('${switch (n) { int? x when x == null => 'null', _ => 'other' }}');
}
