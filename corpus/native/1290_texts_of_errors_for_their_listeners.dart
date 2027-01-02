// What the listeners of the errors of an isolate receive: a list of two elements, with the
// text of the error and that of its trace.

import 'dart:isolate';

class Text {
  const Text(this.text);
  final String Function() text;

  @override
  String toString() => text();
}

class Trace implements StackTrace {
  const Trace(this.text);
  final String Function() text;

  @override
  String toString() => text();
}

/// A text whose code catches an error of its own.
String catches() {
  try {
    throw StateError('inner');
  } catch (e, trace) {
    return '$e ${'$trace'.contains('outer')}';
  }
}

String says(String what) {
  print('called for $what');
  return what;
}

final errors = <void Function()>[
  () => throw 'text',
  () => throw 'a\u0000b',
  () => throw 'a\uD800b',
  () => throw 7,
  () => throw 1.5,
  () => throw true,
  () => throw [1, 'x'],
  () => throw (1, name: 'x'),
  () => throw Text(() => 'a\u0000b'),
  () => throw Text(() => 'spaces  \n'),
  () => throw Text(() => throw 'no text'),
  () => throw Text.new,
  () => Error.throwWithStackTrace(Text(catches), Trace(() => 'outer')),
  () => Error.throwWithStackTrace(Text(() => says('the error')), Trace(() => says('the trace'))),
  () => Error.throwWithStackTrace('error', Trace(() => throw 'no trace')),
  () => Error.throwWithStackTrace('error', Trace(() => 'a\u0000b')),
  () => Error.throwWithStackTrace('error', StackTrace.fromString('a trace  \n')),
  () => Error.throwWithStackTrace('error', StackTrace.empty),
];

String shown(Object? v) {
  final text = '$v';
  if (text.startsWith('#0')) return 'a trace';
  final units = text.codeUnits.map((c) => c < 32 || c > 126 ? '{$c}' : String.fromCharCode(c));
  return '<${units.join()}>';
}

void main() {
  final port = RawReceivePort();
  port.handler = (Object? message) {
    if (message is List) {
      print('${shown(message[0])} ${shown(message[1])}');
      if (message[0] == 'text') {
        // Any element goes in, and no more than two.
        print('${message.length} ${message is List<String>} ${message is List<String?>}');
        message[0] = 1;
        try {
          message.add(3);
        } on UnsupportedError {
          print('$message'.startsWith('[1, '));
        }
      }
    }
    if (errors.isEmpty) {
      port.close();
      Isolate.current
        ..removeErrorListener(port.sendPort)
        ..setErrorsFatal(true);
      // The one that ends the program takes no code of it to be written.
      throw 1.5;
    }
    errors.removeAt(0)();
  };
  Isolate.current
    ..setErrorsFatal(false)
    ..addErrorListener(port.sendPort);
  port.sendPort.send(null);
}
