// The entry of a key that died does not answer for a new object, which can have
// the address of the key; neither with an integer as the value.
List<Object> junk = [];

void churn() {
  for (int i = 0; i < 100000; i++) {
    junk.add([i]);
    if (junk.length > 10000) junk = [];
  }
}

int check(Expando map, Object Function(int) value) {
  int wrong = 0;
  for (int round = 0; round < 3; round++) {
    var keys = List.generate(500, (_) => Object());
    for (int i = 0; i < keys.length; i++) {
      map[keys[i]] = value(i);
    }
    churn();
    for (int i = 0; i < keys.length; i++) {
      if ('${map[keys[i]]}' != '${value(i)}') wrong++;
    }
    keys = [];
    churn();
    for (final object in List.generate(50000, (_) => Object())) {
      if (map[object] != null) wrong++;
    }
  }
  return wrong;
}

void main() {
  print(check(Expando<int>(), (i) => i));
  print(check(Expando<Object>(), (i) => [i]));
  print(check(Expando<Object>(), (i) => i.isEven ? i : 'text $i'));
  // Few entries, all of dead keys: the slots are used again.
  final map = Expando<int>();
  for (int i = 0; i < 60; i++) {
    map[Object()] = i;
  }
  print('done');
}
