// A function literal assigned to a promoted variable has the signature that the
// promoted type gives it, with the conversion of what it returns.
typedef F = List<int> Function();

void main() {
  dynamic d = <int>[1];
  List<Object> Function() f = () => <int>[2];
  f = () => d;
  print(f.runtimeType);
  if (f is! F) f = () => <int>[3];
  if (f is F) {
    f = () => d;
    print('${f.runtimeType} ${f()}');
    d = <Object>['a'];
    try {
      print(f());
    } on TypeError {
      print('cast');
    }
  }
  Function k = (int x) => x;
  if (k is int Function(int)) {
    k = (x) async => x;
    print(k.runtimeType);
  }
  Object o = (int x) => x;
  if (o is int Function(int)) {
    o = (x) => x;
    print(o.runtimeType);
  }
}
