// N117. The ways out of a body that only native code has: a callback that C
// calls, the result of a C function, a message and the result of an isolate.
import 'dart:async';
import 'dart:ffi';
import 'dart:isolate';

class C {
  final int n;
  const C(this.n);
}

typedef IntC = Int32 Function(Int32);
typedef IntD = int Function(int);
typedef DoubleC = Double Function(Int32);
typedef DoubleD = double Function(int);
typedef BoolC = Bool Function(Int32);
typedef BoolD = bool Function(int);
typedef PointerC = Pointer<Int32> Function(Int32);
typedef PointerD = Pointer<Int32> Function(int);
typedef HandleC = Handle Function(Handle, Pointer<Void>, Size);
typedef HandleD = Object Function(Object, Pointer<Void>, int);
typedef HandleOfInt = Handle Function(Int32);
typedef ObjectOfInt = Object Function(int);

dynamic held;
const List<Object?> wrong = <Object?>[
  'text',
  <int>[1],
  1,
  1.5,
  true,
  null
];

int intOf(int _) => held;
double doubleOf(int _) => held;
bool boolOf(int _) {
  return held;
}

Pointer<Int32> pointerOf(int _) => held;

Object objectOf(int _) => held ?? 'null';

void t(String name, Object? Function() f, dynamic right) {
  final out = <String>[];
  for (final x in <dynamic>[...wrong, right]) {
    held = x;
    try {
      out.add('${f()}');
    } on TypeError {
      out.add('TypeError');
    }
  }
  print('$name: ${out.join(', ')}');
}

Future<void> later(
    String name, Future<Object?> Function(dynamic) f, dynamic right) async {
  final out = <String>[];
  for (final x in <dynamic>[...wrong, right]) {
    try {
      out.add('${await f(x)}');
    } on TypeError {
      out.add('TypeError');
    } on RemoteError {
      out.add('RemoteError');
    }
  }
  print('$name: ${out.join(', ')}');
}

Future<void> main() async {
  // A wrong value is an error in the callback: C gets the exceptional value.
  final i = Pointer.fromFunction<IntC>(intOf, 99).asFunction<IntD>();
  t('callback, int', () => i(0), 7);
  final d = Pointer.fromFunction<DoubleC>(doubleOf, 99.5).asFunction<DoubleD>();
  t('callback, double', () => d(0), 7.5);
  final b = Pointer.fromFunction<BoolC>(boolOf, false).asFunction<BoolD>();
  t('callback, bool', () => b(0), true);
  final p = Pointer.fromFunction<PointerC>(pointerOf).asFunction<PointerD>();
  t('callback, pointer', () => p(0).address, Pointer<Int32>.fromAddress(16));
  int local(int _) => held;
  final c = NativeCallable<IntC>.isolateLocal(local, exceptionalReturn: 99);
  final cf = c.nativeFunction.asFunction<IntD>();
  t('local function as a callback', () => cf(0), 7);
  c.close();

  // The same object comes back from C, as an `Object` and as a `C`.
  final o = DynamicLibrary.process().lookupFunction<HandleC, HandleD>('memcpy');
  t('object out of C', () {
    final C c = o(held ?? 'null', nullptr, 0) as dynamic;
    return c.n;
  }, const C(7));
  final h =
      Pointer.fromFunction<HandleOfInt>(objectOf).asFunction<ObjectOfInt>();
  t('callback, object', () => (h(0) as C).n, const C(7));

  await later('Isolate.run', (x) async => (await Isolate.run<C>(() => x)).n,
      const C(7));
  await later('Isolate.run, async',
      (x) async => (await Isolate.run<C>(() async => x)).n, const C(7));
  await later('message', (x) async {
    final port = ReceivePort();
    port.sendPort.send(x);
    final C c = await port.first;
    return c.n;
  }, const C(7));
  await later('callback of a port', (x) async {
    final done = Completer<int>();
    final port = RawReceivePort();
    port.handler = (dynamic m) {
      port.close();
      try {
        final C c = m;
        done.complete(c.n);
      } on TypeError {
        done.complete(-1);
      }
    };
    port.sendPort.send(x);
    return done.future;
  }, const C(7));
}
