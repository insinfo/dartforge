// requer-dart: 3.13
// A default value in the header of a class sees none of the parameters of that header.
const x = 1;

class P(int x, {final Object c = const ['d$x'], final int d = x}) {
  final a = x + 1;
}

class Q(int x, [final int d = x]);

enum E(int x, [final int z = x]) {
  one(4),
}

void main() {
  print([P(3).a, P(3).c, P(3).d, Q(5).d, E.one.z]);
}
