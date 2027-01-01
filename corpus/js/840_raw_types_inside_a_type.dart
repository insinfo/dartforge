// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// A generic type written without arguments takes the bounds of its parameters wherever it is written:
// inside a function type or a record, as an extension type in `is` and `as`, in a pattern and in `on`.
class Box<T extends num> {
  final T value;
  Box(this.value);
}

class Fn<T extends void Function(T)> {
  const Fn();
}

class Fb<T extends Comparable<T>> {
  const Fb();
}

class Two<A extends B, B extends num> {
  const Two();
}

extension type NumId<T extends num>(T value) {}
extension type StrBox<T extends String>(List<T> items) {}
extension type Plain<T>(T value) {}

typedef Raw = num Function(Box);
typedef RawX = num Function(NumId);

class Holder<T> {
  bool isT(Object? o) => o is T;
}

String kind(Object f) => switch (f) {
      num Function(Box) _ => 'fnBox',
      num Function(NumId) _ => 'fnNumId',
      _ => 'other',
    };

void main() {
  final Object fn = (Box<num> b) => b.value;
  final Object fi = (Box<int> b) => b.value;
  final Object fd = (Box<dynamic> b) => 1;
  print('${fn is num Function(Box)} ${fi is num Function(Box)} ${fd is num Function(Box)}');
  print('${fn is Raw} ${fi is Raw} ${Holder<Raw>().isT(fn)} ${kind(fn)} ${kind(fi)}');
  print('${fn is num Function({Box b})} ${fn is num Function([Box b])}');
  final Object opt = ([Box<num>? b]) => 1;
  print('${opt is num Function([Box])} ${opt is num Function([Box?])}');
  final Object ret = () => <Box>[];
  print('${ret is List<Box<num>> Function()} ${ret.runtimeType}');
  final Object rec = (Box<num>(1), k: <Box>[]);
  print('${rec is (Box, {List<Box> k})} ${rec is (Box, {List<Box<num>> k})}');

  print('${Fn} ${Fb} ${Two}');
  print('${<Fn>[].runtimeType} ${<Fb>[].runtimeType} ${<Two>[].runtimeType}');
  final Object two = (Two<num, num> t) => 0;
  print('${two is int Function(Two)}');
  final Object fnn = (Fn<void Function(Never)> t) => 0;
  print('${fnn is int Function(Fn)}');
  final Object fbb = (Fb<Comparable<dynamic>> t) => 0;
  print('${fbb is int Function(Fb)}');

  for (final Object? x in ['s', 1, 2.5, null]) {
    print('$x ${x is NumId} ${x is NumId?} ${x is Plain}');
    try {
      print(x as NumId);
    } on TypeError {
      print('TypeError');
    }
  }
  print('${<int>[1] is StrBox} ${<String>['a'] is StrBox}');
  print('${<NumId>[].runtimeType} ${<Plain>[].runtimeType} ${<StrBox>[] is List<List<String>>}');
  final Object fx = (num n) => n;
  print('${fx is num Function(NumId)} ${kind(fx)} ${fx is RawX}');
  final Object s = 'x';
  switch (s) {
    case NumId():
      print('NumId');
    case StrBox():
      print('StrBox');
    default:
      print('neither');
  }
  try {
    throw 'text';
  } on NumId {
    print('caught NumId');
  } catch (e) {
    print('caught $e');
  }
}
