T id<T>(T x) => x;
const int Function(int) top = id;
typedef I = int Function(int);
void main() {
  final (I,) r = (top,);
  print(switch (r) { const (top,) => 'match', _ => 'no match' });
  print(r == const (top,));
}
