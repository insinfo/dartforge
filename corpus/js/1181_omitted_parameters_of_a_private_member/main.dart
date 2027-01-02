// A private member that the class cannot implement throws `NoSuchMethodError` after the
// checks of its covariant parameters, also of one without a default that is omitted.
import 'lib.dart';

class Empty implements I<String> {}

class Forwards implements I<String> {
  @override
  dynamic noSuchMethod(Invocation i) => 'forwarded';
}

class Nullable implements I<String?> {}

void main() {
  invoke(Empty());
  invoke(Forwards());
  final I<Object?> nullable = Nullable();
  print(nullable is I<Object>);
}
