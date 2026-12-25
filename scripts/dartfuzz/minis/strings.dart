// What each class of the VM writes: by toString(), by interpolation, by Error.safeToString and in a list.
import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:developer' show UserTag;
import 'dart:ffi' as ffi;
import 'dart:isolate';
import 'dart:math';
import 'dart:typed_data';

class A<T> { T? x; void m(int a, {String? b}) {} static int s(int a) => a; }
enum E { a }
final class N extends LinkedListEntry<N> {}
extension type W(int i) {}
class L extends ListBase<int> {
  int length = 1;
  int operator [](int i) => 7;
  void operator []=(int i, int v) {}
}
Iterable<int> gen() sync* { yield 1; }
Stream<int> agen() async* { yield 1; }
Future<int> fut() async => 1;
T id<T>(T x) => x;

void show(String name, Object? Function() make) {
  String text(String Function(Object?) f) {
    try { return f(make()).split('\n').first; } catch (e) { return 'throws ${e.runtimeType}'; }
  }
  final all = [text((v) => v.toString()), text((v) => '$v'), text(Error.safeToString), text((v) => '${[v]}')];
  print('$name | ${all[0]}${all[1] == all[0] ? '' : ' | interpolated ${all[1]}'}${all[2] == all[0] ? '' : ' | safe ${all[2]}'}${all[3] == '[${all[0]}]' ? '' : ' | list ${all[3]}'}');
}

