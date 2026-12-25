// The private names that `noSuchMethod` gets, from two libraries (JS62).
import 'other.dart';

abstract class Interface {
  Symbol get _field;
  set _field(Symbol value);
  void _method({Symbol key = #_field});
}

class Recorder {
  Symbol? lastSetter;

  @override
  dynamic noSuchMethod(Invocation call) {
    final name = call.memberName;
    if (call.isGetter) {
      print('getter: ${name == #_field} ${name == Symbol("_field")} $name');
    } else if (call.isSetter) {
      print('setter: ${name == lastSetter} ${name == #_field} ${name == Symbol("_field=")} ${call.positionalArguments.single == #_field}');
      lastSetter = name;
    } else {
      final args = call.namedArguments;
      print('method: ${name == #_method} ${args[#key] == #_field} ${args[#_label]} ${args[Symbol("_label")]}');
    }
    return #_field;
  }
}

class Forwarder extends Recorder implements Interface {}

void main() {
  final f = Forwarder();
  f._method();
  f._field;
  f._field = #_field;
  f._field = #_field;
  print('forwarded setter name: ${f.lastSetter}');
  dynamic r = Recorder();
  r._method(key: #_field, _label: 42);
  r._field;
  r._field = #_field;
  r._field = #_field;
  callFromOther(r);
}
