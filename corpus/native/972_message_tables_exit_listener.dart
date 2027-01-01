// The response of `addOnExitListener`.
import 'dart:isolate';

/// A map and a set whose keys are lists, which have no hash code of their own: the copy has to make their
/// indices again. This message only takes objects of the SDK.
List<Object> tables() {
  final map = {for (var i = 0; i < 40; i++) [i]: i};
  final set = {for (var i = 0; i < 40; i++) [i]};
  return [map, set, [...map.keys, ...set]];
}

String check(Object? message) {
  final [Map map, Set set, List keys] = message as List;
  var found = 0;
  for (final key in keys) {
    if (map[key] == (key as List)[0]) found++;
    if (set.contains(key)) found++;
  }
  return '$found of ${keys.length}, ${map.remove(keys[5])}, ${set.remove(keys[45])}, ${map.length}, ${set.length}';
}

void entry(Object? message) {}

void main() async {
  final port = RawReceivePort();
  port.handler = (Object? message) {
    print('on exit: ${check(message)}');
    port.close();
  };
  final isolate = await Isolate.spawn(entry, null, paused: true);
  isolate.addOnExitListener(port.sendPort, response: tables());
  isolate.resume(isolate.pauseCapability!);
}
