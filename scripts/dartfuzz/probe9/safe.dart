// The text of objects of the VM's own classes without the `toString` of the class.
import 'dart:collection';
import 'dart:typed_data';
import 'dart:isolate';
import 'dart:developer';

class P {}

void main() {
  final l = Uint8List(3);
  final list = <String, Object?>{
    'data': ByteData(4),
    'data view': ByteData.view(l.buffer, 1),
    'read-only data': ByteData(4).asUnmodifiableView(),
    'buffer': l.buffer,
    'u8': l,
    'u8 view': Uint8List.view(l.buffer, 1),
    'u8 sublist view': Uint8List.sublistView(l, 1),
    'u8 read-only': l.asUnmodifiableView(),
    'i8': Int8List(1), 'c8': Uint8ClampedList(1), 'i16': Int16List(1), 'u16': Uint16List(1),
    'i32': Int32List(1), 'u32': Uint32List(1), 'i64': Int64List(1), 'u64': Uint64List(1),
    'f32': Float32List(1), 'f64': Float64List(1),
    'f32x4': Float32x4List(1), 'i32x4': Int32x4List(1), 'f64x2': Float64x2List(1),
    'f32x4 value': Float32x4(1, 2, 3, 4), 'i32x4 value': Int32x4(1, 2, 3, 4), 'f64x2 value': Float64x2(1, 2),
    'f32 view': Float32List.view(Uint8List(8).buffer),
    'growable': <int>[1, 2], 'fixed': List<int>.filled(2, 0), 'const list': const <int>[1], 'unmodifiable': List<int>.unmodifiable([1]),
    'objects': <P>[P()], 'empty': [], 'dynamic': <dynamic>[1],
    'map': <int, int>{1: 2}, 'const map': const <int, int>{1: 2}, 'hash map': HashMap<int, int>(), 'set': <int>{1}, 'const set': const <int>{1},
    'iterable': [1, 2].map((x) => x), 'queue': ListQueue<int>(),
    'string': 'a"b', 'int': 1, 'double': 1.5, 'big': 1 << 62, 'negative zero': -0.0, 'nan': double.nan, 'bool': true, 'null': null,
    'BigInt': BigInt.from(3), 'type': int, 'generic type': List<int>, 'symbol': #a, 'private symbol': #_a,
    'record': (1, 2), 'named record': (1, a: 'x'), 'closure': (int x) => x, 'top': main, 'static': int.parse, 'tear-off': l.elementAt,
    'object': Object(), 'plain': P(), 'regexp': RegExp('a+'), 'match': RegExp('a').firstMatch('a'),
    'date': DateTime.utc(2020), 'duration': Duration(seconds: 1), 'uri': Uri.parse('a:b'),
    'buffer text': StringBuffer('x'), 'stopwatch': Stopwatch(), 'weak': WeakReference(P()), 'expando': Expando<int>('n'),
    'finalizer': Finalizer<int>((_) {}), 'capability': Capability(), 'user tag': UserTag('t'),
    'error': StateError('x'), 'exception': Exception('x'), 'type error': _typeError(), 'range error': RangeError(3),
    'stack': StackTrace.empty, 'future': Future.value(1), 'stream': Stream.empty(), 'iterator': [1].iterator, 'runes': 'ab'.runes,
    'sync star': _gen(), 'transferable': 0,
  };
  list.forEach((k, v) => print('$k: ${Error.safeToString(v).replaceAll(RegExp(r'\d{4,}'), 'N')} | ${'$v'.replaceAll(RegExp(r'\d{4,}'), 'N').split('\n').first}'));
}

Iterable<int> _gen() sync* { yield 1; }
Object _typeError() { try { return (1 as dynamic) as String; } catch (e) { return e; } }
