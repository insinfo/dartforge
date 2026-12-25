// diverge-ddc: the development runtime registers an extension only with a debugger attached, and warns otherwise.
// prod-follows-vm: as in dart2js, it registers the extension.
import 'dart:developer' as developer;

Future<developer.ServiceExtensionResponse> handler(String method, Map<String, String> parameters) async =>
    developer.ServiceExtensionResponse.result('{}');

void register(String name) {
  try {
    developer.registerExtension(name, handler);
    print('$name: registered');
  } on ArgumentError catch (e) {
    print('$name: ${e.message}');
  }
}

void main() {
  register('ext.first.one');
  register('ext.first.two');
  register('without the prefix');
  print('end');
}
