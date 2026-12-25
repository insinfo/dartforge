// A dynamic call that passes type arguments to a function that takes another number of them throws a
// `NoSuchMethodError` in the VM, after the arguments: also for a function read from a field or a getter.
void check(String name, Object? Function() f) {
  try {
    print('$name: ${f()}');
  } on NoSuchMethodError {
    print('$name: NoSuchMethodError');
  } catch (e) {
    print('$name: ${'$e'.split('\n').first}');
  }
}

int one() => 1;
T same<T>(T x) => x;
Type typeOf<T>() => T;
Type numberOf<T extends num>() => T;
(Type, Type) two<A, B extends A>() => (A, B);

class Holder {
  dynamic f;
  Holder(this.f);
  dynamic get g => f;
  static dynamic s = one;
  int m() => 2;
  T k<T>(T x) => x;
}

class Call {
  int call() => 7;
}

class GenericCall {
  Type call<T>() => T;
}

class Loose {
  @override
  noSuchMethod(Invocation i) => '${i.memberName} ${i.typeArguments}';
}

extension on int {
  int plain() => this;
  Type of<T>() => T;
}

void main() {
  dynamic o = one, id = same, t = typeOf, n = numberOf, pair = two;
  dynamic call = Call(), generic = GenericCall(), closure = () => 3, open = <T>() => T;
  final int Function(int) fixed = same;
  check('one', () => o());
  check('one<int>', () => o<int>());
  check('one.call<int>', () => o.call<int>());
  check('Function one<int>', () => (one as Function)<int>());
  check('same<int>', () => id<int>(1));
  check('same<int, int>', () => id<int, int>(1));
  check('same', () => id(1));
  check('typeOf', () => t());
  check('typeOf<String>', () => t<String>());
  check('typeOf<int, int>', () => t<int, int>());
  check('typeOf.call<int, int>', () => t.call<int, int>());
  check('numberOf<String>', () => n<String>());
  check('numberOf<int>', () => n<int>());
  check('two<num>', () => pair<num>());
  check('two<num, int>', () => pair<num, int>());
  check('two', () => pair());
  check('fixed<int>', () => (fixed as dynamic)<int>(1));
  check('fixed', () => (fixed as dynamic)(1));
  check('closure<int>', () => closure<int>());
  check('open<int>', () => open<int>());
  check('open<int, int>', () => open<int, int>());
  check('object<int>', () => call<int>());
  check('object', () => call());
  check('generic object<int>', () => generic<int>());
  check('generic object<int, int>', () => generic<int, int>());
  check('object.call taken<int>', () => (call.call as dynamic)<int>());
  dynamic holder = Holder(one);
  check('field<int>', () => holder.f<int>());
  check('getter<int>', () => holder.g<int>());
  check('getter', () => holder.g());
  check('static<int>', () => Holder.s<int>());
  check('method<int>', () => holder.m<int>());
  check('method taken<int>', () => (holder.m as dynamic)<int>());
  check('method taken<int, int>', () => (holder.k as dynamic)<int, int>(1));
  holder.f = typeOf;
  check('field of a generic function', () => holder.f<int>());
  check('getter of a generic function', () => holder.g<String>());
  check('getter of a generic function, two', () => holder.g<int, int>());
  holder.f = GenericCall();
  check('field of a callable object', () => holder.f<int>());
  check('field of a callable object, two', () => holder.f<int, int>());
  check('no function', () => (1 as dynamic)<int>());
  check('loose', () => (Loose() as dynamic).x<int, String>(1));
  check('loose call', () => (Loose() as dynamic)<int>());
  check('extension', () => (5.plain as dynamic)<int>());
  check('extension, generic', () => (5.of as dynamic)<int>());
  check('extension, two', () => (5.of as dynamic)<int, int>());
  dynamic add = <int>[].add, map = <int>[1].map;
  check('add<int>', () => add<int>(1));
  check('map<int>', () => map<int>((int x) => x));
  check('map<int, int>', () => map<int, int>((int x) => x));
  final log = <String>[];
  check('order', () => o<int>(log.add('argument') as dynamic));
  print(log);
  for (var i = 0; i < 3; i++) {
    dynamic f = i.isEven ? one : typeOf;
    check('round $i', () => f<int>());
  }
}
