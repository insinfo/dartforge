// The same external functions, torn off in another library than `main.dart`.
@JS()
library other;

import 'package:js/js.dart';

@JS('parseInt')
external num parse(String text);
@JS('parseInt')
external num parseAgain(String text);
@JS('Math.max')
external num largest(num a, num b);

@JS('Math')
class Numbers {
  external static num max(num a, num b);
}

Function ofParse() => parse;
Function ofLargest() => largest;
Function ofStatic() => Numbers.max;
