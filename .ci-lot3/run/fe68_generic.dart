import 'lib.dart' deferred as d;
@d.G<int>(1)
@d.G<int>.named(2)
void main() {
  print(const d.G<int>(3));
  print(const [d.G<int>(4), d.G<int>.named(5)]);
}
