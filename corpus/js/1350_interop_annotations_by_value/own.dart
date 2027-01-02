// These annotations only have the names of those of interop.
class JS {
  final String name;
  const JS([this.name = '']);
}

const anonymous = 1;
const staticInterop = 2;

@JS('Date')
class Mine {
  int x = 3;
  int getTime() => x;
}

@JS()
@anonymous
@staticInterop
class Other {
  @JS('b')
  int a = 1;
  @JS('d')
  int c() => 2;
  String toString() => 'Other';
}

@JS('Math.abs')
int notExternal(int x) => x + 1;

@JS('Math.PI')
int counter = 4;

void own() {
  print(Mine().getTime());
  dynamic mine = Mine();
  print('${mine.x} ${mine.getTime()} ${mine is Mine}');
  dynamic other = Other();
  print('$other ${other.a + other.c()} ${<Object>[1, other].whereType<Other>().length}');
  print(notExternal(-3));
  counter++;
  print(counter);
}
