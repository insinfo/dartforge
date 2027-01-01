// A member of an extension that holds a function, called by its name alone: getters and static fields of
// the extension itself, of a generic one, of another extension, inside closures and in the body of a class.
int arg(int x) {
  print('arg $x');
  return x;
}

class Callable {
  const Callable();

  String call(Object? x, {int n = 0}) => 'callable $x $n';
}

class A {
  // The extension getter is a member of `this`, found by its name alone.
  void inClass() {
    print(outside(arg(1)));
    print([2, 3].map((x) => outside(arg(x))).toList());
  }
}

extension Outside on A {
  String Function(Object?) get outside {
    print('get outside');
    return (x) => 'outside $x';
  }
}

extension Own on A {
  static String Function(Object?) field = (x) => 'field $x';
  static final Function dynamicField = (x, {n}) => 'dynamicField $x $n';
  static late final String Function(Object?) lateField = _make();
  static const Callable constant = _callable;
  static final List<String Function(Object?)> list = [(x) => 'list $x'];

  static String Function(Object?) _make() {
    print('make');
    return (x) => 'lateField $x';
  }

  static String method(Object? x) => 'method $x';

  static String Function(Object?) get getter {
    print('get getter');
    return (x) => 'getter $x';
  }

  static T Function<T>(T) get generic {
    print('get generic');
    return <T>(T x) {
      print(T);
      return x;
    };
  }

  String Function(Object?, [int]) get own {
    print('get own');
    return (x, [y = 7]) => 'own $x $y';
  }

  String Function(Object?)? get maybe => null;

  String instance(Object? x) => 'instance $x';

  void run() {
    print(field(arg(1)));
    field = (x) => 'changed $x';
    print(field(arg(2)));
    print(dynamicField(arg(3), n: arg(4)));
    print(lateField(arg(5)));
    print(lateField(arg(6)));
    print(constant(arg(7), n: arg(8)));
    print(list[0](arg(9)));
    print(method(arg(10)));
    print(getter(arg(11)));
    print(generic<num>(arg(12)));
    print(generic(arg(13)));
    print(own(arg(14)));
    print(own(arg(15), arg(16)));
    print(instance(arg(17)));
    print(outside(arg(18)));
    print(maybe?.call(arg(19)));
    print(own.call(arg(20)));
    print((own)(arg(21)));
    final later = () => '${own(arg(22))} ${getter(arg(23))} ${field(arg(24))}';
    print(later());
    String local(int x) => '${own(arg(x))} ${method(arg(x))}';
    print(local(25));
    field = (x) => throw StateError('thrown $x');
    try {
      field(arg(26));
    } on StateError catch (e) {
      print(e.message);
    }
    field(arg(27)) == '' ? print('no') : print('no');
  }

  // The function reads its own field before the arguments change it.
  void change() {
    field = (x) => 'before $x';
    print(field((() {
      field = (x) => 'after $x';
      return arg(28);
    })()));
    print(field(29));
  }
}

const _callable = Callable();

extension Generic<T> on List<T> {
  String Function(T) get describe {
    print('get describe');
    return (x) => '$T $x';
  }

  List<T> Function(T) get wrap => (x) => <T>[x];

  void each() {
    for (final x in this) print(describe(x));
    print(wrap(first));
    print(map((x) => describe(x)).toList());
  }
}

void main() {
  final a = A();
  a.inClass();
  try {
    a.run();
  } on StateError catch (e) {
    print(e.message);
  }
  a.change();
  <int>[1, 2].each();
  <String>['a'].each();
}
