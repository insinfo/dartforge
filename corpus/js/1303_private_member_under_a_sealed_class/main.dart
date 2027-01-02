// A class whose `noSuchMethod` is inherited from a `sealed` or an `abstract` class of
// another library: the private members of that library are not passed to it. `sealed`
// says, as `abstract` does, that no object has exactly that class. N373.
import 'lib.dart';

class FromConcrete extends Concrete {}

class FromSealed extends Between {}

class FromAbstract extends Abstract {}

class FromInside extends Inside {}

void attempt(String name, Object? Function() body) {
  try {
    print('$name ${body()}');
  } on NoSuchMethodError {
    print('$name NoSuchMethodError');
  }
}

void main() {
  for (final Hidden h in [FromConcrete(), FromInside(), Inside(), FromSealed(), FromAbstract()]) {
    attempt('call', () => call(h));
    attempt('read', () => read(h));
    attempt('write', () {
      write(h);
      return 'done';
    });
    attempt('tear-off', () => tearOff(h) is int Function());
  }
}
