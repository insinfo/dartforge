// Every kind of object whose state the runtime keeps in more than its fields (a hash, a
// mark of a late field, an Expando entry, a trace, a native attachment, a canonical
// instance) in a message: to a port of the same isolate, to another isolate in a closure,
// and back from another isolate with `Isolate.exit`. A kind that enters the runtime with a
// table of its own gets a line here.
//
// Not here: the tables by identity, which the VM does not index again (`939`), `sync*`,
// whose refusal by `Isolate.exit` names an object of the VM (`333` has the others), and a
// `WeakReference` without its target, which the next collection decides.
import 'dart:async';
import 'dart:convert';
import 'dart:developer';
import 'dart:ffi';
import 'dart:io';
import 'dart:isolate';
import 'dart:math';
import 'dart:typed_data';

final allocate = DynamicLibrary.process().lookupFunction<Pointer<Void> Function(IntPtr), Pointer<Void> Function(int)>('malloc');

class G<T> {
  T? x;
  Type get t => T;
}

class Maker {
  static T make<T>(T x) => x;
}

T same<T>(T x) => x;

final pointer = Pointer<Int32>.fromAddress(32);

extension on int {
  int plus(int o) => this + o;
}

class S {
  int v = 3;
  int get(int x) => x + v;
}

class Sub extends S {
  int Function(int) get up => super.get;
}

class Late {
  late int written;
  late final int once;
  late int? empty;
  late final int lazy = 4;
}

class Constant {
  const Constant(this.x);
  final int x;
}

class Shared {
  Shared(this.l);
  final List<int> l;
}

final class P extends Struct {
  @Int32()
  external int a;
  @Double()
  external double b;
}

class MyError extends Error {
  MyError(this.list);
  final List<int> list;
}

class Wrapper {
  Wrapper(this.trace);
  final StackTrace trace;
}

// The first line (the VM writes the way to the object below it), without the numbers of
// the private libraries and the addresses.
String text(Object? o) => '$o'.split('\n').first.replaceAll(RegExp(r'@\d+|0x[0-9a-f]+'), '');

Future<void> check(String name, Object? Function() make, Object? Function(Object?) use) async {
  String run(Object? v) {
    try {
      return text(use(v));
    } catch (e) {
      return 'throws ${text(e)}';
    }
  }

  final here = make();
  print('$name: ${run(here)}');
  for (final way in ['send', 'isolate', 'exit']) {
    String result;
    try {
      switch (way) {
        case 'send':
          final port = ReceivePort();
          try {
            port.sendPort.send(here);
            result = run(await port.first);
          } finally {
            port.close();
          }
        case 'isolate':
          final another = make();
          result = await Isolate.run(() => run(another));
        default:
          result = run(await Isolate.run(make));
      }
    } catch (e) {
      // The VM writes the way to the object above the reason in the error of
      // `Isolate.exit`, and below it in the others.
      result = '${e.runtimeType} ${e is RemoteError ? text('$e'.split('\n').last).replaceFirst('Invalid argument: ', '') : text(e)}';
    }
    print('  $way $result');
  }
}

