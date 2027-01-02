// A mixin whose `on` is one class with a native field is, for `@Native`, a class that
// extends it: its objects go to a `Pointer` of the native function.
import 'dart:ffi';
import 'dart:nativewrappers';

base class Wrapper extends NativeFieldWrapperClass1 {}

base mixin Direct on NativeFieldWrapperClass1 {}

base mixin Above on Wrapper {
  @Native<Int32 Function(Pointer<Void>)>(symbol: 'no_such_symbol')
  external int own();
}

base mixin Higher on Above {}

base class Both extends Wrapper with Above, Higher, Direct {}

@Native<Int32 Function(Pointer<Void>)>(symbol: 'no_such_symbol')
external int direct(Direct x);
@Native<Int32 Function(Pointer<Void>)>(symbol: 'no_such_symbol')
external int above(Above x);
@Native<Int32 Function(Pointer<Void>)>(symbol: 'no_such_symbol')
external int higher(Higher x);

void main() {
  final calls = [direct, above, higher];
  print(calls.length);
  print(Both() is Above);
}
