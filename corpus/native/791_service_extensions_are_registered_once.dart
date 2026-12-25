// Use different capturing handlers, equal method text in a fresh string,
// case-sensitive names, and an invalid prefix. A child may reuse its parent's
// name without disturbing the parent's registration. An
// executable of `dart compile exe` registers nothing, so there a repeated name
// is accepted; the production profile does the same.
import 'dart:developer';
import 'dart:isolate';

String register(String name) {
  try {
    registerExtension(name, (method, parameters) async {
      return ServiceExtensionResponse.result('["$name"]');
    });
    return '$name registered';
  } on ArgumentError catch (e) {
    return '$name ${e.message}';
  }
}

String child() => register('ext.one');

Future<void> main() async {
  print(register('ext.one'));
  print(register('ext.two'));
  print(register(String.fromCharCodes('ext.one'.codeUnits)));
  print(register('ext.One'));
  print(register('invalid'));
  print(await Isolate.run(child));
  print(register('ext.one'));
}
