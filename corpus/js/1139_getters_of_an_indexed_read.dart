// A getter that gives the list or the index of `x[i]`, or the value of `x[i] = v`,
// runs once and in its place. So does the first read of a variable with an initializer,
// which may also put another list in the place of the one already read.
final log = <String>[];

class Cursor {
  final List<int?> values;
  int calls = 0;
  Cursor(this.values);

  int get next => calls++;

  List<int?> get list {
    log.add('list');
    return values;
  }

  int get fails => throw 'value';

  Object get probe {
    log.add('probe');
    return 1;
  }
}

class Ghost {}

int count = 0;
int get position => count++;

class Steps {
  static int step = 0;
  static int get next => step++;
  static final int first = (() {
    log.add('first');
    return 0;
  })();
}

List<int?> cells = [null];
final int start = (() {
  cells = [7];
  return 0;
})();

class Shared {
  static List<int?> cells = [null];
  static late final int start = (() {
    cells = [8];
    return 0;
  })();
}

class Own {
  List<int?> cells = [null];
  late final int start = (() {
    cells = [9];
    return 0;
  })();

  int? read() => cells[start];
}

class Runs {
  final int Function() body;
  Runs(this.body);

  int get next => body();
}

void replaced() {
  print(cells[start]);
  print(Shared.cells[Shared.start]);
  print(Own().read());
  var local = <int?>[null];
  final runs = Runs(() {
    local = [10];
    return 0;
  });
  print(local[runs.next]);
  print([cells, Shared.cells, local]);
}

void read(List<int?> values, Cursor cursor) {
  print(values[cursor.next]);
  print(values[position]);
  print(values[Steps.next]);
  print(values[Steps.first]);
  print(cursor.list[cursor.next]);
  print([cursor.calls, count, Steps.step]);
}

void write(List<int?> values, Cursor cursor) {
  try {
    values[0] = cursor.fails;
  } catch (error) {
    print(error is String ? error : 'immutable');
  }
}

int made = 0;
List<int?> get fresh {
  made++;
  return [null, 42];
}

class Makes {
  static final Object first = made++;
  static Object get probe => made++;

  List<int?> get own => fresh;
}

class Inherits extends Makes {
  int? read() => own[0];
}

extension Numbers on int {
  static final List<int?> cells = [null, made++];
  static final Object first = made++;
}

final Object top = made++;
Object get probe => made++;
final Object fails = throw 'initializer';

void receivers() {
  print([fresh[0], made]);
  print([Makes().own[0], made]);
  print([Inherits().read(), made]);
  print([Numbers.cells[0], Numbers.cells[1], made]);
  print([top is Ghost, probe is Ghost, made]);
  print([Makes.first is Ghost, made]);
  print([Makes.probe is Ghost, made]);
  print([Numbers.first is Ghost, made]);
  try {
    print(fails is Ghost);
  } catch (error) {
    print(error);
  }
}

void main() {
  read([null, 42, 43], Cursor([null, null, 44]));
  print(log);
  write(const [1], Cursor([]));
  final changed = <int?>[1, 2];
  write(changed, Cursor([]));
  changed[position - 1] = position;
  print(changed);
  replaced();
  log.clear();
  print(Cursor([]).probe is Ghost);
  print(log);
  receivers();
}
