// The `dynamic` argument of `super(…)` over a named mixin application is
// converted to the parameter type that the application forwards.
class G<T> {
  T v;
  G(this.v);
}

mixin M {}

class GM<T> = G<List<T>> with M;

class GMD<T> extends GM<T> {
  GMD(dynamic x) : super(x);
  GMD.n(dynamic x) : super.new(x);
}

void main() {
  for (final f in [GMD<String>.new, GMD<String>.n]) {
    try {
      print(f(<String>['b']).v);
      f(<int>[]);
    } on TypeError {
      print('TypeError');
    }
  }
}
