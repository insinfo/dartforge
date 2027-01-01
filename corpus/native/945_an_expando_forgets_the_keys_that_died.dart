// The entry of a key that died does not answer for a new object, which can have
// the address of the key; neither with an integer as the value.
import 'dart:typed_data';

List<Object> held = [];

// Few objects, but enough bytes for collections of the whole heap.
void collect() {
  for (int i = 0; i < 40; i++) {
    held = [Uint8List(4000000)];
  }
  held = [];
}

int check(Expando map, Object Function(int) value) {
  int wrong = 0;
  for (int round = 0; round < 2; round++) {
    var keys = List.generate(100, (_) => Object());
    for (int i = 0; i < keys.length; i++) {
      map[keys[i]] = value(i);
    }
    collect();
    for (int i = 0; i < keys.length; i++) {
      if ('${map[keys[i]]}' != '${value(i)}') wrong++;
    }
    keys = [];
    collect();
    for (final object in List.generate(2000, (_) => Object())) {
      if (map[object] != null) wrong++;
    }
  }
  return wrong;
}

void main() {
  print(check(Expando<int>(), (i) => i));
  print(check(Expando<Object>(), (i) => [i]));
  print(check(Expando<Object>(), (i) => i.isEven ? i : 'text $i'));
  // Entries of dead keys only: their slots are used again.
  final map = Expando<int>();
  for (int i = 0; i < 60; i++) {
    map[Object()] = i;
  }
  print('done');
}
