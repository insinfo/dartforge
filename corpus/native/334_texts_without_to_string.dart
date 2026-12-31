// `Error.safeToString` and `Object.toString` describe a value without running its
// `toString`, with the texts of the VM: a list, a map and a set by their class
// and length, a record by its fields, a typed list by its class.
import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:developer';
import 'dart:ffi';
import 'dart:io';
import 'dart:isolate';
import 'dart:math';
import 'dart:typed_data';

class A {
  int x = 1;
  @override
  String toString() => 'mine';
}

class G<T> {}

enum E { a, b }

class N implements List<int> {
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

class LB<T> extends ListBase<T> {
  final List<T> l = [];
  @override
  int get length => l.length;
  @override
  set length(int n) => l.length = n;
  @override
  T operator [](int i) => l[i];
  @override
  void operator []=(int i, T v) => l[i] = v;
}

extension type X(List<int> l) {}
Iterable<int> sy() sync* {
  yield 1;
}

int f(int a, {String? b}) => a;
void p(String n, Object? o) => print(
    '$n: ${Error.safeToString(o).replaceAll(RegExp('0x[0-9a-f]+'), '0x').replaceAll(RegExp('@[0-9]+'), '@')}');

class _Map {}

class M<K> {}

void more() {
  p('native finalizer', NativeFinalizer(nullptr));
  p('user _Map', _Map());
  p('rec', (
    UserTag('u'),
    'l\n',
    #a,
    RegExp('a'),
    Uint8List(2),
    [1].add,
    1 << 62,
    double.nan,
    double.infinity,
    -0.0,
    1e21,
    List<int>,
    M<int>(),
    StackTrace.fromString('q')
  ));
  p('rec const', const (<int>[1], <int>{1}, <int, int>{1: 1}, Type));
  p('ptr', Pointer<Int8>.fromAddress(255));
  p('ptr rec', (Pointer<Int8>.fromAddress(4096), 1));
  p('rec in rec', (a: (b: 1, 2), c: null));
  p('re', RegExp('x\u{1F600}', multiLine: true, dotAll: true, unicode: true));
  p('lone', ('\uD800', 1));
  final s = {1, 2, 3}..remove(1);
  p('set', s);
  s.add(9);
  p('set', s);
  s.clear();
  p('set', s);
  p('from', Map.of({1: 2}));
  p('fromKeys', Map.fromIterable([1, 2]));
  p('toSet', [1, 1].toSet());
  p('null in list', List<int?>.filled(2, null));
  print(ArgumentError.value({1: 2}, 'm', 'bad'));
  print(ArgumentError.value((1, 'x')));
  print(RangeError.value(3));
  try {
    ([1] as dynamic).foo(1, [2], a: {3: 4});
  } catch (e) {
    print(e);
  }
  try {
    (Uint8List(3) as dynamic).foo = ByteData(1);
  } catch (e) {
    print(e);
  }
}

void main() {
  more();
  p('growable', [1, 2]);
  p('growable empty', <String>[]);
  p('fixed', List.filled(3, 0));
  p('unmodifiable', List.unmodifiable([1, 2]));
  p('const', const [1, 2, 3]);
  p('of doubles', [1.5]);
  p('nested', [
    [1]
  ]);
  p('unmodifiable view', UnmodifiableListView([1]));
  p('list base', LB<int>());
  p('N', N());
  p('X', X([1]));
  p('map', {1: 2});
  p('map empty', {});
  p('map 2', {'a': 1, 'b': 2});
  p('const map', const {1: 2, 3: 4});
  p('identity', Map.identity());
  p('hash map', HashMap());
  p('linked', LinkedHashMap(equals: (a, b) => a == b, hashCode: (a) => 1));
  p('splay', SplayTreeMap());
  p('unmodifiable map', Map.unmodifiable({1: 2}));
  p('view map', UnmodifiableMapView({1: 2}));
  final m = {1: 2, 2: 3, 4: 5};
  m.remove(1);
  p('map after remove', m);
  p('set', {1, 2});
  p('const set', const {1, 2});
  p('hash set', HashSet());
  p('identity set', Set.identity());
  p('splay set', SplayTreeSet<int>());
  p('record', (1, 2));
  p('record named', (1, a: 'x', b: [1]));
  p('record empty', ());
  p('record nested', ((1, 2), null, 'a"b', 1.0, true, {1: 2}, A(), int));
  p('const record', const (1, x: 2));
  p('record of closure', (f, main));
  p('record 1', (1,));
  p('A', A());
  p('G', G());
  p('G<int>', G<int>());
  p('G<List<int>>', G<List<int>>());
  p('enum', E.a);
  p('Object', Object());
  p('int', 1);
  p('big', 1 << 62);
  p('double', 1.0);
  p('nan', double.nan);
  p('bool', true);
  p('null', null);
  p('string', 'a\nb"\\\u0007\u2028\x00');
  p('string d', r'$a');
  p('Type', int);
  p('Type l', List<int>);
  p('Type r', (1, 2).runtimeType);
  p('Type f', f.runtimeType);
  p('symbol', #a);
  p('symbol2', #a.b);
  p('symbol op', #+);
  p('symbol set', const Symbol('x='));
  p('closure', () => 1);
  p('f', f);
  p('tear', [1].add);
  p('ctor', G<int>.new);
  p('static', int.tryParse);
  p('getter tear', A().toString);
  p('Uint8List', Uint8List(2));
  p('Int32List', Int32List(3));
  p('Float64List', Float64List(1));
  p('Uint8 view', Uint8List.view(Uint8List(8).buffer, 1, 2));
  p('sublist view', Uint16List.sublistView(Uint8List(8)));
  p('unmod', Uint8List(2).asUnmodifiableView());
  p('ByteData', ByteData(2));
  p('ByteData unmod', ByteData(2).asUnmodifiableView());
  p('buffer', Uint8List(2).buffer);
  p('Float32x4', Float32x4(1, 2, 3, 4));
  p('Int32x4', Int32x4(1, 2, 3, 4));
  p('Float64x2', Float64x2(1, 2));
  p('Float32x4List', Float32x4List(2));
  p('ClampedList', Uint8ClampedList(1));
  p('RegExp', RegExp('a.b', caseSensitive: false));
  p('match', RegExp('a').firstMatch('a'));
  p('matches', RegExp('a').allMatches('a'));
  p('str match', 'a'.matchAsPrefix('a'));
  p('runes', 'abc'.runes);
  p('codeUnits', 'ab'.codeUnits);
  p('sbuf', StringBuffer('a'));
  p('stack', StackTrace.fromString('zz'));
  p('DateTime', DateTime.utc(2000));
  p('Duration', Duration(seconds: 1));
  p('Uri', Uri.parse('http://a/b'));
  p('Uri data', Uri.parse('data:,a'));
  p('BigInt', BigInt.from(5));
  p('Random', Random(1));
  p('Stopwatch', Stopwatch());
  p('Expando', Expando<int>('n'));
  p('WeakReference', WeakReference(A()));
  p('Finalizer', Finalizer<int>((_) {}));
  p('Future', Future.value(1));
  p('Completer', Completer<int>());
  p('Stream', Stream.fromIterable([1]));
  p('controller', StreamController<int>());
  p('Zone', Zone.root);
  p('sync*', sy());
  p('mapped', [1].map((x) => x));
  p('where', [1].where((x) => true));
  p('iterator', [1].iterator);
  p('take', [1].take(1));
  p('reversed', [1].reversed);
  p('generate', Iterable.generate(1));
  p('empty', Iterable.empty());
  p('keys', {1: 2}.keys);
  p('entry', {1: 2}.entries.first);
  p('Queue', Queue());
  p('ListQueue', ListQueue<int>());
  p('asMap', [1].asMap());
  p('cast', [1].cast<num>());
  p('ReceivePort', () {
    final r = ReceivePort();
    r.close();
    return r;
  }());
  p('RawReceivePort', () {
    final r = RawReceivePort();
    r.close();
    return r;
  }());
  p('SendPort', () {
    final r = ReceivePort();
    r.close();
    return r.sendPort;
  }());
  p('Capability', Capability());
  p('Transferable', TransferableTypedData.fromList([Uint8List(1)]));
  p('Pointer', nullptr);
  p('Pointer<Int8>', Pointer<Int8>.fromAddress(0));
  p('DynLib', DynamicLibrary.process());
  p('utf8', utf8);
  p('File', File('a'));
  p('tag', UserTag('u'));
  p('Isolate', Isolate.current);
  p('StateError', StateError('a'));
  p('Exception', Exception('a'));
  p('FormatException', FormatException('a'));
  p('Error', Error());
  try {
    (null as dynamic).foo();
  } catch (e) {
    p('NSM', e);
  }
  try {
    ('a' as dynamic) as int;
  } catch (e) {
    p('TypeError', e);
  }
  print(const (1, 2));
  print((1, a: 'x'));
  print(ByteData(2));
  print([ByteData(2), Uint8List(2).buffer]);
  print(Uint8List(2).buffer);
  print(Uint8List(2));
  print(Float32x4List(1));
  print(Float32x4(1, 2, 3, 4));
  print(ByteData.view(Uint8List(4).buffer, 1));
  print(ByteData(2).asUnmodifiableView());
  print(ByteData.sublistView(Uint8List(3)));
  print(
      '${ByteData(2)} ${ByteData(2).runtimeType} ${Uint8List(1).buffer.runtimeType}');
}
