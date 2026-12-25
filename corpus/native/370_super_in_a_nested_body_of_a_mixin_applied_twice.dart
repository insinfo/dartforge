// `super` in a closure, a local function, an `async` or a generator body of a mixin
// applied twice is that of the application the member belongs to.
class Base {
  String get name => 'base';
  String add(String s) => '$s.';
  set last(String s) => print('last $s');
}

mixin M on Base {
  @override
  String get name => (() => '<${super.name}>')();

  @override
  String add(String s) {
    String local(String t) => super.add('$t+');
    return [s].map((x) => local(x)).map((x) => super.add('$x-')).first;
  }

  @override
  set last(String s) {
    void write() => super.last = '$s!';
    write();
  }

  Future<String> later() async {
    await null;
    final a = super.name;
    await null;
    return '$a ${await Future(() => super.add('f'))}';
  }

  Iterable<String> all() sync* {
    yield super.name;
    yield* [super.add('g')].map((s) => super.add(s));
  }

  Stream<String> stream() async* {
    yield super.name;
    yield super.add('s');
  }

  Object nested() {
    final f = super.add;
    return () => () => '${super.name} ${f('t')}';
  }
}

class Once extends Base with M {}

class Twice extends Base with M, M {}

class Thrice extends Twice with M {
  @override
  String get name => 'thrice ${super.name}';
}

Future<void> main() async {
  for (final o in <M>[Once(), Twice(), Thrice()]) {
    print('${o.name} ${o.add('a')}');
    o.last = 'x';
    print(await o.later());
    print(o.all().toList());
    print(await o.stream().toList());
    print((o.nested() as dynamic)()());
  }
}