void main() {
  final u8 = Uint8List.fromList([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
  final typed = <String, TypedData Function()>{
    'Uint8List': () => u8, 'Int8List': () => Int8List(2), 'Uint8ClampedList': () => Uint8ClampedList(2),
    'Int16List': () => Int16List(2), 'Uint16List': () => Uint16List(2), 'Int32List': () => Int32List(2), 'Uint32List': () => Uint32List(2),
    'Int64List': () => Int64List(2), 'Uint64List': () => Uint64List(2), 'Float32List': () => Float32List(2), 'Float64List': () => Float64List(2),
    'Float32x4List': () => Float32x4List(1), 'Int32x4List': () => Int32x4List(1), 'Float64x2List': () => Float64x2List(1),
    'ByteData': () => ByteData(2), 'ByteData.view': () => ByteData.view(u8.buffer, 1), 'ByteData.sublistView': () => ByteData.sublistView(u8, 1, 3),
    'ByteData unmodifiable': () => ByteData(2).asUnmodifiableView(),
    'Uint8List.view': () => Uint8List.view(u8.buffer, 1), 'Uint8List unmodifiable': () => u8.asUnmodifiableView(),
    'Int8List.view': () => Int8List.view(u8.buffer, 1), 'Int16List.view': () => Int16List.view(u8.buffer, 2), 'Int32List.view': () => Int32List.view(u8.buffer, 4),
    'Int64List.view': () => Int64List.view(u8.buffer, 8), 'Float32List.view': () => Float32List.view(Float32List(4).buffer, 4), 'Float64List.view': () => Float64List.view(Float64List(4).buffer, 8),
    'Int64List unmodifiable': () => Int64List(2).asUnmodifiableView(), 'Float64List unmodifiable': () => Float64List(2).asUnmodifiableView(),
  };
  typed.forEach((n, f) { show(n, f); show('$n buffer', () => f().buffer); });
  show('buffer unmodifiable', () => u8.asUnmodifiableView().buffer);
  show('Float32x4', () => Float32x4(1, 2, 3, 4)); show('Int32x4', () => Int32x4(1, 2, 3, 4)); show('Float64x2', () => Float64x2(1, 2));
  show('Endian.little', () => Endian.little); show('Endian.big', () => Endian.big); show('BytesBuilder', () => BytesBuilder());
  show('int', () => 1); show('mint', () => 1 << 62); show('double', () => 1.5); show('-0.0', () => -0.0); show('NaN', () => double.nan); show('bool', () => true); show('null', () => null);
  show('String', () => 'a'); show('Symbol', () => #a); show('Symbol()', () => Symbol('b')); show('Type', () => A<int>); show('Type fn', () => id.runtimeType);
  show('BigInt', () => BigInt.two << 80); show('RegExp', () => RegExp('a+')); show('RegExp flags', () => RegExp('a', caseSensitive: false, multiLine: true, unicode: true, dotAll: true));
  show('Match', () => RegExp('a').firstMatch('a')); show('allMatches', () => RegExp('a').allMatches('a')); show('String match', () => 'a'.matchAsPrefix('a')); show('String allMatches', () => 'a'.allMatches('aa'));
  show('Runes', () => 'ab'.runes); show('RuneIterator', () => 'ab'.runes.iterator); show('codeUnits', () => 'ab'.codeUnits); show('StringBuffer', () => StringBuffer('x'));
  show('closure', () => () => 1); show('closure args', () => (int a, {required String b}) => a); show('tear-off', () => A<int>().m); show('static tear-off', () => A.s); show('ctor tear-off', () => A<int>.new);
  show('generic fn', () => id); show('instantiated', () { int Function(int) f = id; return f; }); show('print', () => print);
  show('list', () => [1]); show('const list', () => const [1]); show('fixed list', () => List.filled(1, 0)); show('unmodifiable list', () => List.unmodifiable([1])); show('UnmodifiableListView', () => UnmodifiableListView([1])); show('ListBase', () => L());
  show('map', () => {1: 2}); show('const map', () => const {1: 2}); show('unmodifiable map', () => Map.unmodifiable({1: 2})); show('SplayTreeMap', () => SplayTreeMap()..[1] = 2); show('HashMap', () => HashMap()..[1] = 2);
  show('identity map', () => Map.identity()); show('MapEntry', () => MapEntry(1, 2)); show('keys', () => {1: 2}.keys); show('values', () => {1: 2}.values); show('entries', () => {1: 2}.entries); show('MapView', () => MapView({1: 2}));
  show('set', () => {1}); show('const set', () => const {1}); show('HashSet', () => HashSet()..add(1)); show('SplayTreeSet', () => SplayTreeSet()..add(1)); show('Queue', () => Queue()..add(1)); show('DoubleLinkedQueue', () => DoubleLinkedQueue()..add(1)); show('LinkedList', () => LinkedList<N>());
  show('list iterator', () => [1].iterator); show('map iterator', () => {1: 2}.keys.iterator); show('set iterator', () => {1}.iterator); show('u8 iterator', () => u8.iterator); show('where', () => [1].where((_) => true)); show('map()', () => [1].map((x) => x)); show('reversed', () => [1].reversed); show('sync*', () => gen()); show('sync* iterator', () => gen().iterator); show('cast', () => <num>[1].cast<int>()); show('empty', () => Iterable.empty()); show('generate', () => Iterable.generate(2)); show('asMap', () => [1].asMap());
  show('object', () => Object()); show('A<int>', () => A<int>()); show('A', () => A()); show('enum', () => E.a); show('extension type', () => W(1)); show('record', () => (1, a: 'b')); show('record type', () => (1, a: 'b').runtimeType);
  show('Future', () => fut()); show('Future.value', () => Future.value(1)); show('Completer', () => Completer<int>()); show('SyncCompleter', () => Completer<int>.sync()); show('Stream', () => agen()); show('StreamController', () => StreamController<int>()); show('broadcast', () => StreamController<int>.broadcast()); show('controller.stream', () => StreamController<int>().stream); show('subscription', () => Stream.fromIterable([1]).listen(null)); show('Timer', () => Timer(Duration.zero, () {})); show('Zone', () => Zone.root); show('Zone.current', () => Zone.current);
  show('Expando', () => Expando<int>('n')); show('Expando no name', () => Expando()); show('WeakReference', () => WeakReference<Object>(u8)); show('Finalizer', () => Finalizer<int>((_) {})); show('Stopwatch', () => Stopwatch()); show('Random', () => Random(1)); show('Random.secure', () => Random.secure()); show('Point', () => Point(1, 2)); show('Rectangle', () => Rectangle(1, 2, 3, 4)); show('DateTime', () => DateTime.utc(2020)); show('Duration', () => Duration(seconds: 1)); show('Uri', () => Uri.parse('http://a/b')); show('Uri data', () => Uri.parse('data:,a').data);
  show('StackTrace.empty', () => StackTrace.empty); show('StackTrace.fromString', () => StackTrace.fromString('x')); show('Error', () => Error()); show('StateError', () => StateError('x')); show('Exception', () => Exception('x')); show('FormatException', () => FormatException('x')); show('RangeError', () => RangeError.range(1, 2, 3)); show('OutOfMemoryError', () => OutOfMemoryError()); show('StackOverflowError', () => StackOverflowError());
  show('TypeError', () { try { return (1 as dynamic) as String; } catch (e) { return e; } }); show('NoSuchMethodError', () { try { return (1 as dynamic).foo(); } catch (e) { return e; } }); show('Invocation', () => Invocation.method(#a, [1])); show('AsyncError', () => AsyncError(1, StackTrace.empty)); show('TimeoutException', () => TimeoutException('x'));
  show('utf8', () => utf8); show('utf8.encoder', () => utf8.encoder); show('json', () => json); show('JsonEncoder', () => JsonEncoder()); show('base64', () => base64); show('LineSplitter', () => LineSplitter()); show('HtmlEscape', () => HtmlEscape()); show('JsonUnsupported', () { try { return jsonEncode(Object()); } catch (e) { return e; } });
  show('Capability', () => Capability()); show('ReceivePort', () { final p = ReceivePort(); p.close(); return p; }); show('RawReceivePort', () { final p = RawReceivePort(); p.close(); return p; }); show('SendPort', () { final p = RawReceivePort(); p.close(); return p.sendPort; }); show('TransferableTypedData', () => TransferableTypedData.fromList([u8])); show('Isolate', () => Isolate.current);
  show('Pointer', () => ffi.Pointer<ffi.Int8>.fromAddress(16)); show('Pointer null', () => ffi.nullptr); show('UserTag', () => UserTag('t')); show('Deprecated', () => Deprecated('x')); show('override', () => override); show('pragma', () => pragma('x')); show('proxy', () => identityHashCode);
}
