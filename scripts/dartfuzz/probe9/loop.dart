class P {}
class Q<T> {}
void main() {
  var n = 0;
  for (var i = 0; i < 200000; i++) {
    final Object x = i.isEven ? P() : Q<int>();
    n += x.toString().length;
  }
  print(n);
}
