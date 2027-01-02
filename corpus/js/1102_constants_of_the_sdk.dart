// The constants of the SDK have a value in a constant expression, and `identical` of
// two numbers has one too.
import 'dart:math';

const big = double.maxFinite > 0;
const name = big ? 'big' : 'small';
const hours = Duration.minutesPerDay ~/ Duration.minutesPerHour;
const millisecond = Duration.microsecondsPerMillisecond == 1000;
const map = {
  if (big) 'hours': hours,
  if (Duration.hoursPerDay == 24) 'negative': double.negativeInfinity,
  if (Duration.hoursPerDay != 24) 'never': 0,
};
const length = '${Duration.secondsPerDay}'.length;
const circle = identical(pi, 3.141592653589793) ? 'pi' : 'other';

const same = [
  identical(double.infinity, 1 / 0),
  identical(1, 1.5),
  identical(Duration.secondsPerMinute, 60),
  identical([60], [Duration.secondsPerMinute]),
];

class Limited {
  final double value;
  const Limited(this.value)
      : assert(value < double.infinity),
        assert(value >= -double.maxFinite);
}

int minute(int value) => switch (value) {
      Duration.secondsPerMinute => 1,
      Duration.secondsPerHour => 2,
      _ => 3,
    };

void main() {
  print([name, hours, millisecond, length, circle]);
  print(map);
  print(same);
  print(const Limited(double.minPositive).value > 0);
  print([minute(60), minute(3600), minute(61)]);
}