Future<void> main() async {
  final key = S();
  await check('generic instance', () => G<List<int>>(), (v) => '${(v as G).t} ${v.runtimeType}');
  await check('generic list', () => <Map<String, int>>[], (v) => v.runtimeType);
  await check('generic closure', () => same<int>, (v) => '${v.runtimeType} ${v == same<int>}');
  await check('instantiated ctor', () => G<int>.new, (v) => '${v.runtimeType} ${(v as Function)().runtimeType}');
  await check('generic function', () => same, (v) => '${v.runtimeType} ${(v as Function)<int>(3)}');
  await check('closure', () => (int a, {String b = 'x'}) => '$a$b', (v) => '${v.runtimeType} ${(v as Function)(1)}');
  await check('tear-off', () => S().get, (v) => '${v.runtimeType} ${(v as Function)(1)}');
  await check('super tear-off', () => Sub().up, (v) => '${v.runtimeType} ${(v as Function)(1)}');
  await check('extension tear-off', () => 4.plus, (v) => '${v.runtimeType} ${(v as Function)(1)}');
  await check('expando', () {
    final e = Expando<int>('n');
    e[key] = 5;
    return [e, key];
  }, (v) => '${((v as List)[0] as Expando)[v[1]]} ${v[0]}');
  await check('weak reference', () => [WeakReference(key), key], (v) => identical(((v as List)[0] as WeakReference).target, v[1]));
  await check('finalizer', () => Finalizer<int>((_) {}), (v) => v.runtimeType);
  await check('native finalizer', () => NativeFinalizer(nullptr), (v) => v.runtimeType);
  await check('pointer', () => Pointer<Int32>.fromAddress(16), (v) => (v as Pointer<Int32>).address);
  await check('same pointer', () => [pointer, identityHashCode(pointer), pointer], (v) => '${identityHashCode((v as List)[0]) == v[1]} ${identical(v[0], v[2])}');
  await check('regexp', () => RegExp('a(b)', caseSensitive: false)..hasMatch('xab'), (v) => (v as RegExp).firstMatch('xAB')?.group(1));
  await check('match', () => RegExp('a(b)').firstMatch('xab'), (v) => (v as RegExpMatch).group(1));
  await check('buffer', () => StringBuffer('a')..write(1), (v) => (v as StringBuffer)..write(2));
  await check('stack trace', () {
    try {
      throw 'x';
    } catch (e, s) {
      return s;
    }
  }, (v) => (v as StackTrace).toString().contains('main') || v.toString().isNotEmpty);
  await check('thrown error', () {
    try {
      throw StateError('x');
    } catch (e) {
      return e;
    }
  }, (v) => '${(v as Error)} ${v.stackTrace.toString().isNotEmpty}');
  await check('error not thrown', () => StateError('x'), (v) => (v as Error).stackTrace);
  await check('stopwatch', () => (Stopwatch()..start()..stop()..reset()), (v) => (v as Stopwatch).elapsedMicroseconds);
  await check('random', () => Random(3), (v) => (v as Random).nextInt(100));
  await check('secure random', () => Random.secure(), (v) => (v as Random).nextInt(1));
  await check('unmodifiable', () => List<int>.unmodifiable([1]), (v) => '${v.runtimeType} ${(v as List).first}');
  await check('unmodifiable bytes', () => Uint8List.fromList([1, 2]).asUnmodifiableView(), (v) => '${(v as Uint8List)[1]} ${v.runtimeType}');
  await check('byte data view', () => ByteData.sublistView(Uint8List.fromList([1, 2, 3]), 1), (v) => (v as ByteData).getUint8(0));
  await check('simd', () => Int32x4List.fromList([Int32x4(1, 2, 3, 4)]), (v) => (v as Int32x4List)[0].w);
  await check('transferable', () => TransferableTypedData.fromList([Uint8List(3)]), (v) => (v as TransferableTypedData).runtimeType);
  await check('timer', () => Timer(Duration.zero, () {}), (v) => v.runtimeType);
  await check('stream', () => Stream.fromIterable([1]), (v) => v.runtimeType);
  await check('controller', () => StreamController<int>(), (v) => v.runtimeType);
  await check('receive port', () => RawReceivePort()..close(), (v) => v.runtimeType);
  await check('send port', () => (ReceivePort()..close()).sendPort, (v) => v.runtimeType);
  await check('capability', () => Capability(), (v) => v.runtimeType);
  await check('user tag', () => UserTag('t'), (v) => (v as UserTag).label);
  await check('enum', () => FileMode.read, (v) => identical(v, FileMode.read));
  await check('symbol', () => #abc, (v) => '${identical(v, #abc)} $v');
  await check('type', () => G<int>, (v) => '${v == G<int>} $v');
  await check('record', () => (1, a: 'b'), (v) => '$v ${v.runtimeType} ${v == (1, a: 'b')}');
  await check('bigint', () => BigInt.two.pow(100), (v) => '$v ${v == BigInt.two.pow(100)}');
  await check('uri', () => Uri.parse('http://a.b/c?d=e#f')..pathSegments, (v) => '$v ${(v as Uri).queryParameters}');
  await check('datetime', () => DateTime.utc(2020), (v) => v);
  await check('directory', () => Directory('/a'), (v) => (v as Directory).path);
  await check('iterator', () => [1, 2].iterator..moveNext(), (v) => '${(v as Iterator).current} ${v.moveNext()} ${v.current}');
  await check('lazy map', () => [1, 2].map((x) => x + 1), (v) => (v as Iterable).toList());
  await check('json', () => jsonDecode('{"a":{"b":[1]}}'), (v) => '$v ${v.runtimeType}');
  await check('const', () => const Constant(1), (v) => identical(v, const Constant(1)));
  await check('string', () => 'é${1}', (v) => '$v ${identical('a', 'a')}');
  await check('late', () => Late()..written = 0..once = 1..empty = null, (v) {
    final l = v as Late;
    String again;
    try {
      l.once = 2;
      again = 'twice';
    } catch (e) {
      again = text(e);
    }
    return '${l.written} ${l.once} ${l.empty} ${l.lazy} $again';
  });
  await check('late not written', () => Late(), (v) => (v as Late).written);
  await check('identity hash', () {
    final o = Object();
    return [o, {o: 1}];
  }, (v) {
    final [o as Object, map as Map] = v as List;
    return '${map[o]} ${o.hashCode == o.hashCode}';
  });
  StackTrace caught() {
    try {
      throw 'x';
    } catch (e, s) {
      return s;
    }
  }

  await check('identical generic tear-off', () => same<int>, (v) => '${identical(v, same<int>)} ${v == same<int>} ${v.hashCode == same<int>.hashCode}');
  await check('identical static generic', () => Maker.make<int>, (v) => '${identical(v, Maker.make<int>)} ${v == Maker.make<int>}');
  await check('identical ctor', () => G<int>.new, (v) => '${identical(v, G<int>.new)} ${v == G<int>.new}');
  await check('identical tear-off', () => same, (v) => '${identical(v, same)} ${v == same} ${v.hashCode == same.hashCode}');
  await check('identical record', () => const (1, 2), (v) => identical(v, const (1, 2)));
  await check('identical list', () => const [1, 'a'], (v) => identical(v, const [1, 'a']));
  await check('identical map', () => const {'a': 1}, (v) => '${identical(v, const {'a': 1})} ${(v as Map)['a']}');
  await check('identical type', () => G<List<int>>, (v) => '${identical(v, G<List<int>>)}');
  await check('nested types', () => <Object>[<(int, {String a})>[], <void Function(int)>{}, <G<G<int>>?, Never>{}], (v) => (v as List).map((e) => e.runtimeType).toList());
  final trace = caught();
  final lines = trace.toString().split('\n').length;
  await check('trace', () => trace, (v) => (v as StackTrace).toString().split('\n').length == lines);
  final error = MyError([1]);
  try {
    throw error;
  } catch (_) {}
  final errorLines = error.stackTrace.toString().split('\n').length;
  await check('error', () => error, (v) => '${(v as MyError).list} ${v.stackTrace.toString().split('\n').length == errorLines}');
  await check('wrapped trace', () => Wrapper(trace), (v) => (v as Wrapper).trace.toString().split('\n').length == lines);
  await check('trace from text', () => StackTrace.fromString('abc'), (v) => v);
  await check('struct pointer', () => (allocate(64).cast<P>())..ref.a = 5..ref.b = 2.5, (v) => '${(v as Pointer<P>).ref.a} ${v.ref.b} ${(v + 1).address - v.address}');
  await check('struct', () => ((allocate(64).cast<P>())..ref.a = 6).ref, (v) => '${(v as P).a}');
  await check('struct create', () => Struct.create<P>()..a = 7, (v) => '${(v as P).a}');
  await check('external bytes', () => (allocate(64).cast<Uint8>()..[0] = 9).asTypedList(4), (v) => '${(v as Uint8List)[0]} ${v.length}');
  await check('native callable', () => NativeCallable<Void Function()>.listener(() {})..close(), (v) => v.runtimeType);
  await check('process library', () => DynamicLibrary.process(), (v) => v.runtimeType);
  await check('c function', () => DynamicLibrary.process().lookupFunction<Int32 Function(Int32), int Function(int)>('abs'), (v) => (v as int Function(int))(-3));
  final dir = Directory.systemTemp.createTempSync('dartforge_side');
  final file = File('${dir.path}/a')..writeAsStringSync('abc');
  await check('file', () => file, (v) => (v as File).readAsStringSync());
  await check('random access file', () => file.openSync(), (v) => (v as RandomAccessFile).readByteSync());
  await check('stat', () => file.statSync(), (v) => (v as FileStat).size);
  await check('zlib filter', () => RawZLibFilter.deflateFilter(), (v) => v.runtimeType);
  await check('security context', () => SecurityContext(), (v) => v.runtimeType);
  await check('http client', () => HttpClient()..close(), (v) => v is HttpClient);
  await check('address', () => InternetAddress.loopbackIPv4, (v) => (v as InternetAddress).address);
  await check('stdin', () => stdin, (v) => v.runtimeType);
  await check('current zone file system error', () => FileSystemException('m', 'p', const OSError('e', 2)), (v) => v);
  await check('codec', () => utf8, (v) => '${identical(v, utf8)} ${(v as Utf8Codec).decode([65])}');
  await check('encoder sink', () => json.encoder, (v) => (v as JsonEncoder).convert([1]));
  await check('regexp matches', () => RegExp(r'(?<n>\d)').allMatches('a1b2'), (v) => (v as Iterable<RegExpMatch>).map((m) => m.namedGroup('n')).toList());
  await check('string iterator', () => 'a😀b'.runes.iterator..moveNext()..moveNext(), (v) => '${(v as RuneIterator).current} ${v.currentSize}');
  await check('growable', () => List<int>.generate(3, (i) => i)..add(4), (v) => (v as List<int>)..add(5)..length);
  await check('growable of doubles', () => <double>[1.5]..add(2), (v) => '${(v as List<double>)..add(5)}');
  await check('fixed', () => List<int?>.filled(2, null), (v) => (v as List<int?>)..add(1));
  await check('ints', () => [1 << 62, -(1 << 62), 1 << 30, -1, 0], (v) => v);
  await check('doubles', () => [double.nan, -0.0, double.infinity, 5e-324], (v) => v);
  await check('two byte string', () => 'ação\u{1F600}', (v) => '${(v as String).length} ${v == 'ação\u{1F600}'} ${v.hashCode == 'ação\u{1F600}'.hashCode}');
  await check('shared parts', () {
    final l = [1];
    return [l, l, l.iterator, Shared(l)];
  }, (v) => '${identical((v as List)[0], v[1])}');
  await check('typed data sharing', () {
    final b = Uint8List(8);
    return [b, b.buffer, ByteData.sublistView(b, 2), Uint8List.sublistView(b, 2)];
  }, (v) {
    final l = v as List;
    (l[0] as Uint8List)[3] = 7;
    return '${(l[1] as ByteBuffer).asUint8List()[3]} ${(l[2] as ByteData).getUint8(1)} ${(l[3] as Uint8List)[1]} ${identical((l[3] as Uint8List).buffer, l[1])}';
  });
  try {
    dir.deleteSync(recursive: true);
  } on FileSystemException {
    // The file that `Isolate.run` opened stays open, and Windows does not delete it.
    if (!Platform.isWindows) rethrow;
  }
}
