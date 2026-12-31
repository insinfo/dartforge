// A class with a `noSuchMethod` that implements a class of the SDK receives
// there every member it does not declare, also the ones that are concrete in the
// SDK (`Iterable.fold`, `Duration.inDays`, `StringBuffer.write`): the members of
// an implemented class are only its interface.
import 'dart:async';
import 'dart:collection';

class Mock {
  @override
  dynamic noSuchMethod(Invocation i) {
    final named = i.namedArguments.entries.map((e) => '${e.key}:${e.value}');
    print('  ${i.memberName} ${i.typeArguments} '
        '${i.positionalArguments.map((a) => a is Function ? 'function' : a)} $named');
    return switch (i.memberName) {
      #length || #inDays => 7,
      #isEmpty || #isBroadcast || #isNegative => true,
      #fold => 9,
      #toList => <int>[1, 2],
      #join => 'joined',
      #where => const <int>[4],
      #first => 5,
      #iterator => const <int>[8].iterator,
      #drain => Future<int>.value(3),
      #keys => const ['k'],
      #putIfAbsent => 'absent',
      #abs => const Duration(days: 3),
      _ => null,
    };
  }
}

class FakeIterable extends Mock implements Iterable<int> {}

class FakeStream extends Mock implements Stream<int> {}

class FakeList extends Mock implements ListBase<int> {}

class FakeDuration extends Mock implements Duration {
  @override
  int get inHours => 11;
}

class FakeBuffer extends Mock implements StringBuffer {}

class FakeMap<K> extends Mock implements MapBase<K, String> {}

/// The interface comes through a class of the program.
abstract class Numbers implements Iterable<int> {}

class FakeNumbers extends Mock implements Numbers {
  @override
  int get first => 1;
}

/// The forwarders of the superclass serve the subclass, which overrides one.
class MoreNumbers extends FakeNumbers {
  @override
  int get length => 42;
}

/// Everything concrete comes from the mixin: nothing is forwarded.
class Whole extends Mock with ListMixin<int> implements List<int> {
  @override
  int length = 2;
  @override
  int operator [](int i) => i;
  @override
  void operator []=(int i, int v) {}
}

void check(String label, Object? Function() body) {
  try {
    print('$label: ${body()}');
  } catch (error) {
    print('$label: ${error is TypeError ? 'TypeError' : 'other error'}');
  }
}

void main() {
  final iterable = FakeIterable();
  final Iterable<int> typed = iterable;
  final dynamic untyped = iterable;
  check('own type', () => iterable.length);
  check('interface', () => typed.length);
  check('dynamic', () => untyped.length);
  check('generic', () => typed.fold<int>(1, (a, b) => a));
  check('generic dynamic', () => untyped.fold<int>(1, (int a, int b) => a));
  check('default argument',
      () => '${typed.toList()} ${typed.toList(growable: false)}');
  check('optional argument', () => '${typed.join()} ${typed.join('-')}');
  check('returned iterable', () => typed.where((x) => true));
  check('for', () {
    for (final x in typed) {
      print(x);
    }
    return null;
  });

  final Stream<int> stream = FakeStream();
  check('stream getter', () => stream.isBroadcast);
  check('stream method', () => stream.drain<int>(3) is Future<int>);

  final list = FakeList();
  final List<int> typedList = list;
  final dynamic untypedList = list;
  check('list length', () => typedList.length);
  check('list setter', () => typedList.length = 4);
  check('list dynamic setter', () => untypedList.length = 5);
  check('list setter alone', () => typedList.first = 6);
  check('list store', () => typedList[1] = 8);
  check('list add', () {
    typedList.add(3);
    untypedList.add(4);
    return null;
  });

  final duration = FakeDuration();
  final Duration typedDuration = duration;
  check(
      'duration',
      () =>
          '${typedDuration.inDays} ${typedDuration.isNegative} ${typedDuration.inHours}');
  check('duration result', () => duration.abs().inDays);

  final StringBuffer buffer = FakeBuffer();
  check('buffer', () {
    buffer.write('x');
    buffer.writeAll([1, 2], ',');
    buffer.clear();
    return buffer.length;
  });

  final Map<String, String> map = FakeMap<String>();
  check('map', () => '${map.keys.first} ${map.putIfAbsent('a', () => 'b')}');
  check('map store', () => map['a'] = 'b');
  check('map lookup', () => map['a']);

  final Iterable<int> numbers = FakeNumbers();
  check('through a program class', () => '${numbers.length} ${numbers.first}');
  final Iterable<int> more = MoreNumbers();
  check('subclass', () => '${more.length} ${more.first} ${more.isEmpty}');
  check('mixin', () => '${Whole()} ${Whole().fold<int>(0, (a, b) => a + b)}');
  // `Object` answers these.
  check(
      'object members',
      () =>
          '${iterable == typed} ${duration.hashCode == duration.hashCode} ${'$buffer'.length > 3}');
}
