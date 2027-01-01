// sdk-wrong: UP66, patterns specification, "Type checking and pattern required type": the element type is `T` when the matched type "implements `List<T>`", and the same for `Map<K, V>`. The front end of 3.6.2 and 3.14.5 gives `Object?` for a type variable, bounded or promoted, and refuses this program; the analyzer infers the types of the list and of the map.
// prod-list-class: 6, 8, 10: dart2js cannot be the reference, because it refuses this program.
List<S> only<S>(S x) => <S>[x];

int first<T extends List<int>>(T list) {
  final [value, ...] = list;
  return value;
}

int find<T extends Map<String, int>>(T map) {
  final {'key': value} = map;
  return value;
}

int refutable<T extends List<int>>(T? list) => switch (list) {
  [var a, var b] => a + b,
  [_, ...var rest]? => rest.first,
  _ => -1,
};

void promoted<T>(T x) {
  if (x is List<int>) {
    if (x case [final a, ...]) {
      int n = a;
      print(only(a).runtimeType);
      print(n.isEven);
    }
  } else if (x is Map<String, int>) {
    if (x case {'key': var v}) {
      print(only(v).runtimeType);
      print(v.isEven);
    }
  }
}

void nullable<T>(T? x) {
  if (x is List<int>?) {
    switch (x) {
      case null:
        print('null');
      case [var a, ...]:
        print(only(a).runtimeType);
        print(a.isEven);
      default:
        print('empty');
    }
  }
}

void main() {
  print(first([1, 2]));
  print(find({'key': 3}));
  print(refutable([1, 2]));
  print(refutable([1, 2, 3]));
  print(refutable<List<int>>(null));
  promoted<Object>([4]);
  promoted<Object>({'key': 5});
  nullable<Object>([6]);
  nullable<Object>(<int>[]);
  nullable<List<int>>(null);
}
