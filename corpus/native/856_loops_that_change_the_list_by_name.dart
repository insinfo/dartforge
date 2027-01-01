// A loop over a list whose body reads a getter, a setter or a late variable that changes the list, after another declaration had that name.
var calls = 0;
List<int> items = [];

int get step {
  calls++;
  if (items.length < 40) {
    items.addAll([7, 7, 7, 7, 7, 7, 7, 7, 7]);
  } else {
    items.length = 3;
  }
  return 100;
}

set step(int v) => items.add(v);

List<int> fresh() {
  calls = 0;
  return items = [1, 2, 3, 4, 5, 6, 7, 8];
}

String block(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (i > 100) {
      var step = 1;
      s += step;
    } else {
      s += step;
    }
    s += xs[i];
  }
  return '$s $calls';
}

String nestedBlock(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    {
      {
        final step = i;
        s += step;
      }
      s += step;
    }
    s += xs[i];
  }
  return '$s $calls';
}

String setter(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length && i < 30; i++) {
    if (i < 0) {
      var step = 1;
      step = 2;
      s += step;
    }
    if (xs[i] > 7 || i < 20) step = 1;
    s += xs[i];
  }
  return '$s ${xs.length}';
}

String setter2(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (i < 0) {
      var step = 1;
      s += step;
    }
    if (i < 20) step = 1;
    s += xs[i];
  }
  return '$s ${xs.length}';
}

String otherLoop(List<int> xs) {
  var s = 0;
  for (var step = 0; step < 2; step++) {
    s += step;
  }
  for (var i = 0; i < xs.length; i++) {
    s += step;
    s += xs[i];
  }
  return '$s $calls';
}

String caught(List<int> xs) {
  var s = 0;
  try {
    throw 5;
  } on int catch (step) {
    s += step;
  }
  for (var i = 0; i < xs.length; i++) {
    s += step;
    s += xs[i];
  }
  return '$s $calls';
}

String closure(List<int> xs) {
  var s = 0;
  final f = (int step) => step + 1;
  s += f(1);
  for (var i = 0; i < xs.length; i++) {
    s += step;
    s += xs[i];
  }
  return '$s $calls';
}

String pattern(List<int> xs) {
  var s = 0;
  if ((1, 2) case (final int step, _)) {
    s += step;
  }
  for (var i = 0; i < xs.length; i++) {
    s += step;
    s += xs[i];
  }
  return '$s $calls';
}

String parameter(List<int> xs, int step) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (i == 1) {
      var step = 3;
      s += step;
    }
    s += step;
    s += xs[i];
  }
  return '$s $calls';
}

int get later => items.length = 2;

String lateLocal(List<int> xs) {
  var s = 0;
  late int k = later;
  for (var i = 0; i < xs.length; i++) {
    if (i == 1) s += k;
    s += xs[i];
  }
  return '$s ${xs.length}';
}

String lateGrows(List<int> xs) {
  var s = 0;
  late final int k = step;
  for (var i = 0; i < xs.length; i++) {
    s += k;
    s += xs[i];
  }
  return '$s ${xs.length}';
}

class A {
  List<int> own;
  A(this.own);
  int get size {
    own.length = 2;
    return 10;
  }

  set size(int v) => own.add(v);
  static int count = 0;
  static int get total {
    count++;
    items.length = 1;
    return 1;
  }

  String method(List<int> xs) {
    var s = 0;
    for (var i = 0; i < xs.length; i++) {
      if (i > 100) {
        var size = 0;
        s += size;
      }
      s += size;
      s += xs[i];
    }
    return '$s ${xs.length}';
  }

  String statics(List<int> xs) {
    var s = 0;
    for (var i = 0; i < xs.length; i++) {
      if (i > 100) {
        var total = 0;
        s += total;
      }
      s += total;
      s += xs[i];
    }
    return '$s ${xs.length}';
  }
}

extension E on List<int> {
  int get cut {
    length = 2;
    return 10;
  }

  String scan(List<int> xs) {
    var s = 0;
    for (var i = 0; i < xs.length; i++) {
      if (i > 100) {
        var cut = 0;
        s += cut;
      }
      s += cut;
      s += xs[i];
    }
    return '$s ${xs.length}';
  }
}

extension type Meter(int v) {
  Meter operator +(Meter o) {
    items.length = 2;
    return Meter(v + o.v);
  }
}

String operators(List<int> xs) {
  var s = Meter(0);
  final one = Meter(1);
  var t = 0;
  for (var i = 0; i < xs.length; i++) {
    if (i == 1) s = s + one;
    t += xs[i];
  }
  return '$s $t ${xs.length}';
}

String increments(List<int> xs) {
  var t = 0;
  var s = Mark(0);
  for (var i = 0; i < xs.length; i++) {
    if (i == 1) s++;
    t += xs[i];
  }
  return '${s.v} $t ${xs.length}';
}

extension type Mark(int v) {
  Mark operator +(int o) {
    items.length = 2;
    return Mark(v + o);
  }
}

// Nothing here changes the list: the loop stays proved.
int plain(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (i.isEven) {}
    if (i > 2) {
      var k = xs[i];
      s += k;
    } else {
      var k = 2;
      s -= k;
    }
    s += xs[i];
  }
  return s;
}

void run(String name, String Function(List<int>) f) {
  final xs = fresh();
  try {
    print('$name ${f(xs)}');
  } on RangeError {
    print('$name RangeError ${xs.length} $calls');
  }
}

void main() {
  run('block', block);
  run('nested', nestedBlock);
  run('setter', setter);
  run('setter2', setter2);
  run('loop', otherLoop);
  run('catch', caught);
  run('closure', closure);
  run('pattern', pattern);
  run('parameter', (xs) => parameter(xs, 5));
  run('late', lateLocal);
  run('late grows', lateGrows);
  run('getter', (xs) => A(xs).method(xs));
  run('static', (xs) => A(xs).statics(xs));
  run('extension', (xs) => xs.scan(xs));
  run('operator', operators);
  run('increment', increments);
  print(plain([1, 2, 3, 4, 5]));
}
