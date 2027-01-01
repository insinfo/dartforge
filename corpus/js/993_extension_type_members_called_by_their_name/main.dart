// As in 992, for extension types: a member that holds a function, called by its name alone
// inside the extension type. Its getters and static fields are read before the arguments.
int arg(int x) {
  print('arg $x');
  return x;
}

class Callable {
  const Callable();

  String call(Object? x, {int n = 0}) => 'callable $x $n';
}

class A {
  final int id;
  A(this.id);

  String Function(Object?) get inherited {
    print('get inherited');
    return (x) => 'inherited $x of $id';
  }

  String method(Object? x) => 'method $x of $id';
}

extension type Plain(int id) {
  static String Function(Object?) field = (x) => 'field $x';
  static final Function dynamicField = (x, {n}) => 'dynamicField $x $n';
  static late final String Function(Object?) lateField = _make();
  static const Callable constant = Callable();

  static String Function(Object?) _make() {
    print('make');
    return (x) => 'lateField $x';
  }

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

  static String staticMethod(Object? x) => 'staticMethod $x';

  String Function(Object?, [int]) get own {
    print('get own');
    return (x, [y = 7]) => 'own $x $y of $id';
  }

  Callable get object {
    print('get object');
    return Callable();
  }

  dynamic get untyped {
    print('get untyped');
    return (x) => 'untyped $x';
  }

  T Function<T>(T) get ownGeneric {
    print('get ownGeneric');
    return <T>(T x) {
      print(T);
      return x;
    };
  }

  String method(Object? x) => 'method $x of $id';

  static void statics() {
    print(field(arg(1)));
    print(getter(arg(2)));
    print(staticMethod(arg(3)));
    print([4, 5].map((x) => getter(arg(x))).toList());
  }

  void run() {
    print(field(arg(1)));
    field = (x) => 'changed $x';
    print(field(arg(2)));
    print(dynamicField(arg(3), n: arg(4)));
    print(lateField(arg(5)));
    print(lateField(arg(6)));
    print(constant(arg(7), n: arg(8)));
    print(getter(arg(9)));
    print(generic<num>(arg(10)));
    print(generic(arg(11)));
    print(staticMethod(arg(12)));
    print(own(arg(13)));
    print(own(arg(14), arg(15)));
    print(this.own(arg(16)));
    print(object(arg(17), n: arg(18)));
    print(untyped(arg(19)));
    print(ownGeneric<num>(arg(20)));
    print(ownGeneric(arg(21)));
    print(method(arg(22)));
    print(own.call(arg(23)));
    print((own)(arg(24)));
    final later = () => '${own(arg(25))} ${getter(arg(26))} ${field(arg(27))}';
    print(later());
    String local(int x) => '${own(arg(x))} ${method(arg(x))} ${object(arg(x))}';
    print(local(28));
    print([29].map((x) => [x + 1].map((y) => own(arg(y))).first).first);
  }

  void change() {
    field = (x) => 'before $x';
    print(field((() {
      field = (x) => 'after $x';
      return arg(31);
    })()));
    print(field(32));
  }

  Future<void> later() async {
    Future<int> wait(int x) async {
      await null;
      return arg(x);
    }

    print(own(await wait(33)));
    print(object(await wait(34)));
    print(getter(await wait(35)));
    print(field(await wait(36)));
  }
}

extension type Box<T>(List<T> items) {
  String Function(T) get describe {
    print('get describe');
    return (x) => '$T $x';
  }

  List<T> Function(T) get wrap => (x) => <T>[x];

  void each() {
    for (final x in items) print(describe(x));
    print(wrap(items.first));
    print(items.map((x) => describe(x)).toList());
  }
}

// A member of the representation type, which the extension type implements.
extension type Over(A a) implements A {
  String Function(Object?) get own {
    print('get own');
    return (x) => 'own $x of $id';
  }

  void run() {
    print(inherited(arg(1)));
    print(own(arg(2)));
    print(method(arg(3)));
    print((() => inherited(arg(4)))());
  }
}

// A member of another extension type.
extension type Above(Plain p) implements Plain {
  void run() {
    print(own(arg(1)));
    print(object(arg(2)));
    print((() => own(arg(3)))());
  }
}

// A getter of an extension on the extension type, by its name alone.
extension on Over {
  String Function(Object?) get beside {
    print('get beside');
    return (x) => 'beside $x of $id';
  }

  void more() {
    print(beside(arg(5)));
    print(own(arg(6)));
    print(inherited(arg(7)));
  }
}

Future<void> main() async {
  Plain.statics();
  final p = Plain(1);
  p.run();
  p.change();
  await p.later();
  Box<int>([1, 2]).each();
  Box<String>(['a']).each();
  Over(A(2)).run();
  Over(A(2)).more();
  Above(Plain(3)).run();
}
