import 'private_symbols/other.dart';

abstract class Interface {
  Symbol get _value;
  set _value(Object value);
  void _read({Symbol key = #_value});
}

class Recorder {
  Symbol? setter;

  @override
  dynamic noSuchMethod(Invocation call) {
    final name = call.memberName;
    if (call.isSetter) {
      print([name == #_value, name == const Symbol('_value='), name == setter]);
      setter = name;
    } else if (call.isGetter) {
      print([name, name == #_value, name == other]);
    } else {
      print([name == #_read, call.namedArguments[#key] == #_value]);
    }
    return #_value;
  }
}

class Forwarder extends Recorder implements Interface {}

void main() {
  const table = {other: 1, #_value: 2, Symbol('_value'): 3};
  print([table[other], table[#_value], table[const Symbol('_value')]]);
  print(identical(const [#_value], const [other]));
  print(identical(const [(#_value, key: #value)], nested));
  print(identical(#value, shared));
  print(qualified == #_a.b);
  print(switch (other) { #_value => 'local', other => 'other', _ => '?' });

  final f = Forwarder();
  f._read();
  f._value;
  f._value = 1;
  dynamic r = Recorder();
  r._read(key: #_value);
  r._value;
  r._value = 2;
  r._value = 3;
  invoke(r);
}
