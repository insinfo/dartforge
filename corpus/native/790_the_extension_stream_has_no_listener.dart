// Read the listener getter and call postEvent directly and through a tear-off.
// No listener skips encoding an unencodable payload. Check every protected
// stream, the precedence for _Echo, underscore rejection and case sensitivity.
import 'dart:developer' as dev;

void main() {
  print(dev.extensionStreamHasListener);
  final payload = <String, Object>{'value': Object()};
  dev.postEvent('default', payload);
  print(payload.length);
  final post = dev.postEvent;
  for (final name in [
    'Extension', 'custom', 'vm', '', 'VM', 'Isolate', 'Debug', 'GC',
    '_Echo', 'HeapSnapshot', 'Logging', 'Timeline', 'Profiler', '_private'
  ]) {
    try {
      post('event', payload, stream: name);
      print('$name accepted ${payload.length}');
    } on ArgumentError catch (e) {
      print('${e.name} ${e.invalidValue} ${e.message}');
    }
  }
}
