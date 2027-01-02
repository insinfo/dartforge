import 'dart:async';
import 'dart:isolate';

class S<T> {
  bool has(Object? o) => o is T;
}

class P extends S<String> {}

final kept = <Object>[];

void probe((SendPort, List<Object>) message) {
  message.$1.send([
    for (final o in message.$2)
      '${o is S<int>} ${o is S<String>} ${o is S && o.has(1)} ${o.runtimeType}',
  ].join('; '));
}

Future<String> inAnotherIsolate(List<Object> objects) async {
  final port = ReceivePort();
  await Isolate.spawn(probe, (port.sendPort, objects));
  return await port.first as String;
}

bool asking = false;

void main() {
  print('main');
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

Future<void> tick() async {
  if (asking) return;
  asking = true;
  final answer = await inAnotherIsolate([...kept, P()]);
  asking = false;
  print('v2 $answer');
}
