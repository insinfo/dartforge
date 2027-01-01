// requer-dart: 3.12
// Private named parameters (3.12) of a constructor that is torn off (N158): the
// call, the type and the errors use the public name.
class Point {
  final int _x, _y;
  const Point({required this._x, this._y = 9});
  Point.moved(int by, {required this._x, this._y = 1}) : assert(by >= 0);
  @override
  String toString() => 'Point($_x, $_y)';
}

class Box<T> {
  final T? _value;
  const Box({this._value});
  @override
  String toString() => 'Box<$T>($_value)';
}

class Named extends Point {
  Named({required super.x, super.y}) : super();
}

String attempt(Object? Function() body) {
  try {
    return '${body()}';
  } on NoSuchMethodError {
    return 'no such method';
  } on TypeError {
    return 'type error';
  }
}

void main() {
  const constant = Point(y: 2, x: 1);
  print(constant);
  print(identical(constant, const Point(x: 1, y: 2)));
  final create = Point.new;
  print(create(x: 3));
  print(create(y: 5, x: 4));
  final moved = Point.moved;
  print(moved(1, x: 6));
  print(Named.new(y: 8, x: 7));

  dynamic torn = Point.new;
  print(torn(x: 9));
  print(attempt(() => torn(_x: 9)));
  print(attempt(() => torn()));
  print(attempt(() => torn(x: 'text')));
  print(Function.apply(Point.moved, [1], {#x: 10, #y: 11}));

  final box = Box.new;
  print(box(value: 12));
  print(box<num>(value: 13));
  final Box<int> Function({int? value}) typed = Box.new;
  print(typed(value: 14));
  final instantiated = Box<String>.new;
  print(instantiated(value: 'text'));
  torn = instantiated;
  print(attempt(() => torn(value: 15)));
  print(torn is Box<String> Function({String? value}));
  print(torn is Box<String> Function({int? value}));
  print(create is Point Function({required int x}));
}
