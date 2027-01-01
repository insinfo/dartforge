// The initializer of a `late` local runs at the first read, but its names are
// those of the declaration: a type parameter of the function that reads it, with
// the same name as one visible at the declaration or as a class, is not in scope.
class Item {}

String outer<T>(Object? x) {
  late final test = x is T;
  late final text = '${x as T}';
  late final list = <T>[];
  late final type = T;
  late final items = <Item>[];
  late final make = <U>() => (<T>[], <U>[]);
  String read<T, Item>() {
    String s;
    try {
      s = text;
    } on TypeError {
      s = 'TypeError';
    }
    final (first, second) = make<bool>();
    return '$test $s ${list is List<int>} ${type == int} '
        '${items is List<String>} ${first is List<int>} ${second is List<bool>} '
        '${T == String} ${<T>[] is List<String>}';
  }

  return read<String, String>();
}

class Box<T> {
  late final bool here = check(1);

  bool check(Object x) {
    late final t = x is T;
    bool inner<T>() => t;
    return inner<String>();
  }
}

// Two levels: the second function sees the parameter of the first.
List<bool> levels<A>() {
  List<bool> middle<B>() {
    late final pair = (<A>[], <B>[]);
    List<bool> inner<A, B>() => [
      pair.$1 is List<int>,
      pair.$2 is List<double>,
      <A>[] is List<String>,
      <B>[] is List<Symbol>,
    ];
    return inner<String, Symbol>();
  }

  return middle<double>();
}

Future<String> waiting<T>(Object? x) async {
  late final test = x is T;
  Future<String> read<T>() async {
    await null;
    final before = <T>[] is List<String>;
    return '$before $test ${<T>[] is List<String>}';
  }

  return read<String>();
}

// The type parameter of a class, in a factory, read by an `async` function.
class Result<T> {
  final Future<bool> value;
  Result._(this.value);

  factory Result(Object x) {
    late final matches = x is List<T>;
    Future<bool> read<T>() async {
      await null;
      return matches;
    }

    return Result<T>._(read<String>());
  }
}

void main() async {
  print(outer<int>(1));
  print(outer<int>('a'));
  print([Box<int>().here, Box<String>().here]);
  print(levels<int>());
  print(await waiting<int>(1));
  print([
    await Result<int>(<int>[]).value,
    await Result<int>(<String>[]).value,
  ]);
}
