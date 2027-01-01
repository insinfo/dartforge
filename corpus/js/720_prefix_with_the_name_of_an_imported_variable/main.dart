// The prefix hides the variable of the same name that another import brings: read, written, called,
// in annotations, constants and types (FE58).
import 'a.dart' show Local, p;
import 'b.dart' as p hide main;
import 'late.dart';

@p.mark
class Holder {
  final Local p = Local();
  int read() => p.x;
}

@p.T()
p.T make() => const p.T();

Future<void> main() async {
  print(p.x);
  p.x = 11;
  p.x += 1;
  print(p.f());
  final call = p.f;
  print(call());
  print('x=${p.x}');
  print(make() == p.mark);
  final create = p.T.new;
  Object value = create();
  print(value is p.T);
  print(Holder().read());
  {
    final p = Local();
    print(p.f());
  }
  print(p.x);
  await readLater();
}
