// `?.` ends the whole chain: what follows it is not evaluated, whatever the
// links are (a call of the value of a member, `!`, an SDK method that
// the compiler expands in place).
import 'dart:typed_data';

class Holder {
  final Uint8List list = Uint8List(4);
  final Float32x4List vectors = Float32x4List(2);
  final List<int Function(int)> fs = [(x) => x + 1];
  int Function(int) m() => (x) => x * 2;
  int Function(int) get g => (x) => x * 3;
  T same<T>(T x) => x;
  int? maybe;
  Holder? next;
  int call(int x) => x * 5;
}

extension E on Holder {
  int Function(int) ext() => (x) => x - 1;
}

int side(String s) {
  print('evaluated $s');
  return 1;
}

void go(Holder? h) {
  h?.list.fillRange(0, side('fillRange'), 7);
  h?.list.setRange(0, side('setRange'), [9]);
  h?.list.setAll(side('setAll'), [8]);
  print(h?.list);
  print(h?.fs[0](side('element')));
  print(h?.m()(side('result')));
  print(h?.g(side('getter')));
  print(h?.ext()(side('extension')));
  print(h?.same<int>(side('generic')));
  print(h?.next?.next!.m()(side('deep')));
  print(h?.maybe!.isEven);
  print(h?.vectors[side('vector')].x.toStringAsFixed(1));
  print(h?.list.buffer.asByteData().getUint8(side('byte')));
  h?.fs[side('store') - 1] = (x) => x + 100;
  print(h?.fs[0](side('stored')));
  print((h?.m)?.call()(side('ended')));
  h?..m()(side('cascade'))..fs[0](side('cascade 2'));
}

void main() {
  go(null);
  print('--');
  go(Holder()
    ..next = (Holder()..next = Holder())
    ..maybe = 2);
  Holder? h = Holder();
  print(h(3));
}
