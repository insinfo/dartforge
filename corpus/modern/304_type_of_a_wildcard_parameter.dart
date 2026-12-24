// requer-dart: 3.13
// A parameter `_` puts no name in scope, but it has a type: the type of the
// function that declares it, the check of a dynamic call and the check of a
// covariant parameter are those of a named parameter (JS16).
void take(int Function(int) f) => print(f.runtimeType);
void both(int Function(int, String) f) => print(f.runtimeType);
void named({required void Function(int) f}) => print(f.runtimeType);

void check(String label, Object? Function() f) {
  try {
    print('$label: ${f()}');
  } on TypeError {
    print('$label: TypeError');
  }
}

int top(int _, String _) => 1;

class G<T> {
  void Function(T) field = (T _) {};
  final void Function(T, T) two = (_, _) {};
  void Function(T) closure() => (_) {};
  String method(T _) => 'method';
  String second(int _, T _) => 'second';
  String optional([T? _]) => 'optional';
  String list(List<T> _) => 'list';
  set setter(T _) => print('setter');
  String operator +(T _) => 'operator';
  void operator []=(int _, T _) => print('index');
  String bound<S extends T>(S _) => 'bound';
  static String fixed(int _) => 'static';
}

class Animal {}

class Dog extends Animal {}

class Base {
  String eat(Animal a) => 'base';
  String plain(Animal a) => 'base';
}

class Kennel extends Base {
  @override
  String eat(covariant Dog _) => 'dog';
}

class Puppies extends Kennel {
  @override
  String eat(Dog _) => 'puppy';
}

mixin M<T> {
  String mixed(T _) => 'mixed';
}

class WithM extends G<int> with M<int> {}

enum E<T> {
  a<int>();

  String of(T _) => 'enum';
}

extension X on int {
  int plus(int _) => this + 1;
}

class Built {
  final String text;
  Built(int _, String _) : text = 'built';
  Built.optional([int _ = 3, String _ = 's']) : text = 'optional';
}

void main() {
  // The type of the function.
  print(((int _) {}).runtimeType);
  print(((int _, String _) => 1).runtimeType);
  print(((String s, int _) => 1).runtimeType);
  print(((int _, [String _ = 'a']) => 1).runtimeType);
  print(((int __, String ___) => 1).runtimeType);
  print(((_, _) => 1).runtimeType);
  print((<T>(T _, List<T> _) => 1) is int Function<T>(T, List<T>));
  print((<T>(T _, List<T> _) => 1) is int Function<T>(T, List<int>));
  print(((int _) async => 1).runtimeType);
  take((_) => 1);
  both((_, _) => 1);
  named(f: (_) {});
  int local(int _, [String? _]) => 1;
  print(local.runtimeType);
  print(top.runtimeType);
  print(G<int>().field.runtimeType);
  print(G<int>().two.runtimeType);
  print(G<int>().closure().runtimeType);
  print(G<int>().method.runtimeType);
  print(1.plus.runtimeType);
  print(Built.new.runtimeType);
  print(<void Function(int)>[(_) {}].first.runtimeType);
  print([1, 2].map((_) => 'x').toList());
  print(((int _) => 1) is int Function(String));
  print(((int _) => 1) is int Function(int));

  // A dynamic call.
  dynamic f = (int _) => 'accepted';
  check('closure', () => f(1));
  check('closure', () => f('s'));
  dynamic g = (int _, String _) => 'accepted';
  check('second', () => g(1, 's'));
  check('second', () => g(1, 2));
  dynamic l = local;
  check('local', () => l(1, 2));
  dynamic s = G.fixed;
  check('static', () => s('s'));

  // A covariant parameter.
  final G<Object?> c = G<int>();
  check('field', () => c.field);
  check('two', () => c.two);
  check('method', () => c.method(1));
  check('method', () => c.method('s'));
  check('second', () => c.second(1, 's'));
  check('optional', () => c.optional('s'));
  check('list', () => c.list(<Object?>[]));
  check('setter', () => c.setter = 1);
  check('setter', () => c.setter = 's');
  check('operator', () => c + 's');
  check('index', () => c[0] = 's');
  check('bound', () => c.bound<Object?>('s'));
  final Base k = Kennel();
  check('covariant', () => k.eat(Dog()));
  check('covariant', () => k.eat(Animal()));
  final Base p = Puppies();
  check('inherited covariant', () => p.eat(Animal()));
  final M<Object?> m = WithM();
  check('mixin', () => m.mixed('s'));
  final E<Object?> e = E.a;
  check('enum', () => e.of('s'));

  print(Built(1, 's').text);
  print(Built.optional().text);
}
