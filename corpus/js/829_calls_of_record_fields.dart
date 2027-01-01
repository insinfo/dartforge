// prod-follows-vm: dart2js loses the type arguments of the call of a record field (UP109)
// `r.$1(x)` and `r.name(x)` where `r` is `dynamic` or `Record`: the field is read and its value
// called. A record without the field, and another object, have no such method.
class C {
  int $1(int x) => x * 100;
}

class G {
  int Function(int) get $1 => (x) => x * 1000;
}

int count = 0;

int arg(int x) {
  count++;
  return x;
}

T same<T>(T x) => x;

void main() {
  final dynamic r = ((int x) => x + 1, (String s) => '$s!', 3);
  print('${r.$1(arg(10))} ${r.$2('hi')} ${r.$3}');
  final Record one = ((int a, {int b = 1}) => a * b,);
  final dynamic d = one;
  print('${d.$1(6)} ${d.$1(6, b: 7)}');
  final dynamic named = (f: (int x) => x * 3, 5, (int x) => -x);
  print('${named.f(4)} ${named.$1} ${named.$2(4)}');
  final dynamic generic = (same, <T>(T x) => '$T');
  print('${generic.$1<int>(3)} ${generic.$2<String>('x')}');
  for (final dynamic x in [C(), G(), ((int x) => x,)]) {
    print(x.$1(arg(2)));
  }
  count = 0;
  for (final dynamic x in [(1, 2), 'text', null]) {
    try {
      print(x.$3(arg(1)));
    } on NoSuchMethodError {
      print('NoSuchMethodError $count');
    }
  }
}
