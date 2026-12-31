// expect:
// 10
// 13
// 13
// x=12
// true
// true
// 70
// 72
// 12
import 'fe58_a.dart' show Local, p;
import 'fe58_b.dart' as p hide main;

@p.mark
class Holder {
  final Local p = Local();
  int read() => p.x;
}

@p.T()
p.T make() => const p.T();

void main() {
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
}
