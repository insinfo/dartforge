// `?.` and `?[]` end the whole chain when the receiver is null, also when the chain goes on with
// the call of a value: `a?[0](x)`, `a?.f(x)(y)`, `a?.f!(x)`. The arguments do not run.
int count = 0;

int arg(int v) {
  count++;
  return v;
}

class B {
  int Function(int) Function(int) get curried => (a) => (b) => a + b;
  int Function(int)? get maybe => (x) => x * 3;
  List<int Function(int)> get list => [(x) => x + 1];
  int call(int x) => x;
  B? get me => this;
  int Function(int) times(int a) => (b) => a * b;
  Map<String, dynamic> get map => {'f': (int x) => x};
  dynamic get any => (int x) => (int y) => x - y;
  T Function<T>(T) get generic => <T>(T x) => x;
}

T same<T>(T x) => x;

void run(B? b, List<int Function(int)>? l, dynamic d) {
  final out = [
    l?[0](arg(5)),
    l?[arg(0)](arg(1)).isEven,
    l?.first(arg(1)),
    b?.curried(arg(2))(arg(3)),
    b?.maybe!(arg(4)),
    b?.list[arg(0)](arg(1)),
    b?.times(arg(1))(arg(2)),
    b?.me?.curried(arg(1))(arg(2)).isOdd,
    b?.curried.call(arg(1))(arg(2)),
    b?.map['f'](arg(1)),
    b?.any(arg(1))(arg(2)),
    b?.me!(arg(3)),
    b?.generic<int>(arg(6)),
    d?.curried(arg(1))(arg(2)),
  ];
  print('$out $count');
  count = 0;
  b?.curried(arg(1))(arg(2));
  l?[0](arg(1));
  print(count);
  count = 0;
}

void main() {
  run(same(null), same(null), same<dynamic>(null));
  run(B(), [(x) => x + 10], B());
}
