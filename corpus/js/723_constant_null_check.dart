// sdk-3.14: erro-de-compilacao
// `a!` in a constant: evaluated by the front end before 3.14, which refuses it
// whatever the language version, as the analyzer always did.
const int? some = 3;

class Holder {
  final int size;
  const Holder(int? size) : size = size!;
}

void main() {
  const sure = some!;
  const holder = Holder(2);
  print('$sure ${holder.size} ${identical(holder, const Holder(2))}');
}
