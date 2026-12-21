// Helper library of c13: the class whose list fields are written from a
// subclass and from code in another library.

class Data {
  List<int> items = [];
  List<num> nums = [];
  List<int>? maybe;
  List<int> viaCtor = [];

  Data();
  Data.withCtor(List<int> v) : viaCtor = v;

  String addItem(int x) => _try(() => items.add(x));
  String addNum(num x) => _try(() => nums.add(x));
  String addCtor(int x) => _try(() => viaCtor.add(x));
  String addMaybe(int x) {
    final m = maybe;
    if (m == null) return 'null';
    return _try(() => m.add(x));
  }

  int get itemCount => items.length;
}

String _try(void Function() f) {
  try {
    f();
    return 'ok';
  } on UnsupportedError {
    return 'UnsupportedError';
  } on TypeError {
    return 'TypeError';
  } on Error {
    return 'Error';
  }
}
