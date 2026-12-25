// A private symbol belongs to its library: `#_x` of two libraries are two symbols (JS62).
import 'lib.dart';

void main() {
  print(other == #_x);
  print(identical(otherConst, #_x));
  print(#_x == #_x);
  print(identical(const [#_x], const [#_x]));
  print(publicOne == #x);
  print(identical(publicOne, #x));
  final t = table();
  print('${t[#_x]} ${t[#x]}');
  print({other, #_x}.length);
  print(#_x);
  print(switch (other) { #_x => 'same', _ => 'different' });
  print(#_x == Symbol('_x'));
  print(#x == Symbol('x'));
}
