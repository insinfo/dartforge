import 'dart:async';
import 'dart:ffi';

// A `Pointer` keeps no type argument at run time: it passes any `is Pointer<X>`. The type
// written in the program still chooses `value`, `[]`, `ref`, `+` and `sizeOf`.
typedef Notify = Void Function(Pointer<Int8>, Int32);
typedef Same = Pointer<Int32> Function(Pointer<Int8>);

final class Node extends Struct {
  external Pointer<Int16> data;
  external Pointer<Node> next;
}

Type typeOf<T extends NativeType>(Pointer<T> p) => T;

void show(String name, Object? p) {
  print('$name ${p.runtimeType} ${p is Pointer<Int32>} ${p is Pointer<NativeFunction<Same>>} ${p is Pointer<Never>}');
}

Pointer<Int32> same(Pointer<Int8> p) {
  show('argument', p);
  return p.cast();
}

final _lib = DynamicLibrary.process();
final _malloc = _lib.lookupFunction<Pointer<Void> Function(IntPtr), Pointer<Void> Function(int)>('malloc');
final _free = _lib.lookupFunction<Void Function(Pointer<Void>), void Function(Pointer<Void>)>('free');

Future<void> main() async {
  final Object a = Pointer<Int8>.fromAddress(8);
  show('fromAddress', a);
  print((a as Pointer<Int32>).address);
  show('nullptr', nullptr);
  final Object? none = null;
  print([none is Pointer<Int8>, none is Pointer<Int8>?, 8 is Pointer<Int8>, [a] is List<Pointer<Int32>>]);

  final memory = _malloc(64);
  show('returned', memory);
  show('cast', memory.cast<Double>());
  show('lookup', _lib.lookup<NativeFunction<Void Function()>>('free'));

  final shorts = memory.cast<Int16>();
  for (var i = 0; i < 8; i++) {
    shorts[i] = -i;
  }
  print([(shorts + 3).value, shorts.elementAt(5).value, (shorts + 1).address - shorts.address]);
  show('added', shorts + 1);
  print([typeOf(shorts), typeOf(memory), typeOf(memory.cast<Uint8>())]);

  final pointers = Pointer<Pointer<Int16>>.fromAddress(memory.address + 16);
  pointers[0] = shorts + 2;
  show('value', pointers.value);
  show('index', pointers[0]);
  print([pointers.value.value, pointers[0][1]]);

  final node = Pointer<Node>.fromAddress(memory.address + 32);
  node.ref.data = shorts + 4;
  node.ref.next = node;
  show('field', node.ref.data);
  show('next', node.ref.next);
  print([node.ref.data.value, node.ref.next.ref.data[1], node.ref.next == node]);

  final items = <Pointer<Int32>>[];
  final List<Object> wide = items;
  wide.add(shorts);
  print([items.length, items.first == shorts, items.first.hashCode == shorts.hashCode]);
  try {
    wide.add('text');
  } on TypeError {
    print('rejected');
  }

  final back = Pointer.fromFunction<Same>(same);
  show('result', back.asFunction<Pointer<Int32> Function(Pointer<Int8>)>()(memory.cast()));

  final local = NativeCallable<Notify>.isolateLocal((Pointer<Int8> p, int n) => show('local $n', p));
  local.nativeFunction.asFunction<void Function(Pointer<Int8>, int)>()(memory.cast(), 1);
  show('nativeFunction', local.nativeFunction);
  local.close();

  final done = Completer<void>();
  final listener = NativeCallable<Notify>.listener((Pointer<Int8> p, int n) {
    show('listener $n', p);
    try {
      wide.add(p);
      print([items.length, items.last.address == memory.address]);
    } on TypeError {
      print('rejected');
    }
    done.complete();
  });
  listener.nativeFunction.asFunction<void Function(Pointer<Int8>, int)>()(memory.cast(), 2);
  await done.future;
  listener.close();
  _free(memory);
}
