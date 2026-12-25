// The members of an extension type take its type arguments from the static type of
// the receiver: nothing is left to check in the call, and the type of a tear-off
// has them. (A method of a generic class checks them, and its tear-off takes
// `Object?`.)
extension type Of<T>(T value) {
  T call(T x) => x;
  T m(T x, {T? named}) => named ?? x;
  T optional(T x, [T? y]) => y ?? x;
  void put(List<T> l, T x) => l.add(x);
  T operator +(T x) => x;
  set v(T x) => print('set $x');
  Map<T, X> generic<X>(T x, X y) => {x: y};
}

extension type Sub<T>(T value) implements Of<T> {
  T m(T x, {int more = 1, T? named}) => x;
}

extension type Items<T>(List<T> list) implements List<T> {
  void add(T x) => print('Items.add $x');
}

class C<T> {
  T m(T x) => x;
}

void main() {
  print(Of('a').call.runtimeType);
  print(Of('a').m.runtimeType);
  print(Of('a').optional.runtimeType);
  print(Of('a').generic.runtimeType);
  print(Sub('a').m.runtimeType);
  print(Items([1]).add.runtimeType);
  print(C<int>().m.runtimeType);
  String Function(String) text = Of('a');
  print([text('b'), text.runtimeType]);

  Of<num> a = Of<int>(1);
  print(a.m(1.5));
  print(a.m(1, named: 2.5));
  print(a + 3.5);
  a.v = 4.5;
  num Function(num) f = a.m;
  print([f(2.5), f.runtimeType, f is num Function(int), f is Object Function(Object)]);
  Of<Object> b = a;
  print(b.m('s'));
  print(b.m.runtimeType);
  a.put(<num>[], 1.5);
  try {
    a.put(<int>[], 1.5);
  } on TypeError {
    print('TypeError');
  }
  Items<num> items = Items<int>([1]);
  items.add(1.5);
  C<num> c = C<int>();
  try {
    print(c.m(1.5));
  } on TypeError {
    print('TypeError');
  }
  dynamic d = a.m;
  print(d(1));
  try {
    print(d('x'));
  } on TypeError {
    print('TypeError');
  }
}
