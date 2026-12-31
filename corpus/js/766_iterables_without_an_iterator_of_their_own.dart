// ddc-wrong: with dartdevc 3.6.2 and 3.14.5 a class that inherits `iterator` from a superclass or a mixin that is not an Iterable cannot be iterated (UP103); the VM and dart2js iterate it.
// Every way for a class to have the `iterator` of an `Iterable`: written in it,
// inherited, brought by a mixin or forwarded to `noSuchMethod`. A spread, a loop
// and a generator must read it.
import 'dart:collection';

class Mock {
  @override
  dynamic noSuchMethod(Invocation i) =>
      i.memberName == #iterator ? <int>[1, 2].iterator : null;
}

/// `iterator` is a forwarder to `noSuchMethod`.
class Forwarded extends Mock implements Iterable<int> {}

class Below extends Forwarded {}

class Holder extends Mock {
  Iterator<int> get iterator => <int>[3, 4].iterator;
}

/// The superclass has an `iterator` and is not an `Iterable`.
class Inherited extends Holder implements Iterable<int> {}

mixin Source implements Iterable<int> {
  @override
  Iterator<int> get iterator => <int>[5, 6].iterator;
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

class Mixed with Source {}

class Alias = Object with Source;

mixin class Plain {
  Iterator<int> get iterator => <int>[7].iterator;
}

/// The mixin has an `iterator` and is not an `Iterable`.
class FromPlain extends Mock with Plain implements Iterable<int> {}

class WithSdkMixin extends Holder with IterableMixin<int> {}

abstract class Interface implements Iterable<int> {}

class Declared extends Interface {
  @override
  Iterator<int> get iterator => <int>[8].iterator;
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

enum Values implements Iterable<int> {
  one;

  @override
  Iterator<int> get iterator => <int>[9].iterator;
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

Iterable<int> again(Iterable<int> x) sync* {
  for (final v in x) {
    yield v;
  }
}

Future<List<int>> later(Iterable<int> x) async {
  final out = <int>[];
  for (final v in x) {
    out.add(await Future.value(v));
  }
  return out;
}

Future<void> check(String name, Iterable<int> x) async {
  final text = StringBuffer(name);
  void part(String what, Object? Function() f) {
    try {
      text.write(' $what ${f()}');
    } catch (e) {
      text.write(' $what threw');
    }
  }

  part('for', () {
    var s = '';
    for (final v in x) {
      s += '$v,';
    }
    return s;
  });
  part('element', () => [for (final v in x) v * 2]);
  part('spread', () => [0, ...x]);
  part('set', () => {...x});
  part('generator', () => again(x).toList());
  part('of', () => List<int>.of(x));
  try {
    text.write(' later ${await later(x)}');
  } catch (e) {
    text.write(' later threw');
  }
  print(text);
}

Future<void> main() async {
  await check('forwarded', Forwarded());
  await check('below', Below());
  await check('inherited', Inherited());
  await check('mixed', Mixed());
  await check('alias', Alias());
  await check('from plain', FromPlain());
  await check('sdk mixin', WithSdkMixin());
  await check('declared', Declared());
  await check('enum', Values.one);
}
