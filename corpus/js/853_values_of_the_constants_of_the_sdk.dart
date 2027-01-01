// The constants of the SDK have their values where a constant is evaluated: in
// an assertion, in a condition and in the text of a constant string.
import 'dart:convert';
import 'dart:math';

class Holder {
  final Object? value;
  const Holder(this.value);
}

class Pause {
  final Duration length;
  final String kind;
  const Pause(this.length)
      : assert(identical(length, Duration.zero) ||
            identical(length, const Duration(seconds: 1))),
        kind = identical(length, Duration.zero) ? 'none' : 'one second';
}

const none = Pause(Duration());
const second = Pause(Duration(milliseconds: 1000));

const zero = identical(Duration.zero, Duration());
const nested = identical(Holder(Duration.zero), Holder(Duration()));
const listed = identical([Duration.zero], [Duration()]);
const codec = identical(Holder(utf8), Holder(Utf8Codec()));
const other = identical(Holder(utf8), Holder(latin1));
const infinite = double.infinity == 1 / 0;
const mark = unicodeBomCharacterRune == 0xFEFF;
const day = Duration.secondsPerDay == 86400 ? 'a day' : 1 ~/ 0;
const angle = pi > 3 && pi < 4;
const text = '$zero $nested $listed $codec $other $infinite $mark $day $angle';

const names = {
  Holder(Duration.zero): 'zero',
  Holder(Duration(seconds: 1)): 'second',
  Holder(utf8): 'utf8',
  Holder(json): 'json',
  Holder(pi): 'pi',
};

void main() {
  print(text);
  print('${none.kind}, ${second.kind}');
  print('${none.length == Duration.zero} ${second.length.inMilliseconds}');
  print(names.length);
  print(names[const Holder(Duration())]);
  print(names[const Holder(Duration(milliseconds: 1000))]);
  print(names[const Holder(JsonCodec())]);
  print(names[const Holder(3.1415926535897932)]);
  if (nested) print('nested');
  if (!other) print('not the other');
}
