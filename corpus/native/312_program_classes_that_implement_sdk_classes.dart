// A class of the program that implements a class of the SDK has none of its
// private members: SDK code that needs one gets `NoSuchMethodError`, never a
// field of the program's object, and never a write to one.
// @dart=2.19
import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:math';

mixin Fake {
  int a = 41, b = 42;
  Object? c = 'c';
  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
  String toString() => 'fake $a $b $c';
}

class Empty {
  const Empty();
  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

class FakeDuration with Fake implements Duration {}

class EmptyDuration extends Empty implements Duration {
  const EmptyDuration();
}

class Micro with Fake implements Duration {
  int get inMicroseconds => 7;
}

class SubDuration extends Duration {
  const SubDuration(int s) : super(seconds: s);
}

class FakeDate with Fake implements DateTime {}

class EmptyDate extends Empty implements DateTime {}

class FakeUri with Fake implements Uri {}

class FakeBig with Fake implements BigInt {}

class FakeWatch with Fake implements Stopwatch {}

class FakeBuffer with Fake implements StringBuffer {}

class FakeExpando with Fake implements Expando<Object> {}

class FakeError with Fake implements Error {}

class FakeArgumentError with Fake implements ArgumentError {}

class FakeRange with Fake implements RangeError {}

class FakeList with Fake implements List<int> {}

class FakeMap with Fake implements Map<int, int> {}

class FakeSet with Fake implements Set<int> {}

class FakeHashMap with Fake implements HashMap<int, int> {}

class FakeTree with Fake implements SplayTreeMap<int, int> {}

class FakeTreeSet with Fake implements SplayTreeSet<int> {}

class FakeQueue with Fake implements ListQueue<int> {}

class FakeLinked with Fake implements DoubleLinkedQueue<int> {}

class FakeRunes with Fake implements Runes {}

class FakeEntry with Fake implements MapEntry<int, int> {}

class FakeRandom with Fake implements Random {}

class FakePoint with Fake implements Point<int> {}

class FakeRectangle with Fake implements Rectangle<int> {}

class FakeMatch with Fake implements Match {}

class FakeRegExp with Fake implements RegExp {}

class FakePattern with Fake implements Pattern {}

class FakeStream with Fake implements Stream<int> {}

class FakeFuture with Fake implements Future<int> {}

class FakeCompleter with Fake implements Completer<int> {}

class FakeController with Fake implements StreamController<int> {}

class FakeSink with Fake implements EventSink<int> {}

class FakeAsyncError with Fake implements AsyncError {}

class FakeZone with Fake implements Zone {}

class FakeSpec with Fake implements ZoneSpecification {}

class FakeCodec with Fake implements Codec<String, String> {}

class FakeConverter with Fake implements Converter<String, String> {}

class FakeStackTrace with Fake implements StackTrace {}

class FakeInvocation with Fake implements Invocation {}

class FakeSymbol with Fake implements Symbol {}

class FakeType with Fake implements Type {}

class FakeWeak with Fake implements WeakReference<Object> {}

class FakeIterator with Fake implements Iterator<int> {}

String shorten(Object? v) {
  final s = '$v'.split('\n').first;
  return s.length > 90 ? s.substring(0, 90) : s;
}

void t(String name, Object fake, Object? Function() f) {
  String r;
  try {
    r = shorten(f());
  } on NoSuchMethodError {
    r = 'NoSuchMethodError';
  } catch (e) {
    r = e is TypeError ? 'TypeError' : 'threw ${shorten(e)}';
  }
  print(fake is Empty ? '$name: $r' : '$name: $r | $fake');
}

void main() {
  const s = Duration(seconds: 1);
  for (final d in <Duration>[FakeDuration(), EmptyDuration(), Micro()]) {
    t('+', d, () => s + d);
    t('-', d, () => s - d);
    t('<', d, () => s < d);
    t('>', d, () => s > d);
    t('<=', d, () => s <= d);
    t('>=', d, () => s >= d);
    t('==', d, () => s == d);
    t('compareTo', d, () => s.compareTo(d));
    t('date.add', d, () => DateTime.utc(2020).add(d));
    t('date.subtract', d, () => DateTime.utc(2020).subtract(d));
    t('timer', d, () => Timer(d, () {}).cancel());
    t('sort', d, () => ([d, s, d]..sort()).length);
  }
  final sub = SubDuration(3);
  t('sub', '', () => [s + sub, sub - s, sub == Duration(seconds: 3), sub > s, sub.compareTo(s)]);
  final date = DateTime.utc(2020);
  for (final d in <DateTime>[FakeDate(), EmptyDate()]) {
    t('isBefore', d, () => date.isBefore(d));
    t('isAfter', d, () => date.isAfter(d));
    t('same', d, () => date.isAtSameMomentAs(d));
    t('date ==', d, () => date == d);
    t('date compareTo', d, () => date.compareTo(d));
    t('difference', d, () => date.difference(d));
  }
  final uri = Uri.parse('http://a/b?c#d');
  t('uri ==', FakeUri(), () => uri == FakeUri());
  t('resolveUri', FakeUri(), () => uri.resolveUri(FakeUri()));
  final simple = Uri.parse('x/y');
  t('resolveUri 2', FakeUri(), () => simple.resolveUri(FakeUri()));
  final big = FakeBig();
  t('big +', big, () => BigInt.two + big);
  t('big *', big, () => BigInt.two * big);
  t('big ~/', big, () => BigInt.two ~/ big);
  t('big ==', big, () => BigInt.two == big);
  t('big <', big, () => BigInt.two < big);
  t('big compareTo', big, () => BigInt.two.compareTo(big));
  t('big gcd', big, () => BigInt.two.gcd(big));
  t('big modPow', big, () => BigInt.two.modPow(big, BigInt.one));
  t('big &', big, () => BigInt.two & big);
  t('watch', FakeWatch(), () => FakeWatch().elapsed);
  t('buffer', FakeBuffer(), () => (StringBuffer()..write(FakeBuffer())).length);
  t('buffer 2', FakeBuffer(), () => StringBuffer(FakeBuffer()));
  t('expando', FakeExpando(), () => FakeExpando()[1]);
  for (final e in <Error>[FakeError(), FakeArgumentError(), FakeRange()]) {
    t('throw', e, () {
      try {
        throw e;
      } catch (x, st) {
        return '${identical(x, e)} ${st.toString().isNotEmpty}';
      }
    });
    t('throwWithStackTrace', e, () {
      try {
        Error.throwWithStackTrace(e, StackTrace.fromString('st'));
      } catch (x, st) {
        return '${identical(x, e)} $st';
      }
    });
    t('stackTrace', e, () => e.stackTrace);
    t('safeToString', e, () => Error.safeToString(e).startsWith('Instance of '));
  }
  final list = FakeList(), map = FakeMap(), set = FakeSet();
  t('addAll', list, () => <int>[1]..addAll(list));
  t('List.of', list, () => List<int>.of(list));
  t('List.from', list, () => List<int>.from(list));
  t('spread', list, () => [...list]);
  t('list +', list, () => [1] + list);
  t('list ==', list, () => [1] == list);
  t('setRange', list, () => [1, 2]..setRange(0, 1, list));
  t('setAll', list, () => [1, 2]..setAll(0, list));
  t('insertAll', list, () => [1, 2]..insertAll(0, list));
  t('fromCharCodes', list, () => String.fromCharCodes(list));
  t('utf8', list, () => utf8.decode(list));
  t('base64', list, () => base64.encode(list));
  t('join', list, () => [1, list].join(','));
  t('map addAll', map, () => <int, int>{1: 2}..addAll(map));
  t('Map.of', map, () => Map<int, int>.of(map));
  t('map spread', map, () => {...map});
  t('HashMap.of', map, () => HashMap<int, int>.of(map));
  t('SplayTreeMap.of', map, () => SplayTreeMap<int, int>.of(map));
  t('unmodifiable map', map, () => Map<int, int>.unmodifiable(map));
  t('HashMap.of 2', FakeHashMap(), () => HashMap<int, int>.of(FakeHashMap()));
  t('Map.of 2', FakeHashMap(), () => Map<int, int>.of(FakeHashMap()));
  t('SplayTreeMap.of 2', FakeTree(), () => SplayTreeMap<int, int>.of(FakeTree()));
  t('SplayTreeSet.of', FakeTreeSet(), () => SplayTreeSet<int>.of(FakeTreeSet()));
  t('Set.of', set, () => Set<int>.of(set));
  t('union', set, () => {1}.union(set));
  t('containsAll', set, () => {1}.containsAll(set));
  t('difference', set, () => {1}.difference(set));
  t('intersection', set, () => {1}.intersection(set));
  t('ListQueue.of', FakeQueue(), () => ListQueue<int>.of(FakeQueue()));
  t('queue addAll', FakeQueue(), () => ListQueue<int>()..addAll(FakeQueue()));
  t('linked addAll', FakeLinked(), () => DoubleLinkedQueue<int>()..addAll(FakeLinked()));
  t('runes', FakeRunes(), () => String.fromCharCodes(FakeRunes()));
  t('addEntries', FakeEntry(), () => <int, int>{}..addEntries([FakeEntry()]));
  t('shuffle', FakeRandom(), () => [1, 2, 3]..shuffle(FakeRandom()));
  t('point +', FakePoint(), () => Point(1, 2) + FakePoint());
  t('point ==', FakePoint(), () => Point(1, 2) == FakePoint());
  t('point distance', FakePoint(), () => Point(1, 2).distanceTo(FakePoint()));
  t('rect ==', FakeRectangle(), () => Rectangle(1, 2, 3, 4) == FakeRectangle());
  t('rect intersects', FakeRectangle(), () => Rectangle(1, 2, 3, 4).intersects(FakeRectangle()));
  t('split', FakePattern(), () => 'abc'.split(FakePattern()));
  t('split 2', FakeRegExp(), () => 'abc'.split(FakeRegExp()));
  t('replaceAll', FakeRegExp(), () => 'abc'.replaceAll(FakeRegExp(), ''));
  t('contains', FakeRegExp(), () => 'abc'.contains(FakeRegExp()));
  t('startsWith', FakePattern(), () => 'abc'.startsWith(FakePattern()));
  t('indexOf', FakePattern(), () => 'abc'.indexOf(FakePattern()));
  t('controller', FakeController(), () => FakeController().sink);
  t('Future.value', FakeFuture(), () => (Future<int>.value(FakeFuture())..ignore()) is Future<int>);
  t('completer', FakeCompleter(), () => FakeCompleter().isCompleted);
  t('async error', FakeAsyncError(), () => FakeAsyncError().error);
  t('fork', FakeSpec(), () => Zone.current.fork(specification: FakeSpec()));
  t('zone run', FakeZone(), () => FakeZone().run(() => 1));
  t('fuse', FakeCodec(), () => json.fuse(FakeCodec()).encode(1));
  t('codec', FakeCodec(), () => FakeCodec().encode('a'));
  t('converter', FakeConverter(), () => utf8.decoder.fuse(FakeConverter()).convert([65]));
  t('chain', FakeStackTrace(), () {
    try {
      Error.throwWithStackTrace('x', FakeStackTrace());
    } catch (x, st) {
      return '$x $st';
    }
  });
  t('invocation', FakeInvocation(), () => NoSuchMethodError.withInvocation(1, FakeInvocation()) is Error);
  t('symbol ==', FakeSymbol(), () => #a == FakeSymbol());
  t('type ==', FakeType(), () => int == FakeType());
  t('weak', FakeWeak(), () => FakeWeak().target);
  t('iterator', FakeIterator(), () => FakeIterator().moveNext());
}
