class Box<T> {
  T? value;
}

int f(dynamic d) {
  int x = d;
  List<int> l = d;
  Box b = Box();
  List raw = [];
  for (int i in d) {
    x += i;
  }
  takes(d);
  if (d) x = d.length;
  var m = {};
  return x + l.length + raw.length + m.length + (b.value as int);
}

void takes(int x) {}

T make<T>() => throw 0;
void g() {
  make();
}
// s_casts lib/a.dart
