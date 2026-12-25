// A `late` local (and a `late` top-level, static or instance variable) is
// read in full in every use: the initializer runs once, at the first read, and
// one without a value throws.
final log = <String>[];
T note<T>(String what, T value) {
  log.add(what);
  return value;
}

late final top = note('top init', () => 'top');
late int Function(int) topInc = note('topInc init', (int x) => x + 1);

class C {
  static late final st = note('static init', () => 'static');
  late final field = note('field init', () => 'field');
  late int count = note('count init', 10);
}

void main() {
  late final f = note('f init', () => 1);
  print(f());
  late final g = note('g init', () => 2);
  print(g.call());
  late final h = note('h init', (int x) => x * 3);
  print(h?.call(4));
  late final k = note('k init', () => 5);
  k..call();
  print(k());
  late int x = note('x init', 7);
  x++;
  x += 2;
  print('$x');
  late int y = note('y init', 20);
  print('y=$y');
  late int z = note('z init', 30);
  final read = () => z;
  print(read());
  late T Function<T>(T) id = note('id init', <T>(T v) => v);
  print(id<int>(8));
  print(id('s'));
  late int w;
  if (log.length > 1000) w = 1;
  try {
    print(w);
  } on Error catch (e) {
    print('w unassigned ${e is Error}');
  }
  late final int Function() u;
  if (log.length > 1000) u = () => 0;
  try {
    print(u());
  } on Error catch (e) {
    print('u unassigned ${e is Error}');
  }
  late final int Function() v;
  v = () => 9;
  print(v());
  late final m = note('m init', () => 'm');
  final viaClosure = () => m();
  print(viaClosure());
  late final int Function()? q = note('q init', null);
  print(q?.call());
  print(q == null);
  late int Function(int) inc = note('inc init', (int x) => x + 1);
  print(inc(inc(1)));
  inc = (int x) => x + 100;
  print(inc(1));
  print(top());
  print(topInc(1));
  print(C.st());
  final c = C();
  print(c.field());
  c.count++;
  print(c.count);
  print(log);
}
