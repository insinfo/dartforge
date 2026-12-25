// The analyzer of the Dart SDK refuses `constructor` (return_of_invalid_type,
// UP59); the VM and dart2js compile it, like the generic function in the same
// place and the constructor in a function that is not `async`.
class Box<T> {
  final T value;
  Box(this.value);
  Box.named(this.value);
  factory Box.made(T value) = Box<T>.named;
  static Box<X> make<X>(X x) => Box(x);
}

typedef OnInt = Box<int> Function(int);

Future<OnInt> constructor() async => Box.new;
Future<OnInt> named() async {
  return Box.named;
}

Future<OnInt> factory_() async => Box.made;
Future<OnInt> function() async => Box.make;
Future<OnInt> Function() closure() => () async => Box.new;
OnInt synchronous() => Box.new;

void main() async {
  print((await constructor())(1).runtimeType);
  print((await named())(1).runtimeType);
  print((await factory_())(1).runtimeType);
  print((await function())(1).runtimeType);
  print((await closure()())(1).runtimeType);
  print(synchronous()(1).runtimeType);
  print(await constructor() is OnInt);
  print(await constructor() == synchronous());
}
