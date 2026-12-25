class Box {
  final Object? value;
  const Box(this.value);
}

enum E {
  list([1, 2]),
  box(Box(3)),
  map({'a': 1}),
  set({1}),
  nested([Box([4])]),
  tagged.other(value: Box('x'));

  final Object? value;
  const E(this.value);
  const E.other({this.value});
}

void change(String name, void Function() f) {
  try {
    f();
    print('$name changed');
  } on UnsupportedError {
    print('$name is unmodifiable');
  }
}

void main() {
  print(identical(E.list.value, const [1, 2]));
  print(identical(E.box.value, const Box(3)));
  print(identical(E.map.value, const {'a': 1}));
  print(identical(E.set.value, const {1}));
  print(identical(E.nested.value, const [Box([4])]));
  print(identical(E.tagged.value, const Box('x')));
  change('list', () => (E.list.value as List).add(3));
  change('map', () => (E.map.value as Map)['b'] = 2);
  change('set', () => (E.set.value as Set).add(2));
  change('nested', () => ((E.nested.value as List).first.value as List).add(5));
  print(E.values.map((e) => e.name).toList());
}
