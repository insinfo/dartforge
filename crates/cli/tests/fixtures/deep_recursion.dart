// Recursions as deep as an executable of the VM has room for, or almost.
import 'dart:isolate';

int simple(int n) => n == 0 ? 0 : simple(n - 1) + 1;

int each(int n) {
  var sum = 0;
  [n].forEach((e) => sum += e == 0 ? 0 : each(e - 1) + 1);
  return sum;
}

T generic<T>(T value, int n) {
  final list = <T>[value];
  return n == 0 ? list.first : generic<T>(list.first, n - 1);
}

String deep() => '${simple(50000)} ${each(9000)} ${generic('value', 15000)}';

void main() async {
  print(deep());
  print(await Isolate.run(deep));
}
