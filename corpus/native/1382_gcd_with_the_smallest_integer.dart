// vm-wrong: `gcd` of the smallest integer and another one never ends in the VM (UP247)
// The smallest integer has no positive counterpart: its magnitude is a power of two, and the
// result is the lowest bit of the other integer. The second isolate ends a program that
// goes on forever.
import 'dart:io';
import 'dart:isolate';

void watch(void _) {
  sleep(const Duration(seconds: 20));
  print('the program does not end');
  exit(0);
}

void main() async {
  await Isolate.spawn(watch, null);
  const smallest = -0x8000000000000000;
  const others = [
    0, 1, -1, 2, 3, -3, 12, -12, 1 << 31, 3 << 40, 1 << 62, //
    0x7fffffffffffffff, -0x7fffffffffffffff, smallest,
  ];
  for (final other in others) {
    final dynamic unknown = other;
    print([
      other,
      smallest.gcd(other),
      other.gcd(smallest),
      unknown.gcd(smallest)
    ]);
  }
  print([12.gcd(18), (-12).gcd(18), (3 << 40).gcd(9 << 41)]);
  exit(0);
}
